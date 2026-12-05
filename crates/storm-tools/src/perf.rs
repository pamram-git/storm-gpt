//! perf-aircraft-v1: performance tables of a jet aircraft from published values (lot P10.3).
//!
//! The engine's flight model is fitted on tables of speed and fuel flow by altitude band and
//! throttle (see `storm_core::flight`). For the reconstructed base those tables are produced here
//! from public data only, by a drag polar `D = q·S·CD0 + k·W²/(q·S)`:
//!
//! - `k = 1/(π·e·A)`, aspect ratio `A = b²/S` from the published span and wing area, Oswald
//!   factor `e = 0.8` (usual conceptual-design value);
//! - `CD0` of each band is fitted so that the published afterburning (or, without afterburner,
//!   military) thrust, lapsed with density like the engine's flight model, balances the drag at
//!   the published top speed of that altitude (sea-level and altitude figures, linear in between
//!   up to 11 000 m; without a sea-level figure, Mach 1.2 at sea level for an aircraft that is
//!   supersonic at altitude);
//! - subsonic drag: half the supersonic `CD0` when the top speed of the band is above Mach 1.2
//!   (wave drag roughly doubles the zero-lift drag of a fighter);
//! - rows: loiter at the minimum-drag speed, cruise at 3^¼ times that speed (best range of a
//!   jet), full power where military thrust balances drag (at most Mach 0.95 for an aircraft
//!   without published supercruise), flank at the top speed with afterburner;
//! - fuel flow = drag × published specific consumption (dry up to full power, afterburning at
//!   flank).
//!
//! The ferry range of the fitted model is then compared with the published range on internal
//! fuel when there is one, and the flows scaled to match it (the factor is reported).

use storm_core::flight::{density, isa, thrust_scale, G};
use storm_core::math::{pow, sqrt};
use storm_data::{Engine, EngineKind, Performance, Throttle};

pub const MODEL: &str = "perf-aircraft-v1";

/// Propeller aircraft (piston engine) from published speed, endurance and ferry range.
pub const PROP_MODEL: &str = "perf-propeller-v1";

/// perf-propeller-v1. Speeds: loiter 0.45, cruise (best range) 0.6 and full power 1.0 times the
/// published maximum speed (lot M13, point 2.18: the published cruise speed when there is one,
/// above the loiter speed and at most 85 % of the top speed; the Tu-95MS cruised at 555 km/h for
/// 710 published), the usual ratios of a propeller aircraft between the speed of
/// minimum power, the speed of minimum drag and the top speed. Fuel flows: loiter = fuel /
/// published endurance; cruise = fuel x cruise speed / published ferry range; full power = cruise
/// flow x (top / cruise speed)^3 (power grows as the cube of the speed). Thrust at top speed =
/// 0.7 (propeller efficiency) x shaft power / top speed. One band from sea level to the ceiling.
/// Ferry recalibration (lot M15, point 2.18): the flows above are averages over a ferry flown at
/// the cruise row from take-off, while the flight model climbs from 300 m to the band's reference
/// altitude (half the ceiling) at full power, with flows that grow with air density below it (the
/// MQ-9A burnt 48 % of its fuel in that climb and flew 1 390 km for 1 852 published). The ferry
/// range of the flight model (`storm_scenario::models::best_range`, no reserve) is therefore
/// compared with the published one, and the cruise and full-power flows scaled until they agree
/// (`scale_cruise`); the loiter row, set on the published endurance, is kept. When the published
/// cruise speed is close to the loiter speed, the loiter row bounds the range and a gap remains
/// (reported beyond 10 %).
/// Published inputs of perf-propeller-v1 (SI units).
#[derive(Clone, Copy)]
pub struct PropInputs { pub power: f64, pub fuel: f64, pub v_max: f64, pub endurance: f64, pub ferry: f64, pub ceiling: f64, pub v_cruise: Option<f64> }

pub fn propeller(key: &str, name: &str, kind: EngineKind, count: u32, i: &PropInputs) -> Engine {
    let PropInputs { power, fuel, v_max, endurance, ferry, ceiling, v_cruise } = *i;
    let vl = 0.45 * v_max;
    // A published cruise above 85 % of the top speed is a maximum cruise (transports), not the
    // speed of best range that the row stands for: the usual 0.6 is kept then.
    let vc = v_cruise.filter(|c| *c > vl && *c <= 0.85 * v_max).unwrap_or(0.6 * v_max);
    let fc = fuel * vc / ferry;
    let rows = [(Throttle::Loiter, vl, fuel / endurance), (Throttle::Cruise, vc, fc), (Throttle::Full, v_max, fc * pow(v_max / vc, 3.0))];
    Engine {
        key: key.to_string(), name: name.to_string(), kind, count,
        thrust_military: Some(0.7 * power * f64::from(count) / v_max), thrust_afterburner: None, sfc_military: None, sfc_afterburner: None,
        performance: rows.iter().map(|&(throttle, speed, consumption)| Performance { alt_min: 0.0, alt_max: ceiling, throttle, speed, consumption }).collect(),
    }
}
/// Cruise and full-power flows of a perf-propeller-v1 engine `base` scaled by `k` (ferry
/// recalibration), the full-power flow at least the cruise flow.
pub fn scale_cruise(base: &Engine, k: f64) -> Engine {
    let mut e = base.clone();
    e.performance[1].consumption = base.performance[1].consumption * k;
    e.performance[2].consumption = (base.performance[2].consumption * k).max(e.performance[1].consumption);
    e
}

/// Ferry recalibration of a perf-propeller-v1 engine: `range` gives the ferry range (m) of the
/// flight model for an engine. Six passes of `k *= range / published` (range is close to inversely
/// proportional to the flows). Returns the engine, the range before, the factor and the range after.
pub fn calibrate_ferry(raw: &Engine, published: f64, range: impl Fn(&Engine) -> Option<f64>) -> Option<(Engine, f64, f64, f64)> {
    let before = range(raw).filter(|r| *r > 0.0)?;
    let (mut k, mut eng, mut after) = (1.0, raw.clone(), before);
    for _ in 0..6 {
        k *= after / published;
        eng = scale_cruise(raw, k);
        after = range(&eng).unwrap_or(after);
    }
    Some((eng, before, k, after))
}

/// Battery-electric propeller aircraft (lot P17, point 24.7).
pub const ELECTRIC_MODEL: &str = "perf-electric-v1";

/// perf-electric-v1: the rows of perf-propeller-v1 with the battery energy (J) in place of the
/// fuel, so that the flows are electrical powers (W) drawn from a lithium-ion store: loiter =
/// energy / published endurance at 0.45 v_max, cruise = energy x cruise speed / ferry range, full
/// power = cruise power x (top / cruise speed)^3. The store does not get lighter as it empties
/// (the flight model is told so). Thrust at top speed = 0.7 (propeller) x shaft power / top speed,
/// the shaft power being the published motor power, else 0.85 (motor and controller, as
/// air-battery-v1) x the electrical power of the full-power row. One band up to the ceiling.
/// Ferry recalibration (point 25.2): as perf-propeller-v1, the cruise and full-power powers are
/// scaled by `calibrate_ferry` until the flight model flies the published ferry range (the
/// compiler does it, `fit_electric`); the loiter row and the thrust are kept.
#[derive(Clone, Copy)]
pub struct ElecInputs { pub energy: f64, pub v_max: f64, pub endurance: f64, pub ferry: f64, pub ceiling: f64, pub v_cruise: Option<f64>, pub power: Option<f64> }

pub fn electric(key: &str, name: &str, i: &ElecInputs) -> Engine {
    let mut e = propeller(key, name, EngineKind::Electric, 1, &PropInputs { power: 0.0, fuel: i.energy, v_max: i.v_max, endurance: i.endurance,
        ferry: i.ferry, ceiling: i.ceiling, v_cruise: i.v_cruise });
    let shaft = i.power.filter(|p| *p > 0.0).unwrap_or(crate::models::AIR_ETA_MOTOR * e.performance[2].consumption);
    e.thrust_military = Some(crate::models::AIR_ETA_PROP * shaft / i.v_max);
    e
}

/// Helicopter (turboshaft) from published power, mass, rotor, speeds and range.
pub const ROTOR_MODEL: &str = "perf-rotorcraft-v1";

/// perf-rotorcraft-v1. Power required in level flight at sea level by momentum theory:
/// induced `κ·W·v_i` (κ = 1.15, Glauert's inflow `v_i⁴ + V²·v_i² = v_h⁴`, `v_h = √(W / 2ρA)`;
/// coaxial rotors: one disc, κ × 1.16 for the interference of the two rotors), profile
/// `0.3·W·v_h·(1 + 4.65 μ²)` (μ = V / 215 m/s, usual tip speed), parasite `½·ρ·f·V³`. The
/// equivalent flat plate `f` is fitted so that the published cruise speed is the speed of best
/// range (minimum power / speed); without a published cruise speed, so that 65 % of the installed
/// take-off power flies the published top speed. Rows: loiter at the speed of minimum power,
/// cruise at the published cruise speed, full at the top speed. Fuel flow
/// proportional to power, scaled so that the cruise flow flies the published range on internal
/// fuel (else a turboshaft consumption of 0.3 kg/kWh). One band from sea level to the ceiling.
#[derive(Clone, Copy)]
pub struct RotorInputs { pub power: f64, pub mass: f64, pub rotor_diameter: f64, pub coaxial: bool, pub fuel: f64, pub v_max: f64, pub v_cruise: Option<f64>, pub range: Option<f64>, pub ceiling: f64 }

/// Power required (W) at speed `v` (m/s), sea level, with the flat plate `f` (m²).
fn rotor_power(i: &RotorInputs, f: f64, v: f64) -> f64 {
    let rho = 1.225;
    let w = i.mass * G;
    let area = PI * i.rotor_diameter * i.rotor_diameter / 4.0;
    let kappa = if i.coaxial { 1.15 * 1.16 } else { 1.15 };
    let vh = sqrt(w / (2.0 * rho * area));
    let vi = sqrt(0.5 * (-v * v + sqrt(pow(v, 4.0) + 4.0 * pow(vh, 4.0))));
    let mu = v / 215.0;
    kappa * w * vi + 0.3 * w * vh * (1.0 + 4.65 * mu * mu) + 0.5 * rho * f * v * v * v
}

/// Speed of best range (m/s) with the flat plate `f`.
fn best_range_speed(i: &RotorInputs, f: f64) -> f64 {
    let mut best = (f64::INFINITY, 10.0);
    let mut v = 10.0;
    while v <= 1.5 * i.v_max { let x = rotor_power(i, f, v) / v; if x < best.0 { best = (x, v); } v += 0.25; }
    best.1
}

/// Equivalent flat plate area (m²) and the rows (speed, fuel flow) of perf-rotorcraft-v1.
pub fn rotor_rows(i: &RotorInputs) -> (f64, [(Throttle, f64, f64); 3]) {
    let f = match i.v_cruise.filter(|c| *c > 10.0 && *c <= i.v_max) {
        // The best-range speed falls as the flat plate grows: bisection.
        Some(vc) => {
            let (mut lo, mut hi) = (0.2, 20.0);
            for _ in 0..60 { let mid = 0.5 * (lo + hi); if best_range_speed(i, mid) > vc { lo = mid; } else { hi = mid; } }
            0.5 * (lo + hi)
        }
        None => (2.0 * (0.65 * i.power - rotor_power(i, 0.0, i.v_max)) / (1.225 * pow(i.v_max, 3.0))).max(0.2),
    };
    let mut vmp = (f64::INFINITY, 10.0);
    let mut vbr = (f64::INFINITY, 10.0);
    let mut v = 10.0;
    while v <= i.v_max {
        let p = rotor_power(i, f, v);
        if p < vmp.0 { vmp = (p, v); }
        if p / v < vbr.0 { vbr = (p / v, v); }
        v += 0.5;
    }
    let vc = i.v_cruise.filter(|c| *c > vmp.1 && *c <= i.v_max).unwrap_or(vbr.1);
    let pc = rotor_power(i, f, vc);
    let c = match i.range { Some(r) if r > 0.0 => i.fuel * vc / (r * pc), _ => 0.3 / 3.6e6 };
    (f, [(Throttle::Loiter, vmp.1, c * vmp.0), (Throttle::Cruise, vc, c * pc), (Throttle::Full, i.v_max, c * rotor_power(i, f, i.v_max))])
}

pub fn rotorcraft(key: &str, name: &str, count: u32, i: &RotorInputs) -> Engine {
    let (_, rows) = rotor_rows(i);
    Engine {
        key: key.to_string(), name: name.to_string(), kind: EngineKind::Turboshaft, count,
        thrust_military: None, thrust_afterburner: None, sfc_military: None, sfc_afterburner: None,
        performance: rows.iter().map(|&(throttle, speed, consumption)| Performance { alt_min: 0.0, alt_max: i.ceiling, throttle, speed, consumption }).collect(),
    }
}

const OSWALD: f64 = 0.8;
const WAVE_FACTOR: f64 = 2.0;
const PI: f64 = std::f64::consts::PI;

/// Published inputs of one aircraft (SI units), totals for the engine set.
pub struct Inputs {
    pub mass: f64,
    pub wing_area: f64,
    pub span: f64,
    pub thrust_dry: f64,
    pub thrust_ab: Option<f64>,
    pub sfc_dry: f64,
    pub sfc_ab: Option<f64>,
    pub v_alt: f64,
    pub v_sl: Option<f64>,
    pub ceiling: f64,
}

fn sound(h: f64) -> f64 { sqrt(1.4 * 287.053 * isa(h).0) }

/// Top speed (m/s) at altitude `h`.
fn v_top(i: &Inputs, h: f64) -> f64 {
    let supersonic = i.v_alt > 1.2 * sound(11_000.0);
    let vsl = i.v_sl.unwrap_or(if supersonic { 1.2 * sound(0.0) } else { i.v_alt });
    if h >= 11_000.0 { i.v_alt } else { vsl + (i.v_alt - vsl) * h / 11_000.0 }
}

/// The rows of every band: (lo, hi, rows (throttle, speed, flow)). Bands where the aircraft
/// cannot hold level flight at military power are left out.
/// Rows of one band: throttle, speed (m/s), fuel flow (kg/s).
pub type Rows = Vec<(Throttle, f64, f64)>;

pub fn bands(i: &Inputs) -> Vec<(f64, f64, Rows)> {
    let edges: [f64; 8] = [0.0, 1500.0, 4500.0, 7500.0, 10_500.0, 13_500.0, 16_500.0, 19_500.0];
    let k = 1.0 / (PI * OSWALD * i.span * i.span / i.wing_area);
    let w = i.mass * G;
    let mut out = Vec::new();
    for win in edges.windows(2) {
        let (lo, hi) = (win[0], win[1].min(i.ceiling));
        if lo >= i.ceiling { break; }
        let h = (lo + hi) / 2.0;
        let rho = density(h);
        let q = |v: f64| 0.5 * rho * v * v;
        let lapse = thrust_scale(h);
        let (t_mil, t_top) = (i.thrust_dry * lapse, i.thrust_ab.unwrap_or(i.thrust_dry) * lapse);
        let vt = v_top(i, h);
        let induced = |v: f64| k * w * w / (q(v) * i.wing_area);
        let cd0_top = ((t_top - induced(vt)) / (q(vt) * i.wing_area)).max(0.005);
        let cd0 = if vt > 1.2 * sound(h) { cd0_top / WAVE_FACTOR } else { cd0_top };
        let drag = |v: f64| q(v) * i.wing_area * cd0 + induced(v);
        let v_md = sqrt(2.0 * w / (rho * i.wing_area)) * pow(k / cd0, 0.25);
        // Full power: larger root of CD0·S·q² − T·q + k·W²/S = 0.
        let disc = t_mil * t_mil - 4.0 * cd0 * k * w * w;
        if disc <= 0.0 { continue; }
        let q_mil = (t_mil + sqrt(disc)) / (2.0 * cd0 * i.wing_area);
        let mut v_mil = sqrt(2.0 * q_mil / rho);
        if i.thrust_ab.is_some() { v_mil = v_mil.min(0.95 * sound(h)); }
        v_mil = v_mil.min(vt);
        if v_md >= v_mil { continue; }
        let mut v_cr = pow(3.0, 0.25) * v_md;
        if v_cr >= v_mil { v_cr = 0.5 * (v_md + v_mil); }
        let mut rows = vec![
            (Throttle::Loiter, v_md, drag(v_md) * i.sfc_dry),
            (Throttle::Cruise, v_cr, drag(v_cr) * i.sfc_dry),
            (Throttle::Full, v_mil, drag(v_mil) * i.sfc_dry),
        ];
        if let (Some(_), Some(sfc_ab)) = (i.thrust_ab, i.sfc_ab) && vt > v_mil * 1.01 {
            rows.push((Throttle::Flank, vt, t_top * sfc_ab));
        }
        out.push((lo, hi, rows));
    }
    out
}

/// Engine set with its performance table, flows scaled by `flow_scale`.
pub fn engine(key: &str, name: &str, count: u32, i: &Inputs, flow_scale: f64) -> Engine {
    let mut performance = Vec::new();
    for (lo, hi, rows) in bands(i) {
        for (throttle, speed, flow) in rows {
            performance.push(Performance { alt_min: lo, alt_max: hi, throttle, speed, consumption: flow * flow_scale });
        }
    }
    Engine {
        key: key.to_string(), name: name.to_string(), kind: EngineKind::Turbofan, count,
        thrust_military: Some(i.thrust_dry), thrust_afterburner: i.thrust_ab,
        sfc_military: Some(i.sfc_dry), sfc_afterburner: i.sfc_ab, performance,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Orlan-10-like inputs: the propeller model gives a flyable aircraft whose ferry range is of
    /// the order of the published one.
    #[test]
    fn propeller_drone_flies() {
        use storm_data::*;
        let e = propeller("dbs:engine:p", "P", EngineKind::Piston, 1, &PropInputs { power: 710.0, fuel: 4.0, v_max: 41.67, endurance: 57_600.0, ferry: 600_000.0, ceiling: 5000.0, v_cruise: None });
        let tr = |v| Traced::new(v, Source::Default, Confidence::Estimated);
        let p = Platform { key: "t".into(), name: "drone".into(), domain: Domain::Air, class: "tactical-drone".into(),
            nations: vec![], in_service: None, length: None, width: None, height: None, mass: Some(tr(16.5)), crew: None, max_speed: None, rcs: None,
            armour: Armour::default(), sensors: vec![], weapons: vec![], type_code: None, signatures: None, running_gear: None, arms: None, protection: None, ground: None, comms: vec![],
            propulsion: Some(Traced::new(vec![e], Source::Default, Confidence::Estimated)),
            fuel: Some(Traced::new(vec![Tank { kind: FuelKind::Aviation, capacity: 4.0 }], Source::Default, Confidence::Estimated)) };
        let ph = PlatformPhysics { mass_empty: Some(tr(12.5)), ..Default::default() };
        let m = storm_scenario::models::air_model_with(&p, Some(&ph)).expect("flyable");
        let (range, _) = storm_scenario::models::ferry_range(&m, 1000.0, 0.0);
        assert!(range > 300_000.0 && range < 900_000.0, "{range}");
    }

    /// MQ-9A inputs (lot M15, point 2.18): the raw rows fly well short of the published 1 852 km
    /// (climb to half the ceiling at full power); the recalibrated ones hold it, loiter kept.
    #[test]
    fn propeller_ferry_recalibration_holds_the_published_range() {
        use storm_data::*;
        let raw = propeller("dbs:engine:tpe331", "TPE331", EngineKind::Turboprop, 1, &PropInputs { power: 671_000.0, fuel: 1814.0, v_max: 133.3, endurance: 108_000.0, ferry: 1_852_000.0, ceiling: 15_240.0, v_cruise: Some(102.9) });
        let tr = |v| Traced::new(v, Source::Default, Confidence::Estimated);
        let ph = PlatformPhysics { mass_empty: Some(tr(2223.0)), ..Default::default() };
        let range = |e: &Engine| {
            let p = Platform { key: "t".into(), name: "mq-9a".into(), domain: Domain::Air, class: "male-drone".into(),
                nations: vec![], in_service: None, length: None, width: None, height: None, mass: Some(tr(4760.0)), crew: None, max_speed: None, rcs: None,
                armour: Armour::default(), sensors: vec![], weapons: vec![], type_code: None, signatures: None, running_gear: None, arms: None, protection: None, ground: None, comms: vec![],
                propulsion: Some(Traced::new(vec![e.clone()], Source::Default, Confidence::Estimated)),
                fuel: Some(Traced::new(vec![Tank { kind: FuelKind::Aviation, capacity: 1814.0 }], Source::Default, Confidence::Estimated)) };
            storm_scenario::models::air_model_with(&p, Some(&ph)).map(|m| storm_scenario::models::best_range(&m, 0.0).1)
        };
        let (e, before, k, after) = calibrate_ferry(&raw, 1_852_000.0, range).expect("flyable");
        assert!(before < 0.85 * 1_852_000.0, "{before}");
        assert!((after / 1_852_000.0 - 1.0).abs() < 0.02, "{after}");
        assert!(k > 0.6 && k < 1.0, "{k}");
        assert_eq!(e.performance[0].consumption, raw.performance[0].consumption);
        assert!(e.performance[2].consumption >= e.performance[1].consumption);
    }

    /// Leleka-100-like inputs (lot P17, point 24.7): a battery drone flies on its energy, keeps
    /// its mass, and its ferry range is of the order of the published one.
    #[test]
    fn electric_drone_flies_on_its_battery() {
        use storm_data::*;
        let e = electric("air-electric:motor", "moteur", &ElecInputs { energy: 1.11e6, v_max: 33.33, endurance: 9000.0, ferry: 100_000.0, ceiling: 1500.0, v_cruise: Some(18.06), power: None });
        assert_eq!(e.kind, EngineKind::Electric);
        // Cruise draws 1.11 MJ x 18.06 / 100 km = 200 W; thrust 0.7 x 0.85 x full power / v_max.
        assert!((e.performance[1].consumption - 200.5).abs() < 1.0, "{:?}", e.performance);
        let thrust = e.thrust_military.unwrap();
        assert!((thrust - 0.595 * e.performance[2].consumption / 33.33).abs() < 1e-9 && thrust > 10.0 && thrust < 49.0, "{thrust}");
        let tr = |v| Traced::new(v, Source::Default, Confidence::Estimated);
        let p = Platform { key: "t".into(), name: "drone".into(), domain: Domain::Air, class: "tactical-drone".into(),
            nations: vec![], in_service: None, length: None, width: None, height: None, mass: Some(tr(5.0)), crew: None, max_speed: None, rcs: None,
            armour: Armour::default(), sensors: vec![], weapons: vec![], type_code: None, signatures: None, running_gear: None, arms: None, protection: None, ground: None, comms: vec![],
            propulsion: Some(Traced::new(vec![e], Source::Default, Confidence::Estimated)),
            fuel: Some(Traced::new(vec![Tank { kind: FuelKind::LithiumIon, capacity: 1.11e6 }], Source::Default, Confidence::Estimated)) };
        let m = storm_scenario::models::air_model_with(&p, None).expect("flyable");
        assert_eq!((m.store_mass, m.fuel_max, m.mass(m.fuel_max), m.mass(0.0)), (0.0, 1.11e6, 5.0, 5.0));
        let (range, t) = storm_scenario::models::ferry_range(&m, 1000.0, 0.0);
        assert!(range > 70_000.0 && range < 140_000.0, "{range}");
        assert!(t > 3_000.0 && t < 10_000.0, "{t}");
        // Without a battery store, no flight model.
        let dry = Platform { fuel: Some(Traced::new(vec![Tank { kind: FuelKind::Aviation, capacity: 0.0 }], Source::Default, Confidence::Estimated)), ..p };
        assert!(storm_scenario::models::air_model_with(&dry, None).is_none());
    }

    /// Point 25.2: the ferry recalibration of perf-propeller-v1 applies to a battery drone: its
    /// flight model then flies the published range on its energy, loiter power and thrust kept.
    #[test]
    fn electric_ferry_recalibration_holds_the_published_range() {
        use storm_data::*;
        let raw = electric("air-electric:motor", "moteur", &ElecInputs { energy: 1.11e6, v_max: 33.33, endurance: 9000.0, ferry: 100_000.0, ceiling: 1500.0, v_cruise: Some(18.06), power: None });
        let tr = |v| Traced::new(v, Source::Default, Confidence::Estimated);
        let range = |e: &Engine| {
            let p = Platform { key: "t".into(), name: "drone".into(), domain: Domain::Air, class: "tactical-drone".into(),
                nations: vec![], in_service: None, length: None, width: None, height: None, mass: Some(tr(5.0)), crew: None, max_speed: None, rcs: None,
                armour: Armour::default(), sensors: vec![], weapons: vec![], type_code: None, signatures: None, running_gear: None, arms: None, protection: None, ground: None, comms: vec![],
                propulsion: Some(Traced::new(vec![e.clone()], Source::Default, Confidence::Estimated)),
                fuel: Some(Traced::new(vec![Tank { kind: FuelKind::LithiumIon, capacity: 1.11e6 }], Source::Default, Confidence::Estimated)) };
            storm_scenario::models::air_model_with(&p, None).map(|m| storm_scenario::models::best_range(&m, 0.0).1)
        };
        let (e, before, k, after) = calibrate_ferry(&raw, 100_000.0, range).expect("flyable");
        assert!(before > 0.0 && k > 0.0, "{before} {k}");
        assert!((after / 100_000.0 - 1.0).abs() < 0.02, "before {before}, k {k}, after {after}");
        assert_eq!(e.performance[0].consumption, raw.performance[0].consumption);
        assert_eq!(e.thrust_military, raw.thrust_military);
        assert!(e.performance[2].consumption >= e.performance[1].consumption);
    }

    /// F-16C-like inputs: rows ordered, top speed at altitude reached with afterburner.
    #[test]
    fn fighter_tables_are_ordered() {
        let i = Inputs { mass: 8_900.0 + 3_200.0, wing_area: 28.0, span: 9.96, thrust_dry: 76_300.0, thrust_ab: Some(131_000.0),
            sfc_dry: 2.3e-5, sfc_ab: Some(5.0e-5), v_alt: 590.0, v_sl: None, ceiling: 15_240.0 };
        let b = bands(&i);
        assert!(b.len() >= 4);
        for (_, _, rows) in &b {
            for w in rows.windows(2) { assert!(w[0].1 < w[1].1 && w[0].2 < w[1].2, "{rows:?}"); }
        }
        let top = b.iter().find(|x| x.0 == 10_500.0).unwrap();
        assert_eq!(top.2.last().unwrap().0, Throttle::Flank);
        assert!((top.2.last().unwrap().1 - 590.0).abs() < 1.0);
    }
}

#[cfg(test)]
mod rotor_tests {
    use super::*;

    #[test]
    fn helicopter_power_curve_has_a_bucket() {
        // A 10 t single-rotor helicopter, 15 m rotor, 2 × 1.6 MW, 80 m/s top speed, 70 m/s cruise.
        let i = RotorInputs { power: 3.2e6, mass: 10_000.0, rotor_diameter: 15.0, coaxial: false, fuel: 1_500.0, v_max: 80.0, v_cruise: Some(70.0), range: Some(450_000.0), ceiling: 5_000.0 };
        let (f, rows) = rotor_rows(&i);
        assert!(f > 0.5 && f < 4.0, "flat plate {f}");
        // Minimum power between 25 and 50 m/s (50 to 100 kt), below the cruise speed.
        assert!(rows[0].1 > 25.0 && rows[0].1 <= 50.0, "{rows:?}");
        assert!(rows[0].2 < rows[1].2 && rows[1].2 < rows[2].2);
        // The cruise flow flies the published range.
        assert!((i.fuel * rows[1].1 / rows[1].2 - 450_000.0).abs() < 1.0);
        let e = rotorcraft("k", "n", 2, &i);
        assert_eq!(e.kind, EngineKind::Turboshaft);
    }
}
