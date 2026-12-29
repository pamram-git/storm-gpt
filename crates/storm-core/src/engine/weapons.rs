//! Engagements (lot P5.2): weapons fitted to units, fire orders, munitions in flight.
//!
//! P28 (H): the air-only copy of a tank machine gun is not a point-defence
//! interceptor. A dedicated gun on the same platform keeps its own role.
//!
//! - TA-05 (H): an emitting radar covering air out to at least 80 km stands for area air
//!   defence (the sensor catalogue has no fire-control role). SEAD assigns one ARM per emitter
//!   in the mission area before reusing a target, area defence first, then distance and unit id.
//!   The seeker may lose its designated emitter, but cannot divert to another one.
//! - TA-05 (H): an ARM bursting within its model's lethal radius of a transmitting radar
//!   neutralises its platform on land. Ships have separate systems and lose the radar instead.
//! - TA-05 (H): strike fire against surface and land contacts stays in the mission area
//!   (see strikes::in_strike_area), planned targets first. A guided missile explicitly
//!   assigned to a site keeps that designation even after its shooter returns home.
//! - A unit carries an `Arsenal`: launchers (one per mount and weapon type, with ready rounds,
//!   a reserve in the mount, a cycle time and a reload time), magazines, and fire-control
//!   channels for the weapons that need illumination.
//! - `Command::Fire` queues a salvo on a launcher against an aim (a contact of the side's
//!   picture, a unit for scripted tests, or a point). Rounds leave at the launcher's cycle,
//!   while rounds are ready and a channel is free.
//! - Munitions are objects of the engine, stepped at 10 Hz in id order. Their flight here is a
//!   placeholder (pursuit at a constant speed on a range budget): the energy model of P5.3, the
//!   guidance and seekers of P5.4 and the endgame of P5.5 replace it. A munition that reaches
//!   its aim point "arrives": the nearest enemy unit of the aimed domain within `ARRIVAL_RADIUS`
//!   is reported as reached; no damage is done before P5.8.
//!
//! Determinism: launchers and munitions are visited in (unit id, launcher index) and munition id
//! order; munition ids are allocated in that order; no random draw is made in this lot.

use super::sense::{self, Pictures, AIR, LAND, SUBSURFACE, SURFACE};
use super::{Clock, Unit, UnitId};
use crate::math;
use crate::missile;
use crate::time::Tick;
use super::support;
use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Step of the munition update (s): the 10 Hz schedule.
pub const DT: f64 = 0.1;

/// Seeker work (search, decoy check, loitering target choice) runs every 5th weapon step (0.5 s),
/// phased by munition id. Weapons run at 10 Hz, so `t.0` is always a multiple of 10 there: the
/// phase is taken on the step index, not on the tick (on the tick, 4 rounds in 5 never searched).
fn seeker_turn(t: Tick, id: u64) -> bool {
    (t.0 / super::Rate::Hz10.period_phase().0 + id).is_multiple_of(5)
}
/// Distance (m) within which a unit counts as reached when a munition arrives at its aim point
/// (placeholder: the basket a seeker would search, until P5.4 and P5.5).
pub const ARRIVAL_RADIUS: f64 = 500.0;
/// Engagement log length kept (oldest entries dropped first).
pub const LOG_MAX: usize = 4096;

/// Family of a weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum WeaponKind { Missile, Gun, Rocket, Bomb, Torpedo, Decoy, Other,
    /// Indirect fire on a ballistic trajectory at a point on the ground (lot P10.64): howitzer
    /// shells, artillery rockets, ballistic missiles. `cep` holds the circular error probable as
    /// [constant part (m), part per metre of range]: guided rounds use the first, unguided the second.
    Indirect,
    /// Explosive charge of the unit itself (lot P10.103 ter): the unit closes on its target and blows
    /// up within `RAM_RADIUS` of it (explosive drone boat).
    Contact,
    /// Naval mine (lot M11), laid on the sea floor and fired by a ship's signature (`navalops`).
    /// It engages nothing by fire: `range_max` is nil; `range_min` holds the laying depths
    /// (min, max, m), `speed` the top laying speed of a surface ship, `cep[0]` that of a submarine.
    Mine,
    /// Drop tank (registry 46.1, appended last): fuel carried on a pylon, never fired. `cep` holds
    /// [fuel (kg), mass empty (kg)]; `range_max` is nil. The aircraft burns it first and drops the
    /// tank once empty, or full when it evades (`motion::advance_air`).
    DropTank,
    /// Abstract FPV impact, resolved by a player attack order. Appended for save compatibility.
    Fpv,
}

/// Distance between a contact-charge unit and its target at which it touches the hull and blows
/// up (m, lot P10.103 ter). Game hypothesis: positions are hull centres, and a boat steered on a
/// ship meets its side some ten metres from its centre line.
pub const RAM_RADIUS: f64 = 15.0;

/// Staying power (kg TNT) below which a surface target is a small craft (lot P10.104, decision of
/// P, 24/11/2026): Beall's staying power of a 100 t ship, 0.070 × 100^(1/3) × 299.4 kg. Neither
/// anti-ship missiles (missiles without an air target and with more than `SMALL_CRAFT_HEAVY` of
/// explosive) nor torpedoes are fired at it on their own: guns, rockets, light missiles (Hellfire,
/// Vikhr, MAM-L) and helicopters deal with it.
pub const SMALL_CRAFT_DP: f64 = 97.3;
/// Explosive (kg TNT) above which a surface-only missile is an anti-ship missile: they carry 100 to
/// 400 kg, anti-tank and light air-to-surface missiles less than 25 kg.
pub const SMALL_CRAFT_HEAVY: f64 = 50.0;

/// Target domain index: air, surface, land, subsurface (the order of the equipment base).
/// Registry 55.7: the confirmed contacts of a side as `auto_engage` reads them (contact, domain
/// index, unit vector if known), in contact order; the known ones sorted by the vector's third
/// component; the indices of the others.
type SideTrack<'a> = (&'a sense::Track, Option<usize>, Option<[f64; 3]>);
struct SideTracks<'a> {
    list: Vec<SideTrack<'a>>,
    by_z: Vec<(f64, usize)>,
    always: Vec<usize>,
}

pub fn domain_index(bits: u8) -> Option<usize> {
    if bits & AIR != 0 { Some(0) } else if bits & SURFACE != 0 { Some(1) } else if bits & LAND != 0 { Some(2) } else if bits & SUBSURFACE != 0 { Some(3) } else { None }
}

/// Domain index for a weapon: a point on the surface (sea or land) is a land target for a
/// weapon without a surface envelope (indirect fire at a map point, lot P10.64).
fn domain_for(bits: u8, m: &WeaponModel) -> Option<usize> {
    match domain_index(bits) {
        Some(1) if bits & LAND != 0 && m.range_max[1] <= 0.0 && m.range_max[2] > 0.0 => Some(2),
        d => d,
    }
}

/// A weapon type in play (SI units).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeaponModel {
    pub name: String,
    pub kind: WeaponKind,
    /// Minimum and maximum range (m) by target domain (air, surface, land, subsurface); a maximum
    /// of 0 means the weapon cannot engage that domain.
    pub range_min: [f64; 4],
    pub range_max: [f64; 4],
    /// Mean flight speed (m/s), placeholder kinematics until P5.3.
    pub speed: f64,
    /// Explosive mass (kg) and published single-shot kill probability, `pok[0]`: it sets the
    /// guidance error of a command-guided missile (command-noise-v1, lot P10.109). The other
    /// entries are unused since lot P10.10 (no imported kill probability).
    pub explosive: f64,
    pub pok: [f64; 4],
    /// Needs a fire-control channel (illumination or command guidance) while in flight.
    pub needs_channel: bool,
    /// Calibrated missile kinematics (lot P5.3) and profile against surface targets; weapons
    /// without them fly the placeholder pursuit (guns, torpedoes, bombs until P5.7).
    pub kin: Option<missile::Params>,
    pub profile: missile::Profile,
    /// Second stage released at a distance from the aim (m), e.g. the supersonic terminal stage
    /// of the 3M54 Kalibr: index of its model.
    pub stage: Option<(u32, f64)>,
    /// Homing seeker (lot P5.4); `None`: guided on the side's track to the end (command guidance).
    pub seeker: Option<Seeker>,
    /// Lethal radius of the warhead against aircraft (m), from its explosive mass (lot P5.5).
    pub lethal_radius: f64,
    /// A decoy the unit dispenses or tows (lot P5.6).
    pub decoy: Option<DecoyKind>,
    /// Lot P5.7: circular error probable against land and surface targets (m); rounds in one
    /// gun burst; torpedo speeds and runs; wire guidance (torpedo updated from its shooter).
    pub cep: [f64; 2],
    pub rounds: u32,
    pub torpedo: Option<TorpedoRun>,
    pub wire: bool,
    /// Damage points of the warhead (imported scale, as the platforms'), lot P5.8.
    pub damage: f64,
    /// Radar cross-section of the munition seen from ahead (m²), for the defences (lot P5.9).
    pub rcs: f64,
}

/// Rules of engagement (lot P5.9, decision 6): weapons free (automatic engagement of hostile
/// contacts), tight (only contacts identified hostile, on order), hold (no fire). Self-defence
/// against munitions inbound is always allowed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RoeLevel { Free, #[default] Tight, Hold }

impl RoeLevel {
    /// Dictionary key of the level's name.
    pub fn label(self) -> &'static str { match self { RoeLevel::Free => "roe.free", RoeLevel::Tight => "roe.tight", RoeLevel::Hold => "roe.hold" } }
    pub fn parse(s: &str) -> Option<RoeLevel> {
        match s.to_lowercase().as_str() { "free" | "libres" | "armes libres" => Some(RoeLevel::Free), "tight" | "restreintes" | "armes restreintes" => Some(RoeLevel::Tight),
            "hold" | "tenues" | "armes tenues" => Some(RoeLevel::Hold), _ => None }
    }
}

/// Rules of engagement by side, overridden by unit.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Roe { pub sides: BTreeMap<u8, RoeLevel>, pub units: BTreeMap<UnitId, RoeLevel> }

/// Standing attack orders (lot P9.3): unit → contact of its side's picture. The unit engages
/// that contact whatever its rules of engagement, and closes in until it is within reach
/// (`Engine::run_attacks`); the order ends with the contact or when nothing can reach it.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Attacks(pub BTreeMap<UnitId, u32>);

impl Roe {
    /// Rules of a unit: its own setting, else its formation's or its mission's (lot P9.5), else
    /// its side's.
    pub fn of(&self, u: &Unit, doc: &Doctrine) -> RoeLevel {
        self.units.get(&u.id).or_else(|| doc.inherited.get(&u.id)).or_else(|| self.sides.get(&u.side)).copied().unwrap_or_default()
    }
}

/// Where a unit's rules of engagement come from (lot P9.5): the closest level that sets them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Level { Side(u8), Mission(u32), Formation(u32), Unit }

/// Doctrine by level (lot P9.5): rules of engagement set on a mission or a formation; a unit
/// takes its own setting first, then its formation's, then its mission's, then its side's.
/// `inherited` caches, by unit, the formation or mission value that applies to it (rebuilt by
/// `Engine::refresh_doctrine` whenever a level or a membership changes).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Doctrine {
    pub missions: BTreeMap<u32, RoeLevel>,
    pub formations: BTreeMap<u32, RoeLevel>,
    pub inherited: BTreeMap<UnitId, RoeLevel>,
}

impl Doctrine {
    pub fn is_empty(&self) -> bool { self.missions.is_empty() && self.formations.is_empty() }
}

/// Rules by domain of the contact (lot P9.5): at each level, the rules may differ for air,
/// surface, subsurface and land contacts. Codes: 0 inherit, 1 free, 2 tight, 3 hold; index 0 air,
/// 1 surface, 2 subsurface, 3 land. At each level the domain's setting comes before the general
/// one: unit[d], unit, formation or mission[d], formation or mission, side[d], side.
/// `inherited` caches, by unit, its formation's (else its mission's) domain settings.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DomainRoe {
    pub sides: BTreeMap<u8, [u8; 4]>,
    pub missions: BTreeMap<u32, [u8; 4]>,
    pub formations: BTreeMap<u32, [u8; 4]>,
    pub units: BTreeMap<UnitId, [u8; 4]>,
    pub inherited: BTreeMap<UnitId, [u8; 4]>,
}

impl DomainRoe {
    pub fn is_empty(&self) -> bool { self.sides.is_empty() && self.missions.is_empty() && self.formations.is_empty() && self.units.is_empty() && self.inherited.is_empty() }
    /// Index of a domain bit (sense::AIR…); None for an unknown domain.
    pub fn index(domain: u8) -> Option<usize> {
        match domain { sense::AIR => Some(0), sense::SURFACE => Some(1), sense::SUBSURFACE => Some(2), sense::LAND => Some(3), _ => None }
    }
    pub fn code(r: Option<RoeLevel>) -> u8 { match r { None => 0, Some(RoeLevel::Free) => 1, Some(RoeLevel::Tight) => 2, Some(RoeLevel::Hold) => 3 } }
    pub fn level(c: u8) -> Option<RoeLevel> { match c { 1 => Some(RoeLevel::Free), 2 => Some(RoeLevel::Tight), 3 => Some(RoeLevel::Hold), _ => None } }
}

/// Weapon employment doctrine (point 7.1, 03/12/2026): rounds fired at one target and firing
/// distance as a share of the weapon's reach, by target domain (index of `domain_index`: 0 air,
/// 1 surface, 2 land, 3 subsurface), set on a side and overridden on a unit; 0 inherits. With no
/// setting the values are those of before (two rounds against an aircraft, a salvo of four
/// against a ship, one otherwise; 85 % of the reach against an aircraft, 90 % otherwise), so a
/// scenario without doctrine keeps its fingerprint.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WeaponDoctrine {
    pub sides: BTreeMap<u8, Employ>,
    pub units: BTreeMap<UnitId, Employ>,
}

/// TA-07 (P 24/12/2026): rounds of a weapon a unit keeps from its own automatic fire, by
/// (unit, weapon); an attack order of the player may spend them (save format 63).
#[derive(bevy_ecs::prelude::Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FireReserve(pub BTreeMap<(UnitId, u32), u32>);

/// Registry 51.11: opt-in ammunition economy. A unit setting overrides its side.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AmmoEconomy {
    pub sides: std::collections::BTreeSet<u8>,
    pub units: BTreeMap<UnitId, bool>,
    pub(crate) decoys: std::collections::BTreeSet<u32>,
}

impl AmmoEconomy {
    pub fn on(&self, side: u8, unit: UnitId) -> bool {
        self.units.get(&unit).copied().unwrap_or_else(|| self.sides.contains(&side))
    }
}

/// STORM game thresholds, independent of the catalogue's financial cost.
const ECONOMY_NEAR: f64 = 5_000.0;
const ECONOMY_MASS: f64 = 100.0;
const ECONOMY_REACH: f64 = 20_000.0;
const SLOW_DRONE_IR_AREA: f64 = 0.02;
const SHORT_IR_REACH: f64 = 20_000.0;

fn costly_interceptor(w: &WeaponModel, catalogue_mass: f64) -> bool {
    w.kind == WeaponKind::Missile && (w.seeker.is_some() || w.needs_channel)
        && (w.range_max[0] > ECONOMY_REACH || w.kin.as_ref().map_or(catalogue_mass, |p| p.mass0) > ECONOMY_MASS)
}

fn ir_small_target(w: &WeaponModel, area: f64, slow_drone: bool, ground_defence: bool) -> bool {
    let area_min = if ground_defence && slow_drone && w.range_max[0] <= SHORT_IR_REACH {
        SLOW_DRONE_IR_AREA
    } else {
        SMALL_MUNITION_RCS
    };
    area < area_min
}

/// Rounds per target and firing distance (% of the reach) by target domain; 0 inherits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Employ { pub rounds: [u8; 4], pub range_pct: [u8; 4] }

/// Rounds per target and firing distance (% of the reach) without doctrine.
pub const DEFAULT_ROUNDS: [u8; 4] = [1, 1, 1, 1];
pub const DEFAULT_RANGE_PCT: [u8; 4] = [60, 60, 90, 90];
/// STORM hypothesis, P's decision of 20/12/2026 (TA-02: a third of the air-to-air missiles ran
/// out of energy, fired at aircraft turning away): an aircraft fires an air-to-air missile within
/// 60 % of its computed reach at a target coming on, 30 % at a target going away (75 / 40 first,
/// lowered by P the same evening: half the missiles still ran out of energy; 45 / 25 on 21/12/2026:
/// TA-02 under the flat rule, 15 AIM-120 out of 25 spent, four of them on tracks within 1 km of
/// their aircraft at 31 to 44 km).
pub const AIR_SHARE_CLOSING: f64 = 0.45;
pub const AIR_SHARE_OPENING: f64 = 0.25;
/// STORM hypothesis, P's decision of 21/12/2026: an aircraft fires an air-to-air missile only at a
/// contact whose position error is at most this (m): in TA-02, contacts with 2.5 to 5 km of error
/// sat 11 to 22 km off the aircraft they stood for (raids), and their missiles ran out of energy.
/// Raised to 5 km on 21/12/2026 (TA-03): flat-rule missiles lock from the launch on the aircraft
/// behind the contact, and the E-3's tracks at 250 km had 2.3 to 2.5 km of error, so no F-35A fired.
pub const AIR_SHOT_MAX_ERROR: f64 = 5_000.0;
/// Registry 50.9 (H): radar cross-section (m²) under which a munition is too small for an infrared
/// missile to intercept (Hellfire 0.025 m², 70 mm rockets; anti-ship and cruise missiles above).
pub const SMALL_MUNITION_RCS: f64 = 0.05;
/// Registry 50.10 (H): an aircraft engages munitions slower (m/s) and lower (m) than these.
pub const AIR_INTERCEPT_SPEED: f64 = 340.0;
pub const AIR_INTERCEPT_ALT: f64 = 3_000.0;
/// STORM hypothesis, P's decision of 21/12/2026: an aircraft fires at a ship or a ground target on
/// its own initiative only at a contact whose position error is at most this (m); an attack order
/// is the player's choice. In TA-02 two FAB-500 went 73 to 75 km at a contact with 12 km of error,
/// 72 km off the radar it stood for.
pub const AIR_GROUND_MAX_ERROR: f64 = 1_000.0;
/// STORM hypotheses, P's decision of 20/12/2026 (a missile in two should kill): an air-to-air
/// missile fired by an aircraft searches a cone this many times wider than its seeker's, sees a
/// target in the Doppler notch with this share of its usual chance, and loses a lock in the notch
/// at this rate a second (instead of `airtactics::SEEKER_NOTCH_LOSS`).
pub const AIR_SEARCH_WIDEN: f64 = 1.5;
pub const AIR_NOTCH_SEEN: f64 = 0.7;
pub const AIR_NOTCH_LOSS: f64 = 0.15;
/// STORM hypothesis, P's decision of 20/12/2026: the automatic fire waits until an air contact
/// has existed this long (s), so that a contact born of a kill or a chaff cloud does not draw a salvo.
pub const AIR_CONTACT_MIN_AGE_S: f64 = 5.0;
/// STORM hypothesis, P's decision of 20/12/2026 (flat rule): an air-to-air missile of an aircraft
/// that reaches the aircraft it homed on kills it with this probability, and damages it with
/// `AIR_FLAT_PD` more (decoys, notch and manoeuvre included).
pub const AIR_FLAT_PK: f64 = 0.5;
pub const AIR_FLAT_PD: f64 = 0.1;
/// Registry 52.3 (P, 26/12/2026; gameplay simplification, not a model of any real weapon): an
/// air-to-air missile fired by an aircraft at a munition (a cruise missile, a one-way drone) that
/// reaches it while its side still tracks it (the lock) kills it with this flat chance, instead of
/// the air-defence endgame. In TA-09 bis that endgame (a small target weaving at `MUNITION_WEAVE`,
/// a few metres of lethal radius) and the overshoots of fast missiles at slow drones gave 8 kills
/// out of 42 shots.
pub const AIR_MUNITION_PK: f64 = 0.5;
/// Bounds of a setting: 1 to 8 rounds, 30 to 100 % of the reach.
pub const MAX_ROUNDS: u8 = 8;
pub const RANGE_PCT_BOUNDS: (u8, u8) = (30, 100);

impl WeaponDoctrine {
    pub fn is_empty(&self) -> bool { self.sides.is_empty() && self.units.is_empty() }
    fn pick(&self, side: u8, unit: UnitId, d: usize, f: impl Fn(&Employ) -> u8) -> Option<u8> {
        if d > 3 { return None; }
        self.units.get(&unit).map(&f).filter(|&v| v > 0).or_else(|| self.sides.get(&side).map(&f).filter(|&v| v > 0))
    }
    /// Rounds the unit fires at one target of domain `d`.
    pub fn rounds(&self, side: u8, unit: UnitId, d: usize) -> u32 {
        u32::from(self.pick(side, unit, d, |e| e.rounds[d]).unwrap_or(DEFAULT_ROUNDS[d.min(3)]))
    }
    /// Rounds per target of domain `d` only when the unit or its side has set them (registry
    /// 52.2): `None` without an explicit setting, so callers keep their own default.
    pub fn explicit_rounds(&self, side: u8, unit: UnitId, d: usize) -> Option<u32> {
        self.pick(side, unit, d, |e| e.rounds[d]).map(u32::from)
    }
    /// Share of a weapon's reach at which the unit fires at a target of domain `d`.
    pub fn range_share(&self, side: u8, unit: UnitId, d: usize) -> f64 {
        f64::from(self.pick(side, unit, d, |e| e.range_pct[d]).unwrap_or(DEFAULT_RANGE_PCT[d.min(3)])) / 100.0
    }
    /// Share of the reach at which an aircraft fires at an aircraft closing at `closing` m/s
    /// (negative when it opens): the doctrine's share (`AIR_SHARE_CLOSING` by default) against a
    /// target coming on, cut in the ratio `AIR_SHARE_OPENING` / `AIR_SHARE_CLOSING` against one
    /// going away, which turns and runs the missile out.
    pub fn air_to_air_share(&self, side: u8, unit: UnitId, closing: f64) -> f64 {
        let base = self.pick(side, unit, 0, |e| e.range_pct[0]).map_or(AIR_SHARE_CLOSING, |v| f64::from(v) / 100.0);
        if closing >= 0.0 { base } else { base * AIR_SHARE_OPENING / AIR_SHARE_CLOSING }
    }
    /// The doctrine a side or a unit has (all zeros when it inherits everything).
    pub fn of(&self, side: Option<u8>, unit: UnitId) -> Employ {
        match side { Some(s) => self.sides.get(&s).copied(), None => self.units.get(&unit).copied() }.unwrap_or_default()
    }
}

impl Roe {
    /// Rules of a unit against a contact of `domain` (a sense bit; 0 unknown: the general rules).
    pub fn of_domain(&self, u: &Unit, doc: &Doctrine, dr: &DomainRoe, domain: u8) -> RoeLevel {
        let Some(d) = DomainRoe::index(domain).filter(|_| !dr.is_empty()) else { return self.of(u, doc) };
        let at = |m: Option<&[u8; 4]>| m.and_then(|a| DomainRoe::level(a[d]));
        at(dr.units.get(&u.id)).or_else(|| self.units.get(&u.id).copied())
            .or_else(|| at(dr.inherited.get(&u.id))).or_else(|| doc.inherited.get(&u.id).copied())
            .or_else(|| at(dr.sides.get(&u.side))).or_else(|| self.sides.get(&u.side).copied())
            .unwrap_or_default()
    }
    /// Point 27.19: whether the unit may fire on its own at some domain (weapons not held for at
    /// least one: free, or tight on the identified contacts).
    pub fn any_open(&self, u: &Unit, doc: &Doctrine, dr: &DomainRoe) -> bool {
        if dr.is_empty() { return self.of(u, doc) != RoeLevel::Hold; }
        [sense::AIR, sense::SURFACE, sense::SUBSURFACE, sense::LAND].iter().any(|&d| self.of_domain(u, doc, dr, d) != RoeLevel::Hold)
    }
    /// Whether the unit may fire on its own at some domain (weapons free for at least one).
    pub fn any_free(&self, u: &Unit, doc: &Doctrine, dr: &DomainRoe) -> bool {
        if dr.is_empty() { return self.of(u, doc) == RoeLevel::Free; }
        [sense::AIR, sense::SURFACE, sense::SUBSURFACE, sense::LAND].iter().any(|&d| self.of_domain(u, doc, dr, d) == RoeLevel::Free)
    }
    /// The unit's own setting against a contact of `domain` (its domain setting, else its general
    /// one), if it has one.
    pub fn own(&self, u: &Unit, dr: &DomainRoe, domain: u8) -> Option<RoeLevel> {
        DomainRoe::index(domain).and_then(|d| dr.units.get(&u.id).and_then(|a| DomainRoe::level(a[d]))).or_else(|| self.units.get(&u.id).copied())
    }
    /// F-34: rules of a unit against a contact of `domain` at `(lat, lon)` (radians), zones of
    /// engagement included. Order of priority, from the first: the unit's own setting (domain,
    /// then general), the zones of its side holding the contact (the most restrictive when they
    /// overlap), the formation's or mission's setting (domain, then general), the side's (domain,
    /// then general). Without zones, the same as `of_domain`.
    pub fn at_contact(&self, u: &Unit, doc: &Doctrine, dr: &DomainRoe, ext: &RoeExt, domain: u8, (lat, lon): (f64, f64)) -> RoeLevel {
        if ext.zones.is_empty() { return self.of_domain(u, doc, dr, domain); }
        if let Some(l) = self.own(u, dr, domain) { return l; }
        ext.zone_level(u.side, lat, lon).unwrap_or_else(|| self.of_domain(u, doc, dr, domain))
    }
    /// `any_open` widened to the zones (F-34): a unit without a setting of its own may fire in a
    /// zone of its side that is not "hold" (an upper bound: the contact's own rules decide).
    pub fn any_open_ext(&self, u: &Unit, doc: &Doctrine, dr: &DomainRoe, ext: &RoeExt) -> bool {
        self.any_open(u, doc, dr) || (!self.units.contains_key(&u.id) && !dr.units.contains_key(&u.id)
            && ext.zones.values().any(|z| z.side == u.side && z.level != RoeLevel::Hold))
    }
}

/// F-34: posture the player sets on a contact of his side's picture; it stands in for the
/// classification in the decision to open fire on the unit's own: hostile (engaged as an
/// identified hostile contact, under weapons free or tight), neutral, assumed friend or ignored
/// (none of these three engaged on the unit's own; an attack order still is). Not kept when the
/// contact is lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Posture { Hostile, Neutral, Friend, Ignore }

/// F-34: most points of a zone of engagement drawn by the player.
pub const ROE_ZONE_POINTS: usize = 64;

impl Posture {
    pub fn key(self) -> &'static str { match self { Posture::Hostile => "hostile", Posture::Neutral => "neutral", Posture::Friend => "friend", Posture::Ignore => "ignore" } }
    pub fn parse(s: &str) -> Option<Posture> {
        match s { "hostile" => Some(Posture::Hostile), "neutral" => Some(Posture::Neutral), "friend" => Some(Posture::Friend), "ignore" => Some(Posture::Ignore), _ => None }
    }
}

/// F-34: a zone of engagement of a side: a circle (centre in radians, radius m), or a polygon of
/// three points or more (radians), with the rules that apply to the contacts inside it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RoeZone {
    pub side: u8,
    pub level: RoeLevel,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub radius: f64,
    pub polygon: Vec<(f64, f64)>,
}

impl RoeZone {
    /// Whether (lat, lon) lies in the zone: the polygon when it has three points or more, else
    /// the circle (none when its radius is 0).
    pub fn contains(&self, lat: f64, lon: f64) -> bool {
        if self.polygon.len() >= 3 { return super::shapes::in_polygon(&self.polygon, lat, lon); }
        self.radius > 0.0 && super::missions::Zone { lat: self.lat, lon: self.lon, radius: self.radius }.contains(lat, lon)
    }
}

/// F-34: zones of engagement (by number) and postures by contact ((side, contact) → posture).
/// Empty unless the scenario or the player sets one: nothing changes then.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RoeExt {
    pub zones: BTreeMap<u32, RoeZone>,
    pub postures: BTreeMap<(u8, u32), Posture>,
}

impl RoeExt {
    pub fn is_empty(&self) -> bool { self.zones.is_empty() && self.postures.is_empty() }
    /// Rules of the zones of `side` holding (lat, lon): the most restrictive (hold before tight
    /// before free) when several overlap; None outside them.
    pub fn zone_level(&self, side: u8, lat: f64, lon: f64) -> Option<RoeLevel> {
        self.zones.values().filter(|z| z.side == side && z.contains(lat, lon)).map(|z| z.level).max()
    }
    pub fn posture(&self, side: u8, contact: u32) -> Option<Posture> { self.postures.get(&(side, contact)).copied() }
}

/// F-34: whether a unit opens fire on its own at a contact, under rules `level`, with the
/// player's `posture` on it if any, `identified` telling whether the classification makes it
/// an identified hostile (identified, or held by radar without answering the IFF).
pub fn auto_allowed(level: RoeLevel, posture: Option<Posture>, identified: bool) -> bool {
    match (level, posture) {
        (RoeLevel::Hold, _) => false,
        (_, Some(Posture::Neutral | Posture::Friend | Posture::Ignore)) => false,
        (_, Some(Posture::Hostile)) => true,
        (RoeLevel::Free, None) => true,
        (RoeLevel::Tight, None) => identified,
    }
}

/// Torpedo speeds (m/s) and runs (m) at cruise and full speed.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TorpedoRun { pub cruise_speed: f64, pub cruise_range: f64, pub full_speed: f64, pub full_range: f64 }

impl TorpedoRun {
    /// Speed and run for a target at `dist`: full speed when it reaches, else cruise.
    pub fn choose(&self, dist: f64) -> (f64, f64) {
        if self.full_speed > 0.0 && (dist <= self.full_range || self.cruise_speed <= 0.0) { (self.full_speed, self.full_range) } else { (self.cruise_speed, self.cruise_range) }
    }
}

/// Angular dispersion of a gun burst (rad, one sigma per axis) and the fraction of the target's
/// load factor it pulls, unpredicted, during the time of flight.
const GUN_DISPERSION: f64 = 2e-3;
/// Aim error of the fire control (rad), shared by the rounds of a burst.
const GUN_AIM_ERROR: f64 = 1e-3;
const GUN_MANOEUVRE: f64 = 0.3;
/// Presented area of a target to a gun burst (m²).
fn gun_area(dom: u8) -> f64 { match dom { AIR => 10.0, SURFACE => 600.0, LAND => 8.0, _ => 0.0 } }

/// Area (m²) a ship presents to a gun burst (lot P10.106), from its staying power: the displacement
/// D found back through Beall's fit (or the small-craft line under 100 t), area ∝ D^(2/3), 600 m²
/// (the surface area of `gun_area`) for a 4 000 t frigate and above.
/// TNT equivalent (kg) under which a round is a ball round with no fill (lot P10.106: the
/// smallest high-explosive shell, 20 mm, carries about 10 g).
pub const BALL_ROUND_MAX: f64 = 0.008;

pub fn ship_area(dp_max: f64) -> f64 {
    let d = if dp_max < SMALL_CRAFT_DP { 100.0 * dp_max / SMALL_CRAFT_DP } else { math::pow(dp_max / (0.070 * 299.4), 3.0) };
    (600.0 * math::pow(d / 4000.0, 2.0 / 3.0)).clamp(1.0, 600.0)
}

/// A gun burst at its target (lot P5.7): a common aim error (fire-control error plus the target's
/// unpredicted manoeuvre over the time of flight `tof`) shared by the burst, then each of the
/// `rounds` rounds lands around it with the dispersion; the expected hits follow from the
/// presented `area`, the number of hits is Poisson. Against an aircraft each hit kills with
/// 1 − exp(−W/0.05), W the explosive per round (kg). Returns (hits, outcome).
#[allow(clippy::too_many_arguments)]
pub fn gun_burst(dist: f64, tof: f64, rounds: u32, n_target: f64, area: f64, explosive_per_round: f64, air: bool, u: &dyn Fn(u64) -> f64) -> (u32, Outcome) {
    let s_r = (GUN_DISPERSION * dist).max(0.5);
    let s_b = math::sqrt(math::pow(GUN_AIM_ERROR * dist, 2.0) + math::pow(0.5 * GUN_MANOEUVRE * n_target * missile::G * tof * tof, 2.0));
    let (u1, u2) = (u(0).max(1e-12), u(1));
    let b = s_b * math::sqrt(-2.0 * math::ln(u1));
    let _ = u2;
    let p1 = (area / (2.0 * math::PI * s_r * s_r) * math::exp(-b * b / (2.0 * s_r * s_r))).min(1.0);
    let lambda = rounds.max(1) as f64 * p1;
    // Poisson draw by inversion.
    let (mut k, mut term, mut cum, v) = (0u32, math::exp(-lambda), math::exp(-lambda), u(2));
    while v > cum && k < rounds { k += 1; term *= lambda / k as f64; cum += term; }
    let out = if k == 0 { Outcome::Unharmed } else if air {
        let pk1 = 1.0 - math::exp(-explosive_per_round / 0.05);
        if u(3) < 1.0 - math::pow(1.0 - pk1, k as f64) { Outcome::Killed } else { Outcome::Damaged }
    } else { Outcome::Impact };
    (k, out)
}

/// A bomb or rocket at its target (lot P5.7): circular normal miss of the given CEP around the
/// geometric miss; direct hit on a ship within `hit_radius`, on land within the lethal radius.
/// Distance (m) from its arrival within which a munition sent at a land contact strikes the unit
/// behind the contact (lot P10.90, simulation rule: a strike needs a contact located well enough
/// and then rolls its hit): the size of a company position.
/// Registry H 3.6 (09/12/2026): consistent with US War Department FM 7-10, Rifle Company,
/// Infantry Regiment (1942), chapter 5, § 116: a platoon is given 250 to 500 yd of front and
/// physically occupies no more than 300 yd, so a company of two or three platoons holds some
/// 500 to 900 m, the diameter of this 300 m circle.
pub const LAND_STRIKE_RADIUS: f64 = 300.0;
/// Speed (m/s) under which a ship counts as stopped for a coordinate-seeking munition (lot P10.93).
pub const STILL_SPEED: f64 = 1.0;
/// CEP (m) of a guided munition on a land target when none is published (lot P10.90; the same
/// default as a guided indirect-fire round).
pub const LAND_STRIKE_CEP: f64 = 10.0;

pub fn bomb_fall(cpa: f64, cep: f64, hit_radius: f64, u1: f64) -> (f64, Outcome) {
    let sigma = cep.max(1.0) / 1.1774;
    let r = sigma * math::sqrt(-2.0 * math::ln(u1.max(1e-12)));
    let miss = math::sqrt(cpa * cpa + r * r);
    (miss, if miss <= hit_radius { Outcome::Impact } else { Outcome::Unharmed })
}

/// Charges of a full salvo of an anti-submarine rocket launcher (point 2.1): the RBU-6000
/// fires salvos of 1, 2, 4, 8 or 12 (P, Wikipedia « RBU-6000 »).
pub const ASW_PATTERN_SLOTS: u32 = 12;
/// Golden angle (rad): the slots of a pattern laid out on a sunflower spiral.
const GOLDEN_ANGLE: f64 = 2.399_963_229_728_653;

/// Point of a charge in its salvo's pattern (point 2.1, model asw-pattern-v1, hypothesis H; no
/// published pattern): the twelve charges of a full salvo fill a disc without gaps, each slot
/// covering a disc of the charge's reach (radius `reach` x sqrt(12), 24 m for the RGB-60), laid
/// out on a sunflower spiral (slot k at radius R sqrt((k + 0.5) / 12), angle k x golden angle).
/// Successive rounds take successive slots (the munition's number modulo 12): a salvo covers the
/// error of the aim point instead of piling its charges on it. Offset (m, east and north) of the
/// slot from the aim point.
pub fn pattern_slot(round: u32, reach: f64) -> (f64, f64) {
    let n = f64::from(ASW_PATTERN_SLOTS);
    let k = f64::from(round % ASW_PATTERN_SLOTS);
    let r = reach * math::sqrt(n) * math::sqrt((k + 0.5) / n);
    let a = k * GOLDEN_ANGLE;
    (r * math::sin(a), r * math::cos(a))
}

/// A charge of an anti-submarine salvo at its submarine (point 2.1): `rel` = position of the
/// submarine from the aim point where the round ends (m, east, north, up: the common error of the
/// salvo, that of the contact), the charge at its slot of the pattern plus its own scatter about
/// the slot (circular normal of CEP `cep`, the charge's reach without a published value: the
/// scatter fills the spaces between slots). Miss distance and outcome within `reach`.
pub fn pattern_fall(rel: (f64, f64, f64), round: u32, reach: f64, cep: f64, u1: f64, u2: f64) -> (f64, Outcome) {
    let (ox, oy) = pattern_slot(round, reach);
    let sigma = cep.max(1.0) / 1.1774;
    let r = sigma * math::sqrt(-2.0 * math::ln(u1.max(1e-12)));
    let a = math::TAU * u2;
    let (dx, dy) = (rel.0 - ox - r * math::sin(a), rel.1 - oy - r * math::cos(a));
    let miss = math::sqrt(dx * dx + dy * dy + rel.2 * rel.2);
    (miss, if miss <= reach { Outcome::Impact } else { Outcome::Unharmed })
}

/// Ballistic lob of an indirect-fire round (lot P10.64): vacuum trajectory with the effective
/// launch speed sqrt(g Rmax), so that the published maximum range is reached at 45°; the low
/// angle is taken at shorter ranges. Returns (launch angle rad, time of flight s, apex height m
/// above the line from the gun to the target). Drag shortens the real flight; it is folded into
/// the effective speed, so the time of flight at maximum range comes out right to some 20 %
/// (155 mm at 30 km: 78 s) and the apex high (no quasi-ballistic flattening of missiles, version 1).
pub fn lob(range: f64, range_max: f64) -> (f64, f64, f64) {
    let rmax = range_max.max(1.0);
    let theta = 0.5 * math::asin((range / rmax).clamp(0.0, 1.0));
    let v = math::sqrt(missile::G * rmax);
    let s = math::sin(theta);
    (theta, 2.0 * v * s / missile::G, v * v * s * s / (2.0 * missile::G))
}

/// Circular error probable (m) of an indirect-fire round fired at `range`.
pub fn indirect_cep(cep: [f64; 2], range: f64) -> f64 { (cep[0] + cep[1] * range).max(1.0) }

/// Physical burst model (lot P10.74, decision 3 of P10.2). A burst of `w` kg TNT:
/// - **Blast**: peak overpressure (Pa) by the Kinney-Graham fit of the scaled distance
///   Z = R / W^⅓ (Kinney and Graham, Explosive Shocks in Air, 1985), 101.325 kPa ambient;
/// - **Fragments**: a steel case of `w / BURST_CHARGE_RATIO` kg broken into fragments of
///   `FRAG_MASS`, thrown at the Gurney velocity √(2E) / √(M/C + ½) (cylinder; √(2E) of TNT
///   2 328 m/s, FAS, Introduction to Naval Weapons Engineering), slowed by air drag
///   (V = V₀ e^(−R/L), L = 2m / (ρ Cd A), cube fragment, Cd 1); a fragment is lethal to an
///   unarmoured vehicle above `FRAG_V_LETHAL`; expected lethal hits on a presented area
///   `SOFT_AREA` at range R: N / (4πR²) × A × `FRAG_P_KILL`.
///
/// Templates to be sourced: charge ratio, fragment mass, lethal velocity, presented area, kill
/// share of a perforating hit, blast threshold of an unarmoured vehicle.
pub const BURST_CHARGE_RATIO: f64 = 0.25;
pub const FRAG_MASS: f64 = 0.010;
pub const FRAG_V_LETHAL: f64 = 500.0;
pub const SOFT_AREA: f64 = 4.0;
pub const FRAG_P_KILL: f64 = 0.2;
pub const SOFT_BLAST_PA: f64 = 100_000.0;
const GURNEY_TNT: f64 = 2328.0;

/// Peak overpressure (Pa) at `r` m from a burst of `w` kg TNT (Kinney-Graham).
pub fn overpressure(w: f64, r: f64) -> f64 {
    let z = r.max(0.05) / math::pow(w.max(1e-3), 1.0 / 3.0);
    let num = 808.0 * (1.0 + math::sq(z / 4.5));
    let den = math::sqrt((1.0 + math::sq(z / 0.048)) * (1.0 + math::sq(z / 0.32)) * (1.0 + math::sq(z / 1.35)));
    101_325.0 * num / den
}

/// Fragment velocity (m/s) at `r` m from a burst of `w` kg TNT.
pub fn fragment_speed(r: f64) -> f64 {
    let v0 = GURNEY_TNT / math::sqrt(1.0 / BURST_CHARGE_RATIO + 0.5);
    let side = math::pow(FRAG_MASS / 7850.0, 1.0 / 3.0);
    let l = 2.0 * FRAG_MASS / (1.225 * side * side);
    v0 * math::exp(-r / l)
}

/// Expected lethal fragment hits on an unarmoured vehicle at `r` m from a burst of `w` kg TNT.
pub fn lethal_hits(w: f64, r: f64) -> f64 {
    if fragment_speed(r) < FRAG_V_LETHAL { return 0.0; }
    let n = w.max(0.0) / BURST_CHARGE_RATIO / FRAG_MASS;
    n / (4.0 * math::PI * math::sq(r.max(1.0))) * SOFT_AREA * FRAG_P_KILL
}

/// Chance that a burst of `w` kg TNT at `r` m puts an unarmoured vehicle out of action.
pub fn soft_kill(w: f64, r: f64) -> f64 {
    if overpressure(w, r) >= SOFT_BLAST_PA { return 1.0; }
    1.0 - math::exp(-lethal_hits(w, r))
}

/// Radius (m) within which an indirect-fire burst can harm a ground unit: where the chance
/// against an unarmoured vehicle falls under 1 %, at least the blast lethal radius.
pub fn blast_reach(explosive: f64) -> f64 {
    let (mut lo, mut hi) = (0.0, 2000.0);
    if soft_kill(explosive, hi) >= 0.01 { return hi; }
    for _ in 0..40 { let mid = 0.5 * (lo + hi); if soft_kill(explosive, mid) >= 0.01 { lo = mid } else { hi = mid } }
    lo.max(lethal_radius(explosive))
}

/// Radius (m) of half chance against an unarmoured vehicle (for display and tests).
/// Registry H 3.6 (09/12/2026), r50: 15.6 m for the 6.86 kg TNT of a 155 mm M107 shell, 9 m
/// for 2.3 kg, 27 m for 20 kg. STORM hypothesis kept, no published r50 against unarmoured
/// vehicles found. Its inputs are of the published order: the model breaks the M107 case into
/// 6.86 / 0.25 / 0.010 = 2 744 fragments, where Wikipedia (« M107 projectile ») gives about
/// 1 950, and its 0.25 charge-to-case ratio compares with 6.86 kg of TNT in a 43.2 kg round
/// (about 0.19).
pub fn soft_radius(explosive: f64) -> f64 {
    let (mut lo, mut hi) = (0.0, 2000.0);
    for _ in 0..40 { let mid = 0.5 * (lo + hi); if soft_kill(explosive, mid) >= 0.5 { lo = mid } else { hi = mid } }
    lo
}

/// Rounds a battery or launcher fires in one mission against a ground contact with unguided
/// indirect fire (lot P10.64, template).
pub const ARTY_SALVO: u32 = 6;

/// Fire mission of unguided indirect fire against one ground contact (lot P10.69, template to be
/// sourced): at most `ARTY_MISSION` rounds from a side within `ARTY_MISSION_S` seconds (three
/// salvos), then the guns wait for the damage assessment until the oldest of those rounds leaves the
/// window; a contact whose unit is destroyed takes no further round (the observer reports it).
pub const ARTY_MISSION: u32 = 3 * ARTY_SALVO;
pub const ARTY_MISSION_S: u64 = 300;

/// Half-size of a submarine counted as a direct hit (m).
pub const HIT_RADIUS_SUB: f64 = 6.0;

/// Kinds of decoy (lot P5.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DecoyKind {
    /// Chaff cloud against radar seekers.
    Chaff,
    /// Infrared flare.
    Flare,
    /// Towed radar decoy (repeater) behind an aircraft.
    Towed,
    /// Acoustic decoy against torpedoes.
    Acoustic,
}

/// A decoy in the air or the water.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Decoy {
    pub id: u32,
    pub kind: DecoyKind,
    pub owner: UnitId,
    pub side: u8,
    pub lat: f64,
    pub lon: f64,
    pub alt: f64,
    pub born: Tick,
    /// Time to full strength and lifetime (s).
    pub bloom: f64,
    pub life: f64,
    /// Chaff: cross-section (m²); flare, towed and acoustic decoys: strength relative to the
    /// signature of the unit that released it.
    pub strength: f64,
}

impl DecoyKind {
    /// Decoys that work against a seeker.
    fn counters(self, k: SeekerKind) -> bool {
        matches!((self, k), (DecoyKind::Chaff | DecoyKind::Towed, SeekerKind::ActiveRadar | SeekerKind::SemiActive | SeekerKind::HitToKill)
            | (DecoyKind::Flare, SeekerKind::Infrared) | (DecoyKind::Acoustic, SeekerKind::Acoustic))
    }
}

/// STORM hypothesis, game balance, P's decision of 20/12/2026.
/// One fixed probability per radar missile and visible aircraft chaff release (25 % first,
/// lowered to 15 % by P the same day for a more effective air combat).
pub const AIR_CHAFF_SEDUCTION: f64 = 0.15;
// The stored full strength identifies aircraft chaff even after its owner is gone.
const AIR_CHAFF_STRENGTH: f64 = 50.0;

/// Seeker discrimination against other decoys: the decoy must look this many times stronger than the
/// target to win half the time (Doppler and kinematic rejection of radar seekers, two-colour
/// and imaging infrared rejection of flares are not modelled one by one).
fn discrimination(k: SeekerKind) -> f64 {
    match k { SeekerKind::ActiveRadar | SeekerKind::HitToKill => 3.0, SeekerKind::SemiActive => 2.0, SeekerKind::Infrared => 2.0, _ => 2.0 }
}

impl Decoy {
    /// Called only for a compatible decoy in view. Repeated looks use the same draw.
    fn seduces(&self, seed: u64, munition: u32, seeker: SeekerKind, s_t: f64, t: Tick) -> bool {
        let p = if self.kind == DecoyKind::Chaff && self.strength == AIR_CHAFF_STRENGTH {
            AIR_CHAFF_SEDUCTION
        } else {
            // Ship chaff is an absolute cross-section. Other decoys scale with the target.
            let s_d = if self.kind == DecoyKind::Chaff { self.strength_at(t) } else { self.strength_at(t) * s_t };
            s_d / (s_d + discrimination(seeker) * s_t)
        };
        crate::rng::uniform(seed, crate::rng::Stream::Decoy, munition as u64, self.id as u64, 0) < p
    }

    /// Strength now (bloom, then a linear fade over the last half of its life).
    fn strength_at(&self, t: Tick) -> f64 {
        let age = (t.0.saturating_sub(self.born.0)) as f64 * crate::time::TICK_S;
        let grow = if self.bloom > 0.0 { (age / self.bloom).min(1.0) } else { 1.0 };
        let fade = if self.life >= 1e8 { 1.0 } else { ((self.life - age) / (0.5 * self.life)).clamp(0.0, 1.0) };
        self.strength * grow * fade
    }
}

/// Lethal radius (m) of a blast-fragmentation warhead against an aircraft: 4 m per cube root of
/// the explosive mass in kg (18 kg: 10.5 m; 145 kg: 21 m), lot P5.5.
pub fn lethal_radius(explosive: f64) -> f64 { 4.0 * math::pow(explosive.max(0.0), 1.0 / 3.0) }

/// Outcome of a round at its target (lot P5.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// Aircraft destroyed.
    Killed,
    /// Aircraft damaged: it aborts its mission.
    Damaged,
    /// Passed without effect.
    Unharmed,
    /// Direct hit on a ship, vehicle or installation: the warhead goes to the damage model (P5.8).
    Impact,
}

/// Lot M11 (PAC-3 MSE), hit-to-kill: homing error of the Ka-band seeker (m, one sigma per axis) and
/// lethal radius (m): the interceptor must strike the target's body, whose half-size with the small
/// fragment ring of the lethality enhancer is taken at 3 m; its attitude control motors (180 small
/// thrusters on the PAC-3) answer the target's last manoeuvres twice as fast (time constant halved,
/// a quarter of the manoeuvre error). Simulation hypotheses (H). Point 3.7 (09/12/2026), kept:
/// the homing error and the lethal radius of hit-to-kill interceptors are not published; 0.7 m
/// one sigma against 3 m of lethal radius gives a direct hit on a target that does not manoeuvre
/// in nearly every shot, which is what « hit-to-kill » claims, and the misses come from the
/// target's manoeuvre (`HTK_DIVERT`).
pub const HTK_NOISE: f64 = 0.7;
pub const HTK_LETHAL: f64 = 3.0;
pub const HTK_DIVERT: f64 = 0.25;

/// Homing noise of the seeker (m, one sigma per axis).
///
/// Registry H 3.1 (09/12/2026), `None` (command guidance without a published kill probability,
/// 8 m): STORM hypothesis kept, no published guidance error found. Comparison: the Bolshaya
/// rossiyskaya entsiklopediya (article « Tor-M2KM », section « Boevoe primenenie ») gives a
/// coefficient of 1.1 to 1.2 SAMs spent per target for the Tor-M2KM in Nagorno-Karabakh 2020
/// (9M331, over 60 aircraft, mostly drones), i.e. roughly 0.83 to 0.91 per missile with
/// shoot-look-shoot. With 8 m the endgame below gives the 9M331 (5.26 kg, L 7.0 m) and the
/// 9M338 (7.16 kg, L 7.7 m) 0.27 and 0.32 against a target flying straight (0.16 to 0.19 at
/// 3 g), some 3 to 6 missiles per kill: not consistent, by a factor of about 3. The figure is a
/// combat coefficient claimed by one side over mixed targets, not a single-shot probability, so
/// the constant is not changed; the way to close the gap is a `single_shot_pk` on those
/// munitions in storm-dbs. Done (option 2 of P, 09/12/2026): storm-dbs gives the 9M330/9M331
/// and the 9M338 a `single_shot_pk` of 0.8 (class E), which command-noise-v1 turns into 1.4 m
/// and 1.6 m, so 0.80 against a target in straight flight.
fn seeker_noise(k: Option<SeekerKind>) -> f64 {
    match k {
        Some(SeekerKind::Infrared | SeekerKind::Optical) => 2.0,
        Some(SeekerKind::ActiveRadar) => 4.0,
        Some(SeekerKind::HitToKill) => HTK_NOISE,
        Some(SeekerKind::Acoustic) => 3.0,
        Some(SeekerKind::SemiActive) => 6.0,
        Some(SeekerKind::AntiRadiation) => 10.0,
        None => 8.0,
    }
}

/// Load factor (g) of the reference target of a published kill probability: an aircraft in
/// straight flight, 1 g (command-noise-v1).
const PK_REFERENCE_G: f64 = 1.0;

/// command-noise-v1 (lot P10.109): guidance error (m, one sigma) of a command-guided missile
/// (no seeker of its own: the launcher's radar and optics track the target and the missile and
/// steer it by radio) derived from its published single-shot kill probability `pk` against the
/// reference target. With the endgame below and a closest approach of nil, the kill probability
/// against a target that does not manoeuvre is L² / (L² + 2σ²) for the Rayleigh miss of sigma σ
/// and the lethal radius L; σ is solved for the published value, less the share of the target's
/// own manoeuvre (`PK_REFERENCE_G`). The published 0.7 of the 57E6 (KBP) gives about 2.2 m,
/// against 8 m for a command guidance without data, which killed one RBS 15 in eight.
pub fn command_noise(pk: f64, lethal: f64) -> f64 {
    const TAU: f64 = 0.3;
    let sigma = lethal.max(0.5) * math::sqrt((1.0 / pk.clamp(0.05, 0.99) - 1.0) / 2.0);
    (sigma - 1.25 * PK_REFERENCE_G * missile::G * TAU * TAU).max(0.5)
}

/// Multiplier of the seeker noise of a weapon (1 by default): a command-guided missile with a
/// published single-shot kill probability takes the error of command-noise-v1 instead of the
/// default of command guidance (lot P10.109).
fn noise_mul(wm: &WeaponModel) -> f64 {
    if wm.seeker.is_none() && wm.kin.is_some() && wm.pok[0] > 0.0 { command_noise(wm.pok[0], wm.lethal_radius) / seeker_noise(None) } else { 1.0 }
}

// STORM hypothesis, game balance, P's decision of 20/12/2026.
// For active radar air-to-air shots, halve the total error and cap the linear agility
// penalty. With an 8 m lethal radius this gives about 91 % at 1 g and 49–74 % at 5–9 g (scale
// 0.5 first, 0.35 after P's choice of an air combat where one missile in two kills).
const AIR_RADAR_ERROR_SCALE: f64 = 0.35;
const AIR_RADAR_AGILITY_CAP: f64 = 1.25;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Engagement { AirToAir, AirDefence, Surface }

/// Endgame of a round (lot P5.5, decision 2): the geometric closest approach `cpa` combined
/// with a homing error drawn from the seeker noise and the target's manoeuvre (load factor
/// `n_target`, g) against the load factor the missile still has (`n_missile`); then the effect:
/// against an aircraft, kill probability exp(-(miss/R)²) with R the lethal radius and damage up
/// to twice that radius; against a ship or ground target, a direct hit within `hit_radius`.
/// `noise_mul` scales the seeker noise (2 when homing on a jammer: angles only, lot P5.6).
/// `air` selects air-to-air combat. Air defence uses its own calibration in `endgame_for`.
/// `u1`, `u2` are uniform draws. Returns the miss distance and the outcome.
#[allow(clippy::too_many_arguments)]
pub fn endgame(cpa: f64, seeker: Option<SeekerKind>, noise_mul: f64, n_target: f64, n_missile: f64, lethal: f64, air: bool, hit_radius: f64, u1: f64, u2: f64) -> (f64, Outcome) {
    let engagement = if air { Engagement::AirToAir } else { Engagement::Surface };
    endgame_for(cpa, seeker, noise_mul, n_target, n_missile, lethal, engagement, hit_radius, u1, u2)
}

#[allow(clippy::too_many_arguments)]
fn endgame_for(cpa: f64, seeker: Option<SeekerKind>, noise_mul: f64, n_target: f64, n_missile: f64, lethal: f64, engagement: Engagement, hit_radius: f64, u1: f64, u2: f64) -> (f64, Outcome) {
    const TAU: f64 = 0.3;
    let agility = if n_missile > 0.0 { (3.0 * n_target / n_missile).max(1.0) } else { 10.0 };
    let divert = if seeker == Some(SeekerKind::HitToKill) { HTK_DIVERT } else { 1.0 };
    let noise = seeker_noise(seeker) * noise_mul;
    let manoeuvre = 1.25 * n_target * missile::G * TAU * TAU;
    let sigma = if engagement == Engagement::AirToAir && seeker == Some(SeekerKind::ActiveRadar) {
        AIR_RADAR_ERROR_SCALE * (noise + manoeuvre * agility.min(AIR_RADAR_AGILITY_CAP))
    } else {
        noise + manoeuvre * agility * agility * divert
    };
    let r = sigma * math::sqrt(-2.0 * math::ln(u1.max(1e-12)));
    let miss = math::sqrt(cpa * cpa + r * r);
    let out = if engagement != Engagement::Surface {
        let pk = math::exp(-(miss / lethal.max(0.5)) * (miss / lethal.max(0.5)));
        let pd = math::exp(-(miss / (2.0 * lethal.max(0.5))) * (miss / (2.0 * lethal.max(0.5))));
        if u2 < pk { Outcome::Killed } else if u2 < pd { Outcome::Damaged } else { Outcome::Unharmed }
    } else if miss <= hit_radius { Outcome::Impact } else { Outcome::Unharmed };
    (miss, out)
}

/// Half-size of a surface target counted as a direct hit (m): a ship's beam and superstructure,
/// a vehicle, an installation.
pub const HIT_RADIUS_SURFACE: f64 = 12.0;

/// Ship hull length-to-beam ratio taken for the hit test (warships 7 to 9; model ship-hit-v1).
pub const SHIP_LENGTH_BEAM: f64 = 8.0;

/// Radius within which a munition arriving on a ship strikes it (point 3.17, Test 1 Naval,
/// 02/12/2026; model ship-hit-v1): half the width of the hull seen across the munition's track,
/// the hull a rectangle of length L and beam L / 8 along the ship's heading. Broadside, half the
/// length; bow-on, half the beam; never less than the former fixed radius (12 m).
pub fn ship_hit_radius(length: f64, ship_hdg: f64, munition_hdg: f64) -> f64 {
    let a = munition_hdg - ship_hdg;
    let half = 0.5 * (length * math::sin(a).abs() + length / SHIP_LENGTH_BEAM * math::cos(a).abs());
    HIT_RADIUS_SURFACE.max(half)
}
pub const HIT_RADIUS_LAND: f64 = 5.0;

/// State of units hit (lot P5.5; the system-by-system model of P5.8 extends it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Harm { pub aborted: bool, pub hits: u32 }

#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Harms(pub BTreeMap<UnitId, Harm>);

/// Effects decided by the weapon step, applied to the units by `apply_effects` (same tick).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub(crate) struct PendingEffects(pub Vec<Hit>);

/// A hit to apply (lot P5.5, with what the damage model of P5.8 needs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hit {
    pub target: UnitId,
    pub outcome: Outcome,
    /// An anti-radiation burst inside the radar effect radius.
    pub radar_hit: bool,
    /// Explosive delivered (kg) and number of hits (gun bursts).
    pub explosive: f64,
    pub hits: u32,
    /// Direction the round came from, relative to the target's heading (rad), and whether it
    /// struck below the waterline (torpedo).
    pub rel: f64,
    pub below: bool,
    /// Damage points delivered and the weapon's kind (lot P5.8).
    pub damage: f64,
    pub kind: WeaponKind,
    /// Distance from the burst (m) and munition id, for indirect fire (lot P10.64).
    pub miss: f64,
    pub salt: u32,
}

/// Kind of homing seeker.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeekerKind { ActiveRadar, SemiActive, Infrared, Optical, AntiRadiation, Acoustic,
    /// Active radar (Ka band) of a hit-to-kill interceptor (lot M11, PAC-3 MSE): a radar seeker for
    /// the decoys and the warnings, homing precise enough to strike the target body.
    HitToKill }

/// A homing seeker: acquisition range against the reference target, half field of view.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Seeker { pub kind: SeekerKind, pub range: f64, pub half_fov: f64 }

/// P, 20 and 21/12/2026 (STORM hypothesis, flat rule): a guided missile fired at an air contact
/// by an aircraft, or by a ship or ground unit with a radar seeker (active, semi-active or
/// hit-to-kill), homes on the aircraft behind the contact and ends with `AIR_FLAT_PK` /
/// `AIR_FLAT_PD`, decoys, notch and manoeuvre included.
fn flat_rule(wm: &WeaponModel, shooter_domain: u8) -> bool {
    let Some(sk) = wm.seeker else { return false };
    shooter_domain == AIR || matches!(sk.kind, SeekerKind::ActiveRadar | SeekerKind::SemiActive | SeekerKind::HitToKill)
}

/// Registry 52.3 (gameplay simplification): whether a missile's interception of a munition uses
/// `AIR_MUNITION_PK`: a guided missile (with a seeker) fired by an aircraft (`shooter_domain`),
/// whose side still tracks the munition when it reaches it (`tracked`, the lock).
fn air_munition_rule(wm: &WeaponModel, shooter_domain: Option<u8>, tracked: bool) -> bool {
    wm.kind == WeaponKind::Missile && wm.seeker.is_some() && shooter_domain == Some(AIR) && tracked
}

/// Reference target of seeker ranges: 5 m² radar cross-section; infrared signature whose
/// clear-air detection range (imported signature) is 20 km.
pub const SEEKER_REF_RCS: f64 = 5.0;
pub const SEEKER_REF_IR: f64 = 20_000.0;
/// The seeker searches from this multiple of its acquisition range to the aim point.
pub const SEEKER_START: f64 = 1.2;

/// One launcher: a mount with one weapon type.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Launcher {
    /// Index in `WeaponModels`.
    pub weapon: u32,
    /// Rounds ready to fire, the most the mount holds ready, and rounds in the mount's reserve.
    pub ready: u32,
    pub capacity: u32,
    pub reserve: u32,
    /// Ticks between two rounds, and to bring one round from the reserve.
    pub cycle: u64,
    pub reload: u64,
    /// Arcs of fire (bit per 22.5° clockwise from the bow; all bits set = all round).
    pub arcs: u16,
    /// Earliest tick of the next round; tick at which the round being brought up is ready.
    pub next: Tick,
    pub loading: Option<Tick>,
    /// Salvo being fired.
    pub salvo: Option<Salvo>,
}

/// Rounds still to fire at an aim.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Salvo { pub aim: Aim, pub left: u32,
 /// True when the salvo was queued by automatic engagement.
    #[serde(default)]
    pub auto: bool
}

/// A magazine holding rounds of one weapon type for the launchers of the same weapon.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Store { pub weapon: u32, pub count: u32, pub cycle: u64 }

/// Everything a unit can fire.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Arsenal {
    pub launchers: Vec<Launcher>,
    pub stores: Vec<Store>,
    /// Fire-control channels for weapons that need one (illumination, command guidance).
    pub channels: u32,
}

/// Registry 46.1 (drop-tank-drag-v1, hypothesis H): extra parasite drag of one drop tank, as a
/// fraction of the clean aircraft's (a pair of 1 400 l tanks adds about a fifth to a fighter's
/// zero-lift drag).
pub const DROP_TANK_DRAG: f64 = 0.10;

/// Registry 46.1: the drop tanks fitted to an aircraft: fuel they hold full (kg), mass empty (kg)
/// and their number. A tank stays fitted in the arsenal; it is carried while the aircraft's fuel
/// is above its internal tanks (`motion::advance_air`).
pub fn drop_tanks(a: Option<&Arsenal>, models: &[WeaponModel]) -> (f64, f64, u32) {
    let Some(a) = a else { return (0.0, 0.0, 0) };
    let mut out = (0.0, 0.0, 0u32);
    let mut add = |w: u32, n: u32| if n > 0 && let Some(m) = models.get(w as usize).filter(|m| m.kind == WeaponKind::DropTank) {
        out.0 += m.cep[0] * f64::from(n); out.1 += m.cep[1] * f64::from(n); out.2 += n;
    };
    for l in &a.launchers { add(l.weapon, l.ready + l.reserve); }
    for s in &a.stores { add(s.weapon, s.count); }
    out
}

impl Arsenal {
    /// Rounds of a weapon left anywhere on the unit.
    pub fn rounds(&self, weapon: u32) -> u32 {
        self.launchers.iter().filter(|l| l.weapon == weapon).map(|l| l.ready + l.reserve + l.loading.is_some() as u32).sum::<u32>()
            + self.stores.iter().filter(|s| s.weapon == weapon).map(|s| s.count).sum::<u32>()
    }
	

    /// Rounds of `weapon` available to automatic offensive fire: 50 % of the
    /// current total, leaving at least one quarter as a self-defence reserve.
    pub fn auto_rounds(&self, weapon: u32) -> u32 {
        self.rounds(weapon).saturating_mul(2) / 4
    }

    /// Rounds already committed to automatic offensive salvoes of this weapon.
    ///
    /// Self-defence salvoes (`Aim::Munition`) are excluded: they may use the
    /// reserve.
    pub fn auto_allocated(&self, weapon: u32) -> u32 {
        self.launchers.iter()
            .filter(|l| l.weapon == weapon)
            .filter_map(|l| l.salvo)
            .filter(|s| s.auto && !matches!(s.aim, Aim::Munition(_)))
            .map(|s| s.left)
            .sum()
    }

    /// Rounds still available to automatic offensive fire for this weapon.
    pub fn auto_available(&self, weapon: u32) -> u32 {
        self.auto_rounds(weapon).saturating_sub(self.auto_allocated(weapon))
    }

		
	
}

/// What a munition is fired at.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Aim {
    /// A contact of the shooter's side picture (the normal case: the side fires at what it believes).
    Contact(u32),
    /// A unit, whatever the picture says (scripted tests and the scenario).
    Unit(UnitId),
    /// A fixed point (lat, lon in radians, altitude m).
    Point { lat: f64, lon: f64, alt: f64 },
    /// A munition in flight, seen by the side's radars (defence, lot P5.9).
    Munition(u32),
    /// A search zone for a loitering munition (lot P10.96): centre (rad) and radius (m). It circles
    /// there and strikes the best target its camera shows.
    Area { lat: f64, lon: f64, radius: f64 },
}

/// Loitering munitions (lot P10.96): weapon type → flight endurance (s), from the base.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Loiterers(pub BTreeMap<u32, f64>);

/// Height of the search circuit above the launch point (m): high enough for the camera to cover
/// the zone, low enough to tell a target (estimate, no published figure).
pub const LOITER_ALT: f64 = 500.0;
/// Bank angle in the circuit (rad): a standard 30° turn.
pub const LOITER_BANK: f64 = 30.0 * math::DEG;
/// Radius of the circuit, share of the zone's radius: it widens from the inner to the outer share
/// and back over `LOITER_SWEEP` seconds, so that the camera sweeps the whole zone.
pub const LOITER_ORBIT: (f64, f64) = (0.2, 0.9);
pub const LOITER_SWEEP: f64 = 480.0;
/// Range at which the operator tells a target on the video, share of the detection range (Johnson
/// criteria: recognition takes four resolved cycles across the target, detection one).
pub const LOITER_ID: f64 = 0.25;
/// Time the operator watches the zone once a first target shows before choosing (s, three
/// minutes: about one circuit); air defence or a radar is struck at once.
pub const LOITER_SURVEY: f64 = 180.0;
/// Radius of the zone the automatic engagement sends a loitering munition to search around a
/// contact (m).
pub const LOITER_AI_RADIUS: f64 = 1500.0;

/// A munition in flight.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Munition {
    pub id: u32,
    pub weapon: u32,
    pub shooter: UnitId,
    pub side: u8,
    pub aim: Aim,
    /// Domain index of the aim (air, surface, land, subsurface).
    pub domain: u8,
    pub lat: f64,
    pub lon: f64,
    pub alt: f64,
    pub hdg: f64,
    pub spd: f64,
    pub launched: Tick,
    /// Distance it can still fly (m).
    pub range_left: f64,
    /// Holds a fire-control channel of its shooter.
    pub channel: bool,
    /// Last aim point known (lat, lon, alt): flown to when the aim is lost.
    pub aim_point: (f64, f64, f64),
    /// Missile flight (lot P5.3): flight path angle (rad), time since launch or staging (s),
    /// sustainer impulse spent (N·s), and the line of sight of the previous step (unit vector
    /// east, north, up and range) for proportional navigation.
    pub gamma: f64,
    pub t_flight: f64,
    pub impulse: f64,
    pub los: Option<(f64, f64, f64, f64)>,
    /// Cruise altitude against a surface target: the profile's, or the launch altitude.
    pub cruise: f64,
    /// Unit the seeker is locked on (lot P5.4).
    pub lock: Option<UnitId>,
    /// Closest approach to the aim at arrival (m), set when the munition ends.
    pub miss: Option<f64>,
    /// Decoy the seeker has been drawn onto (lot P5.6); `lock` keeps the unit it was locked on.
    pub decoy: Option<u32>,
}

/// Why a munition ended without reaching a unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Loss {
    Missed, OutOfRange, Spent, Crashed, Decoyed, Intercepted,
    /// P32b: the assigned munition has already ended. Append only (save format 63).
    TargetGone,
}

/// Engagement log entry.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Event {
    Launch { t: Tick, munition: u32, shooter: UnitId, weapon: u32, aim: Aim },
    Arrival { t: Tick, munition: u32, target: UnitId, miss: f64 },
    Lost { t: Tick, munition: u32, why: Loss },
    /// The seeker locks on a unit, or loses its lock (lot P5.4).
    Lock { t: Tick, munition: u32, target: UnitId },
    LockLost { t: Tick, munition: u32 },
    /// Effect at the target (lot P5.5): `pok` was set when an imported kill probability decided it;
    /// always `None` since lot P10.10, kept so that older saves still read.
    Effect { t: Tick, munition: u32, target: UnitId, miss: f64, outcome: Outcome, pok: Option<f64>, hits: u32 },
    /// A unit releases a decoy; a seeker is drawn onto one (lot P5.6).
    Decoy { t: Tick, unit: UnitId, decoy: u32, kind: DecoyKind },
    Seduced { t: Tick, munition: u32, decoy: u32 },
    /// A system of a unit is put out of action or destroyed; a ship sinks or a unit is
    /// destroyed by its damage (lot P5.8).
    SystemHit { t: Tick, unit: UnitId, system: super::damage::SysKind, destroyed: bool },
    Sunk { t: Tick, unit: UnitId },
    /// An interceptor (missile or gun burst) reaches a munition: destroyed or missed (lot P5.9).
    Intercept { t: Tick, munition: u32, target: u32, miss: f64, kill: bool },
    /// A fire order refused by the rules of engagement.
    Refused { t: Tick, unit: UnitId, aim: Aim },
    /// Direct fire (lot P6.5): a round or missile leaves, with its chance of hitting.
    DirectShot { t: Tick, shot: u32, shooter: UnitId, target: UnitId, model: u32, round: super::combat::Round, p_hit: f64 },
    /// What it did on arrival (lot P6.6–P6.7).
    DirectResult { t: Tick, shot: u32, shooter: UnitId, target: UnitId, result: super::combat::HitResult },
    /// An indirect-fire burst (lot P10.64): what it did to a ground unit at `miss` metres.
    Blast { t: Tick, munition: u32, target: UnitId, miss: f64, effect: super::combat::Effect },
    /// An installation or a soft ground system is put out of action until `until`, or brought back
    /// into action (lot P10.92).
    OutOfAction { t: Tick, unit: UnitId, until: Tick },
    BackInAction { t: Tick, unit: UnitId },
    /// A contact-charge unit blows up against its target (lot P10.103 ter).
    Rammed { t: Tick, unit: UnitId, target: UnitId },
    /// Lot M11: a mine laid; a mine fires under a unit at `miss` metres (slant); a minehunter
    /// neutralises a mine.
    MineLaid { t: Tick, unit: UnitId, mine: u32 },
    MineFired { t: Tick, mine: u32, target: UnitId, miss: f64 },
    MineCleared { t: Tick, unit: UnitId, mine: u32 },
    /// Lot M12: a ship has replenished `kg` of fuel from a tanker.
    Replenished { t: Tick, unit: UnitId, tanker: UnitId, kg: f64 },
    /// Point 3.19 (Test 1 Naval, 02/12/2026): a fire order refused because the aim is outside the
    /// weapon's envelope (under its minimum range or beyond its maximum), told to the player.
    OutOfEnvelope { t: Tick, unit: UnitId, aim: Aim, weapon: u32, dist: f64, min: f64, max: f64 },
    /// Point 24.38: a side-scan sonar of `unit` has imaged a laid mine of another side (appended
    /// last to keep the encoding of the other variants).
    MineDetected { t: Tick, unit: UnitId, mine: u32 },
    /// Lot M30a (point 27.13): where a mine of `side` burst under `target` (rad), logged with
    /// `MineFired` (appended last to keep the encoding of the other variants).
    MineBurst { t: Tick, mine: u32, side: u8, target: UnitId, lat: f64, lon: f64 },
    /// Registry 26.18: a ship alongside a supply ship has received `rounds` rounds of `weapon`
    /// into one of its launchers (replenishment of munitions at sea; appended last).
    Rearmed { t: Tick, unit: UnitId, tanker: UnitId, weapon: u32, rounds: u32 },
    /// Lot P12.7 (registry 26.33 follow-up): the unit behind the contact a munition was launched
    /// at, and where it was (rad), as the launch saw them; logged right after its `Launch`, with
    /// geopolitics on only. The escalation check reads it rather than the contact's source a
    /// second later, which the fusion may have moved to a neighbour (appended last).
    Aimed { t: Tick, munition: u32, shooter: UnitId, target: UnitId, lat: f64, lon: f64 },
    /// Lot P20: a unit boards a carrier, is set down or dropped by it, is lost with it or comes
    /// out of its wreck; or a carrier finds no land to set down on (`unit` is then the carrier).
    /// Appended last.
    Carry { t: Tick, unit: UnitId, carrier: UnitId, what: super::transport::CarryEvent },
    /// Registry 24.20: the result of an ordered FPV attack. Appended for save compatibility.
    Fpv { t: Tick, unit: UnitId, target: UnitId, success: bool },
    /// Registry 24.20: an FPV drone found nothing left at the contact; its order ends, it is kept.
    FpvGone { t: Tick, unit: UnitId },
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WeaponModels(pub Vec<WeaponModel>);

#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Arsenals(pub BTreeMap<UnitId, Arsenal>);

#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Munitions { pub live: BTreeMap<u32, Munition>, pub next_id: u32, pub decoys: BTreeMap<u32, Decoy>, pub next_decoy: u32 }

#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EngageLog(pub Vec<Event>);

/// An air-defence battery (lot P6.8, decision 9 of lot P6): launchers, fire-control radars and
/// a command post fighting as one. A launcher fires a weapon that needs a fire-control channel
/// only through the battery, whose channels are those of its living members while one of them
/// has an air radar on; missiles that guide themselves (infrared, active radar) fire freely.
/// While the command post lives (or when none is named) the side shares out its targets; once
/// it is destroyed each battery picks its own, and several may fire at the same aircraft.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Battery { pub name: String, pub cp: Option<UnitId>, pub members: Vec<UnitId> }

#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Batteries(pub Vec<Battery>);

/// Who holds the fire-control channels a unit fires through: itself, or its battery.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Pool { Unit(UnitId), Battery(u32) }

/// Channel pools and target-sharing groups (lot P6.8).
pub(crate) struct Pools { of: BTreeMap<UnitId, u32>, cap: BTreeMap<u32, u32>, group: BTreeMap<UnitId, u32>, pub held: BTreeMap<Pool, u32> }

impl Pools {
    pub(crate) fn new(bats: &Batteries, arsenals: &Arsenals, units: &BTreeMap<UnitId, &Unit>, fits: &sense::Fits, smodels: &sense::SensorModels, mun: &Munitions) -> Pools {
        let mut p = Pools { of: BTreeMap::new(), cap: BTreeMap::new(), group: BTreeMap::new(), held: BTreeMap::new() };
        let alive = |id: &UnitId| units.get(id).is_some_and(|u| u.alive);
        for (b, bat) in bats.0.iter().enumerate() {
            let b = b as u32;
            let radar = bat.members.iter().filter(|id| alive(id)).any(|id| fits.0.get(id).is_some_and(|fs| fs.iter().any(|f| f.on
                && smodels.0.get(f.model as usize).is_some_and(|m| m.kind == sense::SensorKind::Radar && m.domains & AIR != 0))));
            let cap = if radar { bat.members.iter().filter(|id| alive(id)).map(|id| arsenals.0.get(id).map_or(0, |a| a.channels)).sum() } else { 0 };
            p.cap.insert(b, cap);
            let shared = bat.cp.is_none_or(|cp| alive(&cp));
            for &id in &bat.members {
                p.of.entry(id).or_insert(b);
                if !shared { p.group.entry(id).or_insert(b + 1); }
            }
        }
        for m in mun.live.values().filter(|m| m.channel) { *p.held.entry(p.pool(m.shooter)).or_default() += 1; }
        p
    }
    pub(crate) fn pool(&self, id: UnitId) -> Pool { self.of.get(&id).map_or(Pool::Unit(id), |&b| Pool::Battery(b)) }
    /// Channels of the pool a unit fires through.
    pub(crate) fn cap(&self, id: UnitId, own: u32) -> u32 { self.of.get(&id).map_or(own, |b| self.cap.get(b).copied().unwrap_or(0)) }
    pub(crate) fn free(&self, id: UnitId, own: u32) -> bool { self.held.get(&self.pool(id)).copied().unwrap_or(0) < self.cap(id, own) }
    pub(crate) fn take(&mut self, id: UnitId) { *self.held.entry(self.pool(id)).or_default() += 1; }
    /// Target-sharing group: 0 for the whole side, else a battery on its own.
    pub(crate) fn group(&self, id: UnitId) -> u32 { self.group.get(&id).copied().unwrap_or(0) }
}

impl EngageLog {
    pub(crate) fn push(&mut self, e: Event) {
        self.0.push(e);
        if self.0.len() > LOG_MAX { let n = self.0.len() - LOG_MAX; self.0.drain(..n); }
    }
}

/// Position, altitude and domain bits of an aim as the shooter's side sees it at `t`.
/// Position of the munitions in flight (lat, lon, alt, heading, speed, flight path angle).
pub(crate) type MunPos = BTreeMap<u32, (f64, f64, f64, f64, f64, f64)>;

fn mun_positions(mun: &Munitions) -> MunPos { mun.live.values().map(|m| (m.id, (m.lat, m.lon, m.alt, m.hdg, m.spd, m.gamma))).collect() }

fn aim_point(aim: Aim, side: u8, units: &BTreeMap<UnitId, &Unit>, pics: &Pictures, t: Tick, mpos: &MunPos, threats: &sense::Threats) -> Option<(f64, f64, f64, u8)> {
    match aim {
        Aim::Munition(id) => if threats.seen(side, id, t) { mpos.get(&id).map(|p| (p.0, p.1, p.2, AIR)) } else { None },
        Aim::Unit(id) => units.get(&id).filter(|u| u.alive).map(|u| (u.lat, u.lon, u.alt, sense::domain_of(u))),
        Aim::Point { lat, lon, alt } => Some((lat, lon, alt, if alt < 0.0 { SUBSURFACE } else if alt > 50.0 { AIR } else { SURFACE | LAND })),
        Aim::Area { lat, lon, .. } => Some((lat, lon, 0.0, SURFACE | LAND)),
        Aim::Contact(c) => {
            let tr = pics.0.get(&side)?.tracks.get(&c)?;
            if !tr.solved { return None; }
            // Dead reckoning from the last update.
            let dt = t.0.saturating_sub(tr.last.0) as f64 * crate::time::TICK_S;
            let (n, e) = (tr.vn * dt, tr.ve * dt);
            let (la, lo) = super::motion::destination(tr.lat, tr.lon, math::atan2(e, n), math::sqrt(n * n + e * e));
            Some((la, lo, tr.alt, if tr.domain != 0 { tr.domain } else { tr.sensed }))
        }
    }
}

/// Point 7.2: whether the aircraft that fired a radar-guided air-to-air missile still supports it
/// (its radar holds the target, `airtactics::supported_by`); a shooter that is no aircraft always
/// does (as before). The target is the unit behind the aim (physics: where the radar points).
fn airborne_support(m: &Munition, units: &BTreeMap<UnitId, &Unit>, pics: &Pictures, fits: &sense::Fits, smodels: &sense::SensorModels) -> bool {
    let Some(s) = units.get(&m.shooter).copied().filter(|s| s.alive) else { return false };
    if !matches!(s.motion, super::Motion::Air(_)) { return true; }
    let target = match m.aim {
        Aim::Unit(id) => units.get(&id).copied(),
        Aim::Contact(c) => pics.0.get(&m.side).and_then(|p| p.tracks.get(&c)).and_then(|tr| units.get(&tr.src).copied()),
        _ => return true,
    };
    match target {
        Some(u) => super::airtactics::supported_by(s, fits, smodels, u.lat, u.lon, u.alt, Some((u.spd, u.hdg))),
        None => { let (la, lo, al) = m.aim_point; super::airtactics::supported_by(s, fits, smodels, la, lo, al, None) }
    }
}

/// Lot P12.7: whether a round of `u` at `aim` leaving now stays under its side's allowed level,
/// the target judged as `geopol::Engine::run_geo_acts` judges the shot (the unit behind a
/// contact where it truly is, else the point aimed at). Defence against munitions always.
fn geo_launch_ok(caps: &super::geopol::Caps, u: &Unit, aim: Aim, units: &BTreeMap<UnitId, &Unit>, pics: &Pictures, t: Tick) -> bool {
    let (target, la, lo) = match aim {
        Aim::Munition(_) => return true,
        Aim::Contact(c) => match pics.0.get(&u.side).and_then(|p| p.tracks.get(&c)) {
            Some(tr) => (units.get(&tr.src).copied(), tr.lat, tr.lon),
            None => return true,
        },
        Aim::Unit(id) => match units.get(&id).copied() {
            Some(x) => (Some(x), x.lat, x.lon),
            None => return true,
        },
        Aim::Point { lat, lon, .. } | Aim::Area { lat, lon, .. } => (None, lat, lon),
    };
    caps.auto_ok(u, target, la, lo, t)
}

/// Lot P12.7: with geopolitics on, the unit behind the contact a munition is launched at and its
/// position, as `geo_launch_ok` judged them, logged for the escalation check (`Event::Aimed`).
fn geo_aimed(geo: &super::geopol::Geopolitics, t: Tick, munition: u32, u: &Unit, aim: Aim, units: &BTreeMap<UnitId, &Unit>, pics: &Pictures) -> Option<Event> {
    let Aim::Contact(c) = aim else { return None };
    if !geo.enabled { return None; }
    let tr = pics.0.get(&u.side).and_then(|p| p.tracks.get(&c))?;
    let x = units.get(&tr.src)?;
    Some(Event::Aimed { t, munition, shooter: u.id, target: x.id, lat: x.lat, lon: x.lon })
}

fn in_arcs(arcs: u16, shooter: &Unit, brg: f64) -> bool {
    if arcs == u16::MAX { return true; }
    let rel = math::wrap_tau(brg - shooter.hdg);
    let sector = ((rel / (math::TAU / 16.0)) as u32).min(15);
    arcs & (1 << sector) != 0
}

/// Both views of a vehicle mount carry the same catalogue name. Check the
/// direct-fire class on this vehicle only, never a substring or a burst size.
pub(super) fn tank_mg(unit: UnitId, w: &WeaponModel, vehicles: &super::combat::Vehicles, direct: &super::combat::DirectModels) -> bool {
    use super::combat::{DKind, VClass};
    w.kind == WeaponKind::Gun && vehicles.0.get(&unit).is_some_and(|v| {
        matches!(v.class, VClass::Tank { .. }) && v.guns.iter().any(|g| direct.0.get(g.model as usize)
            .is_some_and(|d| d.kind == DKind::MachineGun && d.name == w.name))
    })
}

/// P29: the P28 tank burst limit includes height, even for an aircraft
/// directly above the vehicle. Other weapons retain their own range rules.
fn burst_distance(horizontal: f64, dz: f64) -> f64 {
    math::sqrt(horizontal * horizontal + dz * dz)
}

/// P47 game rule: ground air-defence guns use a close engagement band and pause between bursts.
const GROUND_AA_CYCLE: u64 = 500;
fn ground_aa_range(shooter: &Unit, w: &WeaponModel, vehicles: &super::combat::Vehicles,
                   direct: &super::combat::DirectModels) -> Option<f64> {
    (sense::domain_of(shooter) == LAND && w.kind == WeaponKind::Gun && w.kin.is_none()
        && !tank_mg(shooter.id, w, vehicles, direct)).then(|| w.range_max[0].min(2.0 * support::CLOSE))
}

/// Check a fire order and queue its salvo; false when it cannot be fired (journaled anyway).
pub(crate) fn accept_fire(world: &mut World, unit: UnitId, launcher: u16, aim: Aim, salvo: u32) -> bool {
    let t = world.resource::<Clock>().tick;
    let units: Vec<Unit> = world.query::<&Unit>().iter(world).copied().collect();
    let map: BTreeMap<UnitId, &Unit> = units.iter().map(|u| (u.id, u)).collect();
    let Some(shooter) = map.get(&unit).copied() else { return false };
    // Point 26.33: neutral units do not fire.
    if !shooter.alive || salvo == 0 || shooter.neutral() { return false; }
    let Some(arsenal) = world.resource::<Arsenals>().0.get(&unit) else { return false };
    let Some(l) = arsenal.launchers.get(launcher as usize).copied() else { return false };
    if arsenal.rounds(l.weapon) == 0 { return false; }
    let Some(m) = world.resource::<WeaponModels>().0.get(l.weapon as usize) else { return false };
    if m.kind == WeaponKind::Fpv { return false; }
    if matches!(aim, Aim::Munition(_)) && tank_mg(unit, m, world.resource(), world.resource()) { return false; }
    // Rules of engagement: none under hold, identified hostile contacts only under tight;
    // self-defence against munitions always (lot P5.9).
    let ext = world.resource::<RoeExt>();
    let track = |c: u32| world.resource::<Pictures>().0.get(&shooter.side).and_then(|p| p.tracks.get(&c));
    // F-34: in a zone of engagement of the side, its rules (unless the unit has its own).
    let level = match aim {
        Aim::Contact(c) if !ext.zones.is_empty() => {
            let roe = world.resource::<Roe>();
            match track(c) {
                Some(tr) => roe.own(shooter, &DomainRoe::default(), 0).or_else(|| ext.zone_level(shooter.side, tr.lat, tr.lon)).unwrap_or_else(|| roe.of(shooter, world.resource::<Doctrine>())),
                None => roe.of(shooter, world.resource::<Doctrine>()),
            }
        }
        _ => world.resource::<Roe>().of(shooter, world.resource::<Doctrine>()),
    };
    let allowed = match (aim, level) {
        (Aim::Munition(_), _) => true,
        (Aim::Contact(_), RoeLevel::Hold) => false,
        // Lot P10.109: or an air contact held by radar that does not answer the IFF (iff-v1).
        // F-34: or a contact the player set hostile.
        (Aim::Contact(c), RoeLevel::Tight) => ext.posture(shooter.side, c) == Some(Posture::Hostile) || track(c)
            .is_some_and(|tr| tr.class == sense::Class::Identified || sense::iff_hostile(tr, t)),
        _ => true,
    };
    if !allowed { world.resource_mut::<EngageLog>().push(Event::Refused { t, unit, aim }); return false; }
    // Lot P10.96: only a loitering munition is sent to search a zone.
    if matches!(aim, Aim::Area { .. }) && !world.resource::<Loiterers>().0.contains_key(&l.weapon) { return false; }
    let mpos = mun_positions(world.resource::<Munitions>());
    let Some((la, lo, al, dom)) = aim_point(aim, shooter.side, &map, world.resource::<Pictures>(), t, &mpos, world.resource::<sense::Threats>()) else { return false };
    let Some(d) = domain_for(dom, m) else { return false };
    let (dist, brg) = super::motion::distance_bearing(shooter.lat, shooter.lon, la, lo);
    if m.range_max[d] <= 0.0 || !in_arcs(l.arcs, shooter, brg) { return false; }
    let (dist, max) = if d == 0 && tank_mg(unit, m, world.resource(), world.resource()) {
        (burst_distance(dist, al - shooter.alt), m.range_max[d].min(support::MG_LIMIT))
    } else if d == 0 && let Some(max) = ground_aa_range(shooter, m, world.resource(), world.resource()) {
        (burst_distance(dist, al - shooter.alt), max)
    } else { (dist, m.range_max[d]) };
    if dist > max || dist < m.range_min[d] {
        let min = m.range_min[d];
        world.resource_mut::<EngageLog>().push(Event::OutOfEnvelope { t, unit, aim, weapon: l.weapon, dist, min, max });
        return false;
    }
    if let Some(l) = world.resource_mut::<Arsenals>().0.get_mut(&unit).and_then(|a| a.launchers.get_mut(launcher as usize)) {
		l.salvo = Some(Salvo { aim, left: salvo, auto: false });
    }
    true
}

/// STORM game rule: a bomb waits until the aircraft reaches this share of the assigned altitude.
const BOMB_RELEASE_ALTITUDE_SHARE: f64 = 0.90;

fn below_bomb_release_altitude(u: &Unit, plans: &super::missions::Plans) -> bool {
    use super::missions::{MissionKind, MissionState};

    sense::domain_of(u) == AIR
        && plans.assigned.get(&u.id).and_then(|id| plans.missions.get(id)).is_some_and(|mission| {
            mission.state == MissionState::Active
                && matches!(mission.kind, MissionKind::Strike { alt, .. } | MissionKind::Sead { alt, .. }
                    if u.alt < alt * BOMB_RELEASE_ALTITUDE_SHARE)
        })
}

fn note_bomb_release_wait(notes: &mut super::ai::AiData, tick: Tick, u: &Unit) {
    use super::ai::{Decision, Level};

    let text = format!("@air.release_wait|{}", u.id.0);
    // A queued order is checked at 10 Hz. Use the existing decision log to rate-limit reminders.
    if notes.log.iter().rev().take_while(|d| tick.0.saturating_sub(d.tick.0) < 3000)
        .any(|d| d.side == u.side && d.text == text) { return; }
    notes.log.push(Decision { tick, side: u.side, level: Level::Tactical, text });
}

/// 10 Hz step: reloads, launches, munition flight and arrivals.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn step(q: Query<&Unit, Without<super::transport::Aboard>>, clock: Res<Clock>, models: Res<WeaponModels>, pics: Res<Pictures>,
                   sigs: Res<sense::Signatures>, fits: Res<sense::Fits>, smodels: Res<sense::SensorModels>, air: Res<super::AirModels>,
                   jammers: Res<sense::Jammers>, acoustics: Res<sense::Acoustics>, epoch: Res<super::Epoch>, (threats, bats, comms, structs, loiter, vehicles, hulls, (gjam, ggrid, gspace, seas), (geo, geogrid, plans, emp, land, memo, mut notes, direct_models, mut launch_notes, laser, attacks)): (Res<sense::Threats>, Res<Batteries>, Res<super::comms::Comms>, Res<super::damage::Structures>, Res<Loiterers>, Res<super::combat::Vehicles>, Res<super::damage::Hulls>, (Res<super::gnss::GnssJam>, Res<super::gnss::GnssGrid>, Res<super::space::Space>, Res<super::SeaModels>), (Res<super::geopol::Geopolitics>, Res<super::geopol::GeoGrid>, Res<super::missions::Plans>, Res<super::emplace::Emplacement>, Res<super::LandData>, Res<sense::LosMemo>, ResMut<super::ai::AiData>, Res<super::combat::DirectModels>, ResMut<LaunchNotes>, Res<support::LaserFlags>, Res<Attacks>)), mut arsenals: ResMut<Arsenals>, mut mun: ResMut<Munitions>, mut log: ResMut<EngageLog>, mut pending: ResMut<PendingEffects>) {
    let t = clock.tick;
    // Nothing to do (the usual case outside combat): no round in flight, no salvo, nothing to reload.
    let busy = !mun.live.is_empty() || !mun.decoys.is_empty() || arsenals.0.values().any(|a| a.launchers.iter().any(|l| l.salvo.is_some() || l.loading.is_some()
        || (l.ready < l.capacity && (l.reserve > 0 || a.stores.iter().any(|s| s.weapon == l.weapon && s.count > 0)))));
    if !busy { return; }
    let units: BTreeMap<UnitId, &Unit> = q.iter().map(|u| (u.id, u)).collect();
    let markers = support::Markers { laser: &laser, fits: &fits, models: &smodels, land: land.0.as_ref(), memo: &memo };
    let mark = |shooter: UnitId, aim: Aim| {
        let source = *units.get(&shooter)?;
        let side = source.side;
        let target = match aim {
            Aim::Unit(id) => units.get(&id)?,
            Aim::Contact(c) => units.get(&pics.0.get(&side)?.tracks.get(&c)?.src)?,
            _ => return None,
        };
        if !target.alive { return None; }
        let night = support::dark(&epoch, t, target.lat, target.lon);
        markers.provider(units.values().copied(), source, support::Mark::Endpoint(target), night).map(|id| (id, night))
    };
    // Footprint of an installation (lot P10.92): a munition arriving anywhere on it strikes it.
    let footprint = |id: UnitId| structs.rules.get(&id).filter(|r| r.function != super::damage::Function::GroundSystem).map_or(0.0, |r| r.radius);
    let mpos = mun_positions(&mun);
    // Channels held by munitions in flight, per shooter or battery.
    let mut pools = Pools::new(&bats, &arsenals, &units, &fits, &smodels, &mun);
    // Lot P12.7: the escalation caps, checked again for each round of a salvo of the AI.
    let caps = super::geopol::Caps { g: &geo, grid: geogrid.0.as_deref(), plans: &plans, st: &structs };

    // Launchers, in (unit, launcher) order.
    let ids: Vec<UnitId> = arsenals.0.keys().copied().collect();
    for id in ids {
        let Some(u) = units.get(&id).copied() else { continue };
        let a = arsenals.0.get_mut(&id).expect("key just read");
        if !u.alive { for l in a.launchers.iter_mut() { l.salvo = None; } continue; }
        for li in 0..a.launchers.len() {
            let w = a.launchers[li].weapon;
            // Bring one round up from the mount's reserve, else from a magazine of the same weapon;
            // it is ready after the reload (or magazine transfer) time.
            let l = a.launchers[li];
            match l.loading {
                Some(at) if t >= at => { let l = &mut a.launchers[li]; l.ready += 1; l.loading = None; }
                None if l.ready < l.capacity => {
                    if l.reserve > 0 {
                        let l = &mut a.launchers[li];
                        l.reserve -= 1; l.loading = Some(Tick(t.0 + l.reload.max(1)));
                    } else if let Some(s) = a.stores.iter_mut().find(|s| s.weapon == w && s.count > 0) {
                        s.count -= 1;
                        let at = Tick(t.0 + s.cycle.max(1));
                        a.launchers[li].loading = Some(at);
                    }
                }
                _ => {}
            }
            let l = a.launchers[li];
            let Some(sv) = l.salvo else { continue };
            if l.ready == 0 || t < l.next { continue; }
            // Lot P12.7: the AI's fire never oversteps its side's allowed level. The level was
            // checked when the salvo was committed; a target that has since crossed into a zone
            // needing a higher level (a ground unit over the border) ends the salvo.
            if caps.ai_side(u.side) && !geo_launch_ok(&caps, u, sv.aim, &units, &pics, t) { a.launchers[li].salvo = None; continue; }
            let Some(m) = models.0.get(w as usize) else { a.launchers[li].salvo = None; continue };
            // Lot M31d (point 26.22): field and rocket artillery fires standing and set up (the salvo waits).
            if super::emplace::artillery_weapon(m) && matches!(u.motion, super::Motion::Ground(_)) && (!emp.ready(id) || u.spd > super::emplace::MOVING) { continue; }
            if m.needs_channel && !pools.free(id, a.channels) { continue; }
            let Some((la, lo, al, dom)) = aim_point(sv.aim, u.side, &units, &pics, t, &mpos, &threats) else { a.launchers[li].salvo = None; continue };
            let Some(d) = domain_for(dom, m) else { a.launchers[li].salvo = None; continue };
            let (dist0, brg) = super::motion::distance_bearing(u.lat, u.lon, la, lo);
            let aa_range = if d == 0 { ground_aa_range(u, m, &vehicles, &direct_models) } else { None };
            if let Some(max) = aa_range {
                let actual = match sv.aim {
                    Aim::Contact(c) => pics.0.get(&u.side).and_then(|p| p.tracks.get(&c))
                        .and_then(|tr| units.get(&tr.src)).copied(),
                    _ => None,
                };
                if burst_distance(dist0, al - u.alt) > max || actual.is_some_and(|target| {
                    let dist = super::motion::distance(u.lat, u.lon, target.lat, target.lon);
                    !target.alive || burst_distance(dist, target.alt - u.alt) > max
                }) {
                    a.launchers[li].salvo = None;
                    continue;
                }
            }
            // P33 (H): resolve the whole automatic close pass in this step.
            // No projectile or extra state survives the burst.
            if sv.auto && d == 0 && m.kind == WeaponKind::Gun && sv.left == support::BURST
                && sense::domain_of(u) == AIR && support::fighter_gun(a, &models) == Some(li) {
                let l = &mut a.launchers[li];
                l.salvo = None;
                let slow = match sv.aim {
                    Aim::Unit(x) => units.get(&x).is_some_and(|o| o.spd < support::SLOW_AIR),
                    Aim::Munition(x) => mun.live.get(&x).is_some_and(|o| o.spd < support::SLOW_AIR),
                    _ => false,
                };
                if !slow || burst_distance(dist0, al - u.alt) > support::LOW_PASS { continue; }
                let mid = mun.next_id;
                mun.next_id += 1;
                l.ready -= support::BURST;
                l.next = Tick(t.0 + l.cycle.max(100));
                support::note(&mut notes, t, u, "burst", &m.name);
                log.push(Event::Launch { t, munition: mid, shooter: id, weapon: w, aim: sv.aim });
                if let Some(ev) = geo_aimed(&geo, t, mid, u, sv.aim, &units, &pics) { log.push(ev); }
                let p = support::AIR_BURST_CHANCE * if support::dark(&epoch, t, la, lo) { support::DARK_SHARE } else { 1.0 };
                let kill = crate::rng::uniform(clock.seed, crate::rng::Stream::AirBurst, mid as u64, id.0 as u64, 0) < p;
                match sv.aim {
                    Aim::Munition(target) => {
                        log.push(Event::Intercept { t, munition: mid, target, miss: 0.0, kill });
                        if kill {
                            mun.live.remove(&target);
                            log.push(Event::Lost { t, munition: target, why: Loss::Intercepted });
                        }
                    }
                    Aim::Unit(target) => {
                        let outcome = if kill { Outcome::Killed } else { Outcome::Unharmed };
                        log.push(Event::Arrival { t, munition: mid, target, miss: 0.0 });
                        log.push(Event::Effect { t, munition: mid, target, miss: 0.0, outcome, pok: None, hits: u32::from(kill) });
                        if kill {
                            pending.0.push(Hit { target, outcome, radar_hit: false, explosive: 0.0, hits: 1,
                                rel: 0.0, below: false, damage: 0.0, kind: m.kind, miss: 0.0, salt: mid });
                        }
                    }
                    _ => unreachable!(),
                }
                continue;
            }
            // P, 20/12/2026 (TA-02): a round without a flight model (gun, placeholder weapon) is not
            // fired at an aim already beyond its range: the rest of a gun salvo went on after the
            // target had flown out of reach (three 30 mm rounds lost out of range).
            if m.kin.is_none() && m.torpedo.is_none() && m.kind != WeaponKind::Indirect && !loiter.0.contains_key(&w) && dist0 > m.range_max[d] {
                a.launchers[li].salvo = None;
                continue;
            }
            if m.kind == WeaponKind::Bomb && below_bomb_release_altitude(u, &plans) {
                if !sv.auto || matches!(sv.aim, Aim::Contact(c) if attacks.0.get(&id) == Some(&c)) {
                    note_bomb_release_wait(&mut notes, t, u);
                }
                continue;
            }
            // Lot P10.93: a free-fall bomb is released only once its arc reaches the aim from the
            // aircraft's height and speed: the salvo waits (it fell 1.5 km short of a battery when
            // dropped as soon as ordered).
            if let Some(p) = &m.kin && missile::is_faller(p) && sense::domain_of(u) == AIR {
                let st = missile::State { v: u.spd, gamma: 0.0, psi: brg, h: u.alt, t: 0.0, impulse: 0.0 };
                if missile::fall_range(p, &st, al.max(0.0)) < dist0 { continue; }
            }
            let burst = d == 2 && m.kind == WeaponKind::Gun && sense::domain_of(u) == AIR;
            if burst && (u.alt - al > support::LOW_PASS || l.ready < support::BURST)
                || d == 0 && tank_mg(id, m, &vehicles, &direct_models) && burst_distance(dist0, al - u.alt) > support::MG_LIMIT.min(m.range_max[d]) {
                a.launchers[li].salvo = None;
                continue;
            }
            if d == 2 && laser.weapon(w, &m.name) {
                let Some((provider, night)) = mark(u.id, sv.aim) else {
                    support::note(&mut notes, t, u, "blocked", &m.name);
                    a.launchers[li].salvo = None;
                    continue;
                };
                support::note(&mut notes, t, u, if night { "thermal" } else { "mark" }, &provider.0.to_string());
            }
            if burst { support::note(&mut notes, t, u, "burst", &m.name); }
            let mid = mun.next_id;
            mun.next_id += 1;
            let alt = if m.kind == WeaponKind::Torpedo { u.alt.min(-5.0) } else if m.kin.is_some() { u.alt.max(10.0) } else { u.alt };
            // Indirect fire (lot P10.64): a lob to the point the aim was at when fired.
            if m.kind == WeaponKind::Indirect {
                let d0 = super::motion::distance(u.lat, u.lon, la, lo);
                let (theta, tof, _) = lob(d0, m.range_max[d]);
                mun.live.insert(mid, Munition { id: mid, weapon: w, shooter: id, side: u.side, aim: sv.aim, domain: d as u8,
                    lat: u.lat, lon: u.lon, alt, hdg: brg, spd: d0 / tof.max(DT), launched: t, range_left: d0,
                    channel: false, aim_point: (la, lo, al), gamma: theta, t_flight: 0.0, impulse: d0, los: None,
                    cruise: alt, lock: None, miss: None, decoy: None });
                log.push(Event::Launch { t, munition: mid, shooter: id, weapon: w, aim: sv.aim });
                if let Some(ev) = geo_aimed(&geo, t, mid, u, sv.aim, &units, &pics) { log.push(ev); }
                let l = &mut a.launchers[li];
                l.ready -= 1;
                l.next = Tick(t.0 + l.cycle.max(1));
                l.salvo = if sv.left > 1 { Some(Salvo { aim: sv.aim, left: sv.left - 1, auto: false }) } else { None };
                continue;
            }
            // Missiles leave at the launcher's speed (aircraft) or from rest, climbing out of a
            // surface launcher; the placeholder weapons fly at their constant speed.
            let airborne = sense::domain_of(u) == AIR;
            let (spd, gamma) = match &m.kin {
                // A glide bomb dropped slower than it can fly (from a slow drone) falls away nose down
                // to gather speed (lot P10.92): level, the model held its height and it stalled.
                Some(p) if airborne && missile::is_glider(p) && !missile::is_faller(p) && u.spd < p.v_min => (u.spd, -0.5),
                Some(_) if airborne => (u.spd, 0.0),
                Some(_) => (0.0, if d == 0 { 0.6 } else { 0.3 }),
                None => (m.speed, 0.0),
            };
            let (spd, run) = match m.torpedo {
                Some(tr) => { let dd = super::motion::distance(u.lat, u.lon, la, lo); tr.choose(dd) }
                None => (spd, m.range_max[d]),
            };
            // Lot P10.96: a loitering munition leaves its catapult at its cruise speed and may fly
            // its whole endurance (distance flown at that speed).
            let loiters = loiter.0.get(&w).copied();
            let (spd, gamma, run) = match loiters { Some(e) => (m.speed.max(spd), 0.0, e * m.speed), None => (spd, gamma, run) };
            mun.live.insert(mid, Munition { id: mid, weapon: w, shooter: id, side: u.side, aim: sv.aim, domain: d as u8,
                lat: u.lat, lon: u.lon, alt, hdg: brg, spd, launched: t, range_left: run,
                channel: m.needs_channel, aim_point: (la, lo, al), gamma, t_flight: 0.0, impulse: 0.0, los: None,
                cruise: if loiters.is_some() { u.alt.max(0.0) + LOITER_ALT } else if m.profile.cruise_alt > 0.0 { m.profile.cruise_alt } else { alt }, lock: None, miss: None, decoy: None });
            if m.needs_channel { pools.take(id); }
            log.push(Event::Launch { t, munition: mid, shooter: id, weapon: w, aim: sv.aim });
            // Registry 50.3: the geometry of the shot, for the session log only.
            let behind = match sv.aim {
                Aim::Unit(x) => units.get(&x).copied(),
                Aim::Contact(c) => pics.0.get(&u.side).and_then(|p| p.tracks.get(&c)).and_then(|tr| units.get(&tr.src).copied()),
                _ => None,
            };
            if let Some(o) = behind {
                let (dh, b) = super::motion::distance_bearing(u.lat, u.lon, o.lat, o.lon);
                launch_notes.0.insert(mid, LaunchNote { range: dh, shooter_alt: u.alt, shooter_spd: u.spd, target_alt: o.alt, closing: o.spd * math::cos(o.hdg - b - math::PI) });
                while launch_notes.0.len() > LAUNCH_NOTES { launch_notes.0.pop_first(); }
            }
            if let Some(ev) = geo_aimed(&geo, t, mid, u, sv.aim, &units, &pics) { log.push(ev); }
            let l = &mut a.launchers[li];
            l.ready -= if burst { support::BURST } else { 1 };
            l.next = Tick(t.0 + if burst { l.cycle.max(100) } else if aa_range.is_some() { l.cycle.max(GROUND_AA_CYCLE) } else { l.cycle.max(1) });
            l.salvo = if !burst && sv.left > 1 { Some(Salvo { aim: sv.aim, left: sv.left - 1, auto: sv.auto }) } else { None };
        }
    }

    // Decoys (lot P5.6): expire, follow their tug, fall; then the threatened units release more.
    mun.decoys.retain(|_, d| {
        let age = t.0.saturating_sub(d.born.0) as f64 * crate::time::TICK_S;
        age < d.life && (d.kind != DecoyKind::Towed || units.get(&d.owner).is_some_and(|u| u.alive))
    });
    for d in mun.decoys.values_mut() {
        match d.kind {
            DecoyKind::Towed => if let Some(u) = units.get(&d.owner) {
                let (la, lo) = super::motion::destination(u.lat, u.lon, u.hdg + math::PI, TOW_LENGTH);
                (d.lat, d.lon, d.alt) = (la, lo, u.alt);
            },
            DecoyKind::Flare => d.alt = (d.alt - 15.0 * DT).max(0.0),
            _ => {}
        }
    }
    dispense(t, &units, &models, &mut arsenals, &mut mun, &mut log);

    // Munitions, in id order.
    let mut ended: Vec<(u32, Result<(), Loss>)> = Vec::new();
    let mut seeker_events = Vec::new();
    let month = crate::acoustic::month_of(epoch.unix_start + t.0 as f64 * crate::time::TICK_S);
    let env = SeekerEnv { units: &units, sigs: &sigs, fits: &fits, smodels: &smodels, seed: clock.seed, acoustics: &acoustics, month, air: &air.0 };
    let mun_decoys = mun.decoys.clone();
    for (&mid, m) in mun.live.iter_mut() {
        let Some(wm) = models.0.get(m.weapon as usize) else { ended.push((mid, Err(Loss::Missed))); continue };
        // P29: a stale contact number is not evidence that the carrier
        // disappeared. Sample coverage at the last known aim until arrival.
        if m.domain == 2 && t.every(100) && t != m.launched && laser.weapon(m.weapon, &wm.name)
            && let Some(u) = units.get(&m.shooter) {
            let (lat, lon, _) = m.aim_point;
            let night = support::dark(&epoch, t, lat, lon);
            if markers.provider(units.values().copied(), u, support::Mark::Transit(lat, lon), night).is_none() {
                support::note(&mut notes, t, u, "lost", &wm.name);
                ended.push((mid, Err(Loss::Missed)));
                continue;
            }
        }
        // Indirect fire (lot P10.64): along the great circle to the fixed aim point, height on the lob.
        if wm.kind == WeaponKind::Indirect {
            let (la, lo, al) = m.aim_point;
            let step = m.spd * DT;
            m.t_flight += DT;
            if m.range_left <= step {
                (m.lat, m.lon, m.alt) = (la, lo, al);
                m.range_left = 0.0;
                ended.push((mid, Ok(())));
                continue;
            }
            let (_, brg) = super::motion::distance_bearing(m.lat, m.lon, la, lo);
            (m.lat, m.lon) = super::motion::destination(m.lat, m.lon, brg, step);
            m.hdg = brg;
            m.range_left -= step;
            let d0 = m.impulse.max(1.0);
            let x = (1.0 - m.range_left / d0).clamp(0.0, 1.0);
            let (_, _, apex) = lob(d0, wm.range_max[m.domain as usize % 4]);
            m.alt = m.cruise + (al - m.cruise) * x + 4.0 * apex * x * (1.0 - x);
            m.gamma = math::atan((4.0 * apex * (1.0 - 2.0 * x) + al - m.cruise) / d0);
            continue;
        }
        // Lot P10.96: a loitering munition sent to a zone circles there, its video watched by its
        // operator while its launcher holds the link, until it is given a target or falls.
        if let (true, Aim::Area { lat: clat, lon: clon, radius }) = (loiter.0.contains_key(&m.weapon), m.aim) {
            match loiter_step(m, wm, (clat, clon, radius), &env, &arsenals, &models, &vehicles, &structs, t) {
                Some(Ok(target)) => seeker_events.push(Event::Lock { t, munition: mid, target }),
                Some(Err(why)) => ended.push((mid, Err(why))),
                None => {}
            }
            continue;
        }
        // A loiterer that has selected a target finishes its dive on that designation.
        // Its search camera does not switch back to the generic missile seeker.
        if loiter.0.contains_key(&m.weapon) && let Aim::Unit(target) = m.aim {
            match units.get(&target).filter(|u| u.alive) {
                Some(u) => {
                    if let Some(domain) = domain_for(sense::domain_of(u), wm) { m.domain = domain as u8; }
                    if let Some(result) = loiter_dive(m, u) { ended.push((mid, result)); }
                }
                None => ended.push((mid, Err(Loss::TargetGone))),
            }
            continue;
        }
        // A torpedo runs to the point it was fired at, unless its wire still links it to its shooter.
        let updated = wm.kind != WeaponKind::Torpedo || (wm.wire && units.get(&m.shooter).is_some_and(|s| s.alive));
        // Lot P7.4: a missile with a command datalink only while its launcher holds the link.
        let updated = updated && (wm.kind == WeaponKind::Torpedo || super::comms::guided(&comms, m.weapon, units.get(&m.shooter).copied(), m.lat, m.lon, m.alt));
        // Point 7.2: a radar-guided air-to-air missile of an aircraft gets its course updates only
        // while the shooter's radar holds the target (antenna limit, range, Doppler notch).
        let updated = updated && (m.domain != 0 || !super::airtactics::needs_support(wm, m) || airborne_support(m, &units, &pics, &fits, &smodels));
        // P, 20/12/2026 (STORM hypothesis): an air-to-air missile of an aircraft fired at a contact
        // is steered by datalink to the aircraft behind that contact, not to the contact's estimate
        // (tracks 10 to 20 km off sent missiles to an empty point).
        let behind = match m.aim {
            Aim::Contact(c) if m.domain == 0 && wm.seeker.is_some() && units.get(&m.shooter).is_some_and(|s| sense::domain_of(s) == AIR) =>
                pics.0.get(&m.side).and_then(|p| p.tracks.get(&c)).and_then(|tr| units.get(&tr.src)).filter(|u| u.alive).map(|u| (u.lat, u.lon, u.alt)),
            _ => None,
        };
        if updated && let Some(p) = behind { m.aim_point = p; }
        else if updated && let Some((la, lo, al, _)) = aim_point(m.aim, m.side, &units, &pics, t, &mpos, &threats) { m.aim_point = (la, lo, al); }
        let (mut la, mut lo, mut al) = m.aim_point;
        // P, 20/12/2026 (STORM hypothesis, flat rule): an air-to-air missile of an aircraft fired at
        // a contact homes on the aircraft behind it (from the launch since 21/12/2026), and keeps
        // it: no decoy, no notch, no lost lock (they are in `AIR_FLAT_PK`).
        // 21/12/2026: also the radar-guided missiles of ships and ground units (`flat_rule`).
        let flat = matches!(m.aim, Aim::Contact(_)) && m.domain == 0
            && units.get(&m.shooter).is_some_and(|s| flat_rule(wm, sense::domain_of(s)));
        let flat_unit = if flat {
            m.lock.or_else(|| match m.aim { Aim::Contact(c) => pics.0.get(&m.side).and_then(|p| p.tracks.get(&c)).map(|tr| tr.src), _ => None })
                .and_then(|id| units.get(&id).copied()).filter(|u| u.alive)
        } else { None };
        if let Some(u) = flat_unit {
            (la, lo, al) = (u.lat, u.lon, u.alt);
            // P, 21/12/2026: locked from the launch on the aircraft the contact names then, and kept
            // (a contact over a group passed from one aircraft to another, and six R-77 chased it
            // without ever locking).
            if m.lock != Some(u.id) {
                m.lock = Some(u.id);
                m.decoy = None;
                seeker_events.push(Event::Lock { t, munition: mid, target: u.id });
            }
        }
        // Homing (lot P5.4): a locked seeker steers onto the unit it sees; otherwise it searches
        // around the aim point once within reach.
        else if let (Some(sk), true) = (wm.seeker, (wm.kin.is_some() || wm.kind == WeaponKind::Torpedo) && !matches!(m.aim, Aim::Munition(_))) {
            if let Some(did) = m.decoy {
                // Drawn onto a decoy: follows it while it stays in view.
                match mun_decoys.get(&did).filter(|d| { let (off, _) = SeekerEnv::geometry_to(m, d.lat, d.lon, d.alt); off <= 1.5 * sk.half_fov }) {
                    Some(d) => (la, lo, al) = (d.lat, d.lon, d.alt),
                    None => { m.decoy = None; m.lock = None; seeker_events.push(Event::LockLost { t, munition: mid }); }
                }
            } else if let Some(id) = m.lock {
                match env.keep_lock(&sk, m, id, t) {
                    Some(u) => {
                        (la, lo, al) = (u.lat, u.lon, u.alt);
                        // Decoys in view compete with the target (lot P5.6), checked at the search rate.
                        if seeker_turn(t, mid as u64) && let Some(d) = env.seduction(&sk, m, u, &mun_decoys, t) {
                            m.decoy = Some(d.id);
                            (la, lo, al) = (d.lat, d.lon, d.alt);
                            seeker_events.push(Event::Seduced { t, munition: mid, decoy: d.id });
                        }
                    }
                    None => { m.lock = None; seeker_events.push(Event::LockLost { t, munition: mid }); }
                }
            } else if seeker_turn(t, mid as u64) {
                let dist = super::motion::distance(m.lat, m.lon, la, lo);
                // A torpedo searches all along its run (it may pass its aim point and run on).
                if (dist <= SEEKER_START * sk.range * 3.0 || wm.kind == WeaponKind::Torpedo) && let Some(u) = env.search(&sk, m, t) {
                    m.lock = Some(u.id);
                    (la, lo, al) = (u.lat, u.lon, u.alt);
                    seeker_events.push(Event::Lock { t, munition: mid, target: u.id });
                }
            }
        }
        let (dist, brg) = super::motion::distance_bearing(m.lat, m.lon, la, lo);
        if let Some(p) = &wm.kin {
            // Second stage: switch model at the release distance.
            if let Some((next, release)) = wm.stage && dist <= release {
                m.weapon = next;
                (m.t_flight, m.impulse) = (0.0, 0.0);
                continue;
            }
            // Velocity of the unit steered onto (east, north, up), for the closest approach.
            let homing_on = match m.decoy {
                Some(did) => mun_decoys.get(&did).filter(|d| d.kind == DecoyKind::Towed).map(|d| d.owner),
                None => m.lock.or(match m.aim { Aim::Unit(id) => Some(id), _ => None }),
            };
            let vel = match m.aim {
                Aim::Munition(tid) => mpos.get(&tid).map(|p| (p.4 * math::cos(p.5) * math::sin(p.3), p.4 * math::cos(p.5) * math::cos(p.3), p.4 * math::sin(p.5))).unwrap_or((0.0, 0.0, 0.0)),
                _ => homing_on.and_then(|id| units.get(&id)).map(|u| (u.spd * math::sin(u.hdg), u.spd * math::cos(u.hdg), u.vs)).unwrap_or((0.0, 0.0, 0.0)),
            };
            match fly_missile(m, p, &wm.profile, (la, lo, al), vel, dist, brg) {
                Flight::Flying => {}
                Flight::Arrived(miss) => { m.miss = Some(miss); ended.push((mid, Ok(()))) }
                Flight::Ended(why) => ended.push((mid, Err(why))),
            }
            continue;
        }
        let step = m.spd * DT;
        if dist <= step {
            // A homing torpedo that reached its point without a lock runs on and keeps searching.
            if wm.kind == WeaponKind::Torpedo && wm.seeker.is_some() && m.lock.is_none() && m.decoy.is_none() {
                let (fa, fo) = super::motion::destination(m.lat, m.lon, m.hdg, m.range_left.max(step));
                m.aim_point = (fa, fo, m.alt);
                m.aim = Aim::Point { lat: fa, lon: fo, alt: m.alt };
                (m.lat, m.lon) = super::motion::destination(m.lat, m.lon, m.hdg, step);
                m.range_left -= step;
                if m.range_left <= 0.0 { ended.push((mid, Err(Loss::OutOfRange))); }
                continue;
            }
            (m.lat, m.lon) = (la, lo);
            m.alt = if wm.kind == WeaponKind::Torpedo { al.min(-5.0) } else { al };
            // Miss: distance to the unit homed on (or aimed at) where the round ends.
            if let Aim::Munition(tid) = m.aim { m.miss = mpos.get(&tid).map(|p| { let dh = super::motion::distance(m.lat, m.lon, p.0, p.1); math::sqrt(dh * dh + (p.2 - m.alt) * (p.2 - m.alt)) }); }
            else if m.decoy.is_some() { m.miss = Some(0.0); } else if let Some(u) = m.lock.or(match m.aim { Aim::Unit(id) => Some(id), _ => None }).and_then(|id| units.get(&id)) {
                let dh = super::motion::distance(m.lat, m.lon, u.lat, u.lon);
                let dz = u.alt - m.alt;
                m.miss = Some(math::sqrt(dh * dh + dz * dz));
            }
            ended.push((mid, Ok(())));
            continue;
        }
        (m.lat, m.lon) = super::motion::destination(m.lat, m.lon, brg, step);
        m.hdg = brg;
        // Altitude: straight towards the aim altitude over the remaining distance.
        let target_alt = if wm.kind == WeaponKind::Torpedo { al.min(-5.0) } else { al };
        m.alt += (target_alt - m.alt) * (step / dist).min(1.0);
        m.range_left -= step;
        if m.range_left <= 0.0 { ended.push((mid, Err(Loss::OutOfRange))); }
    }
    for e in seeker_events { log.push(e); }
    let mut intercepted: Vec<u32> = Vec::new();
    // Lot P11.5.e: a satellite-guided weapon under jamming, or without a fix, falls back on its
    // inertial guidance (only with space on; nothing changes otherwise).
    let gnss_cep = |m: &Munition, cep: f64, lat: f64, lon: f64| -> f64 {
        match gjam.guided.get(&m.weapon) {
            Some(&resist) if gspace.enabled => {
                let k = super::gnss::degradation(super::gnss::jamming_at(&gjam, lat, lon, true), super::gnss::quality_at(&ggrid, m.side, lat, lon), resist);
                super::gnss::degraded_cep(cep, k, t.0.saturating_sub(m.launched.0) as f64 * crate::time::TICK_S)
            }
            _ => cep,
        }
    };
    for (mid, arrived) in ended {
        let Some(m) = mun.live.remove(&mid) else { continue };
        // Preserve flight timing and channel occupancy. Classify the result
        // only at the end, including kills already credited in this tick.
        if let Aim::Munition(tid) = m.aim && (!mun.live.contains_key(&tid) || intercepted.contains(&tid)) {
            log.push(Event::Lost { t, munition: mid, why: Loss::TargetGone });
            continue;
        }
        if let Err(why) = arrived { log.push(Event::Lost { t, munition: mid, why }); continue; }
        // Indirect fire (lot P10.64): the round bursts around its aim point with its dispersion and
        // harms every ground unit within reach, whatever its side.
        if let Some(wm) = models.0.get(m.weapon as usize).filter(|w| w.kind == WeaponKind::Indirect) {
            let draw = |k: u64| crate::rng::uniform(clock.seed, crate::rng::Stream::Kill, mid as u64, 0xFFFE_0000, k);
            let sigma = gnss_cep(&m, indirect_cep(wm.cep, m.impulse), m.lat, m.lon) / 1.1774;
            let r = sigma * math::sqrt(-2.0 * math::ln(draw(0).max(1e-12)));
            let (blat, blon) = super::motion::destination(m.lat, m.lon, math::TAU * draw(1), r);
            let reach = blast_reach(wm.explosive);
            let mut any = false;
            for u in units.values().filter(|u| u.alive && sense::domain_of(u) & LAND != 0) {
                let (dh, b) = super::motion::distance_bearing(blat, blon, u.lat, u.lon);
                if dh > reach { continue; }
                any = true;
                pending.0.push(Hit { target: u.id, radar_hit: false, outcome: Outcome::Impact, explosive: wm.explosive, hits: 1, rel: math::wrap_pi(b + math::PI - u.hdg),
                    below: false, damage: wm.damage, kind: WeaponKind::Indirect, miss: dh, salt: mid });
            }
            if !any { log.push(Event::Lost { t, munition: mid, why: Loss::Missed }); }
            continue;
        }
        // Interception of a munition (lot P5.9): missile endgame against a small weaving target,
        // or gun burst on a missile-sized area.
        if let Aim::Munition(tid) = m.aim {
            let (Some(cpa), Some(wm)) = (m.miss, models.0.get(m.weapon as usize)) else { log.push(Event::Lost { t, munition: mid, why: Loss::Missed }); continue };
            let draw = |k: u64| crate::rng::uniform(clock.seed, crate::rng::Stream::Kill, mid as u64, 0xFFFF_0000 | tid as u64, k);
            let (miss, kill) = match (&wm.kin, wm.kind) {
                // Registry 52.3: an aircraft's air-to-air missile still guided on the munition at
                // its closest approach: flat game rule (`AIR_MUNITION_PK`).
                (Some(_), WeaponKind::Missile) if air_munition_rule(wm, units.get(&m.shooter).map(|s| sense::domain_of(s)), threats.seen(m.side, tid, t)) =>
                    (cpa.min(wm.lethal_radius), draw(1) < AIR_MUNITION_PK),
                (Some(p), _) => {
                    let (_, rho) = missile::atmosphere(m.alt);
                    let n_m = p.n_available(0.5 * rho * m.spd * m.spd, p.mass(m.t_flight));
                    let (miss, o) = endgame_for(cpa, wm.seeker.map(|s| s.kind), noise_mul(wm), MUNITION_WEAVE, n_m, wm.lethal_radius, Engagement::AirDefence, 0.0, draw(0), draw(1));
                    (miss, o == Outcome::Killed)
                }
                // P34c (point 51.10): a ground air-defence gun at a slow, low drone: flat game rule.
                (None, WeaponKind::Gun) if units.get(&m.shooter).zip(mun.live.get(&tid)).is_some_and(|(s, x)| support::ground_aa_rule(
                    sense::domain_of(s) == LAND, tank_mg(m.shooter, wm, &vehicles, &direct_models), x.spd, x.alt)) => {
                    let (s, x) = (units[&m.shooter], &mun.live[&tid]);
                    let slant = burst_distance(super::motion::distance(s.lat, s.lon, x.lat, x.lon), x.alt - s.alt);
                    let p = support::ground_aa_chance(slant);
                    (cpa, crate::rng::uniform(clock.seed, crate::rng::Stream::GroundAirBurst, mid as u64, tid as u64, 0) < p)
                }
                (None, WeaponKind::Gun) => {
                    let sp = units.get(&m.shooter).map(|s| (s.lat, s.lon)).unwrap_or((m.lat, m.lon));
                    let sd = super::motion::distance(sp.0, sp.1, m.lat, m.lon);
                    let tof = t.0.saturating_sub(m.launched.0) as f64 * crate::time::TICK_S;
                    let (_, o) = gun_burst(sd, tof, wm.rounds.max(1), MUNITION_WEAVE, MUNITION_AREA, MUNITION_ROUND_KILL, true, &|k| draw(10 + k));
                    (cpa, o == Outcome::Killed)
                }
                // No physical model: no kill (the imported kill probability is gone, lot P10.10).
                _ => (cpa, false),
            };
            log.push(Event::Intercept { t, munition: mid, target: tid, miss, kill });
            if kill { intercepted.push(tid); }
            continue;
        }
        // The unit homed on, at the closest approach; else the nearest unit of another side in the
        // aimed domain within the arrival radius of the arrival point.
        // Point 7.2: a round aimed at a unit but left on a stale aim point (no more updates, no
        // lock) homes on nothing: its miss was measured to that point, not to the unit.
        let fresh = |id: &UnitId| units.get(id).is_some_and(|u| super::motion::distance(m.aim_point.0, m.aim_point.1, u.lat, u.lon) < 1.0);
        let homed = m.lock.or(match m.aim { Aim::Unit(id) if fresh(&id) => Some(id), _ => None }).filter(|id| units.get(id).is_some_and(|u| u.alive));
        // Lot P10.90, strikes on land contacts (simulation rule): a munition sent at a land
        // contact strikes the unit behind it when that unit is within LAND_STRIKE_RADIUS of where
        // the munition arrives; the impact is then drawn around it with the weapon's CEP.
        // A contact can stand for a group: when the unit behind it is gone or out of reach, the
        // enemy land unit nearest the arrival point within that radius is struck.
        // Lot P10.93: so too a munition with no seeker of its own (satellite and inertial guidance)
        // sent at a ship that is stopped (a coordinate-seeking bomb cannot follow one under way):
        // it fell 15 to 20 m off the ship, the error of the contact, and every bomb missed.
        let coordinate = models.0.get(m.weapon as usize).is_some_and(|w| w.seeker.is_none());
        let designated = if homed.is_none() && (m.domain == 2 || (m.domain == 1 && coordinate)) && let Aim::Contact(c) = m.aim {
            let bit = if m.domain == 2 { LAND } else { SURFACE };
            let still = |u: &Unit| m.domain == 2 || u.spd <= STILL_SPEED;
            let near = |id: &UnitId| units.get(id).is_some_and(|u| u.alive && still(u) && super::motion::distance(m.lat, m.lon, u.lat, u.lon) <= LAND_STRIKE_RADIUS);
            pics.0.get(&m.side).and_then(|p| p.tracks.get(&c)).map(|tr| tr.src).filter(near).or_else(|| {
                units.values().filter(|u| u.alive && super::foes(u.side, m.side) && sense::domain_of(u) & bit != 0 && still(u))
                    .map(|u| (super::motion::distance(m.lat, m.lon, u.lat, u.lon), u.id)).filter(|(d, _)| *d <= LAND_STRIKE_RADIUS)
                    .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|(_, id)| id)
            })
        } else { None };
        let hit = match (homed, m.miss) {
            // Drawn onto a decoy: the warhead goes off there; the target is hit only if it is
            // still close (a towed decoy 100 m behind its aircraft).
            (Some(id), Some(_)) if m.decoy.is_some() => {
                if let Some(d) = m.decoy.and_then(|d| mun.decoys.get(&d)).filter(|d| d.kind == DecoyKind::Towed).map(|d| d.id) { mun.decoys.remove(&d); }
                let u = units[&id];
                let dh = super::motion::distance(m.lat, m.lon, u.lat, u.lon);
                let dz = u.alt - m.alt;
                let r = math::sqrt(dh * dh + dz * dz);
                let reach = models.0.get(m.weapon as usize).map(|w| if sense::domain_of(u) == AIR { 2.5 * w.lethal_radius } else { HIT_RADIUS_SURFACE }).unwrap_or(0.0);
                if r <= reach { Some((r, id)) } else { log.push(Event::Lost { t, munition: mid, why: Loss::Decoyed }); continue }
            }
            (Some(id), Some(cpa)) => Some((cpa, id)),
            _ if matches!(m.aim, Aim::Unit(_)) && matches!(m.domain, 1 | 2)
                && models.0.get(m.weapon as usize).is_some_and(|w| w.kind == WeaponKind::Missile && w.seeker.is_some()) => None,
            _ if designated.is_some() => designated.map(|id| (0.0, id)),
            _ => {
                let bit = [AIR, SURFACE, LAND, SUBSURFACE][m.domain as usize];
                let mut best: Option<(f64, UnitId)> = None;
                for u in units.values().filter(|u| u.alive && u.side != m.side && sense::domain_of(u) & bit != 0) {
                    let d = super::motion::distance(m.lat, m.lon, u.lat, u.lon);
                    let dz = u.alt - m.alt;
                    let r = math::sqrt(d * d + dz * dz);
                    if r <= ARRIVAL_RADIUS && best.is_none_or(|(b, bid)| r < b || (r == b && u.id < bid)) { best = Some((r, u.id)); }
                }
                best
            }
        };
        // Registry 52.1: a munition sent at a unit (or at a contact standing for one) that another
        // round has already destroyed ends "target gone", not "missed" (four Kalibr at one fuel
        // depot: the first destroys it, the seekers of the others lose their lock). Log only: the
        // outcome is the same.
        let Some((cpa, id)) = hit else {
            let target = match m.aim {
                Aim::Unit(id) => Some(id),
                Aim::Contact(c) => pics.0.get(&m.side).and_then(|p| p.tracks.get(&c)).map(|tr| tr.src),
                _ => None,
            };
            let gone = target.is_some_and(|id| units.get(&id).is_none_or(|u| !u.alive));
            log.push(Event::Lost { t, munition: mid, why: if gone { Loss::TargetGone } else { Loss::Missed } });
            continue
        };
        let (Some(u), Some(wm)) = (units.get(&id), models.0.get(m.weapon as usize)) else { continue };
        if m.domain == 2 && laser.weapon(m.weapon, &wm.name) && mark(m.shooter, Aim::Unit(id)).is_none() {
            if let Some(s) = units.get(&m.shooter) { support::note(&mut notes, t, s, "lost", &wm.name); }
            log.push(Event::Lost { t, munition: mid, why: Loss::Missed });
            continue;
        }
        log.push(Event::Arrival { t, munition: mid, target: id, miss: cpa });
        let draw = |k: u64| crate::rng::uniform(clock.seed, crate::rng::Stream::Kill, mid as u64, id.0 as u64, k);
        let is_air = sense::domain_of(u) == AIR;
        // Point 3.17 (Test 1 Naval, 02/12/2026): a ship is hit within half the width of its hull as
        // seen from the munition's track, not within a fixed radius (model ship-hit-v1).
        let ship_r = match u.motion {
            super::Motion::Sea(i) if sense::domain_of(u) == SURFACE => seas.0.get(i as usize).map_or(HIT_RADIUS_SURFACE, |sm| ship_hit_radius(sm.length, u.hdg, m.hdg)),
            _ => HIT_RADIUS_SURFACE,
        };
        let n_target = match u.motion { super::Motion::Air(i) if is_air => air.0.get(i as usize).map(|a| a.n_max).unwrap_or(5.0), _ => 0.0 };
        let shooter = units.get(&m.shooter).copied();
        let burst = m.domain == 2 && wm.kind == WeaponKind::Gun && shooter.is_some_and(|s| matches!(s.motion, super::Motion::Air(_)) || sense::domain_of(s) == AIR);
        let rocket = wm.kind == WeaponKind::Rocket || wm.name.starts_with("Hydra ");
        let dark = m.domain == 2 && (burst || rocket) && shooter.is_some_and(|s| sense::domain_of(s) == AIR)
            && support::dark(&epoch, t, u.lat, u.lon);
        if dark && let Some(s) = shooter { support::note(&mut notes, t, s, "night", &wm.name); }
        let (miss, outcome, pok, hits) = if burst {
            let p = support::BURST_CHANCE * if dark { support::DARK_SHARE } else { 1.0 };
            let hit = draw(0) < p;
            (cpa, if hit { Outcome::Impact } else { Outcome::Unharmed }, None, u32::from(hit))
        } else if dark && draw(82) >= support::DARK_SHARE {
            (cpa, Outcome::Unharmed, None, 0)
        } else if is_air && tank_mg(m.shooter, wm, &vehicles, &direct_models) {
            let hit = draw(0) < support::MG_CHANCE;
            (cpa, if hit { Outcome::Damaged } else { Outcome::Unharmed }, None, u32::from(hit))
        } else if is_air && wm.kind == WeaponKind::Gun && wm.kin.is_none()
            && shooter.is_some_and(|s| support::ground_aa_rule(sense::domain_of(s) == LAND, false, u.spd, u.alt)) {
            // P34c (point 51.10): a ground air-defence gun at a slow, low aircraft: flat game rule.
            let s = shooter.expect("checked above");
            let slant = burst_distance(super::motion::distance(s.lat, s.lon, u.lat, u.lon), u.alt - s.alt);
            let kill = crate::rng::uniform(clock.seed, crate::rng::Stream::GroundAirBurst, mid as u64, id.0 as u64, 0) < support::ground_aa_chance(slant);
            (cpa, if kill { Outcome::Killed } else { Outcome::Unharmed }, None, u32::from(kill))
        } else if designated == Some(id) || loiter.0.contains_key(&m.weapon) && wm.kin.is_none() {
            // Against a ship, the land CEP when no sea one is given (GPS bombs publish one CEP).
            let (reach, cep) = if m.domain == 1 { (HIT_RADIUS_SURFACE, if wm.cep[1] > 0.0 { wm.cep[1] } else { wm.cep[0] }) }
                else { (HIT_RADIUS_LAND.max(wm.lethal_radius).max(footprint(id) + wm.lethal_radius), wm.cep[0]) };
            let cep = if cep > 0.0 { cep } else { LAND_STRIKE_CEP };
            let cep = gnss_cep(&m, cep, u.lat, u.lon);
            let (miss, o) = bomb_fall(0.0, cep, reach, draw(0));
            (miss, o, None, 1)
        } else if let Some(p) = &wm.kin {
            let (_, rho) = missile::atmosphere(m.alt);
            let n_m = p.n_available(0.5 * rho * m.spd * m.spd, p.mass(m.t_flight));
            let hit_r = if sense::domain_of(u) & LAND != 0 { HIT_RADIUS_LAND.max(footprint(id)) } else { ship_r };
            // Homing on a jammer (HOJ): angles only, twice the noise (lot P5.6).
            let hoj = wm.seeker.is_some_and(|s| matches!(s.kind, SeekerKind::ActiveRadar | SeekerKind::SemiActive | SeekerKind::HitToKill))
                && jammers.0.get(&id).is_some_and(|v| v.iter().any(|j| j.on));
            // Lot P11.5.e: a satellite-guided missile or bomb flown to a surface or ground target
            // under jamming (or without a fix): its guidance noise grows as its CEP moves towards
            // that of its inertial guidance; under spoofing (P11.5.d) it flies to a false point,
            // off by the offset reduced by a quarter per point of resistance, times a random share
            // drawn per munition (decision of P, 28/11/2026). Unchanged when nothing degrades it.
            let (gf, bias) = match gjam.guided.get(&m.weapon) {
                Some(&resist) if gspace.enabled && !is_air => {
                    let k = super::gnss::degradation(super::gnss::jamming_at(&gjam, u.lat, u.lon, true), super::gnss::quality_at(&ggrid, m.side, u.lat, u.lon), resist);
                    if k > 0.0 {
                        let c0 = if wm.cep[0] > 0.0 { wm.cep[0] } else { super::gnss::GNSS_CEP_DEFAULT };
                        let c1 = super::gnss::degraded_cep(c0, k, t.0.saturating_sub(m.launched.0) as f64 * crate::time::TICK_S);
                        let bias = super::gnss::spoof_at(&gjam, clock.seed, u.lat, u.lon, true)
                            .map_or(0.0, |(off, _)| off * (1.0 - 0.25 * f64::from(resist.min(3))) * draw(2));
                        (c1 / c0, bias)
                    } else { (1.0, 0.0) }
                }
                _ => (1.0, 0.0),
            };
            let engagement = if !is_air { Engagement::Surface }
                else if wm.kind == WeaponKind::Missile && units.get(&m.shooter).is_some_and(|s| sense::domain_of(s) == AIR) { Engagement::AirToAir }
                else { Engagement::AirDefence };
            // P, 20/12/2026 (STORM hypothesis, flat rule): an air-to-air missile of an aircraft that
            // reaches the aircraft it homed on kills it with `AIR_FLAT_PK`, damages it with
            // `AIR_FLAT_PD`; decoys, notch and manoeuvre are in these figures.
            let flat = engagement != Engagement::Surface && m.lock == Some(id) && matches!(m.aim, Aim::Contact(_))
                && wm.kind == WeaponKind::Missile && units.get(&m.shooter).is_some_and(|s| flat_rule(wm, sense::domain_of(s)));
            let (miss, o) = if flat {
                let u2 = draw(1);
                (cpa.min(wm.lethal_radius), if u2 < AIR_FLAT_PK { Outcome::Killed } else if u2 < AIR_FLAT_PK + AIR_FLAT_PD { Outcome::Damaged } else { Outcome::Unharmed })
            } else if gf == 1.0 && bias == 0.0 {
                endgame_for(cpa, wm.seeker.map(|s| s.kind), noise_mul(wm) * if hoj { 2.0 } else { 1.0 }, n_target, n_m, wm.lethal_radius, engagement, hit_r, draw(0), draw(1))
            } else {
                endgame_for(cpa + bias, wm.seeker.map(|s| s.kind), noise_mul(wm) * if hoj { 2.0 } else { 1.0 } * gf, n_target, n_m, wm.lethal_radius, engagement, hit_r, draw(0), draw(1))
            };
            (miss, o, None, 1)
        } else {
            let dom = sense::domain_of(u);
            let hit_r = if dom & LAND != 0 { HIT_RADIUS_LAND } else if dom == SUBSURFACE { HIT_RADIUS_SUB } else { ship_r };
            match wm.kind {
                WeaponKind::Gun => {
                    let sd = super::motion::distance(units.get(&m.shooter).map(|s| s.lat).unwrap_or(m.lat), units.get(&m.shooter).map(|s| s.lon).unwrap_or(m.lon), u.lat, u.lon);
                    let tof = (t.0.saturating_sub(m.launched.0)) as f64 * crate::time::TICK_S;
                    let rounds = wm.rounds.max(1);
                    // Lot P10.106: a ship presents an area that grows with its size (a drone boat is not a frigate).
                    // An unarmoured small craft is also hit by the fragments of a shell bursting close
                    // aboard (the lethal radius of its fill; a ball round, under 10 g of TNT equivalent, has none).
                    let per_round = wm.explosive / rounds as f64;
                    let area = match hulls.0.get(&id) {
                        Some(h) if dom == SURFACE => ship_area(h.dp_max)
                            + if h.dp_max < SMALL_CRAFT_DP && per_round >= BALL_ROUND_MAX { { let r = lethal_radius(per_round); math::PI * r * r } } else { 0.0 },
                        _ => gun_area(dom),
                    };
                    let (k, o) = gun_burst(sd, tof, rounds, n_target, area, wm.explosive / rounds as f64, is_air, &|k| draw(10 + k));
                    (cpa, o, None, k)
                }
                // Point 2.1: an anti-submarine rocket falls in its salvo's pattern (asw-pattern-v1).
                WeaponKind::Rocket if dom == SUBSURFACE => {
                    let reach = hit_r.max(0.6 * wm.lethal_radius);
                    let (d, b) = super::motion::distance_bearing(m.lat, m.lon, u.lat, u.lon);
                    let rel = (d * math::sin(b), d * math::cos(b), u.alt - m.alt);
                    let cep = if wm.cep[1] > 0.0 { wm.cep[1] } else { reach };
                    let (miss, o) = pattern_fall(rel, mid, reach, gnss_cep(&m, cep, u.lat, u.lon), draw(0), draw(1));
                    (miss, o, None, 1)
                }
                WeaponKind::Bomb | WeaponKind::Rocket if !is_air => {
                    let cep = if dom & LAND != 0 { wm.cep[0] } else { wm.cep[1] };
                    // Lot M11 (point 2.1): a depth charge (RBU-6000) harms a submarine within 60 %
                    // of its lethal radius, as the burst of a torpedo under the keel.
                    let reach = if dom & LAND != 0 { hit_r.max(wm.lethal_radius).max(footprint(id) + wm.lethal_radius) }
                        else if dom == SUBSURFACE { hit_r.max(0.6 * wm.lethal_radius) } else { hit_r };
                    let (miss, o) = bomb_fall(cpa, gnss_cep(&m, if cep > 0.0 { cep } else { 50.0 }, u.lat, u.lon), reach, draw(0));
                    (miss, o, None, 1)
                }
                WeaponKind::Torpedo if !is_air => {
                    // An under-keel or proximity detonation counts within 60 % of the warhead's lethal radius.
                    let (miss, o) = endgame(cpa, wm.seeker.map(|s| s.kind), 1.0, 0.0, 0.0, wm.lethal_radius, false, hit_r.max(0.6 * wm.lethal_radius), draw(0), draw(1));
                    (miss, o, None, 1)
                }
                // No physical model: no effect (the imported kill probability is gone, lot P10.10).
                _ => (cpa, Outcome::Unharmed, None, 1),
            }
        };
        // Use the final miss (including guidance error) and emission at the instant of arrival.
        // Registry 48.16 (STORM game rule): an anti-radiation missile arriving within
        // `ARM_REACH` lethal radii of a radar emitting now, or of the radar it homed on and lost
        // less than `ARM_MEMORY` ago (switched off in the last seconds), puts it out of action.
        let radar_hit = anti_radiation(wm) && miss <= ARM_REACH * wm.lethal_radius
            && (emitting_radar(id, &fits, &smodels).is_some() || (radar_fitted(id, &fits, &smodels) && recent_lock(&log.0, mid, id, t)));
        let outcome = match (radar_hit, sense::domain_of(u)) {
            (true, LAND) => Outcome::Killed,
            (true, SURFACE) => Outcome::Impact,
            _ => outcome,
        };
        log.push(Event::Effect { t, munition: mid, target: id, miss, outcome, pok, hits });
        if outcome != Outcome::Unharmed {
            let (_, b) = super::motion::distance_bearing(u.lat, u.lon, m.lat - (math::cos(m.hdg) * 50.0 / math::R_EARTH), m.lon - math::sin(m.hdg) * 50.0 / (math::R_EARTH * math::cos(m.lat)));
            pending.0.push(Hit { target: id, outcome, radar_hit, explosive: if wm.kind == WeaponKind::Gun { wm.explosive / wm.rounds.max(1) as f64 * hits as f64 } else { wm.explosive },
                hits, rel: math::wrap_pi(b - u.hdg), below: wm.kind == WeaponKind::Torpedo,
                // A gun burst's damage points assume some 30 % of its rounds on target.
                damage: if wm.kind == WeaponKind::Gun { wm.damage * (hits as f64 / (0.3 * wm.rounds.max(1) as f64)).min(1.0) } else { wm.damage },
                kind: wm.kind, miss, salt: mid });
        }
    }
    for tid in intercepted {
        if mun.live.remove(&tid).is_some() { log.push(Event::Lost { t, munition: tid, why: Loss::Intercepted }); }
    }
}

/// Load factor a munition pulls against interceptors (g), presented area to a gun (m²), and
/// the equivalent explosive per round making one hit kill a missile one time in three.
const MUNITION_WEAVE: f64 = 3.0;
const MUNITION_AREA: f64 = 0.5;
const MUNITION_ROUND_KILL: f64 = 0.02;

/// Outcome of one missile step.
enum Flight { Flying, Arrived(f64), Ended(Loss) }

/// Navigation constant of proportional navigation.
const PN_N: f64 = 4.0;
/// Impact-point gain of a free-fall bomb (m/s² per metre of overshoot, lot P10.87 bis).
const FALL_GAIN: f64 = 0.02;

/// Game rule P47: follow the selected vehicle until impact or exhaustion of the flight budget.
fn loiter_dive(m: &mut Munition, u: &Unit) -> Option<Result<(), Loss>> {
    let (dist, bearing) = super::motion::distance_bearing(m.lat, m.lon, u.lat, u.lon);
    let slant = burst_distance(dist, m.alt - u.alt);
    let step = (m.spd.max(1.0) * DT).min(m.range_left.max(0.0));
    m.lock = Some(u.id);
    m.aim_point = (u.lat, u.lon, u.alt);
    m.t_flight += DT;
    m.hdg = bearing;
    if slant <= step {
        (m.lat, m.lon, m.alt) = m.aim_point;
        m.miss = Some(0.0);
        return Some(Ok(()));
    }
    let share = step / slant;
    (m.lat, m.lon) = super::motion::destination(m.lat, m.lon, bearing, dist * share);
    m.alt += (u.alt - m.alt) * share;
    m.range_left -= step;
    (m.range_left <= 0.0).then_some(Err(Loss::Spent))
}

/// One 10 Hz step of a loitering munition over its zone (lot P10.96): it flies to the zone at its
/// cruise speed, then circles at `LOITER_ALT` with 30° of bank on a circuit that widens and
/// narrows to sweep the zone. While its launcher lives and is within the link range (its published range), the operator
/// watches the video: every half second each enemy vehicle in the zone the camera shows close
/// enough to be told is weighed; once a first one shows, the best seen within `LOITER_SURVEY` is
/// struck — air defence and radars first (at once), then artillery, tanks, other vehicles (the
/// nearest within a class). Without the link it circles on
/// and falls at the end of its endurance. Returns the unit chosen, or why it ended.
#[allow(clippy::too_many_arguments)]
fn loiter_step(m: &mut Munition, wm: &WeaponModel, zone: (f64, f64, f64), env: &SeekerEnv, arsenals: &Arsenals, models: &WeaponModels,
               vehicles: &super::combat::Vehicles, structs: &super::damage::Structures, t: Tick) -> Option<Result<UnitId, Loss>> {
    let (clat, clon, radius) = zone;
    let v = wm.speed.max(1.0);
    let step = v * DT;
    let (d, brg_c) = super::motion::distance_bearing(m.lat, m.lon, clat, clon);
    let age = t.0.saturating_sub(m.launched.0) as f64 * crate::time::TICK_S;
    let x = 0.5 - 0.5 * math::cos(math::TAU * age / LOITER_SWEEP);
    let ro = ((LOITER_ORBIT.0 + (LOITER_ORBIT.1 - LOITER_ORBIT.0) * x) * radius).max(200.0);
    // Vector field of a clockwise circuit: towards the centre from afar, along the circle on it,
    // outwards from inside.
    let want = if d > radius + ro { brg_c } else { brg_c - math::PI / 2.0 + math::atan(2.0 * (d - ro) / ro) };
    let omega = missile::G * math::tan(LOITER_BANK) / v;
    let turn = (math::wrap_tau(want - m.hdg + math::PI) - math::PI).clamp(-omega * DT, omega * DT);
    m.hdg = math::wrap_tau(m.hdg + turn);
    (m.lat, m.lon) = super::motion::destination(m.lat, m.lon, m.hdg, step);
    m.alt += (m.cruise - m.alt).clamp(-5.0 * DT, 5.0 * DT);
    (m.spd, m.gamma) = (v, 0.0);
    m.range_left -= step;
    if m.range_left <= 0.0 { return Some(Err(Loss::Spent)); }
    let link = env.units.get(&m.shooter).is_some_and(|s| s.alive && super::motion::distance(s.lat, s.lon, m.lat, m.lon) <= wm.range_max[2].max(wm.range_max[1]));
    if !link || !seeker_turn(t, m.id as u64) { return None; }
    // The best target told so far is kept in `lock` and the time since the first one in `t_flight`.
    if m.lock.is_some() { m.t_flight += 5.0 * DT; }
    let in_zone = |u: &Unit| super::motion::distance(u.lat, u.lon, clat, clon) <= radius;
    let target_domain = |u: &Unit| domain_for(sense::domain_of(u) & (SURFACE | LAND), wm)
        .filter(|&d| wm.range_max[d] > 0.0);
    let mut best: Option<((u8, f64), UnitId)> = m.lock.and_then(|id| env.units.get(&id))
        .filter(|u| u.alive && in_zone(u) && target_domain(u).is_some()).map(|u| {
        let (dh, _) = super::motion::distance_bearing(m.lat, m.lon, u.lat, u.lon);
        ((loiter_class(u.id, arsenals, models, env, vehicles), math::sqrt(dh * dh + (m.alt - u.alt) * (m.alt - u.alt))), u.id)
    });
    if best.is_none() { m.lock = None; m.t_flight = 0.0; }
    let dlat = radius / math::R_EARTH;
    for u in env.units.values() {
        if !u.alive || !super::foes(u.side, m.side) || u.neutral() || target_domain(u).is_none() || (u.lat - clat).abs() > dlat { continue; }
        // Buildings and shelters are not loitering-munition targets: what stands in them is.
        if structs.rules.get(&u.id).is_some_and(|r| r.function != super::damage::Function::GroundSystem) { continue; }
        if !in_zone(u) { continue; }
        let (dh, _) = super::motion::distance_bearing(m.lat, m.lon, u.lat, u.lon);
        let r = math::sqrt(dh * dh + (m.alt - u.alt) * (m.alt - u.alt)).max(1.0);
        // P47: the game's search camera can identify a target on a close overhead pass.
        let told = wm.seeker.map_or(0.0, |sk| LOITER_ID * env.acquisition(&sk, m, u)).max(1.5 * LOITER_ALT);
        if r > told { continue; }
        let p = ((told / r - 0.9) / 0.3).clamp(0.0, 1.0);
        if crate::rng::uniform(env.seed, crate::rng::Stream::Seeker, m.id as u64, t.0, u.id.0 as u64) >= p { continue; }
        let key = (loiter_class(u.id, arsenals, models, env, vehicles), r);
        if best.is_none_or(|(b, bid)| key.0 < b.0 || (key.0 == b.0 && (key.1 < b.1 || (key.1 == b.1 && u.id < bid)))) { best = Some((key, u.id)); }
    }
    let ((class, _), id) = best?;
    m.lock = Some(id);
    if class > 0 && m.t_flight < LOITER_SURVEY { return None; }
    let u = env.units.get(&id)?;
    // An area has no target domain. Pick the actual domain on designation, not the
    // provisional launch domain of a weapon that covers both surface and land.
    m.domain = target_domain(u)? as u8;
    m.aim = Aim::Unit(id);
    m.t_flight = 0.0;
    m.aim_point = (u.lat, u.lon, u.alt);
    Some(Ok(id))
}

/// Order in which a loitering munition's operator picks targets (lot P10.96): 0 air defence and
/// radars, 1 artillery, 2 tanks (turret and 300 mm of frontal armour or more), 3 other vehicles.
fn loiter_class(id: UnitId, arsenals: &Arsenals, models: &WeaponModels, env: &SeekerEnv, vehicles: &super::combat::Vehicles) -> u8 {
    let weapons: Vec<&WeaponModel> = arsenals.0.get(&id).map(|a| a.launchers.iter().filter_map(|l| models.0.get(l.weapon as usize)).collect()).unwrap_or_default();
    let radar = env.fits.0.get(&id).is_some_and(|fs| fs.iter().any(|f| env.smodels.0.get(f.model as usize).is_some_and(|x| x.kind == sense::SensorKind::Radar)));
    if radar || weapons.iter().any(|w| w.range_max[0] > 0.0 && w.kind == WeaponKind::Missile) { return 0; }
    if weapons.iter().any(|w| w.kind == WeaponKind::Indirect) { return 1; }
    if vehicles.0.get(&id).is_some_and(|v| v.turret_h > 0.0 && v.ke[0] >= 0.3) { return 2; }
    3
}

/// One 10 Hz step of a missile on its calibrated kinematics (lot P5.3): proportional navigation
/// onto the aim point in three dimensions against an air target; against a surface or land
/// target, horizontal proportional navigation with the altitude profile (cruise, low terminal
/// run, final dive).
fn fly_missile(m: &mut Munition, p: &missile::Params, prof: &missile::Profile, aim: (f64, f64, f64), aim_vel: (f64, f64, f64), dist: f64, brg: f64) -> Flight {
    let al = aim.2;
    let st = missile::State { v: m.spd, gamma: m.gamma, psi: m.hdg, h: m.alt, t: m.t_flight, impulse: m.impulse };
    // Line of sight (east, north, up) and its rate.
    let dz = al - m.alt;
    let range = math::sqrt(dist * dist + dz * dz).max(1e-6);
    let u = (dist * math::sin(brg) / range, dist * math::cos(brg) / range, dz / range);
    let (cg, sg, cp, sp) = (math::cos(st.gamma), math::sin(st.gamma), math::cos(st.psi), math::sin(st.psi));
    let e_up = (-sg * sp, -sg * cp, cg);
    let e_right = (cp, -sp, 0.0);
    let dot = |a: (f64, f64, f64), b: (f64, f64, f64)| a.0 * b.0 + a.1 * b.1 + a.2 * b.2;
    let (mut a_v, mut a_h) = match m.los {
        Some((ux, uy, uz, r0)) => {
            let vc = ((r0 - range) / DT).max(st.v * 0.5);
            let rate = ((u.0 - ux) / DT, (u.1 - uy) / DT, (u.2 - uz) / DT);
            let a = (PN_N * vc * rate.0, PN_N * vc * rate.1, PN_N * vc * rate.2);
            (dot(a, e_up), dot(a, e_right))
        }
        None => (0.0, 0.0),
    };
    // A pursuit term turns the missile towards the line of sight at launch and keeps it there.
    let pursuit = 0.5 * st.v.max(50.0);
    a_v += pursuit * dot(u, e_up);
    a_h += pursuit * dot(u, e_right);
    if m.domain != 0 {
        // Surface or land: the altitude follows the profile until the final dive.
        // A glide bomb dives as soon as its aim lies 30° below the horizon (lot P10.92): coming in
        // high, it passed over its target, too steep to turn down in the last 2 km.
        let dive = dist <= (st.v * 6.0).max(2_000.0) || (missile::is_glider(p) && m.alt - al >= GLIDE_DIVE_SLOPE * dist);
        if missile::is_faller(p) {
            // A free-fall bomb (lot P10.87 bis) steers its impact point: ballistic while its aim
            // lies beyond its arc, pitching down in proportion to the overshoot otherwise (never up:
            // without wings it cannot stretch its arc).
            let over = missile::fall_range(p, &st, al) - dist;
            a_v = missile::fall_command(&st) - (FALL_GAIN * over).clamp(0.0, 3.0 * missile::G);
        } else if !dive {
            let h_cmd = if dist <= prof.terminal_range { prof.terminal_alt } else { m.cruise };
            // A glide bomb glides at its speed down to its dive (lot P10.87).
            a_v = if missile::is_glider(p) { missile::glide_command(p, &st) } else { missile::hold_altitude(&st, h_cmd.max(al + 2.0)) };
        }
    } else if dist > (st.v * 15.0).max(10_000.0) {
        // Air target far away: mid-course at the target's altitude (the calibration path), then
        // full three-dimensional navigation for the last 15 s.
        a_v = missile::hold_altitude(&st, al);
    }
    m.los = Some((u.0, u.1, u.2, range));
    let (ns, horiz) = missile::step(p, &st, a_v, a_h, DT);
    // Closest approach within the step (relative motion taken as linear over 0.1 s): the munition
    // arrives when it passes the aim within `ARRIVAL_RADIUS`.
    let r0 = (u.0 * range, u.1 * range, u.2 * range);
    let dm = (horiz * math::sin(ns.psi), horiz * math::cos(ns.psi), ns.h - st.h);
    let r1 = (r0.0 + aim_vel.0 * DT - dm.0, r0.1 + aim_vel.1 * DT - dm.1, r0.2 + aim_vel.2 * DT - dm.2);
    let d = (r1.0 - r0.0, r1.1 - r0.1, r1.2 - r0.2);
    let dd = dot(d, d);
    let s_star = if dd > 0.0 { (-dot(r0, d) / dd).clamp(0.0, 1.0) } else { 0.0 };
    (m.lat, m.lon) = super::motion::destination(m.lat, m.lon, ns.psi, horiz);
    (m.spd, m.gamma, m.hdg, m.alt, m.t_flight, m.impulse) = (ns.v, ns.gamma, ns.psi, ns.h, ns.t, ns.impulse);
    if s_star < 1.0 {
        let c = (r0.0 + d.0 * s_star, r0.1 + d.1 * s_star, r0.2 + d.2 * s_star);
        let miss = math::sqrt(dot(c, c));
        if miss <= ARRIVAL_RADIUS { return Flight::Arrived(miss); }
    }
    // Lot P10.93: a munition reaching the ground or the sea near its surface or land aim bursts
    // there (a Geran-2 skimming in at 10 m touched down 100 m short and was lost as crashed).
    if m.alt < 0.0 && m.domain != 0 && range <= ARRIVAL_RADIUS { return Flight::Arrived(range); }
    if m.alt < 0.0 { return Flight::Ended(Loss::Crashed); }
    if missile::spent(p, &ns) || ns.t > missile::T_MAX { return Flight::Ended(Loss::Spent); }
    Flight::Flying
}

/// What a seeker can see.
struct SeekerEnv<'a> {
    units: &'a BTreeMap<UnitId, &'a Unit>,
    sigs: &'a sense::Signatures,
    fits: &'a sense::Fits,
    smodels: &'a sense::SensorModels,
    seed: u64,
    acoustics: &'a sense::Acoustics,
    month: u32,
    air: &'a [crate::flight::AirModel],
}

impl SeekerEnv<'_> {
    /// Acquisition range of a seeker against a unit seen from a point (lot P5.4): radar seekers
    /// scale with the fourth root of the radar cross-section by aspect, infrared and optical ones
    /// with the target's signature range; an anti-radiation seeker needs an emitter switched on.
    fn acquisition(&self, sk: &Seeker, m: &Munition, u: &Unit) -> f64 {
        let sig = self.sigs.of.get(&u.id).and_then(|i| self.sigs.models.get(*i as usize));
        let (d, brg_t2s) = super::motion::distance_bearing(u.lat, u.lon, m.lat, m.lon);
        let rel = brg_t2s - u.hdg;
        let elev = math::atan2(m.alt - u.alt, d.max(1.0));
        let cap = 3.0 * sk.range;
        match sk.kind {
            SeekerKind::ActiveRadar | SeekerKind::SemiActive | SeekerKind::HitToKill => {
                let rcs = sig.map(|s| sense::aspect(&s.rcs, rel, elev)).unwrap_or(SEEKER_REF_RCS).max(1e-4);
                (sk.range * math::sqrt(math::sqrt(rcs / SEEKER_REF_RCS))).min(cap)
            }
            SeekerKind::Infrared => {
                let ab = sense::ir_factor(u, self.air, rel, sense::on_afterburner(u, self.air));
                (sk.range * ab * sig.map(|s| sense::aspect(&s.ir, rel, elev)).unwrap_or(SEEKER_REF_IR) / SEEKER_REF_IR).min(cap)
            }
            SeekerKind::Optical => (sk.range * sig.map(|s| sense::aspect(&s.visual, rel, elev)).unwrap_or(SEEKER_REF_IR) / SEEKER_REF_IR).min(cap),
            SeekerKind::AntiRadiation => {
                let emitting = emitting_radar(u.id, self.fits, self.smodels).is_some();
                if emitting { sk.range } else { 0.0 }
            }
            // Acoustic homing (lot P5.7): the seeker's range in spherical spreading with 3 dB/km
            // absorption, scaled by the Baltic propagation of P4.6 (layers, shadow zones).
            SeekerKind::Acoustic => {
                let r = math::sqrt(d * d + (m.alt - u.alt) * (m.alt - u.alt)).max(10.0);
                let tl = self.acoustics.tl(m.lat, m.lon, self.month, (-m.alt).max(3.0), (-u.alt).max(3.0), 3, 3.0, r);
                let tl_ref = 20.0 * math::log10(r) + 0.003 * r;
                (sk.range * math::pow(10.0, (tl_ref - tl) / 40.0)).min(cap)
            }
        }
    }

    /// Angle between the munition's velocity and the direction to a unit, and the range.
    fn geometry(m: &Munition, u: &Unit) -> (f64, f64) {
        let (d, brg) = super::motion::distance_bearing(m.lat, m.lon, u.lat, u.lon);
        let dz = u.alt - m.alt;
        let r = math::sqrt(d * d + dz * dz).max(1.0);
        let los = (d * math::sin(brg) / r, d * math::cos(brg) / r, dz / r);
        let v = (math::cos(m.gamma) * math::sin(m.hdg), math::cos(m.gamma) * math::cos(m.hdg), math::sin(m.gamma));
        let c = (los.0 * v.0 + los.1 * v.1 + los.2 * v.2).clamp(-1.0, 1.0);
        (math::acos(c), r)
    }

    /// Angle off the munition's velocity and range to a point.
    fn geometry_to(m: &Munition, lat: f64, lon: f64, alt: f64) -> (f64, f64) {
        let (d, brg) = super::motion::distance_bearing(m.lat, m.lon, lat, lon);
        let dz = alt - m.alt;
        let r = math::sqrt(d * d + dz * dz).max(1.0);
        let los = (d * math::sin(brg) / r, d * math::cos(brg) / r, dz / r);
        let v = (math::cos(m.gamma) * math::sin(m.hdg), math::cos(m.gamma) * math::cos(m.hdg), math::sin(m.gamma));
        let c = (los.0 * v.0 + los.1 * v.1 + los.2 * v.2).clamp(-1.0, 1.0);
        (math::acos(c), r)
    }

    /// A decoy that draws the seeker off the unit `u` it is locked on (lot P5.6): each decoy of
    /// another side in view that counters this seeker gets one draw per munition. Aircraft
    /// chaff has a fixed chance. Other decoys may win later as their strength grows.
    fn seduction<'d>(&self, sk: &Seeker, m: &Munition, u: &Unit, decoys: &'d BTreeMap<u32, Decoy>, t: Tick) -> Option<&'d Decoy> {
        let s_t = match sk.kind {
            SeekerKind::ActiveRadar | SeekerKind::SemiActive | SeekerKind::HitToKill => {
                let sig = self.sigs.of.get(&u.id).and_then(|i| self.sigs.models.get(*i as usize));
                let (d, b) = super::motion::distance_bearing(u.lat, u.lon, m.lat, m.lon);
                sig.map(|s| sense::aspect(&s.rcs, b - u.hdg, math::atan2(m.alt - u.alt, d.max(1.0)))).filter(|x| *x > 0.0).unwrap_or(SEEKER_REF_RCS)
            }
            _ => 1.0,
        };
        for d in decoys.values() {
            if d.side == m.side || !d.kind.counters(sk.kind) { continue; }
            let (off, r) = Self::geometry_to(m, d.lat, d.lon, d.alt);
            if off > sk.half_fov || r > 1.3 * sk.range { continue; }
            if d.seduces(self.seed, m.id, sk.kind, s_t, t) { return Some(d); }
        }
        None
    }

    /// Point 7.2: a semi-active seeker sees what its shooter illuminates; an aircraft illuminates
    /// within its radar's limits (`airtactics::supported_by`).
    fn illuminated(&self, m: &Munition, u: &Unit) -> bool {
        match self.units.get(&m.shooter) {
            Some(s) if s.alive && m.domain == 0 && matches!(s.motion, super::Motion::Air(_)) => super::airtactics::supported_by(s, self.fits, self.smodels, u.lat, u.lon, u.alt, Some((u.spd, u.hdg))),
            Some(s) => s.alive,
            None => false,
        }
    }

    /// Point 7.2: a radar seeker (active or semi-active) looking down at a target in its Doppler
    /// notch.
    fn notched(sk: &Seeker, m: &Munition, u: &Unit) -> bool {
        matches!(sk.kind, SeekerKind::ActiveRadar | SeekerKind::SemiActive) && super::airtactics::seeker_notched(m, u)
    }

    /// An air-to-air missile fired by an aircraft (P, 20/12/2026: the tolerances of its seeker).
    fn air_to_air(&self, m: &Munition) -> bool {
        m.domain == 0 && self.units.get(&m.shooter).is_some_and(|s| sense::domain_of(s) == AIR)
    }

    /// The unit still seen by a locked seeker, if any.
    fn keep_lock<'u>(&'u self, sk: &Seeker, m: &Munition, id: UnitId, t: Tick) -> Option<&'u Unit> {
        let u = *self.units.get(&id)?;
        if !u.alive { return None; }
        if sk.kind == SeekerKind::SemiActive && !self.illuminated(m, u) { return None; }
        let (off, r) = Self::geometry(m, u);
        // Inside 100 m the fuze has it: the seeker cannot lose it any more.
        if r < 100.0 { return Some(u); }
        // In the notch, the lock is lost with `SEEKER_NOTCH_LOSS` a second (one draw a step).
        if m.domain == 0 && Self::notched(sk, m, u) {
            let loss = if self.air_to_air(m) { AIR_NOTCH_LOSS } else { super::airtactics::SEEKER_NOTCH_LOSS };
            let p = 1.0 - math::pow(1.0 - loss, DT);
            if crate::rng::uniform(self.seed, crate::rng::Stream::Notch, m.id as u64, t.0, u.id.0 as u64) < p { return None; }
        }
        (off <= 1.5 * sk.half_fov && r <= 1.3 * self.acquisition(sk, m, u)).then_some(u)
    }

    /// Search the field of view for the strongest unit of another side in the aimed domain; each
    /// candidate is seen with a probability rising from 0 at 90 % to 1 at 120 % of the range
    /// ratio (acquisition range over range).
    fn search<'u>(&'u self, sk: &Seeker, m: &Munition, t: Tick) -> Option<&'u Unit> {
        if sk.kind == SeekerKind::SemiActive && !self.units.get(&m.shooter).is_some_and(|s| s.alive) { return None; }
        let bit = [AIR, SURFACE, LAND, SUBSURFACE][m.domain as usize];
        let reach = 3.0 * sk.range;
        let dlat = reach / math::R_EARTH;
        let mut best: Option<(f64, &Unit)> = None;
        let a2a = self.air_to_air(m);
        let fov = if a2a { AIR_SEARCH_WIDEN * sk.half_fov } else { sk.half_fov };
        for u in self.units.values() {
            if !u.alive || u.side == m.side || sense::domain_of(u) & bit == 0 || (u.lat - m.lat).abs() > dlat { continue; }
            if matches!(m.domain, 1 | 2) && sk.kind != SeekerKind::Acoustic && let Aim::Unit(id) = m.aim && id != u.id { continue; }
            let (off, r) = Self::geometry(m, u);
            if off > fov || r > reach { continue; }
            // Point 7.2: nothing to see in the Doppler notch, nor what the shooter does not illuminate
            // (an air-to-air missile of an aircraft still sees a notched target, less often).
            let notched = m.domain == 0 && Self::notched(sk, m, u);
            if (notched && !a2a) || (m.domain == 0 && sk.kind == SeekerKind::SemiActive && !self.illuminated(m, u)) { continue; }
            let ratio = self.acquisition(sk, m, u) / r;
            let p = ((ratio - 0.9) / 0.3).clamp(0.0, 1.0) * if notched { AIR_NOTCH_SEEN } else { 1.0 };
            if p <= 0.0 || crate::rng::uniform(self.seed, crate::rng::Stream::Seeker, m.id as u64, t.0, u.id.0 as u64) >= p { continue; }
            if best.is_none_or(|(b, bu)| ratio > b || (ratio == b && u.id < bu.id)) { best = Some((ratio, u)); }
        }
        best.map(|(_, u)| u)
    }
}

/// Apply the effects of the weapon step to the units (lot P5.5): a killed aircraft is lost, a
/// damaged one aborts and returns to its base; hits on ships, submarines and ground targets go
/// to the damage model (lot P5.8).
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_effects(mut q: Query<&mut Unit, Without<super::transport::Aboard>>, clock: Res<Clock>, mut pending: ResMut<PendingEffects>, mut harms: ResMut<Harms>,
                            mut hulls: ResMut<super::damage::Hulls>, mut fits: ResMut<sense::Fits>, smodels: Res<sense::SensorModels>,
                            mut arsenals: ResMut<Arsenals>, mut log: ResMut<EngageLog>, mut vehicles: ResMut<super::combat::Vehicles>,
                            mut structs: ResMut<super::damage::Structures>, mut bases: ResMut<super::damage::Airbases>, comms: Res<super::comms::Comms>,
                            places: Res<super::damage::SensorPlaces>, mut attacks: ResMut<Attacks>) {
    if pending.0.is_empty() { return; }
    let mut list = std::mem::take(&mut pending.0);
    list.sort_by_key(|h| h.target);
    let t = clock.tick;
    let mut units: Vec<Mut<Unit>> = q.iter_mut().filter(|u| list.iter().any(|h| h.target == u.id)).collect();
    units.sort_by_key(|u| u.id);
    for u in units.iter_mut() {
        let uid = u.id;
        for (n, hit) in list.iter().filter(|h| h.target == uid).enumerate() {
            if !u.alive { break; }
            // Indirect fire (lot P10.64): blast and fragments on the vehicle, by distance and armour.
            // Lot P10.91: so too a bomb or missile striking an armoured or combat vehicle, rather
            // than the generic damage points of a structure.
            // Lot P10.92: an installation takes the damage points of the burst on its footprint
            // (all of them on it, falling off one lethal radius beyond), whatever the weapon, and is
            // put out of action past its threshold.
            if let Some(rule) = structs.rules.get(&uid).copied().filter(|r| r.function != super::damage::Function::GroundSystem)
                && (hit.outcome == Outcome::Impact) {
                let dmg = super::damage::structure_damage(hit.damage, hit.miss, rule.radius, hit.explosive);
                if dmg <= 0.0 { continue; }
                harms.0.entry(uid).or_default().hits += 1;
                let hull = hulls.0.entry(uid).or_insert_with(|| super::damage::Hull::new(super::damage::default_dp(LAND)));
                super::damage::hit(u, hull, t, clock.seed, dmg, hit.rel, false, hit.kind, &mut fits, &smodels, &mut arsenals, &mut log, n as u64);
                let was_out = structs.out.contains_key(&uid);
                if super::damage::lost(hull) { u.alive = false; u.spd = 0.0; log.push(Event::Sunk { t, unit: uid }); }
                else { super::damage::check_out(u, hull, t, &mut structs, &mut fits, &mut arsenals, &mut log); }
                // Lot P10.95: the aircraft in a shelter or hangar share its fate; a burst on a base can
                // reach the aircraft on its open parking.
                if matches!(rule.function, super::damage::Function::AircraftShelter | super::damage::Function::Hangar) {
                    if !u.alive { bases.hit_shelters.push((uid, true, t)); }
                    else if !was_out && let Some(o) = structs.out.get(&uid) { bases.hit_shelters.push((uid, false, o.until)); }
                }
                bases.bursts.push(super::damage::Burst { lat: u.lat, lon: u.lon, explosive: hit.explosive, miss: hit.miss, salt: u64::from(hit.salt) << 8 | n as u64 });
                continue;
            }
            let vehicle_hit = hit.outcome == Outcome::Impact && vehicles.0.contains_key(&uid) && sense::domain_of(u) & LAND != 0;
            if hit.kind == WeaponKind::Indirect || vehicle_hit {
                let speed = u.max_speed;
                let effect = super::combat::blast(clock.seed, hit.salt, u, vehicles.0.get_mut(&uid), hit.miss, hit.explosive);
                log.push(Event::Blast { t, munition: hit.salt, target: uid, miss: hit.miss, effect });
                bases.bursts.push(super::damage::Burst { lat: u.lat, lon: u.lon, explosive: hit.explosive, miss: hit.miss, salt: u64::from(hit.salt) << 8 | n as u64 });
                if effect != super::combat::Effect::None { harms.0.entry(uid).or_default().hits += 1; }
                // A soft ground system harmed but not destroyed is out of action (lot P10.92).
                if effect == super::combat::Effect::Damaged && let Some(rule) = structs.rules.get(&uid).copied() {
                    super::damage::put_out(u, speed, &rule, t, &mut structs, &mut fits, &mut arsenals, &mut log);
                }
                continue;
            }
            let h = harms.0.entry(uid).or_default();
            h.hits += hit.hits.max(1);
            match hit.outcome {
                Outcome::Killed => { u.alive = false; u.spd = 0.0; }
                Outcome::Damaged => {
                    h.aborted = true;
                    // P, 21/12/2026: the hit ends a standing attack order (the player may give it again).
                    attacks.0.remove(&uid);
                    if u.home.is_some() && !matches!(u.task, super::Task::Grounded { .. }) { u.task = super::Task::ReturnToBase; }
                }
                Outcome::Impact => {
                    // Ships, submarines, vehicles, installations: the damage model (lot P5.8).
                    let dom = sense::domain_of(u);
                    let hull = hulls.0.entry(uid).or_insert_with(|| super::damage::Hull::new(super::damage::default_dp(dom)));
                    // Lot M28 (point 1b.1): the published places of its sensors, before the first hit.
                    super::damage::lay_out(hull, uid, &fits, &smodels, &arsenals, &places);
                    super::damage::hit(u, hull, t, clock.seed, hit.damage, hit.rel, hit.below, hit.kind, &mut fits, &smodels, &mut arsenals, &mut log, n as u64);
                    if hit.radar_hit {
                        super::damage::disable_radars(uid, hull, t, &mut fits, &smodels, &mut log);
                    }
                    // Lot P10.105: a drone boat whose control system is destroyed is lost to its
                    // operator, as good as sunk (Beall's staying power, fitted on ships, keeps a
                    // one-tonne boat afloat under dozens of 30 mm hits).
                    let uncrewed = comms.fits.get(&uid).is_some_and(|v| v.iter().any(|f| comms.models.get(f.model as usize).is_some_and(|m| super::comms::is_operator(m.family))));
                    // Lot P10.106: so too with its propulsion destroyed (dead in the water, it can no
                    // longer reach a target).
                    let gone = |k| hull.state_of(k) == Some(super::damage::SysState::Destroyed);
                    let adrift = uncrewed && dom == SURFACE && (gone(super::damage::SysKind::Command) || gone(super::damage::SysKind::Propulsion));
                    if super::damage::lost(hull) || adrift { u.alive = false; u.spd = 0.0; log.push(Event::Sunk { t, unit: uid }); }
                }
                Outcome::Unharmed => {}
            }
        }
    }
}

/// Depression of the aim (tan 30°) at which a glide bomb leaves its glide for its dive (lot P10.92).
const GLIDE_DIVE_SLOPE: f64 = 0.577;

/// Length of the tow line of a towed decoy (m).
const TOW_LENGTH: f64 = 100.0;
/// Range at which a missile approach warner sees an infrared or acoustic homer (m); radar
/// homers are heard by the radar warner as soon as they lock.
const WARNING_RANGE: f64 = 5_000.0;

/// Release decoys against the homers locked on each unit (lot P5.6): chaff and flares a few
/// seconds before impact (6 s for an aircraft, 30 s for a ship's seduction chaff), one per
/// launcher cycle; a towed decoy streamed once; acoustic decoys against a torpedo.
fn dispense(t: Tick, units: &BTreeMap<UnitId, &Unit>, models: &WeaponModels, arsenals: &mut Arsenals, mun: &mut Munitions, log: &mut EngageLog) {
    if mun.live.is_empty() { return; }
    let mut wanted: std::collections::BTreeSet<(UnitId, DecoyKind)> = Default::default();
    for m in mun.live.values() {
        let (Some(id), None) = (m.lock, m.decoy) else { continue };
        let Some(sk) = models.0.get(m.weapon as usize).and_then(|w| w.seeker) else { continue };
        let Some(u) = units.get(&id) else { continue };
        let dh = super::motion::distance(m.lat, m.lon, u.lat, u.lon);
        let warned = matches!(sk.kind, SeekerKind::ActiveRadar | SeekerKind::SemiActive | SeekerKind::HitToKill) || dh <= WARNING_RANGE;
        if !warned { continue; }
        let tgo = dh / m.spd.max(50.0);
        let window = if sense::domain_of(u) == AIR { 6.0 } else { 30.0 };
        for k in [DecoyKind::Towed, DecoyKind::Chaff, DecoyKind::Flare, DecoyKind::Acoustic] {
            if !k.counters(sk.kind) { continue; }
            if k == DecoyKind::Towed || tgo <= window || k == DecoyKind::Acoustic { wanted.insert((id, k)); }
        }
    }
    for (id, k) in wanted {
        let Some(u) = units.get(&id).copied() else { continue };
        if k == DecoyKind::Towed && mun.decoys.values().any(|d| d.owner == id && d.kind == DecoyKind::Towed) { continue; }
        let Some(a) = arsenals.0.get_mut(&id) else { continue };
        let Some(l) = a.launchers.iter_mut().find(|l| l.ready > 0 && t >= l.next && models.0.get(l.weapon as usize).is_some_and(|w| w.decoy == Some(k))) else { continue };
        l.ready -= 1;
        l.next = Tick(t.0 + l.cycle.max(1));
        let air = sense::domain_of(u) == AIR;
        let (bloom, life, strength) = match k {
            DecoyKind::Chaff if air => (1.0, 20.0, AIR_CHAFF_STRENGTH),
            DecoyKind::Chaff => (10.0, 240.0, 3000.0),
            DecoyKind::Flare => (0.3, 5.0, 3.0),
            DecoyKind::Towed => (0.0, 1e9, 4.0),
            DecoyKind::Acoustic => (0.0, 300.0, 3.0),
        };
        let did = mun.next_decoy;
        mun.next_decoy += 1;
        mun.decoys.insert(did, Decoy { id: did, kind: k, owner: id, side: u.side, lat: u.lat, lon: u.lon, alt: u.alt, born: t, bloom, life, strength });
        log.push(Event::Decoy { t, unit: id, decoy: did, kind: k });
    }
}

fn anti_radiation(w: &WeaponModel) -> bool {
    w.seeker.is_some_and(|s| s.kind == SeekerKind::AntiRadiation)
}

/// Registry 48.16 (STORM game rule): reach of an anti-radiation missile against the radar, in
/// lethal radii of its warhead. Its fragments shred antennas and waveguides well beyond the
/// radius that destroys a hard body: a HARM (25.7 kg of explosive, lethal radius about 12 m)
/// arriving 19 to 20 m from a 96L6 or a Tor used to leave it untouched.
pub const ARM_REACH: f64 = 2.5;

/// Registry 48.16 (STORM game rule): how long an anti-radiation seeker remembers the radar it
/// homed on after the emitter goes silent (s): a radar switched off in the last seconds is hit.
pub const ARM_MEMORY: f64 = 10.0;

/// True when the unit carries a radar that can emit (on or off).
fn radar_fitted(id: UnitId, fits: &sense::Fits, models: &sense::SensorModels) -> bool {
    fits.0.get(&id).is_some_and(|v| v.iter().filter_map(|f| models.0.get(f.model as usize))
        .any(|s| s.kind == sense::SensorKind::Radar && s.emitter.is_some()))
}

/// True when munition `mid` lost its lock on unit `id` less than `ARM_MEMORY` before `t`
/// (read back from the engagement log, newest first).
pub(super) fn recent_lock(log: &[Event], mid: u32, id: UnitId, t: Tick) -> bool {
    let since = t.0.saturating_sub((ARM_MEMORY / crate::time::TICK_S) as u64);
    let mut lost = false;
    for e in log.iter().rev() {
        match *e {
            Event::LockLost { t: te, munition } if munition == mid => {
                if te.0 < since { return false; }
                lost = true;
            }
            Event::Lock { munition, target, .. } if munition == mid => return lost && target == id,
            _ => {}
        }
    }
    false
}

/// None for a silent site, otherwise whether it covers area air defence (TA-05).
fn emitting_radar(id: UnitId, fits: &sense::Fits, models: &sense::SensorModels) -> Option<bool> {
    fits.0.get(&id)?.iter().filter(|f| f.on).filter_map(|f| models.0.get(f.model as usize))
        .filter(|s| s.kind == sense::SensorKind::Radar && s.emitter.is_some())
        .map(|s| s.domains & AIR != 0 && s.range_max >= 80_000.0).max()
}

/// Share of an interceptor's reach used against a ballistic missile (lot P11.7, playful value).
pub const BALLISTIC_MARGIN: f64 = 0.4;

/// Automatic engagement, once a second (lot P5.9, decisions 6 and 7):
/// - self-defence and area defence, whatever the rules: each munition of another side seen by
///   the side's radars is engaged by the unit's longest-reaching weapon that covers it (two
///   interceptors at most in the air or in salvo per munition and side); as the threat closes,
///   the shorter layers take over: long-range missiles, then short-range ones, then guns;
/// - weapons free: each confirmed contact of another side within an envelope is engaged
///   (two rounds against aircraft, one otherwise), unless the side already has as many in the
///   air or in salvo against it.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn auto_engage(q: Query<&Unit, Without<super::transport::Aboard>>, clock: Res<Clock>, models: Res<WeaponModels>, pics: Res<Pictures>, threats: Res<sense::Threats>,
                          roe: Res<Roe>, mun: Res<Munitions>, bats: Res<Batteries>, fits: Res<sense::Fits>, smodels: Res<sense::SensorModels>,
                          mut arsenals: ResMut<Arsenals>, mut reach: ResMut<ReachCache>, comms: Res<super::comms::Comms>, harms: Res<Harms>,
                          (attacks, doc, dr, log, loiter, hulls, ew, vehicles, direct_models, (geo, grid, plans, st, wdoc, rx, shapes, lines, keep, economy, logistics, strike_plans)): (Res<Attacks>, Res<Doctrine>, Res<DomainRoe>, Res<EngageLog>, Res<Loiterers>, Res<super::damage::Hulls>, Res<super::early_warning::EarlyWarning>, Res<super::combat::Vehicles>, Res<super::combat::DirectModels>,
                              (Res<super::geopol::Geopolitics>, Res<super::geopol::GeoGrid>, Res<super::missions::Plans>, Res<super::damage::Structures>, Res<WeaponDoctrine>, Res<RoeExt>, Res<super::shapes::Shapes>, Res<super::strikes::ReleaseLines>, Res<FireReserve>, Res<AmmoEconomy>, Res<super::logistics::Logistics>, Res<super::strikes::StrikePlans>))) {
    use super::comms::{Q_AAW, Q_PICTURE};
    let reach = std::cell::RefCell::new(&mut reach.0);
    if arsenals.0.is_empty() { return; }
    let t = clock.tick;
    let units: BTreeMap<UnitId, &Unit> = q.iter().map(|u| (u.id, u)).collect();
    let mut protected = BTreeMap::<u8, Vec<&Unit>>::new();
    if !economy.sides.is_empty() || economy.units.values().any(|&on| on) {
        for objective in &plans.objectives {
            if let super::missions::ObjectiveKind::Protect { units: ids } = &objective.kind {
                protected.entry(objective.side).or_default().extend(
                    ids.iter().filter_map(|id| units.get(id).copied())
                        .filter(|u| u.alive && u.side == objective.side),
                );
            }
        }
    }
    // Fire-control channels by shooter or battery, and target-sharing groups (lot P6.8).
    let mut pools = Pools::new(&bats, &arsenals, &units, &fits, &smodels, &mun);
    // Rounds already committed by each side (or battery on its own) against each aim.
    // Lot P9.3: the units ordered to attack the same contact share one count, so that the
    // rounds are not doubled between them.
    const SHARED: u32 = u32::MAX;
    let attacked: std::collections::BTreeSet<(u8, u32)> = attacks.0.iter().filter_map(|(id, c)| units.get(id).map(|u| (u.side, *c))).collect();
    let group = |pools: &Pools, side: u8, s: UnitId, k: Aim2| if matches!(k, Aim2::Contact(c) if attacked.contains(&(side, c))) { SHARED } else { pools.group(s) };
    let mut committed: BTreeMap<(u8, u32, Aim2), u32> = BTreeMap::new();
    // A round laid on a unit by its shooter's own fire control (lot P10.105) counts against the
    // contact of that unit.
    let of = |side: u8, a: Aim| Aim2::of(a).or_else(|| match a {
        Aim::Unit(uid) => pics.0.get(&side).and_then(|p| p.tracks.values().find(|tr| tr.src == uid && tr.hits >= 3)).map(|tr| Aim2::Contact(tr.contact)),
        _ => None,
    });
    for m in mun.live.values() { if let Some(k) = of(m.side, m.aim) { *committed.entry((m.side, group(&pools, m.side, m.shooter, k), k)).or_default() += 1; } }
    for (id, a) in arsenals.0.iter() {
        let Some(u) = units.get(id) else { continue };
        for l in a.launchers.iter() { if let (Some(sv), Some(k)) = (l.salvo, l.salvo.and_then(|s| of(u.side, s.aim))) { *committed.entry((u.side, group(&pools, u.side, *id, k), k)).or_default() += sv.left; } }
    }
	
     // Patch perso
    let is_missile = |w: u32| models.0.get(w as usize).is_some_and(|m| m.kind == WeaponKind::Missile);

    let mut observe: std::collections::BTreeSet<(UnitId, ObserveKey)> =
        std::collections::BTreeSet::new();

    // Count by site even if two contacts or two fire-control groups name the same radar.
    let mut arm_homing = std::collections::BTreeSet::new();
    let mut count_arm = |side, weapon: u32, aim| {
        if let Aim::Unit(uid) = aim && models.0.get(weapon as usize).is_some_and(anti_radiation) {
            arm_homing.insert((side, uid));
        }
    };
    // Missiles already in flight.
    for m in mun.live.values() {
        count_arm(m.side, m.weapon, m.aim);
        if is_missile(m.weapon)
            && let Some(k) = ObserveKey::of(m.aim) {
                observe.insert((m.shooter, k));
            }
    }

    // Missiles still queued in automatic or manual salvoes.
    for (&unit_id, a) in arsenals.0.iter() {
        for l in &a.launchers {
            if let Some(sv) = l.salvo && let Some(u) = units.get(&unit_id) { count_arm(u.side, l.weapon, sv.aim); }
            if let Some(sv) = l.salvo
                && is_missile(l.weapon)
                    && let Some(k) = ObserveKey::of(sv.aim) {
                        observe.insert((unit_id, k));
                    }
        }
    }	
	
	
	
	
	
    // P, 21/12/2026: aircraft each side's air-to-air missiles in flight go to (the unit they lock,
    // else the one behind the contact they were fired at): one missile at a time per aircraft.
    let mut air_homing: std::collections::BTreeSet<(u8, UnitId)> = mun.live.values()
        .filter(|m| m.domain == 0 && is_missile(m.weapon))
        .filter_map(|m| m.lock.or_else(|| match m.aim {
            Aim::Contact(c) => pics.0.get(&m.side).and_then(|p| p.tracks.get(&c)).map(|tr| tr.src),
            _ => None,
        }).map(|id| (m.side, id)))
        .collect();
    // Lot P10.69: unguided indirect rounds each side fired at each contact within the mission
    // window (from the engagement log, newest first).
    let arty_w = |w: u32| models.0.get(w as usize).is_some_and(|m| m.kind == WeaponKind::Indirect && m.cep[1] > 0.0);
    let mut fired: BTreeMap<(u8, u32), u32> = BTreeMap::new(); // (side, target unit id)
    if arsenals.0.values().any(|a| a.launchers.iter().any(|l| arty_w(l.weapon))) {
        let from = t.0.saturating_sub(100 * ARTY_MISSION_S);
        for e in log.0.iter().rev() {
            let Event::Launch { t: te, shooter, weapon, aim, .. } = e else { continue };
            if te.0 < from { break; }
            // Counted by the unit behind the contact: two tracks of one target share a mission.
            if let (Aim::Contact(c), Some(su)) = (aim, units.get(shooter)) && arty_w(*weapon)
                && let Some(tr) = pics.0.get(&su.side).and_then(|p| p.tracks.get(c)) { *fired.entry((su.side, tr.src.0)).or_default() += 1; }
        }
    }
    // Aim points of the munitions in flight by side, read once per call (the munitions do not change
    // during this system): torpedoes fired at an estimated point, and loitering munitions. Each unit
    // used to walk every munition in flight for every contact (lot P17 brought many loitering
    // munitions: the 2,000-unit demo fell from about 100x to under 2x). Same counts, same fingerprints.
    let mut point_aims: BTreeMap<u8, Vec<(f64, f64)>> = BTreeMap::new();
    let mut loiter_aims: BTreeMap<u8, Vec<(f64, f64)>> = BTreeMap::new();
    for m in mun.live.values() {
        if matches!(m.aim, Aim::Point { .. }) { point_aims.entry(m.side).or_default().push((m.aim_point.0, m.aim_point.1)); }
        if loiter.0.contains_key(&m.weapon) { loiter_aims.entry(m.side).or_default().push((m.aim_point.0, m.aim_point.1)); }
    }
    // Unit-sphere positions of every contact of every side, read once: the chord between a unit
    // and a contact is a strict lower bound of their great-circle distance, so a contact whose
    // chord already exceeds the unit's longest reach in that domain cannot be engaged and is
    // skipped before the costly checks (same decisions, same fingerprints).
    let unit_vec = |lat: f64, lon: f64| { let c = math::cos(lat); [c * math::cos(lon), c * math::sin(lon), math::sin(lat)] };
    let track_vec: BTreeMap<(u8, u32), [f64; 3]> = pics.0.iter()
        .flat_map(|(&side, p)| p.tracks.values().map(move |tr| ((side, tr.contact), (tr.lat, tr.lon))))
        .map(|(k, (la, lo))| (k, unit_vec(la, lo))).collect();
    // Registry 55.7 (performance): the confirmed contacts of each side, read once, in contact order
    // with their domain index and unit vector, and sorted by the vector's third component (the
    // chord between two points is at least the difference of that component): each unit tests the
    // exact chord only for the contacts in the band its longest reach allows, then takes them in
    // contact order as before. Same contacts, same order, same fingerprints.
    let side_tracks: BTreeMap<u8, SideTracks> = pics.0.iter().map(|(&side, p)| {
        let list: Vec<SideTrack> = p.confirmed().map(|tr| {
            let dom = if tr.domain != 0 { tr.domain } else { tr.sensed };
            (tr, domain_index(dom), track_vec.get(&(side, tr.contact)).copied())
        }).collect();
        let mut by_z: Vec<(f64, usize)> = list.iter().enumerate().filter_map(|(k, x)| x.2.map(|v| (v[2], k))).collect();
        by_z.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let always: Vec<usize> = list.iter().enumerate().filter(|(_, x)| x.2.is_none()).map(|(k, _)| k).collect();
        (side, SideTracks { list, by_z, always })
    }).collect();
    // Point 27.19 (danger close): live friendly ground units and ships by side, read once.
    let mut friends: BTreeMap<u8, Vec<(UnitId, f64, f64)>> = BTreeMap::new();
    for x in units.values() {
        if x.alive && matches!(x.motion, super::Motion::Ground(_) | super::Motion::Sea(_)) { friends.entry(x.side).or_default().push((x.id, x.lat, x.lon)); }
    }
    let ids: Vec<UnitId> = arsenals.0.keys().copied().collect();
    for id in ids {
        let Some(u) = units.get(&id).copied() else { continue };
        // Point 26.33: neutral units do not fire, not even in self-defence (decision of P).
        if !u.alive || u.neutral() { continue; }
        // P, 21/12/2026 (TA-03: a MiG-31BM on the runway fired an R-37M at a contact 14 km off): an
        // aircraft on the ground fires no air-to-air missile (nor anything else on its own).
        if matches!(u.task, super::Task::Grounded { .. }) && matches!(u.motion, super::Motion::Air(_)) { continue; }
        // P, 21/12/2026: a damaged aircraft (it aborts its mission) no longer fires on its own; an
        // attack order given after the hit still fires.
        if sense::domain_of(u) == AIR && harms.0.get(&id).is_some_and(|h| h.aborted) && !attacks.0.contains_key(&id) { continue; }
        // Lot P9.5: rules by domain of the contact; open for at least one, or nothing on its own.
        // Point 27.19: "tight" means the same as in direct fire: the identified contacts (and the
        // air contacts held by radar that do not answer the IFF, as for a fire order) are engaged
        // on the unit's own; before, these weapons needed weapons free.
        let free_somewhere = if rx.zones.is_empty() { roe.any_open(u, &doc, &dr) } else { roe.any_open_ext(u, &doc, &dr, &rx) };
        let a = arsenals.0.get_mut(&id).expect("key just read");
        let save_ammo = economy.on(u.side, id);
        let distant = |lat: f64, lon: f64, alt: f64, slant: f64| {
            slant >= ECONOMY_NEAR && protected.get(&u.side).is_none_or(|list| list.iter().all(|p| {
                burst_distance(super::motion::distance(lat, lon, p.lat, p.lon), alt - p.alt) >= ECONOMY_NEAR
            }))
        };
        let interceptor = |w: &WeaponModel| matches!(w.kind, WeaponKind::Missile | WeaponKind::Gun)
            && !tank_mg(id, w, &vehicles, &direct_models);
        // Choose a free launcher covering a point at `dist` (3D) on bearing `brg` in domain `d`.
        // `target_alt`: altitude of what is engaged; `margin`: share of the reach used.
        // `small`: a small craft (lot P10.104), left to guns, rockets and light missiles.
        let pick = |a: &Arsenal, free: bool, d: usize, dist: f64, brg: f64, defence: bool, target_alt: f64, closing: f64, margin: f64, small: bool, allow_arm: bool, hold_expensive: bool, incoming: Option<(f64, bool)>| -> Option<usize> {
            let mut best: Option<(f64, usize)> = None;
            for (li, l) in a.launchers.iter().enumerate() {
                if l.salvo.is_some() || l.ready == 0 { continue; }
                let Some(m) = models.0.get(l.weapon as usize) else { continue };
                if m.decoy.is_some() || !matches!(m.kind, WeaponKind::Missile | WeaponKind::Gun | WeaponKind::Torpedo | WeaponKind::Rocket | WeaponKind::Indirect) { continue; }
                if !allow_arm && anti_radiation(m) { continue; }
                if defence && !interceptor(m) { continue; }
                // Registry 50.9 (TA-07 bis: Strela-10 missiles intercepting Hellfire): an infrared
                // missile does not engage a small munition (an anti-tank missile, a rocket): its
                // motor has burnt out, too faint and too small a target for the seeker.
                if let Some((area, slow_drone)) = incoming
                    && m.seeker.is_some_and(|s| s.kind == SeekerKind::Infrared)
                    && ir_small_target(m, area, slow_drone, sense::domain_of(u) == LAND) { continue; }
                if hold_expensive && costly_interceptor(m, logistics.masses.get(&l.weapon).copied().unwrap_or(0.0)) { continue; }
                let dist = if d == 0 && tank_mg(id, m, &vehicles, &direct_models) {
                    let slant = burst_distance(dist, target_alt - u.alt);
                    if slant > support::MG_LIMIT { continue; }
                    slant
                } else { dist };
                if d == 2 && m.kind == WeaponKind::Gun && sense::domain_of(u) == AIR
                    && (l.ready < support::BURST || u.alt - target_alt > support::LOW_PASS) { continue; }
                if small && d == 1 && (m.kind == WeaponKind::Torpedo || (m.kind == WeaponKind::Missile && m.range_max[0] <= 0.0 && m.explosive > SMALL_CRAFT_HEAVY)) { continue; }
                if m.range_max[d] <= 0.0 || dist < m.range_min[d] || !in_arcs(l.arcs, u, brg) { continue; }
                // A missile fires within what it can actually fly from here (launch altitude and
                // speed, target altitude), not the range published at its best launch.
                let limit = match &m.kin {
                    // Against a ballistic missile (lot P11.7) the published range is cut too.
                    Some(p) => {
                        let r = reach_from(&mut reach.borrow_mut(), l.weapon, m, p, u, d, target_alt, closing);
                        // P, 20/12/2026 (TA-02): an aircraft at an aircraft takes its share of the
                        // shorter of the published range and the reach (shots at 92 km went out).
                        if d == 0 && margin > BALLISTIC_MARGIN && sense::domain_of(u) == AIR { margin * m.range_max[d].min(r) }
                        else { (if margin <= BALLISTIC_MARGIN { margin * m.range_max[d] } else { m.range_max[d] }).min(margin * r) }
                    }
                    // A torpedo without a wire runs to where the target was: fired close, at a
                    // third of its run, so that its seeker finds the target there.
                    None if m.kind == WeaponKind::Torpedo && !m.wire => m.range_max[d] * margin.min(TORPEDO_FREE_SHOT),
                    None => m.range_max[d] * margin,
                };
                let limit = if d == 0 { ground_aa_range(u, m, &vehicles, &direct_models).map_or(limit, |r| r.min(limit)) } else { limit };
                if dist > limit { continue; }
                if d == 0 && t < l.next && ground_aa_range(u, m, &vehicles, &direct_models).is_some() { continue; }
                if m.needs_channel && !free { continue; }
                if best.is_none_or(|(r, _)| m.range_max[d] > r) { best = Some((m.range_max[d], li)); }
            }
            best.map(|(_, li)| li)
        };
        // Defence against munitions, nearest first: ships and ground units against the
        // munitions striking surface or land targets (anti-air missiles are left to the
        // aircraft's own countermeasures; interceptors and gun shells are never engaged).
        let defends = matches!(sense::domain_of(u), SURFACE | LAND);
        // Registry 50.10 (TA-09, 25/12/2026: no F-16 ever fired at a Kh-101 or a Geran-2): an
        // aircraft in flight engages the slow, low munitions its side sees, cruise missiles and
        // one-way attack drones, with its air-to-air missiles and its gun; never a ballistic or
        // a fast missile, a bomb or a rocket.
        let fighter = sense::domain_of(u) == AIR;
        // P33: reserve missiles even outside gun range or between bursts.
        let gun = if fighter { support::fighter_gun(a, &models) } else { None };
        let queue_burst = |l: &mut Launcher, dist: f64, brg: f64, aim: Aim| {
            if dist > support::LOW_PASS || l.salvo.is_some() || t < l.next || !in_arcs(l.arcs, u, brg) { return false; }
            l.salvo = Some(Salvo { aim, left: support::BURST, auto: true });
            true
        };
        let slow_low = |m: &Munition| m.spd < AIR_INTERCEPT_SPEED && m.alt < AIR_INTERCEPT_ALT && !ew.ballistic.contains(&m.weapon)
            && models.0.get(m.weapon as usize).is_some_and(|w| w.kind == WeaponKind::Missile);
        // Registry 26.53: the longest air reach of the unit's defensive weapons (missiles and guns,
        // the only ones `pick` takes in defence, never beyond their published range): a munition
        // surely farther, from the latitudes alone, could not be engaged and is not measured; a
        // unit without such a weapon skips the list. Same shots as before.
        let air_reach = a.launchers.iter().filter_map(|l| models.0.get(l.weapon as usize))
            .filter(|m| interceptor(m)).map(|m| m.range_max[0]).fold(0.0, f64::max);
        if (defends || fighter) && air_reach > 0.0 && let Some(seen) = threats.0.get(&u.side) {
            let mut list: Vec<(f64, u32, f64)> = seen.keys().filter(|&&mid| threats.seen(u.side, mid, t)).filter_map(|&mid| {
                let m = mun.live.get(&mid)?;
                if (m.lat - u.lat).abs() * math::R_EARTH > air_reach + 1.0 { return None; }
                // Gun shells are not engaged: too many, too short a flight (lot P10.43).
                // Nor unguided indirect fire (no counter-rocket, artillery and mortar defence, lot P10.64).
                let shell = models.0.get(m.weapon as usize).is_some_and(|w| w.kind == WeaponKind::Gun || (w.kind == WeaponKind::Indirect && w.cep[1] > 0.0));
                (m.side != u.side && m.domain != 0 && !shell && !matches!(m.aim, Aim::Munition(_)) && (!fighter || slow_low(m))).then(|| {
                    let (dh, brg) = super::motion::distance_bearing(u.lat, u.lon, m.lat, m.lon);
                    (math::sqrt(dh * dh + (m.alt - u.alt) * (m.alt - u.alt)), mid, brg)
                })
            }).collect();
            list.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
            // Registry 52.2 (STORM game rule, P 26/12/2026; tutorial TA-09 bis: 12 of 32 Aster 30
            // ended "target gone", two per cruise missile, although the player had set one round
            // per air target): at most two interceptors per incoming munition by side or pool, or
            // the air rounds of the weapon doctrine when the player has set them for the unit or
            // its side, held to 1..=2. Without such a setting the cap stays two (the default air
            // rounds of the doctrine, one, does not apply here), so scenarios keep their fingerprint.
            let mun_cap = wdoc.explicit_rounds(u.side, id, 0).map_or(2, |r| r.clamp(1, 2));
            for (dist, mid, brg) in list {
                let key = (u.side, pools.group(id), Aim2::Munition(mid));
                if committed.get(&key).copied().unwrap_or(0) >= mun_cap { continue; }
                if let Some(li) = gun && support::slow_drone(&mun.live[&mid], &models) {
                    if queue_burst(&mut a.launchers[li], dist, brg, Aim::Munition(mid)) {
                        *committed.entry(key).or_default() += 1;
                    }
                    continue;
                }
                let h = pools.free(id, a.channels);
                let (talt, closing) = mun.live.get(&mid).map(|m| (m.alt, m.spd * math::cos(m.hdg - brg - math::PI))).unwrap_or((0.0, 0.0));
                // Lot P11.7: against a ballistic missile the shot waits for half the reach (a long
                // shot at a target falling at several kilometres a second misses).
                let ballistic = mun.live.get(&mid).is_some_and(|m| ew.ballistic.contains(&m.weapon));
                let drone = &mun.live[&mid];
                let slow_drone = !ballistic && support::slow_one_way(drone, &models);
                let incoming = models.0.get(drone.weapon as usize).map(|w| (w.rcs, slow_drone));
                let hold_expensive = save_ammo && slow_drone && distant(drone.lat, drone.lon, drone.alt, dist);
                let Some(li) = pick(a, h, 0, dist, brg, true, talt, closing,
                    if ballistic { BALLISTIC_MARGIN } else { 0.9 }, false, false, hold_expensive, incoming) else { continue };
                a.launchers[li].salvo = Some(Salvo { aim: Aim::Munition(mid), left: 1, auto: true });
                *committed.entry(key).or_default() += 1;
                if models.0.get(a.launchers[li].weapon as usize).is_some_and(|m| m.needs_channel) { pools.take(id); }
            }
        }
        // Lot P9.3: a contact the player ordered the unit to attack comes first, whatever the
        // rules; the others only with weapons free.
        let ordered = attacks.0.get(&id).copied();
        if !free_somewhere && ordered.is_none() { continue; }
        let Some(pic) = pics.0.get(&u.side) else { continue };
        let mates: Vec<UnitId> = bats.0.iter().filter(|b| b.members.contains(&id) || b.cp == Some(id)).flat_map(|b| b.members.iter().chain(b.cp.iter()).copied()).collect();
        // Lot P12.2: automatic fire stays under the side's allowed escalation level (lot P12.7:
        // the AI's attack orders as well).
        let caps = super::geopol::Caps { g: &geo, grid: grid.0.as_deref(), plans: &plans, st: &st };
        let first = ordered.and_then(|c| pic.tracks.get(&c)).filter(|tr| !caps.ai_side(u.side) || caps.auto_ok(u, units.get(&tr.src).copied(), tr.lat, tr.lon, t));
        // Longest reach of the unit's launchers by domain index (an upper bound of what `pick` accepts).
        let mut reach_max = [0.0f64; 4];
        for l in a.launchers.iter() {
            if let Some(m) = models.0.get(l.weapon as usize) { for (k, r) in reach_max.iter_mut().enumerate() { *r = r.max(m.range_max[k]); } }
        }
        let uv = unit_vec(u.lat, u.lon);
        // The confirmed contacts within the unit's reach (chord to the contact no longer than the
        // longest reach in its domain, plus a metre), in contact order; none without weapons free.
        let near: Vec<&sense::Track> = match side_tracks.get(&u.side) {
            Some(st) if free_somewhere => {
                let within = |k: usize| {
                    let (_, d, v) = st.list[k];
                    let Some(d) = d else { return false };
                    let Some(v) = v else { return true };
                    let chord = math::sqrt(math::sq(v[0] - uv[0]) + math::sq(v[1] - uv[1]) + math::sq(v[2] - uv[2])) * math::R_EARTH;
                    chord <= reach_max[d] + 1.0
                };
                // Band in the third component, widened against rounding: a superset of the chord test.
                let band = (reach_max.iter().fold(0.0f64, |a, &b| a.max(b)) + 1.0) / math::R_EARTH * (1.0 + 1e-9) + 1e-12;
                let lo = st.by_z.partition_point(|x| x.0 < uv[2] - band);
                let hi = st.by_z.partition_point(|x| x.0 <= uv[2] + band);
                let mut ks: Vec<usize> = st.by_z[lo..hi].iter().map(|x| x.1).chain(st.always.iter().copied()).filter(|&k| within(k)).collect();
                ks.sort_unstable();
                ks.into_iter().map(|k| st.list[k].0).collect()
            }
            _ => Vec::new(),
        };
        let mission = plans.assigned.get(&id).and_then(|m| plans.missions.get(m));
        let strike = mission.and_then(|m| match m.kind {
            super::missions::MissionKind::Strike { zone, domains, .. } => Some((m.id, zone, domains)), _ => None,
        });
        // A strict line opens one decision window. Do not spend remaining stores
        // on the way home after the mission has released its aircraft.
        let hold_strike = !lines.0.is_empty() && matches!(u.motion, super::Motion::Air(_)) && match mission {
            Some(m) => lines.0.contains_key(&m.id) && m.legs.get(&id).is_none_or(|l| l.stage != super::strikes::RELEASING),
            None => u.task == super::Task::ReturnToBase && lines.0.keys().any(|mid| plans.missions.get(mid).is_some_and(|m| m.last_units.contains(&id))),
        };
        // Registry 55.6 (TA-10): a ship, a submarine or a ground unit firing from where it is for
        // a strike or SEAD mission with a time on target (a long-range launcher, point 7.15) leaves
        // the ships and ground targets of its mission's domains to the mission's launches
        // (`strikes::run_launchers`), which keep the time on target: its own fire launched its
        // missiles at once. Without a time on target, both fire at once, as before.
        let launch_domains = match mission.map(|m| m.kind) {
            Some(super::missions::MissionKind::Strike { domains, .. }) => domains,
            Some(super::missions::MissionKind::Sead { .. }) => SURFACE | LAND,
            _ => 0,
        };
        let mission_launcher = launch_domains != 0 && !matches!(u.motion, super::Motion::Air(_))
            && mission.is_some_and(|m| m.state == super::missions::MissionState::Active && m.legs.get(&id).is_some_and(|l| l.stage != 2)
                && (m.links.coord.is_some_and(|g| plans.coord_tot.contains_key(&g) || strike_plans.group_tot.contains_key(&g))
                    || strike_plans.plans.get(&m.id).is_some_and(|p| p.tot.is_some())
                    || strike_plans.state.get(&m.id).is_some_and(|x| x.tot.is_some())))
            && a.launchers.iter().any(|l| models.0.get(l.weapon as usize).is_some_and(|m| super::strikes::long_range(m, launch_domains)));
        let rest = near.into_iter().filter(|tr| Some(tr.contact) != ordered && {
                let dom = if tr.domain != 0 { tr.domain } else { tr.sensed };
                if hold_strike && dom & (SURFACE | LAND) != 0 { return false; }
                if mission_launcher && dom & launch_domains & (SURFACE | LAND) != 0 { return false; }
                if let Some((mid, zone, domains)) = strike && dom & (SURFACE | LAND) != 0
                    && (dom & domains == 0 || !super::strikes::in_strike_area(zone, shapes.missions.get(&mid), tr)) {
                    return false;
                }
                // F-34: rules at the contact's place (zones of engagement) and the player's
                // posture on it, which stands in for the classification.
                let level = roe.at_contact(u, &doc, &dr, &rx, tr.domain, (tr.lat, tr.lon));
                // Not a planned target (scenario intelligence, identified from the start): it is
                // struck by the planned strikes and their timing, not on the unit's own.
                auto_allowed(level, rx.posture(u.side, tr.contact), !tr.planned() && (tr.class == sense::Class::Identified || sense::iff_hostile(tr, t)))
            }
            && caps.auto_ok(u, units.get(&tr.src).copied(), tr.lat, tr.lon, t)
            // Point 26.33: a neutral is never engaged on the unit's own, only by an attack order
            // (hypothesis H: its transponders and AIS tell it apart before any fire decision).
            && units.get(&tr.src).is_none_or(|o| !o.neutral()));
        let sead = mission.and_then(|m| match m.kind {
            super::missions::MissionKind::Sead { zone, .. } => Some((m.id, zone)), _ => None,
        });
        let radar = |tr: &sense::Track| {
            if let Some((mid, zone)) = sead
                && (!zone.contains(tr.lat, tr.lon) || shapes.missions.get(&mid).is_some_and(|p| !super::shapes::in_polygon(p, tr.lat, tr.lon))) {
                return None;
            }
            if !units.get(&tr.src).is_some_and(|x| x.alive) { return None; }
            emitting_radar(tr.src, &fits, &smodels)
        };
        let carries_arm = a.launchers.iter().any(|l| l.ready > 0 && models.0.get(l.weapon as usize).is_some_and(anti_radiation));
        let rest: Box<dyn Iterator<Item = &sense::Track>> = if strike.is_some() {
            let mut v: Vec<&sense::Track> = rest.collect();
            v.sort_by_key(|tr| !tr.planned());
            Box::new(v.into_iter())
        } else if sead.is_some() || carries_arm {
            let mut v: Vec<&sense::Track> = rest.collect();
            v.sort_by_cached_key(|tr| {
                let rank = match radar(tr) { Some(true) => 0, Some(false) => 1, None => 2 };
                let distance = super::motion::distance(u.lat, u.lon, tr.lat, tr.lon);
                (rank, distance.to_bits(), tr.src, tr.contact)
            });
            Box::new(v.into_iter())
        } else { Box::new(rest) };
        for tr in first.into_iter().chain(rest) {
            let forced = Some(tr.contact) == ordered;
            let dom = if tr.domain != 0 { tr.domain } else { tr.sensed };
            let Some(d) = domain_index(dom) else { continue };
            // P, 20/12/2026 (TA-02): no automatic shot at an air contact younger than
            // `AIR_CONTACT_MIN_AGE_S` (an attack order still fires at once): six missiles went at
            // contacts born and gone within the second after a kill.
            if !forced && d == 0 && (t.0.saturating_sub(tr.first.0) as f64) * crate::time::TICK_S < AIR_CONTACT_MIN_AGE_S { continue; }
            // P, 20/12/2026: an aircraft fires an air-to-air missile only at a contact whose position
            // is measured (`Track::located`), even on an attack order: contacts on bearings only sat
            // 10 to 20 km off their aircraft.
            // P, 21/12/2026: nor at one whose position error exceeds `AIR_SHOT_MAX_ERROR`; the
            // aircraft waits for a better track.
            if d == 0 && sense::domain_of(u) == AIR && (!tr.located(t) || tr.error > AIR_SHOT_MAX_ERROR) { continue; }
            if !forced && (d == 1 || d == 2) && sense::domain_of(u) == AIR && tr.error > AIR_GROUND_MAX_ERROR { continue; }
            let small = d == 1 && hulls.0.get(&tr.src).is_some_and(|h| h.dp_max < SMALL_CRAFT_DP);
            // Lot P7.3: a contact seen by the unit itself, or received over a tactical picture
            // (an attack order carries the contact with it).
            if !forced && !tr.planned() && !comms.knows(u.side, id, tr.src, Q_PICTURE, t) && !mates.iter().any(|&m| comms.saw(m, tr.src, t)) { continue; }
            // Lot P7.4: a missile needing a fire-control channel on a remote contact needs an
            // off-board air-defence link (CEC), unless its own battery holds the target.
            let fire_control = comms.knows(u.side, id, tr.src, Q_AAW, t) || mates.iter().any(|&m| comms.saw(m, tr.src, t));
            // Two rounds against an aircraft, a salvo of four against a ship (to saturate its
            // defences), one against anything else.
            let (dh, brg) = super::motion::distance_bearing(u.lat, u.lon, tr.lat, tr.lon);
            // P, 20/12/2026 (STORM hypothesis): an aircraft judges a shot at an aircraft on the
            // aircraft behind the contact (range, aspect, height), as its missile is steered to it
            // by datalink: tracks 10 to 24 km off had it fire at aircraft far beyond its reach.
            // Registry 50.8 (TA-07 bis, 25/12/2026: a Strela-10 fired at an F-35A 27.5 km off and
            // 9,000 m up): a ship or a ground unit also checks the aircraft behind the contact, and
            // the slant distance: the published range of a surface-to-air missile is a slant range,
            // so that its ceiling follows (a Strela-10, 5 km, reaches no aircraft above about 4 km).
            let air_shooter = sense::domain_of(u) == AIR;
            let behind = if d == 0 && tr.solved { units.get(&tr.src).copied().filter(|o| o.alive) } else { None };
            let truth = behind.filter(|_| air_shooter);
            let (dh, brg) = match truth { Some(o) => super::motion::distance_bearing(u.lat, u.lon, o.lat, o.lon), None => (dh, brg) };
            let talt = truth.map_or(tr.alt, |o| o.alt);
            // A ship or ground unit keeps aiming at the contact, but does not fire when the aircraft
            // behind it is farther than the contact says: the farther of the two, slant.
            let dh = if d == 0 && !air_shooter {
                let (far, top) = match behind { Some(o) => (dh.max(super::motion::distance(u.lat, u.lon, o.lat, o.lon)), tr.alt.max(o.alt)), None => (dh, tr.alt) };
                math::sqrt(far * far + (top - u.alt) * (top - u.alt))
            } else { dh };
            // P, 21/12/2026 (TA-02: three missiles in a row at one Su-34 through two of its
            // contacts): no automatic air-to-air shot at an aircraft another missile of the side
            // already flies to, whatever contact that missile was fired at.
            if !forced && let Some(o) = truth && air_homing.contains(&(u.side, o.id)) { continue; }
            // On bearings only, a pair of torpedoes, and only when the estimate puts the target
            // within 10 km (the estimate along the bearing is poor beyond).
            if !tr.solved && dh > BEARING_SHOT { continue; }
            // Point 7.1: rounds per target from the weapon doctrine (the values of before by default).
            let want = if !tr.solved { 2 } else { wdoc.rounds(u.side, id, d) };
            let key = (u.side, if forced { SHARED } else { pools.group(id) }, Aim2::Contact(tr.contact));
            // Registry 52.3: while it has gun bursts, a fighter keeps slow air contacts for its gun,
            // also a contact whose named aircraft is gone, judged on that aircraft's top speed (the
            // track's speed estimate jumps when a group contact loses its aircraft): no missile, it
            // waits for the track.
            let named_spd = truth.map(|o| o.spd)
                .or_else(|| if d == 0 && tr.solved { units.get(&tr.src).filter(|o| !o.alive).map(|o| o.max_speed) } else { None });
            if let Some(li) = gun && support::gun_first(true, d == 0 && air_shooter, named_spd, tr.spd) {
                if let Some(o) = truth {
                    let w = a.launchers[li].weapon;
                    let reserve = keep.0.get(&(id, w)).copied().unwrap_or(0);
                    if committed.get(&key).copied().unwrap_or(0) < want
                        && (forced || a.rounds(w).saturating_sub(reserve) >= support::BURST)
                        && queue_burst(&mut a.launchers[li], burst_distance(dh, talt - u.alt), brg, Aim::Unit(o.id)) {
                        *committed.entry(key).or_default() += 1;
                    }
                }
                continue;
            }
            // Closing speed of the target along the line of sight (negative when it opens).
            let hold_expensive = save_ammo && d == 0
                && behind.is_some_and(|o| economy.decoys.contains(&o.platform) && distant(o.lat, o.lon, o.alt,
                    burst_distance(super::motion::distance(u.lat, u.lon, o.lat, o.lon), o.alt - u.alt)));
            let closing = match truth { Some(o) => o.spd * math::cos(o.hdg - brg - math::PI), None => tr.spd * math::cos(tr.hdg - brg - math::PI) };
            // A contact without a position (bearings only) can only take a homing torpedo, fired
            // at the estimated position to search there.
            let aim = if tr.solved { Aim::Contact(tr.contact) } else { Aim::Point { lat: tr.lat, lon: tr.lon, alt: if d == 3 { -50.0 } else { 0.0 } } };
            if !tr.solved && !committed.contains_key(&key) {
                // Torpedoes already running towards that estimate count against it.
                let near = point_aims.get(&u.side).map_or(0, |v| v.iter().filter(|&&(la, lo)| super::motion::distance(la, lo, tr.lat, tr.lon) < 5_000.0).count()) as u32;
                if near > 0 { committed.insert(key, near); }
            }
            // Lot P10.96: loitering munitions already searching around the contact count against it.
            if !committed.contains_key(&key) && !loiter.0.is_empty() {
                let near = loiter_aims.get(&u.side).map_or(0, |v| v.iter().filter(|&&(la, lo)| super::motion::distance(la, lo, tr.lat, tr.lon) < LOITER_AI_RADIUS).count()) as u32;
                if near > 0 { committed.insert(key, near); }
            }
            // Fire inside the envelope with a margin: 85 % of the reach against an aircraft
            // (which can still turn away), 90 % against a ship or a ground target. A salvo is
            // spread over as many launchers as it takes.
            // Lot P10.64: unguided indirect fire comes in salvos (ARTY_SALVO rounds per contact).
            let arty = |w: u32| models.0.get(w as usize).is_some_and(|m| m.kind == WeaponKind::Indirect && m.cep[1] > 0.0);
            let cap = if d == 2 && a.launchers.iter().any(|l| arty(l.weapon)) { want.max(ARTY_SALVO) } else { want };
            // Lot P10.69: end of the fire mission (rounds spent, or target reported destroyed).
            let mission_over = fired.get(&(u.side, tr.src.0)).copied().unwrap_or(0) >= ARTY_MISSION
                || units.get(&tr.src).is_some_and(|x| !x.alive);
            // Point 27.19: no automatic unguided indirect fire at a contact within `DANGER_CLOSE`
            // of a friendly ground unit or ship (the AI kept 400 m, the player's pieces nothing);
            // an attack order is the player's own choice.
            // Evaluated only when an artillery launcher is actually picked: it walked every unit for
            // every contact of every unit each second (the 2,000-unit demo fell from about 100x to
            // under 2x). Same answer, so fingerprints are unchanged.
            let danger_memo: std::cell::Cell<Option<bool>> = std::cell::Cell::new(None);
            let danger = || {
                if let Some(v) = danger_memo.get() { return v; }
                let v = !forced && d == 2 && friends.get(&u.side).is_some_and(|fl| fl.iter().any(|&(fid, la, lo)| fid != id
                    && super::motion::distance(la, lo, tr.lat, tr.lon) < DANGER_CLOSE));
                danger_memo.set(Some(v)); v
            };
            loop {
                let done = committed.get(&key).copied().unwrap_or(0);
                if done >= cap { break; }
                let h = pools.free(id, a.channels) && fire_control;
                // An aircraft at an aircraft: share of the reach by aspect (P, 20/12/2026).
                let share = if d == 0 && sense::domain_of(u) == AIR { wdoc.air_to_air_share(u.side, id, closing) } else { wdoc.range_share(u.side, id, d) };
                let allow_arm = forced || (carries_arm && tr.solved && radar(tr).is_some() && !arm_homing.contains(&(u.side, tr.src)));
                let Some(li) = pick(a, h, d, dh, brg, false, talt, closing, share, small, allow_arm, hold_expensive, None) else { break };
                let l = a.launchers[li];
                if arty(l.weapon) && (mission_over || danger()) { break; }
                let goal = if arty(l.weapon) { ARTY_SALVO.max(want) } else { want };
                if done >= goal { break; }
                if !tr.solved && !models.0.get(l.weapon as usize).is_some_and(|m| m.kind == WeaponKind::Torpedo && m.seeker.is_some()) { break; }

                // --- Réserve de munitions automatiques ---				
				let n = (goal - done).min(l.ready + l.reserve).max(1);
                // A/D (decision of P, 2026-12-10): the self-defence reserve (`auto_available`)
                // is kept only on the unit's own initiative and only for a weapon that can
                // actually intercept incoming munitions (a missile or gun that reaches the air
                // domain, i.e. what serves the `Aim::Munition` defence). An explicit player
                // attack order (`forced`), or a purely offensive weapon (an anti-radiation or
                // anti-ship missile, a torpedo, artillery), is never capped by it: the order
                // must be able to spend its rounds and end, and a single-round offensive weapon
                // must not be zeroed by the reserve's floor division.
                let air_defence = models.0.get(l.weapon as usize)
                    .is_some_and(|m| matches!(m.kind, WeaponKind::Missile | WeaponKind::Gun) && m.range_max[0] > 0.0);
                let n = if !forced && air_defence { n.min(a.auto_available(l.weapon)) } else { n };
                // TA-07: the rounds the scenario keeps back are spent only on an order.
                let n = match keep.0.get(&(id, l.weapon)) {
                    Some(&k) if !forced => n.min(a.rounds(l.weapon).saturating_sub(k).saturating_sub(a.auto_allocated(l.weapon))),
                    _ => n,
                };
				if n == 0 { break; }
				
                // Lot P10.106: against a small craft every gun within reach takes a burst, rather than
                // the longest-ranged mount firing the whole engagement (the Kord beside the AK-725).
                let n = if small && models.0.get(l.weapon as usize).is_some_and(|m| m.kind == WeaponKind::Gun) { 1 } else { n };
                // Lot P10.96: a loitering munition is sent to search around where the contact is
                // believed to be; its operator then picks the best target the video shows.
                if loiter.0.contains_key(&l.weapon) {
                    a.launchers[li].salvo = Some(Salvo { aim: Aim::Area { lat: tr.lat, lon: tr.lon, radius: LOITER_AI_RADIUS }, left: 1, auto: true });
                    *committed.entry(key).or_default() += 1;
                    continue;
                }
                // Lot P10.105: on a networked side the picture lags behind the radio net; a gun or
                // an unguided rocket fired at a target the shooter sees with its own sensors is laid
                // by its own fire control, on the target itself.
                let direct = models.0.get(l.weapon as usize).is_some_and(|m| matches!(m.kind, WeaponKind::Gun | WeaponKind::Rocket));
                
                let arm = anti_radiation(&models.0[l.weapon as usize]);
                let guided_strike = !forced && strike.is_some() && matches!(d, 1 | 2)
                    && models.0[l.weapon as usize].seeker.is_some();
                let final_aim = if tr.solved && (arm || guided_strike || (direct && comms.networked.contains(&u.side) && comms.saw(id, tr.src, t))) {
                    Aim::Unit(tr.src)
                } else {
                    aim
                };


                // --- Fire-observe-fire pour les missiles ---
                // Registry 55.6 (TA-10): a strike of a mission at a ship or a ground target (a
                // stand-off launch at its release line: the Kh-101 of a Tu-95MS) fires the doctrine's rounds at each target;
                // fire-observe-fire waited for the first missile, 40 minutes in flight, beyond the
                // release window, so one missile went at each target whatever `rounds` said.
                let strike_release = !forced && strike.is_some() && matches!(d, 1 | 2);
                let missile = !strike_release && models.0.get(l.weapon as usize).is_some_and(|m| m.kind == WeaponKind::Missile);
                if missile
                    && let Some(k) = ObserveKey::of(final_aim)
                    && observe.contains(&(id, k))
                {
                    break; // attendre le résultat du missile en vol ou en salve
                }
                let n = if missile { n.min(1) } else { n }; // un seul missile à la fois par cible
                a.launchers[li].salvo = Some(Salvo { aim: final_aim, left: n, auto: true });
                *committed.entry(key).or_default() += n;

                if missile
                    && let Some(k) = ObserveKey::of(final_aim)
                {
                    observe.insert((id, k));
                }
                if arm { arm_homing.insert((u.side, tr.src)); }
                if missile && let Some(o) = truth { air_homing.insert((u.side, o.id)); }
			

			
            }
        }
    }
}

/// Point 27.19: automatic unguided indirect fire spares the contacts this close to a friendly
/// ground unit or ship (m, as the AI's `storm_ai::artillery::DANGER_CLOSE`).
pub const DANGER_CLOSE: f64 = 400.0;

/// Share of its run at which a torpedo without a wire is fired.
const TORPEDO_FREE_SHOT: f64 = 0.33;

/// Longest estimated range of a shot on a contact held on bearings only (m).
const BEARING_SHOT: f64 = 10_000.0;

/// Aims that rounds can be committed against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Aim2 { Contact(u32), Munition(u32) }
impl Aim2 {
    fn of(a: Aim) -> Option<Aim2> { match a { Aim::Contact(c) => Some(Aim2::Contact(c)), Aim::Munition(m) => Some(Aim2::Munition(m)), _ => None } }
}

/// Target key used only by the fire-observe-fire protocol.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ObserveKey {
    Contact(u32),
    Unit(UnitId),
    Munition(u32),
}

impl ObserveKey {
    fn of(a: Aim) -> Option<ObserveKey> {
        match a {
            Aim::Contact(c) => Some(ObserveKey::Contact(c)),
            Aim::Unit(u) => Some(ObserveKey::Unit(u)),
            Aim::Munition(m) => Some(ObserveKey::Munition(m)),
            _ => None,
        }
    }
}

/// Registry 50.3 (TA-07 bis: two AIM-9M « fired at 79.7 km », a distance the session log took a
/// minute and a half after the launch): the geometry of each missile launch, for the session log
/// only (not part of the simulated state, not saved). The latest `LAUNCH_NOTES` launches are kept.
#[derive(Resource, Default)]
pub struct LaunchNotes(pub BTreeMap<u32, LaunchNote>);

/// Geometry of a launch: horizontal distance to the unit behind the aim (m), altitudes (m), the
/// shooter's speed and the target's closing speed (m/s, negative when it opens).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaunchNote { pub range: f64, pub shooter_alt: f64, pub shooter_spd: f64, pub target_alt: f64, pub closing: f64 }

const LAUNCH_NOTES: usize = 4096;

/// Reach of each missile by launch conditions (memo, not part of the simulated state).
#[derive(Resource, Default)]
pub(crate) struct ReachCache(pub BTreeMap<(u32, u8, i32, i32, i32, i32), f64>);

/// Reach (m) of a missile fired by `u` at a target of domain `d` at `target_alt`, closing at
/// `closing` m/s (negative when it opens): launch altitude and target altitude by 500 m, speeds
/// by 25 m/s.
#[allow(clippy::too_many_arguments)]
fn reach_from(cache: &mut BTreeMap<(u32, u8, i32, i32, i32, i32), f64>, w: u32, m: &WeaponModel, p: &missile::Params, u: &Unit, d: usize, target_alt: f64, closing: f64) -> f64 {
    let air = sense::domain_of(u) == AIR;
    let h = u.alt.max(10.0);
    let v = if air { u.spd } else { 0.0 };
    let key = (w, d as u8, (h / 500.0).round() as i32, (v / 25.0).round() as i32, (target_alt.max(0.0) / 500.0).round() as i32, (closing / 25.0).round() as i32);
    if let Some(r) = cache.get(&key) { return *r; }
    let r0 = missile::Reference { h_launch: key.2 as f64 * 500.0 + 10.0, v_launch: key.3 as f64 * 25.0, gamma0: if air { 0.0 } else if d == 0 { 0.6 } else { 0.3 },
        h_target: key.4 as f64 * 500.0, v_target: key.5 as f64 * 25.0 };
    let prof = if d == 0 { missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 } }
        else { missile::Profile { cruise_alt: if m.profile.cruise_alt > 0.0 { m.profile.cruise_alt } else { r0.h_launch }, ..m.profile } };
    let r = if d == 0 { missile::kinematic_range(p, &r0) } else { missile::reach(p, &r0, &prof) };
    cache.insert(key, r);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aircraft_chaff_seduces_its_share_of_radar_missiles_once_per_pair() {
        let mut chaff = Decoy { id: 0, kind: DecoyKind::Chaff, owner: UnitId(2), side: 1,
            lat: 0.0, lon: 0.0, alt: 6000.0, born: Tick(0), bloom: 1.0, life: 20.0, strength: 50.0 };
        let mut count = 0;
        for mid in 0..256 {
            for did in 0..256 {
                chaff.id = did;
                let won = chaff.seduces(7, mid, SeekerKind::ActiveRadar, 5.0, Tick(100));
                count += u32::from(won);
                let draw = crate::rng::uniform(7, crate::rng::Stream::Decoy, mid.into(), did.into(), 0);
                assert_eq!(won, draw < AIR_CHAFF_SEDUCTION);
                // Neither a later look, a different target nor the radar kind changes the draw.
                for kind in [SeekerKind::ActiveRadar, SeekerKind::SemiActive, SeekerKind::HitToKill] {
                    assert_eq!(won, chaff.seduces(7, mid, kind, 0.1, Tick(0)));
                    assert_eq!(won, chaff.seduces(7, mid, kind, 1000.0, Tick(1900)));
                }
                let ship = Decoy { strength: 3000.0, bloom: 10.0, life: 240.0, ..chaff };
                assert_eq!(ship.seduces(7, mid, SeekerKind::ActiveRadar, 1000.0, Tick(1000)), draw < 0.5);
            }
        }
        let rate = f64::from(count) / 65536.0;
        assert!((rate - AIR_CHAFF_SEDUCTION).abs() < 0.01, "{rate}");
    }

    #[test]
    fn an_aircraft_missile_tracking_a_munition_kills_it_one_time_in_two() {
        let none = crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 };
        let aam = WeaponModel { name: "test aam".into(), kind: WeaponKind::Missile, range_min: [0.0; 4], range_max: [50_000.0, 0.0, 0.0, 0.0],
            speed: 1000.0, explosive: 20.0, pok: [0.0; 4], needs_channel: false, kin: None, profile: none, stage: None,
            seeker: Some(Seeker { kind: SeekerKind::ActiveRadar, range: 15_000.0, half_fov: 0.5 }), lethal_radius: 8.0, decoy: None,
            cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 };
        assert!(air_munition_rule(&aam, Some(AIR), true));
        // A missile of a ground or naval launcher, one whose munition is no longer tracked, and a
        // command-guided missile keep the air-defence endgame.
        assert!(!air_munition_rule(&aam, Some(LAND), true));
        assert!(!air_munition_rule(&aam, Some(SURFACE), true));
        assert!(!air_munition_rule(&aam, None, true));
        assert!(!air_munition_rule(&aam, Some(AIR), false));
        assert!(!air_munition_rule(&WeaponModel { seeker: None, ..aam.clone() }, Some(AIR), true));
        assert!(!air_munition_rule(&WeaponModel { kind: WeaponKind::Gun, ..aam.clone() }, Some(AIR), true));
        // Same draw as the interception (`Stream::Kill`, draw 1): about one kill in two.
        let kills = (0..4096u64).filter(|&mid| crate::rng::uniform(3, crate::rng::Stream::Kill, mid, 0xFFFF_0000 | 77, 1) < AIR_MUNITION_PK).count();
        let rate = kills as f64 / 4096.0;
        assert!((0.45..=0.55).contains(&rate), "{rate}");
    }

    #[test]
    fn an_aircraft_fires_closer_at_an_aircraft_going_away() {
        let d = WeaponDoctrine::default();
        assert!((d.air_to_air_share(0, UnitId(1), 100.0) - AIR_SHARE_CLOSING).abs() < 1e-12);
        assert!((d.air_to_air_share(0, UnitId(1), 0.0) - AIR_SHARE_CLOSING).abs() < 1e-12);
        assert!((d.air_to_air_share(0, UnitId(1), -100.0) - AIR_SHARE_OPENING).abs() < 1e-12);
    }

    #[test]
    fn air_defence_endgame_keeps_its_original_dispersion() {
        let manoeuvre = 1.25 * 9.0 * missile::G * 0.3 * 0.3;
        let agility = 27.0 / 10.0;
        for (seeker, noise, divert) in [(Some(SeekerKind::ActiveRadar), 4.0, 1.0),
            (Some(SeekerKind::SemiActive), 6.0, 1.0), (Some(SeekerKind::HitToKill), HTK_NOISE, HTK_DIVERT),
            (None, 8.0, 1.0)] {
            let expected = (noise + manoeuvre * agility * agility * divert) * math::sqrt(-2.0 * math::ln(0.5));
            let (miss, _) = endgame_for(0.0, seeker, 1.0, 9.0, 10.0, 8.0, Engagement::AirDefence, 0.0, 0.5, 0.5);
            assert!((miss - expected).abs() < 1e-10, "{seeker:?} {miss}");
            if seeker != Some(SeekerKind::ActiveRadar) {
                assert_eq!(endgame(0.0, seeker, 1.0, 9.0, 10.0, 8.0, true, 0.0, 0.5, 0.5).0, miss);
            }
        }
    }
}

