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
//!
//! Lot P26, objective "neutraliser" (`ObjectiveKind::Neutralize`). Hypothesis (H, to be validated
//! by P): a hardened site hit by cruise missiles is more often put out of action than destroyed,
//! so "détruire" stays pending; "neutraliser" asks only that no enemy unit of the platforms in the
//! zone be in action (destroyed or out of action, `Engine::status`; damaged still counts as in
//! action). A site comes back into action when its repair ends, so the objective is judged on
//! the moment, with no `HOLD_S` hold (it is not a "tenir" kind): achieved for the phases, the
//! missions attached and the scenario events while the targets are down, pending again when one
//! is repaired; never decided for good before the end (not counted in the running score), and
//! achieved at the end if it is achieved at that moment.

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
    /// Lot P26 ("neutraliser"): no enemy unit of these platforms (any if empty) in the zone in
    /// action, i.e. each one destroyed or out of action (`Engine::status`). Appended last (save
    /// format 61). Judged on the moment: see `Engine::objective_decided_now`.
    Neutralize { zone: Zone, platforms: Vec<u32> },
    /// "interdire" with a tolerance (TA-07, P 24/12/2026): achieved while at most `allowed`
    /// enemy units of the domains are in the zone. Appended last (save format 62).
    DenyAtMost { zone: Zone, domains: u8, allowed: u32 },
}

impl ObjectiveKind {
    /// The zone of the objective, if it has one.
    pub fn zone(&self) -> Option<Zone> {
        match self {
            ObjectiveKind::Hold { zone } | ObjectiveKind::Take { zone } | ObjectiveKind::Deny { zone, .. } | ObjectiveKind::DenyAtMost { zone, .. }
            | ObjectiveKind::Destroy { zone, .. } | ObjectiveKind::Neutralize { zone, .. } => Some(*zone),
            ObjectiveKind::Protect { .. } | ObjectiveKind::Endure { .. } => None,
        }
    }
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
    /// Registry 48.13: "neutraliser" any enemy unit in the zone. Appended last (journal).
    Neutralize { zone: Zone },
    /// Registry 50.1: "interdire" with a tolerance of `allowed` enemy units. Appended last.
    DenyAtMost { zone: Zone, domains: u8, allowed: u32 },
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
            PlayerObjective::Neutralize { zone } => ObjectiveKind::Neutralize { zone, platforms: Vec::new() },
            PlayerObjective::DenyAtMost { zone, domains, allowed } => ObjectiveKind::DenyAtMost { zone, domains, allowed },
        }
    }
    /// Short code of the objective's name ("TENIR-2" in French data, codes stay English).
    pub fn code(self) -> &'static str {
        match self { PlayerObjective::Hold { .. } => "HOLD", PlayerObjective::Take { .. } => "TAKE", PlayerObjective::Deny { .. } | PlayerObjective::DenyAtMost { .. } => "DENY",
            PlayerObjective::Destroy { .. } => "DESTROY", PlayerObjective::Protect { .. } => "PROTECT", PlayerObjective::Endure { .. } => "ENDURE",
            PlayerObjective::Neutralize { .. } => "NEUTRALIZE" }
    }
}

/// Bit of an objective number that marks it as the player's own (it may remove it).
pub const PLAYER_OBJECTIVE: u32 = 0x0080_0000;

/// Registry 48.2: the new fields of an edited objective (`Command::EditObjective`); `None`
/// keeps a field. `value` and `phase` are always given.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObjectiveEdit {
    pub value: f64,
    pub phase: u32,
    /// New zone, for the kinds with one.
    pub zone: Option<Zone>,
    /// Tolerance of "interdire" (enemy units allowed in the zone).
    pub allowed: Option<u32>,
    /// Unit to protect, for a "protéger" objective with one unit.
    pub unit: Option<UnitId>,
    /// End of a "durer" objective.
    pub until: Option<Tick>,
}

/// Registry 48.3: progress of an objective in figures (`Engine::objective_progress`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ObjectiveProgress {
    /// Targets destroyed or out of action ("détruire", "neutraliser") or units alive
    /// ("protéger"): `done` of `total`.
    Count { done: u32, total: u32 },
    /// Enemy units in the zone against the number allowed; own ground units in it ("prendre");
    /// how long "tenir" and "interdire" have held so far (s, at most `HOLD_S`).
    Zone { enemies: u32, allowed: u32, own: Option<u32>, held_s: Option<f64> },
    /// Seconds left before the end of "durer".
    Time { left_s: f64 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Objective { pub id: u32, pub side: u8, pub name: String, pub kind: ObjectiveKind, pub value: f64, pub phase: u32 }

/// Point 27.39 (H, to be validated by P): how long a "tenir" or "interdire" objective must hold
/// without a break before it counts for the passage to the next phase and for the end on
/// objectives (s). It held at the first second on an empty zone, so that a phase passed at once.
pub const HOLD_S: f64 = 3600.0;
/// Longest wait on the ground of an aircraft held there (scenario delay, AI hold) once it is
/// assigned to an active mission: it scrambles and is ready within this time (s). 15 min until
/// 12/12/2026, 10 min by decision of P (point 25.9, mission « CAP-3 »).
pub const SCRAMBLE_S: f64 = 10.0 * 60.0;

/// Objectives held without a break and phase starts (point 27.39, saved from format 48).
#[derive(bevy_ecs::prelude::Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ObjectiveHolds {
    /// Since when each "tenir" or "interdire" objective has been achieved without a break.
    pub since: BTreeMap<u32, Tick>,
    /// When each side entered its current phase (absent: the start).
    pub phase_start: BTreeMap<u8, Tick>,
}

/// Referee's judgement of an objective now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status { Pending, Achieved, Failed }

/// Point 26.29: longest stay of an aircraft over the zone of a reconnaissance (s, H validated by P
/// on 05/12/2026); it goes home sooner at its fuel to go home.
pub const RECON_STATION_S: f64 = 2.0 * 3600.0;
/// Look of a ship or a ground unit in the zone of a reconnaissance (s).
pub const RECON_LOOK_S: f64 = 10.0 * 60.0;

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
    /// Reconnaissance of the zone: go and look (an aircraft until its fuel to go home,
    /// `RECON_STATION_S` at most for a manned one; others `RECON_LOOK_S`), then come back.
    Recon { zone: Zone },
    /// Resupply by transport aircraft (lot P10.98): from the base at `from` to the base at `to`
    /// (rad), the manifest in `logistics::Logistics`; `repeat`: rotations until cancelled.
    Resupply { from: (f64, f64), to: (f64, f64), repeat: bool },
    /// Airborne early warning (point 7.4 of the register, IA2.4): racetrack over the zone at an
    /// altitude, radar on. Appended last (saves keep their variant numbers).
    Aew { zone: Zone, alt: f64 },
    /// Air-to-air refuelling: tankers fly a racetrack over the zone at an altitude and give fuel
    /// to the aircraft of the missions that ask for it (`airlog`). Appended last.
    Tanker { zone: Zone, alt: f64 },
    /// Requirement F-30 (`navmissions`): the layers (ships, submarines, aircraft carrying mines)
    /// lay a field of `count` mines in the zone, one every `spacing` metres along their legs; done
    /// once the field is laid. Appended last.
    MineLay { zone: Zone, count: u32, spacing: f64 },
    /// Requirement F-30: the mine countermeasure vessels search the zone (a channel is drawn as a
    /// polygon zone) lane after lane, hunting (`sweep` false: slow, mines found then neutralised)
    /// or sweeping (`sweep` true: sweeps streamed), then neutralise the mines known in it; done
    /// once the zone is searched. Appended last.
    MineClear { zone: Zone, sweep: bool },
    /// Requirement F-30: a convoy gathers at `from`, then sails to `to` (radians; through the
    /// points of the mission's itinerary, if it has one) at a common speed of at most `speed`
    /// (m/s), its escorts screening it; done on arrival, failed once more than `loss_pct` % of
    /// its ships are lost. Appended last.
    Convoy { from: (f64, f64), to: (f64, f64), speed: f64, loss_pct: u8 },
    /// Electronic support (stand-off jamming): the aircraft fly a racetrack over the zone, or
    /// along a drawn axis (its two ends, rad; the zone is then the circle that holds it), at the
    /// altitude `alt` (m) and the speed `speed` (m/s; 0: patrol speed), and run their radar and
    /// communications jammers on station from `start` (a tick), or while a linked mission
    /// (`ew_linked`) is under way, until `stop`, when the mission ends. Appended last.
    EwSupport { zone: Zone, alt: f64, speed: f64, axis: Option<[(f64, f64); 2]>, start: Option<Tick>, stop: Option<Tick> },
    /// Requirement F-31 (`landmis`): screen. The ground units take posts spread along the line
    /// from `a` to `b` (rad), hold them and report the land contacts within `depth` (m) plus
    /// `landmis::WATCH` of the line; they fall back to `fallback` once there are `ratio` enemy land
    /// contacts or more per unit of the screen near them. Appended last.
    Screen { a: (f64, f64), b: (f64, f64), fallback: (f64, f64), depth: f64, ratio: f64 },
    /// Requirement F-31: fire support. The field and rocket artillery assigned serve first the
    /// calls for fire of the units of mission `mission` (same side), then those of the side's other
    /// ground units, within the rules of engagement in force; done when `mission` ends. Appended last.
    Support { mission: u32 },
}

impl MissionKind {
    pub fn zone(&self) -> Option<Zone> {
        match self {
            MissionKind::AirPatrol { zone, .. } | MissionKind::Sweep { zone, .. } | MissionKind::Strike { zone, .. } | MissionKind::Sead { zone, .. }
            | MissionKind::SeaPatrol { zone, .. } | MissionKind::GroundAttack { zone } | MissionKind::GroundDefend { zone }
            | MissionKind::GroundDelay { zone, .. } | MissionKind::Recon { zone } | MissionKind::Aew { zone, .. } | MissionKind::Tanker { zone, .. }
            | MissionKind::MineLay { zone, .. } | MissionKind::MineClear { zone, .. } | MissionKind::EwSupport { zone, .. } => Some(*zone),
            // Requirement F-31: the circle around the screen's line and depth.
            MissionKind::Screen { a, b, depth, .. } => {
                let (d, brg) = super::motion::distance_bearing(a.0, a.1, b.0, b.1);
                let (lat, lon) = super::motion::move_by(a.0, a.1, brg, d * 0.5);
                Some(Zone { lat, lon, radius: d * 0.5 + depth })
            }
            MissionKind::Escort { .. } | MissionKind::Resupply { .. } | MissionKind::Convoy { .. } | MissionKind::Support { .. } => None,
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
            MissionKind::Aew { .. } => "mk.aew", MissionKind::Tanker { .. } => "mk.tanker",
            MissionKind::MineLay { .. } => "mk.mine_lay", MissionKind::MineClear { sweep: false, .. } => "mk.mine_hunt",
            MissionKind::MineClear { sweep: true, .. } => "mk.mine_sweep", MissionKind::Convoy { .. } => "mk.convoy",
            MissionKind::EwSupport { .. } => "mk.ew_support",
            MissionKind::Screen { .. } => "mk.screen", MissionKind::Support { .. } => "mk.support",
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
            MissionKind::Aew { .. } => "AEW", MissionKind::Tanker { .. } => "AAR",
            MissionKind::MineLay { .. } => "MINE", MissionKind::MineClear { .. } => "MCM", MissionKind::Convoy { .. } => "CONVOY",
            MissionKind::EwSupport { .. } => "EWS",
            MissionKind::Screen { .. } => "SCREEN", MissionKind::Support { .. } => "SUPPORT",
        }
    }
    /// Registry 48.4: whether the zone of a mission of this kind can be moved under way
    /// (`Engine::set_mission_area`).
    pub fn zone_movable(&self) -> bool {
        matches!(self, MissionKind::AirPatrol { .. } | MissionKind::Sweep { .. } | MissionKind::Strike { .. } | MissionKind::Sead { .. } | MissionKind::SeaPatrol { .. }
            | MissionKind::GroundAttack { .. } | MissionKind::GroundDefend { .. } | MissionKind::GroundDelay { .. } | MissionKind::Recon { .. }
            | MissionKind::Aew { .. } | MissionKind::Tanker { .. } | MissionKind::EwSupport { axis: None, .. })
    }
    /// Missions that end by themselves (the others run until cancelled).
    fn ends(&self) -> bool { matches!(self, MissionKind::Sweep { .. } | MissionKind::Strike { .. } | MissionKind::Sead { .. } | MissionKind::Recon { .. } | MissionKind::GroundAttack { .. } | MissionKind::Escort { .. } | MissionKind::Resupply { repeat: false, .. }
        | MissionKind::MineLay { .. } | MissionKind::MineClear { .. } | MissionKind::Convoy { .. }) }
    /// Naval missions of requirement F-30 (`navmissions`), run by their own steps.
    pub fn naval(&self) -> bool { matches!(self, MissionKind::MineLay { .. } | MissionKind::MineClear { .. } | MissionKind::Convoy { .. }) }
}

/// State of a mission. `Waiting` (point 7.4): planned, its chain trigger (`MissionLinks::after`)
/// not fired yet; its units are held (aircraft on the ground at their base, the others stopped).
/// Appended last so that saves of format 37 and older keep their variant numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionState { Active, Done, Failed, Cancelled, Waiting }

/// Condition on mission A that starts a chained mission B (point 7.4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkOn {
    /// A accomplished.
    #[default]
    Done,
    /// A failed (all its units lost).
    Failed,
    /// A done or failed (not cancelled).
    Ended,
}

impl LinkOn {
    /// Whether a mission that ended in `state` fires the link.
    pub fn fired_by(self, state: MissionState) -> bool {
        matches!((self, state), (LinkOn::Done | LinkOn::Ended, MissionState::Done) | (LinkOn::Failed | LinkOn::Ended, MissionState::Failed))
    }
    /// Scenario key ("done", "failed", "ended").
    pub fn code(self) -> &'static str { match self { LinkOn::Done => "done", LinkOn::Failed => "failed", LinkOn::Ended => "ended" } }
}

/// Chain link (point 7.4): the mission starts `delay` after mission `mission` (same side) reaches
/// the condition `on`. With `take_units`, the units `mission` had at its end that are still alive
/// join this one (through `Command::AssignMission`, so order delays apply).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChainLink { pub mission: u32, pub on: LinkOn, pub delay: Tick, pub take_units: bool }

/// A coordination group name as carried by `Command::DefineCoordGroup`: UTF-8, cut at 32 bytes
/// on a character boundary, padded with zeros.
pub fn coord_name_bytes(name: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    let mut n = 0;
    for ch in name.trim().chars() {
        let l = ch.len_utf8();
        if n + l > 32 { break; }
        ch.encode_utf8(&mut out[n..n + l]);
        n += l;
    }
    out
}

/// The name carried by `coord_name_bytes`.
pub fn coord_name_str(b: &[u8; 32]) -> String {
    let end = b.iter().position(|&x| x == 0).unwrap_or(32);
    String::from_utf8_lossy(&b[..end]).into_owned()
}

/// Links of a mission to the others of its side (point 7.4), all optional and combinable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionLinks {
    /// Chain: wait for another mission (the mission is `Waiting` until then).
    pub after: Option<ChainLink>,
    /// Linked cancellation: cancelled when that mission fails or is cancelled.
    pub cancel_with: Option<u32>,
    /// Coordination group (`Engine::coord_group`): the strike and SEAD aircraft of the active
    /// missions of one group and side that leave together share one time on target.
    pub coord: Option<u32>,
}

impl MissionLinks {
    pub fn is_empty(&self) -> bool { self.after.is_none() && self.cancel_with.is_none() && self.coord.is_none() }
}

/// What happened to a mission through its links (point 7.4), for the log and the automatic stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionEventKind {
    /// The mission left `Waiting`: its chain fired (`by` the mission it waited for), or its chain
    /// link was taken off (`by` None).
    Started { by: Option<u32> },
    /// Cancelled because the mission `by` failed or was cancelled.
    LinkedCancel { by: u32 },
    /// Requirement F-30 (appended last): a minelaying mission ended with `mines` laid of `count`.
    FieldLaid { mines: u32, count: u32 },
    /// A mine clearance ended: `lanes` searched of `total`, `known` mines still known in the zone.
    AreaSearched { lanes: u32, total: u32, known: u32 },
    /// A convoy ended: `arrived` ships at the destination, `lost` of `ships`.
    ConvoyEnded { arrived: u32, lost: u32, ships: u32 },
    /// Lot V0d (F-41): ended because its objective was decided (achieved: done; failed:
    /// cancelled). Appended last.
    ObjectiveEnded { objective: u32, achieved: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionEvent { pub tick: Tick, pub mission: u32, pub kind: MissionEventKind }

/// A named coordination group of a side (point 7.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoordGroup { pub side: u8, pub name: String }

/// Where an assigned unit is in its mission.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Leg {
    /// 0 transit, 1 on station, 2 going home or finished, 4 strict release window.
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
    /// Links to other missions (point 7.4, format 38).
    pub links: MissionLinks,
    /// When the mission became active (None while waiting).
    pub started: Option<Tick>,
    /// When it ended (done, failed or cancelled).
    pub ended: Option<Tick>,
    /// Units it had when it ended, alive then (for a chained mission that takes them).
    pub last_units: Vec<UnitId>,
}

/// A mission as saved up to format 37 (before point 7.4).
#[derive(Clone, Debug, Deserialize)]
pub(crate) struct MissionRecV37 { id: u32, side: u8, name: String, kind: MissionKind, state: MissionState, created: Tick, legs: BTreeMap<UnitId, Leg>, had: u32 }

/// Plans as saved up to format 37.
#[derive(Clone, Debug, Default, Deserialize)]
pub(crate) struct PlansV37 {
    objectives: Vec<Objective>,
    phases: BTreeMap<u8, u32>,
    missions: BTreeMap<u32, MissionRecV37>,
    assigned: BTreeMap<UnitId, u32>,
    reflexes: super::reflexes::Reflexes,
}

impl From<PlansV37> for Plans {
    fn from(o: PlansV37) -> Plans {
        let missions = o.missions.into_iter().map(|(k, m)| {
            let ended = (m.state != MissionState::Active).then_some(m.created);
            (k, MissionRec { id: m.id, side: m.side, name: m.name, kind: m.kind, state: m.state, created: m.created, legs: m.legs, had: m.had,
                links: MissionLinks::default(), started: Some(m.created), ended, last_units: Vec::new() })
        }).collect();
        Plans { objectives: o.objectives, phases: o.phases, missions, assigned: o.assigned, reflexes: o.reflexes, ..Plans::default() }
    }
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
    /// Mission events of the links: starts, linked cancellations (point 7.4, format 38).
    pub events: Vec<MissionEvent>,
    /// Coordination groups by number (`side << 24 | n`).
    pub groups: BTreeMap<u32, CoordGroup>,
    /// Time on target of each coordination group, once set by its first departure.
    pub coord_tot: BTreeMap<u32, Tick>,
}

impl Plans {
    /// Bytes of the plans for the state fingerprint: the layout of format 37, then the data of
    /// the links (point 7.4) only once a mission has links or a link event happened, so that the
    /// fingerprints of scenarios without links stay those of before.
    pub(crate) fn fingerprint_bytes(&self) -> Vec<u8> {
        #[derive(Serialize)]
        struct Rec<'a> { id: u32, side: u8, name: &'a str, kind: &'a MissionKind, state: MissionState, created: Tick, legs: &'a BTreeMap<UnitId, Leg>, had: u32 }
        #[derive(Serialize)]
        struct Old<'a> { objectives: &'a [Objective], phases: &'a BTreeMap<u8, u32>, missions: BTreeMap<u32, Rec<'a>>, assigned: &'a BTreeMap<UnitId, u32>, reflexes: &'a super::reflexes::Reflexes }
        let missions = self.missions.iter().map(|(k, m)| (*k, Rec { id: m.id, side: m.side, name: &m.name, kind: &m.kind, state: m.state, created: m.created, legs: &m.legs, had: m.had })).collect();
        let mut out = bincode::serialize(&Old { objectives: &self.objectives, phases: &self.phases, missions, assigned: &self.assigned, reflexes: &self.reflexes }).expect("plans serialise");
        if !self.events.is_empty() || !self.groups.is_empty() || !self.coord_tot.is_empty() || self.missions.values().any(|m| !m.links.is_empty()) {
            let links: Vec<_> = self.missions.values().map(|m| (&m.links, m.started, m.ended, &m.last_units)).collect();
            out.extend(bincode::serialize(&(links, &self.events, &self.groups, &self.coord_tot)).expect("links serialise"));
        }
        out
    }

    pub fn is_empty(&self) -> bool { self.objectives.is_empty() && self.missions.is_empty() && self.reflexes.is_empty() }
    pub fn phase(&self, side: u8) -> u32 { self.phases.get(&side).copied().unwrap_or(1) }
}

/// Speeds of the missions (m/s): fast transit of aircraft, cruise of ships, patrol of submarine hunters.
pub const AIR_TRANSIT: f64 = 250.0;
/// TA-09 (H): how long (s) an aircraft at its strict release line keeps firing before it turns back.
pub const RELEASE_WINDOW_S: f64 = 120.0;

/// The zone of an electronic support flown along an axis: the circle centred on its middle that
/// reaches `EW_AXIS_MARGIN` beyond its ends.
pub fn axis_zone(a: (f64, f64), b: (f64, f64)) -> Zone {
    let (d, brg) = super::motion::distance_bearing(a.0, a.1, b.0, b.1);
    let (lat, lon) = super::motion::move_by(a.0, a.1, brg, d / 2.0);
    Zone { lat, lon, radius: d / 2.0 + EW_AXIS_MARGIN }
}
/// Margin of the zone of an axis beyond its ends (m, H): the turns of the racetrack.
pub const EW_AXIS_MARGIN: f64 = 5000.0;
/// Shortest axis of an electronic support (m, H): more than twice the distance a turning point
/// counts as reached.
pub const EW_AXIS_MIN: f64 = 10_000.0;

/// Turning points of the racetrack of an electronic support: the ends of its axis, or across
/// its zone as the other standing missions.
pub fn ew_track(zone: &Zone, axis: &Option<[(f64, f64); 2]>) -> ((f64, f64), (f64, f64)) {
    match axis { Some([a, b]) => (*a, *b), None => racetrack(zone) }
}

/// Turning points of the racetrack of a standing air mission (patrol, sweep, early warning,
/// tanker): across the zone, north-west (`leg.wp` 0) to south-east (1), at 60 % of its radius.
pub fn racetrack(zone: &Zone) -> ((f64, f64), (f64, f64)) {
    (zone.at(math::PI * 1.75, zone.radius * 0.6), zone.at(math::PI * 0.75, zone.radius * 0.6))
}

/// Registry 15.7: turning points of the racetrack of a standing air mission over its zone, and
/// inside its polygon when it has one (`shapes::polygon_racetrack`, along the polygon's longest
/// axis); the circle's racetrack otherwise. An electronic support flown along an axis keeps it.
pub fn track_in(zone: &Zone, poly: Option<&Vec<(f64, f64)>>) -> ((f64, f64), (f64, f64)) {
    poly.and_then(|p| super::shapes::polygon_racetrack(p)).unwrap_or_else(|| racetrack(zone))
}

impl Engine {
    /// Registry 15.7: the racetrack mission `m` flies (patrol, sweep, early warning, tanker,
    /// electronic support), in its polygon zone when it has one; None for the other kinds.
    pub fn mission_track(&self, m: &MissionRec) -> Option<((f64, f64), (f64, f64))> {
        let poly = self.world.resource::<super::shapes::Shapes>().missions.get(&m.id);
        match &m.kind {
            MissionKind::AirPatrol { zone, .. } | MissionKind::Sweep { zone, .. } | MissionKind::Aew { zone, .. } | MissionKind::Tanker { zone, .. } => Some(track_in(zone, poly)),
            MissionKind::EwSupport { axis: Some([a, b]), .. } => Some((*a, *b)),
            MissionKind::EwSupport { zone, axis: None, .. } => Some(track_in(zone, poly)),
            _ => None,
        }
    }
}
pub(crate) const AIR_PATROL: f64 = 220.0;
/// Registry 48.4: bounds of a mission zone's radius (m) and of a mission's altitude (m), as at
/// the creation of a mission in the interface (`Command::SetMissionArea`).
pub const AREA_RADIUS: (f64, f64) = (1000.0, 500_000.0);
pub const AREA_ALT: (f64, f64) = (30.0, 20_000.0);
/// Registry 46.2: an escort farther than this from its lead joins it (m), at the lead's speed plus
/// this margin (m/s), at least the fast transit; closer, it holds the lead's speed.
pub(crate) const ESCORT_CLOSE: f64 = 5000.0;
pub(crate) const ESCORT_CATCH_UP: f64 = 60.0;
const SEA_CRUISE: f64 = 9.0;
const ASW_SPEED: f64 = 5.0;
/// A waypoint is reached within this distance (m).
pub(crate) const WP_REACHED: f64 = 3000.0;

fn dom_index(bit: u8) -> usize { match bit { AIR => 0, SURFACE => 1, LAND => 2, SUBSURFACE => 3, _ => 0 } }

impl Engine {
    /// Define a mission at a side's headquarters. `id` must be new (the AI uses `side << 24 | n`;
    /// `next_mission_id` gives a free one).
    pub fn define_mission(&mut self, id: u32, side: u8, name: &str, kind: MissionKind) -> Result<(), String> {
        // Requirement F-31: a screen's line and a support's mission are checked.
        if kind.land() { self.check_land_kind(id, side, &kind)?; }
        let t = self.tick();
        let mut p = self.world.resource_mut::<Plans>();
        if p.missions.contains_key(&id) { return Err(format!("mission {id} already exists")); }
        p.missions.insert(id, MissionRec { id, side, name: name.into(), kind, state: MissionState::Active, created: t, legs: BTreeMap::new(), had: 0,
            links: MissionLinks::default(), started: Some(t), ended: None, last_units: Vec::new() });
        Ok(())
    }

    /// Set the links of a mission (point 7.4; `Command::SetMissionLinks`). The missions named
    /// must exist and be of the same side, a coordination group must be of the side
    /// (`side << 24 | n`), and no chain (`after`) nor linked cancellation (`cancel_with`) may loop
    /// back to the mission. State:
    /// - a chain link put on an active mission that has never had a unit makes it `Waiting` (a
    ///   mission just defined); on an active mission that has or had units it is refused, unless
    ///   it is the link it already has (an active chained mission never goes back to waiting);
    /// - taking the chain link off a waiting mission starts it at once;
    /// - an ended mission (done, failed, cancelled) is refused.
    pub fn set_mission_links(&mut self, id: u32, links: MissionLinks) -> Result<(), String> {
        let t = self.tick();
        let start = {
            let p = self.world.resource::<Plans>();
            let m = p.missions.get(&id).ok_or_else(|| format!("no mission {id}"))?;
            if !matches!(m.state, MissionState::Active | MissionState::Waiting) { return Err(format!("mission {} has ended", m.name)); }
            for r in links.after.map(|a| a.mission).into_iter().chain(links.cancel_with) {
                if r == id { return Err(format!("mission {} cannot be linked to itself", m.name)); }
                let o = p.missions.get(&r).ok_or_else(|| format!("mission {}: no mission {r}", m.name))?;
                if o.side != m.side { return Err(format!("mission {}: mission {} is of the other side", m.name, o.name)); }
            }
            if let Some(g) = links.coord && g >> 24 != u32::from(m.side) { return Err(format!("mission {}: coordination group {g} is not of its side", m.name)); }
            // Loops: follow the links of the others from the mission named.
            let loops = |first: Option<u32>, next: &dyn Fn(&MissionRec) -> Option<u32>| {
                let mut cur = first;
                for _ in 0..=p.missions.len() {
                    match cur { Some(c) if c == id => return true, Some(c) => cur = p.missions.get(&c).and_then(next), None => return false }
                }
                true
            };
            if loops(links.after.map(|a| a.mission), &|x| x.links.after.map(|a| a.mission)) { return Err(format!("mission {}: the chain loops back to it", m.name)); }
            if loops(links.cancel_with, &|x| x.links.cancel_with) { return Err(format!("mission {}: the linked cancellation loops back to it", m.name)); }
            match (m.state, links.after) {
                (MissionState::Active, Some(a)) if m.links.after != Some(a) => {
                    if m.had > 0 || !m.legs.is_empty() { return Err(format!("mission {} is active with units: it cannot wait for another", m.name)); }
                    false
                }
                (MissionState::Waiting, None) => true,
                _ => false,
            }
        };
        {
            let mut p = self.world.resource_mut::<Plans>();
            let m = p.missions.get_mut(&id).expect("checked");
            if m.state == MissionState::Active && links.after.is_some() && m.links.after != links.after { m.state = MissionState::Waiting; m.started = None; }
            m.links = links;
        }
        if start { self.start_mission(id, t, None); }
        Ok(())
    }

    /// Number of the coordination group `name` of a side, created if new (the names are for the
    /// interface; the simulation only knows the numbers).
    pub fn coord_group(&mut self, side: u8, name: &str) -> u32 {
        let base = u32::from(side) << 24;
        let mut p = self.world.resource_mut::<Plans>();
        if let Some((&g, _)) = p.groups.range(base..base + (1 << 24)).find(|(_, c)| c.name == name) { return g; }
        let g = p.groups.range(base..base + (1 << 24)).next_back().map_or(base + 1, |(g, _)| g + 1);
        p.groups.insert(g, CoordGroup { side, name: name.into() });
        g
    }

    /// Name of a coordination group, when it has one.
    pub fn coord_group_name(&self, group: u32) -> Option<&str> { self.world.resource::<Plans>().groups.get(&group).map(|c| c.name.as_str()) }

    /// Named coordination groups.
    pub fn coord_groups(&self) -> &BTreeMap<u32, CoordGroup> { &self.world.resource::<Plans>().groups }

    /// Time on target set for a coordination group by its first departure.
    pub fn coord_tot(&self, group: u32) -> Option<Tick> { self.world.resource::<Plans>().coord_tot.get(&group).copied() }

    /// Events of the mission links (starts, linked cancellations), oldest first.
    pub fn mission_events(&self) -> &[MissionEvent] { &self.world.resource::<Plans>().events }

    /// Whether the chain trigger of a waiting mission can still fire: the mission it waits for is
    /// still waiting or active, or has ended as the link asks. False for a mission not waiting.
    pub fn link_can_fire(&self, id: u32) -> bool {
        let p = self.world.resource::<Plans>();
        let Some(m) = p.missions.get(&id).filter(|m| m.state == MissionState::Waiting) else { return false };
        let Some(a) = m.links.after else { return true };
        p.missions.get(&a.mission).is_some_and(|x| matches!(x.state, MissionState::Active | MissionState::Waiting) || a.on.fired_by(x.state))
    }

    /// A waiting mission starts: its held aircraft may take off at once.
    pub(crate) fn start_mission(&mut self, id: u32, t: Tick, by: Option<u32>) {
        let units: Vec<UnitId> = {
            let mut p = self.world.resource_mut::<Plans>();
            let Some(m) = p.missions.get_mut(&id) else { return };
            m.state = MissionState::Active;
            m.started = Some(t);
            let u = m.legs.keys().copied().collect();
            p.events.push(MissionEvent { tick: t, mission: id, kind: MissionEventKind::Started { by } });
            u
        };
        for uid in units {
            if let Some(&e) = self.index.get(&uid) && let Some(mut u) = self.world.get_mut::<Unit>(e)
                && u.task == (Task::Grounded { until: super::decks::AWAITING }) { u.task = Task::Grounded { until: t }; }
        }
    }

    /// A unit joins a waiting mission: an aircraft on the ground at its base (or about to land
    /// there) stays on the ground, a ship or a ground unit stops; an aircraft in flight away from
    /// its base goes on with what it was doing.
    fn hold(&mut self, id: UnitId, t: Tick) {
        let Some(u) = self.unit(id) else { return };
        match u.motion {
            Motion::Air(_) => if let Some((la, lo, h)) = u.home {
                let down = matches!(u.task, Task::Grounded { .. }) || (super::motion::distance(u.lat, u.lon, la, lo) < 3000.0 && u.alt < h + 500.0);
                if down { self.exec(t, Command::HoldOnGround { unit: id, until: super::decks::AWAITING }); }
            },
            _ => { self.exec(t, Command::Stop { unit: id }); }
        }
    }

    /// Once a second, before the missions run (point 7.4): linked cancellations, then chain
    /// triggers, in mission order.
    fn run_links(&mut self, t: Tick) {
        if self.world.resource::<Plans>().missions.values().all(|m| m.links.is_empty()) { return; }
        // Linked cancellations, until none is left (a cancellation may cancel others).
        loop {
            let hit = {
                let p = self.world.resource::<Plans>();
                p.missions.values().filter(|m| matches!(m.state, MissionState::Active | MissionState::Waiting))
                    .find_map(|m| m.links.cancel_with.filter(|a| p.missions.get(a).is_some_and(|x| matches!(x.state, MissionState::Failed | MissionState::Cancelled))).map(|a| (m.id, a)))
            };
            let Some((b, a)) = hit else { break };
            self.cancel_mission(b);
            self.world.resource_mut::<Plans>().events.push(MissionEvent { tick: t, mission: b, kind: MissionEventKind::LinkedCancel { by: a } });
        }
        // Chains fired, their delay run out.
        let due: Vec<(u32, ChainLink)> = {
            let p = self.world.resource::<Plans>();
            p.missions.values().filter(|m| m.state == MissionState::Waiting).filter_map(|m| {
                let a = m.links.after?;
                let x = p.missions.get(&a.mission)?;
                (a.on.fired_by(x.state) && t.0 >= x.ended.unwrap_or(x.created).0.saturating_add(a.delay.0)).then_some((m.id, a))
            }).collect()
        };
        for (b, a) in due {
            self.start_mission(b, t, Some(a.mission));
            if !a.take_units { continue; }
            let (side, units) = {
                let p = self.world.resource::<Plans>();
                (p.missions[&b].side, p.missions[&a.mission].last_units.iter().copied().filter(|u| !p.assigned.contains_key(u)).collect::<Vec<_>>())
            };
            // Through the queue of the commanders' orders: with the order delay (lost when the unit
            // is out of reach), not journaled (a replay derives them again).
            for u in units {
                if self.unit(u).is_some_and(|x| x.alive && x.side == side) { self.submit_ai(side, Command::AssignMission { unit: u, mission: b }); }
            }
        }
    }

    /// Point 7.4: the strike and SEAD aircraft of the active missions of one coordination group
    /// leaving in the same second share one time on target, as those of one mission do (point
    /// 7.3); the group's time on target is kept, and aircraft leaving later aim at it while it is
    /// ahead (at 60 % to 100 % of transit speed).
    fn coordinate_groups(&mut self, t: Tick) {
        let groups: std::collections::BTreeSet<u32> = self.world.resource::<Plans>().missions.values()
            .filter(|m| m.state == MissionState::Active && matches!(m.kind, MissionKind::Strike { .. } | MissionKind::Sead { .. }))
            .filter_map(|m| m.links.coord).collect();
        for g in groups {
            let ms: Vec<MissionRec> = self.world.resource::<Plans>().missions.values()
                .filter(|m| m.state == MissionState::Active && m.links.coord == Some(g) && matches!(m.kind, MissionKind::Strike { .. } | MissionKind::Sead { .. }))
                .cloned().collect();
            // (mission, unit, distance to the zone's edge, top speed)
            let mut ready: Vec<(usize, UnitId, f64, f64)> = Vec::new();
            for (k, m) in ms.iter().enumerate() {
                let zone = self.air_leg(m.id, m.kind.zone().expect("strike or SEAD")).0;
                // Series 1: aircraft the planning still holds wait (7.14, 7.16).
                let gated = self.gated(m);
                for (id, _) in m.legs.iter().filter(|(_, l)| l.stage == 0) {
                    if gated.contains(id) { continue; }
                    let Some(u) = self.unit(*id).filter(|u| u.alive) else { continue };
                    if !matches!(u.motion, Motion::Air(_)) || matches!(u.task, Task::Grounded { .. }) || u.task == Task::ReturnToBase { continue; }
                    ready.push((k, u.id, (zone.dist(u.lat, u.lon) - zone.radius).max(0.0), u.max_speed));
                }
            }
            if ready.is_empty() { continue; }
            let transit = |v: f64| AIR_TRANSIT.min(v);
            let need = ready.iter().map(|&(k, _, d, v)| d / transit(v) + self.release_line(ms[k].id).map_or(0.0, |l| l.transit.seconds())).fold(0.0, f64::max);
            // Series 1 (7.14): a time on target chosen for the group comes first (past: full speed).
            let chosen = self.group_tot(g);
            let kept = chosen.or_else(|| self.world.resource::<Plans>().coord_tot.get(&g).copied().filter(|x| *x > t));
            let tot = match kept {
                Some(x) => x.0.saturating_sub(t.0) as f64 * crate::time::TICK_S,
                None => {
                    let at = Tick(t.0 + (need / crate::time::TICK_S).round() as u64);
                    self.world.resource_mut::<Plans>().coord_tot.insert(g, at);
                    need
                }
            };
            let mut orders = Vec::new();
            let mut legs: Vec<(u32, UnitId, Leg)> = Vec::new();
            let mut departures: Vec<(u8, String)> = Vec::new();
            for (k, id, d, v) in ready {
                let m = &ms[k];
                let (zone, alt, domains) = match &m.kind {
                    MissionKind::Strike { zone, domains, alt } => (*zone, *alt, *domains),
                    MissionKind::Sead { zone, alt } => (*zone, *alt, SURFACE | LAND),
                    _ => continue,
                };
                let remaining = tot - self.release_line(m.id).map_or(0.0, |l| l.transit.seconds());
                let spd = if remaining > 0.0 { (d / remaining).clamp(transit(v) * 0.6, transit(v)) } else { transit(v) };
                orders.push(Command::SetAltitude { unit: id, alt });
                orders.push(Command::SetRoe { unit: id, level: super::weapons::RoeLevel::Free });
                orders.push(Command::Goto { unit: id, lat: zone.lat, lon: zone.lon, speed: spd });
                let wp = m.legs[&id].wp;
                legs.push((m.id, id, Leg { stage: 1, since: t, wp, rounds: self.rounds_for(id, domains) }));
                // P, 21/12/2026 (TA-04): the departure, with the group's time on target, in the AI log.
                departures.push((m.side, note_msg("mis.strike_go_group", &[&id.0, &m.name, &((d / 1000.0).round() as i64), &((tot / 60.0).round() as i64)])));
            }
            for (side, text) in departures { self.note_mission(t, side, text); }
            {
                let mut p = self.world.resource_mut::<Plans>();
                for (mid, id, l) in legs { if let Some(x) = p.missions.get_mut(&mid).and_then(|m| m.legs.get_mut(&id)) { *x = l; } }
            }
            for c in orders { self.exec(t, c); }
        }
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

    /// Cancel a mission (active or waiting): its units stop where they are (aircraft go home;
    /// those held on the ground for a waiting mission stay there).
    pub fn cancel_mission(&mut self, id: u32) -> bool {
        let t = self.tick();
        let alive: Vec<UnitId> = self.world.resource::<Plans>().missions.get(&id).map(|m| m.legs.keys().copied().filter(|u| self.unit(*u).is_some_and(|x| x.alive)).collect()).unwrap_or_default();
        let units: Vec<UnitId> = {
            let mut p = self.world.resource_mut::<Plans>();
            let Some(m) = p.missions.get_mut(&id) else { return false };
            if !matches!(m.state, MissionState::Active | MissionState::Waiting) { return false; }
            m.state = MissionState::Cancelled;
            m.ended = Some(t);
            m.last_units = alive;
            let u: Vec<UnitId> = m.legs.keys().copied().collect();
            m.legs.clear();
            for id in &u { p.assigned.remove(id); }
            u
        };
        // Requirement F-30: the layers of a minelaying mission stop laying for it.
        if self.world.resource::<Plans>().missions.get(&id).is_some_and(|m| m.kind.naval()) { self.naval_end(id, &units); return true; }
        // Lot V0d: the jammers of a cancelled electronic support are switched off.
        if self.world.resource::<Plans>().missions.get(&id).is_some_and(|m| matches!(m.kind, MissionKind::EwSupport { .. })) { for u in &units { self.ew_release(*u, id); } }
        for id in units { self.release(id); }
        true
    }

    /// Registry 26.35 (g): an active or waiting ground mission (attack, defence, delay) takes a
    /// new ground kind and zone in place: same id and units, legs started again (the units are
    /// sent to the new zone), polygon zone dropped, name code changed ("ATK-12" → "DEF-12").
    pub fn retask_mission(&mut self, id: u32, kind: MissionKind) -> Result<(), String> {
        let ground = |k: &MissionKind| matches!(k, MissionKind::GroundAttack { .. } | MissionKind::GroundDefend { .. } | MissionKind::GroundDelay { .. });
        if !ground(&kind) { return Err("retask: a ground kind only".into()); }
        let t = self.tick();
        {
            let mut p = self.world.resource_mut::<Plans>();
            let m = p.missions.get_mut(&id).ok_or_else(|| format!("retask: no mission {id}"))?;
            if !matches!(m.state, MissionState::Active | MissionState::Waiting) || !ground(&m.kind) { return Err(format!("retask: mission {id} is not an open ground mission")); }
            let old = m.kind.code();
            if let Some(rest) = m.name.strip_prefix(old).and_then(|r| r.strip_prefix('-')) { m.name = format!("{}-{rest}", kind.code()); }
            m.kind = kind;
            for l in m.legs.values_mut() { l.stage = 0; l.since = t; }
        }
        self.world.resource_mut::<super::shapes::Shapes>().missions.remove(&id);
        Ok(())
    }

    /// Registry 48.5: mission `id` of `side` takes the polygon zone of mission `from` (same side;
    /// `id` open). Refused when `from` has no polygon (`Command::CopyMissionShape`).
    pub fn copy_mission_shape(&mut self, id: u32, side: u8, from: u32) -> Result<(), String> {
        {
            let p = self.world.resource::<Plans>();
            let m = p.missions.get(&id).ok_or_else(|| format!("shape: no mission {id}"))?;
            let f = p.missions.get(&from).ok_or_else(|| format!("shape: no mission {from}"))?;
            if m.side != side || f.side != side { return Err(format!("shape: missions {id} and {from} are not both of side {side}")); }
            if !matches!(m.state, MissionState::Active | MissionState::Waiting) { return Err(format!("shape: mission {id} has ended")); }
        }
        let poly = self.world.resource::<super::shapes::Shapes>().missions.get(&from).cloned().ok_or_else(|| format!("shape: mission {from} has no polygon"))?;
        self.world.resource_mut::<super::shapes::Shapes>().missions.insert(id, poly);
        Ok(())
    }

    /// Registry 48.4: move the zone (centre `lat`, `lon` in radians, `radius` in m) and/or change
    /// the altitude (`alt`, m) of an open mission of `side` (`Command::SetMissionArea`); a field
    /// left `None` keeps its value, the centre takes both coordinates. Bounds as at creation
    /// (`AREA_RADIUS`, `AREA_ALT`). Refused for another side's mission, an ended one, a kind
    /// without that field (escort, resupply, convoy, screen, fire support; the naval kinds, whose
    /// lanes are laid out once; an electronic support drawn along an axis keeps its zone) and when
    /// nothing changes.
    ///
    /// The units already assigned follow at their next steering decision: the legs in transit or
    /// on station start again (stage 0: they head for the new zone, the patrols for its new
    /// racetrack, a strike for its new centre); the aircraft still on their way or on station
    /// take the new altitude at once. A redrawn zone replaces the polygon of the mission, if it had
    /// one. A custom flight plan (point 7.12) is kept as the player made it: only the mission's
    /// zone and altitude change, its waypoints, their altitudes and the legs of the aircraft
    /// flying it are left alone (the player edits the plan, or resets it to the generated one,
    /// which then follows the new zone). A generated plan is derived from the mission each time,
    /// so it follows the new zone by itself.
    pub fn set_mission_area(&mut self, id: u32, side: u8, centre: Option<(f64, f64)>, radius: Option<f64>, alt: Option<f64>) -> Result<(), String> {
        let ok_alt = |a: f64| a.is_finite() && (AREA_ALT.0..=AREA_ALT.1).contains(&a);
        let ok_radius = |r: f64| r.is_finite() && (AREA_RADIUS.0..=AREA_RADIUS.1).contains(&r);
        if centre.is_some_and(|(la, lo)| !la.is_finite() || !lo.is_finite() || la.abs() > math::PI * 0.5) { return Err("area: centre out of bounds".into()); }
        if radius.is_some_and(|r| !ok_radius(r)) { return Err("area: radius out of bounds".into()); }
        if alt.is_some_and(|a| !ok_alt(a)) { return Err("area: altitude out of bounds".into()); }
        if centre.is_none() && radius.is_none() && alt.is_none() { return Err("area: nothing to change".into()); }
        let t = self.tick();
        let (kind, legs) = {
            let p = self.world.resource::<Plans>();
            let m = p.missions.get(&id).ok_or_else(|| format!("area: no mission {id}"))?;
            if m.side != side { return Err(format!("area: mission {id} is not of side {side}")); }
            if !matches!(m.state, MissionState::Active | MissionState::Waiting) { return Err(format!("area: mission {id} has ended")); }
            (m.kind, m.legs.clone())
        };
        let mut k = kind;
        let zone_moves = centre.is_some() || radius.is_some();
        {
            use MissionKind as K;
            let zone = match &mut k {
                K::AirPatrol { zone, .. } | K::Sweep { zone, .. } | K::Strike { zone, .. } | K::Sead { zone, .. } | K::SeaPatrol { zone, .. }
                | K::GroundAttack { zone } | K::GroundDefend { zone } | K::GroundDelay { zone, .. } | K::Recon { zone }
                | K::Aew { zone, .. } | K::Tanker { zone, .. } | K::EwSupport { zone, axis: None, .. } => Some(zone),
                _ => None,
            };
            match zone {
                Some(z) => {
                    if let Some((la, lo)) = centre { (z.lat, z.lon) = (la, if lo.abs() > math::PI { math::wrap_pi(lo) } else { lo }); }
                    if let Some(r) = radius { z.radius = r; }
                }
                None if zone_moves => return Err(format!("area: the zone of mission {id} cannot be moved")),
                None => {}
            }
            let height = match &mut k {
                K::AirPatrol { alt, .. } | K::Sweep { alt, .. } | K::Strike { alt, .. } | K::Sead { alt, .. }
                | K::Aew { alt, .. } | K::Tanker { alt, .. } | K::EwSupport { alt, .. } => Some(alt),
                _ => None,
            };
            match (height, alt) {
                (Some(h), Some(a)) => *h = a,
                (None, Some(_)) => return Err(format!("area: mission {id} has no altitude")),
                _ => {}
            }
        }
        if k == kind { return Err("area: nothing changes".into()); }
        self.world.resource_mut::<Plans>().missions.get_mut(&id).expect("checked").kind = k;
        if zone_moves { self.world.resource_mut::<super::shapes::Shapes>().missions.remove(&id); }
        // A custom flight plan steers its aircraft: kept as it is (see above).
        if self.custom_flight_plan(id).is_some() { return Ok(()); }
        let launchers: std::collections::BTreeSet<UnitId> = match k {
            MissionKind::Strike { domains, .. } => legs.keys().copied().filter(|u| self.is_strike_launcher(*u, domains)).collect(),
            MissionKind::Sead { .. } => legs.keys().copied().filter(|u| self.is_strike_launcher(*u, SURFACE | LAND)).collect(),
            _ => Default::default(),
        };
        let mut orders = Vec::new();
        let mut restart = Vec::new();
        for (uid, leg) in &legs {
            // Going home, egress, release window, launchers firing from where they are: left alone.
            if leg.stage > 1 || launchers.contains(uid) { continue; }
            let Some(u) = self.unit(*uid).filter(|u| u.alive) else { continue };
            if zone_moves { restart.push(*uid); }
            if let Some(a) = alt && matches!(u.motion, Motion::Air(_)) && !matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase) {
                orders.push(Command::SetAltitude { unit: *uid, alt: a });
            }
        }
        {
            let mut p = self.world.resource_mut::<Plans>();
            let m = p.missions.get_mut(&id).expect("checked");
            for uid in restart { if let Some(l) = m.legs.get_mut(&uid) { *l = Leg { stage: 0, since: t, wp: 0, rounds: l.rounds }; } }
        }
        for c in orders { self.exec(t, c); }
        Ok(())
    }

    pub fn missions(&self) -> &BTreeMap<u32, MissionRec> { &self.world.resource::<Plans>().missions }
    pub fn objectives(&self) -> &[Objective] { &self.world.resource::<Plans>().objectives }
    pub fn phase(&self, side: u8) -> u32 { self.world.resource::<Plans>().phase(side) }
    pub fn mission_of(&self, unit: UnitId) -> Option<u32> { self.world.resource::<Plans>().assigned.get(&unit).copied() }

    /// Point 27.24: the missions orders waiting in the queue will give units (scenario missions
    /// with `delay_min`, a player's orders on their way), the first one due for each unit.
    pub fn scheduled_missions(&self) -> BTreeMap<UnitId, u32> {
        let mut out = BTreeMap::new();
        for c in self.world.resource::<super::Orders>().pending.values() {
            if let super::Command::AssignMission { unit, mission } = *c { out.entry(unit).or_insert(mission); }
        }
        out
    }

    /// Registry 50.6: units that orders waiting in the queue will give the mission (scenario
    /// missions with `delay_min`), and when the first of them is due.
    pub fn mission_arrivals(&self, mission: u32) -> Option<(Tick, u32)> {
        let mut out: Option<(Tick, u32)> = None;
        for ((at, _), c) in self.world.resource::<super::Orders>().pending.iter() {
            if let super::Command::AssignMission { mission: m, .. } = *c && m == mission {
                out = Some(match out { Some((t0, n)) => (t0.min(*at), n + 1), None => (*at, 1) });
            }
        }
        out
    }

    pub fn add_objective(&mut self, o: Objective) -> Result<(), String> {
        let mut p = self.world.resource_mut::<Plans>();
        if p.objectives.iter().any(|x| x.id == o.id) { return Err(format!("objective {} already exists", o.id)); }
        p.objectives.push(o);
        Ok(())
    }

    /// Registry 48.2 (`Command::EditObjective`): change the value, the phase and the zone (or the
    /// unit to protect, the tolerance of "interdire", the end of "durer") of an objective of
    /// `side`. The objective keeps its kind; a "interdire" given a tolerance above zero takes
    /// its tolerant form (`DenyAtMost`), the same objective for the player. Refused (nothing
    /// changes) for an unknown objective, another side's, a value out of 0..=1000, a zone out
    /// of range (radius 0..=500 km) or a field the kind has no use for. A new zone drops the
    /// polygon drawn for the objective and restarts the hold of "tenir" and "interdire".
    pub(crate) fn edit_objective(&mut self, id: u32, side: u8, e: &ObjectiveEdit) -> Result<(), String> {
        let Some(o) = self.objectives().iter().find(|o| o.id == id).cloned() else { return Err(format!("no objective {id}")) };
        if o.side != side { return Err(format!("objective {id} is not of side {side}")); }
        if !e.value.is_finite() || !(0.0..=1000.0).contains(&e.value) { return Err("value out of range".into()); }
        if let Some(z) = e.zone && !(z.lat.is_finite() && z.lon.is_finite() && z.lat.abs() <= std::f64::consts::FRAC_PI_2 && z.lon.abs() <= std::f64::consts::PI
            && z.radius.is_finite() && z.radius > 0.0 && z.radius <= 500_000.0) { return Err("zone out of range".into()); }
        let mut kind = o.kind.clone();
        let zoned = match &mut kind {
            ObjectiveKind::Hold { zone } | ObjectiveKind::Take { zone } | ObjectiveKind::Deny { zone, .. } | ObjectiveKind::DenyAtMost { zone, .. }
            | ObjectiveKind::Destroy { zone, .. } | ObjectiveKind::Neutralize { zone, .. } => { if let Some(z) = e.zone { *zone = z; } true }
            _ => false,
        };
        if e.zone.is_some() && !zoned { return Err("this objective has no zone".into()); }
        if let Some(n) = e.allowed {
            kind = match kind {
                ObjectiveKind::Deny { zone, domains } if n == 0 => ObjectiveKind::Deny { zone, domains },
                ObjectiveKind::Deny { zone, domains } | ObjectiveKind::DenyAtMost { zone, domains, .. } => ObjectiveKind::DenyAtMost { zone, domains, allowed: n },
                _ => return Err("a tolerance is only for \"interdire\"".into()),
            };
        }
        if let Some(u) = e.unit {
            let ObjectiveKind::Protect { units } = &mut kind else { return Err("a unit is only for \"protéger\"".into()) };
            if units.len() > 1 { return Err("this objective protects several units".into()); }
            if !self.unit(u).is_some_and(|x| x.alive && x.side == side) { return Err("not an own unit".into()); }
            *units = vec![u];
        }
        if let Some(until) = e.until {
            let ObjectiveKind::Endure { until: x } = &mut kind else { return Err("an end is only for \"durer\"".into()) };
            if until <= self.tick() { return Err("end in the past".into()); }
            *x = until;
        }
        let moved = e.zone.is_some_and(|z| match &o.kind {
            ObjectiveKind::Hold { zone } | ObjectiveKind::Take { zone } | ObjectiveKind::Deny { zone, .. } | ObjectiveKind::DenyAtMost { zone, .. }
            | ObjectiveKind::Destroy { zone, .. } | ObjectiveKind::Neutralize { zone, .. } => *zone != z,
            _ => false,
        });
        {
            let mut p = self.world.resource_mut::<Plans>();
            let x = p.objectives.iter_mut().find(|x| x.id == id).expect("found above");
            x.kind = kind;
            x.value = e.value;
            x.phase = e.phase;
        }
        if moved {
            self.world.resource_mut::<super::shapes::Shapes>().objectives.remove(&id);
            self.world.resource_mut::<ObjectiveHolds>().since.remove(&id);
        }
        Ok(())
    }

    /// Registry 48.3: progress of an objective in figures, read from the truth like the
    /// referee's judgement (`objective_status`). Nothing is changed.
    pub fn objective_progress(&self, o: &Objective) -> ObjectiveProgress {
        let units = self.units();
        let poly = self.world.resource::<super::shapes::Shapes>().objectives.get(&o.id);
        let zin = |zone: &Zone, u: &Unit| self.in_zone(poly, zone, u.lat, u.lon);
        let enemy = |u: &&Unit| super::foes(u.side, o.side);
        let count = |it: &mut dyn Iterator<Item = bool>| it.fold((0u32, 0u32), |(d, n), x| (d + u32::from(x), n + 1));
        let held = || {
            if !Self::is_hold_kind(o) { return None; }
            let h = self.world.resource::<ObjectiveHolds>();
            let s = h.since.get(&o.id).map_or(0.0, |since| {
                let from = if o.phase == self.phase(o.side) { (*since).max(h.phase_start.get(&o.side).copied().unwrap_or(Tick(0))) } else { *since };
                self.tick().0.saturating_sub(from.0) as f64 * crate::time::TICK_S
            });
            Some(s.min(HOLD_S))
        };
        let inside = |zone: &Zone, f: &dyn Fn(&Unit) -> bool| units.iter().filter(|u| u.alive).filter(enemy).filter(|u| f(u) && zin(zone, u)).count() as u32;
        let ground = |u: &Unit| matches!(u.motion, Motion::Ground(_));
        match &o.kind {
            ObjectiveKind::Hold { zone } => ObjectiveProgress::Zone { enemies: inside(zone, &ground), allowed: 0, own: None, held_s: held() },
            ObjectiveKind::Take { zone } => {
                let own = units.iter().filter(|u| u.alive && u.side == o.side && ground(u) && zin(zone, u)).count() as u32;
                ObjectiveProgress::Zone { enemies: inside(zone, &ground), allowed: 0, own: Some(own), held_s: None }
            }
            ObjectiveKind::Deny { zone, domains } => ObjectiveProgress::Zone { enemies: inside(zone, &|u| super::sense::domain_of(u) & domains != 0), allowed: 0, own: None, held_s: held() },
            ObjectiveKind::DenyAtMost { zone, domains, allowed } => ObjectiveProgress::Zone { enemies: inside(zone, &|u| super::sense::domain_of(u) & domains != 0), allowed: *allowed, own: None, held_s: held() },
            ObjectiveKind::Destroy { zone, platforms } => {
                let (done, total) = count(&mut units.iter().filter(enemy).filter(|u| (platforms.is_empty() || platforms.contains(&u.platform)) && zin(zone, u)).map(|u| !u.alive));
                ObjectiveProgress::Count { done, total }
            }
            ObjectiveKind::Neutralize { zone, platforms } => {
                let (done, total) = count(&mut units.iter().filter(enemy).filter(|u| (platforms.is_empty() || platforms.contains(&u.platform)) && zin(zone, u))
                    .map(|u| !matches!(self.status(u.id), Some(super::damage::Status::Operational | super::damage::Status::Damaged))));
                ObjectiveProgress::Count { done, total }
            }
            ObjectiveKind::Protect { units: list } => {
                let (done, total) = count(&mut list.iter().map(|id| self.unit(*id).is_some_and(|u| u.alive)));
                ObjectiveProgress::Count { done, total }
            }
            ObjectiveKind::Endure { until } => ObjectiveProgress::Time { left_s: until.0.saturating_sub(self.tick().0) as f64 * crate::time::TICK_S },
        }
    }

    /// `Command::AssignMission` / `LeaveMission`.
    pub(crate) fn assign(&mut self, unit: UnitId, mission: Option<u32>) -> bool {
        let Some(u) = self.unit(unit).filter(|u| u.alive) else { return false };
        let t = self.tick();
        // Point 7.4: a unit may join a waiting mission; it is then held until the mission starts.
        let mut waiting = false;
        if let Some(mid) = mission {
            let Some((m, ground_hold)) = self.world.resource::<Plans>().missions.get(&mid).filter(|m| m.side == u.side).map(|m| (m.state, matches!(m.kind, MissionKind::GroundDefend { .. } | MissionKind::GroundDelay { .. } | MissionKind::Screen { .. }))) else { return false };
            if !matches!(m, MissionState::Active | MissionState::Waiting) { return false; }
            // P, 20/12/2026 (TA-02): an aircraft does not hold, delay or screen ground (three F-16
            // were put on a ground defence and stayed there): the order is refused.
            if ground_hold && matches!(u.motion, Motion::Air(_)) { return false; }
            // P, 20/12/2026 (TA-02): only a tanker flies a tanker mission (an E-3 was given one).
            if self.missions().get(&mid).is_some_and(|m| matches!(m.kind, MissionKind::Tanker { .. })) && !self.is_tanker(unit) { return false; }
            waiting = m == MissionState::Waiting;
        }
        // An aircraft held on the ground scrambles: ready within `SCRAMBLE_S` at most.
        if mission.is_some() && !waiting && let (Motion::Air(_), Task::Grounded { until }) = (u.motion, u.task) && let Some(&e) = self.index.get(&unit) {
            let soon = Tick(t.0 + (SCRAMBLE_S / crate::time::TICK_S) as u64);
            if until > soon && let Some(mut x) = self.world.get_mut::<Unit>(e) { x.task = Task::Grounded { until: soon }; }
        }
        // Lot V0d: a unit taken from an electronic support switches its jammers off.
        let old_ew = self.mission_of(unit).filter(|o| Some(*o) != mission && self.missions().get(o).is_some_and(|m| matches!(m.kind, MissionKind::EwSupport { .. })));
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
        if let Some(o) = old_ew { self.ew_release(unit, o); }
        if waiting { self.hold(unit, t); }
        // Series 1 (7.14, 7.16): an aircraft joining a planned mission waits on the ground for its release.
        if let Some(mid) = mission && !waiting { self.plan_hold(unit, mid, t); }
        true
    }

    /// Registry 27.3, `Command::StayOnGround`: an aircraft with a base leaves its mission and drops
    /// its patrol or transit; in the air it goes home, where it then stays (`motion::advance_air`).
    pub(crate) fn stay_on_ground(&mut self, unit: UnitId) -> bool {
        let Some(u) = self.unit(unit).filter(|u| u.alive && matches!(u.motion, Motion::Air(_)) && u.home.is_some()) else { return false };
        if self.world.resource::<Plans>().assigned.contains_key(&unit) { self.assign(unit, None); }
        let Some(&e) = self.index.get(&unit) else { return false };
        let mut x = self.world.get_mut::<Unit>(e).expect("indexed");
        x.mission = super::Mission::None;
        if !matches!(u.task, Task::Grounded { .. }) { x.task = Task::ReturnToBase; }
        true
    }

    /// Registry 27.3, `Command::TakeOff`: an aircraft on the ground takes off when its turnaround is
    /// over and a runway of its base is in action, then circles over the base (a transit to it).
    /// One kept on the ground for an order (flight deck, `decks::AWAITING`) goes now.
    pub(crate) fn take_off(&mut self, unit: UnitId, t: Tick) -> bool {
        let Some(u) = self.unit(unit).filter(|u| u.alive && matches!(u.motion, Motion::Air(_))) else { return false };
        let (Task::Grounded { until }, Some((hl, hn, _))) = (u.task, u.home) else { return false };
        let Some(&e) = self.index.get(&unit) else { return false };
        let mut x = self.world.get_mut::<Unit>(e).expect("indexed");
        let speed = AIR_PATROL.min(u.max_speed);
        x.mission = super::Mission::Transit { lat: hl, lon: hn, speed };
        x.cmd_spd = speed;
        if until == super::decks::AWAITING { x.task = Task::Grounded { until: t }; }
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
        // Registry 26.28 (b): an attack helicopter fights land targets through its ground kit
        // (lot P10.107), not through launchers; its rounds count too (a Ka-52 sent on a strike
        // went home at once, "spent", and never fought).
        let kit = if domains & LAND != 0 && self.unit(unit).is_some_and(|u| matches!(u.motion, Motion::Air(_))) {
            self.vehicle(unit).map_or(0, |v| v.guns.iter().map(|g| g.rounds()).sum::<u32>())
        } else { 0 };
        kit + self.launcher_rounds_for(unit, domains)
    }

    fn launcher_rounds_for(&self, unit: UnitId, domains: u8) -> u32 {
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
        let enemy = |u: &&Unit| u.alive && super::foes(u.side, o.side);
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
            ObjectiveKind::DenyAtMost { zone, domains, allowed } => {
                let n = units.iter().filter(enemy).filter(|u| super::sense::domain_of(u) & domains != 0 && zin(zone, u.lat, u.lon)).count();
                if n as u64 > u64::from(*allowed) { Status::Pending } else { Status::Achieved }
            }
            ObjectiveKind::Destroy { zone, platforms } => {
                let left = units.iter().filter(enemy).any(|u| (platforms.is_empty() || platforms.contains(&u.platform)) && zin(zone, u.lat, u.lon));
                if left { Status::Pending } else { Status::Achieved }
            }
            ObjectiveKind::Protect { units: list } => {
                if list.iter().all(|id| self.unit(*id).is_some_and(|u| u.alive)) { Status::Achieved } else { Status::Failed }
            }
            ObjectiveKind::Endure { until } => if self.tick() >= *until { Status::Achieved } else { Status::Pending },
            ObjectiveKind::Neutralize { zone, platforms } => {
                // Lot P26: a unit counts while in action (operational or merely damaged); one
                // destroyed or out of action (repair under way, vehicle immobilised or disarmed)
                // does not.
                let left = units.iter().filter(enemy).any(|u| (platforms.is_empty() || platforms.contains(&u.platform)) && zin(zone, u.lat, u.lon)
                    && matches!(self.status(u.id), Some(super::damage::Status::Operational | super::damage::Status::Damaged)));
                if left { Status::Pending } else { Status::Achieved }
            }
        }
    }

    /// Objectives "tenir" and "interdire" judged on the state of the moment (point 27.39).
    pub fn is_hold_kind(o: &Objective) -> bool { matches!(o.kind, ObjectiveKind::Hold { .. } | ObjectiveKind::Deny { .. } | ObjectiveKind::DenyAtMost { .. }) }

    /// Point 27.39: the objective achieved for the phases and the end on objectives. A "tenir" or
    /// "interdire" one must have held for `HOLD_S` without a break, counted in its own phase
    /// (not before it is reached, and from the start of the phase when it is the current one);
    /// the others are judged on the moment.
    pub fn objective_held(&self, o: &Objective) -> bool {
        if !Self::is_hold_kind(o) { return self.objective_status(o) == Status::Achieved; }
        let ph = self.phase(o.side);
        if o.phase > ph { return false; }
        let h = self.world.resource::<ObjectiveHolds>();
        let Some(&since) = h.since.get(&o.id) else { return false };
        let from = if o.phase == ph { since.max(h.phase_start.get(&o.side).copied().unwrap_or(Tick(0))) } else { since };
        (self.tick().0.saturating_sub(from.0) as f64) * crate::time::TICK_S >= HOLD_S
    }

    /// Decision of P of 08/12/2026: one rule for an objective decided while the simulation runs,
    /// shared by the missions attached to it (F-41), the scenario events (F-132) and the end on
    /// objectives (point 27.40). A "tenir" or "interdire" objective is achieved once held for
    /// `HOLD_S` without a break (`objective_held`), and pending before; the others as the referee
    /// judges them on the moment (`objective_verdict`, not the last one).
    ///
    /// Lot P26 (H, to be validated by P): a "neutraliser" objective is judged on the moment,
    /// without the `HOLD_S` hold of "tenir": it is achieved here as long as every target is out of
    /// action, and pending again once one is back in action at the end of its repair (missions
    /// attached to it are then released, events fire, condition A counts it). It is never
    /// decided for good before the end (`objective_verdict`, not the last one: pending, so the
    /// running score does not count it); at the end it is achieved if achieved at that moment.
    pub fn objective_decided_now(&self, o: &Objective) -> Status {
        if Self::is_hold_kind(o) { return if self.objective_held(o) { Status::Achieved } else { Status::Pending }; }
        if matches!(o.kind, ObjectiveKind::Neutralize { .. }) { return self.objective_status(o); }
        self.objective_verdict(o, false)
    }

    /// Once a second: since when the "tenir" and "interdire" objectives hold (point 27.39).
    fn update_holds(&mut self, t: Tick) {
        let objs: Vec<(u32, bool)> = self.world.resource::<Plans>().objectives.iter().filter(|o| Self::is_hold_kind(o))
            .map(|o| (o.id, self.objective_status(o) == Status::Achieved)).collect();
        if objs.is_empty() { return; }
        let mut h = self.world.resource_mut::<ObjectiveHolds>();
        for (id, ok) in objs {
            if ok { h.since.entry(id).or_insert(t); } else { h.since.remove(&id); }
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
        // Phases: a side moves on when every objective of its phase is achieved ("tenir" and
        // "interdire" held for `HOLD_S`, point 27.39).
        self.update_holds(t);
        let objs = self.world.resource::<Plans>().objectives.clone();
        let mut sides: Vec<u8> = objs.iter().map(|o| o.side).collect();
        sides.sort_unstable();
        sides.dedup();
        for side in sides {
            let ph = self.phase(side);
            let cur: Vec<&Objective> = objs.iter().filter(|o| o.side == side && o.phase == ph).collect();
            let later = objs.iter().any(|o| o.side == side && o.phase > ph);
            if later && !cur.is_empty() && cur.iter().all(|o| self.objective_held(o)) {
                self.world.resource_mut::<Plans>().phases.insert(side, ph + 1);
                self.world.resource_mut::<ObjectiveHolds>().phase_start.insert(side, t);
            }
        }
        // Lot V0d (F-41): missions attached to a decided objective.
        self.run_objective_links(t);
        // Point 7.4: links (cancellations, chains), then the coordination groups.
        self.run_links(t);
        // Series 1: holds and releases of the planned missions' aircraft.
        self.run_strike_plans(t);
        self.coordinate_groups(t);
        let ids: Vec<u32> = self.world.resource::<Plans>().missions.iter().filter(|(_, m)| m.state == MissionState::Active).map(|(id, _)| *id).collect();
        for id in ids { self.run_mission(id, t); }
        // Lot V0d: jammers of the electronic support missions.
        self.run_ew_support(t);
    }

    fn run_mission(&mut self, id: u32, t: Tick) {
        let m = self.world.resource::<Plans>().missions[&id].clone();
        let mut legs = m.legs.clone();
        // Units lost leave the mission.
        legs.retain(|uid, _| self.unit(*uid).is_some_and(|u| u.alive));
        let mut orders: Vec<Command> = Vec::new();
        let lost: std::collections::BTreeSet<UnitId> = self.world.resource::<super::linkloss::LinkLoss>().lost.keys().copied().collect();
        // Series 1 (7.15): ships, submarines and ground units with long-range weapons in a strike or
        // SEAD fire from where they are, at the time that brings their rounds on target.
        let launchers: std::collections::BTreeSet<UnitId> = match &m.kind {
            MissionKind::Strike { domains, .. } => legs.keys().copied().filter(|u| self.is_strike_launcher(*u, *domains)).collect(),
            MissionKind::Sead { .. } => legs.keys().copied().filter(|u| self.is_strike_launcher(*u, SURFACE | LAND)).collect(),
            _ => Default::default(),
        };
        if !launchers.is_empty() { self.run_launchers(&m, &mut legs, &launchers, t); }
        let ground: Vec<Unit> = legs.keys().filter(|i| !launchers.contains(i)).filter_map(|i| self.unit(*i)).filter(|u| matches!(u.motion, Motion::Ground(_))).collect();
        let mut naval_end = None;
        if let MissionKind::Resupply { .. } = m.kind {
            // Lot P10.98: transport aircraft carrying the mission's manifest between two bases.
            for (uid, leg) in legs.iter_mut() { self.resupply_step(id, m.kind, *uid, leg, t, &mut orders); }
        } else if m.kind.naval() {
            // Requirement F-30: mine laying, mine clearance, convoy (`navmissions`).
            if !legs.is_empty() { naval_end = self.naval_step(&m, &mut legs, t); }
        } else if m.kind.land() {
            // Requirement F-31: screen and fire support (`landmis`).
            if !legs.is_empty() { self.land_step(&m, &mut legs, t, &mut orders); }
        } else {
            // Series 1 (7.14, 7.16): aircraft the planning still holds do not leave.
            let gated = self.gated(&m);
            let computed = self.coordinate_strike(&m, &mut legs, t, &mut orders, &gated);
            if let Some(x) = computed && !launchers.is_empty() { self.note_strike_tot(id, x); }
            for (uid, leg) in legs.iter_mut() {
                if launchers.contains(uid) || gated.contains(uid) || lost.contains(uid) { continue; }
                let u = self.unit(*uid).expect("alive");
                if matches!(u.motion, Motion::Ground(_)) { continue; }
                self.steer(&m, &u, leg, t, &mut orders);
            }
            self.tot_trim(&m, &legs, t, &mut orders);
            // P, 21/12/2026 (TA-04): departures and returns of a strike's aircraft go to the AI log.
            self.note_strike_legs(&m, &legs, t);
        }
        if !ground.is_empty() && !m.kind.naval() && !m.kind.land() { self.steer_ground(&m, &ground, &mut legs, t, &mut orders); }
        // Registry 27.7a: a drone without its operator link takes no order from its mission.
        orders.retain(|c| !lost.contains(&c.unit()));
        for c in orders { self.exec(t, c); }
        // H: the abstract turn is instantaneous, after the release cycle so that
        // launcher arcs are checked on the inbound heading.
        if self.release_line(m.id).is_some() && let Some(zone) = m.kind.zone() {
            for (&uid, leg) in &legs {
                if leg.stage == 2 && m.legs.get(&uid).is_some_and(|l| l.stage == super::strikes::RELEASING)
                    && let Some(&entity) = self.index.get(&uid) && let Some(mut u) = self.world.get_mut::<Unit>(entity) {
                    u.hdg = crate::math::wrap_tau(super::motion::distance_bearing(u.lat, u.lon, zone.lat, zone.lon).1 + crate::math::PI);
                }
            }
        }
        // Judge the mission.
        let lead_over = if let MissionKind::Escort { lead } = m.kind {
            self.world.resource::<Plans>().missions.get(&lead).is_none_or(|l| l.state != MissionState::Active)
        } else if let MissionKind::Support { mission } = m.kind {
            // Requirement F-31: a support mission ends with the mission it supports.
            self.world.resource::<Plans>().missions.get(&mission).is_none_or(|l| !matches!(l.state, MissionState::Active | MissionState::Waiting))
        } else { false };
        // Lot V0d: an electronic support ends at its stop time, or with its linked missions.
        let ew_over = if m.had > 0 && legs.is_empty() { None } else { self.ew_over(&m, t) };
        let state = if m.had > 0 && legs.is_empty() { Some(MissionState::Failed) }
            else if let Some((s, _)) = naval_end { Some(s) }
            else if m.kind.naval() { None }
            else if ew_over.is_some() { Some(MissionState::Done) }
            else if lead_over || (m.kind.ends() && !legs.is_empty() && legs.values().all(|l| l.stage == 2)) {
                // Registry 27.4: a strike (or SEAD) whose units came home without a shot at its
                // targets has failed, not succeeded.
                if !lead_over && self.strike_unfired(&m, &legs) { Some(MissionState::Failed) } else { Some(MissionState::Done) }
            }
            else { None };
        let released: Vec<UnitId> = if state.is_some() { legs.keys().copied().collect() } else { Vec::new() };
        {
            let mut p = self.world.resource_mut::<Plans>();
            let rec = p.missions.get_mut(&id).expect("listed");
            rec.legs = legs;
            if let Some(s) = state { rec.state = s; rec.ended = Some(t); rec.last_units = rec.legs.keys().copied().collect(); rec.legs.clear(); }
            let gone: Vec<UnitId> = p.assigned.iter().filter(|(_, mid)| **mid == id).map(|(u, _)| *u)
                .filter(|u| state.is_some() || !p.missions[&id].legs.contains_key(u)).collect();
            for u in gone { p.assigned.remove(&u); }
        }
        // P, 21/12/2026 (TA-04): how a strike or SEAD ended, in the AI log.
        if let Some(st) = state && matches!(m.kind, MissionKind::Strike { .. } | MissionKind::Sead { .. }) {
            let key = if st == MissionState::Done { "mis.strike_done" } else if m.had > 0 && released.is_empty() { "mis.strike_lost" } else { "mis.strike_failed" };
            self.note_mission(t, m.side, note_msg(key, &[&m.name]));
        }
        if matches!(m.kind, MissionKind::EwSupport { .. }) && state.is_some() { for u in &released { self.ew_release(*u, id); } }
        if let Some(key) = ew_over { self.ew_note_end(t, &m, key); }
        if lead_over || ew_over.is_some() { for u in &released { self.release(*u); } }
        // Requirement F-30: a naval mission that ends stops its units and logs its outcome.
        if m.kind.naval() && state.is_some() {
            let ev = match naval_end {
                Some((_, ev)) => ev,
                None => self.naval_lost_event(&m),
            };
            self.world.resource_mut::<Plans>().events.push(MissionEvent { tick: t, mission: id, kind: ev });
            self.naval_end(id, &released);
        }
    }

    /// The scenario retained a fixed mount omitted from an aircraft configuration.
    pub fn note_fixed_mount(&mut self, unit: UnitId, name: &str, count: u32) {
        if let Some(u) = self.unit(unit) {
            self.note_mission(self.tick(), u.side, note_msg("mis.fixed_mount", &[&unit.0, &name, &count]));
        }
    }

    /// P, 21/12/2026 (TA-04): a decision of a mission, in the AI log (operational level).
    fn note_mission(&mut self, t: Tick, side: u8, text: String) {
        self.world.resource_mut::<super::ai::AiData>().log.push(super::ai::Decision { tick: t, side, level: super::ai::Level::Operational, text });
    }

    /// P, 21/12/2026 (TA-04): the aircraft of a strike or SEAD that start their transit or go home
    /// in this second, in the AI log, with why they go home (rounds spent, 5 min in the zone
    /// without a shot at its targets, or fuel and recall), their rounds left and their altitude.
    fn note_strike_legs(&mut self, m: &MissionRec, legs: &BTreeMap<UnitId, Leg>, t: Tick) {
        let (zone, domains) = match &m.kind {
            MissionKind::Strike { zone, domains, .. } => (*zone, *domains),
            MissionKind::Sead { zone, .. } => (*zone, SURFACE | LAND),
            _ => return,
        };
        let mut notes = Vec::new();
        for (uid, leg) in legs {
            let before = m.legs.get(uid).map_or(0, |l| l.stage);
            if before == leg.stage { continue; }
            let Some(u) = self.unit(*uid) else { continue };
            if !matches!(u.motion, Motion::Air(_)) { continue; }
            if self.release_line(m.id).is_some() && before != leg.stage {
                let key = match leg.stage {
                    1 => "mis.line_go",
                    super::strikes::RELEASING => "mis.line_ready",
                    2 if self.rounds_for(*uid, domains) < leg.rounds => "mis.line_fired",
                    2 => "mis.line_abort",
                    _ => continue,
                };
                notes.push(note_msg(key, &[&uid.0, &m.name]));
            } else if before == 0 && leg.stage == 1 {
                let km = ((zone.dist(u.lat, u.lon) - zone.radius).max(0.0) / 1000.0).round() as i64;
                notes.push(note_msg("mis.strike_go", &[&uid.0, &m.name, &km]));
            } else if leg.stage == 2 {
                let over = self.in_zone(self.world.resource::<super::shapes::Shapes>().missions.get(&m.id), &zone, u.lat, u.lon);
                let left = self.rounds_for(*uid, domains);
                let key = if left == 0 { "mis.strike_spent" } else if over { "mis.strike_idle" } else { "mis.strike_home" };
                notes.push(note_msg(key, &[&uid.0, &m.name, &left, &(u.alt.round() as i64)]));
            }
        }
        for text in notes { self.note_mission(t, m.side, text); }
    }

    /// Registry 27.4: whether a strike or SEAD ends without one round fired at its targets by its
    /// units since it started: a launch of a weapon able to hit the mission's domains (not a decoy).
    fn strike_unfired(&self, m: &MissionRec, legs: &BTreeMap<UnitId, Leg>) -> bool {
        let domains = match &m.kind {
            MissionKind::Strike { domains, .. } => *domains,
            MissionKind::Sead { .. } => SURFACE | LAND,
            _ => return false,
        };
        let from = m.started.unwrap_or(m.created);
        let models = &self.world.resource::<super::weapons::WeaponModels>().0;
        let fits = |w: u32| models.get(w as usize).is_some_and(|wm| wm.decoy.is_none()
            && [AIR, SURFACE, LAND, SUBSURFACE].iter().any(|&b| domains & b != 0 && wm.range_max[dom_index(b)] > 0.0));
        let log = &self.world.resource::<super::weapons::EngageLog>().0;
        // Once, when the mission ends: the whole log (no order of its ticks assumed).
        for e in log.iter() {
            let super::weapons::Event::Launch { t, shooter, weapon, .. } = e else { continue };
            if *t < from { continue; }
            if (legs.contains_key(shooter) || m.legs.contains_key(shooter)) && fits(*weapon) { return false; }
        }
        // A full log (it keeps the last `LOG_MAX` events) may have lost the launches: judged done, as before.
        log.len() < super::weapons::LOG_MAX
    }

    /// Point 7.3 (03/12/2026): a strike (or SEAD) of several aircraft leaving together arrives
    /// together. The aircraft starting their transit in the same second share one time on target at
    /// the edge of the zone, that of the farthest at transit speed; the nearer ones fly slower (down
    /// to 60 % of transit speed), so that their weapons reach the defences at the same time.
    ///
    /// Series 1 (7.14): with a time on target chosen for the mission, each aircraft starting its
    /// transit aims at it (alone too). Returns the time on target set, if any.
    fn coordinate_strike(&self, m: &MissionRec, legs: &mut BTreeMap<UnitId, Leg>, t: Tick, out: &mut Vec<Command>, gated: &std::collections::BTreeSet<UnitId>) -> Option<Tick> {
        let (zone, alt, domains) = match &m.kind {
            MissionKind::Strike { zone, domains, alt } => (zone, *alt, *domains),
            MissionKind::Sead { zone, alt } => (zone, *alt, SURFACE | LAND),
            _ => return None,
        };
        // Point 7.4: a mission of a coordination group is coordinated with its group.
        if m.links.coord.is_some() { return None; }
        // Point 7.12: a custom flight plan keeps the speeds the player set.
        if self.custom_flight_plan(m.id).is_some() { return None; }
        let (zone, allowance) = self.air_leg(m.id, *zone);
        let ready: Vec<(UnitId, f64, f64)> = legs.iter().filter(|(id, l)| l.stage == 0 && !gated.contains(id)).filter_map(|(id, _)| self.unit(*id))
            .filter(|u| matches!(u.motion, Motion::Air(_)) && !matches!(u.task, Task::Grounded { .. }) && u.task != Task::ReturnToBase)
            .map(|u| (u.id, (zone.dist(u.lat, u.lon) - zone.radius).max(0.0), u.max_speed)).collect();
        let transit = |v: f64| AIR_TRANSIT.min(v);
        let chosen = self.release_time(m.id);
        if chosen.is_none() && ready.len() < 2 { return None; }
        if ready.is_empty() { return None; }
        let need = ready.iter().map(|&(_, d, v)| d / transit(v)).fold(0.0, f64::max);
        let tot = match chosen { Some(x) => x.0.saturating_sub(t.0) as f64 * crate::time::TICK_S, None => need };
        if chosen.is_none() && tot <= 0.0 { return None; }
        for (id, d, v) in ready {
            let spd = if tot > 0.0 { (d / tot).clamp(transit(v) * 0.6, transit(v)) } else { transit(v) };
            out.push(Command::SetAltitude { unit: id, alt });
            out.push(Command::SetRoe { unit: id, level: super::weapons::RoeLevel::Free });
            out.push(Command::Goto { unit: id, lat: zone.lat, lon: zone.lon, speed: spd });
            if let Some(l) = legs.get_mut(&id) { *l = Leg { stage: 1, since: t, wp: l.wp, rounds: self.rounds_for(id, domains) }; }
        }
        Some(self.chosen_tot(m.id).unwrap_or(Tick(t.0.saturating_add(((need + allowance) / crate::time::TICK_S).round() as u64))))
    }

    /// Height ordered to a unit of a strike or SEAD whose aircraft fly at `alt` (point 26.20):
    /// `alt` for an aircraft, the launch depth for a submarine, none for a ship or a vehicle.
    fn strike_height(&self, u: &Unit, alt: f64) -> Option<f64> {
        match u.motion {
            Motion::Air(_) => Some(alt),
            Motion::Sea(i) if self.sea_model(i).is_some_and(|m| m.submarine) => Some(super::subreflex::LAUNCH_DEPTH),
            _ => None,
        }
    }

    /// One aircraft, ship or submarine of a mission.
    fn steer(&self, m: &MissionRec, u: &Unit, leg: &mut Leg, t: Tick, out: &mut Vec<Command>) {
        let air = matches!(u.motion, Motion::Air(_));
        if air && matches!(u.task, Task::Grounded { .. }) { return; }
        // Point 7.4 (IA2.4): going to a tanker or refuelling, the air logistics fly it.
        if air && self.world.resource::<super::airlog::AirLogistics>().refuelling(u.id) { return; }
        // Back in the air after its turnaround: a standing mission starts again.
        if air && leg.stage == 2 && !m.kind.ends() && u.task == Task::Idle { *leg = Leg { stage: 0, since: t, wp: 0, rounds: u32::MAX }; }
        if leg.stage == 2 { return; }
        // Going home on its own (bingo of a patrol) or sent home: the leg ends.
        if air && u.task == Task::ReturnToBase { leg.stage = 2; return; }
        // Registry 46.3: with egress points in its plan, the threshold counts the way home by them
        // and the aircraft flies them (it went home on the great circle, across the neighbours'
        // airspace); in its egress (stage 3) the engine's own bingo stays the safety net.
        if air && leg.stage != 3 && u.home.is_some() && let Motion::Air(i) = u.motion
            && let Some(am) = self.world.resource::<super::AirModels>().0.get(i as usize) {
            let way = self.egress_way_home(m, u);
            let need = way.map_or_else(|| super::motion::bingo_fuel(am, u), |d| super::motion::bingo_fuel_over(am, u, d).max(super::motion::bingo_fuel(am, u)));
            if u.fuel <= need * 1.05 {
                out.push(Command::ReturnToBase { unit: u.id });
                leg.stage = 2;
                if way.is_some() { self.plan_egress(m, u, leg, out); }
                return;
            }
        }
        // H: one full automatic-fire cycle at the player's circle. A strict order
        // ends there even when no contact or launcher qualifies.
        if air && let MissionKind::Strike { zone, domains, alt } = m.kind
            && let Some(line) = self.release_line(m.id) {
            // Registry 48.17 (rule `airtactics::PLAN_FIRST`, off by default): with a custom flight
            // plan, the plan steers the aircraft up to the release line; reaching it (or the plan
            // heading for its target point) starts the strict release below. Waypoints inside the
            // circle are cut: the aircraft is held at the line by the motion step.
            if leg.stage == 0 && self.custom_flight_plan(m.id).is_some() && self.air_rule_on(m.side, u.id, super::airtactics::PLAN_FIRST) {
                if zone.dist(u.lat, u.lon) <= line.radius_m + 1.0 {
                    *leg = Leg { stage: 1, since: t, wp: 0, rounds: self.rounds_for(u.id, domains) };
                    return;
                }
                if self.follow_plan(m, u, leg, t, out) { return; }
            }
            if leg.stage == 0 {
                out.push(Command::SetAltitude { unit: u.id, alt });
                out.push(Command::SetRoe { unit: u.id, level: super::weapons::RoeLevel::Free });
                out.push(Command::Goto { unit: u.id, lat: zone.lat, lon: zone.lon, speed: AIR_TRANSIT });
                *leg = Leg { stage: 1, since: t, wp: 0, rounds: self.rounds_for(u.id, domains) };
            } else if leg.stage == super::strikes::RELEASING && (t.0.saturating_sub(leg.since.0) as f64) * crate::time::TICK_S < RELEASE_WINDOW_S && self.rounds_for(u.id, domains) > 0 {
                // TA-09 (25/12/2026): a bomber with one launcher (a rotary launcher of Kh-101) fires
                // one missile per target and per cycle; it stays at its line for a short window so
                // that its launcher fires its rounds at the other targets, then turns back.
            } else if leg.stage == super::strikes::RELEASING || zone.dist(u.lat, u.lon) < line.radius_m {
                out.push(Command::ReturnToBase { unit: u.id });
                leg.stage = 2;
            } else if zone.dist(u.lat, u.lon) <= line.radius_m + 1.0 && self.release_time(m.id).is_none_or(|at| t >= at) {
                leg.stage = super::strikes::RELEASING;
                leg.since = t;
            }
            return;
        }
        // Point 7.12: a custom flight plan (or its egress) steers the aircraft.
        if air && (leg.stage == 3 || self.custom_flight_plan(m.id).is_some()) && self.follow_plan(m, u, leg, t, out) { return; }
        let before = leg.stage;
        self.steer_kind(m, u, leg, t, out);
        if air && before != 2 && leg.stage == 2 { self.plan_egress(m, u, leg, out); }
    }

    /// One aircraft, ship or submarine of a mission, by the mission's kind.
    fn steer_kind(&self, m: &MissionRec, u: &Unit, leg: &mut Leg, t: Tick, out: &mut Vec<Command>) {
        let air = matches!(u.motion, Motion::Air(_));
        let go = |out: &mut Vec<Command>, lat: f64, lon: f64, spd: f64| out.push(Command::Goto { unit: u.id, lat, lon, speed: spd });
        match &m.kind {
            MissionKind::AirPatrol { zone, alt } | MissionKind::Sweep { zone, alt } | MissionKind::Aew { zone, alt } | MissionKind::Tanker { zone, alt } => {
                if leg.stage == 0 { out.push(Command::SetAltitude { unit: u.id, alt: *alt }); }
                // Registry 27.5: an early-warning aircraft radiates its radar (from its first order
                // and again on station), and flies its racetrack at its own cruise speed (base data)
                // rather than the patrol speed of the fighters.
                let aew = matches!(m.kind, MissionKind::Aew { .. });
                if aew && leg.stage == 0 && (leg.wp == 0 || zone.dist(u.lat, u.lon) <= zone.radius) { out.push(Command::SetEmission { unit: u.id, on: true }); }
                let track_v = match u.motion {
                    Motion::Air(i) if aew => self.world.resource::<super::AirModels>().0.get(i as usize).map_or(AIR_PATROL, |am| am.v_cruise(*alt)).min(u.max_speed),
                    _ => AIR_PATROL.min(u.max_speed),
                };
                let sweep = matches!(m.kind, MissionKind::Sweep { .. });
                if sweep && leg.stage == 0 { out.push(Command::SetRoe { unit: u.id, level: super::weapons::RoeLevel::Free }); }
                if leg.stage == 0 && zone.dist(u.lat, u.lon) > zone.radius { if u.task == Task::Idle || leg.since == t || leg.wp == 0 { go(out, zone.lat, zone.lon, AIR_TRANSIT); leg.wp = 9; } return; }
                if leg.stage == 0 { leg.stage = 1; leg.since = t; leg.wp = 0; }
                if sweep && t.0.saturating_sub(leg.since.0) >= 20 * 60 * 100 { out.push(Command::ReturnToBase { unit: u.id }); leg.stage = 2; return; }
                if matches!(m.kind, MissionKind::AirPatrol { .. }) {
                    // P33: remember the interrupted waypoint in the existing leg.
                    const PASS: u8 = 2;
                    if let Some((lat, lon, height)) = super::support::gun_pass(self, u, zone, t) {
                        leg.wp |= PASS;
                        go(out, lat, lon, track_v);
                        out.push(Command::SetAltitude { unit: u.id, alt: height.max(300.0) });
                        return;
                    }
                    if leg.wp & PASS != 0 {
                        leg.wp &= !PASS;
                        let (a, b) = track_in(zone, self.world.resource::<super::shapes::Shapes>().missions.get(&m.id));
                        let (lat, lon) = if leg.wp == 0 { a } else { b };
                        go(out, lat, lon, track_v);
                        out.push(Command::SetAltitude { unit: u.id, alt: *alt });
                        return;
                    }
                }
                // Racetrack across the zone, north-west to south-east; registry 15.7: along the
                // longest axis of its polygon, inside it, when the zone is one.
                let (a, b) = track_in(zone, self.world.resource::<super::shapes::Shapes>().missions.get(&m.id));
                let (wl, wo) = if leg.wp == 0 { a } else { b };
                let near = super::motion::distance(u.lat, u.lon, wl, wo) < WP_REACHED;
                // Point 26.20: a tanker with receivers in contact holds its heading rather than
                // turn at the end of its racetrack, up to `airlog::TANKER_STRETCH` beyond its zone;
                // then (or once they are gone) it takes its racetrack up again.
                if matches!(m.kind, MissionKind::Tanker { .. }) {
                    let towing = self.world.resource::<super::airlog::AirLogistics>().towing(u.id) && zone.dist(u.lat, u.lon) < zone.radius + super::airlog::TANKER_STRETCH;
                    if towing {
                        // Straight on from its present heading (a turn under way stops there).
                        let (l, o) = super::motion::destination(u.lat, u.lon, u.hdg, 20_000.0);
                        go(out, l, o, AIR_PATROL.min(u.max_speed));
                        return;
                    }
                    let on_track = matches!(u.task, Task::Goto { lat, lon, .. } if lat == wl && lon == wo || (lat, lon) == if leg.wp == 0 { b } else { a });
                    if !near && !on_track { go(out, wl, wo, AIR_PATROL.min(u.max_speed)); return; }
                }
                if near { leg.wp = 1 - leg.wp.min(1); }
                if near || u.task == Task::Idle || !matches!(u.task, Task::Goto { .. }) { let (wl, wo) = if leg.wp == 0 { a } else { b }; go(out, wl, wo, track_v); }
            }
            MissionKind::EwSupport { zone, alt, speed, axis, .. } => {
                // Electronic support: to the racetrack (its nearer end along an axis), then
                // around it at the mission's speed; the jammers are run by `run_ew_support`.
                if leg.stage == 0 { out.push(Command::SetAltitude { unit: u.id, alt: *alt }); }
                let (a, b) = match axis { Some(_) => ew_track(zone, axis), None => track_in(zone, self.world.resource::<super::shapes::Shapes>().missions.get(&m.id)) };
                let v = if *speed > 0.0 { speed.min(u.max_speed) } else { AIR_PATROL.min(u.max_speed) };
                if leg.stage == 0 && zone.dist(u.lat, u.lon) > zone.radius {
                    if u.task == Task::Idle || leg.since == t || leg.wp == 0 {
                        let near_a = super::motion::distance(u.lat, u.lon, a.0, a.1) <= super::motion::distance(u.lat, u.lon, b.0, b.1);
                        let (l, o) = if near_a { a } else { b };
                        go(out, l, o, AIR_TRANSIT.min(u.max_speed));
                        leg.wp = 9;
                    }
                    return;
                }
                let entered = leg.stage == 0;
                if entered { leg.stage = 1; leg.since = t; leg.wp = 0; }
                let (wl, wo) = if leg.wp == 0 { a } else { b };
                let near = super::motion::distance(u.lat, u.lon, wl, wo) < WP_REACHED;
                if near { leg.wp = 1 - leg.wp.min(1); }
                if near || entered || !matches!(u.task, Task::Goto { .. }) { let (wl, wo) = if leg.wp == 0 { a } else { b }; go(out, wl, wo, v); }
            }
            MissionKind::Strike { .. } | MissionKind::Sead { .. } => {
                let (zone, alt, domains) = match &m.kind {
                    MissionKind::Strike { zone, domains, alt } => (zone, *alt, *domains),
                    MissionKind::Sead { zone, alt } => (zone, *alt, SURFACE | LAND),
                    _ => return,
                };
                let left = self.rounds_for(u.id, domains);
                if leg.stage == 0 {
                    // Point 26.20: the mission's altitude is for its aircraft; a submarine goes to
                    // its launch depth (the depth reflex then keeps it, `subreflex`), a ship keeps
                    // the surface.
                    if let Some(h) = self.strike_height(u, alt) { out.push(Command::SetAltitude { unit: u.id, alt: h }); }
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
                // P, 21/12/2026 (TA-04): idle outside its zone (after a fight on the way in), it heads
                // for the zone's centre again, rather than for a point ahead of it from the centre.
                if u.task == Task::Idle && leg.since != t {
                    let (l, o) = if over { zone.at(u.hdg, zone.radius * 0.5) } else { (zone.lat, zone.lon) };
                    go(out, l, o, u.max_speed * 0.7);
                }
                // P, 21/12/2026 (TA-04): the 5 min without a shot count from the zone's edge, not from
                // the departure: after a transit of more than 5 min, a strike went home in the second
                // it entered its zone, 11 km short of its targets, without one bomb dropped. The clock
                // stays at zero on the way in (outside the zone, heading for its centre); the turns
                // that take the aircraft out of the zone once there do not reset it.
                let inbound = matches!(u.task, Task::Goto { lat, lon, .. } if lat == zone.lat && lon == zone.lon);
                if !over && inbound { leg.since = t; }
            }
            MissionKind::Escort { lead } => {
                let p = self.world.resource::<Plans>();
                let lead_unit = p.missions.get(lead).and_then(|l| l.legs.keys().filter_map(|i| self.unit(*i)).find(|x| x.alive && x.task != Task::ReturnToBase));
                if leg.stage == 0 { out.push(Command::SetRoe { unit: u.id, level: super::weapons::RoeLevel::Free }); leg.stage = 1; }
                // Registry 26.24 (rest): in transit behind a package with a custom plan, the escort
                // flies its own derived plan (offset route) rather than with the aircraft.
                if air && lead_unit.is_some() && self.escort_follow(m.id, *lead, u, leg, out) { return; }
                match lead_unit {
                    Some(l) => {
                        // Registry 46.2: the escort joins at a fast transit (a little quicker than its
                        // lead), then holds its lead's speed; it flew at 90 % of its top speed, in
                        // afterburner, and went home dry before escorting (a Su-30SM in 20 min).
                        let d = super::motion::distance(u.lat, u.lon, l.lat, l.lon);
                        let spd = if d > ESCORT_CLOSE { (l.spd + ESCORT_CATCH_UP).max(AIR_TRANSIT) } else { l.spd.max(AIR_PATROL) };
                        go(out, l.lat, l.lon, spd.min(u.max_speed * 0.9));
                        out.push(Command::SetAltitude { unit: u.id, alt: l.alt + 1000.0 });
                    }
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
                // Point 26.29 (decision of P, 05/12/2026): an aircraft stays over the zone until its
                // fuel to go home (the bingo above ends the leg), `RECON_STATION_S` at most; a ship
                // or a ground unit looks `RECON_LOOK_S`.
                // Registry 26.71 (decision of P of 13/12/2026): an uncrewed aircraft (crew 0, the
                // drones of `gnss::GnssJam`) has no time cap: it stays until its fuel to go home. One
                // without a home base (no bingo check) keeps the cap of a manned aircraft.
                let drone = air && u.home.is_some() && self.world.resource::<super::gnss::GnssJam>().drones.contains(&u.id);
                let look = if drone { f64::INFINITY } else if air { RECON_STATION_S } else { RECON_LOOK_S };
                if leg.wp == 1 && t.0.saturating_sub(leg.since.0) as f64 * crate::time::TICK_S >= look {
                    if air && u.home.is_some() { out.push(Command::ReturnToBase { unit: u.id }); } else { out.push(Command::Stop { unit: u.id }); }
                    leg.stage = 2;
                    return;
                }
                if leg.wp == 1 && u.task == Task::Idle { let (l, o) = zone.at(u.hdg + 2.0, zone.radius * 0.5); go(out, l, o, u.max_speed * 0.5); }
            }
            MissionKind::GroundAttack { .. } | MissionKind::GroundDefend { .. } | MissionKind::GroundDelay { .. } => leg.stage = 2,
            MissionKind::Resupply { .. } | MissionKind::MineLay { .. } | MissionKind::MineClear { .. } | MissionKind::Convoy { .. }
            | MissionKind::Screen { .. } | MissionKind::Support { .. } => {}
        }
    }

    /// The ground units of a mission: as their formation when they are all of one, else one by one.
    fn steer_ground(&self, m: &MissionRec, units: &[Unit], legs: &mut BTreeMap<UnitId, Leg>, t: Tick, out: &mut Vec<Command>) {
        let ids: Vec<UnitId> = units.iter().map(|u| u.id).collect();
        // Registry 26.53: a formation without the mission's first unit cannot be it; the others are
        // not looked at unit by unit (the same formation is found, much faster).
        let formation = self.world.resource::<super::Formations>().0.iter().position(|f| {
            if !f.units.contains(&ids[0]) { return false; }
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
                    let close = pics.0.get(&side).is_some_and(|p| p.confirmed().any(|tr| (tr.domain == LAND || tr.sensed == LAND) && !self.neutral_track(tr)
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

/// A text of the AI log: an i18n key and its arguments (`@key|a|b`), as in `airtactics`.
fn note_msg(key: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut s = format!("@{key}");
    for a in args { s.push('|'); s.push_str(&a.to_string().replace('|', "/")); }
    s
}
