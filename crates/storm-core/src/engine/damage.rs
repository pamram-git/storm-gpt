//! System-by-system damage (lot P5.8, decision 3).
//!
//! A ship is cut into six zones: fore, middle and aft, each above and below the waterline.
//! Its sensors, launchers, propulsion and command are placed in zones by kind and arcs. A hit
//! costs damage points (imported scale, the same as the platform's) and may destroy or put out of
//! action the systems of its zone (and, less likely, of the neighbouring ones); it may start a
//! fire above the waterline or a leak below it. Fires grow and spread unless the damage
//! control puts them out; leaks fill the zones until shored. The ship sinks when its damage
//! points are gone or it floods past 60 %. Vehicles and installations only lose damage points
//! (destroyed when they are gone, slowed past half; armour per face comes in P6).
//!
//! Lot P10.92, out of action (after CMO): an installation (runway, shelter, fuel tank…) is put out
//! of action when it has lost a share of its damage points, a soft ground system (radar, launcher,
//! truck) when a burst harms it without destroying it. It stays a target but loses its function
//! (sensors off, launchers blocked; a runway closes its base, a fuel tank stops the refuelling) and
//! comes back after a fixed repair delay by type. It is destroyed only when all is lost.

use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use super::sense::{self, Fits, SensorKind, SensorModels, AIR, LAND, SUBSURFACE};
use super::weapons::{Arsenals, EngageLog, Event, WeaponKind};
use super::{Clock, Unit, UnitId};
use crate::math;
use crate::rng::{uniform, Stream};
use crate::time::Tick;

/// What a system is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SysKind { Sensor(u16), Launcher(u16), Propulsion, Command }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum SysState {
    Ok,
    /// Out of action until repaired.
    Damaged { until: Tick },
    Destroyed,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct System {
    pub kind: SysKind,
    /// Zone: 2 × (0 fore, 1 middle, 2 aft) + (0 above, 1 below the waterline).
    pub zone: u8,
    pub state: SysState,
    /// Emission state of a sensor before it was hit (restored on repair).
    pub was_on: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    /// Fire intensity (0 none, 1 fully ablaze); flooding (share of the zone filled); leak
    /// (filling rate, share per minute) until shored.
    pub fire: f64,
    pub flood: f64,
    pub leak: f64,
}

/// Damage state of a unit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hull {
    pub dp_max: f64,
    pub dp_lost: f64,
    pub zones: [Zone; 6],
    pub systems: Vec<System>,
    /// Maximum speed before any damage (m/s); `None` until first hit.
    pub base_speed: Option<f64>,
}

impl Hull {
    pub fn new(dp_max: f64) -> Hull { Hull { dp_max: dp_max.max(1.0), dp_lost: 0.0, zones: [Zone::default(); 6], systems: Vec::new(), base_speed: None } }
    /// Crew and structure left for damage control (1 intact, 0 wrecked).
    pub fn integrity(&self) -> f64 { (1.0 - self.dp_lost / self.dp_max).clamp(0.0, 1.0) }
    /// Share of the hull flooded (the zones below the waterline weigh most).
    pub fn flooding(&self) -> f64 {
        let lower: f64 = (0..3).map(|i| self.zones[2 * i + 1].flood).sum::<f64>() / 3.0;
        let upper: f64 = (0..3).map(|i| self.zones[2 * i].flood).sum::<f64>() / 3.0;
        (0.8 * lower + 0.2 * upper).min(1.0)
    }
    pub fn burning(&self) -> bool { self.zones.iter().any(|z| z.fire > 0.0) }
    pub fn state_of(&self, k: SysKind) -> Option<SysState> { self.systems.iter().find(|s| s.kind == k).map(|s| s.state) }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hulls(pub BTreeMap<UnitId, Hull>);

/// Default damage points when the base gives none.
pub fn default_dp(domain: u8) -> f64 { match domain { LAND => 30.0, SUBSURFACE => 400.0, _ => 500.0 } }

/// Time to repair a damaged system (s).
const REPAIR: f64 = 600.0;

/// Longitudinal position (0 fore, 1 middle, 2 aft) of a launcher from its arcs: the half it
/// covers most (bits are 22.5° sectors clockwise from the bow).
fn station_of_arcs(arcs: u16) -> u8 {
    if arcs == u16::MAX || arcs == 0 { return 1; }
    let fwd = (arcs & 0xF00F).count_ones();
    let aft = (arcs & 0x0FF0).count_ones();
    if fwd > aft { 0 } else if aft > fwd { 2 } else { 1 }
}

/// Place the systems of a ship in its zones (first hit).
fn layout(id: UnitId, fits: &Fits, smodels: &SensorModels, arsenals: &Arsenals) -> Vec<System> {
    let mut v = Vec::new();
    if let Some(list) = fits.0.get(&id) {
        let mut above = 0u8;
        for (i, f) in list.iter().enumerate() {
            let sonar = smodels.0.get(f.model as usize).is_some_and(|m| matches!(m.kind, SensorKind::SonarActive | SensorKind::SonarPassive));
            let zone = if sonar { 1 } else { let st = [1, 0, 2][(above % 3) as usize]; above += 1; 2 * st };
            v.push(System { kind: SysKind::Sensor(i as u16), zone, state: SysState::Ok, was_on: f.on });
        }
    }
    if let Some(a) = arsenals.0.get(&id) {
        for (j, l) in a.launchers.iter().enumerate() { v.push(System { kind: SysKind::Launcher(j as u16), zone: 2 * station_of_arcs(l.arcs), state: SysState::Ok, was_on: false }); }
    }
    v.push(System { kind: SysKind::Propulsion, zone: 5, state: SysState::Ok, was_on: false });
    v.push(System { kind: SysKind::Command, zone: 2, state: SysState::Ok, was_on: false });
    v
}

/// Zones next to `z` (same station other level, same level neighbouring stations).
fn adjacent(a: u8, b: u8) -> bool {
    let (sa, la, sb, lb) = (a / 2, a % 2, b / 2, b % 2);
    (sa == sb && la != lb) || (la == lb && sa.abs_diff(sb) == 1)
}

/// A hit on a ship, submarine, vehicle or installation (called by the weapon effects).
#[allow(clippy::too_many_arguments)]
pub(crate) fn hit(u: &mut Unit, hull: &mut Hull, t: Tick, seed: u64, damage: f64, rel: f64, below: bool, kind: WeaponKind,
                  fits: &mut Fits, smodels: &SensorModels, arsenals: &mut Arsenals, log: &mut EngageLog, salt: u64) {
    let dom = sense::domain_of(u);
    if hull.base_speed.is_none() { hull.base_speed = Some(u.max_speed); }
    hull.dp_lost += damage;
    if dom & LAND != 0 || dom == AIR { return; }
    if hull.systems.is_empty() { hull.systems = layout(u.id, fits, smodels, arsenals); }
    let d = |k: u64| uniform(seed, Stream::Damage, (u64::from(u.id.0) << 24) ^ t.0, salt, k);
    let a = rel.abs();
    let station = if a < 35.0 * math::DEG { 0 } else if a > 145.0 * math::DEG { 2 } else { let x = d(0); if x < 0.3 { 0 } else if x < 0.7 { 1 } else { 2 } };
    let level = if below || dom == SUBSURFACE || (kind == WeaponKind::Missile && d(1) < 0.3) { 1 } else { 0 };
    let zone = 2 * station + level;
    let sev = damage / hull.dp_max;
    for (i, s) in hull.systems.iter_mut().enumerate() {
        let w = if s.zone == zone { 1.0 } else if adjacent(s.zone, zone) { 0.4 } else { continue };
        if s.state == SysState::Destroyed { continue; }
        let x = d(10 + i as u64);
        let (pd, pk) = ((8.0 * sev * w).min(1.0), (3.0 * sev * w).min(1.0));
        let new = if x < pk { SysState::Destroyed } else if x < pd { SysState::Damaged { until: Tick(t.0 + (REPAIR * 100.0) as u64) } } else { continue };
        s.state = new;
        log.push(Event::SystemHit { t, unit: u.id, system: s.kind, destroyed: new == SysState::Destroyed });
    }
    let z = &mut hull.zones[zone as usize];
    if level == 0 {
        if d(2) < (0.2 + 4.0 * sev).min(0.9) { z.fire = z.fire.max((0.2 + sev).min(1.0)); }
    } else {
        z.leak += sev * if below { 2.0 } else { 0.5 };
    }
    effects(u, hull, fits, arsenals, t);
}

/// Bring the unit in line with its damage: sensors and launchers out of action, speed.
fn effects(u: &mut Unit, hull: &Hull, fits: &mut Fits, arsenals: &mut Arsenals, t: Tick) {
    for s in &hull.systems {
        match (s.kind, s.state) {
            (SysKind::Sensor(i), SysState::Ok) => if s.was_on && let Some(f) = fits.0.get_mut(&u.id).and_then(|v| v.get_mut(i as usize)) { f.on = true; },
            (SysKind::Sensor(i), _) => if let Some(f) = fits.0.get_mut(&u.id).and_then(|v| v.get_mut(i as usize)) { f.on = false; },
            (SysKind::Launcher(j), SysState::Destroyed) => if let Some(l) = arsenals.0.get_mut(&u.id).and_then(|a| a.launchers.get_mut(j as usize)) {
                l.ready = 0; l.reserve = 0; l.capacity = 0; l.loading = None; l.salvo = None;
            },
            (SysKind::Launcher(j), SysState::Damaged { until }) => if let Some(l) = arsenals.0.get_mut(&u.id).and_then(|a| a.launchers.get_mut(j as usize))
                && l.next < until { l.next = until; },
            (SysKind::Command, SysState::Destroyed) => if let Some(a) = arsenals.0.get_mut(&u.id) { a.channels = 0; },
            _ => {}
        }
    }
    let base = hull.base_speed.unwrap_or(u.max_speed);
    let prop = match hull.state_of(SysKind::Propulsion) { Some(SysState::Destroyed) => 0.0, Some(SysState::Damaged { .. }) => 0.5, _ => 1.0 };
    let land_factor = if hull.systems.is_empty() && hull.dp_lost >= 0.5 * hull.dp_max { 0.5 } else { 1.0 };
    u.max_speed = base * prop * land_factor * (1.0 - hull.flooding()).max(0.0);
    if u.spd > u.max_speed { u.spd = u.max_speed; }
    if u.cmd_spd > u.max_speed { u.cmd_spd = u.max_speed; }
    let _ = t;
}

/// Destroyed or sunk.
pub fn lost(h: &Hull) -> bool { h.dp_lost >= h.dp_max || h.flooding() >= 0.6 }

/// Fires, flooding, damage control and repairs, once a second (lot P5.8).
#[allow(clippy::too_many_arguments)]
pub(crate) fn evolve(mut q: Query<&mut Unit>, clock: Res<Clock>, mut hulls: ResMut<Hulls>, mut fits: ResMut<Fits>, mut arsenals: ResMut<Arsenals>, mut log: ResMut<EngageLog>) {
    if hulls.0.is_empty() { return; }
    let t = clock.tick;
    let mut units: Vec<Mut<Unit>> = q.iter_mut().filter(|u| hulls.0.contains_key(&u.id)).collect();
    units.sort_by_key(|u| u.id);
    for u in units.iter_mut() {
        if !u.alive { continue; }
        let h = hulls.0.get_mut(&u.id).expect("filtered");
        if h.systems.is_empty() && !h.burning() && h.zones.iter().all(|z| z.leak <= 0.0) {
            if lost(h) { u.alive = false; u.spd = 0.0; log.push(Event::Sunk { t, unit: u.id }); }
            continue;
        }
        let crew = h.integrity();
        let fires = h.zones.iter().filter(|z| z.fire > 0.0).count().max(1) as f64;
        let d = |k: u64| uniform(clock.seed, Stream::Damage, (u64::from(u.id.0) << 24) ^ t.0, 0xF1, k);
        let mut ignite = [false; 6];
        for (i, z) in h.zones.iter_mut().enumerate() {
            if z.fire > 0.0 {
                // Growth 0.2 %/s of itself, damage control 0.6 %/s shared between the fires.
                z.fire = (z.fire * 1.002 + 0.0005 - 0.006 * crew / fires).min(1.0);
                if z.fire <= 0.0 { z.fire = 0.0; }
                if z.fire > 0.5 && d(i as u64) < 0.003 * z.fire { ignite[i] = true; }
            }
            if z.leak > 0.0 {
                z.flood = (z.flood + z.leak / 60.0).min(1.0);
                z.leak = (z.leak - 0.0005 * crew).max(0.0);
            }
        }
        let burn: f64 = h.zones.iter().map(|z| z.fire).sum();
        h.dp_lost += burn * h.dp_max * 0.0005;
        for i in 0..6u8 {
            if !ignite[i as usize] { continue; }
            for j in 0..6u8 { if adjacent(i, j) && h.zones[j as usize].fire == 0.0 && j % 2 == 0 { h.zones[j as usize].fire = 0.2; break; } }
        }
        // Systems in a burning zone may fail; damaged ones come back after their repair time.
        let zones = h.zones;
        for (k, s) in h.systems.iter_mut().enumerate() {
            let f = zones[s.zone as usize].fire;
            if s.state == SysState::Ok && f > 0.0 && d(100 + k as u64) < 0.001 * f {
                s.state = SysState::Damaged { until: Tick(t.0 + (REPAIR * 100.0) as u64) };
                log.push(Event::SystemHit { t, unit: u.id, system: s.kind, destroyed: false });
            }
            if let SysState::Damaged { until } = s.state && t >= until && crew > 0.3 && f == 0.0 { s.state = SysState::Ok; }
        }
        let hull = h.clone();
        effects(u, &hull, &mut fits, &mut arsenals, t);
        if lost(&hull) { u.alive = false; u.spd = 0.0; log.push(Event::Sunk { t, unit: u.id }); }
    }
}

/// What an installation or a soft ground system is for (lot P10.92).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Function { Runway, AircraftShelter, Hangar, FuelTank, Depot, Industrial, Barracks, Command, GroundSystem,
    /// Flight deck of a ship (lot 123 ter): a runway that moves; set by `decks`, never a rule.
    Deck }

/// Out-of-action rule of a unit (lot P10.92): share of its damage points that puts it out of action,
/// repair delay (s), radius of its footprint (m, the circle of the same area), struck anywhere on it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rule { pub function: Function, pub threshold: f64, pub repair: f64, pub radius: f64 }

/// A unit out of action: until when, which of its sensors were on, its top speed before (m/s).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outage { pub until: Tick, pub was_on: Vec<bool>, pub speed: f64 }

/// Rules and outages (lot P10.92).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Structures { pub rules: BTreeMap<UnitId, Rule>, pub out: BTreeMap<UnitId, Outage> }

/// Distance (m) from an aircraft's home base within which a runway or fuel tank of its side
/// serves that base.
pub const BASE_RADIUS: f64 = 3000.0;

/// State of a base for its aircraft (lot P10.92): runways and fuel tanks of each side, and
/// whether each is in action. Rebuilt every second; empty when there is none.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Closures(pub Vec<(u8, f64, f64, Function, bool)>);

impl Closures {
    /// (can take off and land, can refuel) at the base `home` of side `side`: a function is lost when
    /// the base has some of it within `BASE_RADIUS` and none in action.
    pub fn at(&self, side: u8, home: (f64, f64)) -> (bool, bool) {
        if self.0.is_empty() { return (true, true); }
        // A flight deck counts as a runway (lot 123 ter).
        let is = |c: Function, f: Function| c == f || (f == Function::Runway && c == Function::Deck);
        let near = |f: Function| self.0.iter().filter(move |c| c.0 == side && is(c.3, f) && super::motion::distance(c.1, c.2, home.0, home.1) <= BASE_RADIUS);
        let open = |f: Function| { let mut it = near(f).peekable(); it.peek().is_none() || near(f).any(|c| c.4) };
        (open(Function::Runway), open(Function::FuelTank))
    }
    /// Nearest runway of the side in action, other than within `BASE_RADIUS` of `home` (diversion).
    pub fn divert(&self, side: u8, home: (f64, f64), from: (f64, f64)) -> Option<(f64, f64)> {
        self.0.iter().filter(|c| c.0 == side && c.3 == Function::Runway && c.4 && super::motion::distance(c.1, c.2, home.0, home.1) > BASE_RADIUS)
            .map(|c| (super::motion::distance(c.1, c.2, from.0, from.1), c.1, c.2))
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.total_cmp(&b.2))).map(|(_, la, lo)| (la, lo))
    }
}

/// Put a unit out of action until `t + repair` (nothing if it already is): sensors off, launchers
/// blocked.
#[allow(clippy::too_many_arguments)]
pub(crate) fn put_out(u: &Unit, speed: f64, rule: &Rule, t: Tick, st: &mut Structures, fits: &mut Fits, arsenals: &mut Arsenals, log: &mut EngageLog) {
    if st.out.contains_key(&u.id) || !u.alive { return; }
    let until = Tick(t.0 + (rule.repair * 100.0) as u64);
    let was_on = fits.0.get_mut(&u.id).map(|v| v.iter_mut().map(|f| { let on = f.on; f.on = false; on }).collect()).unwrap_or_default();
    if let Some(a) = arsenals.0.get_mut(&u.id) { for l in a.launchers.iter_mut() { if l.next < until { l.next = until; } l.salvo = None; } }
    st.out.insert(u.id, Outage { until, was_on, speed });
    log.push(Event::OutOfAction { t, unit: u.id, until });
}

/// After a hit on a unit with a rule: out of action once its damage passes the threshold.
pub(crate) fn check_out(u: &Unit, hull: &Hull, t: Tick, st: &mut Structures, fits: &mut Fits, arsenals: &mut Arsenals, log: &mut EngageLog) {
    if let Some(rule) = st.rules.get(&u.id).copied() && hull.dp_lost >= rule.threshold * hull.dp_max && !lost(hull) {
        put_out(u, u.max_speed, &rule, t, st, fits, arsenals, log);
    }
}

/// Damage points delivered to an installation by a burst `miss` metres from its centre: all of
/// them on its footprint, falling off to nothing one lethal radius beyond.
pub fn structure_damage(damage: f64, miss: f64, radius: f64, explosive: f64) -> f64 {
    if miss <= radius { return damage; }
    let lethal = super::weapons::lethal_radius(explosive).max(1.0);
    damage * (1.0 - (miss - radius) / lethal).max(0.0)
}

/// Repairs and base closures, once a second (lot P10.92). A repaired installation keeps half of
/// the damage that put it out of action (the craters are filled, the wreckage stays).
#[allow(clippy::too_many_arguments)]
pub(crate) fn repairs(mut q: Query<&mut Unit>, clock: Res<Clock>, mut st: ResMut<Structures>, mut hulls: ResMut<Hulls>, mut fits: ResMut<Fits>,
                      mut vehicles: ResMut<super::combat::Vehicles>, mut closures: ResMut<Closures>, mut log: ResMut<EngageLog>,
                      (mut ab, mut arsenals, mut harms): (ResMut<Airbases>, ResMut<Arsenals>, ResMut<super::weapons::Harms>)) {
    if st.rules.is_empty() && ab.is_empty() { return; }
    if !ab.is_empty() || st.rules.values().any(|r| matches!(r.function, Function::AircraftShelter | Function::Hangar | Function::Depot)) {
        let mut units: Vec<Mut<Unit>> = q.iter_mut().collect();
        units.sort_by_key(|u| u.id);
        airbases(&mut units, clock.tick, clock.seed, &st, &mut ab, &mut arsenals, &mut harms, &mut log);
    }
    let t = clock.tick;
    let due: Vec<UnitId> = st.out.iter().filter(|(_, o)| t >= o.until).map(|(id, _)| *id).collect();
    for id in due {
        let Some(o) = st.out.remove(&id) else { continue };
        let Some(mut u) = q.iter_mut().find(|u| u.id == id && u.alive) else { continue };
        if let Some(v) = fits.0.get_mut(&id) { for (f, on) in v.iter_mut().zip(o.was_on.iter()) { f.on = *on; } }
        // A soft ground system moves and fires again.
        if let Some(v) = vehicles.0.get_mut(&id) { v.damage.immobilised = false; v.damage.weapons_out = false; u.max_speed = o.speed; }
        if let (Some(r), Some(h)) = (st.rules.get(&id), hulls.0.get_mut(&id)) { h.dp_lost = h.dp_lost.min(0.5 * r.threshold * h.dp_max); }
        log.push(Event::BackInAction { t, unit: id });
    }
    *closures = closures_of(q.iter(), &st);
}

/// Runways and fuel tanks of each side and whether each is in action, in unit order.
pub(crate) fn closures_of<'a>(units: impl Iterator<Item = &'a Unit>, st: &Structures) -> Closures {
    let mut v: Vec<&Unit> = units.filter(|u| st.rules.get(&u.id).is_some_and(|r| matches!(r.function, Function::Runway | Function::FuelTank))).collect();
    v.sort_by_key(|u| u.id);
    Closures(v.into_iter().map(|u| (u.side, u.lat, u.lon, st.rules[&u.id].function, u.alive && !st.out.contains_key(&u.id))).collect())
}

/// Overall state of a unit (lot P10.92).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status { Operational, Damaged, OutOfAction { until: Option<Tick> }, Destroyed }

// ---- Air bases (lot P10.95, decisions of P, 23/11/2026) ------------------------------------------
// - Aircraft on the ground: each takes a hardened shelter of its base, then a hangar place; the
//   others stand on the open parking. A shelter or hangar destroyed destroys the aircraft inside;
//   out of action, the aircraft is damaged and kept on the ground until the repair. An aircraft on
//   the parking is exposed to every burst near it (blast and fragments against a soft target).
// - Munition stocks by base, given by the scenario: an aircraft on the ground rearms from the
//   stock of its base (what it fired, launcher by launcher), once per turnaround, as long as one
//   ammunition depot of the base is in action (any base without a depot rearms freely from its
//   stock). A depot destroyed takes its share of the stock with it.

/// Aircraft a hangar holds (game template: a 60 m x 50 m hangar, four fighters).
pub const HANGAR_PLACES: usize = 4;
/// Time a damaged aircraft on the open parking is kept on the ground for repair (s), game template.
pub const PARKED_REPAIR_S: f64 = 6.0 * 3600.0;

/// Munition stock of a base (lot P10.95): weapon model index and rounds left.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BaseStock { pub name: String, pub lat: f64, pub lon: f64, pub items: BTreeMap<u32, u32>, pub depots_lost: BTreeSet<UnitId> }

/// A burst on the ground near which aircraft on the open parking may be harmed.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Burst { pub lat: f64, pub lon: f64, pub explosive: f64, pub miss: f64, pub salt: u64 }

/// Air base state (lot P10.95).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Airbases {
    pub stocks: Vec<BaseStock>,
    /// Turnaround (its end tick) for which each aircraft has rearmed.
    pub rearmed: BTreeMap<UnitId, Tick>,
    /// Shelter or hangar of each aircraft on the ground; absent: on the open parking.
    pub shelter: BTreeMap<UnitId, UnitId>,
    /// Shelters and hangars hit since the last second: (structure, destroyed, out of action until).
    pub hit_shelters: Vec<(UnitId, bool, Tick)>,
    pub bursts: Vec<Burst>,
}

impl Airbases {
    pub fn is_empty(&self) -> bool { self.stocks.is_empty() && self.rearmed.is_empty() && self.shelter.is_empty() && self.hit_shelters.is_empty() && self.bursts.is_empty() }
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool { super::motion::distance(a.0, a.1, b.0, b.1) <= BASE_RADIUS }

/// Shelters, hangars, parking, rearming, once a second (called by `repairs`).
#[allow(clippy::too_many_arguments)]
fn airbases(units: &mut [Mut<Unit>], t: Tick, seed: u64, st: &Structures, ab: &mut Airbases, arsenals: &mut Arsenals, harms: &mut super::weapons::Harms, log: &mut EngageLog) {
    let grounded = |u: &Unit| u.alive && matches!(u.motion, super::Motion::Air(_)) && matches!(u.task, super::Task::Grounded { .. }) && u.home.is_some();
    let any_ground = units.iter().any(|u| grounded(u));
    // 1. Places: shelters first, then hangar places, by unit order; the rest on the parking.
    ab.shelter.clear();
    if any_ground {
        let mut places: Vec<(UnitId, u8, (f64, f64), usize)> = units.iter()
            .filter(|u| u.alive && !st.out.contains_key(&u.id))
            .filter_map(|u| st.rules.get(&u.id).and_then(|r| match r.function {
                Function::AircraftShelter => Some((u.id, u.side, (u.lat, u.lon), 1)),
                Function::Hangar => Some((u.id, u.side, (u.lat, u.lon), HANGAR_PLACES)),
                _ => None,
            })).collect();
        // Shelters before hangars, each in unit order.
        places.sort_by_key(|p| (p.3, p.0));
        let mut used: BTreeMap<UnitId, usize> = BTreeMap::new();
        for u in units.iter().filter(|u| grounded(u)) {
            let (hl, hn, _) = u.home.expect("grounded aircraft have a home");
            if let Some(p) = places.iter().find(|p| p.1 == u.side && near(p.2, (hl, hn)) && used.get(&p.0).copied().unwrap_or(0) < p.3) {
                *used.entry(p.0).or_insert(0) += 1;
                ab.shelter.insert(u.id, p.0);
            }
        }
    }
    // 2. Shelters and hangars hit: the aircraft inside share their fate.
    let hits = std::mem::take(&mut ab.hit_shelters);
    for (sid, destroyed, until) in hits {
        let inside: Vec<UnitId> = ab.shelter.iter().filter(|(_, s)| **s == sid).map(|(a, _)| *a).collect();
        for id in inside {
            let Some(u) = units.iter_mut().find(|u| u.id == id) else { continue };
            if destroyed { u.alive = false; u.spd = 0.0; log.push(Event::Sunk { t, unit: id }); continue; }
            harms.0.entry(id).or_default().hits += 1;
            if let super::Task::Grounded { until: g } = u.task && g < until { u.task = super::Task::Grounded { until }; }
        }
    }
    // 3. Bursts near the open parking.
    let bursts = std::mem::take(&mut ab.bursts);
    for b in bursts {
        for u in units.iter_mut().filter(|u| grounded(u) && !ab.shelter.contains_key(&u.id)) {
            let d = super::motion::distance(b.lat, b.lon, u.lat, u.lon);
            let r = math::sqrt(d * d + b.miss * b.miss);
            if r > super::weapons::blast_reach(b.explosive) { continue; }
            let p = super::weapons::soft_kill(b.explosive, r);
            let x = uniform(seed, Stream::Damage, b.salt, u64::from(u.id.0), 0xA1);
            if x < p {
                u.alive = false; u.spd = 0.0; log.push(Event::Sunk { t, unit: u.id });
            } else if x < (2.0 * p).min(1.0) {
                harms.0.entry(u.id).or_default().hits += 1;
                let until = Tick(t.0 + (PARKED_REPAIR_S * 100.0) as u64);
                if let super::Task::Grounded { until: g } = u.task && g < until { u.task = super::Task::Grounded { until }; }
            }
        }
    }
    // 4. Depots lost take their share of the stock.
    for stock in ab.stocks.iter_mut() {
        let depots: Vec<&Mut<Unit>> = units.iter().filter(|u| st.rules.get(&u.id).is_some_and(|r| r.function == Function::Depot) && near((u.lat, u.lon), (stock.lat, stock.lon))).collect();
        let standing = depots.iter().filter(|u| u.alive).count();
        let newly: Vec<UnitId> = depots.iter().filter(|u| !u.alive && !stock.depots_lost.contains(&u.id)).map(|u| u.id).collect();
        for id in newly {
            let before = standing + 1;
            for n in stock.items.values_mut() { *n -= *n / before as u32; }
            stock.depots_lost.insert(id);
        }
    }
    // 5. Rearming, once per turnaround.
    if ab.stocks.is_empty() { return; }
    for u in units.iter().filter(|u| grounded(u)) {
        let super::Task::Grounded { until } = u.task else { continue };
        if ab.rearmed.get(&u.id) == Some(&until) { continue; }
        let (hl, hn, _) = u.home.expect("grounded aircraft have a home");
        let Some(si) = ab.stocks.iter().position(|s| near((s.lat, s.lon), (hl, hn))) else { continue };
        // A base with depots rearms only while one of them is in action.
        let depots: Vec<&Mut<Unit>> = units.iter().filter(|d| d.side == u.side && st.rules.get(&d.id).is_some_and(|r| r.function == Function::Depot) && near((d.lat, d.lon), (hl, hn))).collect();
        if !depots.is_empty() && !depots.iter().any(|d| d.alive && !st.out.contains_key(&d.id)) { continue; }
        let Some(a) = arsenals.0.get_mut(&u.id) else { ab.rearmed.insert(u.id, until); continue };
        let stock = &mut ab.stocks[si];
        for l in a.launchers.iter_mut() {
            let want = l.capacity.saturating_sub(l.ready);
            let have = stock.items.get_mut(&l.weapon);
            let Some(have) = have else { continue };
            let n = want.min(*have);
            *have -= n;
            l.ready += n;
        }
        ab.rearmed.insert(u.id, until);
    }
}
