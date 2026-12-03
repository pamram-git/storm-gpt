//! Objectives and missions (lot P8.2, decisions 2 and 4 of lot P8).
//!
//! Objectives are set by the scenario for each side and phase; the engine judges them as a
//! referee (from the truth), for the phases and, later, the score. Missions are standing orders
//! for a group of units, shared by the AI and (lot P9) the player:
//! - a side **defines** a mission at its headquarters (no delay: it is planning);
//! - units are then **assigned** to it by an ordinary order (`Command::AssignMission`), which
//!   travels with the order delays of lot P7.6;
//! - once a second the engine flies, sails or drives each assigned unit with the orders the player
//!   would give (go to, patrol, rules of engagement, return to base), and judges the mission done
//!   or failed.
//!
//! Engagement itself is left to the rules of engagement and the automatic engagement of lot P5:
//! a strike sets its aircraft to weapons free and takes them within range.

use super::sense::{AIR, LAND, SUBSURFACE, SURFACE};
use super::{Command, Engine, Motion, Task, Tick, Unit, UnitId};
use crate::math;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A circular zone: centre (rad) and radius (m).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Zone { pub lat: f64, pub lon: f64, pub radius: f64 }

impl Zone {
    pub fn dist(&self, lat: f64, lon: f64) -> f64 { super::motion::distance(self.lat, self.lon, lat, lon) }
    pub fn contains(&self, lat: f64, lon: f64) -> bool { !self.surely_beyond(lat, self.radius) && self.dist(lat, lon) <= self.radius }
    /// Whether a point at latitude `lat` is surely farther than `r` (m) from the centre: the
    /// great-circle distance is at least R·|Δlat| (slack of 1e-9 for rounding). A cheap test that
    /// spares the exact distance and changes no answer (lot P10.78).
    pub fn surely_beyond(&self, lat: f64, r: f64) -> bool { crate::math::R_EARTH * (lat - self.lat).abs() * (1.0 - 1e-9) > r }
    /// Point at `d` metres on bearing `brg` from the centre.
    pub fn at(&self, brg: f64, d: f64) -> (f64, f64) { super::motion::move_by(self.lat, self.lon, brg, d) }
}

/// What a side must achieve (decision 4).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ObjectiveKind {
    /// Keep the zone: no enemy ground unit in it.
    Hold { zone: Zone },
    /// Take the zone: own ground units in it and no enemy ground unit.
    Take { zone: Zone },
    /// Deny the zone to enemy units of the domains (bits of AIR, SURFACE…).
    Deny { zone: Zone, domains: u8 },
    /// Destroy the enemy units of these platforms (any if empty) in the zone.
    Destroy { zone: Zone, platforms: Vec<u32> },
    /// Keep these own units alive.
    Protect { units: Vec<UnitId> },
    /// Last until this tick.
    Endure { until: Tick },
}

/// Objective the player defines during the simulation (lot P9.4), carried by an order (hence
/// plain data: one unit to protect, any platform to destroy).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum PlayerObjective {
    Hold { zone: Zone },
    Take { zone: Zone },
    Deny { zone: Zone, domains: u8 },
    Destroy { zone: Zone },
    Protect { unit: UnitId },
    Endure { until: Tick },
}

impl PlayerObjective {
    pub fn kind(self) -> ObjectiveKind {
        match self {
            PlayerObjective::Hold { zone } => ObjectiveKind::Hold { zone },
            PlayerObjective::Take { zone } => ObjectiveKind::Take { zone },
            PlayerObjective::Deny { zone, domains } => ObjectiveKind::Deny { zone, domains },
            PlayerObjective::Destroy { zone } => ObjectiveKind::Destroy { zone, platforms: Vec::new() },
            PlayerObjective::Protect { unit } => ObjectiveKind::Protect { units: vec![unit] },
            PlayerObjective::Endure { until } => ObjectiveKind::Endure { until },
        }
    }
    /// Short code of the objective's name ("TENIR-2" in French data, codes stay English).
    pub fn code(self) -> &'static str {
        match self { PlayerObjective::Hold { .. } => "HOLD", PlayerObjective::Take { .. } => "TAKE", PlayerObjective::Deny { .. } => "DENY",
            PlayerObjective::Destroy { .. } => "DESTROY", PlayerObjective::Protect { .. } => "PROTECT", PlayerObjective::Endure { .. } => "ENDURE" }
    }
}

/// Bit of an objective number that marks it as the player's own (it may remove it).
pub const PLAYER_OBJECTIVE: u32 = 0x0080_0000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Objective { pub id: u32, pub side: u8, pub name: String, pub kind: ObjectiveKind, pub value: f64, pub phase: u32 }

/// Referee's judgement of an objective now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status { Pending, Achieved, Failed }

/// Kinds of mission (§3 of the lot P8 fiche).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum MissionKind {
    /// Combat air patrol over the zone (racetrack across it), at an altitude.
    AirPatrol { zone: Zone, alt: f64 },
    /// Fighter sweep: weapons free into the zone for 20 min, then home.
    Sweep { zone: Zone, alt: f64 },
    /// Strike on targets of the domains (SURFACE, LAND bits) in the zone: weapons free, in until
    /// the weapons for those domains are spent or nothing is found, then home.
    Strike { zone: Zone, domains: u8, alt: f64 },
    /// Escort of another mission's aircraft.
    Escort { lead: u32 },
    /// Suppression of air defences in the zone (a strike on the radars that radiate there).
    Sead { zone: Zone, alt: f64 },
    /// Surface or anti-submarine patrol of the zone (anti-submarine: slow, for the sonars).
    SeaPatrol { zone: Zone, asw: bool },
    /// Ground attack: drive to the zone and take it.
    GroundAttack { zone: Zone },
    /// Ground defence: hold the zone.
    GroundDefend { zone: Zone },
    /// Delaying action: hold the zone, fall back to `fallback` when the enemy comes within 3 km.
    GroundDelay { zone: Zone, fallback: (f64, f64) },
    /// Reconnaissance of the zone: go and look for 10 min, then come back.
    Recon { zone: Zone },
    /// Resupply by transport aircraft (lot P10.98): from the base at `from` to the base at `to`
    /// (rad), the manifest in `logistics::Logistics`; `repeat`: rotations until cancelled.
    Resupply { from: (f64, f64), to: (f64, f64), repeat: bool },
}

impl MissionKind {
    pub fn zone(&self) -> Option<Zone> {
        match self {
            MissionKind::AirPatrol { zone, .. } | MissionKind::Sweep { zone, .. } | MissionKind::Strike { zone, .. } | MissionKind::Sead { zone, .. }
            | MissionKind::SeaPatrol { zone, .. } | MissionKind::GroundAttack { zone } | MissionKind::GroundDefend { zone }
            | MissionKind::GroundDelay { zone, .. } | MissionKind::Recon { zone } => Some(*zone),
            MissionKind::Escort { .. } | MissionKind::Resupply { .. } => None,
        }
    }
    /// French name, for the logs and the interface.
    /// Dictionary key of the kind's name (`storm_scenario::i18n`).
    pub fn label(&self) -> &'static str {
        match self {
            MissionKind::AirPatrol { .. } => "mk.air_patrol", MissionKind::Sweep { .. } => "mk.sweep", MissionKind::Strike { .. } => "mk.strike",
            MissionKind::Escort { .. } => "mk.escort", MissionKind::Sead { .. } => "mk.sead", MissionKind::SeaPatrol { asw: false, .. } => "mk.sea_patrol",
            MissionKind::SeaPatrol { asw: true, .. } => "mk.asw_patrol", MissionKind::GroundAttack { .. } => "mk.ground_attack",
            MissionKind::GroundDefend { .. } => "mk.ground_defend", MissionKind::GroundDelay { .. } => "mk.ground_delay", MissionKind::Recon { .. } => "mk.recon",
            MissionKind::Resupply { .. } => "mk.resupply",
        }
    }
    /// Short code naming the missions the AI creates (the same in every language).
    pub fn code(&self) -> &'static str {
        match self {
            MissionKind::AirPatrol { .. } => "CAP", MissionKind::Sweep { .. } => "SWEEP", MissionKind::Strike { .. } => "STRIKE",
            MissionKind::Escort { .. } => "ESCORT", MissionKind::Sead { .. } => "SEAD", MissionKind::SeaPatrol { asw: false, .. } => "SUW",
            MissionKind::SeaPatrol { asw: true, .. } => "ASW", MissionKind::GroundAttack { .. } => "ATK",
            MissionKind::GroundDefend { .. } => "DEF", MissionKind::GroundDelay { .. } => "DELAY", MissionKind::Recon { .. } => "RECCE",
            MissionKind::Resupply { .. } => "LOG",
        }
    }
    /// Missions that end by themselves (the others run until cancelled).
    fn ends(&self) -> bool { matches!(self, MissionKind::Sweep { .. } | MissionKind::Strike { .. } | MissionKind::Sead { .. } | MissionKind::Recon { .. } | MissionKind::GroundAttack { .. } | MissionKind::Escort { .. } | MissionKind::Resupply { repeat: false, .. }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionState { Active, Done, Failed, Cancelled }

/// Where an assigned unit is in its mission.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Leg {
    /// 0 transit, 1 on station, 2 going home or finished.
    pub stage: u8,
    pub since: Tick,
    /// Waypoint of a patrol (0, 1…).
    pub wp: u8,
    /// Rounds left for the mission's domains when last checked (a strike that fires none for
    /// 5 min on station has found nothing).
    pub rounds: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MissionRec {
    pub id: u32,
    pub side: u8,
    pub name: String,
    pub kind: MissionKind,
    pub state: MissionState,
    pub created: Tick,
    /// Units assigned (they joined through `Command::AssignMission`), with their leg.
    pub legs: BTreeMap<UnitId, Leg>,
    /// Units the mission has had (to tell a mission whose units were all lost from one never
    /// manned).
    pub had: u32,
}

/// Objectives, phases and missions of every side (saved, format 9).
#[derive(bevy_ecs::prelude::Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Plans {
    pub objectives: Vec<Objective>,
    /// Current phase of each side (1 when absent).
    pub phases: BTreeMap<u8, u32>,
    pub missions: BTreeMap<u32, MissionRec>,
    /// Mission of each assigned unit.
    pub assigned: BTreeMap<UnitId, u32>,
    /// Tactical reflexes (lot P8.4).
    pub reflexes: super::reflexes::Reflexes,
}

impl Plans {
    pub fn is_empty(&self) -> bool { self.objectives.is_empty() && self.missions.is_empty() && self.reflexes.is_empty() }
    pub fn phase(&self, side: u8) -> u32 { self.phases.get(&side).copied().unwrap_or(1) }
}

/// Speeds of the missions (m/s): fast transit of aircraft, cruise of ships, patrol of submarine hunters.
const AIR_TRANSIT: f64 = 250.0;
const AIR_PATROL: f64 = 220.0;
const SEA_CRUISE: f64 = 9.0;
const ASW_SPEED: f64 = 5.0;
/// A waypoint is reached within this distance (m).
const WP_REACHED: f64 = 3000.0;

fn dom_index(bit: u8) -> usize { match bit { AIR => 0, SURFACE => 1, LAND => 2, SUBSURFACE => 3, _ => 0 } }

impl Engine {
    /// Define a mission at a side's headquarters. `id` must be new (the AI uses `side << 24 | n`;
    /// `next_mission_id` gives a free one).
    pub fn define_mission(&mut self, id: u32, side: u8, name: &str, kind: MissionKind) -> Result<(), String> {
        let t = self.tick();
        let mut p = self.world.resource_mut::<Plans>();
        if p.missions.contains_key(&id) { return Err(format!("mission {id} already exists")); }
        p.missions.insert(id, MissionRec { id, side, name: name.into(), kind, state: MissionState::Active, created: t, legs: BTreeMap::new(), had: 0 });
        Ok(())
    }

    /// A free mission number for a side.
    pub fn next_mission_id(&self, side: u8) -> u32 {
        let base = u32::from(side) << 24;
        self.world.resource::<Plans>().missions.range(base..base + (1 << 24)).next_back().map_or(base + 1, |(id, _)| id + 1)
    }

    /// Next free number for an objective the player defines (side in the top byte, marked).
    pub fn next_objective_id(&self, side: u8) -> u32 {
        let base = u32::from(side) << 24 | PLAYER_OBJECTIVE;
        self.world.resource::<Plans>().objectives.iter().filter(|o| o.id & 0xff80_0000 == base).map(|o| o.id + 1).max().unwrap_or(base + 1)
    }

    /// Cancel a mission: its units stop where they are (aircraft go home).
    pub fn cancel_mission(&mut self, id: u32) -> bool {
        let units: Vec<UnitId> = {
            let mut p = self.world.resource_mut::<Plans>();
            let Some(m) = p.missions.get_mut(&id) else { return false };
            if m.state != MissionState::Active { return false; }
            m.state = MissionState::Cancelled;
            let u: Vec<UnitId> = m.legs.keys().copied().collect();
            m.legs.clear();
            for id in &u { p.assigned.remove(id); }
            u
        };
        for id in units { self.release(id); }
        true
    }

    pub fn missions(&self) -> &BTreeMap<u32, MissionRec> { &self.world.resource::<Plans>().missions }
    pub fn objectives(&self) -> &[Objective] { &self.world.resource::<Plans>().objectives }
    pub fn phase(&self, side: u8) -> u32 { self.world.resource::<Plans>().phase(side) }
    pub fn mission_of(&self, unit: UnitId) -> Option<u32> { self.world.resource::<Plans>().assigned.get(&unit).copied() }

    pub fn add_objective(&mut self, o: Objective) -> Result<(), String> {
        let mut p = self.world.resource_mut::<Plans>();
        if p.objectives.iter().any(|x| x.id == o.id) { return Err(format!("objective {} already exists", o.id)); }
        p.objectives.push(o);
        Ok(())
    }

    /// `Command::AssignMission` / `LeaveMission`.
    pub(crate) fn assign(&mut self, unit: UnitId, mission: Option<u32>) -> bool {
        let Some(u) = self.unit(unit).filter(|u| u.alive) else { return false };
        let t = self.tick();
        if let Some(mid) = mission {
            let ok = self.world.resource::<Plans>().missions.get(&mid).is_some_and(|m| m.side == u.side && m.state == MissionState::Active);
            if !ok { return false; }
        }
        // An aircraft held on the ground scrambles: ready within 15 min at most.
        if mission.is_some() && let (Motion::Air(_), Task::Grounded { until }) = (u.motion, u.task) && let Some(&e) = self.index.get(&unit) {
            let soon = Tick(t.0 + (15.0 * 60.0 / crate::time::TICK_S) as u64);
            if until > soon && let Some(mut x) = self.world.get_mut::<Unit>(e) { x.task = Task::Grounded { until: soon }; }
        }
        let mut p = self.world.resource_mut::<Plans>();
        if let Some(old) = p.assigned.remove(&unit) && let Some(m) = p.missions.get_mut(&old) { m.legs.remove(&unit); }
        if let Some(mid) = mission {
            p.assigned.insert(unit, mid);
            let m = p.missions.get_mut(&mid).expect("checked");
            m.legs.insert(unit, Leg { stage: 0, since: t, wp: 0, rounds: u32::MAX });
            m.had += 1;
        }
        // The mission's emission posture, if it has one, reaches the unit that joins it (lot P9.5).
        if let Some(mid) = mission && let Some(&e) = self.world.resource::<super::sense::LevelEmcon>().missions.get(&mid) { self.apply_emcon(unit, e); }
        true
    }

    /// A unit leaves its mission: aircraft go home, the others stop.
    pub(crate) fn release_unit(&mut self, id: UnitId) { self.release(id) }

    fn release(&mut self, id: UnitId) {
        let Some(u) = self.unit(id).filter(|u| u.alive) else { return };
        let c = if matches!(u.motion, Motion::Air(_)) && u.home.is_some() { Command::ReturnToBase { unit: id } } else { Command::Stop { unit: id } };
        if !matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase) { self.exec(self.tick(), c); }
    }

    /// Rounds left on a unit for weapons that reach a target domain (bit), bombs included.
    pub fn rounds_for(&self, unit: UnitId, domains: u8) -> u32 {
        let models = &self.world.resource::<super::weapons::WeaponModels>().0;
        let Some(a) = self.world.resource::<super::weapons::Arsenals>().0.get(&unit) else { return 0 };
        let mut weapons: Vec<u32> = a.launchers.iter().map(|l| l.weapon).chain(a.stores.iter().map(|s| s.weapon)).collect();
        weapons.sort_unstable();
        weapons.dedup();
        weapons.into_iter().filter(|&w| models.get(w as usize).is_some_and(|m| {
            m.decoy.is_none() && [AIR, SURFACE, LAND, SUBSURFACE].iter().any(|&b| domains & b != 0 && m.range_max[dom_index(b)] > 0.0)
        })).map(|w| a.rounds(w)).sum()
    }

    /// Referee's judgement of an objective (from the truth).
    pub fn objective_status(&self, o: &Objective) -> Status {
        let units = self.units();
        let enemy = |u: &&Unit| u.alive && u.side != o.side;
        // Lot ED3 bis: a zone drawn as a polygon is tested on the polygon (its circle encloses it).
        let poly = self.world.resource::<super::shapes::Shapes>().objectives.get(&o.id);
        let zin = |zone: &Zone, lat: f64, lon: f64| self.in_zone(poly, zone, lat, lon);
        match &o.kind {
            ObjectiveKind::Hold { zone } => {
                if units.iter().filter(enemy).any(|u| matches!(u.motion, Motion::Ground(_)) && zin(zone, u.lat, u.lon)) { Status::Failed } else { Status::Achieved }
            }
            ObjectiveKind::Take { zone } => {
                let theirs = units.iter().filter(enemy).any(|u| matches!(u.motion, Motion::Ground(_)) && zin(zone, u.lat, u.lon));
                let ours = units.iter().any(|u| u.alive && u.side == o.side && matches!(u.motion, Motion::Ground(_)) && zin(zone, u.lat, u.lon));
                if ours && !theirs { Status::Achieved } else { Status::Pending }
            }
            ObjectiveKind::Deny { zone, domains } => {
                if units.iter().filter(enemy).any(|u| super::sense::domain_of(u) & domains != 0 && zin(zone, u.lat, u.lon)) { Status::Pending } else { Status::Achieved }
            }
            ObjectiveKind::Destroy { zone, platforms } => {
                let left = units.iter().filter(enemy).any(|u| (platforms.is_empty() || platforms.contains(&u.platform)) && zin(zone, u.lat, u.lon));
                if left { Status::Pending } else { Status::Achieved }
            }
            ObjectiveKind::Protect { units: list } => {
                if list.iter().all(|id| self.unit(*id).is_some_and(|u| u.alive)) { Status::Achieved } else { Status::Failed }
            }
            ObjectiveKind::Endure { until } => if self.tick() >= *until { Status::Achieved } else { Status::Pending },
        }
    }

    /// Once a second (phase 80): phases, then every active mission.
    pub(crate) fn run_missions(&mut self, t: Tick) {
        if t.0 % 100 != 80 { return; }
        // Lot P10.98: cargo of aircraft shot down, the AI's resupply of its bases.
        if !self.world.resource::<super::logistics::Logistics>().freight.is_empty() { self.freight_losses(t); }
        if t.0 % super::logistics::AI_PERIOD == 80 && !self.commanders.is_empty() {
            let sides: Vec<u8> = self.commanders.iter().map(|c| c.side()).collect();
            self.ai_resupply(t, &sides);
        }
        if self.world.resource::<Plans>().is_empty() { return; }
        // Phases: a side moves on when every objective of its phase is achieved.
        let objs = self.world.resource::<Plans>().objectives.clone();
        let mut sides: Vec<u8> = objs.iter().map(|o| o.side).collect();
        sides.sort_unstable();
        sides.dedup();
        for side in sides {
            let ph = self.phase(side);
            let cur: Vec<&Objective> = objs.iter().filter(|o| o.side == side && o.phase == ph).collect();
            let later = objs.iter().any(|o| o.side == side && o.phase > ph);
            if later && !cur.is_empty() && cur.iter().all(|o| self.objective_status(o) == Status::Achieved) {
                self.world.resource_mut::<Plans>().phases.insert(side, ph + 1);
            }
        }
        let ids: Vec<u32> = self.world.resource::<Plans>().missions.iter().filter(|(_, m)| m.state == MissionState::Active).map(|(id, _)| *id).collect();
        for id in ids { self.run_mission(id, t); }
    }

    fn run_mission(&mut self, id: u32, t: Tick) {
        let m = self.world.resource::<Plans>().missions[&id].clone();
        let mut legs = m.legs.clone();
        // Units lost leave the mission.
        legs.retain(|uid, _| self.unit(*uid).is_some_and(|u| u.alive));
        let mut orders: Vec<Command> = Vec::new();
        let ground: Vec<Unit> = legs.keys().filter_map(|i| self.unit(*i)).filter(|u| matches!(u.motion, Motion::Ground(_))).collect();
        if let MissionKind::Resupply { .. } = m.kind {
            // Lot P10.98: transport aircraft carrying the mission's manifest between two bases.
            for (uid, leg) in legs.iter_mut() { self.resupply_step(id, m.kind, *uid, leg, t, &mut orders); }
        } else {
            self.coordinate_strike(&m, &mut legs, t, &mut orders);
            for (uid, leg) in legs.iter_mut() {
                let u = self.unit(*uid).expect("alive");
                if matches!(u.motion, Motion::Ground(_)) { continue; }
                self.steer(&m, &u, leg, t, &mut orders);
            }
        }
        if !ground.is_empty() { self.steer_ground(&m, &ground, &mut legs, t, &mut orders); }
        for c in orders { self.exec(t, c); }
        // Judge the mission.
        let lead_over = if let MissionKind::Escort { lead } = m.kind {
            self.world.resource::<Plans>().missions.get(&lead).is_none_or(|l| l.state != MissionState::Active)
        } else { false };
        let state = if m.had > 0 && legs.is_empty() { Some(MissionState::Failed) }
            else if lead_over || (m.kind.ends() && !legs.is_empty() && legs.values().all(|l| l.stage == 2)) { Some(MissionState::Done) }
            else { None };
        let released: Vec<UnitId> = if state.is_some() { legs.keys().copied().collect() } else { Vec::new() };
        {
            let mut p = self.world.resource_mut::<Plans>();
            let rec = p.missions.get_mut(&id).expect("listed");
            rec.legs = legs;
            if let Some(s) = state { rec.state = s; rec.legs.clear(); }
            let gone: Vec<UnitId> = p.assigned.iter().filter(|(_, mid)| **mid == id).map(|(u, _)| *u)
                .filter(|u| state.is_some() || !p.missions[&id].legs.contains_key(u)).collect();
            for u in gone { p.assigned.remove(&u); }
        }
        if lead_over { for u in released { self.release(u); } }
    }

    /// Point 7.3 (03/12/2026): a strike (or SEAD) of several aircraft leaving together arrives
    /// together. The aircraft starting their transit in the same second share one time on target at
    /// the edge of the zone, that of the farthest at transit speed; the nearer ones fly slower (down
    /// to 60 % of transit speed), so that their weapons reach the defences at the same time.
    fn coordinate_strike(&self, m: &MissionRec, legs: &mut BTreeMap<UnitId, Leg>, t: Tick, out: &mut Vec<Command>) {
        let (zone, alt, domains) = match &m.kind {
            MissionKind::Strike { zone, domains, alt } => (zone, *alt, *domains),
            MissionKind::Sead { zone, alt } => (zone, *alt, SURFACE | LAND),
            _ => return,
        };
        let ready: Vec<(UnitId, f64, f64)> = legs.iter().filter(|(_, l)| l.stage == 0).filter_map(|(id, _)| self.unit(*id))
            .filter(|u| matches!(u.motion, Motion::Air(_)) && !matches!(u.task, Task::Grounded { .. }) && u.task != Task::ReturnToBase)
            .map(|u| (u.id, (zone.dist(u.lat, u.lon) - zone.radius).max(0.0), u.max_speed)).collect();
        if ready.len() < 2 { return; }
        let transit = |v: f64| AIR_TRANSIT.min(v);
        let tot = ready.iter().map(|&(_, d, v)| d / transit(v)).fold(0.0, f64::max);
        if tot <= 0.0 { return; }
        for (id, d, v) in ready {
            let spd = (d / tot).clamp(transit(v) * 0.6, transit(v));
            out.push(Command::SetAltitude { unit: id, alt });
            out.push(Command::SetRoe { unit: id, level: super::weapons::RoeLevel::Free });
            out.push(Command::Goto { unit: id, lat: zone.lat, lon: zone.lon, speed: spd });
            if let Some(l) = legs.get_mut(&id) { *l = Leg { stage: 1, since: t, wp: l.wp, rounds: self.rounds_for(id, domains) }; }
        }
    }

    /// One aircraft, ship or submarine of a mission.
    fn steer(&self, m: &MissionRec, u: &Unit, leg: &mut Leg, t: Tick, out: &mut Vec<Command>) {
        let air = matches!(u.motion, Motion::Air(_));
        if air && matches!(u.task, Task::Grounded { .. }) { return; }
        // Back in the air after its turnaround: a standing mission starts again.
        if air && leg.stage == 2 && !m.kind.ends() && u.task == Task::Idle { *leg = Leg { stage: 0, since: t, wp: 0, rounds: u32::MAX }; }
        if leg.stage == 2 { return; }
        // Going home on its own (bingo of a patrol) or sent home: the leg ends.
        if air && u.task == Task::ReturnToBase { leg.stage = 2; return; }
        if air && u.home.is_some() && let Motion::Air(i) = u.motion
            && let Some(am) = self.world.resource::<super::AirModels>().0.get(i as usize) && u.fuel <= super::motion::bingo_fuel(am, u) * 1.05 {
            out.push(Command::ReturnToBase { unit: u.id });
            leg.stage = 2;
            return;
        }
        let go = |out: &mut Vec<Command>, lat: f64, lon: f64, spd: f64| out.push(Command::Goto { unit: u.id, lat, lon, speed: spd });
        match &m.kind {
            MissionKind::AirPatrol { zone, alt } | MissionKind::Sweep { zone, alt } => {
                if leg.stage == 0 { out.push(Command::SetAltitude { unit: u.id, alt: *alt }); }
                let sweep = matches!(m.kind, MissionKind::Sweep { .. });
                if sweep && leg.stage == 0 { out.push(Command::SetRoe { unit: u.id, level: super::weapons::RoeLevel::Free }); }
                if leg.stage == 0 && zone.dist(u.lat, u.lon) > zone.radius { if u.task == Task::Idle || leg.since == t || leg.wp == 0 { go(out, zone.lat, zone.lon, AIR_TRANSIT); leg.wp = 9; } return; }
                if leg.stage == 0 { leg.stage = 1; leg.since = t; leg.wp = 0; }
                if sweep && t.0.saturating_sub(leg.since.0) >= 20 * 60 * 100 { out.push(Command::ReturnToBase { unit: u.id }); leg.stage = 2; return; }
                // Racetrack across the zone, north-west to south-east.
                let (a, b) = (zone.at(math::PI * 1.75, zone.radius * 0.6), zone.at(math::PI * 0.75, zone.radius * 0.6));
                let (wl, wo) = if leg.wp == 0 { a } else { b };
                let near = super::motion::distance(u.lat, u.lon, wl, wo) < WP_REACHED;
                if near { leg.wp = 1 - leg.wp.min(1); }
                if near || u.task == Task::Idle || !matches!(u.task, Task::Goto { .. }) { let (wl, wo) = if leg.wp == 0 { a } else { b }; go(out, wl, wo, AIR_PATROL.min(u.max_speed)); }
            }
            MissionKind::Strike { .. } | MissionKind::Sead { .. } => {
                let (zone, alt, domains) = match &m.kind {
                    MissionKind::Strike { zone, domains, alt } => (zone, *alt, *domains),
                    MissionKind::Sead { zone, alt } => (zone, *alt, SURFACE | LAND),
                    _ => return,
                };
                let left = self.rounds_for(u.id, domains);
                if leg.stage == 0 {
                    out.push(Command::SetAltitude { unit: u.id, alt });
                    out.push(Command::SetRoe { unit: u.id, level: super::weapons::RoeLevel::Free });
                    go(out, zone.lat, zone.lon, if air { AIR_TRANSIT } else { SEA_CRUISE });
                    leg.stage = 1; leg.since = t; leg.rounds = left;
                    return;
                }
                if left < leg.rounds { leg.rounds = left; leg.since = t; }
                let over = self.in_zone(self.world.resource::<super::shapes::Shapes>().missions.get(&m.id), zone, u.lat, u.lon);
                // Spent, or nothing fired for 5 min within the zone: home.
                if left == 0 || (over && t.0.saturating_sub(leg.since.0) >= 5 * 60 * 100) {
                    if air && u.home.is_some() { out.push(Command::ReturnToBase { unit: u.id }); } else { out.push(Command::Stop { unit: u.id }); }
                    leg.stage = 2;
                    return;
                }
                // (Not in the second its coordinated transit was ordered, point 7.3: the unit is still idle then.)
                if u.task == Task::Idle && leg.since != t { let (l, o) = zone.at(u.hdg, zone.radius * 0.5); go(out, l, o, u.max_speed * 0.7); }
            }
            MissionKind::Escort { lead } => {
                let p = self.world.resource::<Plans>();
                let lead_unit = p.missions.get(lead).and_then(|l| l.legs.keys().filter_map(|i| self.unit(*i)).find(|x| x.alive && x.task != Task::ReturnToBase));
                if leg.stage == 0 { out.push(Command::SetRoe { unit: u.id, level: super::weapons::RoeLevel::Free }); leg.stage = 1; }
                match lead_unit {
                    Some(l) => { go(out, l.lat, l.lon, u.max_speed * 0.9); out.push(Command::SetAltitude { unit: u.id, alt: l.alt + 1000.0 }); }
                    None if u.home.is_some() => { out.push(Command::ReturnToBase { unit: u.id }); leg.stage = 2; }
                    None => leg.stage = 2,
                }
            }
            MissionKind::SeaPatrol { zone, asw } => {
                let spd = if *asw { ASW_SPEED } else { SEA_CRUISE }.min(u.max_speed);
                // Lot ED3 bis: in a polygon, the patrol goes from one corner to the next, at 60 % of
                // the way from the middle (inside the polygon when it is convex).
                let poly = self.world.resource::<super::shapes::Shapes>().missions.get(&m.id);
                let n = poly.map_or(4u8, |p| p.len().clamp(1, 255) as u8);
                let point = |w: u8| match poly {
                    Some(p) => { let (cl, co, _) = super::shapes::enclosing(p); let (vl, vo) = p[(w % n) as usize]; (cl + 0.6 * (vl - cl), co + 0.6 * (vo - co)) }
                    None => zone.at(math::PI * 0.5 * f64::from(w % 4), zone.radius * 0.6),
                };
                let (wl, wo) = point(leg.wp);
                let near = super::motion::distance(u.lat, u.lon, wl, wo) < WP_REACHED.min(zone.radius * 0.3);
                if near { leg.wp = (leg.wp + 1) % n; }
                if near || leg.stage == 0 || u.task == Task::Idle { let (wl, wo) = point(leg.wp); go(out, wl, wo, spd); leg.stage = 1; }
            }
            MissionKind::Recon { zone } => {
                if leg.stage == 0 { go(out, zone.lat, zone.lon, if air { AIR_TRANSIT } else { u.max_speed * 0.8 }); leg.stage = 1; leg.since = t; leg.wp = 0; return; }
                if leg.wp == 0 && self.in_zone(self.world.resource::<super::shapes::Shapes>().missions.get(&m.id), zone, u.lat, u.lon) { leg.wp = 1; leg.since = t; }
                if leg.wp == 1 && t.0.saturating_sub(leg.since.0) >= 10 * 60 * 100 {
                    if air && u.home.is_some() { out.push(Command::ReturnToBase { unit: u.id }); } else { out.push(Command::Stop { unit: u.id }); }
                    leg.stage = 2;
                    return;
                }
                if leg.wp == 1 && u.task == Task::Idle { let (l, o) = zone.at(u.hdg + 2.0, zone.radius * 0.5); go(out, l, o, u.max_speed * 0.5); }
            }
            MissionKind::GroundAttack { .. } | MissionKind::GroundDefend { .. } | MissionKind::GroundDelay { .. } => leg.stage = 2,
            MissionKind::Resupply { .. } => {}
        }
    }

    /// The ground units of a mission: as their formation when they are all of one, else one by one.
    fn steer_ground(&self, m: &MissionRec, units: &[Unit], legs: &mut BTreeMap<UnitId, Leg>, t: Tick, out: &mut Vec<Command>) {
        let ids: Vec<UnitId> = units.iter().map(|u| u.id).collect();
        let formation = self.world.resource::<super::Formations>().0.iter().position(|f| {
            let alive: Vec<UnitId> = f.units.iter().copied().filter(|i| self.unit(*i).is_some_and(|u| u.alive)).collect();
            !alive.is_empty() && alive.iter().all(|i| ids.contains(i)) && ids.iter().all(|i| alive.contains(i))
        }).map(|i| i as u32);
        let speed = units.iter().map(|u| u.max_speed).fold(f64::INFINITY, f64::min);
        let send = |out: &mut Vec<Command>, lat: f64, lon: f64| match formation {
            Some(f) => out.push(Command::FormationGoto { formation: f, lat, lon, speed }),
            None => for u in units { out.push(Command::Goto { unit: u.id, lat, lon, speed }); },
        };
        let stage = legs.values().map(|l| l.stage).min().unwrap_or(0);
        let inside = |z: &Zone| units.iter().all(|u| z.dist(u.lat, u.lon) <= z.radius.max(500.0));
        let set = |legs: &mut BTreeMap<UnitId, Leg>, s: u8| for l in legs.values_mut() { if l.stage != s { l.stage = s; l.since = t; } };
        match &m.kind {
            MissionKind::GroundAttack { zone } => {
                if stage == 0 { send(out, zone.lat, zone.lon); for u in units { out.push(Command::SetRoe { unit: u.id, level: super::weapons::RoeLevel::Free }); } set(legs, 1); }
                else if stage == 1 && inside(zone) { set(legs, 2); }
                else if stage == 1 && units.iter().all(|u| u.task == Task::Idle) && t.0 % 6000 == 80 { send(out, zone.lat, zone.lon); }
            }
            MissionKind::GroundDefend { zone } => {
                if stage == 0 { send(out, zone.lat, zone.lon); for u in units { out.push(Command::SetRoe { unit: u.id, level: super::weapons::RoeLevel::Free }); } set(legs, 1); }
            }
            MissionKind::GroundDelay { zone, fallback } => {
                if stage == 0 { send(out, zone.lat, zone.lon); for u in units { out.push(Command::SetRoe { unit: u.id, level: super::weapons::RoeLevel::Free }); } set(legs, 1); }
                else if stage == 1 {
                    // The enemy close by, as the side sees it: fall back.
                    let side = m.side;
                    let pics = self.world.resource::<super::sense::Pictures>();
                    let close = pics.0.get(&side).is_some_and(|p| p.confirmed().any(|tr| (tr.domain == LAND || tr.sensed == LAND)
                        && units.iter().any(|u| super::motion::distance(u.lat, u.lon, tr.lat, tr.lon) < 3000.0)));
                    if close { send(out, fallback.0, fallback.1); set(legs, 3); }
                }
            }
            MissionKind::Recon { zone } => {
                if stage == 0 { send(out, zone.lat, zone.lon); set(legs, 1); }
                else if stage == 1 && inside(zone) { set(legs, 4); }
                else if stage == 4 && legs.values().all(|l| t.0.saturating_sub(l.since.0) >= 10 * 60 * 100) { set(legs, 2); }
            }
            _ => set(legs, 2),
        }
    }
}
