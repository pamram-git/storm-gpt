//! Tactical reflexes (lot P8.4, decision 5 of lot P8): what a crew does without being told,
//! for the units of every side — the player's as the AI's — unless switched off for a side.
//!
//! - **Missile evasion**: an aircraft warned of a missile homing on it (radar missiles within
//!   25 km, infrared and optical within 8 km: warning receivers and missile approach warners) turns
//!   hard to put it on the beam (Doppler notch, most energy drained from the missile), at full
//!   speed, and dives 2 000 m (not below 300 m) against a radar missile; decoys already go
//!   automatically (lot P5.7). After 60 s, or once the missile is gone, it climbs back and its
//!   mission takes it back.
//! - **Winchester**: an aircraft on a patrol, sweep or escort with no air-to-air round left goes home.
//! - **Torpedo**: a ship warned of a torpedo within 6 km turns away from it at full speed.
//! - **Smoke**: a vehicle a guided missile is flying at, within 3 km, lays its smoke.
//!
//! Group coordination (rounds shared between shooters, no two on one target) is the automatic
//! engagement of lot P5.9.

use super::missions::MissionKind;
use super::sense::AIR;
use super::weapons::{Aim, SeekerKind, WeaponKind};
use super::{Command, Engine, Motion, Task, Tick, Unit, UnitId};
use crate::math;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Reflex settings and what is going on (saved with the plans).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reflexes {
    /// Sides whose units have no reflexes.
    pub off: BTreeSet<u8>,
    /// Aircraft evading: munition evaded and the altitude to climb back to.
    pub evading: BTreeMap<UnitId, (u32, f64)>,
    /// Munitions already reacted to (torpedoes turned from, missiles smoked against).
    pub handled: BTreeSet<u32>,
}

impl Reflexes {
    pub fn is_empty(&self) -> bool { self.off.is_empty() && self.evading.is_empty() && self.handled.is_empty() }
}

const EVADE_S: f64 = 60.0;

impl Engine {
    /// Reflexes on or off for a side's units (on by default).
    pub fn set_reflexes(&mut self, side: u8, on: bool) {
        let mut p = self.world.resource_mut::<super::missions::Plans>();
        if on { p.reflexes.off.remove(&side); } else { p.reflexes.off.insert(side); }
    }

    /// Whether a side's units have their reflexes.
    pub fn reflexes_on(&self, side: u8) -> bool { !self.world.resource::<super::missions::Plans>().reflexes.off.contains(&side) }

    /// The unit a munition homes on: its seeker's lock, else the object behind its aim.
    fn homing_on(&self, m: &super::weapons::Munition) -> Option<UnitId> {
        if let Some(l) = m.lock { return Some(l); }
        match m.aim {
            Aim::Unit(id) => Some(id),
            Aim::Contact(c) => self.world.resource::<super::sense::Pictures>().0.get(&m.side).and_then(|p| p.tracks.get(&c)).map(|t| t.src),
            _ => None,
        }
    }

    /// Ten times a second (phase 5): missile evasion; once a second (phase 85): the others.
    pub(crate) fn run_reflexes(&mut self, t: Tick) {
        if t.0 % 10 != 5 { return; }
        let live: Vec<super::weapons::Munition> = self.world.resource::<super::weapons::Munitions>().live.values().cloned().collect();
        let off = self.world.resource::<super::missions::Plans>().reflexes.off.clone();
        let models = self.world.resource::<super::weapons::WeaponModels>().0.clone();
        let mut orders: Vec<Command> = Vec::new();
        // Evasions that end: time up or missile gone.
        let ending: Vec<(UnitId, f64)> = self.world.resource::<super::missions::Plans>().reflexes.evading.iter()
            .filter(|(id, (mid, _))| !live.iter().any(|m| m.id == *mid) || self.unit(**id).is_none_or(|u| !matches!(u.task, Task::Evade { .. })))
            .map(|(id, (_, alt))| (*id, *alt)).collect();
        for (id, alt) in ending {
            self.world.resource_mut::<super::missions::Plans>().reflexes.evading.remove(&id);
            if let Some(u) = self.unit(id).filter(|u| u.alive) {
                // A standing patrol is taken up again (lot P10.43: the stop cleared it and the
                // aircraft flew straight on); otherwise the aircraft holds its heading.
                if matches!(u.task, Task::Evade { .. }) {
                    // Short of fuel after the evasion (bingo, lot P10.44): straight home.
                    let bingo = u.home.is_some() && match u.motion {
                        Motion::Air(i) => self.world.resource::<super::AirModels>().0.get(i as usize).is_some_and(|am| u.fuel <= super::motion::bingo_fuel(am, &u)),
                        _ => false,
                    };
                    orders.push(if bingo { Command::ReturnToBase { unit: id } } else { match u.mission {
                        super::Mission::Patrol { route, speed, alt: _ } => Command::Patrol { unit: id, route, speed, alt },
                        super::Mission::Transit { lat, lon, speed } => Command::Goto { unit: id, lat, lon, speed },
                        super::Mission::None => Command::Stop { unit: id },
                    } });
                }
                orders.push(Command::SetAltitude { unit: id, alt });
            }
        }
        for m in &live {
            let Some(w) = models.get(m.weapon as usize) else { continue };
            let Some(target) = self.homing_on(m) else { continue };
            let Some(u) = self.unit(target).filter(|u| u.alive && u.side != m.side && !off.contains(&u.side)) else { continue };
            let (d, brg) = super::motion::distance_bearing(u.lat, u.lon, m.lat, m.lon);
            match u.motion {
                Motion::Air(_) if !matches!(u.task, Task::Grounded { .. }) && m.domain == 0 => {
                    let radar = matches!(w.seeker.map(|s| s.kind), Some(SeekerKind::ActiveRadar | SeekerKind::SemiActive | SeekerKind::HitToKill) | None);
                    let warn = if radar { 25_000.0 } else { 8_000.0 };
                    if d > warn || self.world.resource::<super::missions::Plans>().reflexes.evading.contains_key(&u.id) { continue; }
                    // Beam the missile, on the side nearer the present heading.
                    let (a, b) = (brg + math::PI / 2.0, brg - math::PI / 2.0);
                    let off_a = ang(a - u.hdg).abs();
                    let off_b = ang(b - u.hdg).abs();
                    let hdg = (if off_a <= off_b { a } else { b }).rem_euclid(2.0 * math::PI);
                    let until = Tick(t.0 + (EVADE_S / crate::time::TICK_S) as u64);
                    self.world.resource_mut::<super::missions::Plans>().reflexes.evading.insert(u.id, (m.id, u.cmd_alt));
                    if let Some(&e) = self.index.get(&u.id) && let Some(mut x) = self.world.get_mut::<Unit>(e) {
                        // Lot M13 (point 3.4): an aircraft sent to a point takes its transit up again
                        // after the evasion (it stayed where the evasion ended, orbiting).
                        if let Task::Goto { lat, lon, speed } = x.task && matches!(x.mission, super::Mission::None) {
                            x.mission = super::Mission::Transit { lat, lon, speed };
                        }
                        x.task = Task::Evade { hdg, until };
                        if radar { x.cmd_alt = (u.alt - 2000.0).max(300.0); }
                    }
                }
                Motion::Sea(_) | Motion::Kinematic if t.0 % 100 == 85 && w.kind == WeaponKind::Torpedo && d < 6_000.0 => {
                    if !self.world.resource_mut::<super::missions::Plans>().reflexes.handled.insert(m.id) { continue; }
                    let (la, lo) = super::motion::move_by(u.lat, u.lon, brg + math::PI, 10_000.0);
                    orders.push(Command::Goto { unit: u.id, lat: la, lon: lo, speed: u.max_speed });
                }
                Motion::Ground(_) if t.0 % 100 == 85 && w.kind == WeaponKind::Missile && d < 3_000.0 => {
                    if !self.world.resource_mut::<super::missions::Plans>().reflexes.handled.insert(m.id) { continue; }
                    orders.push(Command::PopSmoke { unit: u.id });
                }
                _ => {}
            }
        }
        // Winchester, once a second.
        if t.0 % 100 == 85 {
            let units: Vec<Unit> = self.units().into_iter().filter(|u| u.alive && matches!(u.motion, Motion::Air(_)) && u.home.is_some() && !off.contains(&u.side)
                && !matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase)).collect();
            for u in units {
                let fighter = matches!(u.task, Task::Patrol { .. }) || self.mission_of(u.id).and_then(|id| self.missions().get(&id))
                    .is_some_and(|m| matches!(m.kind, MissionKind::AirPatrol { .. } | MissionKind::Sweep { .. } | MissionKind::Escort { .. }));
                if !fighter { continue; }
                let had = self.world.resource::<super::weapons::Arsenals>().0.get(&u.id).is_some_and(|a| a.launchers.iter().map(|l| l.weapon)
                    .chain(a.stores.iter().map(|s| s.weapon)).any(|w| models.get(w as usize).is_some_and(|m| m.decoy.is_none() && m.range_max[0] > 0.0)));
                if had && self.rounds_for(u.id, AIR) == 0 { orders.push(Command::ReturnToBase { unit: u.id }); }
            }
            // Spent torpedoes and missiles are forgotten.
            let ids: BTreeSet<u32> = live.iter().map(|m| m.id).collect();
            self.world.resource_mut::<super::missions::Plans>().reflexes.handled.retain(|id| ids.contains(id));
        }
        for c in orders { self.exec(t, c); }
    }
}

/// Angle folded into (-π, π].
fn ang(a: f64) -> f64 {
    let mut x = a.rem_euclid(2.0 * math::PI);
    if x > math::PI { x -= 2.0 * math::PI; }
    x
}
