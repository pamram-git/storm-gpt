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
}

const ROWS: i32 = 2 * HALF_LAT + 1;
const COLS: i32 = 2 * HALF_LON + 1;

impl GnssGrid {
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
    let mut g = GnssGrid { minute: Some((t / PERIOD_S).floor() as i64), lat0: space.lat, lon0: space.lon, sats: BTreeMap::new() };
    let centres = g.centres();
    let sites: Vec<_> = centres.iter().map(|&(la, lo)| site(la, lo)).collect();
    for (i, s) in space.sats.iter().enumerate() {
        let (Some(side), "nav") = (s.side, s.family()) else { continue };
        let Some(rec) = cache.0.get(i) else { continue };
        let Some(p) = ecef(rec, t) else { continue };
        let row = g.sats.entry(side).or_insert_with(|| vec![0; centres.len()]);
        for (k, &(la, lo)) in centres.iter().enumerate() {
            if elevation(sites[k], la, lo, Some(p)) >= MIN_ELEVATION { row[k] = row[k].saturating_add(1); }
        }
    }
    g
}

/// A GNSS jammer fitted to a unit (lot P11.5.b): maximum radii (m) against ground and airborne
/// receivers, position offset of its spoofing (m, 0 for a plain jammer). Off at the start.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GnssJammer {
    pub range_ground: f64,
    pub range_air: f64,
    pub spoof_offset: f64,
    pub on: bool,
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
}

impl GnssJam {
    pub fn is_empty(&self) -> bool { self.jammers.is_empty() && self.zones.is_empty() }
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
        self.world.resource::<GnssJam>().active.iter().map(|s| {
            let r = if airborne { s.range_air } else { s.range_ground };
            jam_intensity(super::motion::distance(s.lat, s.lon, lat, lon), r)
        }).fold(0.0, f64::max)
    }

    /// Takes the active jamming sources (every 10 s, with the space checks): jammers switched on
    /// of living units, at their position now, then the zones.
    pub(crate) fn run_gnss_jam(&mut self) {
        if !self.space_enabled() || self.world.resource::<GnssJam>().is_empty() { return; }
        let list: Vec<(UnitId, Vec<GnssJammer>)> = self.world.resource::<GnssJam>().jammers.iter().map(|(u, v)| (*u, v.clone())).collect();
        let mut active = Vec::new();
        for (u, v) in list {
            let Some(unit) = self.unit(u).filter(|x| x.alive) else { continue };
            for j in v.iter().filter(|j| j.on) {
                active.push(JamSource { unit: Some(u), lat: unit.lat, lon: unit.lon, range_ground: j.range_ground, range_air: j.range_air, spoof_offset: j.spoof_offset });
            }
        }
        let mut g = self.world.resource_mut::<GnssJam>();
        for z in &g.zones { active.push(JamSource { unit: None, lat: z.lat, lon: z.lon, range_ground: z.range_ground, range_air: z.range_air, spoof_offset: z.spoof_offset }); }
        g.active = active;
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
        let g = self.world.resource::<GnssGrid>();
        if g.minute.is_none() { return GnssQuality::Good; }
        GnssQuality::of(g.sats.get(&side).map_or(0, |row| row[g.cell(lat, lon)]))
    }

    /// Satellites in view for a side at a point (rad), from the current grid.
    pub fn gnss_sats_in_view(&self, side: u8, lat: f64, lon: f64) -> u8 {
        let g = self.world.resource::<GnssGrid>();
        g.sats.get(&side).map_or(0, |row| row[g.cell(lat, lon)])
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
    fn cells_clamp_to_the_edge() {
        let g = GnssGrid { minute: Some(0), lat0: 55.0 * DEG, lon0: 20.0 * DEG, sats: BTreeMap::new() };
        assert_eq!(g.cell(55.0 * DEG, 20.0 * DEG), (HALF_LAT * COLS + HALF_LON) as usize);
        assert_eq!(g.cell(-80.0 * DEG, -170.0 * DEG), 0);
        assert_eq!(g.cell(89.0 * DEG, 179.0 * DEG), (ROWS * COLS - 1) as usize);
        assert_eq!(g.centres().len(), (ROWS * COLS) as usize);
    }
}
