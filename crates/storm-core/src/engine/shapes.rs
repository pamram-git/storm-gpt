//! Shapes drawn in the scenario (lot ED3 bis, P 01/12/2026): polygon zones of objectives and
//! missions, and itineraries — routes followed once (a transit corridor) or in a loop (a patrol)
//! by any unit, ship, submarine, vehicle or aircraft.
//!
//! A polygon zone keeps its enclosing circle in the objective or mission (`Zone`), which the AI
//! plans with; the referee and the missions test the polygon itself. An itinerary gives its unit
//! one leg after the other as ordinary `Goto` orders; an order of the player or of the AI to the
//! unit (a route, a stop, a patrol, a return to base, a mission) ends it.

use super::{Engine, Motion, Mission, Task, Tick, Unit, UnitId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A route followed by a unit: route index (`Routes`), next point, loop or not, speed (m/s; the
/// unit's maximum when 0), start, the point last ordered (after the engine moved it to dry land,
/// for a vehicle) and the attempts made at reaching it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Itinerary { pub route: u32, pub next: u32, pub looped: bool, pub speed: f64, pub start: Tick, pub aim: Option<(f64, f64)>, pub tries: u8 }

#[derive(bevy_ecs::prelude::Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Shapes {
    /// Polygon of an objective (by its id): (lat, lon) in radians.
    pub objectives: BTreeMap<u32, Vec<(f64, f64)>>,
    /// Polygon of a mission (by its id).
    pub missions: BTreeMap<u32, Vec<(f64, f64)>>,
    /// Itineraries of the units.
    pub itineraries: BTreeMap<UnitId, Itinerary>,
}

impl Shapes {
    pub fn is_empty(&self) -> bool { self.objectives.is_empty() && self.missions.is_empty() && self.itineraries.is_empty() }
}

/// Whether (lat, lon) lies in the polygon (radians; plane test on longitude scaled by the cosine
/// of the latitude, exact enough for zones of a theatre).
pub fn in_polygon(poly: &[(f64, f64)], lat: f64, lon: f64) -> bool {
    if poly.len() < 3 { return false; }
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (yi, xi) = poly[i];
        let (yj, xj) = poly[j];
        if (yi > lat) != (yj > lat) && lon < (xj - xi) * (lat - yi) / (yj - yi) + xi { inside = !inside; }
        j = i;
    }
    inside
}

/// The circle that holds a polygon: centre at the mean of its points, radius to the farthest (m).
pub fn enclosing(poly: &[(f64, f64)]) -> (f64, f64, f64) {
    let n = poly.len().max(1) as f64;
    let lat = poly.iter().map(|p| p.0).sum::<f64>() / n;
    let lon = poly.iter().map(|p| p.1).sum::<f64>() / n;
    let r = poly.iter().map(|p| super::motion::distance(lat, lon, p.0, p.1)).fold(0.0, f64::max);
    (lat, lon, r)
}

/// Registry 15.7: distances (m) under which a point of an itinerary counts as reached, by kind
/// of unit. Hypotheses H (no published value for a simulated waypoint), each chosen so that a
/// unit cannot fly or steam round a point it fails to hit, and well above what it covers between
/// two checks (once a second: 250 m for a fighter in transit, 15 m for a ship):
/// - aircraft, 3 km: the radius of a navigation turn (`flight::N_NAV`, r = v²/(g·√(n²−1))) is
///   2.2 km at the patrol speed (220 m/s) and 2.8 km at 250 m/s; closer than that, an aircraft
///   overshooting the point would circle it. Same value as the waypoints of the air missions
///   (`missions::WP_REACHED`);
/// - ships and submarines, 1 km: the minimum turning radius of the model (`SeaModel::turn_radius`,
///   half a tactical diameter of five lengths) of a 400 m hull, the longest afloat;
/// - ground vehicles, 300 m: the tolerance within which a ground unit is on its post
///   (`landmis::POST_TOLERANCE`); the point ordered may also be moved to the nearest shore or
///   passable ground by the engine (`plan_drive`);
/// - other (kinematic) units, 500 m.
pub const REACH_AIR: f64 = 3_000.0;
pub const REACH_SEA: f64 = 1_000.0;
pub const REACH_GROUND: f64 = super::landmis::POST_TOLERANCE;
pub const REACH_OTHER: f64 = 500.0;
/// Registry 15.7: a unit stopped short of a point of its itinerary (an evasion, a detour that
/// failed, a point on land for a ship) is ordered there again, and the point is passed after this
/// many attempts (H): three interruptions in a row are taken as an unreachable point, and the
/// itinerary goes on rather than stall (the same point once more could still be reached after a
/// single evasion).
pub const ITINERARY_TRIES: u8 = 3;

/// Distance (m) under which a point of an itinerary counts as reached, by kind of unit.
fn reach(u: &Unit) -> f64 {
    match u.motion { Motion::Air(_) => REACH_AIR, Motion::Sea(_) => REACH_SEA, Motion::Ground(_) => REACH_GROUND, _ => REACH_OTHER }
}

/// Registry 15.7: a point inside a polygon, for a fallback position drawn as a zone: the mean of
/// its points when it lies inside (any convex polygon), else the inside point nearest to it on a
/// 16 × 16 grid over the polygon's bounds (a concave polygon, an L-shaped wood), else its first
/// point. Pure function of the polygon (radians).
pub fn interior_point(poly: &[(f64, f64)]) -> (f64, f64) {
    if poly.is_empty() { return (0.0, 0.0); }
    let n = poly.len() as f64;
    let (cl, co) = (poly.iter().map(|p| p.0).sum::<f64>() / n, poly.iter().map(|p| p.1).sum::<f64>() / n);
    if in_polygon(poly, cl, co) { return (cl, co); }
    let (la0, la1) = poly.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (a.0.min(p.0), a.1.max(p.0)));
    let (lo0, lo1) = poly.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (a.0.min(p.1), a.1.max(p.1)));
    const N: usize = 16;
    let mut best: Option<(f64, (f64, f64))> = None;
    for i in 0..N { for j in 0..N {
        let la = la0 + (la1 - la0) * (i as f64 + 0.5) / N as f64;
        let lo = lo0 + (lo1 - lo0) * (j as f64 + 0.5) / N as f64;
        if !in_polygon(poly, la, lo) { continue; }
        let d = super::motion::distance(cl, co, la, lo);
        if best.is_none_or(|b| d < b.0) { best = Some((d, (la, lo))); }
    } }
    best.map_or(poly[0], |b| b.1)
}

/// Registry 15.7: turning points of a racetrack flown inside a polygon zone: along the polygon's
/// long axis (the principal axis of its points, on the local plane: the long side of a corridor,
/// not its diagonal; the bearing between its two points farthest apart when the points show no
/// axis), through the inside point nearest to its middle (`interior_point`), from one edge of
/// the polygon to the other on that line; the turning points at 60 % of the half-length from the
/// middle, as the racetrack across a circle (`missions::racetrack`). The first point is the one
/// towards the north-west, as there. None when the line does not cross the polygon over 1 km at
/// least (the circle is flown then).
pub fn polygon_racetrack(poly: &[(f64, f64)]) -> Option<((f64, f64), (f64, f64))> {
    if poly.len() < 3 { return None; }
    let mut best: Option<(f64, f64)> = None;
    for i in 0..poly.len() { for j in i + 1..poly.len() {
        let (d, b) = super::motion::distance_bearing(poly[i].0, poly[i].1, poly[j].0, poly[j].1);
        if best.is_none_or(|x| d > x.0) { best = Some((d, b)); }
    } }
    let (len, far) = best?;
    // Second moments of the points (east x, north y, in metres around their mean).
    let n = poly.len() as f64;
    let (ml, mo) = (poly.iter().map(|p| p.0).sum::<f64>() / n, poly.iter().map(|p| p.1).sum::<f64>() / n);
    let k = crate::math::cos(ml) * crate::math::R_EARTH;
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for p in poly {
        let (x, y) = ((p.1 - mo) * k, (p.0 - ml) * crate::math::R_EARTH);
        sxx += x * x; syy += y * y; sxy += x * y;
    }
    let spread = sxx + syy;
    let aniso = crate::math::sqrt(crate::math::sq(sxx - syy) + 4.0 * sxy * sxy);
    // Angle of the axis from east, counter-clockwise; as a bearing from north.
    let brg = if spread > 0.0 && aniso > 0.05 * spread { 0.5 * crate::math::PI - 0.5 * crate::math::atan2(2.0 * sxy, sxx - syy) } else { far };
    let (cl, co) = interior_point(poly);
    if !in_polygon(poly, cl, co) { return None; }
    // Out from the middle both ways, in steps of a fiftieth of the longest axis (200 m at least),
    // to the last point inside.
    let step = (len / 50.0).max(200.0);
    let reach = |b: f64| {
        let mut s = 0.0;
        while s + step <= len { let (la, lo) = super::motion::move_by(cl, co, b, s + step); if !in_polygon(poly, la, lo) { break; } s += step; }
        s
    };
    let (fwd, back) = (reach(brg), reach(brg + crate::math::PI));
    if fwd + back < 1_000.0 { return None; }
    let half = 0.5 * (fwd + back);
    let (ml, mo) = if fwd >= back { super::motion::move_by(cl, co, brg, half - back) } else { super::motion::move_by(cl, co, brg + crate::math::PI, half - fwd) };
    let a = super::motion::move_by(ml, mo, brg, 0.6 * half);
    let b = super::motion::move_by(ml, mo, brg + crate::math::PI, 0.6 * half);
    // North-west first: the point with the larger (north − east) offset.
    let nw = |p: (f64, f64)| p.0 - (p.1 - mo) * crate::math::cos(ml);
    Some(if nw(a) >= nw(b) { (a, b) } else { (b, a) })
}

impl Engine {
    pub fn shapes(&self) -> &Shapes { self.world.resource::<Shapes>() }

    /// Lot ED3 bis: the polygon of an objective or of a mission (points in radians).
    pub fn set_objective_polygon(&mut self, id: u32, poly: Vec<(f64, f64)>) { self.world.resource_mut::<Shapes>().objectives.insert(id, poly); }
    pub fn set_mission_polygon(&mut self, id: u32, poly: Vec<(f64, f64)>) { self.world.resource_mut::<Shapes>().missions.insert(id, poly); }

    /// Lot ED3 bis: a unit follows a route from `start`, once or in a loop.
    pub fn set_itinerary(&mut self, unit: UnitId, route: u32, looped: bool, speed: f64, start: Tick) {
        self.world.resource_mut::<Shapes>().itineraries.insert(unit, Itinerary { route, next: 0, looped, speed, start, aim: None, tries: 0 });
    }

    /// Whether a point lies in a zone with its polygon, if it has one.
    pub fn in_zone(&self, poly: Option<&Vec<(f64, f64)>>, zone: &super::missions::Zone, lat: f64, lon: f64) -> bool {
        zone.contains(lat, lon) && poly.is_none_or(|p| in_polygon(p, lat, lon))
    }

    /// An order to a unit ends its itinerary.
    pub(super) fn drop_itinerary(&mut self, unit: UnitId) {
        if self.world.resource::<Shapes>().itineraries.contains_key(&unit) { self.world.resource_mut::<Shapes>().itineraries.remove(&unit); }
    }

    /// Itineraries, once a second: the next point when the unit reaches one, the same one again
    /// when the unit stopped short of it (after an evasion), the end of the route.
    pub(super) fn run_itineraries(&mut self, t: Tick) {
        if t.0 % 100 != 37 || self.world.resource::<Shapes>().itineraries.is_empty() { return; }
        let list: Vec<(UnitId, Itinerary)> = self.world.resource::<Shapes>().itineraries.iter().map(|(k, v)| (*k, *v)).collect();
        for (id, mut it) in list {
            if t < it.start { continue; }
            let Some(u) = self.unit(id) else { self.drop_itinerary(id); continue };
            let route = self.world.resource::<super::Routes>().0.get(it.route as usize).cloned().unwrap_or_default();
            if !u.alive || route.is_empty() { self.drop_itinerary(id); continue; }
            // An aircraft on the ground, coming home or evading: the itinerary waits.
            if matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase | Task::Evade { .. }) { continue; }
            // Lot P20: a carrier halted to set its units down at a point of its route.
            if self.halted_for_set_down(id) { continue; }
            let mut issue = it.aim.is_none();
            if let Some((la, lo)) = it.aim {
                let d = super::motion::distance(u.lat, u.lon, la, lo);
                let heading_there = matches!(u.task, Task::Goto { lat, lon, .. } | Task::Drive { lat, lon, .. } if lat == la && lon == lo);
                if d < reach(&u) || (u.task == Task::Idle && d < 5_000.0) {
                    it.next += 1;
                    it.tries = 0;
                    if it.next as usize >= route.len() {
                        if !it.looped { self.drop_itinerary(id); continue; }
                        it.next = 0;
                    }
                    issue = true;
                } else if !heading_there {
                    // Stopped short (an evasion, a point it could not reach): ordered again, then
                    // the point is passed after `ITINERARY_TRIES` attempts.
                    it.tries += 1;
                    if it.tries > ITINERARY_TRIES { it.next = (it.next + 1) % route.len() as u32; it.tries = 0; if !it.looped && it.next == 0 { self.drop_itinerary(id); continue; } }
                    issue = true;
                }
            }
            if issue {
                let (la, lo) = route[it.next as usize % route.len()];
                let speed = if it.speed > 0.0 { it.speed.min(u.max_speed.max(it.speed)) } else { u.max_speed };
                let e = self.index[&id];
                {
                    let mut w = self.world.get_mut::<Unit>(e).expect("indexed");
                    w.task = Task::Goto { lat: la, lon: lo, speed };
                    w.cmd_spd = speed;
                    w.mission = Mission::None;
                }
                self.plan_drive(id);
                let now = *self.world.get::<Unit>(e).expect("indexed");
                it.aim = match now.task { Task::Goto { lat, lon, .. } | Task::Drive { lat, lon, .. } => Some((lat, lon)), _ => Some((la, lo)) };
            }
            self.world.resource_mut::<Shapes>().itineraries.insert(id, it);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn polygon_contains() {
        let d = crate::math::DEG;
        let sq = vec![(54.0 * d, 18.0 * d), (55.0 * d, 18.0 * d), (55.0 * d, 19.0 * d), (54.0 * d, 19.0 * d)];
        assert!(in_polygon(&sq, 54.5 * d, 18.5 * d));
        assert!(!in_polygon(&sq, 55.5 * d, 18.5 * d));
        let (la, lo, r) = enclosing(&sq);
        assert!((la / d - 54.5).abs() < 1e-9 && (lo / d - 18.5).abs() < 1e-9 && r > 50_000.0 && r < 70_000.0);
    }
}
