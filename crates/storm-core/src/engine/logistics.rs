//! Resupply of the air bases by military transport aircraft (lot P10.98, decisions of P of
//! 23/11/2026): the cargo comes out of the stock of the base of departure (nothing is created),
//! a resupply mission flies its aircraft from one base to another, once or in rotations until it
//! is cancelled, and the AI resupplies its own bases.
//!
//! - **Loading**: on the ground at the base of departure, the aircraft takes the manifest of its
//!   mission, weapon by weapon, within that base's stock and within its published payload (each
//!   round weighing its launch mass; `UNKNOWN_MASS` when the base gives none).
//! - **Flight**: its home becomes the base of arrival, then it returns there: the flight, the
//!   landing, the closed runways and diversions are those of any aircraft going home.
//! - **Delivery**: on the ground at the base of arrival, the cargo joins its stock; the aircraft then
//!   goes home to the base of departure, and starts again in rotation.
//! - **Loss**: an aircraft shot down loses its cargo.
//! - **AI**: every 10 min, for each side commanded by the AI, a base whose stock of a weapon fell
//!   below half its initial count is resupplied, up to that initial count, from the base of the side
//!   that can spare most of it (its stock above half of its own initial count), by a transport
//!   aircraft of the side with no mission; one resupply under way to a base at a time.

use super::damage::{Airbases, BaseStock, BASE_RADIUS};
use super::missions::{Leg, MissionKind, MissionState, Plans};
use super::{Command, Engine, Motion, Task, Tick, Unit, UnitId};
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Mass of a round whose launch mass the base does not give (kg).
pub const UNKNOWN_MASS: f64 = 100.0;
/// The AI looks at its stocks this often (ticks: 10 min).
pub const AI_PERIOD: u64 = 60_000;

/// Logistics state and data (saved, format 19).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Logistics {
    /// Launch mass of each weapon type (kg).
    pub masses: BTreeMap<u32, f64>,
    /// Payload of each transport aircraft (kg).
    pub capacity: BTreeMap<UnitId, f64>,
    /// Air bases of the scenario: name, position (rad), side owning it (by the scenario).
    pub bases: Vec<(String, f64, f64)>,
    /// Stock each base started with, by base name (the AI's reference).
    pub initial: BTreeMap<String, BTreeMap<u32, u32>>,
    /// What each resupply mission carries per rotation: (weapon, rounds).
    pub manifests: BTreeMap<u32, Vec<(u32, u32)>>,
    /// Rounds aboard each transport aircraft.
    pub freight: BTreeMap<UnitId, BTreeMap<u32, u32>>,
    /// Deliveries and losses, for the log: (tick, unit, base name, rounds, delivered (else lost or loaded)).
    pub journal: Vec<Shipment>,
}

/// One line of the logistics log (registry 26.51: munitions and fuel are counted apart).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shipment {
    pub tick: Tick, pub unit: UnitId, pub base: String,
    /// Munitions (number of rounds) of the load. Before format 56 this field also added the
    /// kilograms of fuel of a mixed load; a line read from such a save keeps that sum here
    /// (nothing says how to split it, the munitions get it) and `fuel_kg` is 0.
    pub rounds: u32,
    /// Fuel of the load (kg, SI). Not part of the image of `Logistics` (which keeps the layout of
    /// formats 19 to 55): saved in the trailing `ShipmentFuel` of the snapshot (format 56).
    #[serde(skip)]
    pub fuel_kg: u32,
    pub what: ShipmentKind,
}

/// Fuel of each line of the journal, in journal order (format 56, registry 26.51): the trailing
/// part of the snapshot that carries `Shipment::fuel_kg`. Read as empty for formats 38 to 55.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ShipmentFuel(pub Vec<u32>);

impl ShipmentFuel {
    /// The fuel column of a journal; empty when no line carries fuel (the usual save).
    pub fn of(l: &Logistics) -> Self { if l.journal.iter().any(|s| s.fuel_kg > 0) { Self(l.journal.iter().map(|s| s.fuel_kg).collect()) } else { Self::default() } }
    /// Put the fuel back into the journal (nothing to do when the column is empty).
    pub fn apply(&self, l: &mut Logistics) {
        if self.0.len() == l.journal.len() { for (s, k) in l.journal.iter_mut().zip(&self.0) { s.fuel_kg = *k; } }
    }
}

/// Munitions (rounds) and fuel (kg) of a load, apart.
fn split(cargo: &BTreeMap<u32, u32>) -> (u32, u32) {
    let fuel = cargo.get(&super::damage::FUEL_ITEM).copied().unwrap_or(0);
    (cargo.iter().filter(|(w, _)| **w != super::damage::FUEL_ITEM).map(|(_, n)| *n).sum(), fuel)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShipmentKind { Loaded, Delivered, Lost }

impl Logistics {
    /// Whether nothing moves (the fingerprint skips it then).
    pub fn quiet(&self) -> bool { self.manifests.is_empty() && self.freight.is_empty() && self.journal.is_empty() }
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool { super::motion::distance(a.0, a.1, b.0, b.1) <= BASE_RADIUS }

impl Engine {
    /// Launch mass of a weapon type (kg), for loading cargo.
    pub fn set_weapon_mass(&mut self, weapon: u32, kg: f64) { if kg > 0.0 { self.world.resource_mut::<Logistics>().masses.insert(weapon, kg); } }
    /// Payload of a transport aircraft (kg).
    pub fn set_cargo_capacity(&mut self, unit: UnitId, kg: f64) { if kg > 0.0 { self.world.resource_mut::<Logistics>().capacity.insert(unit, kg); } }
    /// An air base of the scenario (name, position in rad), whether it holds a stock or not.
    pub fn add_air_base(&mut self, name: &str, lat: f64, lon: f64) {
        let mut l = self.world.resource_mut::<Logistics>();
        l.bases.retain(|b| b.0 != name);
        l.bases.push((name.into(), lat, lon));
    }
    pub fn logistics(&self) -> &Logistics { self.world.resource::<Logistics>() }

    /// Define a resupply mission from base `from` to base `to` (names), carrying `items` per
    /// rotation; `repeat`: rotations until cancelled. Returns the mission number.
    pub fn define_resupply(&mut self, side: u8, name: &str, from: &str, to: &str, items: Vec<(u32, u32)>, repeat: bool) -> Result<u32, String> {
        let id = self.next_mission_id(side);
        self.define_resupply_as(id, side, name, from, to, items, repeat)
    }

    /// Same, with the mission number chosen (orders of the player, `Command::DefineResupply`).
    #[allow(clippy::too_many_arguments)]
    pub fn define_resupply_as(&mut self, id: u32, side: u8, name: &str, from: &str, to: &str, items: Vec<(u32, u32)>, repeat: bool) -> Result<u32, String> {
        let find = |n: &str| self.logistics().bases.iter().find(|b| b.0 == n).map(|b| (b.1, b.2)).ok_or_else(|| format!("no air base named {n:?}"));
        let (a, b) = (find(from)?, find(to)?);
        if near(a, b) { return Err("the two bases are the same".into()); }
        if items.iter().all(|(_, n)| *n == 0) { return Err("empty manifest".into()); }
        self.define_mission(id, side, name, MissionKind::Resupply { from: a, to: b, repeat })?;
        self.world.resource_mut::<Logistics>().manifests.insert(id, items.into_iter().filter(|(_, n)| *n > 0).collect());
        Ok(id)
    }

    /// Name of the base at a position (the stock's, else the scenario's), "?" when unknown.
    fn base_name(&self, p: (f64, f64)) -> String {
        if let Some(s) = self.world.resource::<Airbases>().stocks.iter().find(|s| near((s.lat, s.lon), p) && !s.is_default()) { return s.name.clone(); }
        self.logistics().bases.iter().find(|b| near((b.1, b.2), p)).map_or("?".into(), |b| b.0.clone())
    }

    /// Take the manifest out of the stock at `at` into the aircraft, within its payload.
    fn load(&mut self, mission: u32, unit: UnitId, at: (f64, f64), t: Tick) {
        let manifest = self.logistics().manifests.get(&mission).cloned().unwrap_or_default();
        let (masses, cap) = { let l = self.logistics(); (l.masses.clone(), l.capacity.get(&unit).copied().unwrap_or(0.0)) };
        let mut left = cap;
        let mut aboard: BTreeMap<u32, u32> = BTreeMap::new();
        {
            let mut ab = self.world.resource_mut::<Airbases>();
            let Some(stock) = ab.stocks.iter_mut().find(|s| near((s.lat, s.lon), at)) else { return };
            for (w, want) in manifest {
                // Registry 26.42: fuel is carried by the kg.
                let m = masses.get(&w).copied().unwrap_or(if w == super::damage::FUEL_ITEM { 1.0 } else { UNKNOWN_MASS });
                let have = stock.items.get(&w).copied().unwrap_or(0);
                let k = want.min(have).min((left / m).floor().max(0.0) as u32);
                if k == 0 { continue; }
                left -= f64::from(k) * m;
                *stock.items.entry(w).or_insert(0) -= k;
                *aboard.entry(w).or_insert(0) += k;
            }
        }
        let (n, fuel) = split(&aboard);
        let base = self.base_name(at);
        let mut l = self.world.resource_mut::<Logistics>();
        if n > 0 { l.freight.insert(unit, aboard); }
        l.journal.push(Shipment { tick: t, unit, base, rounds: n, fuel_kg: fuel, what: ShipmentKind::Loaded });
    }

    /// Put the aircraft's cargo into the stock at `at` (a base without a stock gets one).
    fn unload(&mut self, unit: UnitId, at: (f64, f64), t: Tick) {
        let Some(cargo) = self.world.resource_mut::<Logistics>().freight.remove(&unit) else { return };
        let base = self.base_name(at);
        let (n, fuel) = split(&cargo);
        {
            let mut ab = self.world.resource_mut::<Airbases>();
            let i = match ab.stocks.iter().position(|s| near((s.lat, s.lon), at)) {
                Some(i) => i,
                None => { ab.stocks.push(BaseStock { name: base.clone(), lat: at.0, lon: at.1, items: BTreeMap::new(), depots_lost: Default::default() }); ab.stocks.len() - 1 }
            };
            for (w, k) in cargo { *ab.stocks[i].items.entry(w).or_insert(0) += k; }
        }
        self.world.resource_mut::<Logistics>().journal.push(Shipment { tick: t, unit, base, rounds: n, fuel_kg: fuel, what: ShipmentKind::Delivered });
    }

    fn set_home(&mut self, unit: UnitId, p: (f64, f64)) {
        if let Some(&e) = self.index.get(&unit) && let Some(mut u) = self.world.get_mut::<Unit>(e) && let Some(h) = u.home { u.home = Some((p.0, p.1, h.2)); }
    }

    /// One aircraft of a resupply mission, once a second. `leg.wp`: 0 to the base of departure and
    /// load, 1 loaded (waiting to take off), 2 to the base of arrival, 3 unloaded (waiting to take
    /// off), 4 back to the base of departure.
    pub(crate) fn resupply_step(&mut self, mission: u32, kind: MissionKind, unit: UnitId, leg: &mut Leg, t: Tick, out: &mut Vec<Command>) {
        let MissionKind::Resupply { from, to, repeat } = kind else { return };
        let Some(u) = self.unit(unit) else { return };
        if !matches!(u.motion, Motion::Air(_)) || u.home.is_none() { leg.stage = 2; return; }
        let grounded = matches!(u.task, Task::Grounded { .. });
        let home = u.home.map(|h| (h.0, h.1)).unwrap_or((0.0, 0.0));
        let flying_home = u.task == Task::ReturnToBase;
        let rtb = |out: &mut Vec<Command>| out.push(Command::ReturnToBase { unit });
        match leg.wp {
            0 => {
                if !near(home, from) { self.set_home(unit, from); if !grounded { rtb(out); } }
                else if grounded { self.load(mission, unit, from, t); leg.wp = 1; }
                else if !flying_home { rtb(out); }
            }
            1 => if !grounded { self.set_home(unit, to); rtb(out); leg.wp = 2; },
            2 => {
                if grounded && near(home, to) { self.unload(unit, to, t); leg.wp = 3; }
                else if !grounded && !flying_home { rtb(out); }
            }
            3 => if !grounded { self.set_home(unit, from); rtb(out); leg.wp = 4; },
            _ => {
                if grounded && near(home, from) { if repeat { leg.wp = 0; } else { leg.stage = 2; } }
                else if !grounded && !flying_home { rtb(out); }
            }
        }
    }

    /// Cargo of the aircraft lost since the last second goes with them.
    pub(crate) fn freight_losses(&mut self, t: Tick) {
        let dead: Vec<UnitId> = self.logistics().freight.keys().copied().filter(|id| self.unit(*id).is_none_or(|u| !u.alive)).collect();
        for id in dead {
            let (n, fuel) = self.world.resource_mut::<Logistics>().freight.remove(&id).map_or((0, 0), |c| split(&c));
            self.world.resource_mut::<Logistics>().journal.push(Shipment { tick: t, unit: id, base: String::new(), rounds: n, fuel_kg: fuel, what: ShipmentKind::Lost });
        }
    }

    /// The AI resupplies its bases (every `AI_PERIOD`): see the module notes.
    pub(crate) fn ai_resupply(&mut self, t: Tick, sides: &[u8]) {
        if t.0 % AI_PERIOD != 80 || self.logistics().capacity.is_empty() { return; }
        let units = self.units();
        let stocks = self.world.resource::<Airbases>().stocks.clone();
        let initial = self.logistics().initial.clone();
        // Side of a base: the side of the aircraft based there (the first found).
        let side_of = |s: &BaseStock| units.iter().find(|u| u.alive && matches!(u.motion, Motion::Air(_)) && u.home.is_some_and(|h| near((h.0, h.1), (s.lat, s.lon)))).map(|u| u.side);
        for &side in sides {
            let busy: Vec<u32> = self.world.resource::<Plans>().missions.values()
                .filter(|m| m.side == side && m.state == MissionState::Active && matches!(m.kind, MissionKind::Resupply { .. })).map(|m| m.id).collect();
            for need in stocks.iter().filter(|s| side_of(s) == Some(side)) {
                let to = (need.lat, need.lon);
                // One resupply under way to a base at a time.
                if busy.iter().any(|id| self.missions().get(id).is_some_and(|m| matches!(m.kind, MissionKind::Resupply { to: b, .. } if near(b, to)))) { continue; }
                let Some(init) = initial.get(&need.name) else { continue };
                let Some((&w, want)) = init.iter().filter_map(|(w, &n0)| { let n = need.items.get(w).copied().unwrap_or(0); (2 * n < n0).then_some((w, n0 - n)) }).next() else { continue };
                // What a base can spare: its stock above half of its own initial count.
                let spare = |s: &BaseStock| s.items.get(&w).copied().unwrap_or(0).saturating_sub(initial.get(&s.name).and_then(|i| i.get(&w)).copied().unwrap_or(0) / 2);
                // Registry 27.4: a stock the engine opened for a base without one is not a source.
                let src = stocks.iter().filter(|s| side_of(s) == Some(side) && !s.is_default() && !near((s.lat, s.lon), to) && spare(s) > 0).max_by_key(|s| (spare(s), std::cmp::Reverse(s.name.clone())));
                let Some(src) = src else { continue };
                let want = want.min(spare(src));
                let assigned = self.world.resource::<Plans>().assigned.clone();
                let cap = self.logistics().capacity.clone();
                let Some(plane) = units.iter().filter(|u| u.alive && u.side == side && cap.contains_key(&u.id) && !assigned.contains_key(&u.id)).map(|u| u.id).next() else { continue };
                let name = format!("LOG-{}", self.next_mission_id(side) & 0xff_ffff);
                let Ok(id) = self.define_resupply(side, &name, &src.name, &need.name, vec![(w, want)], false) else { continue };
                self.assign(plane, Some(id));
                let text = format!("@ai.resupply|{}|{}|{}", need.name, src.name, want);
                self.world.resource_mut::<super::ai::AiData>().log.push(super::ai::Decision { tick: t, side, level: super::ai::Level::Operational, text });
            }
        }
    }
}
