//! Detection and the tactical picture of each side (lot P4.2).
//!
//! - A unit carries sensors (`Fit`): an index into the engine's sensor models and an on/off
//!   state (emission control, lot P4.8). Each sensor scans with its own period; the scans of
//!   the different sensors are spread over the seconds by a phase taken from the unit and slot.
//! - Once a second, every sensor due looks at the targets of the other sides within its range
//!   (spatial grid, domain filter, horizon). The physics of each kind (radar, ESM, optics,
//!   sonar) gives a single-scan probability of detection (P4.3 to P4.6); the draw is a
//!   counter-based random number of (seed, tick, sensor, target), so the outcome does not depend
//!   on the order of evaluation or on the number of threads.
//! - Detections update the side's picture: one track per detected object, with an estimated
//!   position, an error radius, a classification level and the kinds of sensor that hold it.
//!   Tracks age and are dropped when no sensor has seen them for a while. The association of
//!   detections to tracks is by object for now; imperfect fusion comes with P4.7.
//!
//! Everything here is part of the saved image and of the fingerprint.

use super::{Clock, Motion, Unit, UnitId};
use crate::math::{self, R_EARTH};
use crate::rng::{uniform, Stream};
use crate::time::{Tick, TICK_S};
use bevy_ecs::prelude::*;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Kind of sensor, which decides the physics and what the detection tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SensorKind { Radar, Esm, Visual, Infrared, SonarPassive, SonarActive }

impl SensorKind {
    /// Bit of this kind in `Track::by`.
    pub fn bit(self) -> u8 { 1 << (self as u8) }
    /// The sensor radiates (seen by ESM or an intercept receiver, silenced by EMCON).
    pub fn emits(self) -> bool { matches!(self, SensorKind::Radar | SensorKind::SonarActive) }
}

/// Target domains a sensor can see (bit set).
pub const AIR: u8 = 1;
pub const SURFACE: u8 = 2;
pub const SUBSURFACE: u8 = 4;
pub const LAND: u8 = 8;

/// A sensor type in play. Its physical parameters are added by the tasks of lot P4.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SensorModel {
    pub name: String,
    pub kind: SensorKind,
    /// Domains it can see (AIR | SURFACE …).
    pub domains: u8,
    /// Maximum instrumented range (m).
    pub range_max: f64,
    /// Time for one scan (s), at least 1.
    pub scan: f64,
    /// Range accuracy (m) and angular accuracy (rad), for the error of the position it reports.
    pub accuracy_range: f64,
    pub accuracy_angle: f64,
    /// What it radiates when on (radars, active sonars): seen by ESM (P4.4).
    pub emitter: Option<Emitter>,
    /// ESM: sensitivity (dBm) and whether it identifies the exact emitter.
    pub esm_dbm: f64,
    pub precise_id: bool,
    /// Optics: magnification for detection and for classification (1 = naked eye), P4.5.
    pub zoom: (f64, f64),
    /// Radar performance (P4.3).
    pub radar: Option<RadarPhys>,
}

/// Radar performance (decision 8 of lot P4, option c): the range at a 50 % chance per scan
/// against 5 m² head-on (published, or DB3K range times a global factor); the rest is physics.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RadarPhys {
    pub r50_5m2: f64,
    /// Pulse-Doppler (airborne fire-control radars): no sea or ground clutter, but a notch on
    /// targets with almost no radial speed when looking down.
    pub doppler: bool,
    /// Carrier frequency (Hz), for rain attenuation.
    pub frequency: f64,
}

/// Signal-to-noise ratio giving a 50 % chance per scan at a false-alarm probability of 10⁻⁶
/// (Swerling 1: Pd = Pfa^(1/(1+SNR))).
const PFA: f64 = 1e-6;
fn snr50() -> f64 { math::ln(PFA) / math::ln(0.5) - 1.0 }

impl RadarPhys {
    /// Range (m) at a given single-scan probability against a cross-section (m²), free space.
    pub fn range_at(&self, pd: f64, rcs: f64) -> f64 {
        let snr = math::ln(PFA) / math::ln(pd.clamp(1e-6, 0.999_999)) - 1.0;
        self.r50_5m2 * math::sqrt(math::sqrt(snr50() / snr * rcs / 5.0))
    }
}

/// Radial speed (m/s) below which a pulse-Doppler radar looking down loses a target in the clutter notch.
pub const NOTCH: f64 = 25.0;

/// A radiating sensor as an ESM receiver sees it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Emitter {
    /// Peak power (W), main-lobe gain (dBi), carrier frequency (Hz).
    pub peak_power: f64,
    pub gain_dbi: f64,
    pub frequency: f64,
    /// Half-width of the sector it scans (rad): π for a rotating antenna; the main lobe only
    /// sweeps a receiver inside that sector.
    pub sector: f64,
}

/// Signatures of a target type by aspect [front, side, rear, top] (lot P4).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Signature {
    /// Radar cross-section, E-M and A-D bands (m²).
    pub rcs: [f64; 4],
    pub rcs_low: [f64; 4],
    /// Daylight clear-air ranges (m): visual and infrared, detection and classification.
    pub visual: [f64; 4],
    pub visual_class: [f64; 4],
    pub ir: [f64; 4],
    pub ir_class: [f64; 4],
    /// Radiated noise by band (dB re 1 µPa at 1 m): VLF, LF, MF, HF.
    pub noise: [[f64; 4]; 4],
}

/// Signature types in play and the type of each unit.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Signatures { pub models: Vec<Signature>, pub of: BTreeMap<UnitId, u32> }

/// Value of an aspect table [front, side, rear, top] seen from a sensor: `rel` is the angle (rad)
/// between the target's heading and the direction from the target to the sensor, `elev` the
/// sensor's elevation seen from the target (rad). Linear between front, side and rear; the top
/// blends in with the elevation.
pub fn aspect(a: &[f64; 4], rel: f64, elev: f64) -> f64 {
    let x = math::wrap_pi(rel).abs() / (0.5 * math::PI); // 0 front, 1 side, 2 rear
    let flat = if x <= 1.0 { a[0] + (a[1] - a[0]) * x } else { a[1] + (a[2] - a[1]) * (x - 1.0) };
    let k = math::sin(elev.abs().min(0.5 * math::PI));
    flat + (a[3] - flat) * k * k
}

/// A sensor fitted to a unit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fit { pub model: u32, pub on: bool }

/// Sensor models in play, indexed by `Fit::model`.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SensorModels(pub Vec<SensorModel>);

/// Sensors fitted to each unit.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fits(pub BTreeMap<UnitId, Vec<Fit>>);

/// Classification level of a track (E9 §4): detected (frame only), classified (category),
/// identified (exact type).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Class { Detected, Classified, Identified }

/// What a side believes about one object.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track {
    /// Contact number shown to the player (never the object's id).
    pub contact: u32,
    pub first: Tick,
    pub last: Tick,
    /// Estimated position (rad, m), course (rad) and speed (m/s).
    pub lat: f64,
    pub lon: f64,
    pub alt: f64,
    pub hdg: f64,
    pub spd: f64,
    /// Radius of the position error (m, about 2 sigma).
    pub error: f64,
    pub class: Class,
    /// Domain of the object once classified (bit of AIR, SURFACE…), 0 before.
    pub domain: u8,
    /// Kinds of sensor that saw it at the last scan that did (bits of `SensorKind::bit`).
    pub by: u8,
    pub hits: u32,
}

/// The tactical picture of one side. Keyed by the object for now (perfect association, P4.7
/// replaces it); the key never leaves the engine: the interface sees contact numbers.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Picture { pub tracks: BTreeMap<UnitId, Track>, pub next_contact: u32 }

/// Pictures of every side, by side number.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pictures(pub BTreeMap<u8, Picture>);

/// A track nobody has seen for this long (s) is dropped.
pub const TRACK_DROP_S: f64 = 30.0 * 60.0;

/// Domain of a unit as a target; 0 for an aircraft parked at its base (part of the base, not a
/// flying target).
pub fn domain_of(u: &Unit) -> u8 {
    if matches!(u.task, super::Task::Grounded { .. }) { return 0; }
    match u.motion {
        Motion::Air(_) => AIR,
        Motion::Sea(_) => if u.alt < -2.0 { SUBSURFACE } else { SURFACE },
        Motion::Ground(_) => LAND,
        Motion::Kinematic => if u.alt > 50.0 { AIR } else { SURFACE },
    }
}

/// Height above the surface used for horizons (m): altitude, or a mast height for ships and
/// vehicles at the surface.
fn height(u: &Unit, domain: u8) -> f64 {
    match domain { AIR => u.alt.max(10.0), SURFACE => u.alt.max(0.0) + 15.0, LAND => 3.0, _ => 0.0 }
}

/// Line-of-sight horizon with standard refraction (4/3 earth), between two heights (m).
pub fn horizon(h1: f64, h2: f64) -> f64 { 4120.0 * (math::sqrt(h1.max(0.0)) + math::sqrt(h2.max(0.0))) }

/// Single-scan probability of detection. Placeholder of lot P4.2, replaced kind by kind by the
/// physics of P4.3 to P4.6: half the maximum range gives certainty, the maximum range one chance
/// in ten, a fourth-power fall-off between.
fn p_detect(m: &SensorModel, r: f64) -> f64 {
    let x = r / m.range_max.max(1.0);
    if x <= 0.5 { 1.0 } else if x >= 1.0 { 0.0 } else { 1.0 / (1.0 + 9.0 * math::pow((x - 0.5) / 0.5, 4.0)) }
}

/// Weather and time for the optics.
struct Light<'a> { weather: &'a crate::weather::Weather, tick: Tick }

/// Bearing (rad) from `a` to `b` on a local flat earth (sensor ranges).
fn bearing(a: &Unit, b: &Unit) -> f64 {
    math::atan2(math::wrap_pi(b.lon - a.lon) * math::cos(0.5 * (a.lat + b.lat)), b.lat - a.lat)
}

/// Probability of one look of an optical sensor (eye, camera, thermal imager), and the
/// classification it reaches (decision 3 of lot P4: reference ranges, physical factors).
/// - The reference ranges are the target's daylight clear-air ranges by aspect (DB3K), stretched
///   by the square root of the optics' magnification.
/// - Light (visual only): full above 10 000 lux, about a third at sunset, a sixth under a full
///   moon, a twentieth on a dark night; a thermal imager does not need light.
/// - Air: the visibility at the middle of the path bounds the range (a thermal imager sees half
///   again as far in haze, not through rain or snow); a solid cloud layer between sensor and
///   target hides it.
fn optical(m: &SensorModel, sg: &Signature, s: &Unit, tg: &Unit, r: f64, lux: f64, env: &Light) -> (f64, Class) {
    let ir = m.kind == SensorKind::Infrared;
    let rel = bearing(tg, s) - tg.hdg;
    let elev = math::atan2(s.alt - tg.alt, r.max(1.0));
    let (det, cls) = if ir { (aspect(&sg.ir, rel, elev), aspect(&sg.ir_class, rel, elev)) } else { (aspect(&sg.visual, rel, elev), aspect(&sg.visual_class, rel, elev)) };
    if det <= 0.0 { return (0.0, Class::Detected); }
    let (zd, zc) = (math::sqrt(m.zoom.0.max(1.0)), math::sqrt(m.zoom.1.max(1.0)));
    let light: f64 = if ir { 1.0 } else { (0.3 + 0.175 * math::log10(lux.max(1e-6))).clamp(0.05, 1.0) };
    let (mlat, mlon) = (0.5 * (s.lat + tg.lat), tg.lon + 0.5 * math::wrap_pi(s.lon - tg.lon));
    let c = env.weather.at(env.tick, mlat, mlon);
    // Solid cloud between the two.
    if c.cloud_cover >= 0.75 {
        let (lo, hi) = (s.alt.min(tg.alt), s.alt.max(tg.alt));
        if lo < c.cloud_base && hi > c.cloud_top { return (0.0, Class::Detected); }
    }
    let wet = c.precip != crate::weather::Precip::None;
    // "10 km or more" in the scenario means clear air.
    let vis = if c.visibility >= 10_000.0 { 40_000.0 } else { c.visibility } * if ir && !wet { 1.5 } else { 1.0 };
    // Smooth minimum of the lit range and the visibility (fourth-power norm).
    let shorten = |r0: f64| { let r0 = (r0 * light).max(1.0); 1.0 / math::sqrt(math::sqrt(math::pow(r0, -4.0) + math::pow(vis, -4.0))) };
    let (rd, rc) = (shorten(det * zd), shorten(cls * zc));
    let p = if r <= 0.5 * rd { 1.0 } else if r >= rd { 0.0 } else { 1.0 / (1.0 + 9.0 * math::pow((r / rd - 0.5) / 0.5, 4.0)) };
    (p, if r <= rc { Class::Identified } else { Class::Classified })
}

/// Terrain and vegetation masking (lot P4.3) on the straight path between two units, with the
/// 4/3-earth curvature: true if the ground plus the height of what stands on it (trees,
/// buildings) rises above the line. Checked only when one end is below 3 000 m and the path is
/// longer than 2 km; sampled every 2 km at most, 48 samples at most.
fn masked(land: &dyn crate::ground::Land, s: &Unit, ds: u8, t: &Unit, dt: u8, r: f64) -> bool {
    let abs_h = |u: &Unit, d: u8| match d { AIR => u.alt, LAND => u.alt + 2.5, SURFACE => u.alt.max(0.0) + 15.0, _ => u.alt };
    let (h1, h2) = (abs_h(s, ds), abs_h(t, dt));
    if h1.min(h2) > 3000.0 || r < 2000.0 { return false; }
    let n = ((r / 2000.0).ceil() as usize).clamp(4, 48);
    let re = R_EARTH * 4.0 / 3.0;
    for k in 1..n {
        let f = k as f64 / n as f64;
        let (la, lo) = (s.lat + f * (t.lat - s.lat), s.lon + f * math::wrap_pi(t.lon - s.lon));
        let d = f * r;
        // Height of the line above the curved earth at this point.
        let line = h1 + f * (h2 - h1) - d * (r - d) / (2.0 * re);
        if line > 2500.0 { continue; }
        let ground = land.elevation(la, lo).max(0.0);
        if ground + land.cover(la, lo).obstacle_height() > line { return true; }
    }
    false
}

/// Single-scan probability of detection of a radar (lot P4.3).
/// - Signal: the reference range scales with the fourth root of the target's cross-section seen
///   from the radar (aspect and elevation); SNR ∝ (R50/R)⁴, Swerling 1.
/// - Rain: two-way attenuation 1e-4 · f²(GHz) dB/km per mm/h, at the middle of the path.
/// - Sea clutter: a radar without Doppler processing loses 1.5 dB per sea state on targets
///   below 100 m at sea; ground clutter costs it 10 dB on vehicles.
/// - Notch: a pulse-Doppler radar looking down does not see a target whose radial speed is
///   under 25 m/s (beaming, hovering, ships and vehicles).
fn radar_pd(rp: RadarPhys, rcs: &[f64; 4], s: &Unit, tg: &Unit, dom: u8, r: f64, env: &Light) -> f64 {
    let rel = bearing(tg, s) - tg.hdg;
    let elev = math::atan2(s.alt - tg.alt, r.max(1.0));
    let mut sigma = aspect(rcs, rel, elev);
    if sigma <= 0.0 {
        // No DB3K value: a typical cross-section of the domain.
        sigma = match dom { AIR => 5.0, LAND => 10.0, _ => 1000.0 };
    }
    let mut loss_db = 0.0;
    let (mlat, mlon) = (0.5 * (s.lat + tg.lat), tg.lon + 0.5 * math::wrap_pi(s.lon - tg.lon));
    let c = env.weather.at(env.tick, mlat, mlon);
    if c.precip == crate::weather::Precip::Rain {
        let f = rp.frequency / 1e9;
        loss_db += 2.0 * 1e-4 * f * f * c.precip_rate * r / 1000.0;
    }
    let low = tg.alt < 100.0;
    if rp.doppler {
        if s.alt > tg.alt + 300.0 || dom != AIR {
            let radial = tg.spd * math::cos(rel);
            if radial.abs() < NOTCH { return 0.0; }
        }
    } else if dom == SURFACE || dom == AIR && low {
        loss_db += 1.5 * crate::naval::sea_state(c.wind_speed);
    } else if dom == LAND {
        loss_db += 10.0;
    }
    let snr = snr50() * math::pow(rp.r50_5m2 / r.max(1.0), 4.0) * (sigma / 5.0) * math::pow(10.0, -loss_db / 10.0);
    math::pow(PFA, 1.0 / (1.0 + snr))
}

/// ESM intercept of the strongest emitter of a target (lot P4.4): one-way link budget with the
/// emitter's main lobe, which sweeps the receiver once per scan when it lies in the scanned
/// sector. Certain 3 dB above the sensitivity, nothing 3 dB below.
fn esm_detect(m: &SensorModel, s: &Unit, tg: &Unit, r: f64, emitters: &[Emitter]) -> Option<(f64, Class)> {
    let off = math::wrap_pi(bearing(tg, s) - tg.hdg).abs();
    let mut best = f64::NEG_INFINITY;
    for e in emitters {
        // Outside the sector: sidelobes only, 30 dB below the main lobe.
        let g = if off <= e.sector { e.gain_dbi } else { e.gain_dbi - 30.0 };
        let lambda = 299_792_458.0 / e.frequency.max(1e6);
        let path = 20.0 * math::log10(lambda / (4.0 * math::PI * r.max(1.0)));
        let p_dbm = 10.0 * math::log10(e.peak_power.max(1e-3) * 1000.0) + g + path;
        best = best.max(p_dbm);
    }
    let margin = best - m.esm_dbm;
    let p = ((margin + 3.0) / 6.0).clamp(0.0, 1.0);
    (p > 0.0).then_some((p, if m.precise_id { Class::Identified } else { Class::Classified }))
}

/// Distance (m) on the sphere, fast and exact enough for sensor ranges.
fn dist(a: &Unit, b: &Unit) -> f64 {
    let dlat = b.lat - a.lat;
    let dlon = math::wrap_pi(b.lon - a.lon) * math::cos(0.5 * (a.lat + b.lat));
    R_EARTH * math::sqrt(dlat * dlat + dlon * dlon)
}

/// Grid cell of about 55 km (0.5°) used to find the targets near a sensor.
const CELL: f64 = 0.5 * math::DEG;
fn cell(u: &Unit) -> (i32, i32) { ((u.lat / CELL).floor() as i32, (u.lon / CELL).floor() as i32) }

/// One detection, before it is written into a picture.
struct Seen { side: u8, target: UnitId, kind: SensorKind, error: f64, domain: u8, class: Class }

/// The detection step (1 Hz).
#[allow(clippy::too_many_arguments)]
pub(crate) fn detect(q: Query<&Unit>, clock: Res<Clock>, models: Res<SensorModels>, fits: Res<Fits>, sigs: Res<Signatures>,
                     weather: Res<super::WeatherData>, epoch: Res<super::Epoch>, land: Res<super::LandData>, mut pics: ResMut<Pictures>) {
    let t = clock.tick;
    let second = t.0 / 100;
    // Units in id order, with their domain; a grid of the alive ones.
    let mut units: Vec<&Unit> = q.iter().collect();
    units.sort_by_key(|u| u.id);
    let doms: Vec<u8> = units.iter().map(|u| domain_of(u)).collect();
    let mut grid: BTreeMap<(i32, i32), Vec<usize>> = BTreeMap::new();
    for (i, u) in units.iter().enumerate() { if u.alive { grid.entry(cell(u)).or_default().push(i); } }
    // Emitters: flying or sailing units with radiating sensors switched on (for ESM).
    let emitting: BTreeMap<UnitId, Vec<Emitter>> = units.iter().zip(&doms).filter(|(_, d)| **d != 0).filter_map(|(u, _)| {
        let v: Vec<Emitter> = fits.0.get(&u.id)?.iter().filter(|f| f.on).filter_map(|f| models.0.get(f.model as usize)?.emitter).collect();
        (!v.is_empty()).then_some((u.id, v))
    }).collect();
    let esm = |m: &SensorModel, s: &Unit, tg: &Unit, r: f64| esm_detect(m, s, tg, r, emitting.get(&tg.id)?);
    let env = Light { weather: &weather.0, tick: t };
    let moon_fraction = crate::astro::moon_illumination(epoch.unix_start + t.0 as f64 * TICK_S);
    let utc = epoch.unix_start + t.0 as f64 * TICK_S;
    // Each sensing unit is independent: computed in parallel, gathered in id order.
    let per_unit: Vec<Vec<Seen>> = (0..units.len()).into_par_iter().map(|i| {
        let mut seen = Vec::new();
        let s = units[i];
        if !s.alive || doms[i] == 0 { return seen; }
        let Some(list) = fits.0.get(&s.id) else { return seen };
        // Light at the sensor (lux), computed once per unit carrying optics.
        let light = list.iter().any(|f| models.0.get(f.model as usize).is_some_and(|m| m.kind == SensorKind::Visual)).then(|| {
            let (sun, moon, _) = crate::astro::sun_moon_altitudes(s.lat, s.lon, utc);
            crate::astro::illuminance(sun, moon, moon_fraction, weather.0.at(t, s.lat, s.lon).cloud_cover)
        });
        for (slot, f) in list.iter().enumerate() {
            let Some(m) = models.0.get(f.model as usize) else { continue };
            // Passive sensors are never "off" for emission control, only active ones.
            if !f.on && m.kind.emits() { continue; }
            let period = (m.scan.round() as u64).max(1);
            if !(second + u64::from(s.id.0) + slot as u64).is_multiple_of(period) { continue; }
            let reach = (m.range_max / (CELL * R_EARTH)).ceil() as i32 + 1;
            let lon_reach = (f64::from(reach) / math::cos(s.lat).max(0.2)).ceil() as i32;
            let (ci, cj) = cell(s);
            for di in -reach..=reach {
                for dj in -lon_reach..=lon_reach {
                    let Some(cands) = grid.get(&(ci + di, cj + dj)) else { continue };
                    for &j in cands {
                        let tg = units[j];
                        if tg.side == s.side || m.domains & doms[j] == 0 { continue; }
                        let r = dist(s, tg);
                        if r > m.range_max { continue; }
                        let sonar = matches!(m.kind, SensorKind::SonarPassive | SensorKind::SonarActive);
                        // Sonar works in the water; every other sensor needs the line of sight.
                        if sonar {
                            if doms[i] & (SURFACE | SUBSURFACE) == 0 { continue; }
                        } else {
                            if doms[j] == SUBSURFACE || doms[i] == SUBSURFACE && m.kind != SensorKind::Esm && s.alt < -20.0 { continue; }
                            if r > horizon(height(s, doms[i]), height(tg, doms[j])) { continue; }
                            if masked(land.0.as_ref(), s, doms[i], tg, doms[j], r) { continue; }
                        }
                        let (p, class) = match m.kind {
                            SensorKind::Esm => match esm(m, s, tg, r) { Some(x) => x, None => continue },
                            SensorKind::Visual | SensorKind::Infrared => {
                                let Some(&sg) = sigs.of.get(&tg.id) else { continue };
                                optical(m, &sigs.models[sg as usize], s, tg, r, light.unwrap_or(1.0), &env)
                            }
                            SensorKind::Radar if m.radar.is_some() => {
                                let rcs = sigs.of.get(&tg.id).map(|&k| sigs.models[k as usize].rcs).unwrap_or([0.0; 4]);
                                (radar_pd(m.radar.expect("checked"), &rcs, s, tg, doms[j], r, &env), Class::Detected)
                            }
                            _ => (p_detect(m, r), Class::Detected),
                        };
                        if p <= 0.0 { continue; }
                        let draw = uniform(clock.seed, Stream::Detection, t.0, (u64::from(s.id.0) << 8) | slot as u64, u64::from(tg.id.0));
                        if draw < p {
                            let error = (m.accuracy_range + r * m.accuracy_angle).max(10.0);
                            seen.push(Seen { side: s.side, target: tg.id, kind: m.kind, error, domain: doms[j], class });
                        }
                    }
                }
            }
        }
        seen
    }).collect();
    let mut seen: Vec<Seen> = per_unit.into_iter().flatten().collect();
    // Write the detections, side by side and target by target, in a fixed order.
    seen.sort_by(|a, b| (a.side, a.target, a.kind).cmp(&(b.side, b.target, b.kind)).then(a.error.total_cmp(&b.error)));
    let by_id: BTreeMap<UnitId, &Unit> = units.iter().map(|u| (u.id, *u)).collect();
    let mut cleared: BTreeMap<(u8, UnitId), ()> = BTreeMap::new();
    for x in &seen {
        let tg = by_id[&x.target];
        let pic = pics.0.entry(x.side).or_default();
        let fresh = !pic.tracks.contains_key(&x.target);
        if fresh { pic.next_contact += 1; }
        let contact = pic.next_contact;
        let tr = pic.tracks.entry(x.target).or_insert(Track { contact, first: t, last: t, lat: tg.lat, lon: tg.lon, alt: tg.alt, hdg: tg.hdg, spd: tg.spd,
            error: x.error, class: Class::Detected, domain: 0, by: 0, hits: 0 });
        // A new scan of this second resets the sensor kinds holding the track.
        if cleared.insert((x.side, x.target), ()).is_none() { tr.by = 0; tr.error = x.error; }
        // Position noise: a deterministic offset within the error radius.
        let a = uniform(clock.seed, Stream::Detection, t.0, u64::from(x.target.0) | 1 << 40, u64::from(x.side)) * math::TAU;
        let k = uniform(clock.seed, Stream::Detection, t.0, u64::from(x.target.0) | 2 << 40, u64::from(x.side)) * 0.5;
        let e = x.error.min(tr.error);
        tr.error = e;
        tr.lat = tg.lat + k * e * math::cos(a) / R_EARTH;
        tr.lon = tg.lon + k * e * math::sin(a) / (R_EARTH * math::cos(tg.lat)).max(1.0);
        tr.alt = tg.alt;
        tr.hdg = tg.hdg;
        tr.spd = tg.spd;
        tr.last = t;
        tr.hits += 1;
        tr.by |= x.kind.bit();
        // Classification: the domain after a few radar or sonar hits, the type from a passive
        // signature (ESM) or a look (optics); refined in P4.7.
        let level = match x.kind {
            SensorKind::Esm | SensorKind::Visual | SensorKind::Infrared => x.class,
            _ if tr.hits >= 3 => Class::Classified,
            _ => Class::Detected,
        };
        if level > tr.class { tr.class = level; }
        if tr.class >= Class::Classified { tr.domain = x.domain; }
    }
    // Ageing: dead reckoning of tracks not seen this second, error growth, drop when too old.
    let drop = Tick((TRACK_DROP_S / TICK_S) as u64);
    for pic in pics.0.values_mut() {
        pic.tracks.retain(|id, tr| t.0.saturating_sub(tr.last.0) < drop.0 && by_id.get(id).is_some_and(|u| u.alive));
        for tr in pic.tracks.values_mut() {
            if tr.last == t { continue; }
            let d = tr.spd * 1.0;
            tr.lat += d * math::cos(tr.hdg) / R_EARTH;
            tr.lon += d * math::sin(tr.hdg) / (R_EARTH * math::cos(tr.lat)).max(1.0);
            tr.error += 0.1 * tr.spd + 1.0;
            tr.by = 0;
        }
    }
}
