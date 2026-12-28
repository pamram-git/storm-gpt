//! Declarative scenario events (requirement F-132): trigger, conditions, actions, with no
//! programming language.
//!
//! An event has one trigger and optional extra conditions, all of the same kinds; it fires once,
//! the first second at which the trigger and every condition hold:
//! - **time**: a time of the scenario reached;
//! - **units lost**: at least `count` of the listed units lost (all of them by default);
//! - **side losses**: a side has lost at least `count` units (of some domains, or all);
//! - **zone entered**: at least `count` living units of a side (of some domains, or all) inside a
//!   circle or a polygon;
//! - **objective decided**: an objective achieved, failed, or either, as the referee judges it
//!   while the scenario runs (`Engine::objective_decided_now`, decision of P of 08/12/2026): a
//!   "tenir" or "interdire" objective is achieved once held for `missions::HOLD_S` (one hour)
//!   without a break, as for the missions attached to it; the others on the moment.
//!
//! Its actions, in this order: a message to the player (English and French), missions cancelled,
//! missions activated (held waiting from the start until then), reinforcements brought into the
//! world (units held out of it from the start, with the orders the scenario gave them), the rules
//! of engagement of a side changed, the end of the scenario.
//!
//! Evaluated once a simulated second (phase `PHASE`), events in the order of the scenario file,
//! from the truth only: deterministic. Every firing is journaled (`ScenarioEvents::log`). The
//! state is saved (format 54). The fingerprint takes it in only once a scenario has events, so
//! the fingerprints of scenarios without events are those of before.

use super::missions::{MissionState, Status, Zone};
use super::{Command, Engine, Unit, UnitId};
use crate::time::Tick;
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};

/// Phase of the second at which the events are evaluated (ticks within the second): after the
/// missions, the ends (85) and the reflexes of the step.
pub const PHASE: u64 = 95;

/// How an objective must be decided to fire an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decided { Achieved, Failed, Either }

/// A trigger or a condition of an event.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Cond {
    /// The time of the scenario has reached this tick.
    Time { at: Tick },
    /// At least `count` of these units are lost (a unit held in reserve is not lost).
    UnitsLost { units: Vec<UnitId>, count: u32 },
    /// The side has lost at least `count` units of these domains (bits of `sense::AIR`…, 0: all).
    SideLosses { side: u8, count: u32, domains: u8 },
    /// At least `count` living units of the side, of these domains (0: all), are inside the zone
    /// (and inside its polygon when it has one; radians).
    InZone { side: u8, zone: Zone, polygon: Option<Vec<(f64, f64)>>, domains: u8, count: u32 },
    /// The objective (its id) is decided as asked.
    Objective { id: u32, on: Decided },
}

/// How an event ends the scenario: the winner, or a draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventEnd { Winner(u8), Draw }

/// What an event does, in this order.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Actions {
    /// Message to the player: English, French (empty: none).
    pub message_en: String,
    pub message_fr: String,
    /// Missions cancelled (ids).
    pub cancel: Vec<u32>,
    /// Missions activated (ids): held waiting from the start, they start.
    pub activate: Vec<u32>,
    /// Units held out of the world from the start, brought in.
    pub reinforce: Vec<UnitId>,
    /// Rules of engagement of a side (the units of that side lose their own rules).
    pub roe: Option<(u8, super::weapons::RoeLevel)>,
    pub end: Option<EventEnd>,
}

/// A scenario event: its name, trigger, conditions, actions, and when it fired.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub name: String,
    pub trigger: Cond,
    pub conditions: Vec<Cond>,
    pub actions: Actions,
    pub fired: Option<Tick>,
}

/// A firing, for the journal: when, and which event (its index).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fired { pub tick: Tick, pub event: u32 }

/// A unit held out of the world until an event brings it in, with the orders the scenario gave
/// it (keyed as they were queued).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Held { pub unit: Unit, pub orders: Vec<((Tick, u64), Command)> }

/// Saved state of the scenario events (format 54).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Resource)]
pub struct ScenarioEvents {
    pub events: Vec<Event>,
    pub reserve: Vec<Held>,
    /// Journal of the firings, oldest first.
    pub log: Vec<Fired>,
}

impl ScenarioEvents {
    pub fn is_empty(&self) -> bool { self.events.is_empty() && self.reserve.is_empty() && self.log.is_empty() }
}

impl Engine {
    /// A scenario event (scenario loader), evaluated after those added before it.
    pub fn add_event(&mut self, ev: Event) { self.world.resource_mut::<ScenarioEvents>().events.push(ev); }

    /// The scenario events, their reserve and their journal.
    pub fn scenario_events(&self) -> &ScenarioEvents { self.world.resource::<ScenarioEvents>() }

    /// Holds a mission waiting until an event activates it (scenario loader, before its units
    /// join it: they are then held, aircraft on the ground at their base).
    pub fn hold_mission(&mut self, id: u32) -> Result<(), String> {
        let mut p = self.world.resource_mut::<super::missions::Plans>();
        let m = p.missions.get_mut(&id).ok_or_else(|| format!("no mission {id}"))?;
        match m.state {
            MissionState::Active | MissionState::Waiting => { m.state = MissionState::Waiting; m.started = None; Ok(()) }
            _ => Err(format!("mission {} has ended", m.name)),
        }
    }

    /// Holds a unit out of the world until an event brings it in (scenario loader, after every
    /// unit and order is set): it neither moves, nor sees, nor is seen; the orders queued for it
    /// wait with it.
    ///
    /// Registry 55.6 (TA-10): a carrier is held with the units aboard it (and theirs), which stay
    /// aboard, out of the world with it, and come in with it; it counted as lost with them at the
    /// start. A unit already held (the passenger of a carrier held before it) is left as it is.
    pub fn hold_for_event(&mut self, id: UnitId) -> Result<(), String> {
        if self.held(id) { return Ok(()); }
        let Some(u) = self.unit(id) else { return Err(format!("unit {} unknown", id.0)) };
        let aboard: Vec<UnitId> = self.carried().passengers_of(id).map(|s| s.iter().copied().collect()).unwrap_or_default();
        for p in aboard { self.hold_for_event(p)?; }
        let orders: Vec<((Tick, u64), Command)> = {
            let mut o = self.world.resource_mut::<super::Orders>();
            let keys: Vec<(Tick, u64)> = o.pending.iter().filter(|(_, c)| c.unit() == id).map(|(k, _)| *k).collect();
            keys.into_iter().map(|k| (k, o.pending.remove(&k).expect("key just read"))).collect()
        };
        let e = self.index.remove(&id).expect("indexed");
        self.world.despawn(e);
        self.world.resource_mut::<ScenarioEvents>().reserve.push(Held { unit: u, orders });
        Ok(())
    }

    /// Whether a unit is held out of the world until an event brings it in.
    pub fn held(&self, id: UnitId) -> bool { self.world.resource::<ScenarioEvents>().reserve.iter().any(|h| h.unit.id == id) }

    /// Bring a held unit into the world with its orders (none before the next tick), then the
    /// held units aboard it (registry 55.6), aboard again.
    fn bring_in(&mut self, id: UnitId, t: Tick) {
        let held = {
            let mut s = self.world.resource_mut::<ScenarioEvents>();
            s.reserve.iter().position(|h| h.unit.id == id).map(|k| s.reserve.remove(k))
        };
        let Some(h) = held else { return };
        self.insert(h.unit);
        if self.is_carried(id) && let Some(&e) = self.index.get(&id) { self.world.entity_mut(e).insert(super::transport::Aboard); }
        {
            let mut o = self.world.resource_mut::<super::Orders>();
            for ((at, seq), c) in h.orders { o.pending.insert((Tick(at.0.max(t.0 + 1)), seq), c); }
        }
        let aboard: Vec<UnitId> = self.carried().passengers_of(id).map(|s| s.iter().copied().collect()).unwrap_or_default();
        for p in aboard { self.bring_in(p, t); }
    }

    fn cond_holds(&self, c: &Cond, t: Tick) -> bool {
        match c {
            Cond::Time { at } => t >= *at,
            Cond::UnitsLost { units, count } => {
                let lost = units.iter().filter(|id| self.unit(**id).is_some_and(|u| !u.alive)).count() as u32;
                lost >= (*count).max(1)
            }
            Cond::SideLosses { side, count, domains } => {
                let lost = self.units().iter().filter(|u| u.side == *side && !u.alive && (*domains == 0 || super::sense::domain_of(u) & domains != 0)).count() as u32;
                lost >= (*count).max(1)
            }
            Cond::InZone { side, zone, polygon, domains, count } => {
                let inside = self.units().iter().filter(|u| u.side == *side && u.alive && (*domains == 0 || super::sense::domain_of(u) & domains != 0)
                    && self.in_zone(polygon.as_ref(), zone, u.lat, u.lon)).count() as u32;
                inside >= (*count).max(1)
            }
            Cond::Objective { id, on } => {
                let Some(o) = self.objectives().iter().find(|o| o.id == *id) else { return false };
                match (self.objective_decided_now(o), on) {
                    (Status::Pending, _) => false,
                    (_, Decided::Either) => true,
                    (s, Decided::Achieved) => s == Status::Achieved,
                    (s, Decided::Failed) => s == Status::Failed,
                }
            }
        }
    }

    /// Once a second: the events whose trigger and conditions hold fire, in file order, each once.
    pub(crate) fn run_declared_events(&mut self, t: Tick) {
        if t.0 % 100 != PHASE || self.world.resource::<ScenarioEvents>().events.iter().all(|e| e.fired.is_some()) { return; }
        let n = self.world.resource::<ScenarioEvents>().events.len();
        for i in 0..n {
            // Read again each time: an event fired before may make the next one hold.
            let due = {
                let ev = &self.world.resource::<ScenarioEvents>().events[i];
                ev.fired.is_none() && self.cond_holds(&ev.trigger, t) && ev.conditions.iter().all(|c| self.cond_holds(c, t))
            };
            if due { self.fire_event(i, t); }
        }
    }

    fn fire_event(&mut self, i: usize, t: Tick) {
        let a = {
            let mut s = self.world.resource_mut::<ScenarioEvents>();
            s.events[i].fired = Some(t);
            s.log.push(Fired { tick: t, event: i as u32 });
            s.events[i].actions.clone()
        };
        for id in &a.cancel { self.cancel_mission(*id); }
        for id in &a.activate {
            let waiting = self.missions().get(id).is_some_and(|m| m.state == MissionState::Waiting);
            if waiting { self.start_mission(*id, t, None); }
        }
        for id in &a.reinforce {
            // Registry 55.6: a unit aboard a carrier still held comes in with it.
            if self.carrier_of(*id).is_some_and(|c| self.held(c)) { continue; }
            self.bring_in(*id, t);
        }
        if let Some((side, level)) = a.roe {
            let units: Vec<UnitId> = self.units().iter().filter(|u| u.side == side).map(|u| u.id).collect();
            let mut r = self.world.resource_mut::<super::weapons::Roe>();
            r.sides.insert(side, level);
            for id in units { r.units.remove(&id); }
        }
        if let Some(end) = a.end && self.ended().is_none() {
            let winner = match end { EventEnd::Winner(s) => Some(s), EventEnd::Draw => None };
            self.force_end(t, super::ends::EndReason::Event { winner });
        }
    }
}
