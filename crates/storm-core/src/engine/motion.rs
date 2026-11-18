//! Platform motion at 10 Hz: great-circle kinematics at the commanded speed (lot P1) and,
//! for aircraft, the point-mass flight model with fuel and wind (lot P3.2). Ships and ground
//! units get their own models in P3.3 (`naval`) and P3.4 (`ground`).

use super::{AirModels, GroundModels, LandData, Motion, Sea, SeaModels, Stats, Task, Unit, Wind};
use crate::ground::{self, GroundModel, GroundState, Land};
use crate::flight::{self, AirControl, AirModel, AirState};
use crate::naval::{self, SeaControl, SeaModel, SeaState};
use crate::math::{self, R_EARTH, asin, atan2, cos, sin, sq, sqrt};
use crate::time::TICK_S;
use bevy_ecs::prelude::*;
use rayon::prelude::*;

/// Step of the 10 Hz schedule (s): aircraft and kinematic units.
pub const DT: f64 = 10.0 * TICK_S;
/// Step of the 1 Hz schedule (s): ships, submarines and ground vehicles (study E11 rates).
pub const DT_SLOW: f64 = 100.0 * TICK_S;

/// Great-circle distance (m) and initial bearing (rad from north) from a to b.
pub fn distance_bearing(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> (f64, f64) {
    let dlat = lat2 - lat1;
    let dlon = lon2 - lon1;
    let h = sq(sin(dlat / 2.0)) + cos(lat1) * cos(lat2) * sq(sin(dlon / 2.0));
    let d = 2.0 * R_EARTH * asin(sqrt(h.min(1.0)));
    let y = sin(dlon) * cos(lat2);
    let x = cos(lat1) * sin(lat2) - sin(lat1) * cos(lat2) * cos(dlon);
    (d, math::wrap_tau(atan2(y, x)))
}

/// Point reached from (lat, lon) after `d` metres on bearing `brg`.
pub fn destination(lat: f64, lon: f64, brg: f64, d: f64) -> (f64, f64) {
    let a = d / R_EARTH;
    let lat2 = asin(sin(lat) * cos(a) + cos(lat) * sin(a) * cos(brg));
    let lon2 = lon + atan2(sin(brg) * sin(a) * cos(lat), cos(a) - sin(lat) * sin(lat2));
    // Normalise longitude to [-π, π).
    (lat2, math::wrap_pi(lon2))
}

/// Outcome of a step besides the new state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Event { pub arrived: bool, pub crashed: bool }

/// One step of an aircraft: route steering with wind correction, flight model, ground track.
pub fn advance_air(u: &Unit, m: &AirModel, wind: &Wind) -> (Unit, Event) {
    let mut n = *u;
    let mut ev = Event::default();
    let w = (wind.east, wind.north);
    let (mut speed, mut hdg_c) = (u.cmd_spd, u.hdg);
    let mut target = None;
    if let Task::Goto { lat, lon, speed: s } = u.task {
        let (d, brg) = distance_bearing(u.lat, u.lon, lat, lon);
        speed = s;
        hdg_c = flight::wind_correction(brg, u.spd, w);
        target = Some((lat, lon, d));
    }
    // Speed 0 (stop) means loiter: an aircraft cannot hover (helicopters can: the model allows 0).
    let at = m.at(u.alt);
    if speed <= 0.0 && m.wing == flight::Wing::Fixed { speed = at.v_loiter(); }
    let s = AirState { v: u.spd, h: u.alt, hdg: u.hdg, fuel: u.fuel, vs: u.vs, turn: 0.0 };
    let (ns, _) = flight::step(m, &s, &AirControl { speed: speed.min(u.max_speed.max(at.v_max())), alt: u.cmd_alt, hdg: hdg_c, n: flight::N_NAV }, DT);
    let (course, gs) = flight::track(flight::ground_velocity(ns.v, ns.hdg, ns.vs, w));
    let step = gs * DT;
    match target {
        Some((lat, lon, d)) if d <= step => {
            n.lat = lat; n.lon = lon; n.task = Task::Idle; n.cmd_spd = speed; ev.arrived = true;
        }
        _ => { let (la, lo) = move_by(u.lat, u.lon, course, step); n.lat = la; n.lon = lo; }
    }
    n.spd = ns.v; n.alt = ns.h; n.hdg = ns.hdg; n.fuel = ns.fuel; n.vs = ns.vs;
    // Ground elevation comes with the terrain coupling (P3.4); sea level until then.
    if n.alt <= 0.0 && (n.fuel <= 0.0 || n.vs < -1.0) { n.alt = 0.0; n.spd = 0.0; n.alive = false; ev.crashed = true; }
    (n, ev)
}

/// One step of a ship or submarine: route steering, model, position. A route ends stopped.
pub fn advance_sea(u: &Unit, m: &SeaModel, sea: &Sea) -> (Unit, Event) {
    let mut n = *u;
    let mut ev = Event::default();
    let (mut speed, mut hdg_c, mut target) = (u.cmd_spd, u.hdg, None);
    if let Task::Goto { lat, lon, speed: s } = u.task {
        let (d, brg) = distance_bearing(u.lat, u.lon, lat, lon);
        // Slow down on the last stretch so as to stop near the point (about one time constant out).
        speed = s.min((d / m.tau()).max(0.5));
        hdg_c = brg;
        target = Some((lat, lon, d));
    }
    let s = SeaState { v: u.spd, h: u.alt, hdg: u.hdg, fuel: u.fuel, battery: u.battery, aip: u.aip, vs: u.vs };
    let ns = naval::step(m, &s, &SeaControl { speed: speed.min(u.max_speed.max(0.0)), depth: u.cmd_alt, hdg: hdg_c }, sea.state, DT_SLOW);
    let step = ns.v * DT_SLOW;
    match target {
        Some((lat, lon, d)) if d <= step.max(1.0) => {
            n.lat = lat; n.lon = lon; n.task = Task::Idle; n.cmd_spd = 0.0; ev.arrived = true;
        }
        _ => if step > 0.0 { let (la, lo) = move_by(u.lat, u.lon, ns.hdg, step); n.lat = la; n.lon = lo; }
    }
    n.spd = ns.v; n.alt = ns.h; n.hdg = ns.hdg; n.fuel = ns.fuel; n.battery = ns.battery; n.aip = ns.aip; n.vs = ns.vs;
    (n, ev)
}

/// Distance (m) ahead at which a ground vehicle reads the terrain: more than it covers while
/// braking from road speed at the 1 Hz step (about 27 m from 60 km/h).
pub const LOOKAHEAD: f64 = 50.0;

/// One step of a ground vehicle: route steering, terrain ahead, model, position on the ground.
pub fn advance_ground(u: &Unit, m: &GroundModel, land: &dyn Land) -> (Unit, Event) {
    // Stopped with no order: engine off, nothing to read or burn.
    if u.task == Task::Idle && u.spd == 0.0 && u.cmd_spd == 0.0 { return (*u, Event::default()); }
    let mut n = *u;
    let mut ev = Event::default();
    let (mut speed, mut hdg_c, mut target) = (u.cmd_spd, u.hdg, None);
    if let Task::Goto { lat, lon, speed: s } = u.task {
        let (d, brg) = distance_bearing(u.lat, u.lon, lat, lon);
        speed = s.min((d / 3.0).max(0.5));
        hdg_c = brg;
        target = Some((lat, lon, d));
    }
    // Terrain ahead along the heading it moves on and the one it turns to: the harder one counts.
    // The unit's altitude is the ground height at its position (set at the end of every step).
    let here = u.alt;
    // 50 m: a local flat-earth offset is exact to well under a millimetre and far cheaper.
    let k_lon = 1.0 / (R_EARTH * cos(u.lat)).max(1.0);
    let ahead = |h: f64| {
        let (la, lo) = (u.lat + LOOKAHEAD * cos(h) / R_EARTH, u.lon + LOOKAHEAD * sin(h) * k_lon);
        ground::Terrain { cover: land.cover(la, lo), grade: (land.elevation(la, lo) - here) / LOOKAHEAD }
    };
    let t1 = ahead(u.hdg);
    let t = if crate::flight::angle_diff(u.hdg, hdg_c).abs() < 1e-3 { t1 } else {
        let t2 = ahead(hdg_c);
        if ground::mobility(m, &t2) < ground::mobility(m, &t1) { t2 } else { t1 }
    };
    let ns = ground::step(m, &GroundState { v: u.spd, hdg: u.hdg, fuel: u.fuel }, speed.min(u.max_speed.max(0.0)), hdg_c, &t, DT_SLOW);
    let step = ns.v * DT_SLOW;
    match target {
        Some((lat, lon, d)) if d <= step.max(0.5) => {
            n.lat = lat; n.lon = lon; n.task = Task::Idle; n.cmd_spd = 0.0; ev.arrived = true;
        }
        _ => if step > 0.0 { let (a, b) = move_by(u.lat, u.lon, ns.hdg, step); n.lat = a; n.lon = b; }
    }
    n.spd = ns.v; n.hdg = ns.hdg; n.fuel = ns.fuel;
    n.alt = land.elevation(n.lat, n.lon);
    (n, ev)
}

/// Position after a short move (one step, under 1 km): local flat-earth offset, which differs from
/// the great circle by less than d²/R (0.1 mm for 25 m) and costs three trigonometric calls
/// instead of eight; longer moves use the great circle.
pub fn move_by(lat: f64, lon: f64, brg: f64, d: f64) -> (f64, f64) {
    if d > 1000.0 { return destination(lat, lon, brg, d); }
    let lat2 = lat + d * cos(brg) / R_EARTH;
    let lon2 = lon + d * sin(brg) / (R_EARTH * cos(lat)).max(1.0);
    (lat2, math::wrap_pi(lon2))
}

/// New state of one unit after one 10 Hz step; a pure function of the previous state.
pub fn advance(u: &Unit, models: &AirModels, sea_models: &SeaModels, ground_models: &GroundModels, land: &dyn Land,
               wind: &Wind, sea: &Sea) -> (Unit, Event) {
    if !u.alive { return (*u, Event::default()); }
    if let Motion::Air(i) = u.motion && let Some(m) = models.0.get(i as usize) { return advance_air(u, m, wind); }
    if let Motion::Sea(i) = u.motion && let Some(m) = sea_models.0.get(i as usize) { return advance_sea(u, m, sea); }
    if let Motion::Ground(i) = u.motion && let Some(m) = ground_models.0.get(i as usize) { return advance_ground(u, m, land); }
    let (n, arrived) = advance_kinematic(u);
    (n, Event { arrived, crashed: false })
}

/// Great-circle kinematics at the commanded speed (P1).
pub fn advance_kinematic(u: &Unit) -> (Unit, bool) {
    let mut n = *u;
    let mut arrived = false;
    match u.task {
        Task::Goto { lat, lon, speed } => {
            let v = speed.min(u.max_speed);
            let (d, brg) = distance_bearing(u.lat, u.lon, lat, lon);
            let step = v * DT;
            if d <= step || v <= 0.0 && d < 1.0 {
                n.lat = lat; n.lon = lon; n.spd = 0.0; n.task = Task::Idle; arrived = true;
            } else {
                let (la, lo) = move_by(u.lat, u.lon, brg, step);
                n.lat = la; n.lon = lo; n.hdg = brg; n.spd = v;
            }
        }
        Task::Idle => {
            if u.spd > 0.0 {
                let (la, lo) = move_by(u.lat, u.lon, u.hdg, u.spd.min(u.max_speed) * DT);
                n.lat = la; n.lon = lo;
            }
        }
    }
    (n, arrived)
}

/// Units moved by the 10 Hz schedule (aircraft, kinematic) or the 1 Hz one (ships, ground).
fn slow(u: &Unit) -> bool { matches!(u.motion, Motion::Sea(_) | Motion::Ground(_)) }

/// 10 Hz system for aircraft and kinematic units, 1 Hz system for ships and ground vehicles:
/// snapshot in `UnitId` order, compute in parallel, write back.
/// Each new state depends only on the unit's own previous state, so the result does not
/// depend on the number of threads.
#[allow(clippy::too_many_arguments)] // one parameter per resource read by the system
pub fn move_fast(q: Query<(Entity, &mut Unit)>, stats: ResMut<Stats>, models: Res<AirModels>, sea_models: Res<SeaModels>,
                 ground_models: Res<GroundModels>, land: Res<LandData>, wind: Res<Wind>, sea: Res<Sea>) {
    move_units(false, q, stats, models, sea_models, ground_models, land, wind, sea);
}
#[allow(clippy::too_many_arguments)]
pub fn move_slow(q: Query<(Entity, &mut Unit)>, stats: ResMut<Stats>, models: Res<AirModels>, sea_models: Res<SeaModels>,
                 ground_models: Res<GroundModels>, land: Res<LandData>, wind: Res<Wind>, sea: Res<Sea>) {
    move_units(true, q, stats, models, sea_models, ground_models, land, wind, sea);
}

#[allow(clippy::too_many_arguments)]
fn move_units(slow_rate: bool, mut q: Query<(Entity, &mut Unit)>, mut stats: ResMut<Stats>, models: Res<AirModels>, sea_models: Res<SeaModels>,
              ground_models: Res<GroundModels>, land: Res<LandData>, wind: Res<Wind>, sea: Res<Sea>) {
    let mut before: Vec<(Entity, Unit)> = q.iter().map(|(e, u)| (e, *u)).filter(|(_, u)| slow(u) == slow_rate).collect();
    before.sort_unstable_by_key(|(_, u)| u.id);
    let (models, sea_models, ground_models, land, wind, sea) = (&*models, &*sea_models, &*ground_models, &*land.0, &*wind, &*sea);
    let after: Vec<(Unit, Event)> = before.par_iter().map(|(_, u)| advance(u, models, sea_models, ground_models, land, wind, sea)).collect();
    // Each write targets its own entity: the order of the writes cannot change the result.
    for ((e, _), (n, ev)) in before.iter().zip(after) {
        if ev.arrived { stats.arrivals += 1; }
        if ev.crashed { stats.crashes += 1; }
        if let Ok((_, mut u)) = q.get_mut(*e) { *u = n; }
    }
}
