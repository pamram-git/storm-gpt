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
struct Seen { side: u8, target: UnitId, kind: SensorKind, error: f64, domain: u8 }

/// The detection step (1 Hz).
pub(crate) fn detect(q: Query<&Unit>, clock: Res<Clock>, models: Res<SensorModels>, fits: Res<Fits>, mut pics: ResMut<Pictures>) {
    let t = clock.tick;
    let second = t.0 / 100;
    // Units in id order, with their domain; a grid of the alive ones.
    let mut units: Vec<&Unit> = q.iter().collect();
    units.sort_by_key(|u| u.id);
    let doms: Vec<u8> = units.iter().map(|u| domain_of(u)).collect();
    let mut grid: BTreeMap<(i32, i32), Vec<usize>> = BTreeMap::new();
    for (i, u) in units.iter().enumerate() { if u.alive { grid.entry(cell(u)).or_default().push(i); } }
    // Emitters: flying or sailing units with a radiating sensor switched on (for ESM).
    let emitting: BTreeMap<UnitId, ()> = units.iter().zip(&doms)
        .filter(|(u, d)| **d != 0 && fits.0.get(&u.id).is_some_and(|v| v.iter().any(|f| f.on && models.0.get(f.model as usize).is_some_and(|m| m.kind.emits()))))
        .map(|(u, _)| (u.id, ())).collect();
    // Each sensing unit is independent: computed in parallel, gathered in id order.
    let per_unit: Vec<Vec<Seen>> = (0..units.len()).into_par_iter().map(|i| {
        let mut seen = Vec::new();
        let s = units[i];
        if !s.alive || doms[i] == 0 { return seen; }
        let Some(list) = fits.0.get(&s.id) else { return seen };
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
                        }
                        if m.kind == SensorKind::Esm && !emitting.contains_key(&tg.id) { continue; }
                        let p = p_detect(m, r);
                        if p <= 0.0 { continue; }
                        let draw = uniform(clock.seed, Stream::Detection, t.0, (u64::from(s.id.0) << 8) | slot as u64, u64::from(tg.id.0));
                        if draw < p {
                            let error = (m.accuracy_range + r * m.accuracy_angle).max(10.0);
                            seen.push(Seen { side: s.side, target: tg.id, kind: m.kind, error, domain: doms[j] });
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
            SensorKind::Esm | SensorKind::Visual | SensorKind::Infrared => Class::Identified,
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
