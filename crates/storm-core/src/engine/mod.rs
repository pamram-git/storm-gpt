//! The STORM engine (lot P1): world, multi-rate scheduler, orders and journal.
//!
//! Determinism rules (ADR-03/04):
//! - units are identified by a stable `UnitId`; every system iterates in `UnitId` order,
//!   never in the ECS internal order;
//! - parallelism only inside a step, on lists sorted by `UnitId`; each unit's new state
//!   depends only on the previous state, so writes can land in any order;
//! - orders are applied at the tick following their submission, in submission order,
//!   and every applied order is journaled (replay = initial state + seed + journal);
//! - time is an integer tick of 10 ms.
//!
//! The rest of the code sees only the types of this module, never `bevy_ecs` directly
//! (thin layer, risk R-T5): swapping the ECS would not touch callers.

pub mod ai;
pub mod airlog;
pub mod airtactics;
pub mod clock;
pub mod damage;
pub mod decks;
pub mod ends;
pub mod flightplan;
pub mod follow;
mod fusion;
pub mod combat;
mod support;
pub mod comms;
pub mod logistics;
pub mod missions;
pub mod transport;
pub mod landmis;
pub mod navalops;
pub mod navmissions;
pub mod reflexes;
pub mod motion;
pub mod save;
pub mod sense;
pub mod shapes;
pub mod uuvops;
pub mod strikes;
pub mod subreflex;
pub mod space;
pub mod intel;
pub mod gnss;
pub mod satcom;
pub mod linkloss;
pub mod fpv;
pub mod events;
pub mod early_warning;
pub mod emplace;
pub mod ewsupport;
pub mod weaponloc;
pub mod counterspace;
pub mod geopol;
pub mod groups;
pub mod cyber;
pub mod weapons;

use crate::rng::Fingerprint;
use crate::time::Tick;
use bevy_ecs::prelude::*;
use bevy_ecs::schedule::SingleThreadedExecutor;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Stable unit identifier, assigned by the scenario; the sort key of every system.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct UnitId(pub u32);

/// What a unit is currently doing.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Task {
    /// No order: keeps heading and speed (speed 0 for a unit that arrived).
    Idle,
    /// Great-circle route to a point at the requested speed (m/s), clamped to the platform maximum.
    Goto { lat: f64, lon: f64, speed: f64 },
    /// Flying the points of a patrol route in a loop (lot P3.9): `leg` is the point flown to.
    Patrol { route: u32, leg: u32, speed: f64 },
    /// Returning to the home base (fuel at bingo, or ordered).
    ReturnToBase,
    /// On the ground at the home base until `until` (turnaround: refuelling), then the mission resumes.
    Grounded { until: Tick },
    /// Ground vehicle driving a road route to (lat, lon) (lot P6.2): the waypoints are in the
    /// `Drives` resource, `leg` is the waypoint driven to.
    Drive { lat: f64, lon: f64, speed: f64, leg: u32, start: u64 },
    /// Aircraft evading a missile (lot P8.4): full speed and the hardest turn to heading `hdg`
    /// (rad) until `until`, then idle (the mission takes it back).
    Evade { hdg: f64, until: Tick },
}

/// Standing mission an aircraft resumes after refuelling (lot P3.9).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Mission {
    None,
    Patrol { route: u32, speed: f64, alt: f64 },
    /// Transit ordered to an aircraft waiting on a flight deck (lot 123 ter), flown once launched.
    Transit { lat: f64, lon: f64, speed: f64 },
}

/// How a unit moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Motion {
    /// Great-circle kinematics at the commanded speed (P1; ships and ground units until P3.3/P3.4).
    Kinematic,
    /// Point-mass flight model (P3.2): index of the model in the engine's air models.
    Air(u32),
    /// Ship or submarine model (P3.3): index in the engine's sea models.
    Sea(u32),
    /// Ground vehicle model (P3.4): index in the engine's ground models.
    Ground(u32),
}

/// Full state of one unit (kinematics, motion model, fuel; sensors, weapons, damage come in P4 to P5).
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    pub id: UnitId,
    pub side: u8,
    /// Index of the platform in the compiled equipment base.
    pub platform: u32,
    /// Geodetic position (radians, metres) and motion (heading in radians from north, speed in m/s).
    pub lat: f64,
    pub lon: f64,
    pub alt: f64,
    pub hdg: f64,
    pub spd: f64,
    /// Maximum speed from the equipment base (m/s).
    pub max_speed: f64,
    pub alive: bool,
    pub task: Task,
    pub motion: Motion,
    /// Fuel left (kg); unused by kinematic units.
    pub fuel: f64,
    /// Commanded speed (m/s) and altitude (m) when no route sets them (flight model).
    pub cmd_spd: f64,
    pub cmd_alt: f64,
    /// Vertical speed (m/s) of the last step (flight and submarine models).
    pub vs: f64,
    /// Battery and air-independent stores of submarines (imported energy units).
    pub battery: f64,
    pub aip: f64,
    /// Home base (lat, lon in radians; altitude m) of aircraft, and the mission resumed after refuelling.
    pub home: Option<(f64, f64, f64)>,
    pub mission: Mission,
}

/// Side of the neutral units (point 26.33, decision of P, 06/12/2026): a third, passive side
/// (merchant ships, a neutral country's forces). Nobody engages it automatically, it has no AI
/// commander and does not fire; only an explicit order fires on it, counted as an overstep by the
/// geopolitics. Both sides see its units as ordinary contacts. Sides 0 (blue) and 1 (red) are the
/// belligerents; any side from 2 up is neutral.
pub const NEUTRAL_SIDE: u8 = 2;

/// Whether a side is neutral (point 26.33).
pub fn is_neutral(side: u8) -> bool { side >= NEUTRAL_SIDE }

/// Whether two sides are at war with each other (point 26.33): different belligerent sides.
pub fn foes(a: u8, b: u8) -> bool { a != b && a < NEUTRAL_SIDE && b < NEUTRAL_SIDE }

impl Unit {
    /// Whether the unit is of the neutral side (point 26.33).
    pub fn neutral(&self) -> bool { is_neutral(self.side) }
}

impl Engine {
    /// Whether a track of a picture is a neutral unit (point 26.33). Automatic fire, the units'
    /// own target choices, threat assessments and the AI leave such tracks alone (hypothesis H:
    /// neutrals announce themselves by transponder and AIS); the interface shows them as neutral
    /// only once identified.
    pub fn neutral_track(&self, tr: &sense::Track) -> bool { self.unit(tr.src).is_some_and(|u| u.neutral()) }
}

/// A unit to create.
#[derive(Clone, Copy, Debug)]
pub struct UnitSpec {
    pub id: UnitId,
    pub side: u8,
    pub platform: u32,
    pub lat: f64,
    pub lon: f64,
    pub alt: f64,
    pub hdg: f64,
    pub max_speed: f64,
    pub motion: Motion,
    /// Initial speed (m/s) and fuel (kg).
    pub spd: f64,
    pub fuel: f64,
    /// Home base (lat, lon in radians; altitude m), aircraft only.
    pub home: Option<(f64, f64, f64)>,
}

/// An order from the player, the AI or the scenario.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Command {
    Goto { unit: UnitId, lat: f64, lon: f64, speed: f64 },
    SetSpeed { unit: UnitId, speed: f64 },
    SetHeading { unit: UnitId, hdg: f64 },
    SetAltitude { unit: UnitId, alt: f64 },
    Stop { unit: UnitId },
    /// Fly a patrol route (registered with `Engine::add_route`) in a loop at a speed and altitude,
    /// returning to base at bingo fuel and resuming after refuelling.
    Patrol { unit: UnitId, route: u32, speed: f64, alt: f64 },
    ReturnToBase { unit: UnitId },
    /// Emission control (lot P4.8): switch the radiating sensors of a unit on or off.
    SetEmission { unit: UnitId, on: bool },
    /// An aircraft at its home base stays on the ground until `until`, then flies its mission
    /// (scenario start with a delayed take-off).
    HoldOnGround { unit: UnitId, until: Tick },
    /// Emission state (lot P4.8): which emitters may radiate.
    SetEmcon { unit: UnitId, level: sense::Emcon },
    /// Rules of engagement of a unit, or of a whole side (lot P5.9).
    SetRoe { unit: UnitId, level: weapons::RoeLevel },
    SetSideRoe { side: u8, level: weapons::RoeLevel },
    /// Switch the unit's noise jammers on or off (lot P5.6).
    SetJamming { unit: UnitId, on: bool },
    /// Fire a salvo from a launcher of the unit at an aim (lot P5.2).
    Fire { unit: UnitId, launcher: u16, aim: weapons::Aim, salvo: u32 },
    /// Destroy a bridge: road section of the network (lot P6.2); routes are found again.
    BreakBridge { section: u32 },
    /// Send a formation to a point (lot P6.3): one road route for all, driven in column; a
    /// line abreast across country when no road route is faster.
    FormationGoto { formation: u32, lat: f64, lon: f64, speed: f64 },
    /// Stop every vehicle of a formation.
    FormationStop { formation: u32 },
    /// Direct fire (lot P6.5): weapon `gun` of a vehicle at a target unit; the round fitting the
    /// target when `round` is not given.
    FireAt { unit: UnitId, target: UnitId, gun: u8, round: Option<combat::Round> },
    /// Fire a salvo of the smoke dischargers of a vehicle (lot P6.4): a screen ahead of it for two minutes.
    PopSmoke { unit: UnitId },
    /// Radio silence (lot P7.7): the unit still receives but neither transmits nor relays.
    SetRadioSilence { unit: UnitId, on: bool },
    /// Join a mission defined by the unit's side (lot P8.2).
    AssignMission { unit: UnitId, mission: u32 },
    /// Leave its mission: aircraft go home, the others stop.
    LeaveMission { unit: UnitId },
    /// Attack a contact of the side's picture (lot P9.3), whatever the rules of engagement,
    /// closing in until it is within reach; a later route or stop order ends it.
    Attack { unit: UnitId, contact: u32 },
    /// End the unit's attack order, without changing its route (lot P9.3).
    CancelAttack { unit: UnitId },
    /// Ground vehicle: take the roads when faster (default), or keep across country (lot P9.3 bis).
    SetRoads { unit: UnitId, roads: bool },
    /// Rules of engagement of a side, a mission or a formation (lot P9.5); `None` takes the level
    /// off (its units inherit from the next level). With `overwrite`, the units under it lose
    /// their own setting and take these rules; without, units set one by one keep theirs.
    SetLevelRoe { level: weapons::Level, roe: Option<weapons::RoeLevel>, overwrite: bool },
    /// The unit drops its own rules and inherits them again (lot P9.5).
    ClearRoe { unit: UnitId },
    /// The player defines a mission of `side` (lot P9.4): `id` from `next_mission_id`, named by
    /// its code and number ("CAP-2"); refused if the id is taken or outside the side's range.
    DefineMission { id: u32, side: u8, kind: missions::MissionKind },
    /// The player defines a resupply mission (lot P10.98) from base `from` to base `to` (index in
    /// `logistics::Logistics::bases`), up to four weapons per rotation (weapon, rounds; unused
    /// entries have rounds 0).
    DefineResupply { id: u32, side: u8, from: u16, to: u16, items: [(u32, u32); 4], repeat: bool },
    /// Cancel a mission: its units stop (aircraft go home).
    CancelMission { id: u32 },
    /// Rules against one domain of contact (lot P9.5): `domain` a sense bit (AIR…), `roe` None to
    /// inherit; `level` Unit applies to `unit`.
    SetDomainRoe { level: weapons::Level, unit: UnitId, domain: u8, roe: Option<weapons::RoeLevel> },
    /// Emission posture of a side, a mission or a formation (lot P9.5): applied at once to its
    /// units, and later to units joining the mission; None removes the level's posture (a side
    /// keeps one once set).
    SetLevelEmcon { level: weapons::Level, emcon: Option<sense::Emcon> },
    /// The player defines an objective of `side` (lot P9.4): `id` from `next_objective_id`.
    DefineObjective { id: u32, side: u8, kind: missions::PlayerObjective, value: f64, phase: u32 },
    /// The player removes one of the objectives he defined.
    RemoveObjective { id: u32 },
    /// Lay `count` mines of launcher `launcher` in a zone (centre in radians, radius m), lot M11.
    LayMines { unit: UnitId, launcher: u16, lat: f64, lon: f64, radius: f64, count: u32 },
    /// Replenish fuel from a friendly ship carrying fuel cargo (lot M12).
    Replenish { unit: UnitId, tanker: UnitId },
    /// A helicopter goes to a point, hovers low and lowers its dipping sonar (lot M12).
    Dip { unit: UnitId, lat: f64, lon: f64 },
    /// A side asks its imaging satellites for a picture of a circle (centre in radians, radius
    /// m), priority 0 urgent, 1 priority, 2 routine (lot P11.4); `id` from `next_space_request_id`.
    SpaceRequest { id: u32, side: u8, lat: f64, lon: f64, radius: f64, priority: u8 },
    /// Cancel a request still waiting (lot P11.4).
    SpaceCancel { id: u32 },
    /// Rule of engagement "space weapons" of a side: 0 forbidden, 1 reversible only, 2 everything
    /// (lot P11.8).
    SetSpaceRoe { side: u8, level: u8 },
    /// Aim an anti-satellite launcher at a satellite (index in the space domain): it fires by
    /// itself at the next pass in reach (lot P11.8).
    AsatTarget { unit: UnitId, sat: u32 },
    /// Cancel an anti-satellite order still waiting (lot P11.8).
    AsatCancel { id: u32 },
    /// A side asks to go one level up the escalation ladder, answered after the political delay
    /// (lot P12.1).
    RequestEscalation { side: u8 },
    /// A side withdraws its waiting request, or with none goes one level down at once (lot P12.1).
    RequestDeescalation { side: u8 },
    /// A decision of the menu: 0 statement, 1 diplomatic step, 2 civil measure (lot P12.3).
    GeoDecision { side: u8, kind: u8 },
    /// A free cyber team of a side prepares an operation (0 reconnaissance, 1 network cut, 2
    /// command jamming, 3 radar, 4 base, 5 satellite products) against the unit behind a contact
    /// of its picture (lot P12.4).
    CyberStart { side: u8, kind: u8, contact: u32 },
    /// Cancel a cyber operation still in preparation (lot P12.4).
    CyberCancel { id: u32 },
    /// Defensive cyber posture of a side: 0 normal, 1 reinforced, 2 maximum (lot P12.5).
    SetCyberPosture { side: u8, level: u8 },
    /// Weapon employment doctrine (point 7.1): rounds per target (0 inherits, at most 8) and
    /// firing distance (% of the reach, 0 inherits, else 30 to 100) against `domain` (0 air,
    /// 1 surface, 2 land, 3 subsurface), for a side, or for `unit` when given (it must be of `side`).
    SetWeaponDoctrine { side: u8, unit: Option<UnitId>, domain: u8, rounds: u8, range_pct: u8 },
    /// Links of a mission to the others of its side (point 7.4): chain, linked cancellation,
    /// coordination group; see `Engine::set_mission_links`. Planning at the headquarters: no
    /// order delay. Appended last (journals of format 37 keep their variant numbers).
    SetMissionLinks { id: u32, links: missions::MissionLinks },
    /// Name of a coordination group of a side (point 7.4), found or created as by
    /// `Engine::coord_group`: journaled so that a replay rebuilds the same names. The name is
    /// UTF-8, padded with zeros (see `missions::coord_name_bytes`). Appended last.
    DefineCoordGroup { side: u8, name: [u8; 32] },
    /// Planning of a mission (series 1, points 7.14 and 7.16): aircraft per flight, aircraft
    /// available before any takes off, chosen time on target; see `Engine::set_strike_plan`.
    /// Planning at the headquarters: no order delay. Appended last.
    SetStrikePlan { id: u32, plan: strikes::StrikePlanning },
    /// Chosen time on target of a coordination group (point 7.14), None to take it off; see
    /// `Engine::set_group_tot`. Appended last.
    SetGroupTot { group: u32, tot: Option<Tick> },
    /// Air tactic `tactic` (`airtactics::CRANK`, `NOTCH`, `EMCON`, `PROFILE`, or the game rules
    /// `RADAR_BATTERY`, `PLAN_FIRST` of registry 48.15 and 48.17) on or off for a side or one of its
    /// units, `None` back to inherited (point 7.2). Appended last.
    SetAirTactic { side: u8, unit: Option<UnitId>, tactic: u8, on: Option<bool> },
    /// Air logistics behaviour `option` (`airlog::LOADOUT`, `RELIEF`, `AAR`) on or off for a side
    /// or one of its missions, `None` back to inherited (point 7.4, IA2.4). Planning at the
    /// headquarters: no order delay. Appended last.
    SetAirLogistics { side: u8, mission: Option<u32>, option: u8, on: Option<bool> },
    /// Published configuration `loadout` (index in the platform's catalog) imposed on the aircraft
    /// of `platform` in a mission, `None` to leave the choice free (point 7.4). Appended last.
    SetMissionLoadout { id: u32, platform: u32, loadout: Option<u16> },
    /// Depth reflex of the submarines on or off for a side or one of its units, `None` back to
    /// inherited (point 26.14). Appended last.
    SetSubReflex { side: u8, unit: Option<UnitId>, on: Option<bool> },
    /// Edit of the flight plan of an air mission (point 7.12), see `Engine::flight_plan`.
    /// Planning at the headquarters: no order delay. Appended last.
    EditFlightPlan { id: u32, edit: flightplan::WpEdit },
    /// Lot M30a (point 27.22): one kind of jammer of a unit on or off (`JAM_RADAR`, `JAM_COMMS`,
    /// `JAM_GNSS`, `JAM_SATCOM`, `JAM_LASER`); `SetJamming` switches them all. Appended last.
    SetJammer { unit: UnitId, kind: u8, on: bool },
    /// Point 27.19: a ground unit blows the bridge `section` (road network) it stands next to
    /// (within `DEMOLITION_RANGE`): applied `DEMOLITION_S` after the order reaches it (charges
    /// placed), refused if it is no longer there. Appended last.
    DemolishBridge { unit: UnitId, section: u32 },
    /// Registry 26.32: a unit of `side` given to its AI commander by the next `Delegate` of that
    /// side applied in the same tick (the scope's units: allied nations). Headquarters: no order
    /// delay. Appended last.
    DelegateUnit { side: u8, unit: UnitId },
    /// Registry 26.32 (point 7.7): delegation of part of `side` to an AI commander, journaled so
    /// that a replay reproduces it. `on` false: the commander is taken back. On: a commander of
    /// settings `cfg` (doctrine, profile, difficulty, as `storm_ai` numbers them) is attached if the
    /// side has none, and commands the components `domains` (bits, 0: all) of the units given by
    /// the `DelegateUnit` before it (all when none). Headquarters: no order delay. Appended last.
    Delegate { side: u8, on: bool, cfg: [u8; 3], domains: u8 },
    /// Lot M31d (point 26.22): shoot and scoot of the artillery on or off for a side or one of its
    /// units, `None` back to inherited (`emplace`). Appended last.
    SetShootScoot { side: u8, unit: Option<UnitId>, on: Option<bool> },
    /// Lot M31d (point 26.10): the aircraft of an escort mission switch their radar jammers on
    /// while the escorted package is in a known air-defence threat (`flightplan`). Planning at the
    /// headquarters: no order delay. Appended last.
    SetEscortJam { id: u32, on: bool },
    /// Lot M31d (point 26.24): an aircraft goes to refuel from a tanker on station of the tanker
    /// mission `mission` (refuelling point of a flight plan, or order), then takes its mission up
    /// again. Appended last.
    AirRefuel { unit: UnitId, mission: u32 },
    /// Registry 26.18: `side` declares a channel (safe lane) through its own minefields, from `a`
    /// to `b` (radians), `width` metres wide (50 to 5 000), known to its side only (point 25.3).
    /// Headquarters: no order delay. Appended last.
    DeclareChannel { side: u8, a: (f64, f64), b: (f64, f64), width: f64 },
    /// Registry 26.35 (g): an active ground mission (attack, defence, delay) changes its kind and
    /// zone in place, keeping its units (a change of role without cancelling it). Headquarters:
    /// no order delay. Appended last.
    RetaskMission { id: u32, kind: missions::MissionKind },
    /// Registry 27.3: an aircraft stays on the ground at its base (it leaves its mission and drops
    /// its patrol or transit; in the air, it goes home and stays there). Appended last.
    StayOnGround { unit: UnitId },
    /// Registry 27.3: an aircraft on the ground takes off once its turnaround is over and the
    /// runways allow it, and circles over its base. Appended last.
    TakeOff { unit: UnitId },
    /// F-34: zone of engagement `id` of `side` (replaced if it exists): rules `level` for the
    /// contacts inside it; a circle (centre in radians, radius m), or a polygon when the
    /// `AddRoeZonePoint` that follow give it three points or more (radius 0 then). Headquarters:
    /// no order delay. Appended last.
    DefineRoeZone { id: u32, side: u8, level: weapons::RoeLevel, lat: f64, lon: f64, radius: f64 },
    /// F-34: one more point (radians) of the polygon of zone `id`. Appended last.
    AddRoeZonePoint { id: u32, lat: f64, lon: f64 },
    /// F-34: remove zone of engagement `id`. Appended last.
    RemoveRoeZone { id: u32 },
    /// F-34: posture of `side` on its contact `contact` (None: back to the classification).
    /// Appended last.
    SetPosture { side: u8, contact: u32, posture: Option<weapons::Posture> },
    /// Lot V0d (F-41): attach an open mission to an objective of its side, `None` to take the
    /// attachment off; `stop`: the mission ends once the objective is decided (see `groups`).
    /// Headquarters: no order delay. Appended last.
    SetMissionObjective { id: u32, objective: Option<u32>, stop: bool },
    /// Lot V0d (F-24): form group `id` (the next formation number) of `side`, led by `leader`
    /// (taken out of its group if it had one); name as `groups::group_name_bytes`; `style` its
    /// shape on the way for ships and aircraft (`groups::STYLE_*`). Appended last.
    FormGroup { id: u32, side: u8, leader: UnitId, name: [u8; 32], style: u8 },
    /// Lot V0d (F-24): a unit of the group's side and medium joins it (leaving its other group).
    GroupAdd { group: u32, unit: UnitId },
    /// Lot V0d (F-24): a unit leaves the group; the last one leaving dissolves it.
    GroupRemove { group: u32, unit: UnitId },
    /// Lot V0d (F-24): a member becomes the leader of its group.
    SetGroupLeader { group: u32, unit: UnitId },
    /// Lot V0d (F-24): shape on the way of a group of ships or aircraft (`groups::STYLE_*`).
    SetGroupStyle { group: u32, style: u8 },
    /// Lot V0d (F-24): dissolve a group (its units stay where they are, with their orders).
    DissolveGroup { group: u32 },
    /// Registry 24.29: an unmanned underwater vehicle on board its ship is put in the water
    /// (`uuvops`). Appended last.
    LaunchUuv { unit: UnitId },
    /// Registry 24.29: an unmanned underwater vehicle in the water surfaces, comes back to its
    /// ship and is taken on board. Appended last.
    RecoverUuv { unit: UnitId },
    /// Lot P18.2b: configuration `loadout` (index in the catalog of its platform: a published
    /// configuration or a loadout template) taken by an aircraft at its rearmings, `None` back to
    /// the automatic choice; see `Engine::set_unit_loadout`. Appended last.
    SetUnitLoadout { unit: UnitId, loadout: Option<u16> },
    /// Lot P20, micro-lot 3: `unit` boards `carrier` (same side, within `transport::EMBARK_RANGE`,
    /// carrier stopped or on the ground, room aboard); done after the delay of the carrier
    /// (decision D4), the conditions checked again then. Appended last.
    Embark { unit: UnitId, carrier: UnitId },
    /// Lot P20, micro-lot 4: `carrier` sets all its passengers down, on foot with an order to wait,
    /// once it is stopped or on the ground and its delay (decision D4) is over, around itself on
    /// land (a ship: the nearest shore within `transport::SHORE_REACH`). Given while it moves, it
    /// waits for the stop: a route, then a disembarking. Appended last.
    Disembark { carrier: UnitId },
    /// Lot P20, micro-lot 4: the aircraft `carrier` drops all its passengers when it passes within
    /// `transport::DROP_RADIUS` of (`lat`, `lon`) in radians, spread around the point on land
    /// (decision D6: the fall is not modelled). Appended last.
    Airdrop { carrier: UnitId, lat: f64, lon: f64 },
    /// Lot P20: `carrier` goes on with its orders (route, patrol, move) and, once within
    /// `transport::HALT_RADIUS` of (`lat`, `lon`) in radians, halts, sets all its passengers down
    /// after its delay (decision D4), then takes its task up again: a set-down at a point of its
    /// route. Not for a fixed-wing aircraft (`Airdrop`). Appended last.
    DisembarkAt { carrier: UnitId, lat: f64, lon: f64 },
    /// Registry 46.16 (P, 19/12/2026): `unit` (an aircraft, a ship or a submarine) escorts `target`,
    /// a unit of its side or a contact of its side's picture, keeping station on it until the
    /// target is lost, it goes home, or another order of route, attack or mission. Appended last.
    Follow { unit: UnitId, target: follow::FollowTarget },
    /// Lot P26: stand-off release of a strike mission (strict policy): the release circle around
    /// the zone centre and the declared munition transit, `None` to take it off; see
    /// `Engine::set_release_line`. Planning at the headquarters: no order delay. Appended last.
    SetReleaseLine { id: u32, line: Option<strikes::ReleaseLine> },
    /// Registry 48.4: move the zone (centre `lat`, `lon` in radians, both or neither; `radius` in
    /// m) and/or change the altitude (`alt`, m) of an open mission of `side`; `None` keeps a field.
    /// See `Engine::set_mission_area`. Planning at the headquarters: no order delay. Appended last
    /// (save format 64).
    SetMissionArea { id: u32, side: u8, lat: Option<f64>, lon: Option<f64>, radius: Option<f64>, alt: Option<f64> },
    /// Registry 48.2: change the value, phase and zone (or unit, tolerance, end) of an objective
    /// of `side`, which keeps its kind; see `Engine::edit_objective`. Planning at the
    /// headquarters: no order delay. Appended last (needs a save format bump).
    EditObjective { id: u32, side: u8, edit: missions::ObjectiveEdit },
    /// Registry 50.7: the unit of `side` keeps `pct` % (0 to 100, 0 clears it) of each weapon it
    /// carries now from its own automatic fire (`Engine::set_fire_reserve`). Appended last
    /// (needs a save format bump).
    SetFireReserve { side: u8, unit: UnitId, pct: u8 },
    /// Registry 48.5: mission `id` of `side` takes the polygon zone of mission `from` of the same
    /// side (a re-attack keeps the outline of the mission it repeats). Planning at the
    /// headquarters: no order delay. Appended last (needs a save format bump).
    CopyMissionShape { id: u32, side: u8, from: u32 },
    /// Registry 51.11: side or unit ammunition economy. None clears the override.
    /// Appended last (save format 67).
    SetAmmoEconomy { side: u8, unit: Option<UnitId>, on: Option<bool> },
}

/// Kinds of jammers of `Command::SetJammer` (lot M30a, point 27.22).
pub const JAM_RADAR: u8 = 0;
pub const JAM_COMMS: u8 = 1;
pub const JAM_GNSS: u8 = 2;
pub const JAM_SATCOM: u8 = 3;
pub const JAM_LASER: u8 = 4;

/// Point 27.19: entries of the engagement log already read for the fire signatures (a memo,
/// not part of the simulated state: after a load the log is read once more, its launches being
/// of earlier ticks).
#[derive(Resource, Default)]
struct FireScan(usize);

/// Point 27.19 (H, to be validated by P): a ground unit demolishes a bridge within this distance
/// of it (m), this long after the order (s): reconnaissance of the bridge and placing of the charges.
pub const DEMOLITION_RANGE: f64 = 300.0;
pub const DEMOLITION_S: f64 = 900.0;

impl Command {
    pub fn unit(&self) -> UnitId {
        match *self {
            Command::Goto { unit, .. } | Command::SetSpeed { unit, .. } | Command::SetHeading { unit, .. }
            | Command::SetAltitude { unit, .. } | Command::Stop { unit } | Command::Patrol { unit, .. }
            | Command::ReturnToBase { unit } | Command::HoldOnGround { unit, .. } | Command::SetEmission { unit, .. } | Command::SetEmcon { unit, .. }
            | Command::Fire { unit, .. } | Command::SetJamming { unit, .. } | Command::SetRoe { unit, .. } | Command::PopSmoke { unit } | Command::FireAt { unit, .. }
            | Command::SetRadioSilence { unit, .. } | Command::AssignMission { unit, .. } | Command::LeaveMission { unit } | Command::Attack { unit, .. } | Command::CancelAttack { unit } | Command::SetRoads { unit, .. } | Command::ClearRoe { unit }
            | Command::LayMines { unit, .. } | Command::Replenish { unit, .. } | Command::Dip { unit, .. } | Command::AsatTarget { unit, .. } | Command::SetJammer { unit, .. } | Command::DemolishBridge { unit, .. } | Command::AirRefuel { unit, .. }
            | Command::StayOnGround { unit } | Command::TakeOff { unit } | Command::LaunchUuv { unit } | Command::RecoverUuv { unit } | Command::SetUnitLoadout { unit, .. } | Command::Embark { unit, .. } | Command::Follow { unit, .. }
            | Command::SetFireReserve { unit, .. } => unit,
            Command::Disembark { carrier } | Command::Airdrop { carrier, .. } | Command::DisembarkAt { carrier, .. } => carrier,
            Command::SetDomainRoe { level: weapons::Level::Unit, unit, .. } => unit,
            Command::SetDomainRoe { .. } | Command::SetLevelEmcon { .. } | Command::DefineObjective { .. } | Command::RemoveObjective { .. } => UnitId(u32::MAX),
            Command::SetSideRoe { .. } | Command::BreakBridge { .. } | Command::FormationGoto { .. } | Command::FormationStop { .. }
            | Command::DefineMission { .. } | Command::DefineResupply { .. } | Command::CancelMission { .. } | Command::SetLevelRoe { .. }
            | Command::SpaceRequest { .. } | Command::SpaceCancel { .. } | Command::SetSpaceRoe { .. } | Command::AsatCancel { .. }
            | Command::RequestEscalation { .. } | Command::RequestDeescalation { .. } | Command::GeoDecision { .. }
            | Command::CyberStart { .. } | Command::CyberCancel { .. } | Command::SetCyberPosture { .. } | Command::SetMissionLinks { .. } | Command::DefineCoordGroup { .. }
            | Command::SetStrikePlan { .. } | Command::SetGroupTot { .. } | Command::SetAirLogistics { .. } | Command::SetMissionLoadout { .. } | Command::EditFlightPlan { .. } | Command::SetEscortJam { .. } | Command::SetReleaseLine { .. }
            | Command::DelegateUnit { .. } | Command::Delegate { .. } | Command::DeclareChannel { .. } | Command::RetaskMission { .. }
            | Command::DefineRoeZone { .. } | Command::AddRoeZonePoint { .. } | Command::RemoveRoeZone { .. } | Command::SetPosture { .. } | Command::SetMissionArea { .. }
            | Command::CopyMissionShape { .. } | Command::EditObjective { .. } => UnitId(u32::MAX),
            | Command::SetMissionObjective { .. } | Command::FormGroup { .. } | Command::GroupAdd { .. } | Command::GroupRemove { .. }
            | Command::SetGroupLeader { .. } | Command::SetGroupStyle { .. } | Command::DissolveGroup { .. } => UnitId(u32::MAX),
            Command::SetWeaponDoctrine { unit, .. } | Command::SetAirTactic { unit, .. } | Command::SetSubReflex { unit, .. } | Command::SetShootScoot { unit, .. } | Command::SetAmmoEconomy { unit, .. } => unit.unwrap_or(UnitId(u32::MAX)),
        }
    }
}

/// One journaled order: the tick it is applied at and its submission sequence number.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct JournalEntry { pub tick: Tick, pub seq: u64, pub command: Command }

/// Simulation rates. Each runs at its own period with a phase offset that spreads the load:
/// the slow schedules never fall on the same tick as each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rate { Hz100, Hz10, Hz1, Hz01 }

impl Rate {
    pub const ALL: [Rate; 4] = [Rate::Hz100, Rate::Hz10, Rate::Hz1, Rate::Hz01];
    /// (period, phase) in ticks.
    pub fn period_phase(self) -> (u64, u64) {
        match self { Rate::Hz100 => (1, 0), Rate::Hz10 => (10, 0), Rate::Hz1 => (100, 50), Rate::Hz01 => (1000, 505) }
    }
    pub fn due(self, t: Tick) -> bool { let (p, ph) = self.period_phase(); t.0 % p == ph % p }
}

#[derive(Resource)]
pub(crate) struct Clock { pub seed: u64, pub tick: Tick }

#[derive(Resource, Default)]
pub(crate) struct Orders {
    pub next_seq: u64,
    /// Orders waiting for their tick, keyed by (tick, sequence).
    pub pending: BTreeMap<(Tick, u64), Command>,
    pub journal: Vec<JournalEntry>,
}

/// Counters for reports and tests.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stats { pub orders_applied: u64, pub orders_rejected: u64, pub arrivals: u64, pub crashes: u64 }

/// Flight models of the aircraft types in play, indexed by `Motion::Air`.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AirModels(pub Vec<crate::flight::AirModel>);

/// Patrol routes: lists of (lat, lon) in radians, indexed by `Task::Patrol`.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Routes(pub Vec<Vec<(f64, f64)>>);

/// Turnaround of an aircraft at its base (s): landing, refuelling, take-off.
pub const TURNAROUND_S: f64 = 45.0 * 60.0;

/// Ship and submarine models in play, indexed by `Motion::Sea`.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SeaModels(pub Vec<crate::naval::SeaModel>);

/// sub-noise-v2 (registry 26.5): acoustic generation of each sea model (indexed as `SeaModels`):
/// 1 older, 2 intermediate, 3 recent nuclear submarine; 0 or absent: unspecified (intermediate
/// for a nuclear boat, unused for other plants). Set by the scenario loader from the year of
/// entry into service (`sense::nuclear_generation`). Kept apart from `SeaModel` so that the
/// layout of the saved models does not change (appended to the image, format 55; read as none before).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SubNoise(pub Vec<u8>);

/// Ground vehicle models in play, indexed by `Motion::Ground`.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GroundModels(pub Vec<crate::ground::GroundModel>);

/// Land data (elevation, cover) read by ground vehicles. External to the saved image: a save is
/// resumed with the same geographic data (checked by its fingerprint at load time, lot P3.10).
#[derive(Resource, Clone)]
pub struct LandData(pub std::sync::Arc<dyn crate::ground::Land>);

/// Road network of the theatre (lot P6.2): an input like the land data, not saved.
#[derive(Resource, Clone, Default)]
pub struct RoadsData(pub Option<std::sync::Arc<crate::roads::RoadNet>>);

/// Ground vehicles told to keep off the roads (lot P9.3 bis).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OffRoad(pub BTreeSet<UnitId>);

/// Road routes being driven, by unit (lot P6.2).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Drives(pub BTreeMap<UnitId, Vec<crate::roads::Waypoint>>);

/// A formation (lot P6.3): name and vehicles, leader first.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FormationRec { pub name: String, pub units: Vec<UnitId> }

/// Formations in play, indexed by `Command::FormationGoto`.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Formations(pub Vec<FormationRec>);

/// Spacing of a column on the road (m) and of a line abreast across country (m).
pub const COLUMN_GAP: f64 = 50.0;
pub const LINE_GAP: f64 = 100.0;
/// Gaps abreast of a squadron and of a naval group sent together (lot P16.6), m.
pub const AIR_GAP: f64 = 500.0;
pub const SEA_GAP: f64 = 1000.0;

/// Combat mass (kg) of each ground model, for bridge capacities (lot P6.2); 0 = unknown.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GroundMasses(pub Vec<f64>);

/// Destroyed bridges: road sections (lot P6.2).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BrokenBridges(pub std::collections::BTreeSet<u32>);


/// Wind (east, north, m/s), uniform until the weather of P3.6.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Wind { pub east: f64, pub north: f64 }

/// UTC date and time of tick 0 (Unix seconds), set by the scenario (lot P3.7).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Epoch { pub unix_start: f64 }

/// Weather of the theatre (lot P3.6): zones and timelines set by the scenario.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WeatherData(pub crate::weather::Weather);

/// The engine: one simulated world and its schedules.
pub struct Engine {
    world: World,
    schedules: Vec<(Rate, Schedule)>,
    /// UnitId → entity, kept sorted (BTreeMap) so every lookup and iteration is deterministic.
    index: BTreeMap<UnitId, Entity>,
    /// AI commanders by side (lot P8.1), sorted by side.
    commanders: Vec<Box<dyn ai::Commander>>,
}

fn schedule(rate: Rate) -> Schedule {
    let mut s = Schedule::default();
    s.set_executor(SingleThreadedExecutor::new());
    match rate {
        Rate::Hz10 => { s.add_systems((decks::deck_ops, motion::move_fast, transport::carry_ops, weapons::step, weapons::apply_effects, combat::resolve_shots).chain()); }
        Rate::Hz1 => { s.add_systems((motion::move_slow, motion::drop_finished_drives, combat::clear_smoke, comms::networks, sense::detect, damage::evolve, damage::repairs, sense::detect_munitions, weapons::auto_engage, combat::auto_fire, navalops::naval_ops).chain()); }
        Rate::Hz100 | Rate::Hz01 => {} // filled by P3 (environment), P4 (sensors), P5 (weapons), P8 (AI)
    }
    s
}

impl Engine {
    pub fn new(seed: u64) -> Engine {
        let mut world = World::new();
        world.insert_resource(Clock { seed, tick: Tick(0) });
        world.insert_resource(Orders::default());
        world.insert_resource(ai::AiData::default());
        world.insert_resource(missions::Plans::default());
        world.insert_resource(strikes::StrikePlans::default());
        world.insert_resource(transport::Carried::default());
        world.insert_resource(transport::Lift::default());
        world.insert_resource(Stats::default());
        world.insert_resource(AirModels::default());
        world.insert_resource(SeaModels::default());
        world.insert_resource(SubNoise::default());
        world.insert_resource(GroundModels::default());
        world.insert_resource(LandData(std::sync::Arc::new(crate::ground::Flat)));
        world.insert_resource(WeatherData::default());
        world.insert_resource(Epoch::default());
        world.insert_resource(space::Space::default());
        world.insert_resource(space::SpaceCache::default());
        world.insert_resource(space::ZonePasses::default());
        world.insert_resource(gnss::GnssGrid::default());
        world.insert_resource(gnss::GnssJam::default());
        world.insert_resource(satcom::SatcomJam::default());
        world.insert_resource(linkloss::LinkLoss::default());
        world.insert_resource(weapons::RoeExt::default());
        world.insert_resource(events::ScenarioEvents::default());
        world.insert_resource(navmissions::NavMissions::default());
        world.insert_resource(groups::GroupOps::default());
        world.insert_resource(landmis::LandMissions::default());
        world.insert_resource(early_warning::EarlyWarning::default());
        world.insert_resource(counterspace::CounterSpace::default());
        world.insert_resource(geopol::Geopolitics::default());
        world.insert_resource(geopol::GeoGrid::default());
        world.insert_resource(cyber::Cyber::default());
        world.insert_resource(intel::SpaceIntel::default());
        world.insert_resource(Routes::default());
        world.insert_resource(shapes::Shapes::default());
        world.insert_resource(uuvops::UuvOps::default());
        world.insert_resource(RoadsData::default());
        world.insert_resource(Drives::default());
        world.insert_resource(OffRoad::default());
        world.insert_resource(comms::Realism::default());
        world.insert_resource(BrokenBridges::default());
        world.insert_resource(GroundMasses::default());
        world.insert_resource(Formations::default());
        world.insert_resource(combat::Battlefield::default());
        world.insert_resource(combat::Vehicles::default());
        world.insert_resource(combat::DirectModels::default());
        world.insert_resource(weapons::Batteries::default());
        world.insert_resource(weapons::Loiterers::default());
        world.insert_resource(logistics::Logistics::default());
        world.insert_resource(sense::SensorModels::default());
        world.insert_resource(sense::Fits::default());
        world.insert_resource(sense::Pictures::default());
        world.insert_resource(sense::Signatures::default());
        world.insert_resource(sense::LosMemo::default());
        world.insert_resource(sense::Acoustics::new(std::sync::Arc::new(crate::acoustic::Isovelocity)));
        world.insert_resource(weapons::WeaponModels::default());
        world.insert_resource(weapons::Arsenals::default());
        world.insert_resource(weapons::Munitions::default());
        world.insert_resource(weapons::EngageLog::default());
        world.insert_resource(weapons::PendingEffects::default());
        world.insert_resource(weapons::Harms::default());
        world.insert_resource(sense::Jammers::default());
        world.insert_resource(damage::Hulls::default());
        world.insert_resource(damage::Structures::default());
        world.insert_resource(damage::Closures::default());
        world.insert_resource(damage::Airbases::default());
        world.insert_resource(decks::Decks::default());
        world.insert_resource(navalops::NavalOps::default());
        world.insert_resource(navalops::MineSettings::default());
        world.insert_resource(navalops::MineRisk::default());
        world.insert_resource(navalops::MineChannels::default());
        world.insert_resource(airtactics::AirTactics::default());
        world.insert_resource(airtactics::AirRules::default());
        world.insert_resource(airlog::AirLogistics::default());
        world.insert_resource(airlog::UnitLoadouts::default());
        world.insert_resource(subreflex::SubReflex::default());
        world.insert_resource(flightplan::FlightPlans::default());
        world.insert_resource(subreflex::SubHold::default());
        world.insert_resource(weaponloc::WeaponLocating::default());
        world.insert_resource(ai::AiScopes::default());
        world.insert_resource(ai::DelegationDraft::default());
        world.insert_resource(damage::SensorPlaces::default());
        world.insert_resource(damage::DamageControl::default());
        world.insert_resource(missions::ObjectiveHolds::default());
        world.insert_resource(emplace::Emplacement::default());
        world.insert_resource(flightplan::PlanExt::default());
        world.insert_resource(ends::Ends::default());
        world.insert_resource(weapons::Roe::default());
        world.insert_resource(weapons::Attacks::default());
        world.insert_resource(follow::Follows::default());
        world.insert_resource(strikes::ReleaseLines::default());
        world.insert_resource(weapons::FireReserve::default());
        world.insert_resource(weapons::AmmoEconomy::default());
        world.insert_resource(support::LaserFlags::default());
        world.insert_resource(weapons::Doctrine::default());
        world.insert_resource(weapons::DomainRoe::default());
        world.insert_resource(weapons::WeaponDoctrine::default());
        world.insert_resource(sense::LevelEmcon::default());
        world.insert_resource(sense::Threats::default());
        world.insert_resource(weapons::ReachCache::default());
        world.insert_resource(weapons::LaunchNotes::default());
        world.insert_resource(comms::Comms::default());
        Engine { world, schedules: Rate::ALL.iter().map(|&r| (r, schedule(r))).collect(), index: BTreeMap::new(), commanders: Vec::new() }
    }

    /// Create a unit; an id already in use is an error (scenarios must give unique ids).
    pub fn spawn(&mut self, s: UnitSpec) -> Result<(), String> {
        if self.index.contains_key(&s.id) { return Err(format!("unit {} already exists", s.id.0)); }
        if !(s.lat.is_finite() && s.lon.is_finite() && s.alt.is_finite() && s.max_speed.is_finite() && s.max_speed >= 0.0
             && s.spd.is_finite() && s.fuel.is_finite()) {
            return Err(format!("unit {}: invalid position, speed or fuel", s.id.0));
        }
        if let Motion::Air(i) = s.motion && i as usize >= self.world.resource::<AirModels>().0.len() {
            return Err(format!("unit {}: unknown flight model {i}", s.id.0));
        }
        if let Motion::Ground(i) = s.motion && i as usize >= self.world.resource::<GroundModels>().0.len() {
            return Err(format!("unit {}: unknown ground model {i}", s.id.0));
        }
        let (mut battery, mut aip) = (0.0, 0.0);
        if let Motion::Sea(i) = s.motion {
            let Some(m) = self.world.resource::<SeaModels>().0.get(i as usize) else { return Err(format!("unit {}: unknown sea model {i}", s.id.0)) };
            (battery, aip) = (m.battery_max, m.aip_max);
        }
        let u = Unit { id: s.id, side: s.side, platform: s.platform, lat: s.lat, lon: s.lon, alt: s.alt, hdg: s.hdg,
                       spd: s.spd, max_speed: s.max_speed, alive: true, task: Task::Idle, motion: s.motion,
                       fuel: s.fuel.max(0.0), cmd_spd: s.spd, cmd_alt: s.alt, vs: 0.0, battery, aip, home: s.home, mission: Mission::None };
        self.insert(u);
        Ok(())
    }

    fn insert(&mut self, u: Unit) { let e = self.world.spawn(u).id(); self.index.insert(u.id, e); }

    /// Register a flight model; returns its index for `Motion::Air`.
    pub fn add_air_model(&mut self, m: crate::flight::AirModel) -> u32 {
        let mut v = self.world.resource_mut::<AirModels>();
        v.0.push(m);
        (v.0.len() - 1) as u32
    }
    pub fn air_model(&self, i: u32) -> Option<&crate::flight::AirModel> { self.world.resource::<AirModels>().0.get(i as usize) }
    /// Register a ship or submarine model; returns its index for `Motion::Sea`.
    pub fn add_sea_model(&mut self, m: crate::naval::SeaModel) -> u32 {
        let mut v = self.world.resource_mut::<SeaModels>();
        v.0.push(m);
        (v.0.len() - 1) as u32
    }
    pub fn sea_model(&self, i: u32) -> Option<&crate::naval::SeaModel> { self.world.resource::<SeaModels>().0.get(i as usize) }
    /// Sets the acoustic generation (sub-noise-v2: 1 older, 2 intermediate, 3 recent) of sea model `i`.
    pub fn set_noise_generation(&mut self, i: u32, generation: u8) {
        let mut v = self.world.resource_mut::<SubNoise>();
        let i = i as usize;
        if v.0.len() <= i { v.0.resize(i + 1, 0); }
        v.0[i] = generation;
    }
    /// Registry 46.11 (P, 19/12/2026): the typical speeds (m/s) of a unit, for the speed buttons of
    /// its card, slowest first, each named by a key: from its own model, never a fixed value.
    /// Aircraft (flight model at its altitude): `loiter` (least drag), `cruise`, `military` (top
    /// speed without reheat) and `max` when reheat adds to it. Ships: `economic` (least fuel per
    /// distance on the engine table), `max`. Submarines: `silent` (machinery floor reached by flow
    /// noise, 5.9 kn, or cavitation inception of a nuclear boat at its depth), `aip` (top speed on
    /// the air-independent plant), `economic`, `max`. Ground vehicles: `economic`, `off_road` (road
    /// speed on open ground), `road` (top road speed); infantry: `walk`.
    pub fn speed_marks(&self, u: &Unit) -> Vec<(&'static str, f64)> {
        // Least fuel per metre on a (speed, flow) table, the stationary rows left out.
        fn economic(rows: &[(f64, f64)]) -> Option<f64> {
            rows.iter().filter(|r| r.0 > 0.5 && r.1 > 0.0).min_by(|a, b| (a.1 / a.0).total_cmp(&(b.1 / b.0))).map(|r| r.0)
        }
        let mut out: Vec<(&'static str, f64)> = Vec::new();
        match u.motion {
            Motion::Air(i) => if let Some(m) = self.air_model(i) {
                let h = u.alt.max(0.0);
                let mil = m.v_mil(h);
                out.extend([("loiter", m.v_loiter(h)), ("cruise", m.v_cruise(h)), ("military", mil)]);
                if m.v_max(h) > mil + 5.0 { out.push(("max", m.v_max(h))); }
            },
            Motion::Sea(i) => if let Some(m) = self.sea_model(i) {
                use crate::naval::Store;
                let h = u.alt;
                if m.submarine {
                    let nuclear = m.plants.iter().any(|p| p.store == Store::Unlimited);
                    out.push(("silent", if nuclear { sense::cavitation_speed(self.noise_generation(i), -h) } else { sense::SUB_FLOW_KNEE }));
                    if let Some(p) = m.plants.iter().find(|p| p.store == Store::Aip) { out.push(("aip", p.v_max(h.min(-20.0)))); }
                }
                let eco = m.plants.iter().filter(|p| p.store == Store::Fuel && p.works_at(h)).filter_map(|p| economic(&p.band(h).rows)).reduce(f64::min);
                if let Some(v) = eco { out.push(("economic", v)); }
                out.push(("max", u.max_speed));
            },
            Motion::Ground(i) => if let Some(m) = self.ground_model(i) {
                if m.is_foot() { out.push(("walk", m.road_speed)); } else {
                    if let Some(v) = economic(&m.rows) { out.push(("economic", v)); }
                    out.push(("off_road", m.road_speed * crate::ground::Cover::Grass.factor(m.tracked)));
                    out.push(("road", m.road_speed));
                }
            },
            Motion::Kinematic => {}
        }
        // Within the unit's top speed, slowest first, one button per speed (2 m/s apart at least).
        let top = u.max_speed;
        let mut marks: Vec<(&'static str, f64)> = out.into_iter().filter(|(_, v)| v.is_finite() && *v > 0.0).map(|(k, v)| (k, v.min(top))).collect();
        marks.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut kept: Vec<(&'static str, f64)> = Vec::new();
        for (k, v) in marks {
            match kept.last_mut() {
                Some(last) if v - last.1 < 2.0 => { if k == "max" || k == "road" || k == "military" { *last = (k, v); } }
                _ => kept.push((k, v)),
            }
        }
        kept
    }
    /// Acoustic generation of sea model `i` (0: unspecified).
    pub fn noise_generation(&self, i: u32) -> u8 { self.world.resource::<SubNoise>().0.get(i as usize).copied().unwrap_or(0) }
    /// Deepest depth a submarine may hold where it is because of the sea floor (m, negative) and
    /// the depth of the floor (m, positive); `None` for another unit or without ocean data.
    pub fn seabed_limit(&self, id: UnitId) -> Option<(f64, f64)> {
        let u = self.unit(id)?;
        let Motion::Sea(i) = u.motion else { return None };
        let m = self.sea_model(i).filter(|m| m.submarine)?;
        motion::seabed_floor_limit(self.world.resource::<sense::Acoustics>(), self.world.resource::<Epoch>(), self.tick(), u.lat, u.lon, m.length)
    }
    /// Register a ground vehicle model; returns its index for `Motion::Ground`.
    pub fn add_ground_model(&mut self, m: crate::ground::GroundModel) -> u32 {
        let mut v = self.world.resource_mut::<GroundModels>();
        v.0.push(m);
        (v.0.len() - 1) as u32
    }
    /// Register a formation; returns its number for `Command::FormationGoto`.
    pub fn add_formation(&mut self, name: &str, units: Vec<UnitId>) -> u32 {
        let mut f = self.world.resource_mut::<Formations>();
        f.0.push(FormationRec { name: name.to_string(), units });
        (f.0.len() - 1) as u32
    }
    /// Planned target (lot P10.105): side `side` knows the fixed installation `target` from the
    /// start, as an identified contact that never ages out. Returns the contact number, or
    /// `None` if there is no such unit or it already is a planned target of that side.
    pub fn add_planned_target(&mut self, side: u8, target: UnitId) -> Option<u32> {
        let t = self.tick();
        let u = self.unit(target)?;
        let dom = match sense::domain_of(&u) { 0 => sense::LAND, d => d };
        let mut pics = self.world.resource_mut::<sense::Pictures>();
        let pic = pics.0.entry(side).or_default();
        if pic.tracks.values().any(|tr| tr.planned() && tr.src == target) { return None; }
        pic.next_contact += 1;
        let c = pic.next_contact;
        pic.tracks.insert(c, sense::Track { contact: c, first: t, last: t, lat: u.lat, lon: u.lon, alt: u.alt, hdg: 0.0, spd: 0.0,
            error: sense::PLANNED_ERROR, class: sense::Class::Identified, domain: dom, by: 0, hits: sense::PLANNED_HITS,
            vn: 0.0, ve: 0.0, cpv: 0.0, cvv: 0.0, fix: t, solved: true, sensed: dom, bearings: Vec::new(), src: target, covered: Default::default() });
        Some(c)
    }
    pub fn formations(&self) -> &[FormationRec] { &self.world.resource::<Formations>().0 }
    /// Register a direct-fire weapon type (lot P6.4); returns its index for `combat::Gun::model`.
    pub fn add_direct_model(&mut self, m: combat::DirectModel) -> u32 {
        let v = &mut self.world.resource_mut::<combat::DirectModels>().0;
        v.push(m);
        (v.len() - 1) as u32
    }
    pub fn direct_model(&self, i: u32) -> Option<&combat::DirectModel> { self.world.resource::<combat::DirectModels>().0.get(i as usize) }
    /// Make a unit a combat vehicle: protection, fire control and direct-fire weapons (lot P6.4).
    pub fn set_vehicle(&mut self, unit: UnitId, v: combat::Vehicle) -> Result<(), String> {
        if !self.index.contains_key(&unit) { return Err(format!("unit {} does not exist", unit.0)); }
        let n = self.world.resource::<combat::DirectModels>().0.len();
        if let Some(g) = v.guns.iter().find(|g| g.model as usize >= n) { return Err(format!("unit {}: unknown direct-fire model {}", unit.0, g.model)); }
        self.world.resource_mut::<combat::Vehicles>().0.insert(unit, v);
        Ok(())
    }
    pub fn vehicle(&self, unit: UnitId) -> Option<&combat::Vehicle> { self.world.resource::<combat::Vehicles>().0.get(&unit) }
    /// Form an air-defence battery (lot P6.8); returns its index.
    pub fn add_battery(&mut self, b: weapons::Battery) -> Result<u32, String> {
        if let Some(id) = b.members.iter().chain(b.cp.iter()).find(|id| !self.index.contains_key(id)) { return Err(format!("battery {}: unit {} does not exist", b.name, id.0)); }
        let v = &mut self.world.resource_mut::<weapons::Batteries>().0;
        v.push(b);
        Ok((v.len() - 1) as u32)
    }
    pub fn batteries(&self) -> &[weapons::Battery] { &self.world.resource::<weapons::Batteries>().0 }
    /// Smoke clouds and recent shots.
    pub fn battlefield(&self) -> &combat::Battlefield { self.world.resource::<combat::Battlefield>() }
    /// Direct fire order (lot P6.5).
    fn fire_at(&mut self, unit: UnitId, target: UnitId, gun: usize, round: Option<combat::Round>, t: Tick) -> Result<combat::Shot, combat::Refusal> {
        let get = |id: UnitId| self.index.get(&id).and_then(|&e| self.world.get::<Unit>(e)).cloned();
        let (Some(s), Some(tg)) = (get(unit), get(target)) else { return Err(combat::Refusal::NoUnit) };
        let land = self.world.resource::<LandData>().0.clone();
        let memo = self.world.resource::<sense::LosMemo>().clone();
        let models = self.world.resource::<combat::DirectModels>().clone();
        let night = sense::domain_of(&s) == sense::AIR && support::dark(self.world.resource(), t, tg.lat, tg.lon);
        let laser = self.world.resource::<support::LaserFlags>();
        let marker = if let Some(m) = self.vehicle(unit).and_then(|v| v.guns.get(gun)).and_then(|g| models.0.get(g.model as usize).filter(|m| laser.direct(g.model, &m.name))) {
            let markers = support::Markers { laser, fits: self.world.resource(), models: self.world.resource(), land: land.as_ref(), memo: &memo };
            let Some(provider) = markers.provider(self.units().iter(), &s, support::Mark::Endpoint(&tg), night) else {
                support::note(&mut self.world.resource_mut(), t, &s, "blocked", &m.name);
                return Err(combat::Refusal::NoSight);
            };
            Some(provider)
        } else { None };
        let r = self.world.resource_scope(|w, mut bf: Mut<combat::Battlefield>| {
            let mut vs = w.resource_mut::<combat::Vehicles>();
            combat::fire(&mut bf, &mut vs, &models, land.as_ref(), &memo, t, &s, &tg, gun, round, 0.0, night)
        });
        if let Ok(shot) = r {
            if let Some(provider) = marker {
                support::note(&mut self.world.resource_mut(), t, &s, if night { "thermal" } else { "mark" }, &provider.0.to_string());
            }
            if sense::domain_of(&s) == sense::AIR && let Some(m) = models.0.get(shot.model as usize) {
                support::note(&mut self.world.resource_mut(), t, &s, if shot.range > support::CLOSE { "far" } else { "close" }, &m.name);
                if night && matches!(m.kind, combat::DKind::Autocannon | combat::DKind::Rocket) {
                    support::note(&mut self.world.resource_mut(), t, &s, "night", &m.name);
                }
            }
            self.world.resource_mut::<weapons::EngageLog>().push(weapons::Event::DirectShot { t, shot: shot.id, shooter: unit, target, model: shot.model, round: shot.round, p_hit: shot.p_hit });
        }
        r
    }
    /// Fire a smoke salvo: the vehicle must be alive and have one left.
    fn pop_smoke(&mut self, unit: UnitId, t: Tick) -> bool {
        let Some(u) = self.index.get(&unit).and_then(|&e| self.world.get::<Unit>(e)).filter(|u| u.alive).cloned() else { return false };
        let left = self.world.resource::<combat::Vehicles>().0.get(&unit).map_or(0, |v| v.smoke);
        if left == 0 { return false; }
        if let Some(v) = self.world.resource_mut::<combat::Vehicles>().0.get_mut(&unit) { v.smoke -= 1; }
        let wind = self.weather().at(t, u.lat, u.lon).wind_at(2.0);
        self.world.resource_mut::<combat::Battlefield>().lay_smoke(&u, t, wind);
        true
    }

    /// Combat mass (kg) of a ground model: bridges too weak for it are not used (lot P6.2).
    pub fn set_ground_mass(&mut self, model: u32, kg: f64) {
        let mut v = self.world.resource_mut::<GroundMasses>();
        if v.0.len() <= model as usize { v.0.resize(model as usize + 1, 0.0); }
        v.0[model as usize] = kg.max(0.0);
    }
    pub fn ground_mass(&self, model: u32) -> f64 { self.world.resource::<GroundMasses>().0.get(model as usize).copied().unwrap_or(0.0) }
    pub fn ground_model(&self, i: u32) -> Option<&crate::ground::GroundModel> { self.world.resource::<GroundModels>().0.get(i as usize) }
    /// Land data for ground vehicles (default: flat, unknown cover).
    /// Road network of the theatre (lot P6.2); like the land, set again after loading a save.
    pub fn set_roads(&mut self, net: std::sync::Arc<crate::roads::RoadNet>) { self.world.insert_resource(RoadsData(Some(net))); }
    pub fn roads(&self) -> Option<std::sync::Arc<crate::roads::RoadNet>> { self.world.resource::<RoadsData>().0.clone() }
    /// Road route a unit is driving, if any.
    pub fn drive(&self, unit: UnitId) -> Option<&[crate::roads::Waypoint]> { self.world.resource::<Drives>().0.get(&unit).map(Vec::as_slice) }
    pub fn broken_bridges(&self) -> &std::collections::BTreeSet<u32> { &self.world.resource::<BrokenBridges>().0 }

    /// Attach the land data (a pure input: the simulated state does not change).
    pub fn set_land(&mut self, land: std::sync::Arc<dyn crate::ground::Land>) { self.world.insert_resource(LandData(land)); self.world.insert_resource(sense::LosMemo::default()); }
    /// Set the ground vehicles of a new scenario on the land, once it is attached (lot P6.10):
    /// each takes the height of the ground (a vehicle that has not moved would otherwise keep the
    /// altitude of its spawn, 0 m, and be hidden below the relief); one standing on water (a
    /// point a little off the shore, a formation laid out across a lake) moves to the nearest dry
    /// ground. Called by the scenario loaders, never on a save or a replay.
    pub fn settle_ground(&mut self) {
        let ground: Vec<(UnitId, f64, f64)> = self.units().iter().filter(|u| u.alive && matches!(u.motion, Motion::Ground(_)))
            .map(|u| { let (la, lo) = self.dry(u.lat, u.lon); (u.id, la, lo) }).collect();
        for (id, la, lo) in ground {
            let h = self.world.resource::<LandData>().0.elevation(la, lo);
            let e = self.index[&id];
            let mut u = self.world.get_mut::<Unit>(e).expect("indexed entity has a Unit");
            (u.lat, u.lon, u.alt) = (la, lo, h);
        }
    }
    /// The point itself if it is not water, else the nearest dry point found on rings 30 m apart
    /// (16 bearings each, from north clockwise) up to 3 km; the point itself if none.
    pub fn dry(&self, lat: f64, lon: f64) -> (f64, f64) {
        let land = &self.world.resource::<LandData>().0;
        if land.cover(lat, lon) != crate::ground::Cover::Water { return (lat, lon); }
        for k in 1..=100 {
            for b in 0..16 {
                let (la, lo) = motion::move_by(lat, lon, f64::from(b) * crate::math::PI / 8.0, 30.0 * f64::from(k));
                if land.cover(la, lo) != crate::ground::Cover::Water { return (la, lo); }
            }
        }
        (lat, lon)
    }
    pub fn land(&self) -> std::sync::Arc<dyn crate::ground::Land> { self.world.resource::<LandData>().0.clone() }
    /// Ocean data for the sonars (default: an isovelocity sea 100 m deep); not saved, re-attach
    /// after a load like the land data.
    /// Transmission-loss tables computed so far (diagnostics).
    pub fn sonar_tables(&self) -> usize { self.world.resource::<sense::Acoustics>().tables() }
    pub fn set_ocean(&mut self, ocean: std::sync::Arc<dyn crate::acoustic::OceanEnv>) { self.world.insert_resource(sense::Acoustics::new(ocean)); }
    /// Lot V0e: attaches ocean data already prepared (climatology and precomputed tables) and
    /// shared with other engines. The tables are pure functions of the ocean data, so a memo
    /// shared between engines gives the same results as one of their own.
    pub fn set_acoustics(&mut self, acoustics: sense::Acoustics) { self.world.insert_resource(acoustics); }
    /// Transmission-loss tables: precomputed file loaded before the run (decision of P, 21/11/2026).
    pub fn acoustics(&self) -> &sense::Acoustics { self.world.resource::<sense::Acoustics>() }
    /// Uniform wind everywhere (replaces the weather; tests and simple runs).
    pub fn set_wind(&mut self, w: Wind) {
        let speed = crate::math::sqrt(w.east * w.east + w.north * w.north);
        let from = crate::math::wrap_tau(crate::math::atan2(-w.east, -w.north));
        self.set_weather(crate::weather::Weather::uniform_wind(from, speed));
    }
    /// Register a patrol route (points in radians); returns its index for `Command::Patrol`.
    pub fn add_route(&mut self, points: Vec<(f64, f64)>) -> u32 {
        let mut r = self.world.resource_mut::<Routes>();
        r.0.push(points);
        (r.0.len() - 1) as u32
    }
    pub fn route(&self, i: u32) -> Option<&Vec<(f64, f64)>> { self.world.resource::<Routes>().0.get(i as usize) }

    /// Register a sensor model; returns its index for `sense::Fit::model`.
    pub fn add_sensor_model(&mut self, m: sense::SensorModel) -> u32 {
        let mut v = self.world.resource_mut::<sense::SensorModels>();
        v.0.push(m);
        (v.0.len() - 1) as u32
    }
    pub fn sensor_model(&self, i: u32) -> Option<&sense::SensorModel> { self.world.resource::<sense::SensorModels>().0.get(i as usize) }
    /// Register a communication means (lot P7.2); returns its index for `fit_comms`.
    pub fn add_comm_model(&mut self, m: comms::CommModel) -> u32 {
        let mut c = self.world.resource_mut::<comms::Comms>();
        c.models.push(m);
        (c.models.len() - 1) as u32
    }
    /// Role of a communication model, if it exists.
    pub fn comm_model_family(&self, model: u32) -> Option<u32> {
        self.world.resource::<comms::Comms>().models.get(model as usize).map(|m| m.family)
    }
    pub fn comm_model_role(&self, model: u32) -> Option<comms::CommRole> {
        self.world.resource::<comms::Comms>().models.get(model as usize).map(|m| m.role)
    }
    /// Fit communication means to a unit (replaces any previous fit); none: the unit is left out.
    pub fn fit_comms(&mut self, unit: UnitId, fits: Vec<comms::CommFit>) -> Result<(), String> {
        if !self.index.contains_key(&unit) { return Err(format!("unit {} does not exist", unit.0)); }
        let mut c = self.world.resource_mut::<comms::Comms>();
        if let Some(f) = fits.iter().find(|f| f.model as usize >= c.models.len()) { return Err(format!("unit {}: unknown comm model {}", unit.0, f.model)); }
        if fits.is_empty() { c.fits.remove(&unit); } else { c.fits.insert(unit, fits); }
        c.computed = None;
        Ok(())
    }
    /// Communications jammers of a unit (lot P7.5), switched by `Command::SetJamming`.
    pub fn fit_comm_jammers(&mut self, unit: UnitId, j: Vec<comms::CommJammer>) -> Result<(), String> {
        if !self.index.contains_key(&unit) { return Err(format!("unit {} does not exist", unit.0)); }
        if !j.is_empty() { self.world.resource_mut::<comms::Comms>().jammers.insert(unit, j); }
        Ok(())
    }
    /// Command post of a side (lot P7.6): the root of its network while it lives.
    pub fn set_command_post(&mut self, side: u8, unit: UnitId) { let mut c = self.world.resource_mut::<comms::Comms>(); c.posts.insert(side, unit); c.computed = None; }
    /// Order delay setting (lot P7.6, off by default).
    pub fn set_order_delays(&mut self, d: comms::OrderDelays) { self.world.resource_mut::<comms::Comms>().delays = d; }
    /// Realism of the networks (lot P9.9), set before the simulation starts. Off also drops the
    /// weapon datalinks, as before lot P7 (missiles updated in flight as long as they fly).
    pub fn set_net_mode(&mut self, m: comms::NetMode) {
        self.world.resource_mut::<comms::Realism>().nets = m;
        let mut c = self.world.resource_mut::<comms::Comms>();
        if m == comms::NetMode::Off { c.weapon_links.clear(); }
        c.computed = None;
    }
    pub fn net_mode(&self) -> comms::NetMode { self.world.resource::<comms::Realism>().nets }
    /// Band (Hz) heard by an ESM sensor model able to intercept communications (lot P7.7).
    pub fn set_esm_band(&mut self, model: u32, band: (f64, f64)) { self.world.resource_mut::<comms::Comms>().esm_bands.insert(model, band); }
    /// Command datalink of a weapon model (range in m; 0: none): see `comms::guided` (lot P7.4).
    pub fn set_weapon_link(&mut self, weapon: u32, range: f64) { self.world.resource_mut::<comms::Comms>().weapon_links.insert(weapon, range.max(0.0)); }
    /// Communication means, networks and transmitted detections (lot P7).
    pub fn comms(&self) -> &comms::Comms { self.world.resource::<comms::Comms>() }
    /// Fit sensors to a unit (replaces any previous fit).
    pub fn fit_sensors(&mut self, unit: UnitId, fits: Vec<sense::Fit>) -> Result<(), String> {
        if !self.index.contains_key(&unit) { return Err(format!("unit {} does not exist", unit.0)); }
        let n = self.world.resource::<sense::SensorModels>().0.len();
        if let Some(f) = fits.iter().find(|f| f.model as usize >= n) { return Err(format!("unit {}: unknown sensor model {}", unit.0, f.model)); }
        self.world.resource_mut::<sense::Fits>().0.insert(unit, fits);
        Ok(())
    }
    /// Register a signature type; returns its index for `set_signature`.
    pub fn add_signature(&mut self, s: sense::Signature) -> u32 {
        let mut v = self.world.resource_mut::<sense::Signatures>();
        v.models.push(s);
        (v.models.len() - 1) as u32
    }
    /// Give a unit a signature type (radar, optical, acoustic) as a target.
    pub fn set_signature(&mut self, unit: UnitId, sig: u32) -> Result<(), String> {
        if !self.index.contains_key(&unit) { return Err(format!("unit {} does not exist", unit.0)); }
        if sig as usize >= self.world.resource::<sense::Signatures>().models.len() { return Err(format!("unit {}: unknown signature {sig}", unit.0)); }
        self.world.resource_mut::<sense::Signatures>().of.insert(unit, sig);
        Ok(())
    }
    pub fn fits(&self, unit: UnitId) -> &[sense::Fit] { self.world.resource::<sense::Fits>().0.get(&unit).map(Vec::as_slice).unwrap_or(&[]) }
    /// Emission state of a unit, as its sensors stand.
    pub fn emcon(&self, unit: UnitId) -> sense::Emcon { sense::emcon_of(self.fits(unit), &self.world.resource::<sense::SensorModels>().0) }
    /// The tactical picture of a side (empty if it has detected nothing yet).
    pub fn picture(&self, side: u8) -> sense::Picture { self.world.resource::<sense::Pictures>().0.get(&side).cloned().unwrap_or_default() }
    /// Registry 46.6: how many aircraft an air contact holds (a raid: aircraft closer together
    /// than the sensors resolve are one contact): those it covers that are alive and still with
    /// its object; 1 for any other contact.
    pub fn raid_count(&self, tr: &sense::Track) -> u32 {
        let Some(o) = self.unit(tr.src) else { return 1 };
        if tr.sensed != sense::AIR || tr.covered.len() < 2 { return 1; }
        let n = tr.covered.iter().filter_map(|id| self.unit(*id))
            .filter(|u| u.alive && motion::distance(u.lat, u.lon, o.lat, o.lon) <= 2.0 * fusion::RAID_KEEP).count();
        n.max(1) as u32
    }

    /// Register a weapon type; returns its index for `weapons::Launcher::weapon`.
    pub fn set_weapon_laser_guided(&mut self, model: u32, guided: bool) {
        self.world.resource_mut::<support::LaserFlags>().weapons.insert(model, guided);
    }

    pub fn set_direct_laser_guided(&mut self, model: u32, guided: bool) {
        self.world.resource_mut::<support::LaserFlags>().direct.insert(model, guided);
    }

    pub fn set_laser_designator(&mut self, model: u32, designator: bool) {
        self.world.resource_mut::<support::LaserFlags>().sensors.insert(model, designator);
    }

    pub fn add_weapon_model(&mut self, m: weapons::WeaponModel) -> u32 {
        let mut v = self.world.resource_mut::<weapons::WeaponModels>();
        v.0.push(m);
        (v.0.len() - 1) as u32
    }
    pub fn weapon_model(&self, i: u32) -> Option<&weapons::WeaponModel> { self.world.resource::<weapons::WeaponModels>().0.get(i as usize) }
    /// Registry 50.3: geometry of a missile launch, for the session log (not simulated state).
    pub fn launch_note(&self, munition: u32) -> Option<weapons::LaunchNote> { self.world.get_resource::<weapons::LaunchNotes>().and_then(|n| n.0.get(&munition).copied()) }
    /// Make a weapon type a loitering munition with this flight endurance (s), lot P10.96: it may
    /// then be sent to search a zone (`weapons::Aim::Area`).
    pub fn set_loiter(&mut self, weapon: u32, endurance: f64) {
        if endurance > 0.0 { self.world.resource_mut::<weapons::Loiterers>().0.insert(weapon, endurance); }
    }
    /// Flight endurance of a loitering munition (s), `None` for any other weapon.
    pub fn loiter_endurance(&self, weapon: u32) -> Option<f64> { self.world.resource::<weapons::Loiterers>().0.get(&weapon).copied() }
    /// Registry 7.13: a unit written off outside combat (tests of the commanders' reactions to a
    /// loss): it is dead, still and idle, as after a ram; nothing is journaled.
    #[doc(hidden)]
    pub fn write_off(&mut self, unit: UnitId) -> bool {
        let Some(&e) = self.index.get(&unit) else { return false };
        let Some(mut x) = self.world.get_mut::<Unit>(e) else { return false };
        x.alive = false;
        x.spd = 0.0;
        x.task = Task::Idle;
        true
    }
    /// Give a unit its weapons (replaces any previous arsenal).
    /// Damage points of a unit (imported scale), lot P5.8.
    pub fn set_damage_points(&mut self, unit: UnitId, dp: f64) -> Result<(), String> {
        if !self.index.contains_key(&unit) { return Err(format!("unit {} does not exist", unit.0)); }
        if dp > 0.0 { self.world.resource_mut::<damage::Hulls>().0.insert(unit, damage::Hull::new(dp)); }
        Ok(())
    }
    /// Places of a ship's sensors (lot M28, point 1b.1): (index in its sensor fits, slice 0 fore,
    /// 1 centre, 2 machinery, 3 aft), published or by the loader's rule; the damage model places
    /// the others by its own rule.
    pub fn set_sensor_places(&mut self, unit: UnitId, mut places: Vec<(u16, u8)>) -> Result<(), String> {
        if !self.index.contains_key(&unit) { return Err(format!("unit {} does not exist", unit.0)); }
        let n = self.fits(unit).len();
        if let Some(p) = places.iter().find(|(i, s)| usize::from(*i) >= n || usize::from(*s) >= damage::SLICES) { return Err(format!("unit {}: bad sensor place {p:?}", unit.0)); }
        places.sort_unstable();
        places.dedup();
        let mut v = self.world.resource_mut::<damage::SensorPlaces>();
        if places.is_empty() { v.0.remove(&unit); } else { v.0.insert(unit, places); }
        Ok(())
    }
    /// Damage-control quality of a ship (registry 26.79, decision of P of 10/12/2026): multiplier of
    /// the effectiveness of its damage control, 1 for an average navy, from the base
    /// (`storm_data::Base::damage_control`).
    pub fn set_damage_control(&mut self, unit: UnitId, factor: f64) -> Result<(), String> {
        if !self.index.contains_key(&unit) { return Err(format!("unit {} does not exist", unit.0)); }
        if !factor.is_finite() || factor <= 0.0 { return Err(format!("unit {}: damage-control quality {factor} must be positive", unit.0)); }
        let mut v = self.world.resource_mut::<damage::DamageControl>();
        if factor == 1.0 { v.0.remove(&unit); } else { v.0.insert(unit, factor); }
        Ok(())
    }
    /// Damage-control quality of a ship (1 unless the base gives another).
    pub fn damage_control(&self, unit: UnitId) -> f64 { self.world.resource::<damage::DamageControl>().of(unit) }
    /// Published places of a ship's sensors (lot M28).
    pub fn sensor_places(&self, unit: UnitId) -> &[(u16, u8)] { self.world.resource::<damage::SensorPlaces>().0.get(&unit).map(Vec::as_slice).unwrap_or(&[]) }
    /// Whether a side's radars see a munition in flight (lot P5.9).
    pub fn threat_seen(&self, side: u8, munition: u32) -> bool { self.world.resource::<sense::Threats>().seen(side, munition, self.tick()) }
    /// Rules of engagement in force for a unit (lot P5.9).
    pub fn roe(&self, unit: UnitId) -> Option<weapons::RoeLevel> { self.unit(unit).map(|u| self.world.resource::<weapons::Roe>().of(&u, self.world.resource::<weapons::Doctrine>())) }

    /// Level a unit's rules come from (lot P9.5).
    pub fn roe_origin(&self, unit: UnitId) -> Option<weapons::Level> {
        let u = self.unit(unit)?;
        if self.world.resource::<weapons::Roe>().units.contains_key(&unit) { return Some(weapons::Level::Unit); }
        let doc = self.world.resource::<weapons::Doctrine>();
        if doc.inherited.contains_key(&unit) {
            let f = self.world.resource::<Formations>().0.iter().position(|f| f.units.contains(&unit)).map(|i| i as u32);
            if let Some(f) = f && doc.formations.contains_key(&f) { return Some(weapons::Level::Formation(f)); }
            if let Some(m) = self.mission_of(unit) && doc.missions.contains_key(&m) { return Some(weapons::Level::Mission(m)); }
        }
        Some(weapons::Level::Side(u.side))
    }

    /// Rules of engagement of a side (lot P9.5).
    pub fn side_roe(&self, side: u8) -> weapons::RoeLevel { self.world.resource::<weapons::Roe>().sides.get(&side).copied().unwrap_or_default() }

    /// Rules set on a mission or a formation (lot P9.5).
    pub fn doctrine(&self) -> &weapons::Doctrine { self.world.resource::<weapons::Doctrine>() }

    /// Rebuild the rules each unit inherits from its formation or its mission (lot P9.5).
    fn refresh_doctrine(&mut self) {
        self.refresh_domain_roe();
        if self.world.resource::<weapons::Doctrine>().is_empty() && self.world.resource::<weapons::Doctrine>().inherited.is_empty() { return; }
        let doc = self.world.resource::<weapons::Doctrine>().clone();
        let mut inherited = BTreeMap::new();
        for (i, f) in self.world.resource::<Formations>().0.iter().enumerate() {
            if let Some(&l) = doc.formations.get(&(i as u32)) { for &u in &f.units { inherited.insert(u, l); } }
        }
        for (id, m) in self.world.resource::<missions::Plans>().missions.iter() {
            if m.state != missions::MissionState::Active { continue; }
            let Some(&l) = doc.missions.get(id) else { continue };
            for u in m.legs.keys() { inherited.entry(*u).or_insert(l); }
        }
        self.world.resource_mut::<weapons::Doctrine>().inherited = inherited;
    }
    /// Domain rules inherited from formations (first) and missions (lot P9.5).
    fn refresh_domain_roe(&mut self) {
        let dr = self.world.resource::<weapons::DomainRoe>();
        if dr.missions.is_empty() && dr.formations.is_empty() && dr.inherited.is_empty() { return; }
        let (fm, ms) = (dr.formations.clone(), dr.missions.clone());
        let mut inherited: BTreeMap<UnitId, [u8; 4]> = BTreeMap::new();
        for (i, f) in self.world.resource::<Formations>().0.iter().enumerate() {
            if let Some(a) = fm.get(&(i as u32)) { for &u in &f.units { inherited.insert(u, *a); } }
        }
        for (id, m) in self.world.resource::<missions::Plans>().missions.iter() {
            if m.state != missions::MissionState::Active { continue; }
            let Some(a) = ms.get(id) else { continue };
            for u in m.legs.keys() {
                let e = inherited.entry(*u).or_insert([0; 4]);
                for k in 0..4 { if e[k] == 0 { e[k] = a[k]; } }
            }
        }
        self.world.resource_mut::<weapons::DomainRoe>().inherited = inherited;
    }
    /// Rules by domain set at a level, and those that apply to a unit (lot P9.5).
    pub fn domain_roe(&self) -> &weapons::DomainRoe { self.world.resource::<weapons::DomainRoe>() }
    /// Weapon employment doctrine (point 7.1).
    pub fn weapon_doctrine(&self) -> &weapons::WeaponDoctrine { self.world.resource::<weapons::WeaponDoctrine>() }
    /// Emission postures set on sides, missions and formations (lot P9.5).
    pub fn level_emcon(&self) -> &sense::LevelEmcon { self.world.resource::<sense::LevelEmcon>() }
    /// Posture a unit's levels ask for, and the level it comes from: formation, mission, side.
    pub fn emcon_wanted(&self, unit: UnitId) -> Option<(weapons::Level, sense::Emcon)> {
        let u = self.unit(unit)?;
        let le = self.world.resource::<sense::LevelEmcon>();
        if let Some(f) = self.world.resource::<Formations>().0.iter().position(|f| f.units.contains(&unit)).map(|i| i as u32)
            && let Some(&e) = le.formations.get(&f) { return Some((weapons::Level::Formation(f), e)); }
        if let Some(m) = self.mission_of(unit) && let Some(&e) = le.missions.get(&m) { return Some((weapons::Level::Mission(m), e)); }
        le.sides.get(&u.side).map(|&e| (weapons::Level::Side(u.side), e))
    }
    /// Fire-control channels a unit fires through (its own, or its battery's): in use and in all
    /// (lot P9.6). None when none of its loaded weapons needs one.
    pub fn channels_in_use(&self, unit: UnitId) -> Option<(u32, u32)> {
        let a = self.arsenal(unit)?;
        let wm = &self.world.resource::<weapons::WeaponModels>().0;
        if !a.launchers.iter().any(|l| l.ready + l.reserve > 0 && wm.get(l.weapon as usize).is_some_and(|m| m.needs_channel)) { return None; }
        let all = self.units();
        let map: BTreeMap<UnitId, &Unit> = all.iter().map(|u| (u.id, u)).collect();
        let pools = weapons::Pools::new(self.world.resource::<weapons::Batteries>(), self.world.resource::<weapons::Arsenals>(), &map,
            self.world.resource::<sense::Fits>(), self.world.resource::<sense::SensorModels>(), self.world.resource::<weapons::Munitions>());
        Some((pools.held.get(&pools.pool(unit)).copied().unwrap_or(0), pools.cap(unit, a.channels)))
    }
    /// Dictionary key of the posture a unit's levels ask for, if any.
    pub fn emcon_want_label(&self, unit: UnitId) -> Option<String> { self.emcon_wanted(unit).map(|(_, e)| e.label().to_string()) }
    /// Set the sensors of one living unit to an emission posture.
    pub(crate) fn apply_emcon(&mut self, unit: UnitId, level: sense::Emcon) {
        if !self.unit(unit).is_some_and(|u| u.alive) { return; }
        let models = self.world.resource::<sense::SensorModels>().0.clone();
        if let Some(v) = self.world.resource_mut::<sense::Fits>().0.get_mut(&unit) {
            for f in v.iter_mut() { if let Some(m) = models.get(f.model as usize) { f.on = sense::emcon_allows(m, level); } }
        }
    }
    /// F-34: zones of engagement and postures by contact.
    pub fn roe_ext(&self) -> &weapons::RoeExt { self.world.resource::<weapons::RoeExt>() }
    /// F-34: posture of `side` on one of its contacts.
    pub fn posture(&self, side: u8, contact: u32) -> Option<weapons::Posture> { self.world.resource::<weapons::RoeExt>().posture(side, contact) }
    /// F-34: next free number of a zone of engagement (zones and orders waiting included).
    pub fn next_roe_zone_id(&self) -> u32 {
        let z = self.world.resource::<weapons::RoeExt>().zones.keys().next_back().copied().unwrap_or(0);
        let p = self.world.resource::<Orders>().pending.values().filter_map(|c| match c { Command::DefineRoeZone { id, .. } => Some(*id), _ => None }).max().unwrap_or(0);
        z.max(p) + 1
    }
    /// F-34: a zone of engagement set by the scenario (no order): replaced if `id` exists.
    pub fn set_roe_zone(&mut self, id: u32, zone: weapons::RoeZone) { self.world.resource_mut::<weapons::RoeExt>().zones.insert(id, zone); }
    /// F-34: rules of a unit against a contact of its side's picture (zones of engagement included).
    pub fn roe_at_contact(&self, unit: UnitId, contact: u32) -> Option<weapons::RoeLevel> {
        let u = self.unit(unit)?;
        let tr = self.world.resource::<sense::Pictures>().0.get(&u.side)?.tracks.get(&contact)?;
        Some(self.world.resource::<weapons::Roe>().at_contact(&u, self.world.resource::<weapons::Doctrine>(), self.world.resource::<weapons::DomainRoe>(),
            self.world.resource::<weapons::RoeExt>(), tr.domain, (tr.lat, tr.lon)))
    }
    fn exec_roe_ext(&mut self, c: Command) -> bool {
        match c {
            Command::DefineRoeZone { id, side, level, lat, lon, radius } => {
                if !(lat.is_finite() && lon.is_finite() && radius.is_finite() && radius >= 0.0) { return false; }
                let name = self.world.resource::<weapons::RoeExt>().zones.get(&id).map(|z| z.name.clone()).unwrap_or_default();
                self.world.resource_mut::<weapons::RoeExt>().zones.insert(id, weapons::RoeZone { side, level, name, lat, lon, radius, polygon: Vec::new() });
                true
            }
            Command::AddRoeZonePoint { id, lat, lon } => {
                if !(lat.is_finite() && lon.is_finite()) { return false; }
                let mut rx = self.world.resource_mut::<weapons::RoeExt>();
                let Some(z) = rx.zones.get_mut(&id) else { return false };
                if z.polygon.len() >= weapons::ROE_ZONE_POINTS { return false; }
                z.polygon.push((lat, lon));
                if z.polygon.len() >= 3 {
                    let (la, lo, r) = shapes::enclosing(&z.polygon);
                    (z.lat, z.lon, z.radius) = (la, lo, r);
                }
                true
            }
            Command::RemoveRoeZone { id } => self.world.resource_mut::<weapons::RoeExt>().zones.remove(&id).is_some(),
            Command::SetPosture { side, contact, posture } => {
                let known = self.world.resource::<sense::Pictures>().0.get(&side).is_some_and(|p| p.tracks.contains_key(&contact));
                let mut rx = self.world.resource_mut::<weapons::RoeExt>();
                match posture {
                    Some(p) if known => { rx.postures.insert((side, contact), p); true }
                    Some(_) => false,
                    None => rx.postures.remove(&(side, contact)).is_some(),
                }
            }
            _ => false,
        }
    }
    /// F-34: a posture is dropped with its contact.
    fn drop_lost_postures(&mut self) {
        if self.world.resource::<weapons::RoeExt>().postures.is_empty() { return; }
        let lost: Vec<(u8, u32)> = {
            let pics = self.world.resource::<sense::Pictures>();
            self.world.resource::<weapons::RoeExt>().postures.keys().filter(|(s, c)| pics.0.get(s).is_none_or(|p| !p.tracks.contains_key(c))).copied().collect()
        };
        if lost.is_empty() { return; }
        let mut rx = self.world.resource_mut::<weapons::RoeExt>();
        for k in lost { rx.postures.remove(&k); }
    }
    /// Rules of a unit against a contact of `domain` (a sense bit).
    pub fn roe_against(&self, unit: UnitId, domain: u8) -> Option<weapons::RoeLevel> {
        let u = self.unit(unit)?;
        Some(self.world.resource::<weapons::Roe>().of_domain(&u, self.world.resource::<weapons::Doctrine>(), self.world.resource::<weapons::DomainRoe>(), domain))
    }
    /// Damage state of a unit (lot P5.8).
    pub fn hull(&self, unit: UnitId) -> Option<&damage::Hull> { self.world.resource::<damage::Hulls>().0.get(&unit) }
    /// Out-of-action rule of an installation or a soft ground system (lot P10.92).
    pub fn set_structure(&mut self, unit: UnitId, rule: damage::Rule) -> Result<(), String> {
        if !self.index.contains_key(&unit) { return Err(format!("unit {} does not exist", unit.0)); }
        self.world.resource_mut::<damage::Structures>().rules.insert(unit, rule);
        Ok(())
    }
    /// Munition stock of a base (lot P10.95): name, position (rad), rounds by weapon model.
    pub fn set_base_stock(&mut self, name: &str, lat: f64, lon: f64, items: BTreeMap<u32, u32>) {
        let mut ab = self.world.resource_mut::<damage::Airbases>();
        // A stock the engine opened there for want of one (registry 27.4) gives way to it.
        ab.stocks.retain(|s| s.name != name && !(s.is_default() && motion::distance(s.lat, s.lon, lat, lon) <= damage::BASE_RADIUS));
        ab.stocks.push(damage::BaseStock { name: name.into(), lat, lon, items: items.clone(), depots_lost: Default::default() });
        // Lot P10.98: the stock it starts with, the AI's reference for resupply.
        self.world.resource_mut::<logistics::Logistics>().initial.entry(name.into()).or_insert(items);
    }
    pub fn airbases(&self) -> &damage::Airbases { self.world.resource::<damage::Airbases>() }
    pub fn structure(&self, unit: UnitId) -> Option<damage::Rule> { self.world.resource::<damage::Structures>().rules.get(&unit).copied() }
    /// Overall state of a unit (lot P10.92): operational, damaged, out of action (until when, `None`
    /// for a vehicle immobilised or with its weapons out, which is not repaired), destroyed.
    pub fn status(&self, unit: UnitId) -> Option<damage::Status> {
        let u = self.unit(unit)?;
        if !u.alive { return Some(damage::Status::Destroyed); }
        if let Some(o) = self.world.resource::<damage::Structures>().out.get(&unit) { return Some(damage::Status::OutOfAction { until: Some(o.until) }); }
        let v = self.world.resource::<combat::Vehicles>().0.get(&unit);
        if v.is_some_and(|v| v.damage.immobilised || v.damage.weapons_out) { return Some(damage::Status::OutOfAction { until: None }); }
        let hurt = self.hull(unit).is_some_and(|h| h.dp_lost > 0.0) || v.is_some_and(|v| v.damage.hits > 0 || v.damage.optics_out || v.damage.crew_lost > 0)
            || self.world.resource::<weapons::Harms>().0.get(&unit).is_some_and(|h| h.hits > 0)
            || u.max_speed < self.world.resource::<damage::Hulls>().0.get(&unit).and_then(|h| h.base_speed).unwrap_or(u.max_speed);
        Some(if hurt { damage::Status::Damaged } else { damage::Status::Operational })
    }
    /// Fit noise jammers to a unit (lot P5.6), switched off unless `on`.
    pub fn fit_jammers(&mut self, unit: UnitId, j: Vec<sense::Jammer>) -> Result<(), String> {
        if !self.index.contains_key(&unit) { return Err(format!("unit {} does not exist", unit.0)); }
        if !j.is_empty() { self.world.resource_mut::<sense::Jammers>().0.insert(unit, j); }
        Ok(())
    }
    pub fn jammers(&self, unit: UnitId) -> Option<&Vec<sense::Jammer>> { self.world.resource::<sense::Jammers>().0.get(&unit) }
    pub fn fit_weapons(&mut self, unit: UnitId, a: weapons::Arsenal) -> Result<(), String> {
        if !self.index.contains_key(&unit) { return Err(format!("unit {} does not exist", unit.0)); }
        let n = self.world.resource::<weapons::WeaponModels>().0.len();
        if let Some(w) = a.launchers.iter().map(|l| l.weapon).chain(a.stores.iter().map(|s| s.weapon)).find(|w| *w as usize >= n) {
            return Err(format!("unit {}: unknown weapon model {w}", unit.0));
        }
        // P28: explain the restriction once per fitting, not once per incoming round.
        if let Some(w) = a.launchers.iter().filter_map(|l| self.weapon_model(l.weapon))
            .find(|w| weapons::tank_mg(unit, w, self.world.resource(), self.world.resource()))
            && let Some(u) = self.unit(unit) {
            let text = format!("@mis.mg_no_intercept|{}|{}", unit.0, w.name.replace('|', "/"));
            let tick = self.tick();
            self.world.resource_mut::<ai::AiData>().log.push(ai::Decision { tick, side: u.side, level: ai::Level::Operational, text });
        }
        // Registry 46.1: an aircraft fitted (at the start of a scenario) with drop tanks has them
        // full: its fuel is its internal tanks plus theirs.
        let tanks = weapons::drop_tanks(Some(&a), &self.world.resource::<weapons::WeaponModels>().0).0;
        self.world.resource_mut::<weapons::Arsenals>().0.insert(unit, a);
        if tanks > 0.0 && let Some(&e) = self.index.get(&unit) && let Some(u) = self.world.get::<Unit>(e).copied() && let Motion::Air(i) = u.motion
            && let Some(m) = self.world.resource::<AirModels>().0.get(i as usize).filter(|m| m.store_mass != 0.0).cloned()
            && let Some(mut x) = self.world.get_mut::<Unit>(e) { x.fuel = m.fuel_max + tanks; }
        Ok(())
    }
    pub fn arsenal(&self, unit: UnitId) -> Option<&weapons::Arsenal> { self.world.resource::<weapons::Arsenals>().0.get(&unit) }
    /// TA-07 (P 24/12/2026): the unit keeps `pct` % of each weapon it carries now (rounded up)
    /// from its own automatic fire; an attack order may spend them. 0 clears it.
    pub fn set_fire_reserve(&mut self, unit: UnitId, pct: u8) {
        let mut keep: Vec<((UnitId, u32), u32)> = Vec::new();
        if let Some(a) = self.arsenal(unit) {
            let mut ws: Vec<u32> = a.launchers.iter().map(|l| l.weapon).chain(a.stores.iter().map(|s| s.weapon)).collect();
            ws.sort_unstable();
            ws.dedup();
            keep = ws.into_iter().map(|w| ((unit, w), (a.rounds(w) * u32::from(pct)).div_ceil(100))).collect();
        }
        let r = &mut self.world.resource_mut::<weapons::FireReserve>().0;
        r.retain(|(u, _), _| *u != unit);
        if pct > 0 { r.extend(keep.into_iter().filter(|(_, k)| *k > 0)); }
    }
    /// Registry 50.7: the fire reserve of a unit of `side` set by an order (`Command::SetFireReserve`):
    /// refused for another side's unit, a destroyed one, or a share above 100 %.
    pub fn order_fire_reserve(&mut self, side: u8, unit: UnitId, pct: u8) -> bool {
        if pct > 100 || self.unit(unit).is_none_or(|u| u.side != side || !u.alive) { return false; }
        self.set_fire_reserve(unit, pct);
        true
    }
    pub fn ammo_economy(&self) -> &weapons::AmmoEconomy { self.world.resource() }

    pub fn set_decoy_platform(&mut self, platform: u32) {
        self.world.resource_mut::<weapons::AmmoEconomy>().decoys.insert(platform);
    }

    pub fn fire_reserve(&self) -> &weapons::FireReserve { self.world.resource::<weapons::FireReserve>() }
    /// Registry 46.1: fuel (kg) the drop tanks fitted to a unit hold full.
    pub fn drop_tank_fuel(&self, unit: UnitId) -> f64 { weapons::drop_tanks(self.arsenal(unit), &self.world.resource::<weapons::WeaponModels>().0).0 }
    /// Munitions in flight, in id order.
    pub fn munitions(&self) -> Vec<weapons::Munition> { self.world.resource::<weapons::Munitions>().live.values().copied().collect() }
    /// Hits taken by a unit (lot P5.5).
    pub fn harm(&self, unit: UnitId) -> Option<weapons::Harm> { self.world.resource::<weapons::Harms>().0.get(&unit).copied() }
    /// Engagement log (launches, arrivals, losses), oldest first.
    pub fn engagements(&self) -> &[weapons::Event] { &self.world.resource::<weapons::EngageLog>().0 }

    /// Scenario start (UTC, Unix seconds) and the simulated UTC time now.
    pub fn set_start(&mut self, unix_start: f64) { self.world.resource_mut::<Epoch>().unix_start = unix_start; }
    pub fn start(&self) -> f64 { self.world.resource::<Epoch>().unix_start }
    pub fn utc(&self) -> f64 { self.start() + self.tick().0 as f64 * crate::time::TICK_S }
    pub fn set_weather(&mut self, w: crate::weather::Weather) { self.world.resource_mut::<WeatherData>().0 = w; }
    pub fn weather(&self) -> &crate::weather::Weather { &self.world.resource::<WeatherData>().0 }

    pub fn tick(&self) -> Tick { self.world.resource::<Clock>().tick }
    /// Carried-units state (lot P20, micro-lot 1).
    pub fn carried(&self) -> &transport::Carried { self.world.resource::<transport::Carried>() }
    /// Whether a unit is currently carried by another unit.
    pub fn is_carried(&self, unit: UnitId) -> bool { self.carried().is_carried(unit) }
    /// Immediate carrier of a unit, if any.
    pub fn carrier_of(&self, unit: UnitId) -> Option<UnitId> { self.carried().carrier_of(unit) }
    /// Mutable access for the order handlers that manage carrying (used from micro-lot 3).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn carried_mut(&mut self) -> Mut<'_, transport::Carried> { self.world.resource_mut::<transport::Carried>() }
    /// Put `passenger` aboard `carrier` (lot P20, micro-lot 2b): the link and the `Aboard` marker
    /// that takes the passenger out of motion, sensors and fire. Refused (false) for an unknown
    /// or dead unit, a unit carrying itself, or a link that would close a loop. Capacity and
    /// distance are checked by the Embark order (micro-lot 3), not here.
    pub(crate) fn link_carried(&mut self, passenger: UnitId, carrier: UnitId) -> bool {
        let (Some(&pe), Some(_)) = (self.index.get(&passenger), self.index.get(&carrier)) else { return false };
        if passenger == carrier || !self.unit(passenger).is_some_and(|u| u.alive) || !self.unit(carrier).is_some_and(|u| u.alive) { return false; }
        // No loop: the passenger must not be among the carriers of the carrier.
        let mut cur = carrier;
        while let Some(up) = self.carrier_of(cur) { if up == passenger { return false; } cur = up; }
        self.carried_mut().set_link(passenger, carrier);
        self.world.entity_mut(pe).insert(transport::Aboard);
        true
    }
    /// Carrying capacity (`None`: carries nothing) and load aboard (`None`: cannot be carried) of a
    /// unit (lot P20, micro-lot 3), set by the scenario loader from the base.
    pub fn set_lift(&mut self, unit: UnitId, cap: Option<transport::Cap>, load: Option<transport::Load>) {
        let mut l = self.world.resource_mut::<transport::Lift>();
        match cap { Some(c) => { l.cap.insert(unit, c); } None => { l.cap.remove(&unit); } }
        match load { Some(x) => { l.load.insert(unit, x); } None => { l.load.remove(&unit); } }
    }
    pub fn lift(&self) -> &transport::Lift { self.world.resource::<transport::Lift>() }

    /// Whether `unit` can board `carrier` now: both alive, same side, neither carried, close
    /// enough, carrier ready, and room aboard for its load.
    fn can_embark(&self, unit: UnitId, carrier: UnitId) -> bool {
        let (Some(u), Some(k)) = (self.unit(unit), self.unit(carrier)) else { return false };
        if unit == carrier || !u.alive || u.side != k.side || self.is_carried(unit) || self.is_carried(carrier) { return false; }
        if !transport::carrier_ready(&k) || motion::distance(u.lat, u.lon, k.lat, k.lon) > transport::EMBARK_RANGE { return false; }
        self.room_aboard(unit, carrier)
    }

    /// Whether the load of `unit` fits aboard `carrier` beside its present passengers.
    fn room_aboard(&self, unit: UnitId, carrier: UnitId) -> bool {
        let lift = self.lift();
        let (Some(cap), Some(add)) = (lift.cap.get(&carrier), lift.load.get(&unit)) else { return false };
        let (mut used, mut vehicles) = (transport::Load::default(), 0u32);
        for p in self.carried().passengers_of(carrier).into_iter().flatten() {
            let l = lift.load.get(p).copied().unwrap_or_default();
            used.persons += l.persons;
            used.mass_kg += l.mass_kg;
            if l.vehicle { vehicles += 1; }
        }
        transport::fits(cap, &used, vehicles, add)
    }

    /// `Command::Embark`: checked now, done after the carrier's delay (a later order replaces it).
    fn order_embark(&mut self, t: Tick, unit: UnitId, carrier: UnitId) -> bool {
        if !self.can_embark(unit, carrier) { return false; }
        let Some(k) = self.unit(carrier) else { return false };
        let at = Tick(t.0 + (transport::embark_delay_s(&k) / crate::time::TICK_S).round() as u64);
        let mut l = self.world.resource_mut::<transport::Lift>();
        l.pending.retain(|(_, u), _| *u != unit);
        l.pending.insert((at, unit), carrier);
        true
    }

    /// Embarkings due at `t`, in (tick, unit) order; one whose conditions no longer hold is dropped.
    fn run_embarks(&mut self, t: Tick) {
        let lift = self.world.resource::<transport::Lift>();
        if lift.pending.first_key_value().is_none_or(|((at, _), _)| *at > t) { return; }
        let due: Vec<(UnitId, UnitId)> = lift.pending.iter().take_while(|((at, _), _)| *at <= t).map(|((_, u), c)| (*u, *c)).collect();
        self.world.resource_mut::<transport::Lift>().pending.retain(|(at, _), _| *at > t);
        for (unit, carrier) in due {
            if self.can_embark(unit, carrier) && self.link_carried(unit, carrier) {
                self.put_aboard(unit, carrier);
                self.log_carry(t, unit, carrier, transport::CarryEvent::Embarked);
            }
        }
    }

    /// The passenger takes its carrier's place at once (position, altitude, heading), no speed.
    fn put_aboard(&mut self, unit: UnitId, carrier: UnitId) {
        let Some(k) = self.unit(carrier) else { return };
        if let Some(&e) = self.index.get(&unit) && let Some(mut u) = self.world.get_mut::<Unit>(e) {
            (u.lat, u.lon, u.alt, u.hdg, u.spd, u.vs) = (k.lat, k.lon, k.alt, k.hdg, 0.0, 0.0);
        }
    }

    fn log_carry(&mut self, t: Tick, unit: UnitId, carrier: UnitId, what: transport::CarryEvent) {
        self.world.resource_mut::<weapons::EngageLog>().push(weapons::Event::Carry { t, unit, carrier, what });
    }

    /// Lot P20: the transport step (embarkings, losses, set-downs); at once when there is nothing.
    fn run_transport(&mut self, t: Tick) {
        if self.carried().carrier_of.is_empty() && self.lift().pending.is_empty() && self.lift().dismounted.is_empty() { return; }
        self.run_embarks(t);
        self.carrier_losses(t);
        self.run_set_downs(t);
        // Lot P20.11: the AI's carriers, once a second.
        if t.0 % 100 == 61 { self.ai_transport(t); }
    }

    /// Lot P20.11: what the AI does with its ground carriers (its own units within its scope).
    /// Units aboard are set down when the carrier's destination or a contact of its side comes
    /// within `transport::AI_DISMOUNT` / `AI_CONTACT`; once the carrier is stopped with no contact
    /// near, the units it set down that wait close by board again. In `UnitId` order.
    fn ai_transport(&mut self, t: Tick) {
        use transport::{AI_CONTACT, AI_DISMOUNT};
        let near_contact = |e: &Engine, u: &Unit| e.world.resource::<sense::Pictures>().0.get(&u.side)
            .is_some_and(|p| p.confirmed().any(|c| motion::distance(u.lat, u.lon, c.lat, c.lon) < AI_CONTACT));
        // Set down: AI ground carriers with units aboard and no set-down order yet.
        let carriers: Vec<UnitId> = self.carried().passengers_of.keys().copied().collect();
        for c in carriers {
            let Some(k) = self.unit(c).filter(|k| k.alive && matches!(k.motion, Motion::Ground(_))) else { continue };
            if !self.ai_commands(c) || self.lift().set_down.contains_key(&c) || self.is_carried(c) { continue; }
            let goal = match k.task { Task::Goto { lat, lon, .. } | Task::Drive { lat, lon, .. } => Some((lat, lon)), _ => None };
            let close = goal.is_some_and(|(la, lo)| motion::distance(k.lat, k.lon, la, lo) < AI_DISMOUNT);
            if !(close || near_contact(self, &k)) { continue; }
            let ps: Vec<UnitId> = self.carried().passengers_of(c).map(|s| s.iter().copied().collect()).unwrap_or_default();
            if self.order_set_down(c, transport::SetDown::Disembark { since: None }) {
                let mut l = self.world.resource_mut::<transport::Lift>();
                for p in ps { l.dismounted.insert(p, c); }
            }
        }
        // Take back: the carrier stopped, no contact near, its units waiting within reach.
        let back: Vec<(UnitId, UnitId)> = self.lift().dismounted.iter().map(|(p, c)| (*p, *c)).collect();
        for (p, c) in back {
            let (Some(u), Some(k)) = (self.unit(p), self.unit(c)) else { self.world.resource_mut::<transport::Lift>().dismounted.remove(&p); continue };
            if !u.alive || !k.alive { self.world.resource_mut::<transport::Lift>().dismounted.remove(&p); continue; }
            if self.is_carried(p) { continue; }   // not yet set down
            if !transport::carrier_ready(&k) || u.task != Task::Idle || near_contact(self, &k) { continue; }
            if self.order_embark(t, p, c) { self.world.resource_mut::<transport::Lift>().dismounted.remove(&p); }
        }
    }

    /// Decision D3 (micro-lot 4): passengers of a carrier destroyed (or gone). With an aircraft or
    /// a ship all are lost; with a ground vehicle each survives with `transport::GROUND_SURVIVAL`
    /// (counter draw by carrier and passenger), set down where it stood. A passenger carrying
    /// units itself takes them along, alive or lost (handled at the next tick).
    fn carrier_losses(&mut self, t: Tick) {
        // Registry 55.6: a carrier held for an event is not gone (its passengers wait with it).
        let dead: Vec<UnitId> = self.carried().passengers_of.keys().copied().filter(|c| !self.unit(*c).is_some_and(|k| k.alive) && !self.held(*c)).collect();
        for c in dead {
            let k = self.unit(c);
            let all_lost = k.is_none_or(|k| matches!(k.motion, Motion::Air(_) | Motion::Sea(_)));
            let ps: Vec<UnitId> = self.carried().passengers_of(c).map(|s| s.iter().copied().collect()).unwrap_or_default();
            self.world.resource_mut::<transport::Lift>().set_down.remove(&c);
            for p in ps {
                self.unlink_carried(p);
                let draw = crate::rng::uniform(self.seed(), crate::rng::Stream::Kill, t.0, (u64::from(c.0) << 32) | u64::from(p.0), transport::SURVIVAL_DRAW);
                match k {
                    Some(k) if !all_lost && draw < transport::GROUND_SURVIVAL => {
                        self.place_on_ground(p, k.lat, k.lon);
                        self.log_carry(t, p, c, transport::CarryEvent::Escaped);
                    }
                    _ => {
                        self.write_off(p);
                        self.log_carry(t, p, c, transport::CarryEvent::Lost);
                    }
                }
            }
        }
    }

    /// `Command::Disembark` and `Command::Airdrop`: kept on the carrier (a later order replaces it)
    /// while it carries someone.
    fn order_set_down(&mut self, carrier: UnitId, order: transport::SetDown) -> bool {
        if !self.unit(carrier).is_some_and(|k| k.alive) || self.carried().passengers_of(carrier).is_none() { return false; }
        self.world.resource_mut::<transport::Lift>().set_down.insert(carrier, order);
        true
    }

    /// Set-down orders, in carrier order: a disembarking once the carrier has been ready for its
    /// delay, a drop once the aircraft is over the point.
    fn run_set_downs(&mut self, t: Tick) {
        use transport::SetDown;
        let orders: Vec<(UnitId, SetDown)> = self.lift().set_down.iter().map(|(c, s)| (*c, *s)).collect();
        for (c, order) in orders {
            // Registry 55.6: the order of a carrier held for an event waits with it.
            if self.held(c) { continue; }
            let k = self.unit(c).filter(|k| k.alive);
            let Some(k) = k.filter(|_| self.carried().passengers_of(c).is_some()) else {
                self.world.resource_mut::<transport::Lift>().set_down.remove(&c);
                continue;
            };
            match order {
                SetDown::Disembark { since } => {
                    let since = if transport::carrier_ready(&k) { since.or(Some(t)) } else { None };
                    let due = since.is_some_and(|s| t.0 >= s.0 + (transport::embark_delay_s(&k) / crate::time::TICK_S).round() as u64);
                    if !due {
                        self.world.resource_mut::<transport::Lift>().set_down.insert(c, SetDown::Disembark { since });
                        continue;
                    }
                    self.world.resource_mut::<transport::Lift>().set_down.remove(&c);
                    let reach = if matches!(k.motion, Motion::Sea(_)) { transport::SHORE_REACH } else { transport::LAND_REACH };
                    self.set_down_all(t, c, (k.lat, k.lon), reach, transport::SPREAD, transport::CarryEvent::Disembarked);
                }
                SetDown::Drop { lat, lon } => {
                    if motion::distance(k.lat, k.lon, lat, lon) > transport::DROP_RADIUS { continue; }
                    self.world.resource_mut::<transport::Lift>().set_down.remove(&c);
                    self.set_down_all(t, c, (lat, lon), transport::DROP_REACH, transport::DROP_SPREAD, transport::CarryEvent::Dropped);
                }
                SetDown::DisembarkAt { lat, lon, since, resume } => {
                    let Some(resume) = resume else {
                        // On its way: halts once at the point, keeping the task to take up again.
                        if motion::distance(k.lat, k.lon, lat, lon) > transport::HALT_RADIUS { continue; }
                        self.halt(c);
                        self.world.resource_mut::<transport::Lift>().set_down.insert(c, SetDown::DisembarkAt { lat, lon, since: None, resume: Some(k.task) });
                        continue;
                    };
                    // Another order took the carrier on (player, mission): the set-down is dropped.
                    if k.task != Task::Idle {
                        self.world.resource_mut::<transport::Lift>().set_down.remove(&c);
                        continue;
                    }
                    let since = if transport::carrier_ready(&k) { since.or(Some(t)) } else { None };
                    let due = since.is_some_and(|s| t.0 >= s.0 + (transport::embark_delay_s(&k) / crate::time::TICK_S).round() as u64);
                    if !due {
                        self.world.resource_mut::<transport::Lift>().set_down.insert(c, SetDown::DisembarkAt { lat, lon, since, resume: Some(resume) });
                        continue;
                    }
                    self.world.resource_mut::<transport::Lift>().set_down.remove(&c);
                    let reach = if matches!(k.motion, Motion::Sea(_)) { transport::SHORE_REACH } else { transport::LAND_REACH };
                    self.set_down_all(t, c, (k.lat, k.lon), reach, transport::SPREAD, transport::CarryEvent::Disembarked);
                    self.take_up(t, c, resume);
                }
            }
        }
    }

    /// A carrier halts where it is to set its units down (stopped at once: an idle unit would
    /// keep its speed).
    fn halt(&mut self, unit: UnitId) {
        if let Some(&e) = self.index.get(&unit) && let Some(mut u) = self.world.get_mut::<Unit>(e) {
            u.task = Task::Idle;
            u.cmd_spd = 0.0;
            u.spd = 0.0;
        }
    }

    /// After a set-down at a point, the carrier takes up the task it had: a move or a road drive
    /// is ordered again (its road route planned anew), a patrol goes on from its leg.
    fn take_up(&mut self, t: Tick, unit: UnitId, task: Task) {
        match task {
            Task::Goto { lat, lon, speed } | Task::Drive { lat, lon, speed, .. } => { self.exec(t, Command::Goto { unit, lat, lon, speed }); }
            Task::Patrol { .. } => {
                if let Some(&e) = self.index.get(&unit) && let Some(mut u) = self.world.get_mut::<Unit>(e) { u.task = task; }
            }
            _ => {}
        }
    }

    /// Whether a carrier is halted for a set-down at a point (its route waits).
    pub(crate) fn halted_for_set_down(&self, unit: UnitId) -> bool {
        matches!(self.lift().set_down.get(&unit), Some(transport::SetDown::DisembarkAt { resume: Some(_), .. }))
    }

    /// All the passengers of `carrier` set down around the nearest land to `at` within `reach`
    /// (m), spread on a circle of `spread` m in `UnitId` order; none if there is no land.
    fn set_down_all(&mut self, t: Tick, carrier: UnitId, at: (f64, f64), reach: f64, spread: f64, what: transport::CarryEvent) {
        let Some((lat, lon)) = self.land_near(at.0, at.1, reach) else {
            self.log_carry(t, carrier, carrier, transport::CarryEvent::NoGround);
            return;
        };
        let ps: Vec<UnitId> = self.carried().passengers_of(carrier).map(|s| s.iter().copied().collect()).unwrap_or_default();
        let n = ps.len();
        for (i, p) in ps.into_iter().enumerate() {
            let (la, lo) = if n == 1 { (lat, lon) } else { motion::destination(lat, lon, 2.0 * crate::math::PI * i as f64 / n as f64, spread) };
            // A place of the circle in the water: the unit is set down at the centre, on land.
            let (la, lo) = if self.not_water(la, lo) { (la, lo) } else { (lat, lon) };
            self.unlink_carried(p);
            self.place_on_ground(p, la, lo);
            self.log_carry(t, p, carrier, what);
        }
    }

    /// The nearest point that is not water to (lat, lon) within `reach` m: the point itself, else
    /// rings of 16 bearings at 50, 100, 200 m… (no land data: the point itself).
    fn land_near(&self, lat: f64, lon: f64, reach: f64) -> Option<(f64, f64)> {
        if self.not_water(lat, lon) { return Some((lat, lon)); }
        // Rings of 50, 100, 200 m… and a last one at `reach` itself.
        let mut r: f64 = 50.0_f64.min(reach);
        loop {
            for i in 0..16 {
                let (la, lo) = motion::destination(lat, lon, f64::from(i) * crate::math::PI / 8.0, r);
                if self.not_water(la, lo) { return Some((la, lo)); }
            }
            if r >= reach { return None; }
            r = (2.0 * r).min(reach);
        }
    }

    /// Whether a point is not water (no land data: every point).
    fn not_water(&self, lat: f64, lon: f64) -> bool {
        self.world.get_resource::<LandData>().is_none_or(|l| l.0.cover(lat, lon) != crate::ground::Cover::Water)
    }

    /// A unit set down: on the ground at (lat, lon), still, waiting for orders.
    fn place_on_ground(&mut self, unit: UnitId, lat: f64, lon: f64) {
        if let Some(&e) = self.index.get(&unit) && let Some(mut u) = self.world.get_mut::<Unit>(e) {
            (u.lat, u.lon, u.alt, u.spd, u.vs, u.cmd_spd) = (lat, lon, 0.0, 0.0, 0.0, 0.0);
            u.task = Task::Idle;
            u.mission = Mission::None;
        }
    }

    /// Lot P20, micro-lot 6: `unit` starts aboard `carrier` (scenario key `embarked_in`): same side
    /// and room aboard, wherever the two were placed; it takes its carrier's place.
    pub fn embark_at_start(&mut self, unit: UnitId, carrier: UnitId) -> Result<(), String> {
        let (Some(u), Some(k)) = (self.unit(unit), self.unit(carrier)) else { return Err("no such unit".into()) };
        if u.side != k.side { return Err("its carrier is on another side".into()); }
        if self.is_carried(unit) { return Err("already aboard".into()); }
        if !self.room_aboard(unit, carrier) { return Err("no room aboard (capacity of the carrier, or a unit that cannot be carried)".into()); }
        if !self.link_carried(unit, carrier) { return Err("cannot be carried by it".into()); }
        self.put_aboard(unit, carrier);
        Ok(())
    }

    /// Take `passenger` off its carrier; returns the former carrier. Its own passengers stay with it.
    pub(crate) fn unlink_carried(&mut self, passenger: UnitId) -> Option<UnitId> {
        let carrier = self.carried_mut().remove_link(passenger)?;
        if let Some(&pe) = self.index.get(&passenger) { self.world.entity_mut(pe).remove::<transport::Aboard>(); }
        Some(carrier)
    }
    pub fn seed(&self) -> u64 { self.world.resource::<Clock>().seed }
    pub fn stats(&self) -> Stats { *self.world.resource::<Stats>() }
    pub fn unit_count(&self) -> usize { self.index.len() }
    pub fn unit(&self, id: UnitId) -> Option<Unit> { self.index.get(&id).and_then(|&e| self.world.get::<Unit>(e).copied()) }

    /// Every unit, in `UnitId` order.
    pub fn units(&self) -> Vec<Unit> {
        self.index.values().filter_map(|&e| self.world.get::<Unit>(e).copied()).collect()
    }

    /// Submit an order: it is applied at the next tick and journaled then.
    pub fn submit(&mut self, c: Command) {
        let mut at = Tick(self.tick().0 + 1);
        let seq = {
            let mut o = self.world.resource_mut::<Orders>();
            let seq = o.next_seq;
            o.next_seq += 1;
            seq
        };
        // Order delays (lot P7.6): through the network to the unit, held while it is out of reach.
        match self.order_delay(&c) {
            Some(None) => { self.world.resource_mut::<comms::Comms>().held.push((seq, c)); return; }
            Some(Some(d)) => at = Tick(at.0 + (d / crate::time::TICK_S).round() as u64),
            None => {}
        }
        at = Tick(at.0 + work_ticks(&c));
        self.world.resource_mut::<Orders>().pending.insert((at, seq), c);
    }

    /// Delay of an order (s) under the delay setting of lot P7.6: `None` when no delay applies
    /// (setting off or side without means, with no cyber delay; order to a whole side), `Some(None)` when the unit is out
    /// of reach of its side's network (the order waits), else the delay of the path from the root
    /// (the command post) to the unit, plus in the realistic setting the time its echelon takes:
    /// a formation 2, 5 or 15 min by size (section, company, battalion), a ground vehicle 1 min.
    pub fn order_delay(&self, c: &Command) -> Option<Option<f64>> {
        let cm = self.world.resource::<comms::Comms>();
        let (unit, size) = match *c {
            Command::FormationGoto { formation, .. } | Command::FormationStop { formation } => {
                let f = self.world.resource::<Formations>().0.get(formation as usize)?;
                (*f.units.iter().find(|id| self.unit(**id).is_some_and(|u| u.alive))?, f.units.len())
            }
            Command::SetSideRoe { .. } | Command::BreakBridge { .. } => return None,
            _ => (c.unit(), 0),
        };
        let u = self.unit(unit)?;
        // Lot P12.4: a command jammed by a cyber operation, and the side's own defensive posture.
        // Point 27.20: they delay the orders whatever the order delay setting and the unit's
        // means (they counted only with the delays on, for networked units).
        let cyber = self.world.resource::<cyber::Cyber>().command_delay(u.side);
        let only_cyber = (cyber > 0.0).then_some(Some(cyber));
        if cm.delays == comms::OrderDelays::None { return only_cyber; }
        // A unit without any means of communication follows its orders as before lot P7.
        if !cm.networked.contains(&u.side) || !cm.fits.contains_key(&unit) { return only_cyber; }
        let Some(r) = cm.reach(u.side, unit) else { return Some(None) };
        let extra = if cm.delays == comms::OrderDelays::Realistic {
            if size > 20 { 900.0 } else if size > 5 { 300.0 } else if size > 0 { 120.0 } else if matches!(u.motion, Motion::Ground(_)) { 60.0 } else { 0.0 }
        } else { 0.0 };
        Some(Some(r.delay + extra + cyber))
    }

    /// Submit an order to be applied at tick `at` (at the next tick at the earliest): scenario
    /// orders given with a delay. Journaled when applied, like any order.
    pub fn schedule(&mut self, at: Tick, c: Command) {
        let at = Tick(at.0.max(self.tick().0 + 1));
        let mut o = self.world.resource_mut::<Orders>();
        let seq = o.next_seq;
        o.next_seq += 1;
        o.pending.insert((at, seq), c);
    }

    /// Journal of applied orders, in application order.
    pub fn journal(&self) -> &[JournalEntry] { &self.world.resource::<Orders>().journal }

    /// Advance one tick: apply the orders due, run the schedules due, then advance the clock.
    pub fn step(&mut self) {
        let t = self.tick();
        // Held orders (lot P7.6): sent once their unit is back within reach, checked every second.
        if t.0.is_multiple_of(100) && !self.world.resource::<comms::Comms>().held.is_empty() {
            let held = std::mem::take(&mut self.world.resource_mut::<comms::Comms>().held);
            for (seq, c) in held {
                match self.order_delay(&c) {
                    Some(None) => self.world.resource_mut::<comms::Comms>().held.push((seq, c)),
                    d => {
                        let at = Tick(t.0 + 1 + d.flatten().map_or(0, |d| (d / crate::time::TICK_S).round() as u64) + work_ticks(&c));
                        self.world.resource_mut::<Orders>().pending.insert((at, seq), c);
                    }
                }
            }
        }
        self.apply_orders(t);
        // Lot P20: embarkings, losses with a destroyed carrier, set-downs, before the systems move
        // the carriers; nothing to do (no cost) while no unit is carried nor waiting to board.
        self.run_transport(t);
        self.run_fpv(t);
        for (rate, s) in &mut self.schedules {
            if rate.due(t) { s.run(&mut self.world); }
        }
        self.note_fire_signatures(t);
        self.think(t);
        self.run_missions(t);
        // Point 7.4 (IA2.4): configurations, continuous patrols, air-to-air refuelling.
        self.run_air_logistics(t);
        self.run_itineraries(t);
        // Registry 24.29: unmanned underwater vehicles put in the water and taken back, every second.
        self.run_uuv_ops(t);
        self.run_ends(t);
        self.run_reflexes(t);
        // Point 26.14: depth reflex of the submarines, every 10 s.
        self.run_sub_reflex(t);
        // Point 7.2: crank, notch, emission control by threat, attack profiles.
        self.run_air_tactics(t);
        // Lot M31d (point 26.10): escort jamming, every second.
        self.run_escort_jam(t);
        self.run_attacks(t);
        // Registry 46.16: escort orders, once a second.
        self.run_follows(t);
        self.run_rams(t);
        self.run_space(t);
        // Registry 27.7a: drones that lost their operator link hold, then return, every second.
        self.run_link_loss(t);
        // F-34: postures on contacts lost are dropped.
        self.drop_lost_postures();
        // Lot P11.7: early warning of ballistic missile launches, every second.
        self.run_early_warning(t);
        self.run_weapon_locating(t);
        // Lot M31d (point 26.22): setting up and shoot and scoot of the artillery, every second.
        self.run_emplacement(t);
        // Lot P12.1: answers of the escalation requests, every 10 s.
        self.run_geopolitics(t);
        // Lot P12.2: acts of the last second against the allowed levels.
        self.run_geo_acts(t);
        // Lot P12.4: cyber operations, every second.
        self.run_cyber(t);
        // F-132: declarative scenario events, every second.
        self.run_declared_events(t);
        // Missions end and units come and go: the inherited rules follow, once a second.
        if t.0 % 100 == 75 { self.refresh_doctrine(); }
        self.world.resource_mut::<Clock>().tick = Tick(t.0 + 1);
    }

    /// Whether the unit has something left that reaches that contact of its side's picture
    /// (an attack order would be accepted, lot P9.3).
    pub fn can_attack(&self, unit: UnitId, contact: u32) -> bool {
        if self.has_fpv_charge(unit) { self.can_order_fpv(unit, contact) }
        else { self.attack_target(unit, contact).is_some() }
    }

    /// Orders waiting for the unit to be within reach of its network again (lot P7.6).
    pub fn held_orders(&self, unit: UnitId) -> usize { self.world.resource::<comms::Comms>().held.iter().filter(|(_, c)| c.unit() == unit).count() }

    /// Whether a ground vehicle is told to keep off the roads (lot P9.3 bis).
    pub fn off_road(&self, unit: UnitId) -> bool { self.world.resource::<OffRoad>().0.contains(&unit) }

    /// Contact a unit is ordered to attack (lot P9.3).
    pub fn attack_of(&self, unit: UnitId) -> Option<u32> { self.world.resource::<weapons::Attacks>().0.get(&unit).copied() }

    /// A player's route or stop order ends the attack orders of the units it moves.
    fn end_attacks(&mut self, c: &Command) {
        let units: Vec<UnitId> = match *c {
            Command::Goto { unit, .. } | Command::Stop { unit } | Command::Patrol { unit, .. } | Command::ReturnToBase { unit }
            | Command::SetHeading { unit, .. } | Command::HoldOnGround { unit, .. } | Command::LeaveMission { unit } | Command::AssignMission { unit, .. } => vec![unit],
            Command::FormationGoto { formation, .. } | Command::FormationStop { formation } =>
                self.world.resource::<Formations>().0.get(formation as usize).map(|f| f.units.clone()).unwrap_or_default(),
            _ => return,
        };
        let mut a = self.world.resource_mut::<weapons::Attacks>();
        for u in units { a.0.remove(&u); }
    }

    /// Longest reach (m) of the unit's weapons with rounds left against domain index `d` (air,
    /// surface, land, subsurface), direct-fire guns of a combat vehicle included (lot P9.3, P9.6).
    pub fn weapon_reach(&self, unit: UnitId, d: usize) -> f64 {
        let models = &self.world.resource::<weapons::WeaponModels>().0;
        let mut reach: f64 = 0.0;
        if let Some(a) = self.world.resource::<weapons::Arsenals>().0.get(&unit) {
            for l in &a.launchers {
                let Some(m) = models.get(l.weapon as usize) else { continue };
                if !matches!(m.kind, weapons::WeaponKind::Missile | weapons::WeaponKind::Gun | weapons::WeaponKind::Rocket | weapons::WeaponKind::Bomb | weapons::WeaponKind::Torpedo | weapons::WeaponKind::Indirect | weapons::WeaponKind::Contact) { continue; }
                let rounds = l.ready + l.reserve + a.stores.iter().filter(|s| s.weapon == l.weapon).map(|s| s.count).sum::<u32>();
                if rounds > 0 { reach = reach.max(m.range_max[d]); }
            }
        }
        if d == 2 && let Some(v) = self.world.resource::<combat::Vehicles>().0.get(&unit) && !v.damage.weapons_out {
            let dm = &self.world.resource::<combat::DirectModels>().0;
            for g in v.guns.iter().filter(|g| g.rounds() > 0) { if let Some(m) = dm.get(g.model as usize) { reach = reach.max(m.range); } }
        }
        reach
    }

    /// Track of `contact` in the unit's side picture and the unit's reach (m) against its
    /// domain, when the unit is alive and has a weapon with rounds left that reaches it.
    fn attack_target(&self, unit: UnitId, contact: u32) -> Option<(sense::Track, f64)> {
        let u = self.unit(unit).filter(|u| u.alive)?;
        // P45: only a confirmed contact (a provisional number changes at confirmation).
        let tr = self.world.resource::<sense::Pictures>().0.get(&u.side)?.tracks.get(&contact).filter(|tr| tr.hits >= 3)?.clone();
        let d = weapons::domain_index(if tr.domain != 0 { tr.domain } else { tr.sensed })?;
        let reach = self.weapon_reach(unit, d);
        (reach > 0.0).then_some((tr, reach))
    }

    /// Attack orders, every five seconds (lot P9.3): a unit out of reach of its target heads
    /// for it; a ship or a vehicle within reach stops there (aircraft fly on, they cannot hold);
    /// the order ends when the contact is lost or nothing left reaches it. Firing is done by the
    /// automatic engagement, which serves the ordered contact first.
    fn run_attacks(&mut self, t: Tick) {
        if t.0 % 500 != 50 || self.world.resource::<weapons::Attacks>().0.is_empty() { return; }
        let list: Vec<(UnitId, u32)> = self.world.resource::<weapons::Attacks>().0.iter().map(|(u, c)| (*u, *c)).collect();
        for (id, c) in list {
            if self.has_fpv_charge(id) { continue; }
            let Some((tr, reach)) = self.attack_target(id, c) else { self.world.resource_mut::<weapons::Attacks>().0.remove(&id); continue };
            let Some(u) = self.unit(id) else { continue };
            if matches!(u.motion, Motion::Kinematic) || matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase | Task::Evade { .. }) { continue; }
            // A contact-charge unit is steered by `run_rams`.
            if self.ram_charge(id).is_some() { continue; }
            let dist = motion::distance(u.lat, u.lon, tr.lat, tr.lon);
            let goal = match u.task { Task::Goto { lat, lon, .. } | Task::Drive { lat, lon, .. } => Some((lat, lon)), _ => None };
            let towards = goal.is_some_and(|(la, lo)| motion::distance(la, lo, tr.lat, tr.lon) < (0.1 * dist).max(1_000.0));
            let e = self.index[&id];
            if dist > 0.8 * reach {
                if !towards {
                    apply(&mut self.world.get_mut::<Unit>(e).expect("indexed"), Command::Goto { unit: id, lat: tr.lat, lon: tr.lon, speed: f64::INFINITY });
                    self.plan_drive(id);
                }
            } else if towards && !matches!(u.motion, Motion::Air(_)) {
                apply(&mut self.world.get_mut::<Unit>(e).expect("indexed"), Command::Stop { unit: id });
                self.world.resource_mut::<Drives>().0.remove(&id);
            }
        }
    }

    /// Launcher index and weapon of the unit's contact charge still aboard (lot P10.103 ter).
    fn ram_charge(&self, unit: UnitId) -> Option<(usize, u32)> {
        let models = &self.world.resource::<weapons::WeaponModels>().0;
        let a = self.world.resource::<weapons::Arsenals>().0.get(&unit)?;
        a.launchers.iter().position(|l| l.ready > 0 && models.get(l.weapon as usize).is_some_and(|m| m.kind == weapons::WeaponKind::Contact))
            .map(|li| (li, a.launchers[li].weapon))
    }

    /// Contact-charge units (lot P10.103 ter, explosive drone boats), every 0.1 s. The target is the
    /// contact the unit is ordered to attack; without an order, with weapons free against
    /// surface contacts, the nearest confirmed surface contact of its side's picture within
    /// `RAM_ACQUIRE` (chosen once a second, and kept as its attack order). Once a second the unit
    /// heads at full speed for where the target will be when it gets there (position and motion
    /// of the side's track; within `RAM_TERMINAL`, of the target itself, as its operator sees it
    /// on the boat's video). Within `weapons::RAM_RADIUS` of the target it blows up: its charge
    /// strikes the target at the waterline (blast damage of a contact detonation, flooding as a
    /// torpedo's) and the unit is lost.
    fn run_rams(&mut self, t: Tick) {
        const RAM_ACQUIRE: f64 = 30_000.0;
        const RAM_TERMINAL: f64 = 2_000.0;
        if t.0 % 10 != 5 { return; }
        let carriers: Vec<UnitId> = {
            let models = &self.world.resource::<weapons::WeaponModels>().0;
            if !models.iter().any(|m| m.kind == weapons::WeaponKind::Contact) { return; }
            self.world.resource::<weapons::Arsenals>().0.iter()
                .filter(|(_, a)| a.launchers.iter().any(|l| l.ready > 0 && models.get(l.weapon as usize).is_some_and(|m| m.kind == weapons::WeaponKind::Contact)))
                .map(|(id, _)| *id).collect()
        };
        let second = t.0 % 100 == 5;
        for id in carriers {
            let Some(u) = self.unit(id).filter(|u| u.alive) else { continue };
            let Some((li, w)) = self.ram_charge(id) else { continue };
            let mut contact = self.world.resource::<weapons::Attacks>().0.get(&id).copied();
            if contact.is_none() && second {
                let roe = self.world.resource::<weapons::Roe>();
                let free = roe.of_domain(&u, self.world.resource::<weapons::Doctrine>(), self.world.resource::<weapons::DomainRoe>(), sense::SURFACE) == weapons::RoeLevel::Free;
                if free && let Some(pic) = self.world.resource::<sense::Pictures>().0.get(&u.side) {
                    contact = pic.confirmed().filter(|tr| (if tr.domain != 0 { tr.domain } else { tr.sensed }) & sense::SURFACE != 0 && !self.neutral_track(tr))
                        .map(|tr| (motion::distance(u.lat, u.lon, tr.lat, tr.lon), tr.contact))
                        .filter(|(d, _)| *d <= RAM_ACQUIRE)
                        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|(_, c)| c);
                    if let Some(c) = contact { self.world.resource_mut::<weapons::Attacks>().0.insert(id, c); }
                }
            }
            let Some(c) = contact else { continue };
            let Some(tr) = self.world.resource::<sense::Pictures>().0.get(&u.side).and_then(|p| p.tracks.get(&c)).cloned() else {
                self.world.resource_mut::<weapons::Attacks>().0.remove(&id);
                continue;
            };
            let target = self.unit(tr.src).filter(|x| x.alive && sense::domain_of(x) & sense::SURFACE != 0);
            if let Some(x) = target && motion::distance(u.lat, u.lon, x.lat, x.lon) <= weapons::RAM_RADIUS {
                let wm = self.world.resource::<weapons::WeaponModels>().0[w as usize].clone();
                let (_, b) = motion::distance_bearing(x.lat, x.lon, u.lat, u.lon);
                self.world.resource_mut::<weapons::PendingEffects>().0.push(weapons::Hit { target: x.id, radar_hit: false, outcome: weapons::Outcome::Impact,
                    explosive: wm.explosive, hits: 1, rel: crate::math::wrap_pi(b - x.hdg), below: true, damage: wm.damage,
                    kind: weapons::WeaponKind::Contact, miss: 0.0, salt: id.0 });
                {
                    let mut log = self.world.resource_mut::<weapons::EngageLog>();
                    log.0.push(weapons::Event::Rammed { t, unit: id, target: x.id });
                    log.0.push(weapons::Event::Sunk { t, unit: id });
                }
                if let Some(a) = self.world.resource_mut::<weapons::Arsenals>().0.get_mut(&id) { a.launchers[li].ready -= 1; }
                self.world.resource_mut::<weapons::Attacks>().0.remove(&id);
                let e = self.index[&id];
                let mut me = self.world.get_mut::<Unit>(e).expect("indexed");
                me.alive = false;
                me.spd = 0.0;
                me.task = Task::Idle;
                continue;
            }
            if !second || matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase | Task::Evade { .. }) { continue; }
            let (la, lo, sp, hd) = match target {
                Some(x) if motion::distance(u.lat, u.lon, x.lat, x.lon) <= RAM_TERMINAL => (x.lat, x.lon, x.spd, x.hdg),
                _ => (tr.lat, tr.lon, tr.spd, tr.hdg),
            };
            let tgo = motion::distance(u.lat, u.lon, la, lo) / u.max_speed.max(1.0);
            let (il, io) = motion::destination(la, lo, hd, sp * tgo);
            // Aimed 1 km past the meeting point, along the approach: a point of arrival slows the
            // unit down as it nears it, and the boat would only follow its target.
            let (_, brg) = motion::distance_bearing(u.lat, u.lon, il, io);
            let (al, ao) = motion::destination(il, io, brg, 1_000.0);
            let e = self.index[&id];
            apply(&mut self.world.get_mut::<Unit>(e).expect("indexed"), Command::Goto { unit: id, lat: al, lon: ao, speed: f64::INFINITY });
        }
    }

    /// Run until the clock reaches `t` (no-op if already there).
    pub fn run_until(&mut self, t: Tick) { while self.tick() < t { self.step(); } }

    /// After an order: a ground vehicle sent to a point takes the road when it is faster
    /// (lot P6.2); any other task drops the road route.
    fn plan_drive(&mut self, unit: UnitId) {
        let Some(&e) = self.index.get(&unit) else { return };
        // A ground vehicle sent into a lake goes to the nearest shore (lot P6.10).
        if let (Task::Goto { lat, lon, speed }, Motion::Ground(_)) = (self.world.get::<Unit>(e).expect("indexed").task, self.world.get::<Unit>(e).expect("indexed").motion) {
            let (la, lo) = self.dry(lat, lon);
            if la != lat || lo != lon { self.world.get_mut::<Unit>(e).expect("indexed").task = Task::Goto { lat: la, lon: lo, speed }; }
        }
        let u = *self.world.get::<Unit>(e).expect("indexed entity has a Unit");
        let off_road = self.world.resource::<OffRoad>().0.contains(&unit);
        let route = match (u.task, u.motion, &self.world.resource::<RoadsData>().0) {
            (Task::Goto { lat, lon, speed }, Motion::Ground(i), Some(net)) if !off_road => {
                let m = self.world.resource::<GroundModels>().0.get(i as usize).cloned();
                let mass = self.ground_mass(i);
                m.and_then(|m| net.route((u.lat, u.lon), (lat, lon), m.road_speed, m.tracked, mass, &self.world.resource::<BrokenBridges>().0))
                    .map(|w| (lat, lon, speed, w))
            }
            (Task::Drive { .. }, _, _) => return,
            _ => None,
        };
        match route {
            Some((lat, lon, speed, w)) => {
                self.world.resource_mut::<Drives>().0.insert(unit, w);
                self.world.get_mut::<Unit>(e).expect("indexed entity has a Unit").task = Task::Drive { lat, lon, speed, leg: 0, start: 0 };
            }
            None => { self.world.resource_mut::<Drives>().0.remove(&unit); }
        }
    }

    /// Formation order: the route is found once, for the slowest and heaviest vehicle, from the
    /// leader; the vehicles drive it in column, each starting `COLUMN_GAP` behind the previous
    /// one, nearest to the road first. Without a faster road route, a line abreast across
    /// country, `LINE_GAP` apart, square to the direction of the goal.
    fn formation_goto(&mut self, f: u32, lat: f64, lon: f64, speed: f64, t: Tick) -> bool {
        let Some(rec) = self.world.resource::<Formations>().0.get(f as usize).cloned() else { return false };
        let members: Vec<Unit> = rec.units.iter().filter_map(|id| self.unit(*id)).filter(|u| u.alive).collect();
        if members.is_empty() { return false; }
        // Lot P16.6: a squadron or a naval group goes in line abreast, off the roads, at the speed
        // of its slowest member, each member by its own order (an aircraft on its base takes off).
        if members.iter().all(|u| !matches!(u.motion, Motion::Ground(_))) {
            let gap = if members.iter().any(|u| matches!(u.motion, Motion::Air(_))) { AIR_GAP } else { SEA_GAP };
            let v = members.iter().fold(speed.max(0.1), |v, u| v.min(u.max_speed.max(0.1)));
            let brg = motion::distance_bearing(members[0].lat, members[0].lon, lat, lon).1;
            let n = members.len() as f64;
            // Lot V0d (F-24): a group of ships or aircraft may keep a column or a wedge.
            let style = self.group_style(f);
            for (k, u) in members.iter().enumerate() {
                let (la, lo) = if style == groups::STYLE_ABREAST {
                    let off = (k as f64 - 0.5 * (n - 1.0)) * gap;
                    let h = if off >= 0.0 { brg + 0.5 * crate::math::PI } else { brg - 0.5 * crate::math::PI };
                    if off == 0.0 { (lat, lon) } else { motion::move_by(lat, lon, crate::math::wrap_tau(h), off.abs()) }
                } else {
                    let (along, across) = Engine::group_offset(style, k, members.len(), gap);
                    let (a, b) = if along == 0.0 { (lat, lon) } else { motion::move_by(lat, lon, crate::math::wrap_tau(brg + crate::math::PI), -along) };
                    if across == 0.0 { (a, b) } else { motion::move_by(a, b, crate::math::wrap_tau(if across > 0.0 { brg + 0.5 * crate::math::PI } else { brg - 0.5 * crate::math::PI }), across.abs()) }
                };
                let parked = matches!(u.task, Task::Grounded { .. }) && !self.world.resource::<decks::Decks>().hosted.contains_key(&u.id);
                if parked {
                    // As a delayed take-off of the scenario: off the ground now, on its way one
                    // second later once in the air (a `Goto` on the ground replaces the take-off).
                    self.exec(t, Command::HoldOnGround { unit: u.id, until: t });
                    self.schedule(Tick(t.0 + 100), Command::Goto { unit: u.id, lat: la, lon: lo, speed: v });
                } else { self.exec(t, Command::Goto { unit: u.id, lat: la, lon: lo, speed: v }); }
            }
            return true;
        }
        let (lat, lon) = self.dry(lat, lon);
        // Slowest road speed, heaviest mass, tracked only if every vehicle is.
        let models = self.world.resource::<GroundModels>().0.clone();
        let (mut v, mut mass, mut tracked) = (speed.max(0.1), 0.0f64, true);
        for u in &members {
            if let Motion::Ground(i) = u.motion && let Some(m) = models.get(i as usize) {
                v = v.min(m.road_speed); mass = mass.max(self.ground_mass(i)); tracked &= m.tracked;
            } else { v = v.min(u.max_speed.max(0.1)); }
        }
        let leader = members[0];
        // Across country when one of its vehicles is told to keep off the roads (lot P9.3 bis).
        let off_road = members.iter().any(|u| self.world.resource::<OffRoad>().0.contains(&u.id));
        let route = (if off_road { None } else { self.world.resource::<RoadsData>().0.clone() })
            .and_then(|net| net.route((leader.lat, leader.lon), (lat, lon), v, tracked, mass, &self.world.resource::<BrokenBridges>().0));
        match route {
            Some(w) => {
                let (alat, alon) = (w[0].lat, w[0].lon);
                let mut order: Vec<(f64, UnitId)> = members.iter().map(|u| (motion::distance(u.lat, u.lon, alat, alon), u.id)).collect();
                order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                let gap_ticks = (COLUMN_GAP / v / crate::time::TICK_S).round() as u64;
                for (k, (_, id)) in order.iter().enumerate() {
                    self.world.resource_mut::<Drives>().0.insert(*id, w.clone());
                    let e = self.index[id];
                    let mut u = self.world.get_mut::<Unit>(e).expect("indexed entity has a Unit");
                    u.task = Task::Drive { lat, lon, speed: v, leg: 0, start: t.0 + k as u64 * gap_ticks };
                    u.cmd_spd = v; u.mission = Mission::None;
                }
            }
            None => {
                let brg = motion::distance_bearing(leader.lat, leader.lon, lat, lon).1;
                let n = members.len() as f64;
                for (k, u) in members.iter().enumerate() {
                    let off = (k as f64 - 0.5 * (n - 1.0)) * LINE_GAP;
                    let h = if off >= 0.0 { brg + 0.5 * crate::math::PI } else { brg - 0.5 * crate::math::PI };
                    let (la, lo) = if off == 0.0 { (lat, lon) } else { motion::move_by(lat, lon, crate::math::wrap_tau(h), off.abs()) };
                    let (la, lo) = self.dry(la, lo);
                    self.world.resource_mut::<Drives>().0.remove(&u.id);
                    let e = self.index[&u.id];
                    let mut m = self.world.get_mut::<Unit>(e).expect("indexed entity has a Unit");
                    m.task = Task::Goto { lat: la, lon: lo, speed: v }; m.cmd_spd = v; m.mission = Mission::None;
                }
            }
        }
        true
    }

    /// Point 27.19: a ground unit that fires a weapon of the general model (artillery, rockets,
    /// missiles) is easier to see for `combat::FIRE_SHOWS`, as one that fires in direct fire
    /// (muzzle flash, smoke and dust of the launch): its launches of this tick, from the log.
    fn note_fire_signatures(&mut self, t: Tick) {
        let len = self.world.resource::<weapons::EngageLog>().0.len();
        let from = self.world.get_resource_or_insert_with(|| FireScan(0)).0.min(len);
        if from == len { return; }
        self.world.resource_mut::<FireScan>().0 = len;
        let shooters: Vec<UnitId> = self.world.resource::<weapons::EngageLog>().0[from..].iter()
            .filter_map(|e| match e { weapons::Event::Launch { t: te, shooter, .. } if *te == t => Some(*shooter), _ => None }).collect();
        for id in shooters {
            if self.unit(id).is_some_and(|u| u.alive && matches!(u.motion, Motion::Ground(_))) {
                self.world.resource_mut::<combat::Battlefield>().fired.insert(id, t);
            }
        }
    }

    /// Point 27.19: whether the living ground unit `unit` stands within `DEMOLITION_RANGE` of the
    /// bridge `section`, still standing.
    pub fn bridge_in_reach(&self, unit: UnitId, section: u32) -> bool {
        let Some(u) = self.unit(unit).filter(|u| u.alive && matches!(u.motion, Motion::Ground(_))) else { return false };
        if self.world.resource::<BrokenBridges>().0.contains(&section) { return false; }
        self.world.resource::<RoadsData>().0.as_ref().is_some_and(|n| n.bridges_near(u.lat, u.lon, DEMOLITION_RANGE).iter().any(|(s, _)| *s == section))
    }

    /// Destroy a bridge; vehicles whose route crosses it ahead look for another way.
    fn break_bridge(&mut self, section: u32) -> bool {
        let valid = self.world.resource::<RoadsData>().0.as_ref().is_some_and(|n| n.data.sections.get(section as usize).is_some_and(|s| s.bridge));
        if !valid || !self.world.resource_mut::<BrokenBridges>().0.insert(section) { return false; }
        let affected: Vec<UnitId> = self.world.resource::<Drives>().0.iter().filter_map(|(id, w)| {
            let e = self.index.get(id)?;
            let Task::Drive { leg, .. } = self.world.get::<Unit>(*e)?.task else { return None };
            w.iter().skip(leg as usize).any(|p| p.sec == section).then_some(*id)
        }).collect();
        for id in affected {
            let e = self.index[&id];
            let mut u = self.world.get_mut::<Unit>(e).expect("indexed entity has a Unit");
            if let Task::Drive { lat, lon, speed, .. } = u.task { u.task = Task::Goto { lat, lon, speed }; }
            self.plan_drive(id);
        }
        true
    }

    fn apply_orders(&mut self, t: Tick) {
        let due: Vec<((Tick, u64), Command)> = {
            let mut o = self.world.resource_mut::<Orders>();
            let keys: Vec<(Tick, u64)> = o.pending.range(..=(t, u64::MAX)).map(|(k, _)| *k).collect();
            keys.into_iter().map(|k| (k, o.pending.remove(&k).expect("key just read"))).collect()
        };
        for ((_, seq), c) in due {
            self.end_attacks(&c);
            // Point 26.14: an explicit depth order switches the submarine's depth reflex off.
            self.sub_depth_order(t, &c);
            let member = matches!(c, Command::AssignMission { .. } | Command::LeaveMission { .. } | Command::CancelMission { .. });
            let ok = self.exec(t, c);
            if member && ok { self.refresh_doctrine(); }
            let mut st = self.world.resource_mut::<Stats>();
            if ok { st.orders_applied += 1 } else { st.orders_rejected += 1 }
            self.world.resource_mut::<Orders>().journal.push(JournalEntry { tick: t, seq, command: c });
        }
        // Orders of the AI commanders (lot P8.1): after the journaled ones, not journaled (a replay
        // runs the commanders again).
        for c in self.take_ai_due(t) {
            if let Command::Attack { unit, .. } = c && self.has_fpv_charge(unit) { continue; }
            let ok = self.exec(t, c);
            let mut st = self.world.resource_mut::<Stats>();
            if ok { st.orders_applied += 1 } else { st.orders_rejected += 1 }
        }
    }

    /// Carry out one order at tick `t`; false when it is refused.
    fn exec(&mut self, t: Tick, c: Command) -> bool {
        // Lot P20, micro-lot 2b: a carried unit takes no order to move, fire or act (player, AI or
        // reflex); settings (ROE, emissions, doctrine, loadout, mission) still apply, for later.
        if self.is_carried(c.unit()) && matches!(c,
            Command::Goto { .. } | Command::SetSpeed { .. } | Command::SetHeading { .. } | Command::SetAltitude { .. } | Command::Stop { .. }
            | Command::Patrol { .. } | Command::ReturnToBase { .. } | Command::HoldOnGround { .. } | Command::Fire { .. } | Command::FireAt { .. }
            | Command::Attack { .. } | Command::PopSmoke { .. } | Command::LayMines { .. } | Command::Replenish { .. } | Command::Dip { .. }
            | Command::AsatTarget { .. } | Command::DemolishBridge { .. } | Command::AirRefuel { .. } | Command::TakeOff { .. }
            | Command::LaunchUuv { .. } | Command::RecoverUuv { .. } | Command::SetJamming { .. } | Command::SetJammer { .. } | Command::Follow { .. }) {
            return false;
        }
        // Registry 27.7b: a fibre drone's move order stops at the end of its fibre.
        let c = self.tether_goto(c);
        match c {
            Command::AssignMission { unit, mission } => return self.assign(unit, Some(mission)),
            Command::LeaveMission { unit } => { let had = self.mission_of(unit).is_some(); return self.assign(unit, None) && had && { self.release_unit(unit); true }; }
            _ => {}
        }
        if let Command::SetLevelRoe { level, roe, overwrite } = c {
            use weapons::Level as L;
            let members: Vec<UnitId> = match level {
                L::Side(s) => self.units().into_iter().filter(|u| u.side == s).map(|u| u.id).collect(),
                L::Mission(m) => match self.missions().get(&m) { Some(x) => x.legs.keys().copied().collect(), None => return false },
                L::Formation(f) => match self.world.resource::<Formations>().0.get(f as usize) { Some(x) => x.units.clone(), None => return false },
                L::Unit => return false,
            };
            match (level, roe) {
                (L::Side(s), Some(r)) => { self.world.resource_mut::<weapons::Roe>().sides.insert(s, r); }
                (L::Side(_), None) => return false,
                (L::Mission(m), r) => { let mut d = self.world.resource_mut::<weapons::Doctrine>(); match r { Some(r) => d.missions.insert(m, r), None => d.missions.remove(&m) }; }
                (L::Formation(f), r) => { let mut d = self.world.resource_mut::<weapons::Doctrine>(); match r { Some(r) => d.formations.insert(f, r), None => d.formations.remove(&f) }; }
                (L::Unit, _) => return false,
            }
            if overwrite {
                let mut roe = self.world.resource_mut::<weapons::Roe>();
                for u in &members { roe.units.remove(u); }
                // Overwriting a side also takes its missions' and formations' levels off.
                if matches!(level, L::Side(_)) {
                    let side = match level { L::Side(s) => s, _ => unreachable!() };
                    let mine: Vec<u32> = self.missions().values().filter(|m| m.side == side).map(|m| m.id).collect();
                    let forms: Vec<u32> = self.world.resource::<Formations>().0.iter().enumerate().filter(|(_, f)| f.units.first().and_then(|u| self.unit(*u)).is_some_and(|u| u.side == side)).map(|(i, _)| i as u32).collect();
                    let mut d = self.world.resource_mut::<weapons::Doctrine>();
                    for m in mine { d.missions.remove(&m); }
                    for f in forms { d.formations.remove(&f); }
                }
            }
            self.refresh_doctrine();
            return true;
        }
        if let Command::SetLevelEmcon { level, emcon } = c {
            use weapons::Level as L;
            let members: Vec<UnitId> = match level {
                L::Side(s) => self.units().into_iter().filter(|u| u.side == s).map(|u| u.id).collect(),
                L::Mission(m) => match self.missions().get(&m) { Some(x) => x.legs.keys().copied().collect(), None => return false },
                L::Formation(f) => match self.world.resource::<Formations>().0.get(f as usize) { Some(x) => x.units.clone(), None => return false },
                L::Unit => return false,
            };
            {
                let mut le = self.world.resource_mut::<sense::LevelEmcon>();
                match (level, emcon) {
                    (L::Side(s), Some(e)) => { le.sides.insert(s, e); }
                    (L::Side(_), None) => return false,
                    (L::Mission(m), Some(e)) => { le.missions.insert(m, e); }
                    (L::Mission(m), None) => { le.missions.remove(&m); }
                    (L::Formation(f), Some(e)) => { le.formations.insert(f, e); }
                    (L::Formation(f), None) => { le.formations.remove(&f); }
                    (L::Unit, _) => return false,
                }
            }
            if let Some(e) = emcon { for u in members { self.apply_emcon(u, e); } }
            return true;
        }
        if let Command::SetAirTactic { side, unit, tactic, on } = c { return self.set_air_tactic(side, unit, usize::from(tactic), on); }
        if let Command::SetAirLogistics { side, mission, option, on } = c { return self.set_air_logistics(side, mission, usize::from(option), on); }
        if let Command::SetSubReflex { side, unit, on } = c { return self.set_sub_reflex(side, unit, on); }
        if let Command::SetAmmoEconomy { side, unit, on } = c {
            if unit.is_some_and(|id| self.unit(id).is_none_or(|u| u.side != side)) { return false; }
            let mut economy = self.world.resource_mut::<weapons::AmmoEconomy>();
            match (unit, on) {
                (Some(id), Some(value)) => { economy.units.insert(id, value); }
                (Some(id), None) => { economy.units.remove(&id); }
                (None, Some(true)) => { economy.sides.insert(side); }
                (None, _) => { economy.sides.remove(&side); }
            }
            return true;
        }
        if let Command::SetShootScoot { side, unit, on } = c { return self.set_shoot_scoot(side, unit, on); }
        if let Command::SetEscortJam { id, on } = c { return self.set_escort_jam(id, on); }
        if let Command::SetReleaseLine { id, line } = c { return self.order_release_line(id, line).is_ok(); }
        if let Command::AirRefuel { unit, mission } = c { return self.air_refuel(unit, mission, t); }
        if let Command::SetMissionLoadout { id, platform, loadout } = c { return self.set_mission_loadout(id, platform, loadout); }
        if let Command::SetUnitLoadout { unit, loadout } = c { return self.set_unit_loadout(unit, loadout); }
        if let Command::Embark { unit, carrier } = c { return self.order_embark(t, unit, carrier); }
        if let Command::Disembark { carrier } = c { return self.order_set_down(carrier, transport::SetDown::Disembark { since: None }); }
        if let Command::Airdrop { carrier, lat, lon } = c {
            if !(lat.is_finite() && lon.is_finite()) || !self.unit(carrier).is_some_and(|k| matches!(k.motion, Motion::Air(_))) { return false; }
            return self.order_set_down(carrier, transport::SetDown::Drop { lat, lon });
        }
        if let Command::DisembarkAt { carrier, lat, lon } = c {
            let fixed = self.unit(carrier).is_some_and(|k| matches!(k.motion, Motion::Air(i) if self.air_model(i).is_none_or(|m| m.wing == crate::flight::Wing::Fixed)));
            if !(lat.is_finite() && lon.is_finite()) || fixed { return false; }
            return self.order_set_down(carrier, transport::SetDown::DisembarkAt { lat, lon, since: None, resume: None });
        }
        if let Command::EditFlightPlan { id, edit } = c { return self.edit_flight_plan(id, edit); }
        if let Command::SetWeaponDoctrine { side, unit, domain, rounds, range_pct } = c {
            let d = usize::from(domain);
            if d > 3 || rounds > weapons::MAX_ROUNDS { return false; }
            if range_pct != 0 && !(weapons::RANGE_PCT_BOUNDS.0..=weapons::RANGE_PCT_BOUNDS.1).contains(&range_pct) { return false; }
            if let Some(id) = unit && self.unit(id).is_none_or(|u| u.side != side) { return false; }
            let mut wd = self.world.resource_mut::<weapons::WeaponDoctrine>();
            let e = match unit { Some(id) => wd.units.entry(id).or_default(), None => wd.sides.entry(side).or_default() };
            e.rounds[d] = rounds;
            e.range_pct[d] = range_pct;
            let empty = *e == weapons::Employ::default();
            if empty { match unit { Some(id) => { wd.units.remove(&id); } None => { wd.sides.remove(&side); } } }
            return true;
        }
        if let Command::SetDomainRoe { level, unit, domain, roe } = c {
            use weapons::Level as L;
            let Some(k) = weapons::DomainRoe::index(domain) else { return false };
            let code = weapons::DomainRoe::code(roe);
            let ok = match level {
                L::Side(_) => true,
                L::Mission(m) => self.missions().contains_key(&m),
                L::Formation(f) => (f as usize) < self.world.resource::<Formations>().0.len(),
                L::Unit => self.unit(unit).is_some(),
            };
            if !ok { return false; }
            {
                let mut dr = self.world.resource_mut::<weapons::DomainRoe>();
                fn put<K: Ord + Copy>(m: &mut BTreeMap<K, [u8; 4]>, key: K, k: usize, code: u8) {
                    let e = m.entry(key).or_insert([0; 4]);
                    e[k] = code;
                    if *e == [0; 4] { m.remove(&key); }
                }
                match level {
                    L::Side(s) => put(&mut dr.sides, s, k, code),
                    L::Mission(m) => put(&mut dr.missions, m, k, code),
                    L::Formation(f) => put(&mut dr.formations, f, k, code),
                    L::Unit => put(&mut dr.units, unit, k, code),
                }
            }
            self.refresh_domain_roe();
            return true;
        }
        if let Command::ClearRoe { unit } = c {
            return self.world.resource_mut::<weapons::Roe>().units.remove(&unit).is_some();
        }
        // Lot V0d: missions attached to objectives, groups formed during the simulation.
        if let Command::SetMissionObjective { id, objective, stop } = c { return self.set_mission_objective(id, objective, stop).is_ok(); }
        let group_change = match c {
            Command::FormGroup { id, side, leader, name, style } => Some(self.form_group(id, side, leader, &missions::coord_name_str(&name), style)),
            Command::GroupAdd { group, unit } => Some(self.group_add(group, unit)),
            Command::GroupRemove { group, unit } => Some(self.group_remove(group, unit)),
            Command::SetGroupLeader { group, unit } => Some(self.set_group_leader(group, unit)),
            Command::SetGroupStyle { group, style } => Some(self.set_group_style(group, style)),
            Command::DissolveGroup { group } => Some(self.dissolve_group(group)),
            _ => None,
        };
        if let Some(ok) = group_change {
            // Rules set on a formation follow its members.
            if ok { self.refresh_doctrine(); }
            return ok;
        }
        if let Command::DefineMission { id, side, kind } = c {
            if id >> 24 != u32::from(side) { return false; }
            let name = format!("{}-{}", kind.code(), id & 0x00ff_ffff);
            return self.define_mission(id, side, &name, kind).is_ok();
        }
        if let Command::DefineResupply { id, side, from, to, items, repeat } = c {
            if id >> 24 != u32::from(side) || self.missions().contains_key(&id) { return false; }
            let bases = &self.logistics().bases;
            let (Some(a), Some(b)) = (bases.get(from as usize).map(|x| x.0.clone()), bases.get(to as usize).map(|x| x.0.clone())) else { return false };
            let name = format!("LOG-{}", id & 0x00ff_ffff);
            return self.define_resupply_as(id, side, &name, &a, &b, items.iter().copied().filter(|x| x.1 > 0).collect(), repeat).is_ok();
        }
        if let Command::CancelMission { id } = c {
            return self.cancel_mission(id);
        }
        if let Command::SetMissionLinks { id, links } = c {
            return self.set_mission_links(id, links).is_ok();
        }
        if let Command::SetStrikePlan { id, plan } = c {
            return self.set_strike_plan(id, plan).is_ok();
        }
        if let Command::SetGroupTot { group, tot } = c {
            return self.set_group_tot(group, tot).is_ok();
        }
        if let Command::DefineCoordGroup { side, name } = c {
            let name = missions::coord_name_str(&name);
            if name.is_empty() { return false; }
            self.coord_group(side, &name);
            return true;
        }
        if let Command::SpaceRequest { id, side, lat, lon, radius, priority } = c {
            return self.space_request(id, side, lat, lon, radius, priority);
        }
        if let Command::SpaceCancel { id } = c {
            return self.space_cancel(id);
        }
        if let Command::SetSpaceRoe { side, level } = c {
            return counterspace::SpaceRoe::from_u8(level).map(|r| self.set_space_roe(side, r)).is_some();
        }
        if let Command::AsatTarget { unit, sat } = c {
            return self.asat_target(unit, sat);
        }
        if let Command::AsatCancel { id } = c {
            return self.asat_cancel(id);
        }
        if let Command::RequestEscalation { side } = c {
            return self.request_escalation(side);
        }
        if let Command::RequestDeescalation { side } = c {
            return self.request_deescalation(side);
        }
        if let Command::GeoDecision { side, kind } = c {
            return self.geo_decision(side, kind);
        }
        if let Command::CyberStart { side, kind, contact } = c {
            return self.cyber_start(side, kind, contact);
        }
        if let Command::CyberCancel { id } = c {
            return self.cyber_cancel(id);
        }
        if let Command::SetCyberPosture { side, level } = c {
            return self.set_cyber_posture(side, level);
        }
        if let Command::DefineObjective { id, side, kind, value, phase } = c {
            if id >> 24 != u32::from(side) || id & missions::PLAYER_OBJECTIVE == 0 || !value.is_finite() { return false; }
            if let missions::PlayerObjective::Protect { unit } = kind && !self.unit(unit).is_some_and(|u| u.side == side) { return false; }
            let name = format!("{}-{}", kind.code(), id & 0x007f_ffff);
            return self.add_objective(missions::Objective { id, side, name, kind: kind.kind(), value: value.clamp(0.0, 1000.0), phase }).is_ok();
        }
        if let Command::EditObjective { id, side, edit } = c { return self.edit_objective(id, side, &edit).is_ok(); }
        if let Command::RemoveObjective { id } = c {
            if id & missions::PLAYER_OBJECTIVE == 0 { return false; }
            let mut p = self.world.resource_mut::<missions::Plans>();
            let n = p.objectives.len();
            p.objectives.retain(|o| o.id != id);
            let gone = p.objectives.len() < n;
            if gone { self.world.resource_mut::<groups::GroupOps>().links.retain(|_, l| l.objective != id); }
            return gone;
        }
        if let Command::SetRoads { unit, roads } = c {
            let ok = self.unit(unit).is_some_and(|u| u.alive && matches!(u.motion, Motion::Ground(_)));
            if ok {
                let changed = { let mut o = self.world.resource_mut::<OffRoad>(); if roads { o.0.remove(&unit) } else { o.0.insert(unit) } };
                // A vehicle on its way takes the new choice at once.
                if changed && let Some(&e) = self.index.get(&unit) {
                    let task = self.world.get::<Unit>(e).expect("indexed").task;
                    if let Task::Drive { lat, lon, speed, .. } | Task::Goto { lat, lon, speed } = task {
                        self.world.get_mut::<Unit>(e).expect("indexed").task = Task::Goto { lat, lon, speed };
                        self.world.resource_mut::<Drives>().0.remove(&unit);
                        self.plan_drive(unit);
                    }
                }
            }
            return ok;
        }
        // Lot M11-M12: laying mines, replenishing, dipping.
        if let Command::LayMines { unit, launcher, lat, lon, radius, count } = c {
            let model = self.world.resource::<weapons::Arsenals>().0.get(&unit).and_then(|a| a.launchers.get(launcher as usize))
                .and_then(|l| self.world.resource::<weapons::WeaponModels>().0.get(l.weapon as usize).cloned()).filter(|m| m.kind == weapons::WeaponKind::Mine);
            // Point 3.9: a zone whose floor (at its centre) does not suit the mine is refused, rather
            // than the layer cruising there without dropping anything.
            let floor = navalops::water_depth(self.world.resource::<sense::Acoustics>(), self.world.resource::<Epoch>(), t, lat, lon);
            let suits = model.as_ref().is_some_and(|m| floor.is_none_or(|w| w >= m.range_min[0] && w <= m.range_min[1].max(m.range_min[0])));
            let ok = self.unit(unit).is_some_and(|u| u.alive) && count > 0 && radius > 0.0 && suits;
            if ok {
                let mut ops = self.world.resource_mut::<navalops::NavalOps>();
                ops.ras.remove(&unit); ops.dips.remove(&unit);
                ops.lays.insert(unit, navalops::Lay { launcher, lat, lon, radius: radius.clamp(200.0, 50_000.0), left: count, last: None, legs: 0 });
                if let Some(&e) = self.index.get(&unit) {
                    let mut u = self.world.get_mut::<Unit>(e).expect("indexed");
                    u.task = Task::Goto { lat, lon, speed: u.max_speed }; u.cmd_spd = u.max_speed; u.mission = Mission::None;
                }
                self.world.resource_mut::<Drives>().0.remove(&unit);
            }
            return ok;
        }
        if let Command::Replenish { unit, tanker } = c {
            let side = self.unit(unit).filter(|u| u.alive && matches!(u.motion, Motion::Sea(_))).map(|u| u.side);
            let ok = side.is_some() && unit != tanker && self.unit(tanker).is_some_and(|k| k.alive && Some(k.side) == side)
                && (self.world.resource::<navalops::NavalOps>().cargo.get(&tanker).is_some_and(|c| *c > 0.0)
                    // Registry 26.18: or munitions for the others.
                    || self.world.resource::<logistics::Logistics>().freight.get(&tanker).is_some_and(|f| f.values().any(|n| *n > 0)));
            if ok {
                let mut ops = self.world.resource_mut::<navalops::NavalOps>();
                ops.lays.remove(&unit); ops.dips.remove(&unit);
                ops.ras.insert(unit, navalops::Ras { tanker, received: 0.0, alongside: false });
            }
            return ok;
        }
        if let Command::Dip { unit, lat, lon } = c {
            let dipping = self.world.resource::<sense::Fits>().0.get(&unit).is_some_and(|v| v.iter().any(|f|
                self.world.resource::<sense::SensorModels>().0.get(f.model as usize).is_some_and(|m| m.sonar.is_some_and(|s| s.depth > 0.0))));
            let ok = dipping && self.unit(unit).is_some_and(|u| u.alive && matches!(u.motion, Motion::Air(_)));
            if ok {
                let mut ops = self.world.resource_mut::<navalops::NavalOps>();
                ops.lays.remove(&unit); ops.ras.remove(&unit);
                ops.dips.insert(unit, (lat, lon));
                let on_deck = self.world.resource::<decks::Decks>().hosted.contains_key(&unit);
                let now = self.tick();
                if let Some(&e) = self.index.get(&unit) {
                    let mut u = self.world.get_mut::<Unit>(e).expect("indexed");
                    if let Task::Grounded { until } = u.task {
                        // Lot M30a (point 27.12): a helicopter on the ground takes off for its dip
                        // when its turnaround ends (it used to leave at once); on a flight deck
                        // it goes to the launch queue, as for a transit.
                        u.mission = Mission::Transit { lat, lon, speed: u.max_speed }; u.cmd_spd = u.max_speed;
                        if on_deck && until == decks::AWAITING { u.task = Task::Grounded { until: now }; }
                    } else {
                        u.task = Task::Goto { lat, lon, speed: u.max_speed }; u.cmd_spd = u.max_speed; u.mission = Mission::None;
                    }
                }
            }
            return ok;
        }
        // A new route takes the unit off its laying, replenishment or dip.
        if matches!(c, Command::Goto { .. } | Command::Stop { .. } | Command::Patrol { .. } | Command::ReturnToBase { .. }) {
            // Lot ED3 bis: an order of route ends the unit's itinerary.
            self.drop_itinerary(c.unit());
            let mut ops = self.world.resource_mut::<navalops::NavalOps>();
            if !ops.quiet() { let u = c.unit(); ops.lays.remove(&u); ops.ras.remove(&u); ops.dips.remove(&u); }
        }
        // Registry 46.16: an order of route, attack or mission ends an escort order. Registry 46.23
        // (P, 19/12/2026): so does an order of speed or heading, which the escort would otherwise
        // overwrite at once (the order seemed refused).
        if matches!(c, Command::Goto { .. } | Command::SetSpeed { .. } | Command::SetHeading { .. } | Command::Stop { .. } | Command::Patrol { .. } | Command::ReturnToBase { .. } | Command::Attack { .. } | Command::AssignMission { .. }) {
            self.world.resource_mut::<follow::Follows>().0.remove(&c.unit());
        }
        if let Command::Follow { unit, target } = c {
            let Some(o) = self.follow_order(unit, target) else { return false };
            // An aircraft on the ground (on alert, or after its turnaround) takes off for the target
            // as for an order of route; the escort takes over once it is airborne.
            if self.unit(unit).is_some_and(|u| matches!(u.task, Task::Grounded { .. })) {
                self.exec(t, Command::Goto { unit, lat: o.last.0, lon: o.last.1, speed: f64::INFINITY });
            }
            self.world.resource_mut::<weapons::Attacks>().0.remove(&unit);
            self.world.resource_mut::<follow::Follows>().0.insert(unit, o);
            return true;
        }
        if let Command::CancelAttack { unit } = c {
            return self.world.resource_mut::<weapons::Attacks>().0.remove(&unit).is_some();
        }
        if let Command::Attack { unit, contact } = c {
            let ok = self.can_attack(unit, contact);
            if ok { self.world.resource_mut::<weapons::Attacks>().0.insert(unit, contact); }
            return ok;
        }
        if let Command::Fire { unit, launcher, aim, salvo } = c {
            let ok = weapons::accept_fire(&mut self.world, unit, launcher, aim, salvo);
            return ok;
        }
        if let Command::SetRoe { .. } | Command::SetSideRoe { .. } = c {
            let ok = match c {
                Command::SetRoe { unit, level } => self.unit(unit).is_some_and(|u| u.alive) && { self.world.resource_mut::<weapons::Roe>().units.insert(unit, level); true },
                Command::SetSideRoe { side, level } => { self.world.resource_mut::<weapons::Roe>().sides.insert(side, level); true }
                _ => false,
            };
            return ok;
        }
        if let Command::SetRadioSilence { unit, on } = c {
            let ok = self.unit(unit).is_some_and(|u| u.alive);
            if ok { let mut cm = self.world.resource_mut::<comms::Comms>(); if on { cm.silent.insert(unit); } else { cm.silent.remove(&unit); } cm.computed = None; }
            return ok;
        }
        if let Command::SetJamming { unit, on } | Command::SetJammer { unit, on, .. } = c {
            // Lot M30a (point 27.22): `SetJammer` switches one kind only.
            let only = if let Command::SetJammer { kind, .. } = c { Some(kind) } else { None };
            let want = |k: u8| only.is_none_or(|x| x == k);
            let radar = want(JAM_RADAR) && self.world.resource::<sense::Jammers>().0.contains_key(&unit);
            let comm = want(JAM_COMMS) && self.world.resource::<comms::Comms>().jammers.contains_key(&unit);
            let gnss = want(JAM_GNSS) && self.world.resource::<gnss::GnssJam>().jammers.contains_key(&unit);
            let sat = want(JAM_SATCOM) && self.world.resource::<satcom::SatcomJam>().jammers.contains_key(&unit);
            let laser = want(JAM_LASER) && self.world.resource::<counterspace::CounterSpace>().lasers.contains_key(&unit);
            let ok = self.unit(unit).is_some_and(|u| u.alive) && (radar || comm || gnss || sat || laser);
            // Dazzling lasers (lot P11.8), switched with the jammers.
            if ok && laser && let Some(l) = self.world.resource_mut::<counterspace::CounterSpace>().lasers.get_mut(&unit) { l.on = on; }
            // Satellite communications jammers (lot P11.6.e): taken at the next 10 s check.
            if ok && sat { for j in self.world.resource_mut::<satcom::SatcomJam>().jammers.get_mut(&unit).expect("checked").iter_mut() { j.on = on; } }
            // GNSS jammers (lot P11.5.c): taken into the active sources at the next 10 s check.
            if ok && gnss { for j in self.world.resource_mut::<gnss::GnssJam>().jammers.get_mut(&unit).expect("checked").iter_mut() { j.on = on; } }
            if ok && radar { for j in self.world.resource_mut::<sense::Jammers>().0.get_mut(&unit).expect("checked").iter_mut() { j.on = on; } }
            // Communications jammers (lot P7.5): the networks are recomputed at the next second.
            if ok && comm { let mut cm = self.world.resource_mut::<comms::Comms>(); for j in cm.jammers.get_mut(&unit).expect("checked").iter_mut() { j.on = on; } cm.computed = None; }
            return ok;
        }
        if let Command::SetEmission { unit, .. } | Command::SetEmcon { unit, .. } = c {
            let ok = self.index.contains_key(&unit) && self.unit(unit).is_some_and(|u| u.alive);
            if ok {
                let models = self.world.resource::<sense::SensorModels>().0.clone();
                if let Some(v) = self.world.resource_mut::<sense::Fits>().0.get_mut(&unit) {
                    for f in v.iter_mut() {
                        let Some(m) = models.get(f.model as usize) else { continue };
                        match c {
                            Command::SetEmission { on, .. } => if m.kind.emits() { f.on = on; },
                            Command::SetEmcon { level, .. } => f.on = sense::emcon_allows(m, level),
                            _ => {}
                        }
                    }
                }
            }
            return ok;
        }
        if let Command::FormationGoto { formation, lat, lon, speed } = c {
            let ok = self.formation_goto(formation, lat, lon, speed, t);
            return ok;
        }
        if let Command::FormationStop { formation } = c {
            let members = self.world.resource::<Formations>().0.get(formation as usize).map(|f| f.units.clone());
            let ok = members.is_some();
            for id in members.unwrap_or_default() {
                if let Some(&e) = self.index.get(&id) && let Some(mut u) = self.world.get_mut::<Unit>(e) && u.alive { apply(&mut u, Command::Stop { unit: id }); }
                self.world.resource_mut::<Drives>().0.remove(&id);
            }
            return ok;
        }
        if let Command::FireAt { unit, target, gun, round } = c {
            let ok = self.fire_at(unit, target, gun as usize, round, t).is_ok();
            return ok;
        }
        if let Command::PopSmoke { unit } = c {
            let ok = self.pop_smoke(unit, t);
            return ok;
        }
        if let Command::BreakBridge { section } = c {
            let ok = self.break_bridge(section);
            return ok;
        }
        if let Command::DemolishBridge { unit, section } = c {
            let ok = self.bridge_in_reach(unit, section) && self.break_bridge(section);
            return ok;
        }
        if let Command::DelegateUnit { side, unit } = c {
            let ok = self.unit(unit).is_some_and(|u| u.side == side);
            if ok { self.world.resource_mut::<ai::DelegationDraft>().0.entry(side).or_default().insert(unit); }
            return ok;
        }
        if let Command::Delegate { side, on, cfg, domains } = c { return self.delegate(side, on, cfg, domains); }
        if let Command::DeclareChannel { side, a, b, width } = c { return self.add_mine_channel(side, vec![a, b], width, 0).is_ok(); }
        if let Command::RetaskMission { id, kind } = c { return self.retask_mission(id, kind).is_ok(); }
        if let Command::SetMissionArea { id, side, lat, lon, radius, alt } = c {
            let centre = match (lat, lon) { (Some(a), Some(b)) => Some((a, b)), (None, None) => None, _ => return false };
            return self.set_mission_area(id, side, centre, radius, alt).is_ok();
        }
        if let Command::SetFireReserve { side, unit, pct } = c { return self.order_fire_reserve(side, unit, pct); }
        if let Command::CopyMissionShape { id, side, from } = c { return self.copy_mission_shape(id, side, from).is_ok(); }
        if let Command::StayOnGround { unit } = c { return self.stay_on_ground(unit); }
        if let Command::TakeOff { unit } = c { return self.take_off(unit, t); }
        // Registry 24.29: launch and recovery of an unmanned underwater vehicle carried by a ship.
        if let Command::LaunchUuv { unit } = c { return self.launch_uuv(unit, t); }
        if let Command::RecoverUuv { unit } = c { return self.recover_uuv(unit); }
        if let Command::Goto { unit, .. } | Command::Stop { unit } | Command::Patrol { unit, .. } | Command::SetHeading { unit, .. } | Command::AssignMission { unit, .. } = c { self.uuv_ordered(unit); }
        if let Command::DefineRoeZone { .. } | Command::AddRoeZonePoint { .. } | Command::RemoveRoeZone { .. } | Command::SetPosture { .. } = c { return self.exec_roe_ext(c); }
        // Lot 123 ter: an aircraft waiting on a flight deck keeps its transit for its launch.
        let on_deck = self.world.resource::<decks::Decks>().hosted.contains_key(&c.unit());
        let ok = match self.index.get(&c.unit()).copied() {
            Some(e) => {
                let mut u = self.world.get_mut::<Unit>(e).expect("indexed entity has a Unit");
                if !u.alive { false }
                else if let (Command::Goto { lat, lon, speed, .. }, Task::Grounded { until }) = (c, u.task) {
                    // Registry 27.3: an aircraft on the ground (on a deck since lot 123 ter, at a land
                    // base too) keeps the transit for its take-off, after its turnaround and while a
                    // runway is in action (`motion::advance_air`); it no longer leaves at once.
                    u.mission = Mission::Transit { lat, lon, speed: speed.max(0.0) };
                    u.cmd_spd = speed.max(0.0);
                    // Kept on the ground for an order: it now goes (to the catapults on a deck).
                    if until == decks::AWAITING { u.task = Task::Grounded { until: t }; }
                    true
                } else if matches!(c, Command::Stop { .. } | Command::SetHeading { .. }) && matches!(u.task, Task::Grounded { .. }) && matches!(u.motion, Motion::Air(_)) {
                    // Registry 27.3: neither takes an aircraft off the ground.
                    u.mission = Mission::None;
                    true
                } else {
                    let awaiting = on_deck && matches!(c, Command::Patrol { .. }) && u.task == (Task::Grounded { until: decks::AWAITING });
                    apply(&mut u, c);
                    if awaiting { u.task = Task::Grounded { until: t }; }
                    true
                }
            }
            None => false,
        };
        if ok { self.plan_drive(c.unit()); }
    ok
    }

    /// Fingerprint of the full simulated state (units in id order, clock, pending orders).
    pub fn fingerprint(&self) -> u64 {
        let mut f = Fingerprint::default();
        f.add(self.tick().0);
        f.add(self.seed());
        // Every unit field, through its serialised form (bincode: fixed layout, little-endian).
        for u in self.units() {
            for b in bincode::serialize(&u).expect("unit serialisation cannot fail").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        for b in bincode::serialize(&self.world.resource::<Routes>().0).expect("routes serialise").chunks(8) {
            let mut w = [0u8; 8];
            w[..b.len()].copy_from_slice(b);
            f.add(u64::from_le_bytes(w));
        }
        for (t, seq) in self.world.resource::<Orders>().pending.keys() { f.add(t.0); f.add(*seq); }
        let economy = self.ammo_economy();
        if !economy.sides.is_empty() || !economy.units.is_empty() {
            for b in bincode::serialize(economy).expect("ammo economy serialises").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        let laser = self.world.resource::<support::LaserFlags>();
        if !laser.is_empty() {
            for b in bincode::serialize(laser).expect("laser flags serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Lot ED3 bis: polygon zones and itineraries, once there is one (unchanged fingerprint before).
        let sh = self.world.resource::<shapes::Shapes>();
        if !sh.is_empty() {
            for b in bincode::serialize(sh).expect("shapes serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Registry 24.29: carried underwater vehicles, once there is one (unchanged before).
        let uo = self.world.resource::<uuvops::UuvOps>();
        if !uo.is_empty() {
            for b in bincode::serialize(uo).expect("uuv ops serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Lot P20, micro-lot 5: units carried and transport orders, once there are some (unchanged before).
        let (cr, lf) = (self.carried(), self.lift());
        if !cr.carrier_of.is_empty() || !lf.pending.is_empty() || !lf.set_down.is_empty() || !lf.dismounted.is_empty() {
            for b in bincode::serialize(&(cr, &lf.pending, &lf.set_down, &lf.dismounted)).expect("transport serialises").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // F-34: zones of engagement and postures, once there is one (unchanged before).
        let rx = self.world.resource::<weapons::RoeExt>();
        if !rx.is_empty() {
            for b in bincode::serialize(rx).expect("roe zones serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Registry 27.7a: drones without their operator link, once there is one (unchanged before).
        let ll = &self.world.resource::<linkloss::LinkLoss>().lost;
        if !ll.is_empty() {
            for b in bincode::serialize(ll).expect("link loss serialises").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // F-132: scenario events, once a scenario has some (unchanged fingerprint before).
        let se = self.world.resource::<events::ScenarioEvents>();
        if !se.is_empty() {
            for b in bincode::serialize(se).expect("scenario events serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Requirement F-30: naval missions, once there is one (unchanged fingerprint before).
        let nm = self.world.resource::<navmissions::NavMissions>();
        if !nm.is_empty() {
            for b in bincode::serialize(nm).expect("naval missions serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Lot V0d: missions attached to objectives and groups formed during the simulation, with
        // the formations then, once there is one (unchanged fingerprint before).
        let go = self.world.resource::<groups::GroupOps>();
        if !go.is_empty() {
            for b in bincode::serialize(&(go, self.world.resource::<Formations>())).expect("groups serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w) ^ 54 << 56);
            }
        }
        // Requirement F-31: screen and support missions, once one ran (unchanged fingerprint before).
        let lm = self.world.resource::<landmis::LandMissions>();
        if !lm.is_empty() {
            for b in bincode::serialize(lm).expect("land missions serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        f.add(self.start().to_bits());
        // Space (lot P11.2), only when it is on: with space off, the fingerprint is the one of before.
        let sp = self.world.resource::<space::Space>();
        if sp.enabled {
            for b in bincode::serialize(sp).expect("space serialises").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
            // GNSS jamming (lot P11.5.c), once there is a jammer or a zone.
            let gj = self.world.resource::<gnss::GnssJam>();
            if !gj.is_empty() {
                for b in bincode::serialize(gj).expect("gnss serialises").chunks(8) {
                    let mut w = [0u8; 8];
                    w[..b.len()].copy_from_slice(b);
                    f.add(u64::from_le_bytes(w));
                }
            }
            // Satellite communications jamming (lot P11.6.e/f), once there is a jammer, a zone or a
            // drone steered by satellite.
            let sj = self.world.resource::<satcom::SatcomJam>();
            if !sj.is_empty() {
                for b in bincode::serialize(sj).expect("satcom serialises").chunks(8) {
                    let mut w = [0u8; 8];
                    w[..b.len()].copy_from_slice(b);
                    f.add(u64::from_le_bytes(w));
                }
            }
            // Counter-space (lot P11.8), once there is a launcher, a laser, a station or a rule.
            let cs = self.world.resource::<counterspace::CounterSpace>();
            if !cs.is_empty() {
                for b in bincode::serialize(cs).expect("counter-space serialises").chunks(8) {
                    let mut w = [0u8; 8];
                    w[..b.len()].copy_from_slice(b);
                    f.add(u64::from_le_bytes(w));
                }
            }
            // Early warning (lot P11.7), once a ballistic missile has been fired.
            let ew = self.world.resource::<early_warning::EarlyWarning>();
            if !ew.is_empty() {
                for b in bincode::serialize(ew).expect("early warning serialises").chunks(8) {
                    let mut w = [0u8; 8];
                    w[..b.len()].copy_from_slice(b);
                    f.add(u64::from_le_bytes(w));
                }
            }
            // Space intelligence (lot P11.4), once there is a request or a product.
            let si = self.world.resource::<intel::SpaceIntel>();
            if !si.requests.is_empty() || !si.products.is_empty() {
                for b in bincode::serialize(&(&si.requests, &si.products)).expect("intel serialises").chunks(8) {
                    let mut w = [0u8; 8];
                    w[..b.len()].copy_from_slice(b);
                    f.add(u64::from_le_bytes(w));
                }
            }
        }
        // Geopolitics (lot P12.1), only when it is on.
        let gp = self.world.resource::<geopol::Geopolitics>();
        if gp.enabled {
            for b in bincode::serialize(gp).expect("geopolitics serialises").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Cyber operations (lot P12.4), once there is a team or an operation.
        let cy = self.world.resource::<cyber::Cyber>();
        if !cy.is_empty() {
            for b in bincode::serialize(cy).expect("cyber serialises").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Sensors fitted and the pictures of every side (lot P4).
        for b in bincode::serialize(&self.world.resource::<sense::Fits>().0).expect("fits serialise").chunks(8) {
            let mut w = [0u8; 8];
            w[..b.len()].copy_from_slice(b);
            f.add(u64::from_le_bytes(w));
        }
        for b in bincode::serialize(self.world.resource::<sense::Signatures>()).expect("signatures serialise").chunks(8) {
            let mut w = [0u8; 8];
            w[..b.len()].copy_from_slice(b);
            f.add(u64::from_le_bytes(w));
        }
        for b in bincode::serialize(&self.world.resource::<sense::Pictures>().0).expect("pictures serialise").chunks(8) {
            let mut w = [0u8; 8];
            w[..b.len()].copy_from_slice(b);
            f.add(u64::from_le_bytes(w));
        }
        // Weapons fitted and munitions in flight (lot P5.2); nothing added for a world without weapons,
        // so that earlier fingerprints stay comparable.
        let (ars, mun) = (self.world.resource::<weapons::Arsenals>(), self.world.resource::<weapons::Munitions>());
        if !ars.0.is_empty() || mun.next_id > 0 {
            let harms = self.world.resource::<weapons::Harms>();
            for b in bincode::serialize(&ars.0).expect("arsenals serialise").chunks(8).chain(bincode::serialize(mun).expect("munitions serialise").chunks(8))
                .chain(bincode::serialize(&harms.0).expect("harms serialise").chunks(8))
                .chain(bincode::serialize(&self.world.resource::<sense::Jammers>().0).expect("jammers serialise").chunks(8))
                .chain(bincode::serialize(&self.world.resource::<damage::Hulls>().0.iter().filter(|(_, h)| h.dp_lost > 0.0).collect::<Vec<_>>()).expect("hulls serialise").chunks(8))
                .chain(bincode::serialize(self.world.resource::<weapons::Roe>()).expect("roe serialise").chunks(8))
                .chain(bincode::serialize(self.world.resource::<sense::Threats>()).expect("threats serialise").chunks(8))
                // Outages (lot P10.92), only when there are some: earlier fingerprints stay comparable.
                .chain({ let o = &self.world.resource::<damage::Structures>().out; if o.is_empty() { Vec::new() } else { bincode::serialize(o).expect("outages serialise") } }.chunks(8))
                // Air bases (lot P10.95): stocks, rearming, places, only when there are some.
                .chain({ let b = self.world.resource::<damage::Airbases>(); if b.stocks.is_empty() && b.rearmed.is_empty() && b.shelter.is_empty() { Vec::new() }
                         else { bincode::serialize(&(&b.stocks, &b.rearmed, &b.shelter)).expect("air bases serialise") } }.chunks(8))
                // Naval operations (lots M11-M12): mines, laying, cargo, replenishment, dips, only when there are some.
                .chain({ let n = self.world.resource::<navalops::NavalOps>(); if n.quiet() && n.cargo.is_empty() { Vec::new() } else { bincode::serialize(n).expect("naval serialise") } }.chunks(8))
                // Resupply (lot P10.98): manifests, cargo and shipments, only when something moves.
                .chain({ let l = self.world.resource::<logistics::Logistics>(); if l.quiet() { Vec::new() }
                         else { bincode::serialize(&(&l.manifests, &l.freight, &l.journal)).expect("logistics serialise") } }.chunks(8)) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Road routes and destroyed bridges (lot P6.2), only when there are some.
        let (dr, br) = (self.world.resource::<Drives>(), self.world.resource::<BrokenBridges>());
        if !dr.0.is_empty() || !br.0.is_empty() {
            for b in bincode::serialize(dr).expect("drives serialise").chunks(8).chain(bincode::serialize(br).expect("bridges serialise").chunks(8)) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Air-defence batteries (lot P6.8), only when there are some.
        let bats = self.world.resource::<weapons::Batteries>();
        if !bats.0.is_empty() { for b in bincode::serialize(bats).expect("batteries serialise") { f.add(b as u64); } }
        // Ground combat (lot P6.4 onwards), only when there are vehicles or smoke.
        let (vs, bf) = (self.world.resource::<combat::Vehicles>(), self.world.resource::<combat::Battlefield>());
        if !vs.0.is_empty() || !bf.smokes.is_empty() {
            for b in bincode::serialize(vs).expect("vehicles serialise").chunks(8).chain(bincode::serialize(bf).expect("battlefield serialise").chunks(8)) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Networks and detections in transit (lot P7), only when means are fitted.
        let cm = self.world.resource::<comms::Comms>();
        if !cm.is_empty() {
            for b in bincode::serialize(cm).expect("comms serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // AI commanders (lot P8.1), only when there are some: orders in transit, decisions, states.
        let ad = self.world.resource::<ai::AiData>();
        if !ad.is_empty() || !self.commanders.is_empty() {
            let states: Vec<(u8, Vec<u8>)> = self.commanders.iter().map(|c| (c.side(), c.save())).collect();
            for b in bincode::serialize(&ad.pending).expect("ai orders serialise").chunks(8)
                .chain(bincode::serialize(&ad.log).expect("decisions serialise").chunks(8))
                .chain(bincode::serialize(&states).expect("ai states serialise").chunks(8)) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
            f.add(ad.lost);
        }
        // Objectives and missions (lot P8.2), only when there are some.
        let pl = self.world.resource::<missions::Plans>();
        if !pl.is_empty() {
            for b in pl.fingerprint_bytes().chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Mines dangerous to their own side (point 3.9, lot M15), only once there are some.
        let mr = self.world.resource::<navalops::MineRisk>();
        if !mr.is_empty() {
            for b in bincode::serialize(mr).expect("mine risk serialises").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Channels through minefields (point 25.3), only once there is one.
        let mc = self.world.resource::<navalops::MineChannels>();
        if !mc.0.is_empty() {
            for b in bincode::serialize(mc).expect("channels serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Custom flight plans (point 7.12), once there is one.
        let fp = self.world.resource::<flightplan::FlightPlans>();
        if !fp.custom.is_empty() {
            for b in bincode::serialize(fp).expect("flight plans serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w) ^ 712 << 48);
            }
        }
        // Depth reflex of the submarines (point 26.14), once there is some.
        let sr = self.world.resource::<subreflex::SubReflex>();
        if !sr.is_empty() {
            for b in bincode::serialize(sr).expect("sub reflex serialises").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w) ^ 26 << 56);
            }
        }
        // Weapon-locating radars (lot M26), once there is one.
        let wl = self.world.resource::<weaponloc::WeaponLocating>();
        if !wl.is_empty() {
            for b in bincode::serialize(wl).expect("weapon locating serialises").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w) ^ 27 << 56);
            }
        }
        // Lot M31d: artillery setting up and shoot and scoot (point 26.22), once there is some.
        let em = self.world.resource::<emplace::Emplacement>();
        if !em.is_empty() {
            for b in bincode::serialize(em).expect("emplacement serialises").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w) ^ 31 << 56);
            }
        }
        // Lot M31d: flight plan timing references and escort jamming (points 26.24, 26.10), once there is some.
        let pe = self.world.resource::<flightplan::PlanExt>();
        if !pe.is_empty() {
            for b in bincode::serialize(pe).expect("plan ext serialises").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w) ^ 32 << 56);
            }
        }
        // What the AI commanders command (point 7.7), once a scope is set.
        let sc = self.world.resource::<ai::AiScopes>();
        if !sc.0.is_empty() {
            for b in bincode::serialize(sc).expect("AI scopes serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w) ^ 28 << 56);
            }
        }
        // Hold of the depth reflex (lot M25), once there is some.
        let sh = self.world.resource::<subreflex::SubHold>();
        if !sh.0.is_empty() {
            for b in bincode::serialize(sh).expect("sub hold serialises").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w) ^ 25 << 56);
            }
        }
        // Air logistics (point 7.4), options and state only, once there is some.
        let al = self.world.resource::<airlog::AirLogistics>();
        if !al.state_empty() {
            for b in al.state_bytes().chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Loadouts ordered by aircraft (lot P18.2b), once there is some.
        let ul = self.world.resource::<airlog::UnitLoadouts>();
        if !ul.is_empty() {
            for b in bincode::serialize(ul).expect("unit loadouts serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w) ^ 41 << 56);
            }
        }
        // Air tactics (point 7.2), only once there is some option or state.
        let at = self.world.resource::<airtactics::AirTactics>();
        if !at.is_empty() {
            for b in bincode::serialize(at).expect("air tactics serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        // Registry 48.15 / 48.17: game rules of the air tactics, only once one is set.
        let ar = self.world.resource::<airtactics::AirRules>();
        if !ar.is_empty() {
            for b in bincode::serialize(ar).expect("air rules serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w) ^ 67 << 56);
            }
        }
        // Strike planning (series 1), only once there is some.
        let sp = self.world.resource::<strikes::StrikePlans>();
        if !sp.is_empty() {
            for b in bincode::serialize(sp).expect("strike plans serialise").chunks(8) {
                let mut w = [0u8; 8];
                w[..b.len()].copy_from_slice(b);
                f.add(u64::from_le_bytes(w));
            }
        }
        for u in &self.world.resource::<OffRoad>().0 { f.add(u64::from(u.0) | 1 << 40); }
        let r = *self.world.resource::<comms::Realism>();
        if r != comms::Realism::default() { f.add(0x5245_414c ^ r.nets as u64); }
        // Doctrine by level (lot P9.5), only when there is some.
        { let d = self.world.resource::<weapons::Doctrine>();
          for (m, l) in &d.missions { f.add(u64::from(*m) | 2 << 40); f.add(*l as u64); }
          for (fo, l) in &d.formations { f.add(u64::from(*fo) | 3 << 40); f.add(*l as u64); }
          for (u, l) in &d.inherited { f.add(u64::from(u.0) | 4 << 40); f.add(*l as u64); } }
        // Rules by domain (lot P9.5), only when there are some.
        { let d = self.world.resource::<weapons::DomainRoe>();
          let arr = |f: &mut Fingerprint, a: &[u8; 4]| f.add(u64::from(u32::from_le_bytes(*a)));
          for (k, a) in &d.sides { f.add(u64::from(*k) | 5 << 40); arr(&mut f, a); }
          for (k, a) in &d.missions { f.add(u64::from(*k) | 6 << 40); arr(&mut f, a); }
          for (k, a) in &d.formations { f.add(u64::from(*k) | 7 << 40); arr(&mut f, a); }
          for (k, a) in &d.units { f.add(u64::from(k.0) | 8 << 40); arr(&mut f, a); }
          for (k, a) in &d.inherited { f.add(u64::from(k.0) | 9 << 40); arr(&mut f, a); } }
        // Emission postures by level (lot P9.5), only when there are some.
        { let d = self.world.resource::<sense::LevelEmcon>();
          for (k, e) in &d.sides { f.add(u64::from(*k) | 10 << 40); f.add(*e as u64); }
          for (k, e) in &d.missions { f.add(u64::from(*k) | 11 << 40); f.add(*e as u64); }
          for (k, e) in &d.formations { f.add(u64::from(*k) | 12 << 40); f.add(*e as u64); } }
        // Attack orders (lot P9.3), only when there are some.
        for (u, c) in &self.world.resource::<weapons::Attacks>().0 { f.add(u64::from(u.0)); f.add(u64::from(*c)); }
        for (mid, line) in &self.world.resource::<strikes::ReleaseLines>().0 {
            f.add(u64::from(*mid) | 15 << 40);
            f.add(line.radius_m.to_bits());
            f.add(line.transit.0);
        }
        // Escort orders (registry 46.16), only when there are some.
        for (u, o) in &self.world.resource::<follow::Follows>().0 {
            f.add(u64::from(u.0) | 14 << 40);
            f.add(match o.target { follow::FollowTarget::Unit(x) => u64::from(x.0), follow::FollowTarget::Contact(c) => u64::from(c) | 1 << 32 });
        }
        // Flight decks (lot 123 ter), only when there are some.
        { let d = self.world.resource::<decks::Decks>();
          if !d.decks.is_empty() { for b in bincode::serialize(d).expect("decks serialise") { f.add(u64::from(b) | 13 << 40); } } }
        // The weather is a fixed input of the run (scenario): its serialised form enters the fingerprint.
        for b in bincode::serialize(self.weather()).expect("weather serialisation cannot fail") { f.add(b as u64); }
        // Shapes of the weather zones (lot P15), only when one is not plain.
        let w = self.weather();
        if w.zones.iter().any(|z| !z.shape.is_plain()) {
            for b in bincode::serialize(&w.shapes()).expect("weather shapes serialise") { f.add(u64::from(b) | 14 << 40); }
        }
        f.value()
    }
}

/// Apply one order to a unit (the platform limits are enforced by the motion system).
/// Aircraft never stop and change altitude through the flight model: `Stop` makes them hold
/// their heading at loiter speed, `SetAltitude` sets the commanded altitude (depth for submarines).
/// Ships and submarines slow down and stop through their model.
/// Point 27.19: time the unit takes to carry out an order once it has it (ticks): the demolition
/// of a bridge.
fn work_ticks(c: &Command) -> u64 {
    match c { Command::DemolishBridge { .. } => (DEMOLITION_S / crate::time::TICK_S).round() as u64, _ => 0 }
}

fn apply(u: &mut Unit, c: Command) {
    let air = matches!(u.motion, Motion::Air(_) | Motion::Sea(_) | Motion::Ground(_));
    match c {
        Command::Goto { lat, lon, speed, .. } => { u.task = Task::Goto { lat, lon, speed: speed.max(0.0) }; u.cmd_spd = speed.max(0.0); u.mission = Mission::None; }
        Command::SetSpeed { speed, .. } => {
            let s = speed.clamp(0.0, u.max_speed);
            u.cmd_spd = s;
            match &mut u.task { Task::Goto { speed: v, .. } | Task::Patrol { speed: v, .. } | Task::Drive { speed: v, .. } => *v = s, Task::Idle if !air => u.spd = s, _ => {} }
        }
        Command::SetHeading { hdg, .. } => { u.task = Task::Idle; u.mission = Mission::None; u.hdg = crate::math::fmod(hdg, crate::math::TAU); }
        Command::SetAltitude { alt, .. } => match u.motion { Motion::Ground(_) => {} _ if air => u.cmd_alt = alt, _ => u.alt = alt },
        Command::Stop { .. } => { u.task = Task::Idle; u.mission = Mission::None; if air { u.cmd_spd = 0.0 } else { u.spd = 0.0 } }
        Command::Patrol { route, speed, alt, .. } => if matches!(u.motion, Motion::Air(_)) {
            u.mission = Mission::Patrol { route, speed, alt };
            // An aircraft on the ground takes the patrol when its turnaround ends.
            if !matches!(u.task, Task::Grounded { .. }) { u.task = Task::Patrol { route, leg: 0, speed }; u.cmd_alt = alt; u.cmd_spd = speed; }
        },
        Command::ReturnToBase { .. } => if matches!(u.motion, Motion::Air(_)) && u.home.is_some() && !matches!(u.task, Task::Grounded { .. }) { u.task = Task::ReturnToBase },
        Command::SetEmission { .. } | Command::SetEmcon { .. } | Command::Fire { .. } | Command::SetJamming { .. } | Command::SetJammer { .. } | Command::SetRoe { .. } | Command::SetSideRoe { .. }
        | Command::BreakBridge { .. } | Command::FormationGoto { .. } | Command::FormationStop { .. } | Command::PopSmoke { .. } | Command::FireAt { .. }
        | Command::SetRadioSilence { .. } | Command::AssignMission { .. } | Command::LeaveMission { .. } | Command::Attack { .. } | Command::CancelAttack { .. } | Command::SetRoads { .. } | Command::DefineMission { .. } | Command::DefineResupply { .. } | Command::CancelMission { .. } | Command::SetLevelRoe { .. } | Command::ClearRoe { .. } | Command::SetDomainRoe { .. } | Command::SetLevelEmcon { .. } | Command::DefineObjective { .. } | Command::RemoveObjective { .. }
        | Command::LayMines { .. } | Command::Replenish { .. } | Command::Dip { .. }
        | Command::SpaceRequest { .. } | Command::SpaceCancel { .. } | Command::SetSpaceRoe { .. } | Command::AsatTarget { .. } | Command::AsatCancel { .. }
        | Command::RequestEscalation { .. } | Command::RequestDeescalation { .. } | Command::GeoDecision { .. }
        | Command::CyberStart { .. } | Command::CyberCancel { .. } | Command::SetCyberPosture { .. } | Command::SetWeaponDoctrine { .. } | Command::SetMissionLinks { .. } | Command::DefineCoordGroup { .. } | Command::Follow { .. }
        | Command::SetStrikePlan { .. } | Command::SetGroupTot { .. } | Command::SetAirTactic { .. } | Command::SetAirLogistics { .. } | Command::SetMissionLoadout { .. } | Command::SetSubReflex { .. } | Command::EditFlightPlan { .. } | Command::DemolishBridge { .. }
        | Command::DelegateUnit { .. } | Command::Delegate { .. } | Command::DeclareChannel { .. } | Command::RetaskMission { .. }
        | Command::SetShootScoot { .. } | Command::SetAmmoEconomy { .. } | Command::SetEscortJam { .. } | Command::SetReleaseLine { .. } | Command::AirRefuel { .. }
        | Command::StayOnGround { .. } | Command::TakeOff { .. } | Command::LaunchUuv { .. } | Command::RecoverUuv { .. } | Command::SetUnitLoadout { .. } | Command::Embark { .. } | Command::Disembark { .. } | Command::Airdrop { .. } | Command::DisembarkAt { .. }
        | Command::DefineRoeZone { .. } | Command::AddRoeZonePoint { .. } | Command::RemoveRoeZone { .. } | Command::SetPosture { .. } | Command::SetMissionArea { .. }
        | Command::SetFireReserve { .. } | Command::CopyMissionShape { .. } | Command::EditObjective { .. } => {} // applied by `exec`
        | Command::SetMissionObjective { .. } | Command::FormGroup { .. } | Command::GroupAdd { .. } | Command::GroupRemove { .. }
        | Command::SetGroupLeader { .. } | Command::SetGroupStyle { .. } | Command::DissolveGroup { .. } => {} // applied by `exec`
        Command::HoldOnGround { until, .. } => if let (Motion::Air(_), Some((la, lo, h))) = (u.motion, u.home) {
            u.task = Task::Grounded { until };
            (u.lat, u.lon, u.alt, u.spd, u.vs) = (la, lo, h, 0.0, 0.0);
        },
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_air_tactics;
#[cfg(test)]
mod tests_m16;
#[cfg(test)]
mod tests_m17;
#[cfg(test)]
mod tests_air_logistics;
#[cfg(test)]
mod tests_unit_loadout;
#[cfg(test)]
mod tests_m18;
#[cfg(test)]
mod tests_m19;
#[cfg(test)]
mod tests_m21;
#[cfg(test)]
mod tests_m22n;
#[cfg(test)]
mod tests_m22a;
#[cfg(test)]
mod tests_m23a;
#[cfg(test)]
mod tests_m23b;
#[cfg(test)]
mod tests_m30a;
#[cfg(test)]
mod tests_m31a;
#[cfg(test)]
mod tests_m31c;
#[cfg(test)]
mod tests_m31d;
#[cfg(test)]
mod tests_m31e;
#[cfg(test)]
mod tests_m31h;
#[cfg(test)]
mod tests_v0a;
#[cfg(test)]
mod tests_v0b_link;
#[cfg(test)]
mod tests_v0b_fiber;
#[cfg(test)]
mod tests_f34;
#[cfg(test)]
mod tests_v0d_events;
#[cfg(test)]
mod tests_v0d_navmis;
#[cfg(test)]
mod tests_v0d;
#[cfg(test)]
mod tests_v0d_ews;
#[cfg(test)]
mod tests_v0d_landmis;
#[cfg(test)]
mod tests_h5;
#[cfg(test)]
mod tests_cover;
#[cfg(test)]
mod tests_p26;
#[cfg(test)]
mod tests_p36;
#[cfg(test)]
mod tests_p36b;
#[cfg(test)]
mod tests_p39c;
