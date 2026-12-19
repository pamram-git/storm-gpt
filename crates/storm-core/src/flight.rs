//! Aircraft flight model (lot P3.2, study E5 §2): point mass with energy, no 6-DOF.
//!
//! The imported source gives no aerodynamic coefficients (risk R-D2), only, per altitude band, the steady
//! level speed and fuel flow at four throttle settings, plus the static thrust of jets. The
//! model is calibrated on those tables so that steady flight reproduces them exactly:
//!
//! - drag `D = a·ρ·V² + b·n²/(ρ·V²)` (parasitic + induced), fitted per band on two points:
//!   the loiter row is taken as the minimum-drag speed (`b = a·ρ²·V_md⁴`) and the full-power
//!   row balances the military thrust of the band (static thrust × σ^0.7);
//! - the thrust needed for each row is then `D(V_row)`; afterburner (or emergency) thrust is
//!   the drag at the flank row, so the table top speed is the top speed of the model;
//! - fuel flow is interpolated on thrust through the rows, so a steady state burns exactly
//!   the table flow, and accelerating or climbing burns what the extra thrust costs;
//! - excess power `(T − D)·V` limits climb and acceleration; the turn rate is limited by the
//!   structural load factor and by a stall-related lift limit; turning raises induced drag.
//!
//! Helicopters use a simpler model (speed and climb rates, fuel interpolated on speed).
//! Every function is pure: the new state depends only on the previous one (ADR-03).

use crate::math::{self, atan2, cos, exp, pow, sin, sq, sqrt};
use serde::{Deserialize, Serialize};

/// Standard gravity (m/s²).
pub const G: f64 = 9.80665;
/// ISA sea-level density (kg/m³).
pub const RHO0: f64 = 1.225;
/// Exponent of the jet thrust lapse with density: 3 / 4.25588, i.e. the cube of the ISA
/// temperature ratio in the troposphere (σ^0.705, the usual σ^0.7 at the cost of a product).
pub const LAPSE: f64 = 3.0 / 4.255_88;

/// σ^LAPSE at altitude `h` (m), σ the ISA density ratio: thrust available relative to sea level.
pub fn thrust_scale(h: f64) -> f64 {
    let h = h.clamp(-500.0, 20_000.0);
    if h <= 11_000.0 {
        let th = 1.0 - 0.0065 * h / 288.15;
        th * th * th
    } else {
        const TH11: f64 = 216.65 / 288.15;
        TH11 * TH11 * TH11 * exp(-LAPSE * G / (287.053 * 216.65) * (h - 11_000.0))
    }
}

/// ISA atmosphere at geopotential altitude `h` (m): (temperature K, pressure Pa, density kg/m³).
pub fn isa(h: f64) -> (f64, f64, f64) {
    // One-entry cache per thread (lot P10.78): an aircraft asks for the same altitude several
    // times per step. The function is pure, so the cache changes no result.
    thread_local! { static LAST: std::cell::Cell<(u64, (f64, f64, f64))> = const { std::cell::Cell::new((u64::MAX, (0.0, 0.0, 0.0))) }; }
    let key = h.to_bits();
    if let Some(v) = LAST.with(|c| { let (k, v) = c.get(); (k == key).then_some(v) }) { return v; }
    let v = isa_eval(h);
    LAST.with(|c| c.set((key, v)));
    v
}

fn isa_eval(h: f64) -> (f64, f64, f64) {
    const R: f64 = 287.053;
    let h = h.clamp(-500.0, 20_000.0);
    let (t, p) = if h <= 11_000.0 {
        let t = 288.15 - 0.0065 * h;
        (t, 101_325.0 * pow(t / 288.15, 5.255_88))
    } else {
        (216.65, 22_632.06 * exp(-G / (R * 216.65) * (h - 11_000.0)))
    };
    (t, p, p / (R * t))
}

/// Air density (kg/m³) at altitude `h` (m).
pub fn density(h: f64) -> f64 { isa(h).2 }

/// Throttle row of a band: speed (m/s, true airspeed), fuel flow (kg/s), thrust needed (N).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Row { pub speed: f64, pub flow: f64, pub thrust: f64 }

/// One altitude band once fitted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Band {
    /// Band limits and reference altitude (m).
    pub lo: f64,
    pub hi: f64,
    pub mid: f64,
    /// Drag coefficients (see module doc).
    pub a: f64,
    pub b: f64,
    /// Rows sorted by speed (loiter … flank); thrust increases with speed.
    pub rows: Vec<Row>,
    /// Index of the fastest row reachable without afterburner/emergency power.
    pub mil: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wing { Fixed, Rotary }

/// Flight model of one aircraft type, built once from the equipment base.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AirModel {
    pub wing: Wing,
    pub bands: Vec<Band>,
    /// Mass without fuel (kg) and internal fuel (kg).
    pub dry_mass: f64,
    pub fuel_max: f64,
    /// Structural load factor limit.
    pub n_max: f64,
    /// Highest altitude of the tables (m): the model ceiling.
    pub ceiling: f64,
    /// Correction of the table fuel flows at sea level and from `FLOW_FACTOR_ALT` up, linear in
    /// between (1 = tables as they are; set by the model builder from published ranges).
    pub flow_factor: (f64, f64),
    /// Mass (kg) of one unit of the store: 1 for fuel (kg); 0 for a battery, whose store is an
    /// energy (J) that does not lighten the aircraft as it empties (lot P17, point 24.7).
    #[serde(default = "one")]
    pub store_mass: f64,
}

fn one() -> f64 { 1.0 }

/// Altitude (m) from which the high-altitude fuel flow factor applies.
pub const FLOW_FACTOR_ALT: f64 = 9000.0;

/// Raw input of the fit: one band of the base tables.
#[derive(Clone, Debug)]
pub struct BandInput { pub lo: f64, pub hi: f64, pub rows: Vec<(f64, f64)>, pub has_flank: bool }

impl AirModel {
    /// Fit the model. `rows` of each band: (speed m/s, flow kg/s) sorted by throttle, loiter
    /// first; `has_flank` when the last row is afterburner/emergency power.
    /// `thrust0`: static military thrust at sea level (N), when the base gives it.
    pub fn fit(wing: Wing, input: &[BandInput], thrust0: Option<f64>, dry_mass: f64, fuel_max: f64, n_max: f64) -> Option<AirModel> {
        // Without thrust data (turboprops, pistons, helicopters), assume T/W = 0.3 at full mass.
        let t0 = thrust0.filter(|t| *t > 0.0).unwrap_or(0.3 * (dry_mass + fuel_max) * G);
        let mut bands = Vec::new();
        for b in input {
            let mut rows: Vec<(f64, f64)> = b.rows.iter().copied().filter(|(v, f)| *v > 0.0 && *f >= 0.0).collect();
            if rows.is_empty() { continue; }
            let has_flank = b.has_flank && rows.len() >= 2;
            // Keep speeds strictly increasing (the imported source repeats a speed now and then).
            rows.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.total_cmp(&y.1)));
            rows.dedup_by(|x, y| x.0 <= y.0);
            let mid = if b.lo <= 0.0 && b.hi <= 0.0 { 0.0 } else { (b.lo.max(0.0) + b.hi) / 2.0 };
            let rho = density(mid);
            let vmd = rows[0].0;
            let mil = if has_flank { rows.len() - 2 } else { rows.len() - 1 };
            let vf = rows[mil].0;
            let t_mil = t0 * pow(rho / RHO0, LAPSE);
            let a = t_mil / (rho * (sq(vf) + sq(sq(vmd)) / sq(vf)));
            let bb = a * sq(rho) * sq(sq(vmd));
            let drag = |v: f64| a * rho * sq(v) + bb / (rho * sq(v));
            let rows = rows.iter().map(|&(speed, flow)| Row { speed, flow, thrust: drag(speed) }).collect();
            bands.push(Band { lo: b.lo, hi: b.hi, mid, a, b: bb, rows, mil });
        }
        if bands.is_empty() { return None; }
        bands.sort_by(|x, y| x.mid.total_cmp(&y.mid));
        let ceiling = bands.iter().map(|b| b.hi).fold(0.0, f64::max).max(if wing == Wing::Rotary { 3000.0 } else { 6000.0 });
        Some(AirModel { wing, bands, dry_mass, fuel_max, n_max, ceiling, flow_factor: (1.0, 1.0), store_mass: 1.0 })
    }

    /// Mass (kg) with `store` units left in the store (fuel kg, or battery J).
    pub fn mass(&self, store: f64) -> f64 { self.dry_mass + store * self.store_mass }

    /// The two bands around `h` and the weight of the upper one (linear blend between band mids).
    fn around(&self, h: f64) -> (&Band, &Band, f64) {
        let b = &self.bands;
        if h <= b[0].mid { return (&b[0], &b[0], 0.0); }
        for i in 1..b.len() {
            if h <= b[i].mid { return (&b[i - 1], &b[i], (h - b[i - 1].mid) / (b[i].mid - b[i - 1].mid)); }
        }
        let l = &b[b.len() - 1];
        (l, l, 0.0)
    }

    /// Band blend and air density at altitude `h`, computed once per step.
    pub fn at(&self, h: f64) -> At<'_> {
        let (x, y, w) = self.around(h);
        let k = (h / FLOW_FACTOR_ALT).clamp(0.0, 1.0);
        let ff = self.flow_factor.0 + k * (self.flow_factor.1 - self.flow_factor.0);
        let rho = density(h);
        // Thrust (and with it fuel flow) follows the air density within a band: the rows were fitted
        // at the band's reference altitude.
        let lapse = thrust_scale(h) / thrust_scale(x.mid + w * (y.mid - x.mid));
        At { x, y, w, rho, m_ref: self.mass(self.fuel_max), ff, lapse }
    }

    /// Drag (N) at speed `v`, altitude `h`, load factor `n`, mass `m`.
    pub fn drag(&self, h: f64, v: f64, n: f64, m: f64) -> f64 { self.at(h).drag(v, n, m) }
    /// Maximum thrust (N) at altitude `h`: military, or afterburner/emergency when `boost`.
    pub fn thrust_max(&self, h: f64, boost: bool) -> f64 { self.at(h).thrust_max(boost) }
    /// Loiter (minimum-drag) speed, top speed without boost and with boost, cruise speed (m/s) at `h`.
    pub fn v_loiter(&self, h: f64) -> f64 { self.at(h).v_loiter() }
    pub fn v_mil(&self, h: f64) -> f64 { self.at(h).v_mil() }
    pub fn v_max(&self, h: f64) -> f64 { self.at(h).v_max() }
    pub fn v_cruise(&self, h: f64) -> f64 { self.at(h).blend(|b| b.rows[1.min(b.rows.len() - 1)].speed) }
    /// Fuel flow (kg/s) for thrust `t` at `h` (fixed wing).
    pub fn flow_thrust(&self, h: f64, t: f64) -> f64 { self.at(h).flow_thrust(t) }

    /// Fuel flow (kg/s) at speed `v` (helicopters): interpolated on speed, hover = 110 % of loiter.
    pub fn flow_speed(&self, h: f64, v: f64) -> f64 {
        let at = self.at(h);
        at.ff * at.blend(|b| {
            let r = &b.rows;
            if v <= r[0].speed { let k = (v / r[0].speed).max(0.0); return r[0].flow * (1.1 - 0.1 * k); }
            for i in 1..r.len() {
                if v <= r[i].speed {
                    let k = (v - r[i - 1].speed) / (r[i].speed - r[i - 1].speed).max(1e-9);
                    return r[i - 1].flow + k * (r[i].flow - r[i - 1].flow);
                }
            }
            r[r.len() - 1].flow
        })
    }
}

/// Model values at one altitude: the two bands around it, their blend weight, the air density.
pub struct At<'a> { x: &'a Band, y: &'a Band, w: f64, pub rho: f64, m_ref: f64, ff: f64, lapse: f64 }

impl At<'_> {
    fn blend(&self, f: impl Fn(&Band) -> f64) -> f64 { let a = f(self.x); a + self.w * (f(self.y) - a) }
    /// Cruise speed (m/s), as `AirModel::v_cruise` at the same altitude.
    pub fn v_cruise(&self) -> f64 { self.blend(|b| b.rows[1.min(b.rows.len() - 1)].speed) }
    /// Drag (N) at speed `v`, load factor `n`, mass `m` (induced drag ∝ (m/m_ref)², the tables
    /// being taken at full internal fuel).
    pub fn drag(&self, v: f64, n: f64, m: f64) -> f64 {
        let (a, b) = (self.blend(|b| b.a), self.blend(|b| b.b));
        let v = v.max(1.0);
        a * self.rho * sq(v) + b * sq(n) * sq(m / self.m_ref) / (self.rho * sq(v))
    }
    /// Parasite part of the drag (N) at speed `v` (registry 46.1: the base of the drop tanks' drag).
    pub fn parasite(&self, v: f64) -> f64 { self.blend(|b| b.a) * self.rho * sq(v.max(1.0)) }
    /// Highest load factor that thrust `t` sustains at speed `v` and mass `m` (≥ 1).
    pub fn sustained_n(&self, v: f64, m: f64, t: f64) -> f64 {
        let (a, b) = (self.blend(|b| b.a), self.blend(|b| b.b));
        let v = v.max(1.0);
        let parasite = a * self.rho * sq(v);
        let per_n2 = b * sq(m / self.m_ref) / (self.rho * sq(v));
        if t <= parasite || per_n2 <= 0.0 { 1.0 } else { sqrt((t - parasite) / per_n2).max(1.0) }
    }
    pub fn thrust_max(&self, boost: bool) -> f64 { self.lapse * self.blend(|b| if boost { b.rows[b.rows.len() - 1].thrust } else { b.rows[b.mil].thrust }) }
    pub fn v_loiter(&self) -> f64 { self.blend(|b| b.rows[0].speed) }
    pub fn v_mil(&self) -> f64 { self.blend(|b| b.rows[b.mil].speed) }
    pub fn v_max(&self) -> f64 { self.blend(|b| b.rows[b.rows.len() - 1].speed) }
    /// Fuel flow (kg/s) for thrust `t`: interpolated on thrust through the rows; below the loiter
    /// row, 30 % of the loiter flow at idle rising linearly.
    pub fn flow_thrust(&self, t: f64) -> f64 {
        let t = t / self.lapse;
        self.ff * self.lapse * self.blend(|b| {
            let r = &b.rows;
            if t <= r[0].thrust { return r[0].flow * (0.3 + 0.7 * (t / r[0].thrust).max(0.0)); }
            for i in 1..r.len() {
                if t <= r[i].thrust {
                    let k = (t - r[i - 1].thrust) / (r[i].thrust - r[i - 1].thrust).max(1e-9);
                    return r[i - 1].flow + k * (r[i].flow - r[i - 1].flow);
                }
            }
            r[r.len() - 1].flow
        })
    }
}

/// Dynamic state of an aircraft.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AirState {
    /// True airspeed (m/s), altitude (m), heading (rad from north), fuel (kg).
    pub v: f64,
    pub h: f64,
    pub hdg: f64,
    pub fuel: f64,
    /// Vertical speed (m/s) and turn rate (rad/s) of the last step, for display and tests.
    pub vs: f64,
    pub turn: f64,
}

/// What the pilot (player, AI) asks for.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AirControl {
    pub speed: f64,
    pub alt: f64,
    pub hdg: f64,
    /// Load factor the pilot accepts: about 2.5 for navigation, the structural limit in combat.
    pub n: f64,
}

/// Load factor of routine navigation turns (bank about 66°).
pub const N_NAV: f64 = 2.5;

/// Result of one step besides the new state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepInfo { pub thrust: f64, pub drag: f64, pub flow: f64, pub n: f64 }

/// Signed smallest angle from `a` to `b` (rad).
pub fn angle_diff(a: f64, b: f64) -> f64 { math::wrap_pi(b - a) }

/// Heading to fly to make good `course` with wind (east, north m/s) at airspeed `v`.
pub fn wind_correction(course: f64, v: f64, wind: (f64, f64)) -> f64 {
    if v <= 1.0 { return course; }
    // Crosswind component, positive from the left of the course.
    let cross = wind.0 * cos(course) - wind.1 * sin(course);
    let k = (cross / v).clamp(-0.9, 0.9);
    math::wrap_tau(course - math::asin(k))
}

/// Ground velocity (east, north, m/s) from airspeed, heading, climb angle and wind.
pub fn ground_velocity(v: f64, hdg: f64, vs: f64, wind: (f64, f64)) -> (f64, f64) {
    let horiz = sqrt((sq(v) - sq(vs)).max(0.0));
    (horiz * sin(hdg) + wind.0, horiz * cos(hdg) + wind.1)
}

/// Course over ground (rad) and ground speed (m/s) of a ground velocity.
pub fn track(gv: (f64, f64)) -> (f64, f64) { (math::wrap_tau(atan2(gv.0, gv.1)), sqrt(sq(gv.0) + sq(gv.1))) }

/// One step of `dt` seconds. A pure function of the previous state.
pub fn step(m: &AirModel, s: &AirState, c: &AirControl, dt: f64) -> (AirState, StepInfo) {
    step_with(m, s, c, Carried::NONE, dt)
}

/// Registry 46.1: what an aircraft carries outside its clean airframe that the tables do not
/// include: drop tanks (mass empty, kg; extra parasite drag as a fraction of the clean one). Their
/// fuel is in the aircraft's fuel, burnt first.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Carried { pub mass: f64, pub drag: f64 }

impl Carried { pub const NONE: Carried = Carried { mass: 0.0, drag: 0.0 }; }

/// One step with external stores (registry 46.1); a helicopter is stepped clean.
/// Registry 46.7: load factor of a routine turn at speed `v`: what the thrust in use sustains
/// (reheat above the speed military thrust holds), at least 1.15, at most `N_NAV`.
fn nav_load_at(at: &At<'_>, v: f64, mass: f64, x: Carried) -> f64 {
    let reheat = at.drag(v, 1.0, mass) + x.drag * at.parasite(v) > at.thrust_max(false);
    at.sustained_n(v, mass, at.thrust_max(reheat)).max(1.15).min(N_NAV)
}

/// Registry 46.7: radius (m) of a routine turn of a fixed-wing aircraft at altitude `h`, speed
/// `v` and fuel `fuel` (external stores aside).
pub fn nav_turn_radius(m: &AirModel, h: f64, v: f64, fuel: f64) -> f64 {
    let at = m.at(h);
    let n = nav_load_at(&at, v, m.mass(fuel.max(0.0)), Carried::NONE);
    sq(v) / (G * sqrt((sq(n) - 1.0).max(1e-6)))
}

pub fn step_with(m: &AirModel, s: &AirState, c: &AirControl, x: Carried, dt: f64) -> (AirState, StepInfo) {
    match m.wing { Wing::Fixed => step_fixed(m, s, c, x, dt), Wing::Rotary => step_rotary(m, s, c, dt) }
}

fn step_fixed(m: &AirModel, s: &AirState, c: &AirControl, x: Carried, dt: f64) -> (AirState, StepInfo) {
    let mass = m.mass(s.fuel.max(0.0)) + x.mass;
    let w = mass * G;
    let v = s.v.max(1.0);
    let at = m.at(s.h);
    let (vl, vmax) = (at.v_loiter(), at.v_max());
    let v_min = 0.6 * vl;
    let v_stall = 0.5 * vl;
    // Turn: proportional to the heading error, limited by structure and by lift (n ≤ (V/Vs)²); a
    // routine (navigation) turn is also kept within what military thrust sustains, so that the
    // aircraft does not bleed its speed away.
    let mut n_lim = m.n_max.min(c.n).min(sq(v / v_stall)).max(1.0);
    // Registry 46.7 (P, 18/12/2026: two Typhoons at Mach 1.45 told to turn back flew a 40 km circle
    // into Finland): above the speed military thrust holds, the aircraft is in reheat, and its
    // routine turn is what reheat sustains; it took the military figure (about 1.2 g there).
    if c.n <= N_NAV && s.fuel > 0.0 && angle_diff(s.hdg, c.hdg).abs() > 1e-4 { n_lim = n_lim.min(nav_load_at(&at, v, mass, x)); }
    let w_max = G * sqrt(sq(n_lim) - 1.0) / v;
    let turn = (0.5 * angle_diff(s.hdg, c.hdg)).clamp(-w_max, w_max);
    let n = sqrt(1.0 + sq(turn * v / G));
    // Vertical: first-order towards the commanded altitude, within the ceiling.
    let mut vs_c = (0.05 * (c.alt.min(m.ceiling) - s.h)).clamp(-0.25 * v, 0.6 * v);
    if s.h >= m.ceiling && vs_c > 0.0 { vs_c = 0.0; }
    // Thrust: what holds the commanded speed and climb, within the available maximum.
    let mut speed_c = c.speed.clamp(v_min, vmax);
    // Registry 46.14 (seen 19/12/2026): an aircraft told to climb well above where it is, whose
    // ordered speed takes all its thrust, climbs at its cruise speed and speeds up once there; it
    // gave the climb nothing (speed first, below) and an Il-20M ordered to 8 000 m at its top
    // level speed flew its 1 000 km transit at 340 m.
    if vs_c > 0.0 && c.alt.min(m.ceiling) - s.h > 300.0 && s.fuel > 0.0 {
        let boost0 = speed_c > at.v_mil() * 1.01;
        let level = at.drag(speed_c, 1.0, mass) + x.drag * at.parasite(speed_c);
        if level >= 0.9 * at.thrust_max(boost0) { speed_c = speed_c.min(at.v_cruise().max(v_min)); }
    }
    let boost = speed_c > at.v_mil() * 1.01;
    let t_max = if s.fuel > 0.0 { at.thrust_max(boost) } else { 0.0 };
    let d = at.drag(v, n, mass) + x.drag * at.parasite(v);
    let acc_c = ((speed_c - v) / 5.0).clamp(-0.5 * G, 0.5 * G);
    let t = (d + mass * acc_c + w * vs_c / v).clamp(0.0, t_max);
    let excess = (t - d) * v;
    // Speed first: the climb gets the excess power left once the commanded acceleration is paid;
    // what a descent gives back goes to speed. Slowing down gives its power to the climb (P,
    // 21/11/2026): an F-16 at full military thrust, 300 m/s and 2 300 m after an evasion, told to
    // slow down and climb, did neither and burnt its fuel at low level until it fell short of home.
    let for_speed = mass * v * acc_c;
    let mut vs = if vs_c > 0.0 { vs_c.min((excess - for_speed).max(0.0) / w) } else { vs_c };
    if s.fuel <= 0.0 { vs = vs.min(-0.05 * v); } // no thrust: glide
    let mut acc = (excess - w * vs) / (mass * v);
    // Never below the minimum speed: trade altitude for speed instead.
    if v + acc * dt < v_min { vs = vs.min((excess - mass * v * (v_min - v) / dt) / w); acc = (v_min - v) / dt; }
    let flow = if s.fuel > 0.0 { at.flow_thrust(t) } else { 0.0 };
    let ns = AirState {
        v: (v + acc * dt).clamp(v_min.min(v), vmax.max(v)),
        h: s.h + vs * dt,
        hdg: math::wrap_tau(s.hdg + turn * dt),
        fuel: (s.fuel - flow * dt).max(0.0),
        vs, turn,
    };
    (ns, StepInfo { thrust: t, drag: d, flow, n })
}

fn step_rotary(m: &AirModel, s: &AirState, c: &AirControl, dt: f64) -> (AirState, StepInfo) {
    let vmax = m.v_max(s.h);
    let speed_c = if s.fuel > 0.0 { c.speed.clamp(0.0, vmax) } else { 0.0 };
    let v = s.v + ((speed_c - s.v) / 5.0).clamp(-2.5, 2.5) * dt;
    // Standard rate turn at most (3°/s) above 30 m/s, faster when slow (pedal turn at hover).
    let w_max = if v < 30.0 { 15.0 * math::DEG } else { 3.0 * math::DEG };
    let turn = (0.5 * angle_diff(s.hdg, c.hdg)).clamp(-w_max, w_max);
    let vs = if s.fuel > 0.0 { (0.05 * (c.alt.min(m.ceiling) - s.h)).clamp(-8.0, 8.0) } else { -10.0 };
    let flow = if s.fuel > 0.0 { m.flow_speed(s.h, v) } else { 0.0 };
    let ns = AirState { v: v.max(0.0), h: s.h + vs * dt, hdg: math::wrap_tau(s.hdg + turn * dt), fuel: (s.fuel - flow * dt).max(0.0), vs, turn };
    (ns, StepInfo { thrust: 0.0, drag: 0.0, flow, n: 1.0 })
}

/// A generic single-engine fighter (invented figures, not taken from any base), for tests.
#[cfg(test)]
pub(crate) fn test_helicopter() -> AirModel {
    const KT: f64 = 1852.0 / 3600.0;
    AirModel::fit(Wing::Rotary, &[BandInput { lo: 0.0, hi: 3600.0, has_flank: false,
        rows: vec![(60.0 * KT, 6.5 / 60.0), (110.0 * KT, 8.0 / 60.0), (135.0 * KT, 10.5 / 60.0)] }], None, 8000.0, 2000.0, 3.0).unwrap()
}

#[cfg(test)]
pub(crate) fn test_fighter() -> AirModel {
    const KT: f64 = 1852.0 / 3600.0;
    let band = |lo: f64, hi: f64, s: [f64; 4], f: [f64; 4]| BandInput { lo, hi, has_flank: true,
        rows: (0..4).map(|i| (s[i] * KT, f[i] / 60.0)).collect() };
    AirModel::fit(Wing::Fixed, &[
        band(0.0, 4000.0, [340.0, 470.0, 570.0, 660.0], [33.0, 41.0, 52.0, 170.0]),
        band(4000.0, 8000.0, [340.0, 470.0, 560.0, 720.0], [29.0, 36.0, 46.0, 155.0]),
        band(8000.0, 11000.0, [340.0, 470.0, 540.0, 820.0], [22.0, 28.0, 35.0, 128.0]),
        band(11000.0, 14000.0, [340.0, 470.0, 510.0, 900.0], [17.0, 21.0, 26.0, 120.0]),
    ], Some(75_000.0), 9_000.0, 3_200.0, 8.0).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::PI;

    const KT: f64 = 1852.0 / 3600.0;

    fn fighter() -> AirModel { test_fighter() }

    fn fly(m: &AirModel, s: AirState, c: AirControl, secs: f64) -> AirState {
        let mut s = s;
        for _ in 0..(secs * 10.0) as usize { s = step(m, &s, &c, 0.1).0; }
        s
    }

    #[test]
    fn isa_reference_points() {
        let (t, p, r) = isa(0.0);
        assert!((t - 288.15).abs() < 1e-9 && (p - 101_325.0).abs() < 1e-6 && (r - 1.225).abs() < 1e-3);
        let (t, p, _) = isa(11_000.0);
        assert!((t - 216.65).abs() < 1e-6 && (p - 22_632.0).abs() < 5.0);
        assert!((density(5_000.0) - 0.7364).abs() < 1e-3);
    }

    #[test]
    fn steady_flight_reproduces_the_table() {
        let m = fighter();
        // At a band mid (2 000 m), cruise row: steady speed held, fuel flow = table flow.
        let s0 = AirState { v: 470.0 * KT, h: 2000.0, hdg: 0.0, fuel: 3000.0, vs: 0.0, turn: 0.0 };
        let c = AirControl { speed: 470.0 * KT, alt: 2000.0, hdg: 0.0, n: 9.0 };
        let s = fly(&m, s0, c, 120.0);
        assert!((s.v - 470.0 * KT).abs() < 0.5 && (s.h - 2000.0).abs() < 2.0, "{s:?}");
        let f = step(&m, &s, &c, 0.1).1.flow * 60.0;
        // The fit is made at full internal fuel; with 3 000 kg the induced drag is slightly lower.
        assert!((f - 41.0).abs() < 1.0, "flow {f} kg/min");
        // Full military power: top speed without afterburner, then afterburner top speed.
        let s = fly(&m, s0, AirControl { speed: 570.0 * KT, alt: 2000.0, hdg: 0.0, n: 9.0 }, 300.0);
        assert!((s.v - 570.0 * KT).abs() < 2.0, "mil {}", s.v / KT);
        let s = fly(&m, s0, AirControl { speed: 2000.0, alt: 2000.0, hdg: 0.0, n: 9.0 }, 600.0);
        assert!((s.v / KT - 660.0).abs() < 5.0, "ab {}", s.v / KT);
    }

    #[test]
    fn climb_is_limited_by_excess_power_and_ceiling() {
        let m = fighter();
        let s0 = AirState { v: 470.0 * KT, h: 1000.0, hdg: 0.0, fuel: 3000.0, vs: 0.0, turn: 0.0 };
        let s = fly(&m, s0, AirControl { speed: 470.0 * KT, alt: 10_000.0, hdg: 0.0, n: 9.0 }, 60.0);
        // Military power at cruise speed: a sustained climb of the order of 30 m/s.
        assert!(s.h > 2000.0 && s.h < 6000.0, "after 60 s {}", s.h);
        let s = fly(&m, s0, AirControl { speed: 470.0 * KT, alt: 30_000.0, hdg: 0.0, n: 9.0 }, 1200.0);
        assert!(s.h <= m.ceiling + 1.0, "{}", s.h);
        assert!(s.fuel < 3000.0);
    }

    #[test]
    fn turn_rate_and_energy_bleed() {
        let m = fighter();
        let s0 = AirState { v: 450.0 * KT, h: 3000.0, hdg: 0.0, fuel: 3000.0, vs: 0.0, turn: 0.0 };
        let (s1, info) = step(&m, &s0, &AirControl { speed: 450.0 * KT, alt: 3000.0, hdg: PI * 0.99, n: 9.0 }, 0.1);
        // At 450 kt the lift limit (≈ 7 g here) comes before the 8 g structure: about 17°/s.
        let deg_s = s1.turn / math::DEG;
        assert!(deg_s > 10.0 && deg_s < 20.0 && info.n > 6.0 && info.n <= 8.0, "{deg_s} °/s n {}", info.n);
        // Holding the hard turn costs speed (induced drag above military thrust).
        let s = fly(&m, s0, AirControl { speed: 450.0 * KT, alt: 3000.0, hdg: PI * 0.99, n: 9.0 }, 4.0);
        assert!(s.v < s0.v, "{} → {}", s0.v / KT, s.v / KT);
    }

    #[test]
    fn out_of_fuel_glides_down() {
        let m = fighter();
        let s0 = AirState { v: 470.0 * KT, h: 5000.0, hdg: 0.0, fuel: 0.0, vs: 0.0, turn: 0.0 };
        let s = fly(&m, s0, AirControl { speed: 470.0 * KT, alt: 5000.0, hdg: 0.0, n: 9.0 }, 60.0);
        assert!(s.h < 4500.0 && s.fuel == 0.0);
    }

    #[test]
    fn wind_triangle() {
        // 100 m/s north with a 20 m/s wind from the west (blowing east): heading left of north.
        let h = wind_correction(0.0, 100.0, (20.0, 0.0));
        assert!(angle_diff(0.0, h) < 0.0);
        let (course, gs) = track(ground_velocity(100.0, h, 0.0, (20.0, 0.0)));
        assert!(angle_diff(0.0, course).abs() < 1e-9 && (gs - sqrt(100.0 * 100.0 - 400.0)).abs() < 1e-6);
    }

    #[test]
    fn helicopter_hovers_and_cruises() {
        let m = AirModel::fit(Wing::Rotary, &[BandInput { lo: 0.0, hi: 3600.0, has_flank: false,
            rows: vec![(60.0 * KT, 6.5 / 60.0), (110.0 * KT, 8.0 / 60.0), (135.0 * KT, 10.5 / 60.0)] }], None, 8000.0, 2000.0, 3.0).unwrap();
        let s0 = AirState { v: 0.0, h: 100.0, hdg: 0.0, fuel: 2000.0, vs: 0.0, turn: 0.0 };
        let s = fly(&m, s0, AirControl { speed: 110.0 * KT, alt: 300.0, hdg: 1.0, n: 9.0 }, 60.0);
        assert!((s.v - 110.0 * KT).abs() < 0.5 && (s.h - 300.0).abs() < 20.0);
        assert!((step(&m, &s, &AirControl { speed: 110.0 * KT, alt: 300.0, hdg: 1.0, n: 9.0 }, 0.1).1.flow * 60.0 - 8.0).abs() < 0.05);
    }
}
