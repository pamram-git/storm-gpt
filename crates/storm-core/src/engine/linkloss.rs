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
//!
//! **Fibre tether** (registry 27.7b): a drone steered over a fibre (`comms::OPERATOR_FIBER_FAMILY`)
//! cannot go further from the point it was put to work from than its fibre is long. A move order
//! beyond is cut short where its way meets that circle (`Engine::tether_goto`); ten times a
//! second, a drone about to cross the circle within the second is stopped and the stop is journaled
//! (`LinkEventKind::FiberLimit`, at most once a minute per drone). No state of its own: the
//! launch point is the one registered above.

use super::{motion, Command, Engine, Mission, Task, UnitId};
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

/// Registry 27.7b: least time (s) between two journal lines of a drone stopped at the end of its
/// fibre (its mission may keep sending it outwards).
pub const FIBER_LOG_COOLDOWN_S: f64 = 60.0;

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
    /// Registry 27.7b: at the end of its fibre, the drone stops.
    FiberLimit,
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

    /// Registry 27.7b: length (m) of the fibre of a registered drone steered over one (the longest
    /// of its fibre links); none for any other unit.
    pub fn fiber_length(&self, unit: UnitId) -> Option<f64> {
        if !self.world.resource::<LinkLoss>().drones.contains_key(&unit) { return None; }
        let c = self.world.resource::<super::comms::Comms>();
        c.fits.get(&unit)?.iter()
            .filter_map(|f| c.models.get(f.model as usize))
            .filter(|m| m.family == super::comms::OPERATOR_FIBER_FAMILY && m.range > 0.0)
            .map(|m| m.range)
            .fold(None, |a: Option<f64>, r| Some(a.map_or(r, |x| x.max(r))))
    }

    /// Registry 27.7b: distance (m) of a fibre drone from its launch point, and its fibre length.
    pub fn fiber_reach(&self, unit: UnitId) -> Option<(f64, f64)> {
        let len = self.fiber_length(unit)?;
        let o = self.world.resource::<LinkLoss>().drones.get(&unit)?.origin;
        let u = self.unit(unit)?;
        Some((motion::distance(o.0, o.1, u.lat, u.lon), len))
    }

    /// Registry 27.7b: a move order of a fibre drone that would take it beyond its fibre is cut
    /// short where its way meets the circle of the fibre length around its launch point (from
    /// outside the circle, the point of the circle towards the target). Any other order as it is.
    pub(crate) fn tether_goto(&self, c: Command) -> Command {
        let Command::Goto { unit, lat, lon, speed } = c else { return c };
        let Some(len) = self.fiber_length(unit) else { return c };
        let Some(u) = self.unit(unit) else { return c };
        let o = self.world.resource::<LinkLoss>().drones[&unit].origin;
        let (rt, bt) = motion::distance_bearing(o.0, o.1, lat, lon);
        if rt <= len { return c; }
        let (la, lo) = if motion::distance(o.0, o.1, u.lat, u.lon) >= len {
            motion::destination(o.0, o.1, bt, len)
        } else {
            // Inside the circle, the target outside: the crossing of the great circle from the
            // unit to the target, by bisection (one crossing only).
            let (d, b) = motion::distance_bearing(u.lat, u.lon, lat, lon);
            let (mut lo_s, mut hi_s) = (0.0_f64, 1.0_f64);
            for _ in 0..48 {
                let mid = 0.5 * (lo_s + hi_s);
                let (pa, po) = motion::destination(u.lat, u.lon, b, mid * d);
                if motion::distance(o.0, o.1, pa, po) <= len { lo_s = mid; } else { hi_s = mid; }
            }
            motion::destination(u.lat, u.lon, b, lo_s * d)
        };
        Command::Goto { unit, lat: la, lon: lo, speed }
    }

    /// Registry 27.7b, ten times a second (the step of the aircraft and kinematic units): a fibre
    /// drone that would cross its circle within the next second (the step of the ships and ground
    /// vehicles) stops (journaled at most once a minute).
    fn run_fiber_tether(&mut self, t: Tick) {
        let drones: Vec<(UnitId, (f64, f64))> = self.world.resource::<LinkLoss>().drones.iter().map(|(u, d)| (*u, d.origin)).collect();
        for (id, o) in drones {
            if self.world.resource::<LinkLoss>().is_lost(id) { continue; }
            let Some(len) = self.fiber_length(id) else { continue };
            let Some(u) = self.unit(id).filter(|x| x.alive) else { continue };
            // Idle, an aircraft orbits its point; any other unit goes straight on at its speed.
            if matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase) || (u.task == Task::Idle && matches!(u.motion, super::Motion::Air(_))) { continue; }
            // Where it would be in a second: towards its target for a move order, ahead otherwise.
            // Its speed in the coming second: that of its move order, its own for a kinematic unit
            // (which keeps it when idle), the commanded one too for the others.
            let v = match u.task {
                Task::Goto { speed, .. } => speed.min(u.max_speed).max(u.spd),
                _ if u.motion == super::Motion::Kinematic => u.spd,
                _ => u.spd.max(u.cmd_spd),
            }.max(0.0);
            if v <= 0.0 { continue; }
            let brg = match u.task {
                Task::Goto { lat, lon, .. } if motion::distance(u.lat, u.lon, lat, lon) > 0.0 => motion::distance_bearing(u.lat, u.lon, lat, lon).1,
                _ => u.hdg,
            };
            let (pa, po) = motion::destination(u.lat, u.lon, brg, v);
            let (r0, r1) = (motion::distance(o.0, o.1, u.lat, u.lon), motion::distance(o.0, o.1, pa, po));
            if r1 < len - 0.5 || r1 <= r0 { continue; }
            self.exec(t, Command::Stop { unit: id });
            let quiet = self.world.resource::<LinkLoss>().events.iter().rev()
                .any(|e| e.unit == id && e.kind == LinkEventKind::FiberLimit && (t.0 - e.tick.0) as f64 * TICK_S < FIBER_LOG_COOLDOWN_S);
            if !quiet { self.link_event(id, u.side, LinkEventKind::FiberLimit); }
        }
    }

    /// Once a second: the lost-link state of each registered drone; ten times a second, the fibre
    /// tether.
    pub(crate) fn run_link_loss(&mut self, t: Tick) {
        if t.0 % 10 != PHASE % 10 || self.world.resource::<LinkLoss>().drones.is_empty() { return; }
        if t.0 % 100 == PHASE { self.run_link_states(t); }
        self.run_fiber_tether(t);
    }

    fn run_link_states(&mut self, t: Tick) {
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
