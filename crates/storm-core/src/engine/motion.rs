//! Platform motion at 10 Hz: great-circle kinematics at the commanded speed (lot P1) and,
//! for aircraft, the point-mass flight model with fuel and wind (lot P3.2). Ships and ground
//! units get their own models in P3.3 (`naval`) and P3.4 (`ground`).

use super::{AirModels, Clock, Drives, GroundModels, LandData, Mission, Motion, Routes, SeaModels, TURNAROUND_S, Stats, Task, Unit, WeatherData};
use crate::roads::Waypoint;
use crate::time::Tick;
use crate::weather::Weather;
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

/// Great-circle distance (m) alone (lot P10.78): the same arithmetic as `distance(..)`,
/// bit for bit, without the bearing's trigonometry.
pub fn distance(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let dlat = lat2 - lat1;
    let dlon = lon2 - lon1;
    let h = sq(sin(dlat / 2.0)) + cos(lat1) * cos(lat2) * sq(sin(dlon / 2.0));
    2.0 * R_EARTH * asin(sqrt(h.min(1.0)))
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

/// Fuel (kg) an aircraft needs to fly home from where it is: cruise at its altitude over the
/// great-circle distance, 15 % for wind, descent and approach, plus a 10 % reserve of its tanks.
/// The speed is the one the flight model will really fly on the way home: the cruise speed of the
/// data, kept within the minimum and maximum speeds of the altitude (P, 21/11/2026: an E-3 whose
/// cruise row lies under its minimum speed at 6 600 m burnt 2.6 times the estimate and fell short).
pub fn bingo_fuel(m: &AirModel, u: &Unit) -> f64 {
    let Some((hl, hn, _)) = u.home else { return 0.0 };
    bingo_fuel_over(m, u, distance(u.lat, u.lon, hl, hn))
}

/// Registry 46.3: the same estimate over a way home of `d` metres (by the egress points of a
/// flight plan rather than the great circle).
pub fn bingo_fuel_over(m: &AirModel, u: &Unit, d: f64) -> f64 {
    if u.home.is_none() { return 0.0 }
    let at = m.at(u.alt);
    let v = at.v_cruise().clamp(0.6 * at.v_loiter(), at.v_max().max(0.6 * at.v_loiter())).max(1.0);
    let mass = m.mass(u.fuel.max(0.0));
    let flow = at.flow_thrust(at.drag(v, 1.0, mass));
    flow * d / v * 1.15 + 0.10 * m.fuel_max
}

/// Distance (m) from a patrol point or the base at which it counts as reached.
pub const REACHED: f64 = 2000.0;

/// One step of an aircraft: task (route, patrol, return to base, turnaround), steering with wind
/// correction, flight model, ground track.
/// Heading offset (rad) commanded to an idle aircraft: it keeps turning at the navigation load
/// factor, an orbit a few kilometres across.
const IDLE_TURN: f64 = 0.5;

pub fn advance_air(u: &Unit, m: &AirModel, env: &Env) -> (Unit, Event) {
    let mut n = *u;
    let mut ev = Event::default();
    // Registry 46.1: drop tanks fitted (fuel full, mass empty, number); they are carried while the
    // fuel is above the internal tanks, filled at take-off and burnt first.
    let tanks = if m.store_mass != 0.0 { super::weapons::drop_tanks(env.arsenals.0.get(&u.id), &env.weapon_models.0) } else { (0.0, 0.0, 0) };
    // On the ground: wait for the end of the turnaround, then take off with full tanks.
    if let Task::Grounded { until } = u.task {
        if env.tick < until { return (n, ev); }
        // Registry 27.3: an aircraft of a land base with nothing to fly (no patrol, no transit, no
        // mission) stays on the ground once its turnaround is over, until an order sends it.
        if u.mission == Mission::None && !env.assigned.contains_key(&u.id) && !env.decks.hosted.contains_key(&u.id) { return (n, ev); }
        // Lot P10.92: no take-off while the base's runways are all out of action; no refuelling
        // while its fuel tanks are (it then leaves only with half its tanks or more).
        let (runway, fuel) = u.home.map_or((true, true), |(la, lo, _)| env.closures.at(u.side, (la, lo)));
        // Registry 26.42: at a base with a fuel stock, the aircraft was refuelled during the
        // turnaround from the stock (`damage::refuel`); with the stock dry, it waits there with
        // less than half its tanks.
        let stocked = u.home.is_some_and(|(la, lo, _)| env.closures.stocked((la, lo)));
        let fuel = fuel && !stocked;
        if !runway || (!fuel && u.fuel < 0.5 * m.fuel_max) { return (n, ev); }
        // Lot M12: no take-off from a flight deck in too heavy a sea.
        if !env.decks.sea_allows(u, env.air, env.weather, env.tick) { return (n, ev); }
        if fuel { n.fuel = m.fuel_max + tanks.0; }
        // Registry 27.6: from a deck without catapult, a limited take-off mass (on the fuel).
        if env.decks.ski_jump(u, env.air) { n.fuel = n.fuel.min(super::decks::ski_jump_fuel(m)); }
        n.alt = u.alt + 300.0;
        n.spd = m.v_loiter(n.alt);
        n.vs = 0.0;
        n.task = match u.mission {
            Mission::Patrol { route, speed, alt } => { n.cmd_alt = alt; n.cmd_spd = speed; Task::Patrol { route, leg: 0, speed } }
            Mission::Transit { lat, lon, speed } => { n.cmd_spd = speed; Task::Goto { lat, lon, speed } }
            Mission::None => Task::Idle,
        };
        return (n, ev);
    }
    // Bingo: an aircraft with a base heads home when its fuel only just covers the way back, whatever
    // it was doing (patrol, transit, loiter after a strike, order of the player). Lot P9 (P,
    // 21/11/2026): it was the patrol only, so strike aircraft loitered at their target until they
    // fell. An evasion is flown to its end first; the check comes again on the next step.
    // Fuel to fly home, computed at most once per step (lot P10.78).
    // Lot 123 ter: an aircraft of a flight deck lands on it only when recovered (see `decks`).
    let recovered = env.decks.recovered(u, env.air);
    let mut diverted = false;
    let mut bingo_cache: Option<f64> = None;
    let mut bingo = || *bingo_cache.get_or_insert_with(|| bingo_fuel(m, u));
    // Point 7.4 (IA2.4): an aircraft going to a tanker or refuelling does not go home at its bingo
    // (the air logistics send it home if the refuelling fails).
    let refuelling = env.airlog.refuelling(u.id);
    if !refuelling && !matches!(u.task, Task::ReturnToBase | Task::Grounded { .. } | Task::Evade { .. }) && u.home.is_some() && u.fuel <= bingo() {
        n.task = Task::ReturnToBase;
    }
    let w = env.weather.at(env.tick, u.lat, u.lon).wind_at(u.alt);
    let (mut speed, mut hdg_c) = (u.cmd_spd, u.hdg);
    let mut target = None;
    match n.task {
        Task::Goto { lat, lon, speed: s } => { speed = s; target = Some((lat, lon, 0.0)); }
        Task::Patrol { route, leg, speed: s } => {
            if let Some(r) = env.routes.0.get(route as usize).filter(|r| !r.is_empty()) {
                let (lat, lon) = r[leg as usize % r.len()];
                speed = s;
                if distance(u.lat, u.lon, lat, lon) < REACHED {
                    n.task = Task::Patrol { route, leg: (leg + 1) % r.len() as u32, speed: s };
                }
                let (lat, lon) = r[(if let Task::Patrol { leg, .. } = n.task { leg } else { leg }) as usize % r.len()];
                target = Some((lat, lon, REACHED));
            }
        }
        Task::ReturnToBase => if let Some((lat, lon, _)) = u.home {
            speed = m.v_cruise(u.alt);
            target = Some((lat, lon, REACHED));
            // Lot 123 ter: near its ship, an aircraft of a flight deck flies the pattern at loiter
            // speed until it is recovered.
            if recovered && distance(u.lat, u.lon, lat, lon) < super::decks::PATTERN { speed = m.at(u.alt).v_loiter(); }
            // Far from home, a jet climbs to cruise height, where it burns two to three times less
            // than near the sea (P, 21/11/2026: a Su-35 coming home at 300 m after its evasions
            // fell 100 km short).
            if m.wing == flight::Wing::Fixed && distance(u.lat, u.lon, lat, lon) > 100_000.0 {
                n.cmd_alt = n.cmd_alt.max((0.8 * m.ceiling).min(9_000.0));
            }
        },
        Task::Evade { hdg, until } => {
            // Evasion over: a standing patrol is taken up again (it went idle and flew straight on).
            if env.tick >= until {
                n.task = match u.mission {
                    Mission::Patrol { route, speed: s, alt } => { n.cmd_alt = alt; n.cmd_spd = s; Task::Patrol { route, leg: 0, speed: s } }
                    Mission::Transit { lat, lon, speed: s } => { n.cmd_spd = s; Task::Goto { lat, lon, speed: s } }
                    Mission::None => { n.cmd_spd = 0.0; Task::Idle }
                };
            } else {
                // Full afterburner, unless the fuel only just covers the way home: then the
                // evasion is flown at military power (lot P10.44: a MiG-31 coming home burnt its
                // last 2 t in one evasion and fell 35 km short).
                speed = if u.home.is_some() && u.fuel <= 1.5 * bingo() { m.v_mil(u.alt) } else { f64::INFINITY };
                hdg_c = hdg;
            }
        }
        // Idle in the air (lot P10.83): a fixed-wing aircraft orbits where it is, at loiter speed.
        // It flew straight on at its last speed (a MiG-31 left at the end of its transit crossed
        // 900 km of Europe in an hour).
        // Spawned with a speed and no order, it still flies on (cmd_spd > 0).
        Task::Idle if m.wing == flight::Wing::Fixed && u.alt > 0.0 && u.cmd_spd <= 0.0 => { speed = 0.0; hdg_c = u.hdg + IDLE_TURN; }
        _ => {}
    }
    // Lot P10.92: its base's runways all out of action, an aircraft coming home diverts to the
    // nearest runway of its side in action (its new base); with none, it holds over its base.
    if n.task == Task::ReturnToBase && let Some((hl, hn, hh)) = u.home && !env.closures.0.is_empty() && !env.closures.at(u.side, (hl, hn)).0 {
        if let Some((la, lo)) = env.closures.divert(u.side, (hl, hn), (u.lat, u.lon)) {
            n.home = Some((la, lo, hh));
            target = Some((la, lo, REACHED));
            diverted = true;
        } else if distance(u.lat, u.lon, hl, hn) < 20_000.0 {
            target = None;
            speed = 0.0;
            hdg_c = u.hdg + IDLE_TURN;
        }
    }
    // Registry 55.6 (TA-10, game rule): an aircraft carrying units with a drop order flies over
    // its drop point first, as the next point of its way (a transit, a route, the way home): the
    // drop needed it to pass within `transport::DROP_RADIUS` of the point by chance. Once the units
    // are out, the order is gone and its way goes on. On the way home (the leg of a resupply
    // mission too), only a point nearer than the base: a point beyond it is not on the way, and an
    // aircraft taking off to land again at its base of departure (to load) first lands.
    let mut dropping = false;
    if let Some((tl, tn, _)) = target && matches!(n.task, Task::Goto { .. } | Task::Patrol { .. } | Task::ReturnToBase)
        && let Some(super::transport::SetDown::Drop { lat, lon }) = env.lift.set_down.get(&u.id)
        && (n.task != Task::ReturnToBase || distance(u.lat, u.lon, *lat, *lon) < distance(u.lat, u.lon, tl, tn)) {
        target = Some((*lat, *lon, 0.0));
        dropping = true;
    }
    let mut dist = f64::INFINITY;
    if let Some((lat, lon, _)) = target {
        let (d, brg) = distance_bearing(u.lat, u.lon, lat, lon);
        dist = d;
        hdg_c = flight::wind_correction(brg, u.spd, w);
        // Registry 46.7 (P, 18/12/2026: two Typhoons at Mach 1.45 circled 10 km off the point they
        // were sent to): a fixed-wing aircraft whose point lies inside its circle of turn (radius
        // at a routine turn) cannot reach it by turning: it flies straight on until the point is
        // out of that circle, then turns back to it (a point given by an order; a tanker, a route
        // or the way home keep their own steering).
        if m.wing == flight::Wing::Fixed && u.spd > 0.0 && matches!(n.task, Task::Goto { .. }) && !refuelling {
            let r = flight::nav_turn_radius(m, u.alt, u.spd, u.fuel);
            let off = math::wrap_pi(brg - u.hdg);
            // Centre of the turn on the side of the point; the point inside it: unreachable.
            let side = if off >= 0.0 { 1.0 } else { -1.0 };
            let (cx, cy) = (r * math::sin(u.hdg + side * 0.5 * math::PI), r * math::cos(u.hdg + side * 0.5 * math::PI));
            let (px, py) = (d * math::sin(brg), d * math::cos(brg));
            if math::sqrt(sq(px - cx) + sq(py - cy)) < r { hdg_c = u.hdg; }
        }
    }
    // Speed 0 (stop) means loiter: an aircraft cannot hover (helicopters can: the model allows 0).
    let at = m.at(u.alt);
    if speed <= 0.0 && m.wing == flight::Wing::Fixed { speed = at.v_loiter(); }
    let s = AirState { v: u.spd, h: u.alt, hdg: u.hdg, fuel: u.fuel, vs: u.vs, turn: 0.0 };
    let mut load = if matches!(n.task, Task::Evade { .. }) { m.n_max } else { flight::N_NAV };
    // Point 7.2: crank, notch and attack profile fly their heading and altitude over the task's
    // (an evasion, a return home and the ground come first).
    let mut alt_c = u.cmd_alt;
    let mut low_level = false;
    if !refuelling && !matches!(n.task, Task::Evade { .. } | Task::Grounded { .. } | Task::ReturnToBase) && let Some((h, a, nl)) = env.tactics.steer(u.id) {
        if let Some(h) = h { hdg_c = h; load = nl.min(m.n_max).max(load); }
        match a {
            Some(super::airtactics::Alt::Agl(h)) => { alt_c = super::airtactics::terrain_follow(env.land, u, h); low_level = true; }
            Some(super::airtactics::Alt::Msl(h)) => alt_c = h,
            None => {}
        }
    }
    // Registry 27.6: outside a low-level profile, never ordered below the minimum safe height
    // over the ground (an aircraft at a constant altitude crossed the relief).
    if !low_level && let Some(floor) = super::airtactics::safety_floor(env.land, u) { alt_c = alt_c.max(floor); }
    // Registry 46.1: tanks carried while the fuel is above the internal tanks; an evading aircraft
    // drops them, full or not (their fuel goes with them).
    let mut s = s;
    if tanks.2 > 0 && matches!(n.task, Task::Evade { .. }) && s.fuel > m.fuel_max { s.fuel = m.fuel_max; }
    let carried = if tanks.2 > 0 && s.fuel > m.fuel_max { flight::Carried { mass: tanks.1, drag: super::weapons::DROP_TANK_DRAG * f64::from(tanks.2) } } else { flight::Carried::NONE };
    let (ns, _) = flight::step_with(m, &s, &AirControl { speed: speed.min(u.max_speed.max(at.v_max())), alt: alt_c, hdg: hdg_c, n: load }, carried, DT);
    let (course, gs) = flight::track(flight::ground_velocity(ns.v, ns.hdg, ns.vs, w));
    let step = gs * DT;
    match (n.task, target) {
        (Task::Goto { .. }, Some((lat, lon, _))) if dist <= step && !dropping => {
            n.lat = lat; n.lon = lon; n.cmd_spd = speed; ev.arrived = true;
            // At the end of a transit, a standing patrol is taken up again (lot P10.43: an aircraft
            // sent after a contact went idle and flew straight on); without one, it orbits there.
            n.task = match u.mission {
                Mission::Patrol { route, speed: s, alt } => { n.cmd_alt = alt; n.cmd_spd = s; Task::Patrol { route, leg: 0, speed: s } }
                Mission::None | Mission::Transit { .. } => { n.cmd_spd = 0.0; n.mission = Mission::None; Task::Idle }
            };
        }
        (Task::ReturnToBase, Some((lat, lon, _))) if dist <= REACHED && !dropping && (!recovered || diverted) && (diverted || env.decks.sea_allows(u, env.air, env.weather, env.tick)) => {
            // Landed: the turnaround starts.
            let (_, _, h) = u.home.expect("returning units have a home");
            n.lat = lat; n.lon = lon; n.alt = h; n.spd = 0.0; n.vs = 0.0; n.fuel = ns.fuel;
            n.task = Task::Grounded { until: Tick(env.tick.0 + (TURNAROUND_S / crate::time::TICK_S) as u64) };
            ev.arrived = true;
            return (n, ev);
        }
        _ => { let (la, lo) = move_by(u.lat, u.lon, course, step); n.lat = la; n.lon = lo; }
    }
    n.spd = ns.v; n.alt = ns.h; n.hdg = ns.hdg; n.fuel = ns.fuel; n.vs = ns.vs;
    // Returning home: descend to the base's altitude on the last 60 km.
    if n.task == Task::ReturnToBase && let Some((_, _, h)) = u.home && dist < 60_000.0 { n.cmd_alt = n.cmd_alt.min(h + 300.0 + dist * 0.05); }
    // Ground elevation comes with the terrain coupling (P3.4); sea level until then.
    if n.alt <= 0.0 && (n.fuel <= 0.0 || n.vs < -1.0) { n.alt = 0.0; n.spd = 0.0; n.alive = false; ev.crashed = true; }
    (n, ev)
}

/// One step of a ship or submarine: route steering, model, position. A route ends stopped.
pub fn advance_sea(u: &Unit, m: &SeaModel, env: &Env) -> (Unit, Event) {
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
    // A submarine never goes below the sea floor (less a clearance): the ordered depth is capped
    // by the depth of the water where it is; it rises when the floor comes up under it.
    let depth = match (m.submarine, seabed_limit(env, u.lat, u.lon, m.length)) { (true, Some(lim)) => u.cmd_alt.max(lim), _ => u.cmd_alt };
    let ns = naval::step(m, &s, &SeaControl { speed: speed.min(u.max_speed.max(0.0)), depth, hdg: hdg_c }, naval::sea_state(env.weather.at(env.tick, u.lat, u.lon).wind_speed, u.lat, u.lon), DT_SLOW);
    let step = ns.v * DT_SLOW;
    match target {
        Some((lat, lon, d)) if d <= step.max(1.0) => {
            n.lat = lat; n.lon = lon; n.task = Task::Idle; n.cmd_spd = 0.0; ev.arrived = true;
        }
        _ => if step > 0.0 { let (la, lo) = move_by(u.lat, u.lon, ns.hdg, step); n.lat = la; n.lon = lo; }
    }
    n.spd = ns.v; n.alt = ns.h; n.hdg = ns.hdg; n.fuel = ns.fuel; n.battery = ns.battery; n.aip = ns.aip; n.vs = ns.vs;
    // Registry 24.39: an unmanned underwater vehicle with a flat battery, afloat, drifts before the
    // wind (`UUV_LEEWAY`); it stops on reaching land (aground).
    if m.battery_only() && ns.battery <= 0.0 && ns.h >= -UUV_AWASH && !matches!(u.task, Task::Grounded { .. }) {
        let w = env.weather.at(env.tick, n.lat, n.lon);
        let drift = UUV_LEEWAY * w.wind_speed * DT_SLOW;
        if drift > 0.0 {
            let (la, lo) = move_by(n.lat, n.lon, w.wind_from + crate::math::PI, drift);
            let ashore = env.land.elevation(la, lo) > 0.0 && env.land.cover(la, lo) != crate::ground::Cover::Water;
            if !ashore { n.lat = la; n.lon = lo; }
        }
    }
    (n, ev)
}

/// Registry 24.39: leeway of an unmanned underwater vehicle adrift (battery flat, floating up to
/// the surface, `naval::step`), as a share of the wind speed at 10 m, downwind. Hypothesis H, 2 %:
/// the leeway of drifting objects measured by the US Coast Guard (Allen & Plourde, "Review of
/// Leeway: Field Experiments and Implementation", USCG R&D Center, report CG-D-08-99, 1999, DTIC
/// ADA366414) runs from about 1 % of the wind for objects floating almost awash (a person in the
/// water) to 3–6 % for life rafts (3.3 % for a four-person raft, 5.7 % for a 12-ft rubber raft);
/// a vehicle floating with only its top above the water is near the low end. Surface currents (and the Stokes drift of the waves) are not modelled: the
/// ocean data of the engine carries no currents.
pub const UUV_LEEWAY: f64 = 0.02;
/// Depth (m) down to which a vehicle counts as afloat for the drift (its hull awash).
pub const UUV_AWASH: f64 = 0.5;

/// Distance (m) ahead at which a ground vehicle reads the terrain: more than it covers while
/// braking from road speed at the 1 Hz step (about 27 m from 60 km/h).
pub const LOOKAHEAD: f64 = 50.0;
/// Widest water (m beyond the look-ahead point) a ground vehicle crosses without a detour: a
/// stream or a ditch. Since the road network (lot P6.2) wider water is crossed on bridges only;
/// it was 150 m before lot P6.10, which let tanks wade through the narrows of lakes.
pub const WATER_GAP: f64 = 50.0;
/// Heading step (rad) of the detour search around an impassable obstacle.
pub const DETOUR_STEP: f64 = 20.0 * crate::math::DEG;

/// One step of a ground vehicle: route steering, terrain ahead, model, position on the ground.
pub fn advance_ground(u: &Unit, m: &GroundModel, land: &dyn Land, tick: Tick, drive: Option<&[Waypoint]>) -> (Unit, Event) {
    // Stopped with no order: engine off, nothing to read or burn.
    if u.task == Task::Idle && u.spd == 0.0 && u.cmd_spd == 0.0 { return (*u, Event::default()); }
    // Road route (lot P6.2): road legs follow the road; off-road legs (to the road, from it to the
    // goal) are driven like a move to a point.
    let mut leg_next: Option<u32> = None;
    // A vehicle of a column waits for its turn (lot P6.3).
    if let Task::Drive { start, .. } = u.task && tick.0 < start {
        let mut n = *u;
        n.spd = (u.spd - 4.0 * DT_SLOW).max(0.0);
        return (n, Event::default());
    }
    if let (Task::Drive { speed, leg, .. }, Some(w)) = (u.task, drive) && let Some(p) = w.get(leg as usize) {
        if p.road.is_some() { return follow_road(u, m, land, w, leg as usize, speed); }
        if (leg as usize) + 1 < w.len() { leg_next = Some(leg + 1); }
    }
    let mut n = *u;
    let mut ev = Event::default();
    let (mut speed, mut hdg_c, mut target) = (u.cmd_spd, u.hdg, None);
    let goal = match (u.task, drive) {
        (Task::Goto { lat, lon, speed: s }, _) => Some((lat, lon, s)),
        (Task::Drive { speed: s, leg, .. }, Some(w)) => w.get(leg as usize).map(|p| (p.lat, p.lon, s)),
        _ => None,
    };
    if let Some((lat, lon, s)) = goal {
        let (d, brg) = distance_bearing(u.lat, u.lon, lat, lon);
        // Slow down only for the end of the move, not for the point where the road begins.
        speed = if leg_next.is_some() { s } else { s.min((d / 3.0).max(0.5)) };
        hdg_c = brg;
        target = Some((lat, lon, d));
    }
    // Terrain ahead along the heading it moves on and the one it turns to: the harder one counts.
    // The unit's altitude is the ground height at its position (set at the end of every step).
    let here = u.alt;
    // 50 m: a local flat-earth offset is exact to well under a millimetre and far cheaper.
    let k_lon = 1.0 / (R_EARTH * cos(u.lat)).max(1.0);
    let at = |h: f64, d: f64| (u.lat + d * cos(h) / R_EARTH, u.lon + d * sin(h) * k_lon);
    let ahead = |h: f64| {
        let (la, lo) = at(h, LOOKAHEAD);
        let cover = land.cover(la, lo);
        // A stream or a ditch no wider than WATER_GAP is crossed slowly (ford); wider water is
        // crossed on the bridges of the road network only.
        if cover == ground::Cover::Water {
            let mut d = LOOKAHEAD + 50.0;
            while d <= LOOKAHEAD + WATER_GAP {
                let (lb, lp) = at(h, d);
                if land.cover(lb, lp) != ground::Cover::Water { return ground::Terrain::off_road(ground::Cover::Wetland, 0.0); }
                d += 50.0;
            }
        }
        ground::Terrain::off_road(cover, (land.elevation(la, lo) - here) / LOOKAHEAD)
    };
    // Blocked towards the goal (lake, cliff): take the passable heading closest to the bearing,
    // trying first the side the vehicle is already turned to (keeps it on one side of the obstacle).
    // A goal in the water itself is not reachable: the vehicle stops at the shore.
    let mut t_c = ahead(hdg_c);
    // A vehicle already stopped against the obstacle looks again every 10 s only (cost), each on
    // its own second.
    let look = u.spd > 0.0 || (tick.0 / 100 + u64::from(u.id.0)).is_multiple_of(10);
    if look && ground::mobility(m, &t_c) == 0.0 && target.is_some_and(|(la, lo, _)| land.cover(la, lo) != ground::Cover::Water) {
        let side = if crate::flight::angle_diff(hdg_c, u.hdg) < 0.0 { -1.0 } else { 1.0 };
        // Already going round: first one step back towards the goal, then the current heading
        // (two probes per step while following a shore), the full search only if both are shut.
        let back = crate::math::wrap_tau(u.hdg - side * DETOUR_STEP);
        let dev = |h: f64| crate::flight::angle_diff(hdg_c, h).abs();
        let mut found = false;
        for h in [back, u.hdg] {
            if dev(h) > 0.0 && dev(h) <= 8.0 * DETOUR_STEP + 1e-9 {
                let th = ahead(h);
                if ground::mobility(m, &th) > 0.0 { hdg_c = h; t_c = th; found = true; break; }
            }
        }
        if !found { 'search: for k in 1..=8 {
            for sgn in [side, -side] {
                let h = crate::math::wrap_tau(hdg_c + sgn * k as f64 * DETOUR_STEP);
                let th = ahead(h);
                if ground::mobility(m, &th) > 0.0 { hdg_c = h; t_c = th; break 'search; }
            }
        } }
    }
    let t = if crate::flight::angle_diff(u.hdg, hdg_c).abs() < 1e-3 { t_c } else {
        let t1 = ahead(u.hdg);
        if ground::mobility(m, &t_c) < ground::mobility(m, &t1) { t_c } else { t1 }
    };
    let ns = ground::step(m, &GroundState { v: u.spd, hdg: u.hdg, fuel: u.fuel }, speed.min(u.max_speed.max(0.0)), hdg_c, &t, DT_SLOW);
    let step = ns.v * DT_SLOW;
    match target {
        Some((lat, lon, d)) if d <= step.max(0.5) => {
            n.lat = lat; n.lon = lon;
            match (leg_next, u.task) {
                (Some(k), Task::Drive { lat, lon, speed, start, .. }) => n.task = Task::Drive { lat, lon, speed, leg: k, start },
                _ => { n.task = Task::Idle; n.cmd_spd = 0.0; ev.arrived = true; }
            }
        }
        _ => if step > 0.0 { let (a, b) = move_by(u.lat, u.lon, ns.hdg, step); n.lat = a; n.lon = b; }
    }
    n.spd = ns.v; n.hdg = ns.hdg; n.fuel = ns.fuel;
    n.alt = land.elevation(n.lat, n.lon);
    (n, ev)
}

/// One step along the road legs of a route: the vehicle runs along the waypoints, as many as
/// its step covers, at the speed the road class allows.
fn follow_road(u: &Unit, m: &GroundModel, land: &dyn Land, w: &[Waypoint], leg: usize, speed: f64) -> (Unit, Event) {
    let mut n = *u;
    let class = w[leg].road;
    let (_, brg) = distance_bearing(u.lat, u.lon, w[leg].lat, w[leg].lon);
    let t = ground::Terrain { cover: ground::Cover::Unknown, grade: 0.0, road: class };
    let ns = ground::step(m, &GroundState { v: u.spd, hdg: brg, fuel: u.fuel }, speed.min(u.max_speed.max(0.0)), brg, &t, DT_SLOW);
    let (mut lat, mut lon, mut hdg) = (u.lat, u.lon, u.hdg);
    let mut budget = ns.v * DT_SLOW;
    let mut k = leg;
    while budget > 0.0 && k < w.len() && w[k].road.is_some() {
        let (d, b) = distance_bearing(lat, lon, w[k].lat, w[k].lon);
        if d > 0.01 { hdg = b; }
        if d <= budget { lat = w[k].lat; lon = w[k].lon; budget -= d; k += 1; }
        else { (lat, lon) = move_by(lat, lon, b, budget); budget = 0.0; }
    }
    if let Task::Drive { lat: gl, lon: go, speed: s, start, .. } = u.task { n.task = Task::Drive { lat: gl, lon: go, speed: s, leg: k as u32, start }; }
    n.lat = lat; n.lon = lon; n.hdg = hdg; n.spd = ns.v; n.fuel = ns.fuel;
    n.alt = land.elevation(n.lat, n.lon);
    (n, Event::default())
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

/// Everything a step reads besides the unit itself.
pub struct Env<'a> {
    pub tick: Tick,
    pub routes: &'a Routes,
    pub air: &'a AirModels,
    pub sea_models: &'a SeaModels,
    pub ground: &'a GroundModels,
    pub land: &'a dyn Land,
    pub weather: &'a Weather,
    pub drives: &'a Drives,
    /// Vehicles halted to fire (lot P6.9) until the given tick.
    pub halts: &'a std::collections::BTreeMap<super::UnitId, Tick>,
    /// Runways and fuel tanks in action (lot P10.92).
    pub closures: &'a super::damage::Closures,
    /// Flight decks and their aircraft (lot 123 ter).
    pub decks: &'a super::decks::Decks,
    /// Ocean data and start date: depth of the sea floor under a submarine.
    pub acoustics: &'a super::sense::Acoustics,
    pub epoch: &'a super::Epoch,
    /// Air tactics overriding heading and altitude (point 7.2).
    pub tactics: &'a super::airtactics::AirTactics,
    /// Air logistics: aircraft refuelling from a tanker (point 7.4).
    pub airlog: &'a super::airlog::AirLogistics,
    /// Units of the missions (registry 27.3: an aircraft of a mission takes off after its turnaround).
    pub assigned: &'a std::collections::BTreeMap<super::UnitId, u32>,
    /// Registry 46.1: arsenals and weapon models (drop tanks).
    pub arsenals: &'a super::weapons::Arsenals,
    pub weapon_models: &'a super::weapons::WeaponModels,
    /// Registry 55.6: set-down orders (an aircraft with a drop order flies over its drop point).
    pub lift: &'a super::transport::Lift,
}

/// Clearance a submarine keeps above the sea floor (m, hypothesis H): 15 % of its length, about
/// one and a half hull diameters (Suffren 15 m, Kilo 11 m), at least 2 m (a small survey UUV
/// flies a few metres off the bottom) and at most 20 m.
pub fn seabed_clearance(length: f64) -> f64 { (0.15 * length).clamp(2.0, 20.0) }
/// Identity of the isovelocity sea used without ocean data (`acoustic::Isovelocity`): its 100 m
/// floor is a placeholder, not a sea floor, so it does not limit a submarine.
pub(crate) const NO_OCEAN: u64 = 1;

/// Deepest depth (m, negative) a submarine of `length` may hold at a point: the sea floor less
/// the clearance, from the ocean data; `None` without ocean data, on land or off its grid.
pub fn seabed_limit(env: &Env, lat: f64, lon: f64, length: f64) -> Option<f64> {
    seabed_floor_limit(env.acoustics, env.epoch, env.tick, lat, lon, length).map(|(lim, _)| lim)
}

/// Same as [`seabed_limit`] from the resources themselves, with the depth of the sea floor (m,
/// positive): `(limit, floor)`. The unit card shows it (point 25.11).
pub fn seabed_floor_limit(ac: &super::sense::Acoustics, epoch: &super::Epoch, t: Tick, lat: f64, lon: f64, length: f64) -> Option<(f64, f64)> {
    if ac.ocean.identity() == NO_OCEAN { return None; }
    super::navalops::water_depth(ac, epoch, t, lat, lon).map(|floor| (-(floor - seabed_clearance(length)).max(0.0), floor))
}

/// New state of one unit after one step; a pure function of the previous state and the environment.
pub fn advance(u: &Unit, env: &Env) -> (Unit, Event) {
    if !u.alive { return (*u, Event::default()); }
    if let Motion::Air(i) = u.motion && let Some(m) = env.air.0.get(i as usize) { return advance_air(u, m, env); }
    if let Motion::Sea(i) = u.motion && let Some(m) = env.sea_models.0.get(i as usize) { return advance_sea(u, m, env); }
    // A vehicle without a stabiliser halts to fire (lot P6.9).
    if matches!(u.motion, Motion::Ground(_)) && env.halts.get(&u.id).is_some_and(|&h| env.tick < h) {
        let mut n = *u;
        n.spd = (u.spd - 4.0 * DT_SLOW).max(0.0);
        return (n, Event::default());
    }
    if let Motion::Ground(i) = u.motion && let Some(m) = env.ground.0.get(i as usize) { return advance_ground(u, m, env.land, env.tick, env.drives.0.get(&u.id).map(Vec::as_slice)); }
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
        // Patrols and bases are for aircraft; any other task keeps heading and speed here.
        _ => {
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
/// The resources a motion system reads.
#[derive(bevy_ecs::system::SystemParam)]
pub struct EnvRes<'w> {
    clock: Res<'w, Clock>,
    routes: Res<'w, Routes>,
    air: Res<'w, AirModels>,
    sea_models: Res<'w, SeaModels>,
    ground: Res<'w, GroundModels>,
    land: Res<'w, LandData>,
    weather: Res<'w, WeatherData>,
    drives: Res<'w, Drives>,
    bf: Res<'w, super::combat::Battlefield>,
    closures: Res<'w, super::damage::Closures>,
    decks: Res<'w, super::decks::Decks>,
    acoustics: Res<'w, super::sense::Acoustics>,
    epoch: Res<'w, super::Epoch>,
    tactics: Res<'w, super::airtactics::AirTactics>,
    airlog: Res<'w, super::airlog::AirLogistics>,
    plans: Res<'w, super::missions::Plans>,
    lines: Res<'w, super::strikes::ReleaseLines>,
    arsenals: Res<'w, super::weapons::Arsenals>,
    weapon_models: Res<'w, super::weapons::WeaponModels>,
    lift: Res<'w, super::transport::Lift>,
}

pub fn move_fast(q: Query<(Entity, &mut Unit), Without<super::transport::Aboard>>, stats: ResMut<Stats>, env: EnvRes) { move_units(false, q, stats, env); }
pub fn move_slow(q: Query<(Entity, &mut Unit), Without<super::transport::Aboard>>, stats: ResMut<Stats>, env: EnvRes) { move_units(true, q, stats, env); }

fn move_units(slow_rate: bool, mut q: Query<(Entity, &mut Unit), Without<super::transport::Aboard>>, mut stats: ResMut<Stats>, r: EnvRes) {
    // References, not copies (lot P10.78): the units are read in place, then written back.
    let mut before: Vec<(Entity, &Unit)> = q.iter().filter(|(_, u)| slow(u) == slow_rate).collect();
    before.sort_unstable_by_key(|(_, u)| u.id);
    let env = Env { tick: r.clock.tick, routes: &r.routes, air: &r.air, sea_models: &r.sea_models, ground: &r.ground, land: &*r.land.0, weather: &r.weather.0, drives: &r.drives, halts: &r.bf.halts, closures: &r.closures, decks: &r.decks, acoustics: &r.acoustics, epoch: &r.epoch, tactics: &r.tactics, airlog: &r.airlog, assigned: &r.plans.assigned, arsenals: &r.arsenals, weapon_models: &r.weapon_models, lift: &r.lift };
    let after: Vec<(Unit, Event)> = before.par_iter().map(|(_, u)| {
        let (mut n, event) = advance(u, &env);
        // H: a strict release circle is a hard boundary. Hold at its edge through
        // the release decision, then turn outward as the return order takes over.
        if !r.lines.0.is_empty() && matches!(u.motion, Motion::Air(_))
            && let Some(mid) = r.plans.assigned.get(&u.id)
            && let Some(line) = r.lines.0.get(mid)
            && let Some(m) = r.plans.missions.get(mid)
            && let super::missions::MissionKind::Strike { zone, .. } = m.kind
            && zone.dist(n.lat, n.lon) < line.radius_m && zone.dist(u.lat, u.lon) >= line.radius_m {
            let bearing = distance_bearing(zone.lat, zone.lon, u.lat, u.lon).1;
            (n.lat, n.lon) = destination(zone.lat, zone.lon, bearing, line.radius_m + 0.01);
        }
        (n, event)
    }).collect();
    let ents: Vec<Entity> = before.into_iter().map(|(e, _)| e).collect();
    // Each write targets its own entity: the order of the writes cannot change the result.
    for (e, (n, ev)) in ents.iter().zip(after) {
        if ev.arrived { stats.arrivals += 1; }
        if ev.crashed { stats.crashes += 1; }
        if let Ok((_, mut u)) = q.get_mut(*e) { *u = n; }
    }
}

/// Road routes of vehicles that no longer drive them (arrived, new order, destroyed) are dropped.
pub fn drop_finished_drives(q: Query<&Unit>, mut d: ResMut<Drives>) {
    if d.0.is_empty() { return; }
    let live: std::collections::BTreeSet<super::UnitId> = q.iter().filter(|u| u.alive && matches!(u.task, Task::Drive { .. })).map(|u| u.id).collect();
    d.0.retain(|id, _| live.contains(id));
}
