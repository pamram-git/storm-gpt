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

/// Distance (m) under which a point of an itinerary counts as reached, by kind of unit.
fn reach(u: &Unit) -> f64 {
    match u.motion { Motion::Air(_) => 3_000.0, Motion::Sea(_) => 1_000.0, Motion::Ground(_) => 300.0, _ => 500.0 }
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
                    // the point is passed after three attempts.
                    it.tries += 1;
                    if it.tries > 3 { it.next = (it.next + 1) % route.len() as u32; it.tries = 0; if !it.looped && it.next == 0 { self.drop_itinerary(id); continue; } }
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
