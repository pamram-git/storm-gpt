//! Unmanned underwater vehicles (lot P17, register point 24.8): battery-electric propulsion and
//! side-scan sonar.
//!
//! **Propulsion** (`uuv-battery-v1`). A survey or reconnaissance UUV runs on one battery and no
//! air-breathing plant. The electrical power drawn at speed `v` is a hotel load (computer,
//! navigation, payload sensors) plus the propulsion power
//!
//! ```text
//! P(v) = P_hotel + D v^3 / (eta_prop * eta_motor),   D = 1/2 rho C_D A
//! ```
//!
//! with `A` the frontal area of the hull (diameter published as the beam), `C_D` the axial drag
//! coefficient of a Myring hull with its appendages and the efficiencies below. The battery
//! energy comes from the published endurance (at its published speed, or at range over
//! endurance), or is published itself. Without a published energy, the hotel load is taken equal
//! to the propulsion power at that reference speed (`HOTEL_SHARE`). The most economical cruise
//! speed minimises energy per distance: `v_eco = (P_hotel eta / (2 D))^(1/3)`. An empty battery
//! stops the vehicle, which then floats up to the surface (`naval::BUOYANT_ASCENT`, a
//! battery-only model: `SeaModel::battery_only`).
//!
//! The plant is handed to the naval motion model ([`crate::naval`]) as one lithium-ion battery
//! plant, so turning, depth changes and the stop at an empty battery follow the same rules as a
//! submarine on battery.
//!
//! **Side-scan sonar** (`side-scan-v1`). The sonar looks sideways on both beams up to its range
//! per side, from a height above the seabed: nothing is seen under the vehicle (nadir gap, one
//! altitude wide on each side) nor beyond the range. An object lying on the bottom is seen when it
//! spans enough along-track resolution cells (`MIN_CELLS`); the along-track cell grows with the
//! slant range as `r * beamwidth`, so a small object is lost well before the edge of the swath.
//! The seabed sets the best probability (contrast and clutter). Each pass over an object is one
//! draw on a counter-based stream (`Stream::SideScan`). The engine flies it over the mines of
//! `engine::navalops` (point 24.28): sensor kind `SensorKind::SideScan`.
//!
//! Every function is pure and goes through `crate::math` (ADR-03, ADR-04).

use crate::math;
use crate::naval::{Plant, PlantBand, SeaModel, Store, PEUKERT_LI};
use crate::rng::{self, Stream};

/// Density of sea water (kg/m3).
pub const RHO_SEA: f64 = 1025.0;
/// Axial drag coefficient on the frontal area of a Myring-profile hull with fins and propeller:
/// 0.27 measured for REMUS (T. Prestero, MIT/WHOI thesis, 2001, axial drag). Hypothesis H for
/// the other hulls of the same profile.
pub const CD_FRONTAL: f64 = 0.27;
/// Open-water efficiency of a small UUV propeller (hypothesis H, order of magnitude of the
/// literature for propellers of 0.1 to 0.5 m).
pub const ETA_PROPELLER: f64 = 0.5;
/// Efficiency of a brushless DC motor with its controller and seal (hypothesis H).
pub const ETA_MOTOR: f64 = 0.85;
/// Share of the hotel load in the power drawn at the reference speed when the battery energy is
/// not published (hypothesis H): hotel load equal to the propulsion power, the usual design point
/// of survey vehicles. Checked on the REMUS 100 (1 kWh quoted, 10 h for 67 km): 1.1 kWh.
pub const HOTEL_SHARE: f64 = 0.5;
/// Speed of a published endurance that gives no range, as a share of the top speed (hypothesis
/// H: survey speed of 4 kn for a 6 kn vehicle).
pub const REF_SPEED_SHARE: f64 = 2.0 / 3.0;
/// Lowest economical speed kept, share of the top speed (steerage: fins need a flow).
pub const ECO_MIN_SHARE: f64 = 0.25;

/// What a UUV publishes (SI units). `range` and `endurance` describe one run on a full battery.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UuvInputs {
    pub diameter: f64,
    pub v_max: f64,
    pub range: Option<f64>,
    pub endurance: Option<f64>,
    /// Speed of the published run (m/s) when published (`range_submerged_speed`).
    pub speed: Option<f64>,
    /// Battery energy (J) when published.
    pub energy: Option<f64>,
}

/// Why no plant can be fitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitError {
    /// Diameter or top speed missing or not positive.
    Geometry,
    /// Neither range, endurance nor battery energy published.
    NoStore,
}

/// Battery-electric plant of one UUV type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UuvPlant {
    /// Battery energy at full charge (J).
    pub energy: f64,
    /// Drag constant D = 1/2 rho C_D A (N per (m/s)^2).
    pub drag: f64,
    /// Propeller times motor efficiency.
    pub eta: f64,
    /// Hotel load (W).
    pub hotel: f64,
    pub v_max: f64,
    /// Speed of the published run that the plant reproduces (m/s).
    pub v_ref: f64,
}

impl UuvPlant {
    /// Fit the plant on the published values.
    pub fn fit(i: &UuvInputs) -> Result<UuvPlant, FitError> {
        if !(i.diameter > 0.0 && i.v_max > 0.0) { return Err(FitError::Geometry); }
        let drag = 0.5 * RHO_SEA * CD_FRONTAL * math::PI * i.diameter * i.diameter / 4.0;
        let eta = ETA_PROPELLER * ETA_MOTOR;
        let prop = |v: f64| drag * v * v * v / eta;
        let positive = |x: Option<f64>| x.filter(|y| *y > 0.0);
        let (range, endurance, energy) = (positive(i.range), positive(i.endurance), positive(i.energy));
        // Speed of the published run: published, else range over endurance when both are
        // published, otherwise the survey speed; never above the top speed.
        let v_ref = match (positive(i.speed), range, endurance) {
            (Some(v), _, _) => v.min(i.v_max),
            (None, Some(r), Some(t)) => (r / t).min(i.v_max),
            _ => REF_SPEED_SHARE * i.v_max,
        };
        let endurance = endurance.or(range.map(|r| r / v_ref));
        let (energy, hotel) = match (energy, endurance) {
            // Published energy and endurance: the hotel load is what the propulsion leaves.
            (Some(e), Some(t)) => (e, (e / t - prop(v_ref)).max(0.0)),
            // Energy alone: hotel share at the survey speed.
            (Some(e), None) => (e, prop(v_ref) * HOTEL_SHARE / (1.0 - HOTEL_SHARE)),
            (None, Some(t)) => {
                let hotel = prop(v_ref) * HOTEL_SHARE / (1.0 - HOTEL_SHARE);
                (t * (hotel + prop(v_ref)), hotel)
            }
            (None, None) => return Err(FitError::NoStore),
        };
        Ok(UuvPlant { energy, drag, eta, hotel, v_max: i.v_max, v_ref })
    }

    /// Propulsion power at `v` (W, electrical).
    pub fn propulsion(&self, v: f64) -> f64 { let v = v.clamp(0.0, self.v_max); self.drag * v * v * v / self.eta }
    /// Electrical power drawn at `v` (W).
    pub fn power(&self, v: f64) -> f64 { self.hotel + self.propulsion(v) }
    /// Most economical cruise speed (m/s): least energy per metre, within steerage and top speed.
    pub fn v_eco(&self) -> f64 {
        let v = math::pow(self.hotel * self.eta / (2.0 * self.drag), 1.0 / 3.0);
        v.clamp(ECO_MIN_SHARE * self.v_max, self.v_max)
    }
    /// Endurance (s) on a full battery at constant speed `v`.
    pub fn endurance_at(&self, v: f64) -> f64 { let p = self.power(v); if p > 0.0 { self.energy / p } else { f64::INFINITY } }
    /// Range (m) on a full battery at constant speed `v`.
    pub fn range_at(&self, v: f64) -> f64 { v.clamp(0.0, self.v_max) * self.endurance_at(v) }

    /// Speeds of the table handed to the naval model: tenths of the top speed, the economical
    /// speed and the reference speed, sorted, without near duplicates.
    pub fn speeds(&self) -> Vec<f64> {
        let mut v: Vec<f64> = (1..=10).map(|k| self.v_max * k as f64 / 10.0).collect();
        v.push(self.v_eco());
        v.push(self.v_ref);
        v.sort_by(f64::total_cmp);
        v.dedup_by(|a, b| *a - *b < 1e-3 * self.v_max);
        v
    }

    /// Battery capacity written in the naval model (J): the energy, raised by the lithium-ion
    /// Peukert term of the naval model at the reference speed, so that the engine keeps the
    /// published endurance at that speed.
    pub fn naval_capacity(&self) -> f64 {
        let slowest = self.power(self.speeds()[0]);
        let rate = self.power(self.v_ref);
        let extra = if slowest > 0.0 && rate > slowest { math::pow(rate / slowest, PEUKERT_LI - 1.0) } else { 1.0 };
        self.energy * extra
    }

    /// Motion model of the naval engine: one lithium-ion battery plant from the surface down to
    /// the operating depth `depth` (m, positive), hull of `length` (m).
    pub fn sea_model(&self, length: f64, depth: f64) -> SeaModel {
        let rows: Vec<(f64, f64)> = self.speeds().into_iter().map(|v| (v, self.power(v))).collect();
        let depth = depth.max(1.0);
        SeaModel {
            submarine: true,
            length,
            plants: vec![Plant { store: Store::Battery, bands: vec![PlantBand { lo: -depth, hi: 0.0, rows }] }],
            fuel_max: 0.0,
            battery_max: self.naval_capacity(),
            aip_max: 0.0,
            max_depth: -depth,
            snorkel: 0.0,
            lithium: true,
        }
    }
}

/// Nature of the seabed under a side-scan sonar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Seabed { Sand, Mud, Gravel, Rock }

impl Seabed {
    /// Best detection probability of an object of adequate size on this bottom (hypothesis H):
    /// sand gives the clearest shadow; mud partly buries the object; gravel and rock add
    /// object-like clutter.
    pub fn factor(self) -> f64 {
        match self { Seabed::Sand => 0.95, Seabed::Mud => 0.8, Seabed::Gravel => 0.7, Seabed::Rock => 0.45 }
    }
    /// Stable code for random draws and saves.
    pub fn code(self) -> u64 { self as u64 }
}

/// Along-track resolution cells an object must span to be detected (hypothesis H, about the
/// number of cells an operator needs to tell a highlight and shadow from speckle).
pub const MIN_CELLS: f64 = 3.0;
/// Width of the fall-off of the probability around the resolution limit, share of that limit.
pub const RES_SOFTNESS: f64 = 0.1;
/// Outer share of the range where grazing losses halve the probability at the edge.
pub const EDGE_SHARE: f64 = 0.2;

/// A side-scan sonar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SideScan {
    /// Range on each side (m).
    pub range: f64,
    /// Horizontal beamwidth (rad).
    pub beamwidth: f64,
}

impl SideScan {
    /// High-frequency survey sonar of a small UUV (hypothesis H): 900 kHz, 50 m per side,
    /// 0.2° horizontal beam (a 0.5 m array at 900 kHz, beamwidth about wavelength / length).
    pub const HIGH_FREQUENCY: SideScan = SideScan { range: 50.0, beamwidth: 0.2 * math::DEG };
    /// Lower-frequency sonar of a large UUV (hypothesis H): 400 kHz, 150 m per side, 0.4°.
    pub const LOW_FREQUENCY: SideScan = SideScan { range: 150.0, beamwidth: 0.4 * math::DEG };

    /// Width of the swath (m): both sides, the nadir gap of the given altitude included.
    pub fn swath(&self) -> f64 { 2.0 * self.range }
    /// Slant range (m) under which an object of `size` (m) spans `MIN_CELLS` along-track cells.
    pub fn resolution_range(&self, size: f64) -> f64 { size.max(0.0) / (MIN_CELLS * self.beamwidth) }

    /// Probability that one pass detects an object of `size` (m) lying on the `bed`, at the
    /// lateral distance `offset` (m) from the track, the sonar flying `altitude` (m) above the
    /// seabed.
    pub fn p_detect(&self, offset: f64, altitude: f64, size: f64, bed: Seabed) -> f64 {
        let (y, h) = (offset.abs(), altitude.max(0.0));
        if y < h || y > self.range { return 0.0; }
        let r = math::sqrt(y * y + h * h);
        if r > self.range { return 0.0; }
        let r_res = self.resolution_range(size);
        if r_res <= 0.0 { return 0.0; }
        let res = 1.0 / (1.0 + math::exp((r - r_res) / (RES_SOFTNESS * r_res)));
        let edge_start = (1.0 - EDGE_SHARE) * self.range;
        let edge = if r > edge_start { 1.0 - 0.5 * (r - edge_start) / (EDGE_SHARE * self.range) } else { 1.0 };
        bed.factor() * res * edge
    }

    /// One pass of vehicle `uuv` over object `object` (pass number `pass`): detected or not, by a
    /// counter-based draw on `Stream::SideScan`.
    #[allow(clippy::too_many_arguments)]
    pub fn detects(&self, seed: u64, uuv: u64, object: u64, pass: u64, offset: f64, altitude: f64, size: f64, bed: Seabed) -> bool {
        let p = self.p_detect(offset, altitude, size, bed);
        p > 0.0 && rng::uniform(seed, Stream::SideScan, uuv, object, pass) < p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::naval::{step, SeaControl, SeaState};

    const KT: f64 = 1852.0 / 3600.0;

    /// REMUS 100 as entered in storm-dbs: 0.19 m, 4.5 kn, 67 km, 10 h.
    fn remus() -> UuvInputs { UuvInputs { diameter: 0.19, v_max: 2.31, range: Some(67_000.0), endurance: Some(36_000.0), speed: None, energy: None } }

    #[test]
    fn plant_reproduces_published_run() {
        let p = UuvPlant::fit(&remus()).unwrap();
        // Speed of the published run: 67 km in 10 h.
        assert!((p.v_ref - 67_000.0 / 36_000.0).abs() < 1e-12);
        assert!((p.endurance_at(p.v_ref) - 36_000.0).abs() < 1e-6, "{}", p.endurance_at(p.v_ref));
        assert!((p.range_at(p.v_ref) - 67_000.0).abs() < 1e-3);
        // About 1.1 kWh, close to the 1 kWh quoted for the REMUS 100.
        let kwh = p.energy / 3.6e6;
        assert!(kwh > 0.9 && kwh < 1.3, "{kwh} kWh");
        // Power grows as v^3: full speed costs more per metre, the economical speed less.
        let per_m = |v: f64| p.power(v) / v;
        assert!(per_m(p.v_eco()) < per_m(p.v_ref) && per_m(p.v_ref) < per_m(p.v_max));
        assert!(p.range_at(p.v_eco()) > p.range_at(p.v_ref) && p.range_at(p.v_max) < p.range_at(p.v_ref));
        assert!(p.v_eco() >= ECO_MIN_SHARE * p.v_max && p.v_eco() < p.v_ref);
    }

    #[test]
    fn published_energy_sets_the_hotel_load() {
        let e = 3.6e6;
        let p = UuvPlant::fit(&UuvInputs { energy: Some(e), ..remus() }).unwrap();
        assert_eq!(p.energy, e);
        assert!((p.endurance_at(p.v_ref) - 36_000.0).abs() < 1e-6);
        assert!(p.hotel > 0.0);
        // Endurance only (HUGIN-like): survey speed of two thirds of the top speed.
        let h = UuvPlant::fit(&UuvInputs { diameter: 0.75, v_max: 3.09, range: None, endurance: Some(115_200.0), speed: None, energy: None }).unwrap();
        assert!((h.v_ref - 2.06).abs() < 1e-9);
        assert!((h.endurance_at(h.v_ref) - 115_200.0).abs() < 1e-6);
        assert!((h.hotel - h.propulsion(h.v_ref)).abs() < 1e-9);
        // HUGIN 3000 as published: 26.1 kWh, 32 h at 3 kn: the published speed is the reference,
        // the hotel load is what the propulsion leaves (about 290 W), not zero.
        let hp = UuvPlant::fit(&UuvInputs { diameter: 0.75, v_max: 3.09, range: None, endurance: Some(115_200.0), speed: Some(1.543), energy: Some(9.396e7) }).unwrap();
        assert_eq!(hp.v_ref, 1.543);
        assert!((hp.endurance_at(1.543) - 115_200.0).abs() < 1e-6);
        assert!(hp.hotel > 200.0 && hp.hotel < 400.0, "{}", hp.hotel);
        assert!(hp.range_at(hp.v_eco()) < 1.3 * hp.range_at(1.543), "{} km", hp.range_at(hp.v_eco()) / 1000.0);
        // Nothing published about the store (Seafox): no plant.
        assert_eq!(UuvPlant::fit(&UuvInputs { range: None, endurance: None, ..remus() }), Err(FitError::NoStore));
        assert_eq!(UuvPlant::fit(&UuvInputs { diameter: 0.0, ..remus() }), Err(FitError::Geometry));
    }

    fn run_flat(m: &SeaModel, speed: f64, depth: f64) -> (f64, f64, SeaState) {
        let mut s = SeaState { v: speed, h: -depth, hdg: 0.0, fuel: 0.0, battery: m.battery_max, aip: 0.0, vs: 0.0 };
        let c = SeaControl { speed, depth: -depth, hdg: 0.0 };
        let (mut dist, mut t) = (0.0, 0.0);
        while s.battery > 0.0 && t < 100.0 * 3600.0 { s = step(m, &s, &c, 0.0, 1.0); dist += s.v; t += 1.0; }
        (dist, t, s)
    }

    #[test]
    fn naval_engine_keeps_the_endurance_and_stops_on_an_empty_battery() {
        let p = UuvPlant::fit(&remus()).unwrap();
        let m = p.sea_model(1.85, 100.0);
        assert!(m.submarine && m.lithium && m.max_depth == -100.0 && m.fuel_max == 0.0);
        let (dist, t, s) = run_flat(&m, p.v_ref, 50.0);
        assert!((t - 36_000.0).abs() < 60.0, "{} h", t / 3600.0);
        assert!((dist - 67_000.0).abs() < 200.0, "{} km", dist / 1000.0);
        assert_eq!(s.battery, 0.0);
        // Flat battery: no plant left, the vehicle stops.
        let c = SeaControl { speed: p.v_ref, depth: -50.0, hdg: 0.0 };
        let mut s = s;
        for _ in 0..600 { s = step(&m, &s, &c, 0.0, 1.0); }
        assert!(s.v < 0.01, "{}", s.v);
        // Economical speed goes farther, full speed less far.
        let (eco, _, _) = run_flat(&m, p.v_eco(), 50.0);
        let (full, _, _) = run_flat(&m, p.v_max, 50.0);
        assert!(eco > dist && full < dist, "eco {eco} ref {dist} full {full}");
        assert!(p.v_max < 5.0 * KT);
    }

    #[test]
    fn fit_is_deterministic() {
        let a = UuvPlant::fit(&remus()).unwrap();
        let b = UuvPlant::fit(&remus()).unwrap();
        assert_eq!(a.energy.to_bits(), b.energy.to_bits());
        assert_eq!(a.v_eco().to_bits(), b.v_eco().to_bits());
        assert_eq!(a.naval_capacity().to_bits(), b.naval_capacity().to_bits());
    }

    #[test]
    fn side_scan_geometry() {
        let s = SideScan::HIGH_FREQUENCY;
        assert_eq!(s.swath(), 100.0);
        // A 2 m object at 30 m beside the track, sonar 5 m above the sand: almost always seen.
        let p = s.p_detect(30.0, 5.0, 2.0, Seabed::Sand);
        assert!(p > 0.9, "{p}");
        // Out of the swath, in the nadir gap, or the sonar too high: never.
        assert_eq!(s.p_detect(60.0, 5.0, 2.0, Seabed::Sand), 0.0);
        assert_eq!(s.p_detect(-60.0, 5.0, 2.0, Seabed::Sand), 0.0);
        assert_eq!(s.p_detect(3.0, 5.0, 2.0, Seabed::Sand), 0.0);
        assert_eq!(s.p_detect(30.0, 45.0, 2.0, Seabed::Sand), 0.0);
        // Both sides alike.
        assert_eq!(s.p_detect(-30.0, 5.0, 2.0, Seabed::Sand), p);
        // A small object is lost before the edge: 0.3 m spans 3 cells only within about 29 m.
        assert!((s.resolution_range(0.3) - 0.3 / (3.0 * 0.2 * math::DEG)).abs() < 1e-9);
        assert!(s.p_detect(15.0, 5.0, 0.3, Seabed::Sand) > 0.9);
        assert!(s.p_detect(45.0, 5.0, 0.3, Seabed::Sand) < 0.01);
        // Fall-off towards the edge, and clutter on rock.
        assert!(s.p_detect(48.0, 5.0, 2.0, Seabed::Sand) < p);
        assert!(s.p_detect(30.0, 5.0, 2.0, Seabed::Rock) < s.p_detect(30.0, 5.0, 2.0, Seabed::Mud));
        assert!(s.p_detect(30.0, 5.0, 2.0, Seabed::Mud) < p);
    }

    #[test]
    fn side_scan_draws_are_seeded_and_frequent_as_p() {
        let s = SideScan::HIGH_FREQUENCY;
        let (off, alt, size, bed) = (30.0, 5.0, 1.0, Seabed::Gravel);
        let p = s.p_detect(off, alt, size, bed);
        let n = 20_000u64;
        let hits = (0..n).filter(|k| s.detects(42, 7, 1001, *k, off, alt, size, bed)).count() as f64;
        assert!((hits / n as f64 - p).abs() < 0.015, "{} vs {p}", hits / n as f64);
        // Same seed and counters, same answer; a target out of the swath is never drawn as seen.
        let a: Vec<bool> = (0..100).map(|k| s.detects(42, 7, 1001, k, off, alt, size, bed)).collect();
        let b: Vec<bool> = (0..100).map(|k| s.detects(42, 7, 1001, k, off, alt, size, bed)).collect();
        assert_eq!(a, b);
        assert!((0..1000).all(|k| !s.detects(42, 7, 1001, k, 80.0, alt, size, bed)));
    }
}
