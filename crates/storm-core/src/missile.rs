//! Missile kinematics (lot P5.3, decision 1c of lot P5): a point-mass energy model calibrated on
//! known ranges.
//!
//! - Thrust by phase: a rocket burns for `burn` seconds at constant thrust while its mass falls
//!   linearly to the burnout mass, then coasts. An air-breathing missile (turbojet, ramjet) is
//!   boosted to the cruise speed of its imported speed table, then its engine holds that speed as long
//!   as its impulse budget lasts (thrust work at constant specific impulse), then it glides.
//! - Drag: zero-lift drag with a generic Mach curve scaled by `k_drag`, plus induced drag from
//!   the load factor: energy is lost in turns. The available load factor falls with dynamic
//!   pressure: a slow missile high up cannot manoeuvre.
//! - A missile is spent when its speed falls below `v_min` (it can no longer manoeuvre onto a
//!   target), when it hits the surface, or at its maximum flight time.
//! - Calibration (`calibrate`): the rocket thrust is set so the burnout speed at the reference
//!   launch matches the imported speed table at that altitude, then `k_drag` (rockets) or the impulse
//!   budget (air-breathers) so the kinematic range at the reference launch matches the target
//!   range (published, else imported). Both use the same integrator as the engine (`step`, 0.1 s).
//!
//! All functions are pure and use `crate::math` only (bit-identical across platforms).

use crate::math;
use serde::{Deserialize, Serialize};

pub const G: f64 = 9.80665;
/// Integration step (s), the engine's 10 Hz munition schedule.
pub const DT: f64 = 0.1;

/// Standard atmosphere up to 32 km: (speed of sound m/s, density kg/m³), read in a table every
/// 10 m with linear interpolation (lot P10.75: the missile step asks for it ten times a second
/// per munition in flight; relative error under 1e-6 against `atmosphere_exact`).
pub fn atmosphere(h: f64) -> (f64, f64) {
    const STEP: f64 = 10.0;
    const LO: f64 = -500.0;
    const N: usize = 3251; // (32 000 + 500) / 10 + 1
    static TABLE: std::sync::OnceLock<Vec<(f64, f64)>> = std::sync::OnceLock::new();
    let t = TABLE.get_or_init(|| (0..N).map(|i| atmosphere_exact(LO + i as f64 * STEP)).collect());
    let x = (h.clamp(LO, 32_000.0) - LO) / STEP;
    let i = (x as usize).min(N - 2);
    let f = x - i as f64;
    let (a0, r0) = t[i];
    let (a1, r1) = t[i + 1];
    (a0 + f * (a1 - a0), r0 + f * (r1 - r0))
}

/// Standard atmosphere computed directly (the table's source).
pub fn atmosphere_exact(h: f64) -> (f64, f64) {
    const R: f64 = 287.053;
    let h = h.clamp(-500.0, 32_000.0);
    let (t, p) = if h <= 11_000.0 {
        let t = 288.15 - 0.0065 * h;
        (t, 101_325.0 * math::pow(t / 288.15, 5.255_88))
    } else if h <= 20_000.0 {
        (216.65, 22_632.06 * math::exp(-G / (R * 216.65) * (h - 11_000.0)))
    } else {
        let t = 216.65 + 0.001 * (h - 20_000.0);
        (t, 5_474.89 * math::pow(t / 216.65, -34.163_2))
    };
    (math::sqrt(1.4 * R * t), p / (R * t))
}

/// Generic zero-lift drag coefficient of a missile body by Mach number (transonic rise, then a
/// slow fall), before the per-weapon scale `k_drag`.
pub fn cd_shape(mach: f64) -> f64 {
    let m = mach.max(0.0);
    let rise = 0.40 * math::exp(-((m - 1.1) / 0.35) * ((m - 1.1) / 0.35));
    let base = if m < 1.1 { 0.30 } else { 0.25 + 0.20 * 1.1 / m };
    base + rise
}

/// Speed by altitude band (m, m, m/s), from the imported speed table.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Band { pub alt_min: f64, pub alt_max: f64, pub speed: f64 }

/// Speed of the band containing `h` (nearest band outside); 0 for an empty table.
pub fn table_speed(table: &[Band], h: f64) -> f64 {
    let mut best = (f64::INFINITY, 0.0);
    for b in table {
        let d = if h < b.alt_min { b.alt_min - h } else if h > b.alt_max { h - b.alt_max } else { 0.0 };
        if d < best.0 { best = (d, b.speed); }
    }
    best.1
}

/// Air-breathing sustainer: holds the table speed while its impulse budget (N·s) lasts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sustain { pub budget: f64, pub table: Vec<Band> }

/// Calibrated kinematic parameters of a missile.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Params {
    /// Launch and burnout masses (kg), boost time (s) and boost thrust (N).
    pub mass0: f64,
    pub mass_bo: f64,
    pub burn: f64,
    pub thrust: f64,
    /// Reference area (m², body cross-section).
    pub area: f64,
    /// Scale of the zero-lift drag curve; induced drag factor.
    pub k_drag: f64,
    pub k_induced: f64,
    /// Normal force coefficient at the highest usable incidence (on `area`), structural limit (g).
    pub cn_max: f64,
    pub n_max: f64,
    /// Speed below which the missile is spent (m/s).
    pub v_min: f64,
    pub sustain: Option<Sustain>,
}

/// Flight state along the trajectory (position is kept by the caller).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct State {
    /// Speed (m/s), flight path angle and heading (rad), altitude (m), time since launch (s),
    /// impulse spent by the sustainer (N·s).
    pub v: f64,
    pub gamma: f64,
    pub psi: f64,
    pub h: f64,
    pub t: f64,
    pub impulse: f64,
}

impl Params {
    pub fn mass(&self, t: f64) -> f64 {
        if t >= self.burn || self.burn <= 0.0 { self.mass_bo } else { self.mass0 + (self.mass_bo - self.mass0) * t / self.burn }
    }
    /// Load factor available at a dynamic pressure, within the structural limit.
    pub fn n_available(&self, q: f64, m: f64) -> f64 { (q * self.area * self.cn_max / (m * G)).min(self.n_max) }
}

/// One integration step with commanded accelerations normal to the velocity: `a_v` in the
/// vertical plane (up positive, gravity not included) and `a_h` horizontal (right positive).
/// Returns the new state and the horizontal distance flown.
pub fn step(p: &Params, s: &State, a_v: f64, a_h: f64, dt: f64) -> (State, f64) {
    let (a, rho) = atmosphere(s.h);
    let v = s.v.max(1.0);
    let q = 0.5 * rho * v * v;
    let m = p.mass(s.t);
    // Lift: commanded normal acceleration plus gravity compensation, within the available load factor.
    let (cg, sg) = (math::cos(s.gamma), math::sin(s.gamma));
    let mut lv = a_v + G * cg;
    let mut lh = a_h;
    let n_req = math::sqrt(lv * lv + lh * lh) / G;
    let n_av = p.n_available(q, m);
    if n_req > n_av && n_req > 0.0 { let f = n_av / n_req; lv *= f; lh *= f; }
    let lift = m * math::sqrt(lv * lv + lh * lh);
    let drag = q * p.area * p.k_drag * cd_shape(v / a) + p.k_induced * lift * lift / (q * p.area).max(1.0);
    // Thrust: boost, then the sustainer holds the table speed while its budget lasts.
    let mut impulse = s.impulse;
    let thrust = if s.t < p.burn { p.thrust } else if let Some(su) = &p.sustain {
        if impulse < su.budget {
            let target = table_speed(&su.table, s.h);
            let want = drag + m * G * sg + m * (target - v) / 2.0;
            let tmax = 3.0 * q * p.area * p.k_drag * cd_shape(target / a).max(0.05) + m * G;
            let t = want.clamp(0.0, tmax).min((su.budget - impulse) / dt);
            impulse += t * dt;
            t
        } else { 0.0 }
    } else { 0.0 };
    let dv = (thrust - drag) / m - G * sg;
    let nv = (s.v + dv * dt).max(0.0);
    // Below 50 m/s (leaving the launcher) the missile keeps its launch attitude; a slow loitering
    // munition (lot P10.88 bis) steers from its own minimum speed.
    let steer = if p.v_min > 0.0 { p.v_min.min(50.0) } else { 50.0 };
    let (gamma, psi) = if s.v < steer { (s.gamma, s.psi) } else {
        ((s.gamma + (lv - G * cg) / v * dt).clamp(-1.55, 1.55), math::wrap_tau(s.psi + lh / (v * cg.max(0.05)) * dt))
    };
    let vm = 0.5 * (s.v + nv);
    let horiz = vm * math::cos(gamma) * dt;
    let h = s.h + vm * math::sin(gamma) * dt;
    (State { v: nv, gamma, psi, h, t: s.t + dt, impulse }, horiz)
}

/// Glider (lot P10.87): no thrust, no burn, no sustainer.
pub fn is_glider(p: &Params) -> bool { p.thrust == 0.0 && p.burn == 0.0 && p.sustain.is_none() }

/// Free-fall bomb (lot P10.87 bis): a glider without wings, marked by `v_min == 0`. It flies a
/// ballistic arc (no lift) and only steers with its fins once its target is within that arc.
pub fn is_faller(p: &Params) -> bool { is_glider(p) && p.v_min == 0.0 }

/// Vertical command of a free-fall bomb: no lift, gravity alone bends its path.
pub fn fall_command(s: &State) -> f64 { -G * math::cos(s.gamma) }

/// Horizontal distance a free-fall bomb still covers from its state down to the altitude `h_ground`.
pub fn fall_range(p: &Params, s: &State, h_ground: f64) -> f64 {
    let mut s = *s;
    let mut x = 0.0;
    while s.h > h_ground && s.t < T_MAX {
        let (ns, dx) = step(p, &s, fall_command(&s), 0.0, DT);
        x += dx;
        s = ns;
    }
    x
}

/// Time a glider released below its minimum speed has to dive and gather speed (s), lot P10.92.
pub const GLIDE_PICKUP_S: f64 = 45.0;

/// Minimum speed of a glider as a fraction of its glide speed: below it, it can no longer steer.
pub const GLIDE_VMIN: f64 = 0.5;

/// Vertical command of a glider: it holds its glide speed (the release speed of its calibration,
/// `v_min / GLIDE_VMIN`) by pitching down when slow and up when fast, which settles on the descent
/// angle where drag balances the weight component, the longest glide for its drag.
pub fn glide_command(p: &Params, s: &State) -> f64 {
    let v_glide = p.v_min / GLIDE_VMIN;
    let gamma_d = (0.01 * (s.v - v_glide)).clamp(-0.6, 0.1);
    1.5 * s.v.max(50.0) * (gamma_d - s.gamma)
}

/// Vertical command holding an altitude: a vertical speed proportional to the error, limited to
/// a 24° climb and a 30° descent, followed with a 1.25 s time constant.
pub fn hold_altitude(s: &State, h_cmd: f64) -> f64 {
    let vs = s.v * math::sin(s.gamma);
    let vs_des = (0.1 * (h_cmd - s.h)).clamp(-0.5 * s.v, 0.4 * s.v);
    0.8 * (vs_des - vs)
}

/// Flight profile against a surface or land target: cruise altitude (0: the launch altitude),
/// then from `terminal_range` to the aim the terminal altitude (sea-skimming run), and the final
/// dive onto the aim.
/// Against an air target the missile flies proportional navigation in three dimensions.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profile { pub cruise_alt: f64, pub terminal_alt: f64, pub terminal_range: f64 }

/// The missile can no longer reach anything: a rocket after its boost below `v_min`; an
/// air-breathing missile once its fuel is spent and it falls below 85 % of its cruise speed
/// (it does not glide on), or below `v_min`.
pub fn spent(p: &Params, s: &State) -> bool {
    if s.t <= p.burn + 1.0 { return false; }
    // A glide bomb released slower than its glide speed (from a slow drone) first dives to gather
    // speed (lot P10.92): it is lost only once it has had the time to (45 s).
    if is_glider(p) && s.t <= GLIDE_PICKUP_S { return false; }
    if s.v < p.v_min { return true; }
    match &p.sustain {
        Some(su) => s.impulse >= su.budget * 0.999_999 && s.v < 0.85 * table_speed(&su.table, s.h),
        None => false,
    }
}

/// Reference launch used for calibration: launch altitude and speed, initial flight path angle,
/// target altitude and closing speed (head-on).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reference { pub h_launch: f64, pub v_launch: f64, pub gamma0: f64, pub h_target: f64, pub v_target: f64 }

/// Maximum flight time considered (s): twenty hours, enough for a long-range one-way attack
/// drone (2 500 km at 51 m/s is 49 000 s, lot P10.88 bis; three hours before, enough for a
/// subsonic cruise missile: 1 600 km at 245 m/s is 6 500 s).
pub const T_MAX: f64 = 72_000.0;

/// Kinematic launch range at the reference: horizontal distance flown along the profile, until
/// the missile is spent or reaches a target `total` metres away, plus the distance the head-on
/// target closes meanwhile. With `total` infinite, the full kinematic range. The altitude held is
/// the profile's (cruise, then terminal over the last `terminal_range`), or the target's when the
/// profile has no cruise altitude (air targets).
pub fn profile_range(p: &Params, r: &Reference, prof: &Profile, total: f64) -> f64 {
    let mut s = State { v: r.v_launch.max(1.0), gamma: r.gamma0, psi: 0.0, h: r.h_launch, t: 0.0, impulse: 0.0 };
    let mut x = 0.0;
    while s.t < T_MAX {
        let to_go = total - x - r.v_target * s.t;
        if to_go <= 0.0 { return total; }
        let h_cmd = if to_go <= prof.terminal_range { prof.terminal_alt } else if prof.cruise_alt > 0.0 { prof.cruise_alt } else { r.h_target };
        let a_v = if is_faller(p) { fall_command(&s) } else if is_glider(p) { glide_command(p, &s) } else { hold_altitude(&s, h_cmd) };
        let (ns, dx) = step(p, &s, a_v, 0.0, DT);
        x += dx;
        s = ns;
        if s.h < 0.0 || spent(p, &s) { break; }
    }
    (x + r.v_target * s.t).min(total)
}

/// Time of flight (s) along the profile to a fixed target `total` metres away (point 7.15, the
/// launch time of a coordinated strike), with the speed at arrival; None when the missile is spent
/// or falls before. The same altitude commands as `profile_range`, the target standing still.
pub fn profile_time(p: &Params, r: &Reference, prof: &Profile, total: f64) -> Option<(f64, f64)> {
    let mut s = State { v: r.v_launch.max(1.0), gamma: r.gamma0, psi: 0.0, h: r.h_launch, t: 0.0, impulse: 0.0 };
    let mut x = 0.0;
    while s.t < T_MAX {
        let to_go = total - x;
        if to_go <= 0.0 { return Some((s.t, s.v)); }
        let h_cmd = if to_go <= prof.terminal_range { prof.terminal_alt } else if prof.cruise_alt > 0.0 { prof.cruise_alt } else { r.h_target };
        let a_v = if is_faller(p) { fall_command(&s) } else if is_glider(p) { glide_command(p, &s) } else { hold_altitude(&s, h_cmd) };
        let (ns, dx) = step(p, &s, a_v, 0.0, DT);
        // The last step is cut where the target is reached.
        if dx >= to_go && dx > 0.0 { return Some((s.t + DT * to_go / dx, ns.v)); }
        x += dx;
        s = ns;
        if s.h < 0.0 || spent(p, &s) { return None; }
    }
    None
}

/// Longest launch range along the profile at which the missile still reaches its target (m):
/// the terminal run starts `terminal_range` before the target, wherever it is.
pub fn reach(p: &Params, r: &Reference, prof: &Profile) -> f64 {
    if prof.terminal_range <= 0.0 { return kinematic_range(p, r); }
    let hi = 3.0 * profile_range(p, r, &Profile { terminal_range: 0.0, ..*prof }, f64::INFINITY).max(1.0);
    // Bisection down to 5 m (lot P10.75), not a fixed 40 halvings: the launch decision rounds far
    // coarser, and each try flies the whole profile.
    let iters = (math::ln(hi.max(10.0) / 5.0) / math::ln(2.0)).ceil().clamp(1.0, 40.0) as u32;
    solve(0.0, hi, 0.5, true, iters, &mut |range| if profile_range(p, r, prof, range) >= range - 1.0 { 0.0 } else { 1.0 })
}

/// Full kinematic range at the reference, holding the target altitude.
pub fn kinematic_range(p: &Params, r: &Reference) -> f64 {
    profile_range(p, r, &Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, f64::INFINITY)
}

/// Highest speed reached during the boost at the reference.
fn burnout_speed(p: &Params, r: &Reference) -> f64 {
    let mut s = State { v: r.v_launch.max(1.0), gamma: r.gamma0, psi: 0.0, h: r.h_launch, t: 0.0, impulse: 0.0 };
    let mut best = s.v;
    let end = p.burn + if p.sustain.is_some() { 0.0 } else { 0.5 };
    while s.t < end {
        s = step(p, &s, hold_altitude(&s, r.h_target), 0.0, DT).0;
        best = best.max(s.v);
    }
    best
}

/// Motor family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Motor {
    Rocket,
    AirBreathing,
    /// No motor (lot P10.87): a guided bomb with a glide kit, released at altitude and speed, that
    /// trades height for range at its release speed.
    Glide,
    /// No motor and no wings (lot P10.87 bis): a guided free-fall bomb. Not calibrated: its range
    /// is the ballistic arc from its release, with the template drag.
    Fall,
}

/// What calibration starts from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spec {
    pub mass0: f64,
    pub diameter: f64,
    pub motor: Motor,
    /// Boost time (s) when published or given in the imported source.
    pub burn: Option<f64>,
    pub table: Vec<Band>,
    pub target_range: f64,
    pub reference: Reference,
    /// Profile flown (surface and land targets); no cruise altitude for air targets.
    pub profile: Profile,
}

/// Result of a calibration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Calibration {
    pub params: Params,
    /// Range reached at the reference (m), equal to the target unless a bound was hit.
    pub achieved: f64,
    /// Burnout speed reached at the reference (m/s) and the table speed aimed at.
    pub burnout: f64,
    pub burnout_target: f64,
}

/// Template parameters of a missile before calibration.
pub fn template(spec: &Spec) -> Params {
    let m0 = spec.mass0.max(1.0);
    let pf = if m0 < 150.0 { 0.30 } else if m0 < 500.0 { 0.35 } else { 0.45 };
    let burn = spec.burn.filter(|b| *b > 0.0).unwrap_or(match spec.motor {
        Motor::Rocket => (3.0 + 3.0 * math::ln(m0 / 60.0)).clamp(2.0, 20.0),
        Motor::AirBreathing => 3.0,
        Motor::Glide | Motor::Fall => 0.0,
    });
    let vmax = spec.table.iter().map(|b| b.speed).fold(0.0, f64::max);
    let (mass_bo, sustain) = match spec.motor {
        Motor::Rocket => (m0 * (1.0 - pf), None),
        Motor::AirBreathing => (m0 * 0.9, Some(Sustain { budget: 0.0, table: spec.table.clone() })),
        Motor::Glide | Motor::Fall => (m0, None),
    };
    let r = 0.5 * spec.diameter.max(0.05);
    let area = math::PI * r * r;
    // A slow winged munition (lot P10.88 bis: loitering munition, one-way attack drone) lifts on its
    // wings, not on its body: the lifting area is scaled up to pull 3 g at its table speed at sea
    // level, and the induced drag down by the same factor (same lift on a larger area). A missile
    // already pulls that on its body below Mach 0.5 or so: unchanged.
    let q_ref = 0.5 * 1.225 * vmax * vmax;
    let cn_max = if q_ref > 0.0 { 15.0_f64.max(3.0 * m0 * G / (q_ref * area)) } else { 15.0 };
    Params { mass0: m0, mass_bo, burn, thrust: 0.0, area, k_drag: 1.0, k_induced: 0.03 * 15.0 / cn_max,
        cn_max, n_max: if m0 < 300.0 { 35.0 } else { 25.0 },
        v_min: if spec.motor == Motor::Fall { 0.0 } else if spec.motor == Motor::Glide { GLIDE_VMIN * vmax.max(100.0) } else if vmax > 450.0 { 300.0 } else { 0.6 * if vmax < 100.0 { vmax.max(1.0) } else { vmax } }, sustain }
}

/// Bisection on a monotonic function: the x in [lo, hi] where f(x) crosses `target`.
fn solve(mut lo: f64, mut hi: f64, target: f64, increasing: bool, iters: u32, f: &mut dyn FnMut(f64) -> f64) -> f64 {
    for _ in 0..iters {
        let mid = 0.5 * (lo + hi);
        let up = f(mid) < target;
        if up == increasing { lo = mid } else { hi = mid }
    }
    0.5 * (lo + hi)
}

/// Calibrate a missile on its target range at the reference launch (see the module comment).
pub fn calibrate(spec: &Spec) -> Calibration {
    let mut p = template(spec);
    let r = spec.reference;
    let v_target = table_speed(&spec.table, r.h_launch).max(r.v_launch + 50.0);
    // Boost thrust: burnout speed at the reference equals the table speed (drag included, so it
    // depends on k_drag: solved again for each k_drag tried).
    let fit_thrust = |p: &mut Params| {
        let m0 = p.mass0;
        let mut q = p.clone();
        p.thrust = solve(0.0, 400.0 * m0 * G, v_target, true, 40, &mut |t| { q.thrust = t; burnout_speed(&q, &r) });
    };
    match spec.motor {
        Motor::Rocket => {
            // Range falls as drag grows: bisection on log k_drag.
            let mut best = p.clone();
            let lk = solve(math::ln(0.02), math::ln(50.0), spec.target_range - 1.0, false, 30, &mut |lk| {
                let mut q = p.clone();
                q.k_drag = math::exp(lk);
                fit_thrust(&mut q);
                let range = profile_range(&q, &r, &spec.profile, spec.target_range);
                best = q;
                range
            });
            p = best;
            p.k_drag = math::exp(lk);
            fit_thrust(&mut p);
        }
        Motor::Glide => {
            // No thrust: the glide range falls as drag grows, bisection on log k_drag.
            let lk = solve(math::ln(0.02), math::ln(50.0), spec.target_range - 1.0, false, 30, &mut |lk| {
                let mut q = p.clone();
                q.k_drag = math::exp(lk);
                profile_range(&q, &r, &spec.profile, spec.target_range)
            });
            p.k_drag = math::exp(lk);
        }
        Motor::Fall => {}
        Motor::AirBreathing => {
            fit_thrust(&mut p);
            // Range grows with the impulse budget.
            let b = solve(0.0, 1.0e11, spec.target_range - 1.0, true, 60, &mut |b| {
                let mut q = p.clone();
                if let Some(s) = q.sustain.as_mut() { s.budget = b; }
                profile_range(&q, &r, &spec.profile, spec.target_range)
            });
            if let Some(s) = p.sustain.as_mut() { s.budget = b; }
        }
    }
    let achieved = reach(&p, &r, &spec.profile);
    let burnout = burnout_speed(&p, &r);
    Calibration { params: p, achieved, burnout, burnout_target: v_target }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn amraam() -> Spec {
        let kt = 1852.0 / 3600.0;
        Spec { mass0: 161.5, diameter: 0.178, motor: Motor::Rocket, burn: Some(7.75),
            table: vec![Band { alt_min: 0.0, alt_max: 3657.6, speed: 1620.0 * kt }, Band { alt_min: 3657.6, alt_max: 7315.2, speed: 1770.0 * kt },
                        Band { alt_min: 7315.2, alt_max: 10972.8, speed: 2180.0 * kt }, Band { alt_min: 10972.8, alt_max: 24384.0, speed: 2500.0 * kt }],
            target_range: 120_000.0,
            reference: Reference { h_launch: 10_000.0, v_launch: 250.0, gamma0: 0.0, h_target: 10_000.0, v_target: 250.0 },
            profile: Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 } }
    }

    /// A guided bomb with a glide kit (lot P10.87): calibrated on its range from the release
    /// altitude, it glides less far released lower.
    #[test]
    fn a_glide_bomb_trades_height_for_range() {
        let r = |h: f64| Reference { h_launch: h, v_launch: 250.0, gamma0: 0.0, h_target: 0.0, v_target: 0.0 };
        let spec = Spec { mass0: 129.0, diameter: 0.19, motor: Motor::Glide, burn: None,
            table: vec![Band { alt_min: -100.0, alt_max: 30_000.0, speed: 250.0 }], target_range: 110_000.0,
            reference: r(12_000.0), profile: Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 } };
        let c = calibrate(&spec);
        assert!(is_glider(&c.params));
        assert!((c.achieved - 110_000.0).abs() < 3_000.0, "{}", c.achieved);
        let low = kinematic_range(&c.params, &r(3_000.0));
        assert!(low < 0.4 * c.achieved && low > 10_000.0, "{low}");
    }

    /// A guided free-fall bomb (lot P10.87 bis), KAB-500 class: its range is its ballistic arc,
    /// some ten kilometres from 5 000 m at 1 150 km/h, far less from low and slow.
    #[test]
    fn a_free_fall_bomb_goes_as_far_as_its_arc() {
        let r = |h: f64, v: f64| Reference { h_launch: h, v_launch: v, gamma0: 0.0, h_target: 0.0, v_target: 0.0 };
        let spec = Spec { mass0: 525.0, diameter: 0.4, motor: Motor::Fall, burn: None,
            table: vec![Band { alt_min: -100.0, alt_max: 30_000.0, speed: 319.4 }], target_range: 0.0,
            reference: r(5_000.0, 319.4), profile: Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 } };
        let c = calibrate(&spec);
        assert!(is_faller(&c.params));
        // Vacuum arc: 319.4 m/s × √(2 × 5 000 / 9.81) = 10.2 km; drag takes some of it.
        assert!(c.achieved > 6_000.0 && c.achieved < 10_200.0, "{}", c.achieved);
        let s = State { v: 319.4, gamma: 0.0, psi: 0.0, h: 5_000.0, t: 0.0, impulse: 0.0 };
        assert!((fall_range(&c.params, &s, 0.0) - c.achieved).abs() < 50.0);
        assert!(kinematic_range(&c.params, &r(500.0, 139.0)) < 0.2 * c.achieved);
    }

    /// A slow winged loitering munition (lot P10.88 bis), Lancet-3 class: 12 kg, 110 km/h, launched
    /// from the ground; it lifts on its wings and flies its published 40 km.
    #[test]
    fn a_slow_loitering_munition_flies_its_range() {
        let spec = Spec { mass0: 12.0, diameter: 0.086, motor: Motor::AirBreathing, burn: None,
            table: vec![Band { alt_min: -100.0, alt_max: 30_000.0, speed: 30.56 }], target_range: 40_000.0,
            reference: Reference { h_launch: 10.0, v_launch: 0.0, gamma0: 0.2, h_target: 0.0, v_target: 0.0 },
            profile: Profile { cruise_alt: 50.0, terminal_alt: 10.0, terminal_range: 10_000.0 } };
        let c = calibrate(&spec);
        assert!(c.params.cn_max > 15.0 && c.params.v_min < 30.0);
        assert!((c.achieved - 40_000.0).abs() < 1_000.0, "{}", c.achieved);
    }

    #[test]
    fn atmosphere_reference_points() {
        let (a0, r0) = atmosphere(0.0);
        assert!((a0 - 340.3).abs() < 0.5 && (r0 - 1.225).abs() < 0.002);
        let (a11, r11) = atmosphere(11_000.0);
        assert!((a11 - 295.1).abs() < 0.5 && (r11 - 0.3639).abs() < 0.002);
        assert!((atmosphere(25_000.0).1 - 0.0395).abs() < 0.002);
    }

    #[test]
    fn atmosphere_table_matches_the_direct_computation() {
        let mut h = -500.0;
        while h <= 32_000.0 {
            let (a, r) = atmosphere(h);
            let (ae, re) = atmosphere_exact(h);
            assert!((a - ae).abs() / ae < 1e-6 && (r - re).abs() / re < 1e-5, "h = {h}");
            h += 3.7;
        }
    }

    #[test]
    fn a_calibrated_rocket_meets_its_range_and_burnout_speed_and_loses_range_low_and_slow() {
        let c = calibrate(&amraam());
        assert!((c.achieved / 120_000.0 - 1.0).abs() < 0.01, "{c:?}");
        assert!((c.burnout - c.burnout_target).abs() < 5.0, "{c:?}");
        // Same missile fired at sea level from a slow aircraft: far shorter (thick air).
        let low = kinematic_range(&c.params, &Reference { h_launch: 1_000.0, v_launch: 150.0, gamma0: 0.0, h_target: 1_000.0, v_target: 250.0 });
        assert!(low < 0.5 * c.achieved, "{low}");
        // Fired at a target flying away (tail chase): the range shrinks a lot more.
        let tail = kinematic_range(&c.params, &Reference { h_launch: 10_000.0, v_launch: 250.0, gamma0: 0.0, h_target: 10_000.0, v_target: -250.0 });
        assert!(tail < 0.6 * c.achieved, "{tail}");
    }

    #[test]
    fn an_air_breathing_missile_flies_further_high_than_low() {
        let kt = 1852.0 / 3600.0;
        // Kh-31A class: 610 kg, rocket-ramjet; 70 km launched at 15 km (published).
        let spec = Spec { mass0: 610.0, diameter: 0.36, motor: Motor::AirBreathing, burn: None,
            table: vec![Band { alt_min: 0.0, alt_max: 3657.6, speed: 1610.0 * kt }, Band { alt_min: 3657.6, alt_max: 7315.2, speed: 1680.0 * kt },
                        Band { alt_min: 7315.2, alt_max: 10972.8, speed: 1870.0 * kt }, Band { alt_min: 10972.8, alt_max: 24384.0, speed: 2000.0 * kt }],
            target_range: 70_000.0,
            reference: Reference { h_launch: 15_000.0, v_launch: 250.0, gamma0: 0.0, h_target: 15_000.0, v_target: 0.0 },
            profile: Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 } };
        let c = calibrate(&spec);
        assert!((c.achieved / 70_000.0 - 1.0).abs() < 0.01, "{c:?}");
        let at = |h: f64| kinematic_range(&c.params, &Reference { h_launch: h, v_launch: 250.0, gamma0: 0.0, h_target: h, v_target: 0.0 });
        let (r10, r5) = (at(10_000.0), at(5_000.0));
        assert!(r10 < c.achieved && r5 < r10, "{r10} {r5}");
    }
}
