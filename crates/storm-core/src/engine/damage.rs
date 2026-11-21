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

use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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
