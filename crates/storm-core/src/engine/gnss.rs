//! GNSS (lot P11.5): a playful approximation, not a radio simulation (decision of P, 28/11/2026).
//!
//! P11.5.a — background quality. Each side uses the navigation constellations it is given (GPS
//! and Galileo for blue, GLONASS for red in the Baltic scenarios). Every minute of simulated time,
//! the satellites of each side seen above 10° are counted on a coarse grid of 2° cells around the
//! reference point of the theatre, and each cell gets one of three levels:
//! good (6 or more), moderate (4 or 5), poor (fewer than 4: no position fix).
//!
//! The grid is a pure function of the minute (and of the satellites in service): it is not saved,
//! only recomputed, so a save and its reload give the same values bit for bit.
//!
//! P11.5.b/c — jamming. A GNSS jammer (base sensor of kind `gnss-jammer`) has a maximum radius
//! against ground receivers and another against airborne ones; the scenario can add zones (drawn
//! circles, the background jamming of Kaliningrad). Intensity, 0 to 1, by rule `gnss-jam-v1`
//! (validated by P, 28/11/2026): full up to a third of the maximum radius, then falling linearly
//! to zero at the maximum radius. A jammer hits every receiver in its zone, of any side: the
//! sources stress that Pole-21 and the Kaliningrad jamming disturb Russian users too. The active
//! sources (jammers switched on, zones) are taken every 10 s of simulated time and saved.

use super::space::{ecef, elevation, site, Space, SpaceCache, MIN_ELEVATION};
use super::{Engine, UnitId};
use crate::math::DEG;
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Size of a grid cell (rad): 2°.
pub const CELL: f64 = 2.0 * DEG;
/// Half extent of the grid around the reference point, in cells (latitude, longitude):
/// ±8° by ±12°, enough for every theatre of STORM. Points further out take the edge cell.
const HALF_LAT: i32 = 4;
const HALF_LON: i32 = 6;
/// Grid recomputed every minute of simulated time (s).
pub const PERIOD_S: f64 = 60.0;
/// Satellites in view for a good and for a moderate level.
pub const GOOD_SATS: u8 = 6;
pub const FIX_SATS: u8 = 4;

/// Background GNSS quality at a point (lot P11.5.a).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GnssQuality {
    /// No position fix (fewer than four satellites): inertial navigation only.
    Poor,
    Moderate,
    Good,
}

impl GnssQuality {
    /// Horizontal position error (m, circular) of a receiver at this level; none without a fix.
    pub fn error_m(self) -> Option<f64> {
        match self { GnssQuality::Good => Some(5.0), GnssQuality::Moderate => Some(15.0), GnssQuality::Poor => None }
    }
    pub fn label(self) -> &'static str {
        match self { GnssQuality::Good => "good", GnssQuality::Moderate => "moderate", GnssQuality::Poor => "poor" }
    }
    fn of(n: u8) -> GnssQuality {
        if n >= GOOD_SATS { GnssQuality::Good } else if n >= FIX_SATS { GnssQuality::Moderate } else { GnssQuality::Poor }
    }
}

/// Grid of satellites in view per side for one minute (not saved).
#[derive(Clone, Debug, Default, Resource)]
pub struct GnssGrid {
    /// Minute the grid was computed for (Unix time / 60), none before the first computation.
    pub minute: Option<i64>,
    /// Centre of the grid (rad), the reference point of the space domain.
    pub lat0: f64,
    pub lon0: f64,
    /// Satellites in view per side, row by row from the south-west cell.
    pub sats: BTreeMap<u8, Vec<u8>>,
    /// Military communications satellites in view per side and cell (indices in `Space.sats`,
    /// same cells, lot P11.6.b): a jammer can neutralise one of them (lot P11.6.e).
    pub comms: BTreeMap<u8, Vec<Vec<u16>>>,
}

const ROWS: i32 = 2 * HALF_LAT + 1;
const COLS: i32 = 2 * HALF_LON + 1;

impl GnssGrid {
    /// Military communications satellites of a side in view at a point (rad), indices in
    /// `Space.sats` (lot P11.6.b).
    pub fn comms_in_view(&self, side: u8, lat: f64, lon: f64) -> &[u16] {
        self.comms.get(&side).map_or(&[], |row| row[self.cell(lat, lon)].as_slice())
    }
    fn cell(&self, lat: f64, lon: f64) -> usize {
        let r = (((lat - self.lat0) / CELL).round() as i32).clamp(-HALF_LAT, HALF_LAT) + HALF_LAT;
        let c = (((lon - self.lon0) / CELL).round() as i32).clamp(-HALF_LON, HALF_LON) + HALF_LON;
        (r * COLS + c) as usize
    }
    /// Centre (rad) of every cell, in grid order.
    pub fn centres(&self) -> Vec<(f64, f64)> {
        (0..ROWS).flat_map(|r| (0..COLS).map(move |c| (r, c)))
            .map(|(r, c)| (self.lat0 + (r - HALF_LAT) as f64 * CELL, self.lon0 + (c - HALF_LON) as f64 * CELL)).collect()
    }
}

/// Counts the navigation satellites of each side above 10° on every cell at Unix time `t`.
fn compute(space: &Space, cache: &SpaceCache, t: f64) -> GnssGrid {
    let mut g = GnssGrid { minute: Some((t / PERIOD_S).floor() as i64), lat0: space.lat, lon0: space.lon, sats: BTreeMap::new(), comms: BTreeMap::new() };
    let centres = g.centres();
    let sites: Vec<_> = centres.iter().map(|&(la, lo)| site(la, lo)).collect();
    for (i, s) in space.sats.iter().enumerate() {
        // Navigation constellations (lot P11.5.a) and military communications satellites (lot
        // P11.6.b; the commercial constellations get a statistical coverage, P11.6.d).
        let Some(side) = s.side else { continue };
        let comms = s.category == "milsatcom-satellite";
        if s.family() != "nav" && !comms { continue; }
        let Some(rec) = cache.0.get(i) else { continue };
        let Some(p) = ecef(rec, t) else { continue };
        if comms {
            let row = g.comms.entry(side).or_insert_with(|| vec![Vec::new(); centres.len()]);
            for (k, &(la, lo)) in centres.iter().enumerate() {
                if elevation(sites[k], la, lo, Some(p)) >= MIN_ELEVATION { row[k].push(i as u16); }
            }
            continue;
        }
        let row = g.sats.entry(side).or_insert_with(|| vec![0; centres.len()]);
        for (k, &(la, lo)) in centres.iter().enumerate() {
            if elevation(sites[k], la, lo, Some(p)) >= MIN_ELEVATION { row[k] = row[k].saturating_add(1); }
        }
    }
    g
}

/// Coverage of a military satellite terminal of a side at a point (rad) (lot P11.6.b): see
/// `Engine::satcom_covered`.
pub fn satcom_cover(space: &Space, grid: &GnssGrid, side: u8, lat: f64, lon: f64) -> bool {
    if !space.enabled || grid.minute.is_none() || !space.sats.iter().any(|s| s.side == Some(side) && s.category == "milsatcom-satellite") { return true; }
    !grid.comms_in_view(side, lat, lon).is_empty()
}

/// A GNSS jammer fitted to a unit (lot P11.5.b): maximum radii (m) against ground and airborne
/// receivers, position offset of its spoofing (m, 0 for a plain jammer). Off at the start.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GnssJammer {
    pub range_ground: f64,
    pub range_air: f64,
    pub spoof_offset: f64,
    pub on: bool,
    /// Radiated power (W) and centre of the jammed band (Hz): heard by ESM and listening
    /// satellites while on (lot P11.5.h).
    pub power: f64,
    pub frequency: f64,
}

/// Emitters of the GNSS jammers switched on of a unit (lot P11.5.h), with their band.
pub fn emitters_of(g: &GnssJam, unit: UnitId) -> Vec<(super::sense::Emitter, (f64, f64))> {
    g.jammers.get(&unit).map(|v| v.iter().filter(|j| j.on && j.power > 0.0).map(|j| {
        let band = (j.frequency * 0.9, j.frequency * 1.1);
        (super::sense::Emitter { peak_power: j.power, gain_dbi: 0.0, frequency: j.frequency, sector: crate::math::PI }, band)
    }).collect()).unwrap_or_default()
}

/// A jamming zone of the scenario (lot P11.5.c): drawn circle or background jamming, centre (rad).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GnssZone {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub range_ground: f64,
    pub range_air: f64,
    pub spoof_offset: f64,
}

/// A jamming source active at the last check: a jammer switched on (with its unit) or a zone.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct JamSource {
    pub unit: Option<UnitId>,
    pub lat: f64,
    pub lon: f64,
    pub range_ground: f64,
    pub range_air: f64,
    pub spoof_offset: f64,
}

/// GNSS jamming state (saved, format 28).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Resource)]
pub struct GnssJam {
    pub jammers: BTreeMap<UnitId, Vec<GnssJammer>>,
    pub zones: Vec<GnssZone>,
    /// Sources taken at the last check (every 10 s), in unit order then zone order.
    pub active: Vec<JamSource>,
    /// Weapon models guided by satellite navigation (lot P11.5.e), with their resistance (0-3).
    pub guided: BTreeMap<u32, u8>,
    /// Uncrewed aircraft (lot P11.5.f): they drift on inertial navigation without a fix.
    pub drones: std::collections::BTreeSet<UnitId>,
    /// Drones and ships navigating without satellites at the last check (lot P11.5.f/g).
    pub lost: std::collections::BTreeSet<UnitId>,
    /// Drones and ships led astray by spoofing (lot P11.5.d): offset already taken (m) and
    /// whether the crew or the operator has noticed it ("position douteuse").
    pub spoofed: BTreeMap<UnitId, Spoofed>,
    /// GNSS events for the journal of the application (lot P11.5.g), the last 200.
    pub events: Vec<GnssEvent>,
}

/// A drone or a ship under spoofing (lot P11.5.d).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spoofed {
    pub taken: f64,
    pub noticed: bool,
}

/// What happened to the navigation of a drone or a ship (lot P11.5.g).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GnssEventKind { Lost, Regained, SpoofNoticed }

/// A GNSS event: tick, unit, side of the unit, kind.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GnssEvent {
    pub tick: super::Tick,
    pub unit: UnitId,
    pub side: u8,
    pub kind: GnssEventKind,
}

impl GnssJam {
    pub fn is_empty(&self) -> bool { self.jammers.is_empty() && self.zones.is_empty() }
}

/// Jamming intensity (0 to 1) at a point for a ground or an airborne receiver: the strongest of
/// the active sources.
pub fn jamming_at(g: &GnssJam, lat: f64, lon: f64, airborne: bool) -> f64 {
    g.active.iter().map(|s| {
        let r = if airborne { s.range_air } else { s.range_ground };
        jam_intensity(super::motion::distance(s.lat, s.lon, lat, lon), r)
    }).fold(0.0, f64::max)
}

/// Background quality of a side at a point from a grid (good before the first computation).
pub fn quality_at(g: &GnssGrid, side: u8, lat: f64, lon: f64) -> GnssQuality {
    if g.minute.is_none() { return GnssQuality::Good; }
    GnssQuality::of(g.sats.get(&side).map_or(0, |row| row[g.cell(lat, lon)]))
}

/// Circular error (m) of an inertial guidance without satellites, by time of flight (s): 30 m
/// for 100 s of flight (USAF JDAM fact sheet: 5 m with GPS, 30 m on inertial alone for flights
/// under 100 s), growing in proportion, never better than the satellite CEP.
pub const INS_CEP_PER_100S: f64 = 30.0;
/// CEP (m) of a satellite-guided weapon that publishes none: 5 m (JDAM with GPS, same sheet).
pub const GNSS_CEP_DEFAULT: f64 = 5.0;

/// Degradation (0 to 1) of a satellite-guided weapon (rule gnss-guided-v1, lot P11.5.e): the
/// jamming intensity on its target for an airborne receiver, at least 1 without a fix and 0.25
/// with a moderate background quality, reduced by a quarter per point of resistance.
pub fn degradation(jam: f64, quality: GnssQuality, resist: u8) -> f64 {
    let q = match quality { GnssQuality::Poor => 1.0, GnssQuality::Moderate => 0.25, GnssQuality::Good => 0.0 };
    jam.max(q).clamp(0.0, 1.0) * (1.0 - 0.25 * f64::from(resist.min(3)))
}

/// Spoofing at a point (lot P11.5.d): offset (m) and direction (rad) of the strongest spoofing
/// source whose intensity reaches the lost threshold. The direction is drawn once per source
/// (its unit, or its zone).
pub fn spoof_at(g: &GnssJam, seed: u64, lat: f64, lon: f64, airborne: bool) -> Option<(f64, f64)> {
    let mut best: Option<(f64, f64, u64)> = None;
    for (i, s) in g.active.iter().enumerate().filter(|(_, s)| s.spoof_offset > 0.0) {
        let r = if airborne { s.range_air } else { s.range_ground };
        let k = jam_intensity(super::motion::distance(s.lat, s.lon, lat, lon), r);
        if k < LOST_THRESHOLD || best.is_some_and(|(bk, _, _)| bk >= k) { continue; }
        let tag = s.unit.map_or(0x5000_0000 + i as u64, |u| u.0 as u64);
        best = Some((k, s.spoof_offset, tag));
    }
    best.map(|(_, off, tag)| (off, crate::math::TAU * crate::rng::uniform(seed, crate::rng::Stream::Gnss, tag, 1, 0)))
}

/// Chance per minute that a spoofed crew or operator notices it (validated by P, 28/11/2026):
/// 20 %, 50 % with a second source of position (a ship's navigation radar).
pub const NOTICE_PER_MIN: f64 = 0.2;
pub const NOTICE_PER_MIN_SECOND_SOURCE: f64 = 0.5;
/// Pace at which a spoofed unit is led astray: 10 % of its speed, up to the offset.
pub const SPOOF_PACE: f64 = 0.1;

/// Drift of inertial navigation (rule gnss-drift-v1, validated by P, 28/11/2026): 1 % of the
/// distance travelled without satellites, generic for every drone and ship in v1.
pub const DRIFT_SHARE: f64 = 0.01;
/// Degradation from which a drone or a ship navigates on inertial alone.
pub const LOST_THRESHOLD: f64 = 0.5;

/// CEP (m) of a satellite-guided weapon degraded by `k` (0 to 1) after `tof` seconds of flight:
/// from its published CEP towards that of its inertial guidance.
pub fn degraded_cep(cep: f64, k: f64, tof: f64) -> f64 {
    let ins = cep.max(INS_CEP_PER_100S * tof.max(0.0) / 100.0);
    cep + (ins - cep) * k.clamp(0.0, 1.0)
}

/// Intensity (0 to 1) of a jammer of maximum radius `range` at distance `d` (rule gnss-jam-v1).
pub fn jam_intensity(d: f64, range: f64) -> f64 {
    if range <= 0.0 || d >= range { return 0.0; }
    let full = range / 3.0;
    if d <= full { 1.0 } else { (range - d) / (range - full) }
}

impl Engine {
    /// Fits GNSS jammers to a unit (lot P11.5.b), switched off.
    pub fn fit_gnss_jammers(&mut self, unit: UnitId, j: Vec<GnssJammer>) -> Result<(), String> {
        if !self.index.contains_key(&unit) { return Err(format!("unknown unit {}", unit.0)); }
        if !j.is_empty() { self.world.resource_mut::<GnssJam>().jammers.insert(unit, j); }
        Ok(())
    }

    /// Adds a jamming zone of the scenario (lot P11.5.c), active from the next check.
    pub fn add_gnss_zone(&mut self, z: GnssZone) { self.world.resource_mut::<GnssJam>().zones.push(z); }

    /// GNSS jammers of a unit.
    pub fn gnss_jammers(&self, unit: UnitId) -> Option<&Vec<GnssJammer>> { self.world.resource::<GnssJam>().jammers.get(&unit) }

    /// The jamming state (jammers, zones, active sources).
    pub fn gnss_jam(&self) -> &GnssJam { self.world.resource::<GnssJam>() }

    /// Jamming intensity (0 to 1) at a point (rad) for a ground or an airborne receiver: the
    /// strongest of the active sources. Nothing when space is off.
    pub fn gnss_jamming(&self, lat: f64, lon: f64, airborne: bool) -> f64 {
        if !self.space_enabled() { return 0.0; }
        jamming_at(self.world.resource::<GnssJam>(), lat, lon, airborne)
    }

    /// Marks a weapon model as guided by satellite navigation (lot P11.5.e), resistance 0 to 3.
    pub fn set_gnss_guided(&mut self, weapon: u32, resist: u8) { self.world.resource_mut::<GnssJam>().guided.insert(weapon, resist.min(3)); }

    /// Marks an uncrewed aircraft (lot P11.5.f).
    pub fn set_gnss_drone(&mut self, unit: UnitId) { self.world.resource_mut::<GnssJam>().drones.insert(unit); }

    /// Spoofing state of a drone or a ship (lot P11.5.d).
    pub fn gnss_spoofed(&self, unit: UnitId) -> Option<Spoofed> { self.world.resource::<GnssJam>().spoofed.get(&unit).copied() }

    /// Whether a drone or a ship navigates without satellites (at the last 10 s check).
    pub fn gnss_lost(&self, unit: UnitId) -> bool { self.world.resource::<GnssJam>().lost.contains(&unit) }

    /// Inertial drift of drones and surface ships without a fix (every 10 s, lot P11.5.f): each
    /// is moved by 1 % of the distance it covered in the interval, always in the same direction
    /// (drawn once per unit), weighted by the degradation. Back under satellites, it steers back
    /// onto its route by itself.
    pub(crate) fn run_gnss_drift(&mut self) {
        if !self.space_enabled() { return; }
        const DT: f64 = 10.0;
        let seed = self.seed();
        let (drones, active_empty, mut spoofed, prev_lost) = { let g = self.world.resource::<GnssJam>(); (g.drones.clone(), g.active.is_empty(), g.spoofed.clone(), g.lost.clone()) };
        let mut events: Vec<GnssEvent> = Vec::new();
        let mut moves: Vec<(UnitId, f64, f64)> = Vec::new();
        let mut lost = std::collections::BTreeSet::new();
        for u in self.units().into_iter().filter(|u| u.alive) {
            let dom = super::sense::domain_of(&u);
            let drone = drones.contains(&u.id) && dom == super::sense::AIR;
            let ship = matches!(u.motion, super::Motion::Sea(_)) && dom == super::sense::SURFACE;
            if !drone && !ship { continue; }
            let jam = if active_empty { 0.0 } else { jamming_at(self.world.resource::<GnssJam>(), u.lat, u.lon, drone) };
            let k = degradation(jam, quality_at(self.world.resource::<GnssGrid>(), u.side, u.lat, u.lon), 0);
            if k < LOST_THRESHOLD { continue; }
            // Lot P11.5.d: spoofing leads the unit astray until its crew or operator notices it,
            // then it navigates on inertial like a jammed one.
            let spoof = if active_empty { None } else { spoof_at(self.world.resource::<GnssJam>(), seed, u.lat, u.lon, drone) };
            if let Some((off, brg)) = spoof {
                let st = spoofed.get(&u.id).copied().unwrap_or(Spoofed { taken: 0.0, noticed: false });
                if !st.noticed {
                    let p_min = if ship { NOTICE_PER_MIN_SECOND_SOURCE } else { NOTICE_PER_MIN };
                    let p = 1.0 - crate::math::pow(1.0 - p_min, DT / 60.0);
                    let draw = crate::rng::uniform(seed, crate::rng::Stream::Gnss, u.id.0 as u64, 2, self.tick().0);
                    if draw < p {
                        spoofed.insert(u.id, Spoofed { noticed: true, ..st });
                        events.push(GnssEvent { tick: self.tick(), unit: u.id, side: u.side, kind: GnssEventKind::SpoofNoticed });
                    } else {
                        let step = (SPOOF_PACE * u.spd.max(0.0) * DT).min((off - st.taken).max(0.0));
                        spoofed.insert(u.id, Spoofed { taken: st.taken + step, noticed: false });
                        if step > 0.0 { let (la, lo) = super::motion::destination(u.lat, u.lon, brg, step); moves.push((u.id, la, lo)); }
                        continue;
                    }
                }
            }
            lost.insert(u.id);
            let d = DRIFT_SHARE * u.spd.max(0.0) * DT * k;
            if d <= 0.0 { continue; }
            let brg = crate::math::TAU * crate::rng::uniform(seed, crate::rng::Stream::Gnss, u.id.0 as u64, 0, 0);
            let (la, lo) = super::motion::destination(u.lat, u.lon, brg, d);
            moves.push((u.id, la, lo));
        }
        for (id, la, lo) in moves {
            if let Some(&e) = self.index.get(&id) && let Some(mut x) = self.world.get_mut::<super::Unit>(e) { x.lat = la; x.lon = lo; }
        }
        // Journal: navigation lost and regained (lot P11.5.g); spoofing forgotten out of its zone.
        let t = self.tick();
        let side = |e: &Engine, id: UnitId| e.unit(id).map_or(0, |u| u.side);
        for id in lost.difference(&prev_lost) { events.push(GnssEvent { tick: t, unit: *id, side: side(self, *id), kind: GnssEventKind::Lost }); }
        for id in prev_lost.difference(&lost) { events.push(GnssEvent { tick: t, unit: *id, side: side(self, *id), kind: GnssEventKind::Regained }); }
        events.sort_by_key(|e| (e.unit, e.kind as u8));
        let still: std::collections::BTreeSet<UnitId> = lost.iter().copied().chain(spoofed.iter().filter(|(_, s)| !s.noticed).map(|(u, _)| *u)).collect();
        spoofed.retain(|u, _| still.contains(u));
        let mut g = self.world.resource_mut::<GnssJam>();
        g.lost = lost;
        g.spoofed = spoofed;
        g.events.extend(events);
        let n = g.events.len();
        if n > 200 { g.events.drain(..n - 200); }
    }

    /// Takes the active jamming sources (every 10 s, with the space checks): jammers switched on
    /// of living units, at their position now, then the zones.
    pub(crate) fn run_gnss_jam(&mut self) {
        if !self.space_enabled() || self.world.resource::<GnssJam>().is_empty() { return; }
        let active = self.gnss_sources();
        self.world.resource_mut::<GnssJam>().active = active;
    }

    /// The jamming sources as they are now: jammers switched on of living units, at their
    /// position, then the zones (what the check every 10 s takes; also read by the display
    /// before the first check, defect D3 of the manual).
    pub fn gnss_sources(&self) -> Vec<JamSource> {
        let g = self.world.resource::<GnssJam>();
        let mut active = Vec::new();
        for (u, v) in &g.jammers {
            let Some(unit) = self.unit(*u).filter(|x| x.alive) else { continue };
            for j in v.iter().filter(|j| j.on) {
                active.push(JamSource { unit: Some(*u), lat: unit.lat, lon: unit.lon, range_ground: j.range_ground, range_air: j.range_air, spoof_offset: j.spoof_offset });
            }
        }
        for z in &g.zones { active.push(JamSource { unit: None, lat: z.lat, lon: z.lon, range_ground: z.range_ground, range_air: z.range_air, spoof_offset: z.spoof_offset }); }
        active
    }

    /// Recomputes the GNSS grid when the minute has changed (called with the space checks, every
    /// 10 s of simulated time). The grid is computed at the start of the minute, so the value
    /// does not depend on when the check runs.
    pub(crate) fn run_gnss(&mut self) {
        if !self.space_enabled() { return; }
        // Minute of the last space check (ticks ≡ 250 mod 1000): the same after a reload as in a
        // continuous run.
        let t = self.tick().0;
        if t < super::space::SPACE_PHASE { self.world.resource_mut::<GnssGrid>().minute = None; return; }
        let last = (t - super::space::SPACE_PHASE) / 1000 * 1000 + super::space::SPACE_PHASE;
        let unix = self.start() + last as f64 * crate::time::TICK_S;
        let minute = (unix / PERIOD_S).floor() as i64;
        if self.world.resource::<GnssGrid>().minute == Some(minute) { return; }
        let g = compute(self.world.resource::<Space>(), self.world.resource::<SpaceCache>(), minute as f64 * PERIOD_S);
        *self.world.resource_mut::<GnssGrid>() = g;
    }

    /// Background GNSS quality for a side at a point (rad). Good everywhere when space is off
    /// (the engine of before: guided weapons as precise as published).
    pub fn gnss_quality(&self, side: u8, lat: f64, lon: f64) -> GnssQuality {
        if !self.space_enabled() { return GnssQuality::Good; }
        quality_at(self.world.resource::<GnssGrid>(), side, lat, lon)
    }

    /// Satellites in view for a side at a point (rad), from the current grid.
    pub fn gnss_sats_in_view(&self, side: u8, lat: f64, lon: f64) -> u8 {
        let g = self.world.resource::<GnssGrid>();
        g.sats.get(&side).map_or(0, |row| row[g.cell(lat, lon)])
    }

    /// Whether a side has military communications satellites in the scenario (lot P11.6.b).
    pub fn satcom_systems(&self, side: u8) -> bool {
        self.world.resource::<Space>().sats.iter().any(|s| s.side == Some(side) && s.category == "milsatcom-satellite")
    }

    /// Military communications satellites of a side above 10° at a point (rad), from the current
    /// grid (lot P11.6.b).
    pub fn satcom_sats_in_view(&self, side: u8, lat: f64, lon: f64) -> u8 {
        self.world.resource::<GnssGrid>().comms_in_view(side, lat, lon).len() as u8
    }

    /// Whether a satellite terminal of a side is covered at a point (rad) (lot P11.6.b; decisions
    /// of P, 28/11/2026): any communications satellite of the side above 10° (allies pool their
    /// satellites). Covered everywhere when space is off, before the first computation, or when
    /// the side has no communications satellite in the scenario (means not entered).
    pub fn satcom_covered(&self, side: u8, lat: f64, lon: f64) -> bool {
        satcom_cover(self.world.resource::<Space>(), self.world.resource::<GnssGrid>(), side, lat, lon)
    }

    /// Whether a unit carries a military satellite terminal (lot P11.6.c).
    pub fn has_milsatcom(&self, unit: UnitId) -> bool {
        let c = self.world.resource::<super::comms::Comms>();
        c.fits.get(&unit).is_some_and(|v| v.iter().any(|f| c.models.get(f.model as usize).is_some_and(|m| m.family == super::comms::MILSATCOM_FAMILY)))
    }

    /// Whether a unit's military satellite terminal is out of coverage now (lot P11.6.c): its
    /// satellite link to the side is cut, its other means remain.
    pub fn satcom_out(&self, unit: UnitId) -> bool {
        self.has_milsatcom(unit) && self.unit(unit).is_some_and(|u| !self.satcom_covered(u.side, u.lat, u.lon))
    }

    /// The current grid (cell centres and satellites in view per side), for the map and tools.
    pub fn gnss_grid(&self) -> &GnssGrid { self.world.resource::<GnssGrid>() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_follow_the_count() {
        assert_eq!(GnssQuality::of(9), GnssQuality::Good);
        assert_eq!(GnssQuality::of(6), GnssQuality::Good);
        assert_eq!(GnssQuality::of(5), GnssQuality::Moderate);
        assert_eq!(GnssQuality::of(4), GnssQuality::Moderate);
        assert_eq!(GnssQuality::of(3), GnssQuality::Poor);
        assert_eq!(GnssQuality::Poor.error_m(), None);
        assert!(GnssQuality::Good.error_m() < GnssQuality::Moderate.error_m());
    }

    #[test]
    fn intensity_is_full_to_a_third_then_linear() {
        assert_eq!(jam_intensity(0.0, 30_000.0), 1.0);
        assert_eq!(jam_intensity(10_000.0, 30_000.0), 1.0);
        assert!((jam_intensity(20_000.0, 30_000.0) - 0.5).abs() < 1e-12);
        assert_eq!(jam_intensity(30_000.0, 30_000.0), 0.0);
        assert_eq!(jam_intensity(40_000.0, 30_000.0), 0.0);
        assert_eq!(jam_intensity(5.0, 0.0), 0.0);
    }

    #[test]
    fn guided_cep_moves_towards_inertial() {
        // JDAM: 5 m with GPS; jammed after 60 s of flight: 18 m inertial; half jammed: 11.5 m.
        assert_eq!(degraded_cep(5.0, 0.0, 60.0), 5.0);
        assert!((degraded_cep(5.0, 1.0, 60.0) - 18.0).abs() < 1e-9);
        assert!((degraded_cep(5.0, 0.5, 60.0) - 11.5).abs() < 1e-9);
        // A short flight never makes the weapon better than its published CEP.
        assert_eq!(degraded_cep(5.0, 1.0, 5.0), 5.0);
        assert_eq!(degradation(0.0, GnssQuality::Good, 0), 0.0);
        assert_eq!(degradation(0.0, GnssQuality::Poor, 0), 1.0);
        assert_eq!(degradation(0.1, GnssQuality::Moderate, 0), 0.25);
        assert_eq!(degradation(1.0, GnssQuality::Good, 2), 0.5);
    }

    #[test]
    fn cells_clamp_to_the_edge() {
        let g = GnssGrid { minute: Some(0), lat0: 55.0 * DEG, lon0: 20.0 * DEG, sats: BTreeMap::new(), comms: BTreeMap::new() };
        assert_eq!(g.cell(55.0 * DEG, 20.0 * DEG), (HALF_LAT * COLS + HALF_LON) as usize);
        assert_eq!(g.cell(-80.0 * DEG, -170.0 * DEG), 0);
        assert_eq!(g.cell(89.0 * DEG, 179.0 * DEG), (ROWS * COLS - 1) as usize);
        assert_eq!(g.centres().len(), (ROWS * COLS) as usize);
    }
}
