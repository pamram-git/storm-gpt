//! Lost operator link of a remotely piloted unit (registry 27.7a).
//!
//! A drone steered by its operator over a radio, FPV radio or fibre link (`comms::is_operator`)
//! is registered by the scenario (`Engine::set_link_drone`), unless its class searches on its own
//! (the scenario keeps those out). Once a second, after the networks, each registered drone is
//! looked at:
//! - **link lost** (its side is networked and the drone is outside its network): it holds where
//!   it is, orbiting its last point (a fixed-wing aircraft circles at loiter speed, a multirotor
//!   hovers, a boat stops), for `HOLD_S`. Its mission gives it no order meanwhile;
//! - **still no link after `HOLD_S`**: it returns to its base, or without one to the point it was
//!   put to work from (its position when registered);
//! - **link back** while it holds or returns: it takes up its last order again (task, standing
//!   mission and speed as they were when the link was lost);
//! - back home without a link, it waits for the link and resumes nothing.
//!
//! A drone on the ground or already going home when the link drops is left alone. The drones
//! steered by satellite follow their own rule (`satcom`). The state is saved (format 53).

use super::{Command, Engine, Mission, Task, UnitId};
use crate::time::{Tick, TICK_S};
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Time a drone holds its position without an operator link before it returns (s): 5 minutes,
/// hypothesis H (no published common figure; the lost-link procedures of the drones hold a few
/// minutes before their return).
pub const HOLD_S: f64 = 300.0;

/// Phase of the second at which the drones are looked at (ticks within the second).
const PHASE: u64 = 90;

/// A drone steered by its operator: where it was put to work from (rad).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LinkDrone { pub origin: (f64, f64) }

/// What a drone was doing when its link was lost (restored when it comes back).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LastOrder { pub task: Task, pub mission: Mission, pub cmd_spd: f64 }

/// Where a drone without a link stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkPhase {
    /// Holding its position, waiting for the link.
    Holding,
    /// Returning to its base or starting point.
    Returning,
    /// Back home, waiting for the link.
    Home,
}

/// A drone whose operator link is lost: since when, its phase and its last order.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lost { pub since: Tick, pub phase: LinkPhase, pub last: LastOrder }

/// What happened to an operator link (journal of the application).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkEventKind {
    /// Link lost: the drone holds its position.
    Lost,
    /// No link for `HOLD_S`: the drone returns.
    Returning,
    /// Link back while holding or returning: the last order is taken up again.
    Resumed,
    /// Back home without a link.
    Home,
    /// Link back once home: nothing resumed.
    Restored,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LinkEvent { pub tick: Tick, pub unit: UnitId, pub side: u8, pub kind: LinkEventKind }

/// Saved state of the operator links (format 53).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Resource)]
pub struct LinkLoss {
    pub drones: BTreeMap<UnitId, LinkDrone>,
    pub lost: BTreeMap<UnitId, Lost>,
    /// Operator link events, the last 200.
    pub events: Vec<LinkEvent>,
}

impl LinkLoss {
    /// Whether the unit is without its operator link (holding, returning or home).
    pub fn is_lost(&self, unit: UnitId) -> bool { self.lost.contains_key(&unit) }
}

impl Engine {
    /// Registers a drone steered by its operator (registry 27.7a), at its present position.
    pub fn set_link_drone(&mut self, unit: UnitId) {
        let Some(u) = self.unit(unit) else { return };
        self.world.resource_mut::<LinkLoss>().drones.insert(unit, LinkDrone { origin: (u.lat, u.lon) });
    }

    /// Operator links of the drones.
    pub fn link_loss(&self) -> &LinkLoss { self.world.resource::<LinkLoss>() }

    /// Whether a unit's operator link is lost now: its side is networked and the unit is out of
    /// the side network, or is its root with the rest of the side out (last computation).
    pub fn operator_link_lost(&self, unit: UnitId) -> bool {
        let Some(u) = self.unit(unit) else { return false };
        let c = self.world.resource::<super::comms::Comms>();
        if c.computed.is_none() || !c.networked.contains(&u.side) { return false; }
        // Out of the network, or its root cut off from the rest of its side (a lone drone becomes
        // the root of a side whose other units are as alone as it is).
        c.nets.get(&u.side).is_some_and(|n| !n.reach.contains_key(&unit) || (n.root == Some(unit) && !n.isolated.is_empty()))
    }

    /// Once a second: the lost-link state of each registered drone.
    pub(crate) fn run_link_loss(&mut self, t: Tick) {
        if t.0 % 100 != PHASE || self.world.resource::<LinkLoss>().drones.is_empty() { return; }
        let drones: Vec<(UnitId, LinkDrone)> = self.world.resource::<LinkLoss>().drones.iter().map(|(u, d)| (*u, *d)).collect();
        for (id, d) in drones {
            let state = self.world.resource::<LinkLoss>().lost.get(&id).copied();
            let Some(u) = self.unit(id).filter(|x| x.alive) else {
                if state.is_some() { self.world.resource_mut::<LinkLoss>().lost.remove(&id); }
                continue;
            };
            let cut = self.operator_link_lost(id);
            match (cut, state) {
                (true, None) => {
                    // On the ground or already going home: left alone.
                    if matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase) { continue; }
                    let last = LastOrder { task: u.task, mission: u.mission, cmd_spd: u.cmd_spd };
                    self.world.resource_mut::<LinkLoss>().lost.insert(id, Lost { since: t, phase: LinkPhase::Holding, last });
                    self.set_link_order(id, Task::Idle, Mission::None, 0.0);
                    // A kinematic unit keeps its speed when idle: it is stopped here.
                    if u.motion == super::Motion::Kinematic && let Some(&e) = self.index.get(&id) && let Some(mut x) = self.world.get_mut::<super::Unit>(e) { x.spd = 0.0; }
                    self.link_event(id, u.side, LinkEventKind::Lost);
                }
                (true, Some(s)) => match s.phase {
                    LinkPhase::Holding if (t.0 - s.since.0) as f64 * TICK_S >= HOLD_S => {
                        if u.home.is_some() { self.exec(t, Command::ReturnToBase { unit: id }); }
                        else { self.exec(t, Command::Goto { unit: id, lat: d.origin.0, lon: d.origin.1, speed: u.max_speed }); }
                        if let Some(l) = self.world.resource_mut::<LinkLoss>().lost.get_mut(&id) { l.phase = LinkPhase::Returning; }
                        self.link_event(id, u.side, LinkEventKind::Returning);
                    }
                    LinkPhase::Returning if matches!(u.task, Task::Grounded { .. } | Task::Idle) => {
                        if let Some(l) = self.world.resource_mut::<LinkLoss>().lost.get_mut(&id) { l.phase = LinkPhase::Home; }
                        self.link_event(id, u.side, LinkEventKind::Home);
                    }
                    _ => {}
                },
                (false, Some(s)) => {
                    self.world.resource_mut::<LinkLoss>().lost.remove(&id);
                    if s.phase == LinkPhase::Home {
                        self.link_event(id, u.side, LinkEventKind::Restored);
                    } else {
                        self.set_link_order(id, s.last.task, s.last.mission, s.last.cmd_spd);
                        self.link_event(id, u.side, LinkEventKind::Resumed);
                    }
                }
                (false, None) => {}
            }
        }
    }

    /// Sets a unit's task, standing mission and commanded speed directly (outside the journal:
    /// the rule replays the same from the same state).
    fn set_link_order(&mut self, id: UnitId, task: Task, mission: Mission, cmd_spd: f64) {
        if let Some(&e) = self.index.get(&id) && let Some(mut x) = self.world.get_mut::<super::Unit>(e) {
            x.task = task;
            x.mission = mission;
            x.cmd_spd = cmd_spd;
        }
    }

    fn link_event(&mut self, unit: UnitId, side: u8, kind: LinkEventKind) {
        let tick = self.tick();
        let mut ll = self.world.resource_mut::<LinkLoss>();
        ll.events.push(LinkEvent { tick, unit, side, kind });
        if ll.events.len() > 200 { let n = ll.events.len() - 200; ll.events.drain(..n); }
    }
}
