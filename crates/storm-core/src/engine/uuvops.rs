//! Registry 24.29: unmanned underwater vehicles carried by a ship, put in the water and taken back
//! on board, on the model of the aircraft of a flight deck (`decks`).
//!
//! - **Aboard**: the vehicle stands on the ship's deck (or in its hangar): it moves with the ship,
//!   is neither seen nor heard (`Task::Grounded`, as an aircraft on a deck) and its battery is
//!   charged from the ship (`UUV_RECHARGE_S` from flat to full).
//! - **Launch** (`Command::LaunchUuv`, or any order sending it somewhere, as for an aircraft
//!   waiting on a deck): `UUV_LAUNCH_S` of work (vehicle checked, lifted out by the crane or the
//!   launch and recovery system, lowered and released), then it is in the water by the ship,
//!   on the surface, and flies its order (a transit given while it was aboard).
//! - **Recovery** (`Command::RecoverUuv`): the vehicle surfaces and comes back to the ship; once
//!   on the surface within `UUV_RECOVERY_RADIUS` of it, `UUV_RECOVERY_S` of work (the vehicle
//!   caught, hooked and lifted on board), then it is aboard again. A vehicle with a flat battery
//!   drifts on the surface (`motion::UUV_LEEWAY`): the ship has to come to it.
//! - **Conditions**: the work goes on only while the ship is no faster than `UUV_SHIP_MAX_SPEED`
//!   and the sea no higher than `UUV_SEA_MAX` (Douglas); otherwise it waits.
//! - **Ship lost**: the vehicles aboard or being handled are lost with it; those in the water go
//!   on without a carrier.
//!
//! Simulation hypotheses (H): every constant below; no admitted source gives a launch or recovery
//! time or a sea-state limit for a given vehicle and ship.

use super::{Mission, Motion, Task, Unit, UnitId};
use crate::time::Tick;
use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Time to put a vehicle in the water (s, H): 15 min for the checks before the dive, the lift
/// by the crane or the launch system and the release.
pub const UUV_LAUNCH_S: f64 = 900.0;
/// Time to take a vehicle back on board (s, H): 20 min, catching a vehicle afloat takes longer
/// than lowering it (a boat or a capture line, then the lift).
pub const UUV_RECOVERY_S: f64 = 1200.0;
/// Distance (m) from the ship within which a vehicle on the surface can be recovered (H): the
/// reach of the ship's boat or of its capture gear.
pub const UUV_RECOVERY_RADIUS: f64 = 500.0;
/// Highest speed of the ship (m/s) for launch and recovery (H): 5 kt, a ship slowed down for
/// the work over the side.
pub const UUV_SHIP_MAX_SPEED: f64 = 5.0 * 1852.0 / 3600.0;
/// Highest sea state (Douglas) for launch and recovery (H): 4, moderate sea, the limit usually
/// quoted for work over the side with a small boat or a crane.
pub const UUV_SEA_MAX: f64 = 4.0;
/// Time to charge a flat battery on board (s, H): 8 h.
pub const UUV_RECHARGE_S: f64 = 8.0 * 3600.0;
/// Depth (m) down to which a vehicle counts as on the surface for its recovery.
pub const UUV_SURFACE: f64 = 1.0;

/// Where a carried vehicle is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Berth {
    /// On board, waiting for an order.
    Aboard,
    /// Being put in the water until `done`.
    Launching { done: Tick },
    /// In the water.
    Out,
    /// Ordered back: on the way to the ship, on the surface.
    Homing,
    /// Being taken back on board until `done`.
    Recovering { done: Tick },
}

/// A vehicle's carrier and where the vehicle is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Carried { pub carrier: UnitId, pub berth: Berth }

/// Vehicles carried by ships (format 54, appended last).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UuvOps { pub carried: BTreeMap<UnitId, Carried> }

impl UuvOps {
    pub fn is_empty(&self) -> bool { self.carried.is_empty() }
    /// Whether the vehicle is on board or being handled (not in the water).
    pub fn aboard(&self, id: UnitId) -> bool { self.carried.get(&id).is_some_and(|c| matches!(c.berth, Berth::Aboard | Berth::Launching { .. } | Berth::Recovering { .. })) }
}

fn ticks(s: f64) -> u64 { (s / crate::time::TICK_S).round() as u64 }

impl super::Engine {
    pub fn uuv_ops(&self) -> &UuvOps { self.world.resource::<UuvOps>() }

    fn battery_uuv(&self, u: &Unit) -> bool { matches!(u.motion, Motion::Sea(i) if self.sea_model(i).is_some_and(|m| m.battery_only())) }

    /// Registry 24.29: put a vehicle (a ship-launched unmanned underwater vehicle, battery only)
    /// on board a surface ship of its side: it starts there, waiting for an order.
    pub fn embark_uuv(&mut self, uuv: UnitId, ship: UnitId) -> Result<(), String> {
        let s = self.unit(ship).ok_or_else(|| format!("no unit {}", ship.0))?;
        let u = self.unit(uuv).ok_or_else(|| format!("no unit {}", uuv.0))?;
        if !self.battery_uuv(&u) { return Err(format!("unit {} is not an unmanned underwater vehicle", uuv.0)); }
        let surface = match s.motion { Motion::Sea(i) => self.sea_model(i).is_some_and(|m| !m.submarine), Motion::Kinematic => true, _ => false };
        if !surface { return Err(format!("unit {} is not a surface ship", ship.0)); }
        if s.side != u.side { return Err(format!("unit {} is of another side", ship.0)); }
        let &e = self.index.get(&uuv).expect("indexed");
        { let mut w = self.world.get_mut::<Unit>(e).expect("indexed"); stow(&mut w, &s, super::decks::AWAITING); w.mission = Mission::None; }
        self.world.resource_mut::<UuvOps>().carried.insert(uuv, Carried { carrier: ship, berth: Berth::Aboard });
        Ok(())
    }

    /// `Command::LaunchUuv`: a vehicle on board is put in the water.
    pub(super) fn launch_uuv(&mut self, uuv: UnitId, t: Tick) -> bool {
        let Some(c) = self.world.resource::<UuvOps>().carried.get(&uuv).copied() else { return false };
        if c.berth != Berth::Aboard || !self.unit(uuv).is_some_and(|u| u.alive) { return false; }
        self.set_berth(uuv, c.carrier, Berth::Launching { done: Tick(t.0 + ticks(UUV_LAUNCH_S)) });
        true
    }

    /// `Command::RecoverUuv`: a vehicle in the water surfaces and comes back to its ship.
    pub(super) fn recover_uuv(&mut self, uuv: UnitId) -> bool {
        let Some(c) = self.world.resource::<UuvOps>().carried.get(&uuv).copied() else { return false };
        if !matches!(c.berth, Berth::Out | Berth::Homing) || !self.unit(c.carrier).is_some_and(|s| s.alive) { return false; }
        let Some(&e) = self.index.get(&uuv) else { return false };
        let Some(s) = self.unit(c.carrier) else { return false };
        {
            let mut w = self.world.get_mut::<Unit>(e).expect("indexed");
            if !w.alive { return false; }
            w.cmd_alt = 0.0;
            let speed = w.max_speed;
            w.task = Task::Goto { lat: s.lat, lon: s.lon, speed };
            w.cmd_spd = speed;
            w.mission = Mission::None;
        }
        self.drop_itinerary(uuv);
        self.set_berth(uuv, c.carrier, Berth::Homing);
        true
    }

    /// An order other than a recovery to a vehicle on its way back: it stays in the water.
    pub(super) fn uuv_ordered(&mut self, uuv: UnitId) {
        if self.world.resource::<UuvOps>().carried.get(&uuv).is_some_and(|c| c.berth == Berth::Homing) {
            self.world.resource_mut::<UuvOps>().carried.get_mut(&uuv).expect("checked").berth = Berth::Out;
        }
    }

    fn set_berth(&mut self, uuv: UnitId, carrier: UnitId, berth: Berth) {
        self.world.resource_mut::<UuvOps>().carried.insert(uuv, Carried { carrier, berth });
        if let Berth::Launching { done } | Berth::Recovering { done } = berth && let Some(&e) = self.index.get(&uuv) {
            let mut w = self.world.get_mut::<Unit>(e).expect("indexed");
            w.task = Task::Grounded { until: done };
        }
    }

    /// Launches and recoveries, once a second.
    pub(super) fn run_uuv_ops(&mut self, t: Tick) {
        if t.0 % 100 != 41 || self.world.resource::<UuvOps>().is_empty() { return; }
        let list: Vec<(UnitId, Carried)> = self.world.resource::<UuvOps>().carried.iter().map(|(k, v)| (*k, *v)).collect();
        for (id, c) in list {
            let Some(u) = self.unit(id) else { self.world.resource_mut::<UuvOps>().carried.remove(&id); continue };
            if !u.alive { self.world.resource_mut::<UuvOps>().carried.remove(&id); continue; }
            let ship = self.unit(c.carrier).filter(|s| s.alive);
            let held = matches!(c.berth, Berth::Aboard | Berth::Launching { .. } | Berth::Recovering { .. });
            let Some(s) = ship else {
                // Ship lost: the vehicles on board go down with it; those in the water go on alone.
                self.world.resource_mut::<UuvOps>().carried.remove(&id);
                if held && let Some(&e) = self.index.get(&id) {
                    { let mut w = self.world.get_mut::<Unit>(e).expect("indexed"); w.alive = false; w.spd = 0.0; w.task = Task::Idle; }
                    self.world.resource_mut::<super::weapons::EngageLog>().push(super::weapons::Event::Sunk { t, unit: id });
                }
                continue;
            };
            let workable = s.spd <= UUV_SHIP_MAX_SPEED + 1e-9
                && crate::naval::sea_state(self.world.resource::<super::WeatherData>().0.at(t, s.lat, s.lon).wind_speed, s.lat, s.lon) <= UUV_SEA_MAX;
            let e = self.index[&id];
            match c.berth {
                Berth::Aboard => {
                    // An order sending it somewhere (a transit kept for the launch, a mission, a
                    // patrol) sends it to the water, as an aircraft waiting on a deck.
                    let ordered = match u.task { Task::Grounded { until } => until != super::decks::AWAITING, _ => true };
                    let max = match u.motion { Motion::Sea(i) => self.sea_model(i).map_or(0.0, |m| m.battery_max), _ => 0.0 };
                    let done = Tick(t.0 + ticks(UUV_LAUNCH_S));
                    {
                        let mut w = self.world.get_mut::<Unit>(e).expect("indexed");
                        w.battery = (w.battery + max / UUV_RECHARGE_S).min(max);
                        stow(&mut w, &s, if ordered { done } else { super::decks::AWAITING });
                    }
                    if ordered { self.world.resource_mut::<UuvOps>().carried.insert(id, Carried { carrier: c.carrier, berth: Berth::Launching { done } }); }
                }
                Berth::Launching { done } => {
                    // The work stops while the ship is too fast or the sea too high.
                    let done = if workable { done } else { Tick(done.0.max(t.0) + 100) };
                    let out = t >= done;
                    {
                        let mut w = self.world.get_mut::<Unit>(e).expect("indexed");
                        if out {
                            (w.lat, w.lon, w.hdg, w.alt, w.spd, w.vs, w.cmd_alt) = (s.lat, s.lon, s.hdg, 0.0, 0.0, 0.0, 0.0);
                            w.task = match w.mission { Mission::Transit { lat, lon, speed } => { w.cmd_spd = speed; Task::Goto { lat, lon, speed } } _ => { w.cmd_spd = 0.0; Task::Idle } };
                            w.mission = Mission::None;
                        } else { stow(&mut w, &s, done); }
                    }
                    let berth = if out { Berth::Out } else { Berth::Launching { done } };
                    self.world.resource_mut::<UuvOps>().carried.insert(id, Carried { carrier: c.carrier, berth });
                    if out { self.plan_drive(id); }
                }
                Berth::Out => {}
                Berth::Homing => {
                    let d = super::motion::distance(u.lat, u.lon, s.lat, s.lon);
                    if d <= UUV_RECOVERY_RADIUS && u.alt >= -UUV_SURFACE && workable {
                        let done = Tick(t.0 + ticks(UUV_RECOVERY_S));
                        { let mut w = self.world.get_mut::<Unit>(e).expect("indexed"); stow(&mut w, &s, done); }
                        self.world.resource_mut::<UuvOps>().carried.insert(id, Carried { carrier: c.carrier, berth: Berth::Recovering { done } });
                    } else if t.0 % 3000 == 41 || u.task == Task::Idle {
                        // The ship moves: the vehicle is steered to it again every 30 s, on the surface
                        // (it waits there by the ship once it has come; with a flat battery it drifts).
                        let mut w = self.world.get_mut::<Unit>(e).expect("indexed");
                        w.cmd_alt = 0.0;
                        if d > 0.5 * UUV_RECOVERY_RADIUS { let v = w.max_speed; w.task = Task::Goto { lat: s.lat, lon: s.lon, speed: v }; w.cmd_spd = v; }
                    }
                }
                Berth::Recovering { done } => {
                    let done = if workable { done } else { Tick(done.0.max(t.0) + 100) };
                    let back = t >= done;
                    {
                        let mut w = self.world.get_mut::<Unit>(e).expect("indexed");
                        stow(&mut w, &s, if back { super::decks::AWAITING } else { done });
                        if back { w.mission = Mission::None; }
                    }
                    let berth = if back { Berth::Aboard } else { Berth::Recovering { done } };
                    self.world.resource_mut::<UuvOps>().carried.insert(id, Carried { carrier: c.carrier, berth });
                }
            }
        }
    }
}

/// A vehicle held by its ship: at the ship's place, stopped on the surface, grounded until `until`.
fn stow(w: &mut Unit, s: &Unit, until: Tick) {
    (w.lat, w.lon, w.hdg, w.alt, w.spd, w.vs, w.cmd_spd, w.cmd_alt) = (s.lat, s.lon, s.hdg, 0.0, 0.0, 0.0, 0.0, 0.0);
    w.task = Task::Grounded { until };
}
