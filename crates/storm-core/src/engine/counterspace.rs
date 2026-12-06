//! Counter-space (lot P11.8, decisions of P, 27 and 29/11/2026): game rules only.
//!
//! - **Rule of engagement "space weapons"** per side, three levels: forbidden (default),
//!   reversible only (dazzling laser, jamming of the imaging satellites), everything (anti-satellite
//!   missile as well).
//! - **Anti-satellite missile fired from the ground** (Nudol, red side only): the player aims a
//!   satellite from the Space panel; the launcher fires by itself at the next pass in reach
//!   (satellite below its ceiling and above 10° when the missile gets there, `ASAT_FLIGHT_S`
//!   later); a hit (chance `ASAT_PK`) destroys the satellite: it is gone from every function,
//!   for both sides. No debris in v1.
//! - **Dazzling laser** (Peresvet): an optical satellite flying in its altitude band brings back
//!   nothing from a shot within `LASER_RADIUS` of the laser: that pass is lost, the next is normal.
//! - **Jamming of the imaging satellites' links** (satellite communications jammers, Tirada-2):
//!   a radar or optical shot whose scene holds a jammer switched on brings back nothing.
//! - **Ground stations** (installations placed by the scenario): a side whose stations are partly
//!   destroyed or out of action gets its satellite products `STATION_DELAY_S` later; with none
//!   left, it gets none at all. A side without stations in the scenario is not affected.
//!
//! Saved (format 31); checked with the space functions (every 10 s).

use super::space::{ecef, elevation, geodetic, site, Space, SpaceCache, MIN_ELEVATION};
use super::{Engine, UnitId};
use crate::rng::{uniform, Stream};
use crate::time::Tick;
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Flight of the anti-satellite missile to its target (s): about 5 min in the test of 15/11/2021
/// (launch from Plesetsk at about 02:45 UTC, Kosmos-1408 struck at about 02:50).
pub const ASAT_FLIGHT_S: f64 = 300.0;
/// Chance that an anti-satellite missile destroys its target (model asat-hit-v1, C).
pub const ASAT_PK: f64 = 0.8;
/// Ground radius protected by a dazzling laser (m): one Peresvet complex covers an area of about
/// 180 km in diameter (GlobalSecurity).
pub const LASER_RADIUS: f64 = 90_000.0;
/// Lowest altitude a dazzling laser engages (m): 200 to 1,100 km (GlobalSecurity).
pub const LASER_FLOOR: f64 = 200_000.0;
/// Extra delay of the products when part of a side's ground stations is lost (s).
pub const STATION_DELAY_S: f64 = 7200.0;

/// Rule of engagement "space weapons" of a side (decision 15 of lot P11).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SpaceRoe {
    #[default]
    Forbidden,
    Reversible,
    All,
}

impl SpaceRoe {
    pub fn from_u8(x: u8) -> Option<SpaceRoe> { [SpaceRoe::Forbidden, SpaceRoe::Reversible, SpaceRoe::All].get(x as usize).copied() }
    pub fn key(self) -> &'static str { match self { SpaceRoe::Forbidden => "forbidden", SpaceRoe::Reversible => "reversible", SpaceRoe::All => "all" } }
    pub fn parse(s: &str) -> Option<SpaceRoe> {
        match s { "interdites" | "forbidden" => Some(SpaceRoe::Forbidden), "reversibles" | "réversibles" | "reversible" => Some(SpaceRoe::Reversible), "tout" | "all" => Some(SpaceRoe::All), _ => None }
    }
}

/// An anti-satellite launcher: ceiling (m) and missiles left.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AsatLauncher { pub ceiling: f64, pub rounds: u8 }

/// A dazzling laser: highest altitude it engages (m), switched on.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Laser { pub ceiling: f64, pub on: bool }

/// Where an anti-satellite order stands.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum AsatState {
    /// Waiting for the next pass in reach (or for the rule of engagement).
    Waiting,
    /// Missile in flight, interception at this Unix time.
    Flying { hit_at: f64 },
    Hit,
    Missed,
    Cancelled,
    /// The launcher is lost or empty, or the satellite already destroyed.
    Void,
}

/// An order to fire at a satellite.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AsatOrder { pub id: u32, pub side: u8, pub unit: UnitId, pub sat: u32, pub made: f64, pub state: AsatState }

/// What happened, for the journal (and the arbiter).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CsKind { Fired, Destroyed, Missed, Dazzled, Jammed }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CsEvent {
    pub tick: Tick,
    pub kind: CsKind,
    pub sat: u32,
    /// Side and unit of the shooter (laser, jammer, missile).
    pub side: u8,
    pub unit: UnitId,
}

/// Saved counter-space state.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Resource)]
pub struct CounterSpace {
    pub roe: BTreeMap<u8, SpaceRoe>,
    pub asats: BTreeMap<UnitId, AsatLauncher>,
    pub lasers: BTreeMap<UnitId, Laser>,
    /// Ground stations and their side.
    pub stations: BTreeMap<UnitId, u8>,
    pub orders: Vec<AsatOrder>,
    pub next_order: u32,
    /// Satellites destroyed (indices in `Space::sats`).
    pub destroyed: BTreeSet<u32>,
    /// The last 200 events.
    pub events: Vec<CsEvent>,
}

impl CounterSpace {
    pub fn is_empty(&self) -> bool {
        self.roe.is_empty() && self.asats.is_empty() && self.lasers.is_empty() && self.stations.is_empty() && self.orders.is_empty() && self.events.is_empty()
    }
    pub fn roe_of(&self, side: u8) -> SpaceRoe { self.roe.get(&side).copied().unwrap_or_default() }
}

impl Engine {
    pub fn counter_space(&self) -> &CounterSpace { self.world.resource::<CounterSpace>() }
    pub fn fit_asat(&mut self, unit: UnitId, ceiling: f64) { self.world.resource_mut::<CounterSpace>().asats.insert(unit, AsatLauncher { ceiling, rounds: 1 }); }
    /// Lot M30a (point 27.17): fitted switched off, like the jammers (the "Jamming" button or the
    /// scenario switch it on; it was on from the start).
    pub fn fit_laser(&mut self, unit: UnitId, ceiling: f64) { self.world.resource_mut::<CounterSpace>().lasers.insert(unit, Laser { ceiling, on: false }); }
    pub fn add_ground_station(&mut self, unit: UnitId, side: u8) { self.world.resource_mut::<CounterSpace>().stations.insert(unit, side); }
    /// Rule "space weapons" of a side (scenario or command `SetSpaceRoe`).
    pub fn set_space_roe(&mut self, side: u8, roe: SpaceRoe) { self.world.resource_mut::<CounterSpace>().roe.insert(side, roe); }
    pub fn space_roe(&self, side: u8) -> SpaceRoe { self.counter_space().roe_of(side) }

    /// Command `AsatTarget`: an own launcher with a missile left, a satellite of another side not
    /// yet destroyed; refused otherwise. The order waits for the rule of engagement "everything".
    pub(crate) fn asat_target(&mut self, unit: UnitId, sat: u32) -> bool {
        let Some(u) = self.unit(unit).filter(|u| u.alive) else { return false };
        let side = u.side;
        let ok_sat = self.world.resource::<Space>().sats.get(sat as usize).is_some_and(|s| s.side.is_some_and(|x| x != side) && s.known_to(Some(side)));
        let cs = self.world.resource::<CounterSpace>();
        if !ok_sat || cs.destroyed.contains(&sat) || !cs.asats.get(&unit).is_some_and(|a| a.rounds > 0) { return false; }
        if cs.orders.iter().any(|o| o.unit == unit && matches!(o.state, AsatState::Waiting | AsatState::Flying { .. })) { return false; }
        let made = self.now_unix();
        let mut cs = self.world.resource_mut::<CounterSpace>();
        cs.next_order += 1;
        let id = cs.next_order;
        cs.orders.push(AsatOrder { id, side, unit, sat, made, state: AsatState::Waiting });
        true
    }

    /// Command `AsatCancel`: an order still waiting.
    pub(crate) fn asat_cancel(&mut self, id: u32) -> bool {
        let mut cs = self.world.resource_mut::<CounterSpace>();
        match cs.orders.iter_mut().find(|o| o.id == id && o.state == AsatState::Waiting) { Some(o) => { o.state = AsatState::Cancelled; true } None => false }
    }

    fn cs_event(&mut self, kind: CsKind, sat: u32, side: u8, unit: UnitId) {
        let tick = self.tick();
        let mut cs = self.world.resource_mut::<CounterSpace>();
        cs.events.push(CsEvent { tick, kind, sat, side, unit });
        if cs.events.len() > 200 { let n = cs.events.len() - 200; cs.events.drain(..n); }
    }

    /// Whether a satellite is lost (destroyed by an anti-satellite missile).
    pub fn satellite_destroyed(&self, sat: u32) -> bool { self.world.resource::<CounterSpace>().destroyed.contains(&sat) }

    /// Every 10 s with the space functions: the anti-satellite orders.
    pub(crate) fn run_counterspace(&mut self) {
        let waiting: Vec<AsatOrder> = self.world.resource::<CounterSpace>().orders.iter().filter(|o| matches!(o.state, AsatState::Waiting | AsatState::Flying { .. })).copied().collect();
        if waiting.is_empty() { return; }
        let now = self.now_unix();
        for o in waiting {
            match o.state {
                AsatState::Waiting => {
                    let launcher = self.world.resource::<CounterSpace>().asats.get(&o.unit).copied();
                    let alive = self.unit(o.unit).filter(|u| u.alive).map(|u| (u.lat, u.lon));
                    let (Some(l), Some((lat, lon))) = (launcher, alive) else { self.set_order(o.id, AsatState::Void); continue };
                    if l.rounds == 0 || self.satellite_destroyed(o.sat) { self.set_order(o.id, AsatState::Void); continue; }
                    if self.space_roe(o.side) < SpaceRoe::All { continue; }
                    // In reach when the missile gets there: below the ceiling, above 10°.
                    let at = now + ASAT_FLIGHT_S;
                    let Some(p) = self.world.resource::<SpaceCache>().0.get(o.sat as usize).and_then(|r| ecef(r, at)) else { continue };
                    if geodetic(p).alt > l.ceiling || elevation(site(lat, lon), lat, lon, Some(p)) < MIN_ELEVATION { continue; }
                    if let Some(a) = self.world.resource_mut::<CounterSpace>().asats.get_mut(&o.unit) { a.rounds -= 1; }
                    self.set_order(o.id, AsatState::Flying { hit_at: at });
                    self.cs_event(CsKind::Fired, o.sat, o.side, o.unit);
                }
                AsatState::Flying { hit_at } if now >= hit_at => {
                    let hit = uniform(self.seed(), Stream::Space, 0xa5a7, u64::from(o.id), 0) < ASAT_PK && !self.satellite_destroyed(o.sat);
                    if hit {
                        self.set_order(o.id, AsatState::Hit);
                        self.destroy_satellite(o.sat);
                        self.cs_event(CsKind::Destroyed, o.sat, o.side, o.unit);
                    } else {
                        self.set_order(o.id, AsatState::Missed);
                        self.cs_event(CsKind::Missed, o.sat, o.side, o.unit);
                    }
                }
                _ => {}
            }
        }
    }

    fn set_order(&mut self, id: u32, state: AsatState) {
        if let Some(o) = self.world.resource_mut::<CounterSpace>().orders.iter_mut().find(|o| o.id == id) { o.state = state; }
    }

    /// A satellite destroyed: no more position (every function stops seeing it), no more passes.
    fn destroy_satellite(&mut self, sat: u32) {
        self.world.resource_mut::<CounterSpace>().destroyed.insert(sat);
        if let Some(r) = self.world.resource_mut::<SpaceCache>().0.get_mut(sat as usize) { r.lost = true; }
        let now = self.now_unix();
        let mut sp = self.world.resource_mut::<Space>();
        sp.passes.retain(|p| p.sat != sat || p.los < now);
        for p in sp.passes.iter_mut().filter(|p| p.sat == sat && p.open) { p.open = false; p.los = now; }
        // The navigation and communications coverage are computed again at the next minute.
        self.world.resource_mut::<super::gnss::GnssGrid>().minute = None;
    }

    /// After loading a save: the destroyed satellites stay lost.
    pub(crate) fn reapply_destroyed(&mut self) {
        let dead: Vec<u32> = self.world.resource::<CounterSpace>().destroyed.iter().copied().collect();
        let mut cache = self.world.resource_mut::<SpaceCache>();
        for s in dead { if let Some(r) = cache.0.get_mut(s as usize) { r.lost = true; } }
    }

    /// A shot of a side's imaging satellite over a scene (rad, radius m) at Unix time `t`:
    /// dazzled by a laser or jammed by a satellite jammer of another side, under its rule of
    /// engagement (lot P11.8). Records the event.
    #[allow(clippy::too_many_arguments)]
    pub fn shot_countered(&mut self, side: u8, sat: u32, optical: bool, lat: f64, lon: f64, radius: f64, t: f64) -> Option<CsKind> {
        let alt = self.world.resource::<SpaceCache>().0.get(sat as usize).and_then(|r| ecef(r, t)).map(|p| geodetic(p).alt)?;
        let mut hit: Option<(CsKind, u8, UnitId)> = None;
        if optical {
            let lasers: Vec<(UnitId, Laser)> = self.world.resource::<CounterSpace>().lasers.iter().filter(|(_, l)| l.on).map(|(k, l)| (*k, *l)).collect();
            for (id, l) in lasers {
                let Some(u) = self.unit(id).filter(|u| u.alive && u.side != side) else { continue };
                if self.space_roe(u.side) < SpaceRoe::Reversible || alt < LASER_FLOOR || alt > l.ceiling { continue; }
                if super::motion::distance(lat, lon, u.lat, u.lon) <= LASER_RADIUS { hit = Some((CsKind::Dazzled, u.side, id)); break; }
            }
        }
        if hit.is_none() {
            let jammers: Vec<(UnitId, f64)> = self.world.resource::<super::satcom::SatcomJam>().jammers.iter()
                .filter_map(|(k, js)| js.iter().filter(|j| j.on).map(|j| j.range).reduce(f64::max).map(|r| (*k, r))).collect();
            for (id, range) in jammers {
                let Some(u) = self.unit(id).filter(|u| u.alive && u.side != side) else { continue };
                if self.space_roe(u.side) < SpaceRoe::Reversible { continue; }
                if super::motion::distance(lat, lon, u.lat, u.lon) <= radius + range { hit = Some((CsKind::Jammed, u.side, id)); break; }
            }
        }
        let (kind, by, unit) = hit?;
        self.cs_event(kind, sat, by, unit);
        Some(kind)
    }

    /// Extra delay of a side's products for its ground stations (lot P11.8): `Some(0)` with all
    /// its stations working or none in the scenario, `Some(STATION_DELAY_S)` with some lost,
    /// `None` with all lost (no product).
    pub fn station_delay(&self, side: u8) -> Option<f64> {
        let cs = self.world.resource::<CounterSpace>();
        let st = self.world.resource::<super::damage::Structures>();
        let mine: Vec<UnitId> = cs.stations.iter().filter(|(_, s)| **s == side).map(|(k, _)| *k).collect();
        if mine.is_empty() { return Some(self.world.resource::<super::cyber::Cyber>().station_delay(side)); }
        let working = mine.iter().filter(|id| self.unit(**id).is_some_and(|u| u.alive) && !st.out.contains_key(id)).count();
        let cyber = self.world.resource::<super::cyber::Cyber>().station_delay(side);
        if working == 0 { None } else if working < mine.len() { Some(STATION_DELAY_S + cyber) } else { Some(cyber) }
    }
}
