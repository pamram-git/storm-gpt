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
//! - **Smoke**: a vehicle a guided missile is flying at, within 3 km, lays its smoke; point 27.19:
//!   the anti-tank missiles of direct fire (`combat`) as well as those of the general model.
//! - **Face the threat** (lot B5, request of P, 27/11/2026): a vehicle stopped with no order turns
//!   its hull towards the nearest enemy ground track of its side within 6 km, so that its thickest
//!   armour (the front) faces it; a tracked vehicle pivots at 20°/s, a wheeled one at 10°/s
//!   (hypotheses H). An installation (no road speed) does not turn.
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

/// Distance of a guided missile at which the vehicle it flies at lays its smoke (m).
pub const SMOKE_WARN: f64 = 3_000.0;

/// Reflex settings and what is going on (saved with the plans).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reflexes {
    /// Sides whose units have no reflexes.
    pub off: BTreeSet<u8>,
    /// Aircraft evading: munition evaded and the altitude to climb back to; negative for an
    /// aircraft that was on its way home, which goes home again after the evasion.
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
            .filter(|(id, (mid, alt))| !live.iter().any(|m| m.id == *mid) || self.unit(**id).is_none_or(|u| match u.task {
                // On its way home: ended here, one pass before the motion would leave it idle.
                Task::Evade { until, .. } => *alt < 0.0 && until.0 <= t.0 + 10,
                _ => true,
            }))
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
                    orders.push(if bingo || alt < 0.0 { Command::ReturnToBase { unit: id } } else { match u.mission {
                        super::Mission::Patrol { route, speed, alt: _ } => Command::Patrol { unit: id, route, speed, alt },
                        super::Mission::Transit { lat, lon, speed } => Command::Goto { unit: id, lat, lon, speed },
                        super::Mission::None => Command::Stop { unit: id },
                    } });
                }
                // TA-06 (28/12/2026): an MQ-9B sent home evaded five missiles, forgot its return and
                // orbited over the border for an hour and a half.
                if alt >= 0.0 { orders.push(Command::SetAltitude { unit: id, alt }); }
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
                    // Registry 24.20: an FPV drone on its attack is expendable and keeps to its target.
                    if self.attack_of(u.id).is_some() && self.has_fpv_charge(u.id) { continue; }
                    // Beam the missile, on the side nearer the present heading.
                    let (a, b) = (brg + math::PI / 2.0, brg - math::PI / 2.0);
                    let off_a = ang(a - u.hdg).abs();
                    let off_b = ang(b - u.hdg).abs();
                    let hdg = (if off_a <= off_b { a } else { b }).rem_euclid(2.0 * math::PI);
                    let until = Tick(t.0 + (EVADE_S / crate::time::TICK_S) as u64);
                    self.world.resource_mut::<super::missions::Plans>().reflexes.evading.insert(u.id, (m.id, if u.task == Task::ReturnToBase { -u.cmd_alt.max(1.0) } else { u.cmd_alt }));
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
                Motion::Ground(_) if t.0 % 100 == 85 && w.kind == WeaponKind::Missile && d < SMOKE_WARN => {
                    if !self.world.resource_mut::<super::missions::Plans>().reflexes.handled.insert(m.id) { continue; }
                    orders.push(Command::PopSmoke { unit: u.id });
                }
                _ => {}
            }
        }
        // Point 27.19: anti-tank missiles of the direct-fire model (`combat::Shot`) as well: the
        // target lays its smoke once the missile is within `SMOKE_WARN` (the second it crosses it,
        // or at launch from closer), without state (each shot is seen once).
        if t.0 % 100 == 85 {
            let dm = &self.world.resource::<super::combat::DirectModels>().0;
            let shots: Vec<super::combat::Shot> = self.world.resource::<super::combat::Battlefield>().shots.iter()
                .filter(|s| dm.get(s.model as usize).is_some_and(|m| matches!(m.kind, super::combat::DKind::Atgm { .. }))).copied().collect();
            for s in shots {
                if s.impact <= s.fired || s.impact.0 <= t.0 { continue; }
                let left = |tt: u64| s.range * (s.impact.0.saturating_sub(tt)) as f64 / (s.impact.0 - s.fired.0) as f64;
                let now = left(t.0);
                let fresh = s.fired.0 + 100 > t.0;
                if now >= SMOKE_WARN || !(fresh || left(t.0 - 100) >= SMOKE_WARN) { continue; }
                if orders.iter().any(|c| matches!(c, Command::PopSmoke { unit } if *unit == s.target)) { continue; }
                if let Some(u) = self.unit(s.target).filter(|u| u.alive && matches!(u.motion, Motion::Ground(_)) && !off.contains(&u.side)) {
                    orders.push(Command::PopSmoke { unit: u.id });
                }
            }
        }
        // Face the threat, once a second.
        if t.0 % 100 == 85 { self.face_threats(&off); }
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

/// Range within which a stopped vehicle turns to face an enemy ground track (m): beyond the
/// practical range of tank guns and of most anti-tank missiles.
const FACE_RANGE: f64 = 6000.0;
/// Hull turn rate of a stopped vehicle (rad/s): tracked (pivot turn), wheeled.
const FACE_RATE_TRACKED: f64 = 20.0 * math::DEG;
const FACE_RATE_WHEELED: f64 = 10.0 * math::DEG;

impl Engine {
    /// Lot B5: each stopped vehicle with no order turns towards the nearest enemy ground track of
    /// its side's picture within FACE_RANGE, by at most one second of hull turn. Units in id
    /// order, headings written after all are computed.
    fn face_threats(&mut self, off: &BTreeSet<u8>) {
        let models = self.world.resource::<super::GroundModels>().0.clone();
        let units: Vec<Unit> = self.units().into_iter().filter(|u| u.alive && u.task == Task::Idle && u.spd < 0.1 && !off.contains(&u.side)).collect();
        let mut pictures: BTreeMap<u8, Vec<(f64, f64)>> = BTreeMap::new();
        let mut turns: Vec<(UnitId, f64)> = Vec::new();
        for u in &units {
            let Motion::Ground(i) = u.motion else { continue };
            let Some(m) = models.get(i as usize).filter(|m| m.road_speed > 0.0) else { continue };
            let tracks = pictures.entry(u.side).or_insert_with(|| self.picture(u.side).tracks.values()
                .filter(|t| t.solved && t.domain == super::sense::LAND && !self.neutral_track(t)).map(|t| (t.lat, t.lon)).collect());
            // Registry 26.53: tracks surely beyond FACE_RANGE from their latitude alone (the
            // distance is at least the difference of latitudes times the Earth's radius) are not
            // measured; the nearest one found is the same.
            let near = tracks.iter().filter(|&&(la, _)| (la - u.lat).abs() * math::R_EARTH <= FACE_RANGE + 1.0)
                .map(|&(la, lo)| super::motion::distance_bearing(u.lat, u.lon, la, lo))
                .filter(|(d, _)| *d <= FACE_RANGE).min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, brg)) = near else { continue };
            let off_by = ang(brg - u.hdg);
            if off_by.abs() < 1e-3 { continue; }
            let rate = if m.tracked { FACE_RATE_TRACKED } else { FACE_RATE_WHEELED };
            turns.push((u.id, (u.hdg + off_by.clamp(-rate, rate)).rem_euclid(2.0 * math::PI)));
        }
        for (id, hdg) in turns {
            if let Some(&e) = self.index.get(&id) && let Some(mut x) = self.world.get_mut::<Unit>(e) { x.hdg = hdg; }
        }
    }
}

/// Angle folded into (-π, π].
fn ang(a: f64) -> f64 {
    let mut x = a.rem_euclid(2.0 * math::PI);
    if x > math::PI { x -= 2.0 * math::PI; }
    x
}
