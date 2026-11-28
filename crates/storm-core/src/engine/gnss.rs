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

use super::space::{ecef, elevation, site, Space, SpaceCache, MIN_ELEVATION};
use super::Engine;
use crate::math::DEG;
use bevy_ecs::prelude::Resource;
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

impl Engine {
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
    fn cells_clamp_to_the_edge() {
        let g = GnssGrid { minute: Some(0), lat0: 55.0 * DEG, lon0: 20.0 * DEG, sats: BTreeMap::new() };
        assert_eq!(g.cell(55.0 * DEG, 20.0 * DEG), (HALF_LAT * COLS + HALF_LON) as usize);
        assert_eq!(g.cell(-80.0 * DEG, -170.0 * DEG), 0);
        assert_eq!(g.cell(89.0 * DEG, 179.0 * DEG), (ROWS * COLS - 1) as usize);
        assert_eq!(g.centres().len(), (ROWS * COLS) as usize);
    }
}
