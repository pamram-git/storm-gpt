//! Ground vehicle motion (lot P3.4, study E5 §2, requirement F-71): speed set by the land cover,
//! the slope and the vehicle's running gear, without a road network (lot P6).
//!
//! - The vehicle's road speed (base maximum speed) is multiplied by a land-cover factor (tracked
//!   and wheeled vehicles differ most in forest, crops and wetland) and a slope factor; water and
//!   slopes beyond the running gear's limit stop the vehicle at their edge (no path finding yet).
//! - The terrain is read a few tens of metres ahead along the heading, so a vehicle stops before
//!   entering what it cannot cross.
//! - The engine works as if the vehicle ran on a road at `speed / factor`: rough ground costs fuel
//!   per kilometre as it costs speed.
//!
//! Land data (elevation, cover) comes from outside the engine through the `Land` trait.

use crate::math;
use serde::{Deserialize, Serialize};

/// Land cover classes (ESA WorldCover 2021 legend).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Cover { Unknown, Tree, Shrub, Grass, Crop, Built, Bare, Snow, Water, Wetland, Mangrove, Moss }

impl Cover {
    /// From the WorldCover class code (10, 20 … 100).
    pub fn from_worldcover(code: u8) -> Cover {
        match code {
            10 => Cover::Tree, 20 => Cover::Shrub, 30 => Cover::Grass, 40 => Cover::Crop, 50 => Cover::Built,
            60 => Cover::Bare, 70 => Cover::Snow, 80 => Cover::Water, 90 => Cover::Wetland, 95 => Cover::Mangrove,
            100 => Cover::Moss, _ => Cover::Unknown,
        }
    }
    /// Share of the road speed kept off road (tracked, wheeled). Built-up areas are taken as
    /// streets, slower than an open road. `Unknown` (no land data) leaves the speed unchanged.
    pub fn factor(self, tracked: bool) -> f64 {
        let (t, w) = match self {
            Cover::Unknown => (1.0, 1.0),
            Cover::Grass => (0.80, 0.60),
            Cover::Bare => (0.80, 0.65),
            Cover::Crop => (0.70, 0.45),
            Cover::Shrub => (0.60, 0.40),
            Cover::Moss => (0.50, 0.30),
            Cover::Snow => (0.50, 0.35),
            Cover::Built => (0.50, 0.60),
            Cover::Tree => (0.25, 0.10),
            Cover::Wetland | Cover::Mangrove => (0.20, 0.05),
            Cover::Water => (0.0, 0.0),
        };
        if tracked { t } else { w }
    }
}

impl Cover {
    /// Typical height (m) of what stands on this cover above the bare ground (trees, buildings,
    /// shrubs, standing crops): added to the bare-earth relief for ground-level lines of sight
    /// (decision 1 of lot P3, risk R-D9). Class averages, not measurements.
    pub fn obstacle_height(self) -> f64 {
        match self {
            Cover::Tree => 15.0,
            Cover::Built => 10.0,
            Cover::Mangrove => 8.0,
            Cover::Shrub => 2.0,
            Cover::Crop => 1.0,
            Cover::Wetland => 0.5,
            _ => 0.0,
        }
    }
}

/// Land data seen by the engine. Implementations must be deterministic (same answer for the
/// same point on every platform); they are shared by the threads of a step.
pub trait Land: Send + Sync {
    /// Ground elevation (m) at (lat, lon) in radians.
    fn elevation(&self, lat: f64, lon: f64) -> f64;
    /// Land cover at (lat, lon) in radians.
    fn cover(&self, lat: f64, lon: f64) -> Cover;
    /// Height (m, sea level at least) that a ground-level line of sight meets at (lat, lon) in
    /// radians: ground plus the obstacle height of the cover. Implementations may answer on a
    /// coarser grid (detection masking, lot P4.9).
    fn sight_height(&self, lat: f64, lon: f64) -> f64 { self.elevation(lat, lon).max(0.0) + self.cover(lat, lon).obstacle_height() }
}

/// No land data: sea level, unknown cover.
pub struct Flat;
impl Land for Flat {
    fn elevation(&self, _: f64, _: f64) -> f64 { 0.0 }
    fn cover(&self, _: f64, _: f64) -> Cover { Cover::Unknown }
}

/// Steepest grade (rise over run) a running gear climbs: 60 % tracked, 45 % wheeled.
pub fn grade_limit(tracked: bool) -> f64 { if tracked { 0.60 } else { 0.45 } }

/// Share of the speed kept on a grade (positive uphill): uphill, linear from 1 on the flat to 0.2
/// at the limit, 0 beyond; downhill, slowed only past half the limit (braking), never below 0.4.
pub fn slope_factor(grade: f64, tracked: bool) -> f64 {
    let lim = grade_limit(tracked);
    if grade.abs() > lim { return 0.0; }
    if grade >= 0.0 { 1.0 - 0.8 * grade / lim } else { (1.0 - (-grade - 0.5 * lim).max(0.0) / lim * 1.2).max(0.4) }
}

/// Lot P20.5: walking speed (m/s) of infantry on foot, on a road or open ground (5.4 km/h, STORM
/// assumption). A ground model with this road speed, no engine table and no fuel walks.
pub const FOOT_SPEED: f64 = 1.5;

impl Cover {
    /// Lot P20.5: share of the walking speed kept on this cover (no running gear: woods and built-up
    /// areas slow a walker far less than a vehicle; water stops him).
    pub fn foot_factor(self) -> f64 {
        match self {
            Cover::Unknown | Cover::Grass | Cover::Bare => 1.0,
            Cover::Crop | Cover::Built => 0.9,
            Cover::Shrub | Cover::Moss => 0.8,
            Cover::Tree | Cover::Snow => 0.7,
            Cover::Wetland | Cover::Mangrove => 0.4,
            Cover::Water => 0.0,
        }
    }
}

/// Lot P20.5: share of the walking speed kept on a grade: little sensitive to the slope (half the
/// speed at 100 % uphill, at least 70 % downhill), impassable beyond 100 %.
pub fn foot_slope_factor(grade: f64) -> f64 {
    if grade.abs() > 1.0 { return 0.0; }
    if grade >= 0.0 { 1.0 - 0.5 * grade } else { (1.0 - 0.3 * -grade).max(0.7) }
}

/// Motion model of one ground vehicle type.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroundModel {
    pub tracked: bool,
    /// Road speed (m/s).
    pub road_speed: f64,
    /// Engine table: (road speed m/s, fuel flow kg/s) sorted by speed; empty when not modelled.
    pub rows: Vec<(f64, f64)>,
    pub fuel_max: f64,
}

impl GroundModel {
    /// Lot P20.5: the motion model of infantry on foot.
    pub fn on_foot() -> GroundModel { GroundModel { tracked: true, road_speed: FOOT_SPEED, rows: vec![], fuel_max: 0.0 } }
    /// Whether this model walks (lot P20.5): the walking speed, no engine table, no fuel.
    pub fn is_foot(&self) -> bool { self.rows.is_empty() && self.fuel_max <= 0.0 && (self.road_speed - FOOT_SPEED).abs() < 1e-9 }
    /// Fuel flow (kg/s) at road-equivalent speed `v`; idle (20 % of the first row) at rest.
    pub fn flow(&self, v: f64) -> f64 {
        let r = &self.rows;
        if r.is_empty() { return 0.0; }
        if v <= r[0].0 { return r[0].1 * (0.2 + 0.8 * (v / r[0].0).max(0.0)); }
        for i in 1..r.len() {
            if v <= r[i].0 {
                let k = (v - r[i - 1].0) / (r[i].0 - r[i - 1].0).max(1e-9);
                return r[i - 1].1 + k * (r[i].1 - r[i - 1].1);
            }
        }
        r[r.len() - 1].1
    }
}

/// Dynamic state of a ground vehicle.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroundState { pub v: f64, pub hdg: f64, pub fuel: f64 }

/// Terrain met just ahead: cover and grade along the heading, or the road driven on (lot P6.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Terrain { pub cover: Cover, pub grade: f64, pub road: Option<crate::roads::RoadClass> }

impl Terrain {
    pub fn off_road(cover: Cover, grade: f64) -> Terrain { Terrain { cover, grade, road: None } }
}

/// Mobility factor of the terrain for this vehicle (0 = impassable). On a road the class sets it:
/// roads are graded and bridged, so neither the cover nor the slope count.
pub fn mobility(m: &GroundModel, t: &Terrain) -> f64 {
    if m.is_foot() {
        return match t.road { Some(_) => 1.0, None => t.cover.foot_factor() * foot_slope_factor(t.grade) };
    }
    match t.road {
        Some(c) => c.factor(m.tracked),
        None => t.cover.factor(m.tracked) * slope_factor(t.grade, m.tracked),
    }
}

/// One step of `dt` seconds. A pure function of the previous state and the terrain ahead.
pub fn step(m: &GroundModel, s: &GroundState, speed: f64, hdg: f64, t: &Terrain, dt: f64) -> GroundState {
    let k = mobility(m, t);
    let has_fuel = s.fuel > 0.0 || m.rows.is_empty();
    let vmax = if has_fuel { m.road_speed * k } else { 0.0 };
    let target = speed.clamp(0.0, vmax);
    // Acceleration about 1.5 m/s² easing in near the target speed; braking at 4 m/s² (a stop from
    // 60 km/h within 35 m, i.e. about the look-ahead distance).
    let v = if target < s.v { (s.v - 4.0 * dt).max(target) } else { s.v + ((target - s.v) / 3.0).min(1.5) * dt };
    // Tracked vehicles pivot (30 °/s); wheeled ones turn on a 10 m radius and need to roll.
    let w_max = if m.tracked { 30.0 * math::DEG } else { (v / 10.0).min(30.0 * math::DEG) };
    let turn = (0.5 * crate::flight::angle_diff(s.hdg, hdg)).clamp(-w_max, w_max);
    let road_equiv = if k > 0.0 { (v / k).min(m.road_speed) } else { 0.0 };
    let fuel = if m.rows.is_empty() { s.fuel } else { (s.fuel - m.flow(road_equiv) * dt).max(0.0) };
    GroundState { v, hdg: math::wrap_tau(s.hdg + turn * dt), fuel }
}

#[cfg(test)]
pub(crate) fn test_tank() -> GroundModel {
    const KT: f64 = 1852.0 / 3600.0;
    GroundModel { tracked: true, road_speed: 60.0 / 3.6, fuel_max: 1100.0,
        rows: vec![(5.0 * KT, 0.74 / 60.0), (15.0 * KT, 0.92 / 60.0), (24.0 * KT, 1.75 / 60.0), (32.0 * KT, 3.47 / 60.0)] }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive(m: &GroundModel, t: Terrain, speed: f64, secs: f64) -> GroundState {
        let mut s = GroundState { v: 0.0, hdg: 0.0, fuel: m.fuel_max };
        for _ in 0..(secs * 10.0) as usize { s = step(m, &s, speed, 0.0, &t, 0.1); }
        s
    }

    #[test]
    fn cover_and_running_gear() {
        let tank = test_tank();
        let truck = GroundModel { tracked: false, ..test_tank() };
        let at = |c| Terrain::off_road(c, 0.0);
        assert!((drive(&tank, at(Cover::Grass), 99.0, 60.0).v - 0.8 * tank.road_speed).abs() < 1e-3);
        assert!((drive(&tank, at(Cover::Tree), 99.0, 60.0).v - 0.25 * tank.road_speed).abs() < 1e-3);
        assert!(drive(&truck, at(Cover::Tree), 99.0, 60.0).v < drive(&tank, at(Cover::Tree), 99.0, 60.0).v);
        assert_eq!(drive(&tank, at(Cover::Water), 99.0, 60.0).v, 0.0);
        assert!((drive(&tank, at(Cover::Unknown), 99.0, 60.0).v - tank.road_speed).abs() < 1e-3);
    }

    #[test]
    fn slopes() {
        assert_eq!(slope_factor(0.0, true), 1.0);
        // Lot P20.5: on foot, little slowed by woods or slopes, stopped by water.
        let foot = GroundModel::on_foot();
        assert!(foot.is_foot() && !GroundModel { rows: vec![(10.0, 0.01)], ..foot.clone() }.is_foot());
        assert!((mobility(&foot, &Terrain::off_road(Cover::Tree, 0.0)) - 0.7).abs() < 1e-9);
        assert!((mobility(&foot, &Terrain::off_road(Cover::Grass, 0.4)) - 0.8).abs() < 1e-9);
        assert_eq!(mobility(&foot, &Terrain::off_road(Cover::Water, 0.0)), 0.0);
        assert!((slope_factor(0.30, true) - 0.6).abs() < 1e-9);
        assert_eq!(slope_factor(0.50, false), 0.0);
        assert!(slope_factor(-0.1, true) == 1.0 && slope_factor(-0.55, true) >= 0.4);
        let tank = test_tank();
        let up = drive(&tank, Terrain::off_road(Cover::Grass, 0.3), 99.0, 60.0);
        assert!((up.v - 0.8 * 0.6 * tank.road_speed).abs() < 1e-3);
    }

    #[test]
    fn rough_ground_costs_fuel_per_kilometre() {
        let tank = test_tank();
        let km = |c: Cover| {
            let (mut s, mut d) = (GroundState { v: 0.0, hdg: 0.0, fuel: 1100.0 }, 0.0);
            while d < 10_000.0 { s = step(&tank, &s, 15.0 * 1852.0 / 3600.0, 0.0, &Terrain::off_road(c, 0.0), 1.0); d += s.v; }
            1100.0 - s.fuel
        };
        // 10 km at 15 kt on open ground: about the table cruise consumption (0.92 kg/min).
        let open = km(Cover::Unknown);
        assert!(open > 15.0 && open < 22.0, "{open} kg");
        assert!(km(Cover::Crop) > 1.2 * open);
    }

    #[test]
    fn worldcover_codes() {
        assert_eq!(Cover::from_worldcover(10), Cover::Tree);
        assert_eq!(Cover::from_worldcover(80), Cover::Water);
        assert_eq!(Cover::from_worldcover(0), Cover::Unknown);
    }
}
