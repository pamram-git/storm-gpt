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
