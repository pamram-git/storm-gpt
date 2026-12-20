//! Air logistics of the missions (point 7.4 of the register, task IA2.4 of lot P14): what the
//! squadrons do on their own for the missions of every side (the player's as the AI's), each
//! behaviour switched on or off for a side or a mission (`Command::SetAirLogistics`, scenario
//! table `[[air_logistics]]` and mission keys), every decision written to the decision log (level
//! operational) with its reason.
//!
//! - **Choice of the loadout at rearming** (`LOADOUT`, on by default): an aircraft on the ground at
//!   a base (or a flight deck) with a munition stock, assigned to a mission, takes among the
//!   published configurations of its platform (`PlatformPhysics::loadouts`, lot P10.107, given to
//!   the engine by the scenario: `set_loadout_catalog`) the one that suits the mission, when the
//!   stock holds it and it suits the mission better than what the aircraft carries: air-to-air
//!   rounds for a combat air patrol, a sweep or an escort; rounds against the mission's domains
//!   for a strike (then air-to-air rounds for self-defence); anti-radiation missiles for a
//!   suppression (then rounds against surface and land targets). The player may impose a
//!   configuration by mission and platform (`Command::SetMissionLoadout`). The rounds carried go
//!   back to the stock, the new ones are taken from it; changing the configuration keeps the
//!   aircraft on the ground at least `RECONFIG_S`. Decoys stay as they are.
//! - **Loadout ordered for an aircraft** (lot P18.2b, decision of P of 13/12/2026): the player
//!   orders the configuration an aircraft takes at its rearming (`Command::SetUnitLoadout`, an
//!   index in its platform's catalog: a published configuration or a loadout template of the
//!   shared file, added to the catalog by the application at loading). The order stands until
//!   the player gives it back to the automatic choice; it wins over the choice for the mission.
//!   On the ground at its base (or deck), the aircraft swaps its weapons as above, once per
//!   turnaround; the order is refused, with its reason written to the decision log and kept for
//!   the unit card (`UnitLoadouts::outcomes`), when the base has no munition stock, when its
//!   depots are all out of action, when the configuration is barred to the aircraft's nation, or
//!   when the stock (with the rounds aboard) lacks rounds (each one named with what is missing).
//!   The aircraft then keeps its weapons. The payload is checked when the catalog is built (a
//!   template heavier than the payload is not offered).
//! - **Continuous patrol** (`RELIEF`, off by default, on in the AI doctrines): the aircraft of a
//!   combat air patrol, an airborne early warning or a tanker mission are shared between the
//!   station (half of them, rounded up: `station_size`) and a reserve held on the ground at the end
//!   of its turnaround. An aircraft on station whose fuel will reach its bingo before a reserve
//!   aircraft could be there is relieved: the reserve aircraft takes off in time to arrive
//!   `RELIEF_MARGIN_S` before the other leaves (time to bingo from the fuel flow of the moment,
//!   transit at `missions::AIR_TRANSIT` after `strikes::TAKEOFF_S`). A station short of an
//!   aircraft (lost, gone home) gets a reserve aircraft at once.
//! - **Relief from the base** (`POOL`, off by default, point 26.11): when a continuous patrol has
//!   no reserve aircraft left to relieve an aircraft due to leave, it borrows an aircraft of the
//!   same platform with no mission, on the ground at the same base (within `damage::BASE_RADIUS`
//!   of the relieved aircraft's home), ready at the end of its turnaround or scrambled within
//!   `POOL_READY_S` (aircraft held at the base included): the soonest there, then the lowest
//!   number. The borrowed aircraft joins the mission and takes off in time, as a
//!   reserve aircraft would; the aircraft it relieves leaves the mission once it heads home, so
//!   the mission keeps its size (H: an exchange, not a reinforcement).
//! - **Air-to-air refuelling** (`AAR`, on by default): tankers (platform category `tanker` of the
//!   base, `set_tanker`) fly the racetrack of a tanker mission (`MissionKind::Tanker`). An aircraft
//!   of a mission allowing it, whose fuel comes down to what it needs to go home plus what it needs
//!   to reach a tanker on station, flies to the nearest one instead of going home (within
//!   `AAR_MAX_DIVERT`, arriving with `AAR_RESERVE` of its tanks), joins it within `AAR_CONTACT`,
//!   takes fuel at `AAR_RATE` up to its full tanks (`AAR_POINTS` receivers at a time per tanker,
//!   one on each wing pod, the others wait by it; decision of P of 05/12/2026), then resumes its mission. The tanker gives what it has above `TANKER_KEEP` times
//!   its own bingo fuel. The base has no data on boom and drogue: every receiver is taken as
//!   compatible (H). While it flies to the tanker or refuels, the aircraft does not go home at its
//!   bingo; it does if the tanker is lost, empty or out of reach, or after `AAR_TIMEOUT_S`.
//!   Point 26.11: an aircraft already going home whose fuel falls below `HOME_SHORT` of what it
//!   needs to get there with its reserve (bingo fuel) diverts to the nearest tanker on station of
//!   its side, when its mission allows refuelling (or its side, outside a mission), the tanker
//!   can give `AAR_MIN` and it reaches it with `DIVERT_RESERVE` of its tanks; once full it goes
//!   home again.
//!   Join-up (point 26.20): the receiver flies an intercept course on the point where its
//!   tanker will be when it gets there, the tanker going back and forth on its racetrack
//!   (`missions::racetrack`, turns not modelled, H), at transit speed, then within `AAR_NEAR` at
//!   the tanker's speed plus an overtaking speed proportional to the gap (`AAR_CLOSE_S`, between
//!   30 m/s and `AAR_OVERTAKE`); once in contact it keeps its place by the tanker until it is
//!   `AAR_BREAK` away (it may overshoot while it turns into formation), fuel flowing within
//!   `AAR_CONTACT` only, and holds its wing pod by steering parallel to the tanker, closing the
//!   along-track gap by speed (up to 40 m/s slower than the tanker when ahead of its place);
//!   the tanker holds its heading while a receiver is in contact rather than turn at the end of
//!   its racetrack, up to `TANKER_STRETCH` beyond its zone. (Before: aim at the tanker's
//!   heading two minutes ahead, contact lost beyond 3 km; about 40 min to refuel in the test of
//!   the way home, under 15 min now.)
//! - **Airborne early warning** (`MissionKind::Aew`): an early warning aircraft flies a racetrack
//!   over the zone, radar on, relieved as a patrol when the mission asks for it.
//!
//! Hypotheses (H): `RECONFIG_S`, `RELIEF_MARGIN_S`, `station_size`, `AAR_RATE`, `AAR_CONTACT`,
//! `AAR_BREAK`, `AAR_OVERTAKE`, `AAR_CLOSE_S`, `AAR_NEAR`, `TANKER_STRETCH`, the straight racetrack legs of the join-up,
//! `AAR_MAX_DIVERT`, `AAR_RESERVE`, `POOL_READY_S`, `HOME_SHORT`, `DIVERT_RESERVE`, `AAR_TIMEOUT_S`, `AAR_MIN`, `TANKER_KEEP`, `AAR_FULL`, `AAR_POD_BEARING`, the
//! compatibility of every receiver with every tanker, the scores of the
//! configurations (`score`), the defaults (`DEFAULTS`).

use super::ai::{Decision, Level};
use super::missions::{MissionKind, MissionState, Plans, AIR_TRANSIT};
use super::sense::{LAND, SURFACE};
use super::weapons::{Launcher, SeekerKind, WeaponModel};
use super::{Command, Engine, Motion, Task, Tick, Unit, UnitId};
use crate::time::TICK_S;
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Index of each behaviour in the option arrays.
pub const LOADOUT: usize = 0;
pub const RELIEF: usize = 1;
pub const AAR: usize = 2;
pub const POOL: usize = 3;
pub const OPTIONS: usize = 4;
/// Names of the behaviours (scenario keys, interface).
/// Options kept in the arrays by side and mission (format 42); `POOL` is kept in `AirLogExt`.
pub const SAVED: usize = 3;
pub const NAMES: [&str; OPTIONS] = ["loadout", "relief", "aar", "relief_pool"];
/// Behaviours on when neither the mission nor its side says otherwise (H): the choice of the
/// loadout and the refuelling act only where there are published configurations and stocks, or
/// tankers; the continuous patrol keeps aircraft on the ground, so the player asks for it, and the
/// relief from the base takes aircraft meant for other tasks, so the player asks for it too.
pub const DEFAULTS: [bool; OPTIONS] = [true, false, true, false];

/// Least time on the ground of an aircraft changing its configuration (s, H): unloading and
/// loading the stores, within a turnaround when it lands.
pub const RECONFIG_S: f64 = 20.0 * 60.0;
/// A relief arrives this long before the aircraft it relieves reaches its bingo fuel (s, H).
pub const RELIEF_MARGIN_S: f64 = 5.0 * 60.0;
/// Fuel passed to a receiver (kg/s, H): 1 000 kg a minute, the order of a hose and drogue
/// (about 1 500 L/min) and below the 4 091 L/min of a boom (KC-767A, description of the base).
pub const AAR_RATE: f64 = 1000.0 / 60.0;
/// Receivers a tanker refuels at the same time, each at `AAR_RATE` (decision of P of 05/12/2026:
/// two, one on each wing pod).
pub const AAR_POINTS: usize = 2;
/// Bearing off the tanker's heading of the point each receiver holds, left or right (20°, H).
const AAR_POD_BEARING: f64 = 20.0 * core::f64::consts::PI / 180.0;
/// A receiver within this distance of its tanker is in contact (m, H).
pub const AAR_CONTACT: f64 = 3000.0;
/// A receiver in contact keeps its place by the tanker until it is this far (m, H, point 26.20):
/// it may overshoot while it turns into formation; fuel flows only within `AAR_CONTACT`.
pub const AAR_BREAK: f64 = 15_000.0;
/// Most overtaking speed of a receiver closing on its tanker (m/s, H): proportional to the gap
/// (`AAR_CLOSE_S` seconds to close it), at least 30 m/s until the contact.
pub const AAR_OVERTAKE: f64 = 80.0;
pub const AAR_CLOSE_S: f64 = 250.0;
/// Within this distance of its tanker a receiver closes at the tanker's speed plus its
/// overtaking speed, farther at transit speed (m, H).
pub const AAR_NEAR: f64 = 20_000.0;
/// A tanker with receivers in contact holds its heading rather than turn at the end of its
/// racetrack, up to this distance beyond its zone (m, H, point 26.20).
pub const TANKER_STRETCH: f64 = 40_000.0;
/// Farthest a tanker is sought (m, H).
pub const AAR_MAX_DIVERT: f64 = 400_000.0;
/// Share of its tanks a receiver must still have when it reaches the tanker (H).
pub const AAR_RESERVE: f64 = 0.10;
/// Longest flight to a tanker and refuelling (s, H), then the aircraft goes home.
pub const AAR_TIMEOUT_S: f64 = 45.0 * 60.0;
/// Least fuel a tanker must be able to give to be sought (kg, H).
pub const AAR_MIN: f64 = 1000.0;
/// A tanker keeps this many times its own bingo fuel (H).
pub const TANKER_KEEP: f64 = 1.25;
/// A receiver is full at this share of its tanks (H).
pub const AAR_FULL: f64 = 0.98;
/// An aircraft of the base borrowed for a relief is ready at the latest after this time (s, H): the
/// scramble delay of `missions` (`SCRAMBLE_S`, 10 min since 12/12/2026).
pub const POOL_READY_S: f64 = super::missions::SCRAMBLE_S;
/// An aircraft going home diverts to a tanker when its fuel falls below this share of its bingo
/// fuel (H): it is eating into the 10 % reserve of its tanks.
pub const HOME_SHORT: f64 = 0.95;
/// Share of its tanks an aircraft going home must still have when it reaches the tanker (H):
/// below the planned refuelling's `AAR_RESERVE`, the other choice being to land short.
pub const DIVERT_RESERVE: f64 = 0.05;
/// Mission number of a refuelling on the way home (no mission to resume).
pub const HOME: u32 = u32::MAX;

/// Aircraft on station of a continuous patrol of `n` aircraft (H): half of them, rounded up.
pub fn station_size(n: usize) -> usize { n - n / 2 }

/// A published configuration of a platform, as launchers (decoys left out).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoadoutDef { pub key: String, pub name: String, pub launchers: Vec<Launcher> }

/// Key prefix of a catalog entry made from a loadout template of the shared file (lot P18.2b):
/// ordered by the player only, never chosen by the automatic choice.
pub const TEMPLATE_KEY: &str = "tpl:";

impl LoadoutDef {
    /// Whether the entry comes from a loadout template rather than a published configuration.
    pub fn is_template(&self) -> bool { self.key.starts_with(TEMPLATE_KEY) }
}

/// Outcome of a rearming ordered for an aircraft (lot P18.2b).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum RearmResult {
    /// The aircraft took the configuration.
    Fitted,
    /// Refused: no munition stock at its base or on its deck.
    NoStock,
    /// Refused: the ammunition depots of its base are all out of action.
    DepotOut,
    /// Refused: the configuration is barred to the aircraft's nation.
    Barred,
    /// Refused: rounds missing, by weapon: (weapon model, rounds needed, rounds available in the
    /// stock and aboard).
    Short(Vec<(u32, u32, u32)>),
}

/// What became of an aircraft's order at a turnaround: the configuration, the end of the
/// turnaround it was tried for, when, and the result.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RearmOutcome { pub loadout: u16, pub until: Tick, pub at: Tick, pub result: RearmResult }

/// Loadouts ordered by aircraft and their outcome (lot P18.2b; saved, format 56; in the
/// fingerprint once not empty).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UnitLoadouts {
    /// Configuration ordered for an aircraft: index in its platform's catalog.
    pub orders: BTreeMap<UnitId, u16>,
    /// Last outcome of the order of an aircraft.
    pub outcomes: BTreeMap<UnitId, RearmOutcome>,
}

impl UnitLoadouts {
    pub fn is_empty(&self) -> bool { self.orders.is_empty() && self.outcomes.is_empty() }
}

/// A patrol aircraft relieved (or due to leave with no relief): by whom, for which mission, since when.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Relief { pub by: Option<UnitId>, pub mission: u32, pub since: Tick }

/// An aircraft going to a tanker, or refuelling from it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Refuel { pub tanker: UnitId, pub mission: u32, pub contact: bool, pub since: Tick, pub received: f64 }

/// Options, scenario data and what is going on (saved, format 42; the options and the state
/// enter the fingerprint once not empty, the catalog and the tankers being scenario data).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AirLogistics {
    /// Options by side and by mission: 0 inherited, 1 on, 2 off, by behaviour.
    pub sides: BTreeMap<u8, [u8; SAVED]>,
    pub missions: BTreeMap<u32, [u8; SAVED]>,
    /// Configuration imposed by (mission, platform): index in the platform's catalog.
    pub imposed: BTreeMap<(u32, u32), u16>,
    /// Published configurations by platform, and those barred to a unit (its nation).
    pub catalog: BTreeMap<u32, Vec<LoadoutDef>>,
    pub barred: BTreeMap<UnitId, Vec<u16>>,
    /// Configuration an aircraft carries since it changed it (index in its platform's catalog).
    pub fitted: BTreeMap<UnitId, u16>,
    /// Tankers and their transfer rate (kg/s).
    pub tankers: BTreeMap<UnitId, f64>,
    /// Aircraft held on the ground in reserve of a continuous patrol: mission, end of turnaround.
    pub reserve: BTreeMap<UnitId, (u32, Tick)>,
    /// Patrol aircraft relieved or due to leave without relief.
    pub reliefs: BTreeMap<UnitId, Relief>,
    pub refuel: BTreeMap<UnitId, Refuel>,
    /// Last configuration decision written for an aircraft: mission and end of its time on the ground.
    pub noted: BTreeMap<UnitId, (u32, Tick)>,
    /// Point 26.11: relief from the base (options, borrowed aircraft), saved apart (format 43:
    /// `Snapshot::air_logistics_ext`) so that the format 42 layout above is kept.
    #[serde(skip)]
    pub ext: AirLogExt,
}

/// Point 26.11: options of the relief from the base by side and mission (0 inherited, 1 on, 2 off)
/// and the aircraft borrowed for a relief, with their mission.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AirLogExt {
    pub pool_sides: BTreeMap<u8, u8>,
    pub pool_missions: BTreeMap<u32, u8>,
    pub borrowed: BTreeMap<UnitId, u32>,
}

impl AirLogExt {
    pub fn is_empty(&self) -> bool { self.pool_sides.is_empty() && self.pool_missions.is_empty() && self.borrowed.is_empty() }
}

impl AirLogistics {
    pub fn is_empty(&self) -> bool { self.state_empty() && self.catalog.is_empty() && self.barred.is_empty() && self.tankers.is_empty() }

    /// No option and nothing going on (the part of the fingerprint).
    pub fn state_empty(&self) -> bool {
        self.sides.is_empty() && self.missions.is_empty() && self.imposed.is_empty() && self.fitted.is_empty() && self.reserve.is_empty()
            && self.reliefs.is_empty() && self.refuel.is_empty() && self.noted.is_empty() && self.ext.is_empty()
    }

    /// Bytes of the options and the state, for the fingerprint.
    pub(crate) fn state_bytes(&self) -> Vec<u8> {
        let mut b = bincode::serialize(&(&self.sides, &self.missions, &self.imposed, &self.fitted, &self.reserve, &self.reliefs, &self.refuel, &self.noted)).expect("air logistics serialise");
        // Point 26.11: relief from the base, once there is some (fingerprints unchanged before).
        if !self.ext.is_empty() { b.extend(bincode::serialize(&self.ext).expect("air logistics serialise")); }
        b
    }

    /// Whether behaviour `k` is on for a mission of a side: its own option, else its side's, else the default.
    pub fn enabled(&self, side: u8, mission: u32, k: usize) -> bool {
        let c = self.codes(side, Some(mission));
        let s = self.codes(side, None);
        let pick = |c: u8| match c { 1 => Some(true), 2 => Some(false), _ => None };
        pick(c[k]).or_else(|| pick(s[k])).unwrap_or(DEFAULTS[k])
    }

    /// Own settings of a mission (or of the side with `None`), by behaviour: 0 inherited, 1 on, 2 off.
    pub fn codes(&self, side: u8, mission: Option<u32>) -> [u8; OPTIONS] {
        let (a, p) = match mission {
            Some(m) => (self.missions.get(&m).copied(), self.ext.pool_missions.get(&m).copied()),
            None => (self.sides.get(&side).copied(), self.ext.pool_sides.get(&side).copied()),
        };
        let a = a.unwrap_or_default();
        [a[0], a[1], a[2], p.unwrap_or(0)]
    }

    pub fn refuelling(&self, id: UnitId) -> bool { self.refuel.contains_key(&id) }

    /// Whether a tanker has a receiver in contact (point 26.20).
    pub fn towing(&self, tanker: UnitId) -> bool { self.refuel.values().any(|r| r.contact && r.tanker == tanker) }
}

/// Score of a load (weapon model, rounds) for a mission (H), compared as a tuple; None when the
/// mission does not choose its weapons (patrol at sea, reconnaissance, transport, support).
/// - patrol, sweep, escort: air-to-air rounds, then those reaching 50 km or more;
/// - strike: rounds against the mission's domains, then air-to-air rounds (self-defence);
/// - suppression: anti-radiation rounds, then rounds against surface and land targets, then air-to-air.
pub fn score(kind: &MissionKind, models: &[WeaponModel], load: &[(u32, u32)]) -> Option<(u32, u32, u32)> {
    let reach = |w: u32, d: usize| models.get(w as usize).is_some_and(|m| m.decoy.is_none() && m.range_max[d] > 0.0);
    let sum = |f: &dyn Fn(u32) -> bool| load.iter().filter(|(w, _)| f(*w)).map(|(_, n)| *n).sum::<u32>();
    let air = sum(&|w| reach(w, 0));
    match kind {
        MissionKind::AirPatrol { .. } | MissionKind::Sweep { .. } | MissionKind::Escort { .. } => {
            Some((air, sum(&|w| models.get(w as usize).is_some_and(|m| m.decoy.is_none() && m.range_max[0] >= 50_000.0)), 0))
        }
        MissionKind::Strike { domains, .. } => {
            let hit = |w: u32| [(SURFACE, 1), (LAND, 2)].iter().any(|&(b, d)| domains & b != 0 && reach(w, d));
            Some((sum(&hit), air, 0))
        }
        MissionKind::Sead { .. } => {
            let ground = |w: u32| reach(w, 1) || reach(w, 2);
            let arm = |w: u32| ground(w) && models.get(w as usize).is_some_and(|m| m.seeker.is_some_and(|s| s.kind == SeekerKind::AntiRadiation));
            Some((sum(&arm), sum(&ground), air))
        }
        _ => None,
    }
}

fn msg(key: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut s = format!("@{key}");
    for a in args { s.push('|'); s.push_str(&a.to_string().replace('|', "/")); }
    s
}

fn ticks(s: f64) -> u64 { (s / TICK_S).round() as u64 }

/// Fuel (kg) to fly `d` metres at the cruise of the aircraft's altitude, with 15 % for wind and
/// manoeuvres (as `motion::bingo_fuel`, without its reserve).
fn fuel_for(m: &crate::flight::AirModel, u: &Unit, d: f64) -> f64 {
    let at = m.at(u.alt);
    let v = at.v_cruise().clamp(0.6 * at.v_loiter(), at.v_max().max(0.6 * at.v_loiter())).max(1.0);
    at.flow_thrust(at.drag(v, 1.0, m.mass(u.fuel.max(0.0)))) * d / v * 1.15
}

/// Fuel flow of the moment (kg/s): drag at the present speed.
fn burn(m: &crate::flight::AirModel, u: &Unit) -> f64 {
    let at = m.at(u.alt);
    at.flow_thrust(at.drag(u.spd.max(at.v_loiter()), 1.0, m.mass(u.fuel.max(0.0)))).max(1e-6)
}

/// Missions whose aircraft fly a racetrack that can be kept continuously.
fn standing(kind: &MissionKind) -> bool { matches!(kind, MissionKind::AirPatrol { .. } | MissionKind::Aew { .. } | MissionKind::Tanker { .. } | MissionKind::EwSupport { .. }) }

/// Altitude of a mission, when it has one.
fn mission_alt(kind: &MissionKind) -> Option<f64> {
    match kind {
        MissionKind::AirPatrol { alt, .. } | MissionKind::Sweep { alt, .. } | MissionKind::Strike { alt, .. } | MissionKind::Sead { alt, .. }
        | MissionKind::Aew { alt, .. } | MissionKind::Tanker { alt, .. } | MissionKind::EwSupport { alt, .. } => Some(*alt),
        _ => None,
    }
}

impl Engine {
    /// What an aircraft's tanks hold full: internal tanks, plus the drop tanks it still carries
    /// (they stay under the wing once empty and are filled again, as at the base, motion.rs).
    pub(crate) fn fuel_capacity(&self, id: UnitId, m: &crate::flight::AirModel) -> f64 {
        m.fuel_max + if m.store_mass != 0.0 { self.drop_tank_fuel(id) } else { 0.0 }
    }

    /// Set behaviour `k` on, off or back to inherited (`None`) for a side or one of its missions.
    pub(crate) fn set_air_logistics(&mut self, side: u8, mission: Option<u32>, k: usize, on: Option<bool>) -> bool {
        if k >= OPTIONS { return false; }
        if let Some(id) = mission && self.missions().get(&id).is_none_or(|m| m.side != side) { return false; }
        let code = match on { None => 0, Some(true) => 1, Some(false) => 2 };
        let mut al = self.world.resource_mut::<AirLogistics>();
        if k == POOL {
            fn put<K: Ord>(m: &mut BTreeMap<K, u8>, key: K, c: u8) { if c == 0 { m.remove(&key); } else { m.insert(key, c); } }
            match mission { Some(id) => put(&mut al.ext.pool_missions, id, code), None => put(&mut al.ext.pool_sides, side, code) }
            return true;
        }
        let e = match mission { Some(id) => al.missions.entry(id).or_default(), None => al.sides.entry(side).or_default() };
        e[k] = code;
        if *e == [0; SAVED] { match mission { Some(id) => { al.missions.remove(&id); } None => { al.sides.remove(&side); } } }
        true
    }

    /// Impose (or with `None` leave free) the configuration `loadout` (index in the catalog of the
    /// platform) to the aircraft of `platform` in a mission.
    pub(crate) fn set_mission_loadout(&mut self, id: u32, platform: u32, loadout: Option<u16>) -> bool {
        if self.missions().get(&id).is_none() { return false; }
        let mut al = self.world.resource_mut::<AirLogistics>();
        match loadout {
            Some(i) => {
                if al.catalog.get(&platform).is_none_or(|c| usize::from(i) >= c.len()) { return false; }
                al.imposed.insert((id, platform), i);
            }
            None => { al.imposed.remove(&(id, platform)); }
        }
        true
    }

    /// Published configurations of a platform (scenario data, lot P10.107).
    pub fn set_loadout_catalog(&mut self, platform: u32, defs: Vec<LoadoutDef>) {
        let mut al = self.world.resource_mut::<AirLogistics>();
        if defs.is_empty() { al.catalog.remove(&platform); } else { al.catalog.insert(platform, defs); }
    }

    /// Configurations of its platform's catalog a unit may not take (its nation).
    pub fn bar_loadouts(&mut self, unit: UnitId, list: Vec<u16>) {
        if list.is_empty() { return; }
        let mut al = self.world.resource_mut::<AirLogistics>();
        let b = al.barred.entry(unit).or_default();
        b.extend(list);
        b.sort_unstable();
        b.dedup();
    }

    /// Entries added to the catalog of a platform after its published configurations (lot P18.2b:
    /// the loadout templates of the shared file, keys starting with `TEMPLATE_KEY`).
    pub fn add_loadout_templates(&mut self, platform: u32, defs: Vec<LoadoutDef>) {
        if defs.is_empty() { return; }
        self.world.resource_mut::<AirLogistics>().catalog.entry(platform).or_default().extend(defs);
    }

    /// Lot P18.2b: order (or with `None` take back) the configuration `loadout` (index in the
    /// catalog of its platform) for an aircraft at its rearmings.
    pub(crate) fn set_unit_loadout(&mut self, unit: UnitId, loadout: Option<u16>) -> bool {
        let Some(u) = self.unit(unit).filter(|u| u.alive && matches!(u.motion, Motion::Air(_))) else { return false };
        if let Some(i) = loadout && usize::from(i) >= self.loadout_catalog(u.platform).len() { return false; }
        let mut ul = self.world.resource_mut::<UnitLoadouts>();
        match loadout {
            Some(i) => { ul.orders.insert(unit, i); }
            None => { ul.orders.remove(&unit); ul.outcomes.remove(&unit); }
        }
        true
    }

    /// Lot P18.2b: loadouts ordered by aircraft and their outcome.
    pub fn unit_loadouts(&self) -> &UnitLoadouts { self.world.resource::<UnitLoadouts>() }

    /// The unit is a tanker giving fuel at `rate` kg/s (`AAR_RATE` when 0).
    pub fn set_tanker(&mut self, unit: UnitId, rate: f64) {
        self.world.resource_mut::<AirLogistics>().tankers.insert(unit, if rate > 0.0 { rate } else { AAR_RATE });
    }

    /// Air logistics options, data and state.
    pub fn air_logistics(&self) -> &AirLogistics { self.world.resource::<AirLogistics>() }

    /// Whether behaviour `k` is on for a mission.
    pub fn air_logistics_on(&self, mission: u32, k: usize) -> bool {
        self.missions().get(&mission).is_some_and(|m| self.world.resource::<AirLogistics>().enabled(m.side, mission, k))
    }

    /// Whether a unit is a tanker.
    pub fn is_tanker(&self, unit: UnitId) -> bool { self.world.resource::<AirLogistics>().tankers.contains_key(&unit) }

    /// Fuel a tanker can still give (kg), above `TANKER_KEEP` times its bingo fuel; None when the
    /// unit is not a tanker (read by the interface, point 26.12).
    pub fn tanker_offload(&self, unit: UnitId) -> Option<f64> {
        if !self.is_tanker(unit) { return None; }
        self.unit(unit).map(|k| self.transferable(&k))
    }

    /// Published configurations of a platform (empty when it has none), for the interface.
    pub fn loadout_catalog(&self, platform: u32) -> &[LoadoutDef] {
        self.world.resource::<AirLogistics>().catalog.get(&platform).map_or(&[], Vec::as_slice)
    }

    /// Whether an aircraft carries an early warning radar (`airtactics::AEW_RANGE` or more).
    pub fn is_aew(&self, unit: UnitId) -> bool {
        let models = &self.world.resource::<super::sense::SensorModels>().0;
        self.unit(unit).is_some_and(|u| matches!(u.motion, Motion::Air(_)))
            && self.fits(unit).iter().any(|f| models.get(f.model as usize).is_some_and(|m| m.kind == super::sense::SensorKind::Radar && m.range_max >= super::airtactics::AEW_RANGE))
    }

    fn note_log(&mut self, t: Tick, side: u8, text: String) {
        self.world.resource_mut::<super::ai::AiData>().log.push(Decision { tick: t, side, level: Level::Operational, text });
    }

    fn set_ground_until(&mut self, id: UnitId, until: Tick) {
        if let Some(&e) = self.index.get(&id) && let Some(mut u) = self.world.get_mut::<Unit>(e) && matches!(u.task, Task::Grounded { .. }) {
            u.task = Task::Grounded { until };
        }
    }

    fn mission_name(&self, id: u32) -> String { self.missions().get(&id).map(|m| m.name.clone()).unwrap_or_default() }

    /// Once a second (phase 81, after the missions): configurations, continuous patrols, refuelling.
    pub(crate) fn run_air_logistics(&mut self, t: Tick) {
        if t.0 % 100 != 81 { return; }
        if !self.world.resource::<UnitLoadouts>().orders.is_empty() { self.run_unit_loadouts(t); }
        if self.world.resource::<Plans>().missions.is_empty() && self.world.resource::<AirLogistics>().state_empty() { return; }
        // Active (and waiting) missions with aircraft, in id order.
        let ms: Vec<(u32, u8, MissionKind, MissionState, Vec<UnitId>)> = self.world.resource::<Plans>().missions.values()
            .filter(|m| matches!(m.state, MissionState::Active | MissionState::Waiting) && !m.legs.is_empty())
            .map(|m| (m.id, m.side, m.kind, m.state, m.legs.keys().copied().collect())).collect();
        let have_catalog = !self.world.resource::<AirLogistics>().catalog.is_empty() && !self.world.resource::<super::damage::Airbases>().stocks.is_empty();
        if have_catalog { self.run_loadouts(t, &ms); }
        self.run_reliefs(t, &ms);
        self.run_refuelling(t, &ms);
    }

    // ---- Configurations -------------------------------------------------------------------------

    fn run_loadouts(&mut self, t: Tick, ms: &[(u32, u8, MissionKind, MissionState, Vec<UnitId>)]) {
        let models = self.world.resource::<super::weapons::WeaponModels>().0.clone();
        for (mid, side, kind, _, units) in ms {
            if score(kind, &models, &[]).is_none() { continue; }
            if !self.world.resource::<AirLogistics>().enabled(*side, *mid, LOADOUT) { continue; }
            for &uid in units {
                let Some(u) = self.unit(uid).filter(|u| u.alive && matches!(u.motion, Motion::Air(_))) else { continue };
                let Task::Grounded { until } = u.task else { continue };
                let Some((hl, hn, _)) = u.home else { continue };
                if self.world.resource::<AirLogistics>().noted.get(&uid) == Some(&(*mid, until)) { continue; }
                // Lot P18.2b: the player's order for the aircraft wins over the choice for the mission.
                if self.world.resource::<UnitLoadouts>().orders.contains_key(&uid) { continue; }
                let Some(cat) = self.world.resource::<AirLogistics>().catalog.get(&u.platform).cloned() else { continue };
                // The stock of its base (or deck), with a depot in action when the base has depots.
                let Ok(si) = self.base_stock(&u, (hl, hn)) else { continue };
                let Some(arsenal) = self.world.resource::<super::weapons::Arsenals>().0.get(&uid).cloned() else { continue };
                let decoy = |w: u32| models.get(w as usize).is_some_and(|m| m.decoy.is_some());
                let current: Vec<(u32, u32)> = arsenal.launchers.iter().filter(|l| !decoy(l.weapon)).map(|l| (l.weapon, l.capacity)).collect();
                let aboard: BTreeMap<u32, u32> = arsenal.launchers.iter().filter(|l| !decoy(l.weapon)).fold(BTreeMap::new(), |mut m, l| { *m.entry(l.weapon).or_insert(0) += l.ready + l.reserve; m });
                let stock = self.world.resource::<super::damage::Airbases>().stocks[si].items.clone();
                let al = self.world.resource::<AirLogistics>();
                let barred = al.barred.get(&uid).cloned().unwrap_or_default();
                let fitted = al.fitted.get(&uid).copied();
                let imposed = al.imposed.get(&(*mid, u.platform)).copied();
                let load = |d: &LoadoutDef| d.launchers.iter().map(|l| (l.weapon, l.capacity)).collect::<Vec<_>>();
                let eligible = |d: &LoadoutDef| {
                    let mut need: BTreeMap<u32, u32> = BTreeMap::new();
                    for l in &d.launchers { *need.entry(l.weapon).or_insert(0) += l.capacity; }
                    need.iter().all(|(w, n)| stock.get(w).copied().unwrap_or(0) + aboard.get(w).copied().unwrap_or(0) >= *n)
                };
                let cur = score(kind, &models, &current).expect("checked");
                let (choice, reason) = match imposed {
                    Some(i) if fitted == Some(i) => (None, ""),
                    // A configuration barred to the aircraft's nation is refused even when imposed.
                    Some(i) if barred.contains(&i) && cat.get(usize::from(i)).is_some() => (None, "imposed_barred"),
                    Some(i) => match cat.get(usize::from(i)) {
                        Some(d) if eligible(d) => (Some(i), "~air.why_loadout.imposed"),
                        Some(_) => (None, "imposed_short"),
                        None => (None, ""),
                    },
                    None => {
                        let best = cat.iter().enumerate().filter(|(i, d)| !d.is_template() && !barred.contains(&(*i as u16)) && eligible(d))
                            .map(|(i, d)| (score(kind, &models, &load(d)).expect("checked"), i)).max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
                        match best {
                            Some((s, i)) if s > cur && fitted != Some(i as u16) => (Some(i as u16), "~air.why_loadout.better"),
                            _ => (None, ""),
                        }
                    }
                };
                let mname = self.mission_name(*mid);
                if reason == "imposed_short" || reason == "imposed_barred" {
                    let name = cat[usize::from(imposed.expect("imposed"))].name.clone();
                    self.world.resource_mut::<AirLogistics>().noted.insert(uid, (*mid, until));
                    let key = if reason == "imposed_barred" { "air.loadout_barred" } else { "air.loadout_short" };
                    self.note_log(t, *side, msg(key, &[&uid.0, &name, &mname]));
                    continue;
                }
                let Some(i) = choice else { continue };
                let def = cat[usize::from(i)].clone();
                let new_until = self.swap_loadout(t, uid, si, &def, i, until, &aboard);
                self.world.resource_mut::<AirLogistics>().noted.insert(uid, (*mid, new_until));
                let new = score(kind, &models, &load(&def)).expect("checked");
                self.note_log(t, *side, msg("air.loadout", &[&uid.0, &def.name, &mname, &reason, &new.0, &cur.0]));
            }
        }
    }

    /// The munition stock of the base (or deck) at `home` for aircraft `u`: its index, or why there
    /// is none to rearm from (no stock, or every depot of the base out of action).
    fn base_stock(&self, u: &Unit, home: (f64, f64)) -> Result<usize, RearmResult> {
        let (hl, hn) = home;
        let near = |a: (f64, f64)| super::motion::distance(a.0, a.1, hl, hn) <= super::damage::BASE_RADIUS;
        let si = self.world.resource::<super::damage::Airbases>().stocks.iter().position(|s| near((s.lat, s.lon))).ok_or(RearmResult::NoStock)?;
        let st = self.world.resource::<super::damage::Structures>();
        let depots: Vec<Unit> = self.units().into_iter().filter(|d| d.side == u.side && st.rules.get(&d.id).is_some_and(|r| r.function == super::damage::Function::Depot) && near((d.lat, d.lon))).collect();
        if !depots.is_empty() && !depots.iter().any(|d| d.alive && !st.out.contains_key(&d.id)) { return Err(RearmResult::DepotOut); }
        Ok(si)
    }

    /// Swap the configuration of an aircraft on the ground: what it carries (`aboard`, decoys
    /// apart) goes back to stock `si`, configuration `def` (index `i`) comes out of it; the
    /// aircraft stays on the ground at least `RECONFIG_S`. Returns the new end of its turnaround.
    #[allow(clippy::too_many_arguments)]
    fn swap_loadout(&mut self, t: Tick, uid: UnitId, si: usize, def: &LoadoutDef, i: u16, until: Tick, aboard: &BTreeMap<u32, u32>) -> Tick {
        let models = &self.world.resource::<super::weapons::WeaponModels>().0;
        let decoys: Vec<u32> = (0..models.len() as u32).filter(|w| models[*w as usize].decoy.is_some()).collect();
        let needs_channel = def.launchers.iter().any(|l| models.get(l.weapon as usize).is_some_and(|m| m.needs_channel));
        // Swap: what is aboard goes back to the stock, the configuration comes out of it.
        {
            let mut ab = self.world.resource_mut::<super::damage::Airbases>();
            let items = &mut ab.stocks[si].items;
            for (w, n) in aboard { if *n > 0 { *items.entry(*w).or_insert(0) += n; } }
            for l in &def.launchers { if let Some(x) = items.get_mut(&l.weapon) { *x = x.saturating_sub(l.capacity); } }
        }
        {
            let mut ars = self.world.resource_mut::<super::weapons::Arsenals>();
            let a = ars.0.get_mut(&uid).expect("checked");
            a.launchers.retain(|l| decoys.contains(&l.weapon));
            a.launchers.extend(def.launchers.iter().cloned());
            if needs_channel && a.channels == 0 { a.channels = 2; }
        }
        let new_until = if until == super::decks::AWAITING { until } else { until.max(Tick(t.0 + ticks(RECONFIG_S))) };
        self.set_ground_until(uid, new_until);
        let mut al = self.world.resource_mut::<AirLogistics>();
        al.fitted.insert(uid, i);
        if let Some(r) = al.reserve.get_mut(&uid) && new_until != super::decks::AWAITING { r.1 = new_until; }
        new_until
    }

    // ---- Loadout ordered for an aircraft (lot P18.2b) ---------------------------------------------

    fn run_unit_loadouts(&mut self, t: Tick) {
        let orders: Vec<(UnitId, u16)> = self.world.resource::<UnitLoadouts>().orders.iter().map(|(u, i)| (*u, *i)).collect();
        for (uid, i) in orders {
            let Some(u) = self.unit(uid) else { continue };
            if !u.alive { self.world.resource_mut::<UnitLoadouts>().orders.remove(&uid); continue; }
            let Task::Grounded { until } = u.task else { continue };
            let Some((hl, hn, _)) = u.home else { continue };
            if self.world.resource::<UnitLoadouts>().outcomes.get(&uid).is_some_and(|o| o.loadout == i && o.until == until) { continue; }
            let Some(def) = self.loadout_catalog(u.platform).get(usize::from(i)).cloned() else { continue };
            let al = self.world.resource::<AirLogistics>();
            // Already carried: the ordinary rearming tops it up from the stock.
            if al.fitted.get(&uid) == Some(&i) { continue; }
            let barred = al.barred.get(&uid).is_some_and(|b| b.contains(&i));
            let Some(arsenal) = self.world.resource::<super::weapons::Arsenals>().0.get(&uid).cloned() else { continue };
            let result = if barred { Err(RearmResult::Barred) } else {
                self.base_stock(&u, (hl, hn)).and_then(|si| {
                    let models = &self.world.resource::<super::weapons::WeaponModels>().0;
                    let decoy = |w: u32| models.get(w as usize).is_some_and(|m| m.decoy.is_some());
                    let aboard: BTreeMap<u32, u32> = arsenal.launchers.iter().filter(|l| !decoy(l.weapon)).fold(BTreeMap::new(), |mut m, l| { *m.entry(l.weapon).or_insert(0) += l.ready + l.reserve; m });
                    let stock = &self.world.resource::<super::damage::Airbases>().stocks[si].items;
                    let mut need: BTreeMap<u32, u32> = BTreeMap::new();
                    for l in &def.launchers { *need.entry(l.weapon).or_insert(0) += l.capacity; }
                    let short: Vec<(u32, u32, u32)> = need.iter().filter_map(|(w, n)| {
                        let have = stock.get(w).copied().unwrap_or(0) + aboard.get(w).copied().unwrap_or(0);
                        (have < *n).then_some((*w, *n, have))
                    }).collect();
                    if short.is_empty() { Ok((si, aboard)) } else { Err(RearmResult::Short(short)) }
                })
            };
            let side = u.side;
            let outcome = match result {
                Ok((si, aboard)) => {
                    let new_until = self.swap_loadout(t, uid, si, &def, i, until, &aboard);
                    self.note_log(t, side, msg("air.rearm_fitted", &[&uid.0, &def.name]));
                    RearmOutcome { loadout: i, until: new_until, at: t, result: RearmResult::Fitted }
                }
                Err(r) => {
                    let text = match &r {
                        RearmResult::NoStock => msg("air.rearm_no_stock", &[&uid.0, &def.name]),
                        RearmResult::DepotOut => msg("air.rearm_depot", &[&uid.0, &def.name]),
                        RearmResult::Barred => msg("air.rearm_barred", &[&uid.0, &def.name]),
                        RearmResult::Short(list) => {
                            let models = &self.world.resource::<super::weapons::WeaponModels>().0;
                            let what: Vec<String> = list.iter().map(|(w, n, h)| format!("{n} × {} ({h})", models.get(*w as usize).map_or("?", |m| m.name.as_str()))).collect();
                            msg("air.rearm_short", &[&uid.0, &def.name, &what.join(", ")])
                        }
                        RearmResult::Fitted => unreachable!("an error"),
                    };
                    self.note_log(t, side, text);
                    RearmOutcome { loadout: i, until, at: t, result: r }
                }
            };
            self.world.resource_mut::<UnitLoadouts>().outcomes.insert(uid, outcome);
        }
    }

    // ---- Continuous patrols ---------------------------------------------------------------------

    fn run_reliefs(&mut self, t: Tick, ms: &[(u32, u8, MissionKind, MissionState, Vec<UnitId>)]) {
        // Forget reliefs and reserves that no longer hold.
        {
            let plans = self.world.resource::<Plans>();
            let assigned: BTreeMap<UnitId, u32> = plans.assigned.clone();
            let active = |m: u32| plans.missions.get(&m).is_some_and(|x| x.state == MissionState::Active);
            let gone_reserve: Vec<UnitId> = self.world.resource::<AirLogistics>().reserve.iter().filter(|(u, (m, _))| assigned.get(u) != Some(m) || !active(*m)).map(|(u, _)| *u).collect();
            let gone_relief: Vec<UnitId> = self.world.resource::<AirLogistics>().reliefs.iter().filter(|(u, r)| {
                assigned.get(u) != Some(&r.mission) || self.unit(**u).is_none_or(|x| !x.alive || matches!(x.task, Task::ReturnToBase | Task::Grounded { .. }))
            }).map(|(u, _)| *u).collect();
            let mut swaps: Vec<(UnitId, UnitId, u32)> = Vec::new();
            {
                let mut al = self.world.resource_mut::<AirLogistics>();
                for u in gone_reserve { al.reserve.remove(&u); }
                for u in gone_relief {
                    let Some(r) = al.reliefs.remove(&u) else { continue };
                    // Point 26.11: relieved by a borrowed aircraft, it leaves the mission.
                    if let Some(b) = r.by && al.ext.borrowed.get(&b) == Some(&r.mission) {
                        al.ext.borrowed.remove(&b);
                        swaps.push((u, b, r.mission));
                    }
                }
            }
            for (u, b, mid) in swaps {
                if self.mission_of(u) != Some(mid) { continue; }
                self.assign(u, None);
                let side = self.unit(u).map_or(0, |x| x.side);
                let mname = self.mission_name(mid);
                self.note_log(t, side, msg("air.relief_swap", &[&u.0, &mname, &b.0]));
            }
            // Borrowed aircraft no longer in their mission are forgotten.
            let stale: Vec<UnitId> = self.world.resource::<AirLogistics>().ext.borrowed.iter().filter(|(b, m)| self.mission_of(**b) != Some(**m)).map(|(b, _)| *b).collect();
            for b in stale { self.world.resource_mut::<AirLogistics>().ext.borrowed.remove(&b); }
        }
        let air = AIR_TRANSIT;
        for (mid, side, kind, state, units) in ms {
            if *state != MissionState::Active || !standing(kind) { continue; }
            let on = self.world.resource::<AirLogistics>().enabled(*side, *mid, RELIEF);
            let pool_on = on && self.world.resource::<AirLogistics>().enabled(*side, *mid, POOL);
            let reserves: Vec<(UnitId, Tick)> = self.world.resource::<AirLogistics>().reserve.iter().filter(|(_, (m, _))| m == mid).map(|(u, (_, r))| (*u, *r)).collect();
            let aircraft: Vec<Unit> = units.iter().filter_map(|u| self.unit(*u)).filter(|u| u.alive && matches!(u.motion, Motion::Air(_)) && u.home.is_some()).collect();
            if !on || (aircraft.len() < 2 && !pool_on) {
                // Option off (or one aircraft left, none to borrow): the reserve takes off when ready.
                for (u, r) in reserves {
                    self.world.resource_mut::<AirLogistics>().reserve.remove(&u);
                    self.set_ground_until(u, r.max(t));
                }
                continue;
            }
            let zone = kind.zone().expect("standing missions have a zone");
            // A borrowed aircraft relieves another one: the mission keeps its size (point 26.11).
            let borrowed = self.world.resource::<AirLogistics>().ext.borrowed.values().filter(|m| *m == mid).count();
            let station = station_size(aircraft.len().saturating_sub(borrowed).max(1));
            let released: Vec<UnitId> = self.world.resource::<AirLogistics>().reliefs.values().filter(|r| r.mission == *mid).filter_map(|r| r.by).collect();
            let committed = |u: &Unit| (!matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase)) || released.contains(&u.id);
            let mut on_duty = aircraft.iter().filter(|u| committed(u)).count();
            let held: Vec<UnitId> = reserves.iter().map(|r| r.0).collect();
            // Aircraft ending their turnaround while the station is full go into the reserve.
            let mname = self.mission_name(*mid);
            for u in aircraft.iter().filter(|u| !held.contains(&u.id) && !committed(u)) {
                let Task::Grounded { until } = u.task else { continue };
                if until == super::decks::AWAITING || until.0 > t.0 + 100 { continue; }
                if on_duty >= station {
                    self.world.resource_mut::<AirLogistics>().reserve.insert(u.id, (*mid, until.max(t)));
                    self.set_ground_until(u.id, super::decks::AWAITING);
                    self.note_log(t, *side, msg("air.relief_reserve", &[&u.id.0, &mname, &on_duty, &station]));
                } else { on_duty += 1; }
            }
            // Transit time of a reserve aircraft to the zone's edge (s), from now.
            let transit = |e: &Engine, r: UnitId, ready: Tick| -> f64 {
                let Some(x) = e.unit(r) else { return f64::INFINITY };
                let (hl, hn, _) = x.home.expect("aircraft with a home");
                let d = (zone.dist(hl, hn) - zone.radius).max(0.0);
                ready.0.saturating_sub(t.0) as f64 * TICK_S + super::strikes::TAKEOFF_S + d / air.min(x.max_speed).max(1.0)
            };
            let mut pool: Vec<(UnitId, Tick)> = self.world.resource::<AirLogistics>().reserve.iter().filter(|(_, (m, _))| m == mid).map(|(u, (_, r))| (*u, *r)).collect();
            pool.sort_by(|a, b| transit(self, a.0, a.1).total_cmp(&transit(self, b.0, b.1)).then(a.0.cmp(&b.0)));
            // A station short of aircraft gets one at once.
            while on_duty < station && !pool.is_empty() {
                let (r, ready) = pool.remove(0);
                self.world.resource_mut::<AirLogistics>().reserve.remove(&r);
                self.set_ground_until(r, ready.max(t));
                on_duty += 1;
                self.note_log(t, *side, msg("air.relief_short", &[&r.0, &mname, &(on_duty - 1), &station]));
            }
            // Aircraft on station whose bingo comes before a relief could arrive.
            let models = self.world.resource::<super::AirModels>().0.clone();
            for u in aircraft.iter().filter(|u| !matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase)) {
                if self.world.resource::<AirLogistics>().reliefs.contains_key(&u.id) { continue; }
                if self.world.resource::<AirLogistics>().refuel.contains_key(&u.id) { continue; }
                let on_station = self.world.resource::<Plans>().missions.get(mid).and_then(|m| m.legs.get(&u.id)).is_some_and(|l| l.stage == 1);
                if !on_station { continue; }
                let Motion::Air(i) = u.motion else { continue };
                let Some(m) = models.get(i as usize) else { continue };
                let to_bingo = ((u.fuel - 1.05 * super::motion::bingo_fuel(m, u)) / burn(m, u)).max(0.0);
                // Point 26.11: no reserve aircraft left, an aircraft of the base may be borrowed.
                if pool.is_empty() && pool_on && let Some((b, ready)) = self.pool_candidate(t, u, *mid) {
                    let need = transit(self, b, ready);
                    if to_bingo > need + RELIEF_MARGIN_S { continue; }
                    if self.assign(b, Some(*mid)) {
                        self.set_ground_until(b, ready.max(t));
                        {
                            let mut al = self.world.resource_mut::<AirLogistics>();
                            al.ext.borrowed.insert(b, *mid);
                            al.reliefs.insert(u.id, Relief { by: Some(b), mission: *mid, since: t });
                        }
                        self.note_log(t, *side, msg("air.relief_pool", &[&b.0, &u.id.0, &mname, &format!("{:.0}", to_bingo / 60.0), &format!("{:.0}", need / 60.0)]));
                        continue;
                    }
                }
                let Some(&(r, ready)) = pool.first() else {
                    // No relief available: written once, when the aircraft is due to leave.
                    if to_bingo <= RELIEF_MARGIN_S {
                        self.world.resource_mut::<AirLogistics>().reliefs.insert(u.id, Relief { by: None, mission: *mid, since: t });
                        self.note_log(t, *side, msg("air.relief_none", &[&u.id.0, &mname]));
                    }
                    continue;
                };
                let need = transit(self, r, ready);
                if to_bingo > need + RELIEF_MARGIN_S { continue; }
                pool.remove(0);
                {
                    let mut al = self.world.resource_mut::<AirLogistics>();
                    al.reserve.remove(&r);
                    al.reliefs.insert(u.id, Relief { by: Some(r), mission: *mid, since: t });
                }
                self.set_ground_until(r, ready.max(t));
                self.note_log(t, *side, msg("air.relief", &[&r.0, &u.id.0, &mname, &format!("{:.0}", to_bingo / 60.0), &format!("{:.0}", need / 60.0)]));
            }
        }
    }

    /// Point 26.11: an aircraft of the base of `u` that may relieve it: same side and platform, no
    /// mission, on the ground at the same base, not in a reserve; ready at the end of its
    /// turnaround, or scrambled within `POOL_READY_S` (held aircraft included); the soonest ready,
    /// then the lowest number. Returns it and when it is ready.
    fn pool_candidate(&self, t: Tick, u: &Unit, mid: u32) -> Option<(UnitId, Tick)> {
        let (hl, hn, _) = u.home?;
        let al = self.world.resource::<AirLogistics>();
        let assigned = &self.world.resource::<Plans>().assigned;
        self.units().into_iter()
            .filter(|c| c.alive && c.id != u.id && c.side == u.side && c.platform == u.platform && matches!(c.motion, Motion::Air(_)))
            .filter(|c| !assigned.contains_key(&c.id) && !al.reserve.contains_key(&c.id) && al.ext.borrowed.get(&c.id).is_none_or(|m| *m != mid))
            .filter(|c| c.home.is_some_and(|(la, lo, _)| super::motion::distance(la, lo, hl, hn) <= super::damage::BASE_RADIUS))
            .filter_map(|c| match c.task {
                Task::Grounded { until } => Some((c.id, until.min(Tick(t.0 + ticks(POOL_READY_S))).max(t))),
                _ => None,
            })
            .min_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)))
    }

    // ---- Air-to-air refuelling ------------------------------------------------------------------

    /// Fuel a tanker can still give (kg).
    fn transferable(&self, k: &Unit) -> f64 {
        let Motion::Air(i) = k.motion else { return 0.0 };
        let Some(m) = self.world.resource::<super::AirModels>().0.get(i as usize) else { return 0.0 };
        (k.fuel - TANKER_KEEP * super::motion::bingo_fuel(m, k)).max(0.0)
    }

    fn run_refuelling(&mut self, t: Tick, ms: &[(u32, u8, MissionKind, MissionState, Vec<UnitId>)]) {
        if self.world.resource::<AirLogistics>().tankers.is_empty() { return; }
        // Tankers on station: in an active tanker mission, on its racetrack.
        let mut on_station: Vec<Unit> = Vec::new();
        for (mid, _, kind, state, units) in ms {
            if *state != MissionState::Active || !matches!(kind, MissionKind::Tanker { .. }) { continue; }
            for uid in units {
                let st = self.world.resource::<Plans>().missions.get(mid).and_then(|m| m.legs.get(uid)).map(|l| l.stage);
                if st != Some(1) || !self.is_tanker(*uid) { continue; }
                if let Some(k) = self.unit(*uid).filter(|k| k.alive && !matches!(k.task, Task::Grounded { .. } | Task::ReturnToBase)) { on_station.push(k); }
            }
        }
        let models = self.world.resource::<super::AirModels>().0.clone();
        // 1. Aircraft that should refuel rather than go home.
        if !on_station.is_empty() {
            for (mid, side, kind, state, units) in ms {
                if *state != MissionState::Active || matches!(kind, MissionKind::Tanker { .. }) { continue; }
                if !self.world.resource::<AirLogistics>().enabled(*side, *mid, AAR) { continue; }
                for uid in units {
                    if self.is_tanker(*uid) || self.world.resource::<AirLogistics>().refuel.contains_key(uid) { continue; }
                    let Some(u) = self.unit(*uid).filter(|u| u.alive && u.home.is_some() && !matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase)) else { continue };
                    let Motion::Air(i) = u.motion else { continue };
                    let Some(m) = models.get(i as usize) else { continue };
                    let bingo = super::motion::bingo_fuel(m, &u);
                    let best = on_station.iter().filter(|k| k.side == u.side).map(|k| (super::motion::distance(u.lat, u.lon, k.lat, k.lon), k))
                        .filter(|(d, k)| *d <= AAR_MAX_DIVERT && self.transferable(k) >= AAR_MIN)
                        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.id.cmp(&b.1.id)));
                    let Some((d, k)) = best else { continue };
                    let to_k = fuel_for(m, &u, d);
                    if u.fuel > 1.05 * bingo + to_k { continue; }
                    if u.fuel - to_k < AAR_RESERVE * m.fuel_max { continue; }
                    let kid = k.id;
                    self.world.resource_mut::<AirLogistics>().refuel.insert(*uid, Refuel { tanker: kid, mission: *mid, contact: false, since: t, received: 0.0 });
                    self.exec(t, Command::Goto { unit: *uid, lat: k.lat, lon: k.lon, speed: AIR_TRANSIT.min(u.max_speed) });
                    self.exec(t, Command::SetAltitude { unit: *uid, alt: k.alt });
                    let mname = self.mission_name(*mid);
                    self.note_log(t, *side, msg("air.aar_go", &[&uid.0, &kid.0, &mname, &format!("{:.0}", d / 1000.0), &format!("{:.0}", u.fuel), &format!("{:.0}", bingo)]));
                }
            }
        }
        // 1 bis (point 26.11). Aircraft going home short of fuel divert to a tanker.
        if !on_station.is_empty() {
            let home: Vec<Unit> = self.units().into_iter().filter(|u| u.alive && u.task == Task::ReturnToBase && u.home.is_some() && matches!(u.motion, Motion::Air(_))).collect();
            for u in home {
                if self.is_tanker(u.id) || self.world.resource::<AirLogistics>().refuel.contains_key(&u.id) { continue; }
                let mission = self.mission_of(u.id);
                if !self.world.resource::<AirLogistics>().enabled(u.side, mission.unwrap_or(HOME), AAR) { continue; }
                let Motion::Air(i) = u.motion else { continue };
                let Some(m) = models.get(i as usize) else { continue };
                let bingo = super::motion::bingo_fuel(m, &u);
                if u.fuel >= HOME_SHORT * bingo { continue; }
                let best = on_station.iter().filter(|k| k.side == u.side).map(|k| (super::motion::distance(u.lat, u.lon, k.lat, k.lon), k))
                    .filter(|(d, k)| *d <= AAR_MAX_DIVERT && self.transferable(k) >= AAR_MIN)
                    .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.id.cmp(&b.1.id)));
                let Some((d, k)) = best else { continue };
                if u.fuel - fuel_for(m, &u, d) < DIVERT_RESERVE * m.fuel_max { continue; }
                let kid = k.id;
                let (kla, klo, kalt) = (k.lat, k.lon, k.alt);
                self.world.resource_mut::<AirLogistics>().refuel.insert(u.id, Refuel { tanker: kid, mission: HOME, contact: false, since: t, received: 0.0 });
                self.exec(t, Command::Goto { unit: u.id, lat: kla, lon: klo, speed: AIR_TRANSIT.min(u.max_speed) });
                self.exec(t, Command::SetAltitude { unit: u.id, alt: kalt });
                self.note_log(t, u.side, msg("air.aar_home", &[&u.id.0, &kid.0, &format!("{:.0}", d / 1000.0), &format!("{:.0}", u.fuel), &format!("{:.0}", bingo)]));
            }
        }
        // 2. Aircraft on their way or in contact.
        let list: Vec<(UnitId, Refuel)> = self.world.resource::<AirLogistics>().refuel.iter().map(|(u, r)| (*u, *r)).collect();
        // Receivers in contact with each tanker, in the order of their identifiers.
        let mut busy: BTreeMap<UnitId, Vec<UnitId>> = BTreeMap::new();
        for (u, r) in list.iter().filter(|(_, r)| r.contact) { busy.entry(r.tanker).or_default().push(*u); }
        for (uid, mut r) in list {
            let u = self.unit(uid);
            let k = self.unit(r.tanker);
            let in_mission = r.mission == HOME || self.mission_of(uid) == Some(r.mission);
            let side = u.map_or(0, |u| u.side);
            let why = match (u, k) {
                (None, _) => Some(""),
                (Some(u), _) if !u.alive || matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase) => Some(""),
                _ if !in_mission => Some("~air.why_aar.left"),
                (_, None) => Some("~air.why_aar.tanker_lost"),
                (_, Some(k)) if !k.alive || matches!(k.task, Task::Grounded { .. } | Task::ReturnToBase) => Some("~air.why_aar.tanker_lost"),
                (_, Some(k)) if self.transferable(&k) <= 0.0 => Some("~air.why_aar.tanker_dry"),
                _ if t.0.saturating_sub(r.since.0) >= ticks(AAR_TIMEOUT_S) => Some("~air.why_aar.timeout"),
                _ => None,
            };
            if let Some(why) = why {
                self.world.resource_mut::<AirLogistics>().refuel.remove(&uid);
                if let Some(v) = busy.get_mut(&r.tanker) { v.retain(|x| *x != uid); }
                if !why.is_empty() && let Some(u) = u.filter(|u| u.alive) {
                    let Motion::Air(i) = u.motion else { continue };
                    let low = models.get(i as usize).is_none_or(|m| u.fuel <= 1.05 * super::motion::bingo_fuel(m, &u));
                    if low || !in_mission || r.mission == HOME { self.exec(t, Command::ReturnToBase { unit: uid }); } else { self.resume(t, uid, r.mission); }
                    self.note_log(t, side, msg("air.aar_abort", &[&uid.0, &r.tanker.0, &why, &format!("{:.0}", r.received)]));
                }
                continue;
            }
            let (u, k) = (u.expect("checked"), k.expect("checked"));
            let d = super::motion::distance(u.lat, u.lon, k.lat, k.lon);
            let free = busy.get(&r.tanker).is_none_or(|v| v.contains(&uid) || v.len() < AAR_POINTS);
            if (d <= AAR_CONTACT || (r.contact && d <= AAR_BREAK)) && free {
                if !r.contact { r.contact = true; busy.entry(r.tanker).or_default().push(uid); }
                let Motion::Air(i) = u.motion else { continue };
                let Some(m) = models.get(i as usize) else { continue };
                let rate = self.world.resource::<AirLogistics>().tankers.get(&r.tanker).copied().unwrap_or(AAR_RATE);
                // Fuel flows within `AAR_CONTACT` only (point 26.20).
                // Drop tanks still carried are filled too (P, 20/12/2026: an F-16 left the tanker at 60 %).
                let cap = self.fuel_capacity(uid, m);
                let kg = if d <= AAR_CONTACT { (rate * 100.0 * TICK_S).min((cap - u.fuel).max(0.0)).min(self.transferable(&k)) } else { 0.0 };
                if let Some(&e) = self.index.get(&uid) && let Some(mut x) = self.world.get_mut::<Unit>(e) { x.fuel += kg; }
                if let Some(&e) = self.index.get(&r.tanker) && let Some(mut x) = self.world.get_mut::<Unit>(e) { x.fuel -= kg; }
                r.received += kg;
                if u.fuel + kg >= AAR_FULL * cap || self.transferable(&k) - kg <= 0.0 {
                    self.world.resource_mut::<AirLogistics>().refuel.remove(&uid);
                    if let Some(v) = busy.get_mut(&r.tanker) { v.retain(|x| *x != uid); }
                    if r.mission == HOME { self.exec(t, Command::ReturnToBase { unit: uid }); } else { self.resume(t, uid, r.mission); }
                    self.note_log(t, side, msg(if r.mission == HOME { "air.aar_done_home" } else { "air.aar_done" }, &[&uid.0, &r.tanker.0, &format!("{:.0}", r.received), &format!("{:.0}", u.fuel + kg)]));
                    continue;
                }
                // In formation with the tanker, on its wing pod: a point just ahead of it, left
                // for the first receiver in contact, right for the second, at its speed.
                let slot = busy.get(&r.tanker).and_then(|v| v.iter().position(|x| *x == uid)).unwrap_or(0);
                let side_off = if slot == 0 { -AAR_POD_BEARING } else { AAR_POD_BEARING };
                // Point 26.20: the pod point a few seconds ahead, closing the gap by speed.
                let (pl, pn) = self.tanker_ahead(&k, 5.0);
                let (la, lo) = super::motion::destination(pl, pn, k.hdg + side_off, 500.0);
                // Steer on a point 2 km ahead of the pod point, parallel to the tanker, and close
                // the along-track gap by speed (slower than the tanker when ahead of the pod).
                let (gap, brg) = super::motion::distance_bearing(u.lat, u.lon, la, lo);
                let along = gap * crate::math::cos(brg - k.hdg);
                let (ga, gn) = if gap > AAR_CONTACT { (la, lo) } else { super::motion::destination(la, lo, k.hdg, 2000.0) };
                let spd = (k.spd + (along / 8.0).clamp(-40.0, AAR_OVERTAKE)).min(u.max_speed).max(1.0);
                self.exec(t, Command::Goto { unit: uid, lat: ga, lon: gn, speed: spd });
            } else {
                if r.contact { r.contact = false; if let Some(v) = busy.get_mut(&r.tanker) { v.retain(|x| *x != uid); } }
                // Join-up (point 26.20): intercept course on the tanker's racetrack.
                let spd = if d < AAR_NEAR { (k.spd + (d / AAR_CLOSE_S).clamp(30.0, AAR_OVERTAKE)).min(u.max_speed) } else { AIR_TRANSIT.min(u.max_speed) };
                let (la, lo) = self.intercept(&u, &k, spd);
                self.exec(t, Command::Goto { unit: uid, lat: la, lon: lo, speed: spd });
            }
            if (u.cmd_alt - k.alt).abs() > 50.0 { self.exec(t, Command::SetAltitude { unit: uid, alt: k.alt }); }
            if let Some(x) = self.world.resource_mut::<AirLogistics>().refuel.get_mut(&uid) { *x = r; }
        }
    }

    /// Where tanker `k` will be in `dt` seconds (point 26.20): along its racetrack, back and forth
    /// between its two turning points, when it flies one; else straight on. Lot M31d (point
    /// 26.24 d): each turn at a turning point costs the half circle of a navigation turn
    /// (`flight::N_NAV`, radius v²/(g·√(n²−1))), during which the tanker is taken as staying at
    /// the turning point.
    pub(crate) fn tanker_ahead(&self, k: &Unit, dt: f64) -> (f64, f64) {
        let mut left = k.spd.max(1.0) * dt.max(0.0);
        let track = self.mission_of(k.id).and_then(|m| self.missions().get(&m)).and_then(|m| match m.kind {
            MissionKind::Tanker { .. } => m.legs.get(&k.id).filter(|l| l.stage == 1).and_then(|l| self.mission_track(m).map(|t| (t, l.wp.min(1)))),
            _ => None,
        });
        let towing = self.world.resource::<AirLogistics>().towing(k.id);
        let Some(((a, b), wp)) = track.filter(|_| !towing) else { return super::motion::destination(k.lat, k.lon, k.hdg, left) };
        let (mut p, mut w) = ((k.lat, k.lon), wp);
        let v = k.spd.max(1.0);
        let n = crate::flight::N_NAV;
        let turn = crate::math::PI * v * v / (crate::flight::G * crate::math::sqrt(n * n - 1.0));
        for _ in 0..16 {
            let to = if w == 0 { a } else { b };
            let (d, brg) = super::motion::distance_bearing(p.0, p.1, to.0, to.1);
            if left <= d { return super::motion::destination(p.0, p.1, brg, left); }
            left -= d;
            p = to;
            w = 1 - w;
            if left <= turn { return p; }
            left -= turn;
        }
        p
    }

    /// Intercept point of a receiver flying at `v` on its tanker (fixed point of the time to get
    /// there and the tanker's position then, a few iterations).
    fn intercept(&self, u: &Unit, k: &Unit, v: f64) -> (f64, f64) {
        let v = v.max(1.0);
        let mut dt = super::motion::distance(u.lat, u.lon, k.lat, k.lon) / v;
        let mut p = (k.lat, k.lon);
        for _ in 0..6 {
            p = self.tanker_ahead(k, dt);
            dt = super::motion::distance(u.lat, u.lon, p.0, p.1) / v;
        }
        p
    }

    /// Lot M31d (point 26.24): the tanker of tanker mission `mission` an aircraft would refuel from:
    /// on its racetrack, of the aircraft's side, able to give `AAR_MIN`, the nearest (then the lowest
    /// number). None when the aircraft cannot take fuel (full, a tanker itself, already refuelling).
    pub fn refuel_tanker(&self, u: &Unit, mission: u32) -> Option<UnitId> {
        let Motion::Air(i) = u.motion else { return None };
        if !u.alive || self.is_tanker(u.id) || self.world.resource::<AirLogistics>().refuel.contains_key(&u.id) { return None; }
        let am = self.world.resource::<super::AirModels>().0.get(i as usize)?;
        if u.fuel >= AAR_FULL * self.fuel_capacity(u.id, am) { return None; }
        let m = self.missions().get(&mission).filter(|m| m.side == u.side && m.state == MissionState::Active && matches!(m.kind, MissionKind::Tanker { .. }))?;
        m.legs.iter().filter(|(_, l)| l.stage == 1).filter_map(|(k, _)| self.unit(*k))
            .filter(|k| k.alive && self.is_tanker(k.id) && !matches!(k.task, Task::Grounded { .. } | Task::ReturnToBase) && self.transferable(k) >= AAR_MIN)
            .map(|k| (super::motion::distance(u.lat, u.lon, k.lat, k.lon), k.id))
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|x| x.1)
    }

    /// `Command::AirRefuel`: the aircraft goes to refuel from the nearest tanker of the tanker
    /// mission, then takes its mission up again (goes home when it was on its way home, or outside a
    /// mission). The air logistics fly the join-up and the transfer.
    pub(crate) fn air_refuel(&mut self, unit: UnitId, mission: u32, t: Tick) -> bool {
        let Some(u) = self.unit(unit) else { return false };
        let Some(kid) = self.refuel_tanker(&u, mission) else { return false };
        let Some(k) = self.unit(kid) else { return false };
        let back = if u.task == Task::ReturnToBase || u.home.is_none() { HOME } else { self.mission_of(unit).unwrap_or(HOME) };
        self.world.resource_mut::<AirLogistics>().refuel.insert(unit, Refuel { tanker: kid, mission: back, contact: false, since: t, received: 0.0 });
        self.exec(t, Command::Goto { unit, lat: k.lat, lon: k.lon, speed: AIR_TRANSIT.min(u.max_speed) });
        self.exec(t, Command::SetAltitude { unit, alt: k.alt });
        let d = super::motion::distance(u.lat, u.lon, k.lat, k.lon);
        let mname = self.mission_name(mission);
        self.note_log(t, u.side, msg("air.aar_planned", &[&unit.0, &kid.0, &mname, &format!("{:.0}", d / 1000.0), &format!("{:.0}", u.fuel)]));
        true
    }

    /// After refuelling, the aircraft takes its mission up again at the mission's altitude.
    fn resume(&mut self, t: Tick, uid: UnitId, mission: u32) {
        self.exec(t, Command::Stop { unit: uid });
        if let Some(alt) = self.missions().get(&mission).and_then(|m| mission_alt(&m.kind)) { self.exec(t, Command::SetAltitude { unit: uid, alt }); }
    }
}
