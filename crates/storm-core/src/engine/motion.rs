//! Platform motion at 10 Hz (lot P1: great-circle kinematics at the commanded speed;
//! acceleration, turn rates, fuel and terrain come in P3).

use super::{Stats, Task, Unit};
use crate::math::{self, R_EARTH, TAU, asin, atan2, cos, sin, sq, sqrt};
use crate::time::TICK_S;
use bevy_ecs::prelude::*;
use rayon::prelude::*;

/// Step of the 10 Hz schedule (s).
pub const DT: f64 = 10.0 * TICK_S;

/// Great-circle distance (m) and initial bearing (rad from north) from a to b.
pub fn distance_bearing(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> (f64, f64) {
    let dlat = lat2 - lat1;
    let dlon = lon2 - lon1;
    let h = sq(sin(dlat / 2.0)) + cos(lat1) * cos(lat2) * sq(sin(dlon / 2.0));
    let d = 2.0 * R_EARTH * asin(sqrt(h.min(1.0)));
    let y = sin(dlon) * cos(lat2);
    let x = cos(lat1) * sin(lat2) - sin(lat1) * cos(lat2) * cos(dlon);
    (d, math::fmod(atan2(y, x) + TAU, TAU))
}

/// Point reached from (lat, lon) after `d` metres on bearing `brg`.
pub fn destination(lat: f64, lon: f64, brg: f64, d: f64) -> (f64, f64) {
    let a = d / R_EARTH;
    let lat2 = asin(sin(lat) * cos(a) + cos(lat) * sin(a) * cos(brg));
    let lon2 = lon + atan2(sin(brg) * sin(a) * cos(lat), cos(a) - sin(lat) * sin(lat2));
    // Normalise longitude to [-π, π).
    (lat2, math::fmod(lon2 + 3.0 * math::PI, TAU) - math::PI)
}

/// New state of one unit after one 10 Hz step; a pure function of the previous state.
pub fn advance(u: &Unit) -> (Unit, bool) {
    let mut n = *u;
    if !u.alive { return (n, false); }
    let mut arrived = false;
    match u.task {
        Task::Goto { lat, lon, speed } => {
            let v = speed.min(u.max_speed);
            let (d, brg) = distance_bearing(u.lat, u.lon, lat, lon);
            let step = v * DT;
            if d <= step || v <= 0.0 && d < 1.0 {
                n.lat = lat; n.lon = lon; n.spd = 0.0; n.task = Task::Idle; arrived = true;
            } else {
                let (la, lo) = destination(u.lat, u.lon, brg, step);
                n.lat = la; n.lon = lo; n.hdg = brg; n.spd = v;
            }
        }
        Task::Idle => {
            if u.spd > 0.0 {
                let (la, lo) = destination(u.lat, u.lon, u.hdg, u.spd.min(u.max_speed) * DT);
                n.lat = la; n.lon = lo;
            }
        }
    }
    (n, arrived)
}

/// 10 Hz system: snapshot in `UnitId` order, compute in parallel, write back.
/// Each new state depends only on the unit's own previous state, so the result does not
/// depend on the number of threads.
pub fn move_units(mut q: Query<&mut Unit>, mut stats: ResMut<Stats>) {
    let mut before: Vec<Unit> = q.iter().copied().collect();
    before.sort_unstable_by_key(|u| u.id);
    let after: Vec<(Unit, bool)> = before.par_iter().map(advance).collect();
    stats.arrivals += after.iter().filter(|(_, a)| *a).count() as u64;
    // Writes keyed by id: order of the ECS iteration is irrelevant.
    let by_id: std::collections::BTreeMap<_, _> = after.into_iter().map(|(u, _)| (u.id, u)).collect();
    for mut u in &mut q { if let Some(n) = by_id.get(&u.id) { *u = *n; } }
}
