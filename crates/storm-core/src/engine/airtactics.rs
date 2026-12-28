//! Air tactics of the crews (point 7.2 of the register, task IA2.2 of lot P14): what an aircraft
//! crew does on its own beyond the missile evasion of lot P8.4, for the units of every side (the
//! player's as the AI's), each behaviour switched on or off for a side or a unit
//! (`Command::SetAirTactic`, scenario table `[[air_tactics]]`). All four are on by default.
//! Hypothesis H, lot P29: surveillance drones start with the attack profile
//! off. Their mission controls altitude, including on an armed sortie.
//!
//! - **Crank** (`CRANK`): after launching a radar-guided air-to-air missile that still needs its
//!   help (semi-active homing to the end; active homing until its seeker has locked; command
//!   guidance), the shooter turns to put the target `CRANK_ANGLE` off its nose, on the side
//!   nearer its heading, and holds it there while the missile needs it: it closes more slowly on
//!   the enemy and its missiles while its radar keeps the target within its antenna's limit
//!   (`GIMBAL`), which the missile needs (see below). Once the missile is autonomous or gone, the
//!   aircraft takes its task up again (it never left it: the crank only overrides its heading).
//! - **Notch** (`NOTCH`): an aircraft a radar-guided missile homes on, beyond the range of the
//!   last-ditch evasion (25 km), turns to put the radar that guides it on its beam (the shooter's
//!   radar while the missile depends on it, the missile itself once its seeker has locked) and,
//!   when its side's picture holds that radar's carrier, goes `NOTCH_BELOW` under it (not below
//!   `NOTCH_FLOOR`): a pulse-Doppler radar looking down then loses it in the clutter notch
//!   (radial speed under `sense::NOTCH`). The evasion of lot P8.4 still takes over within 25 km.
//! - **Emission control by threat** (`EMCON`): an aircraft that does not need its radar (anything
//!   but a combat air patrol, a standing patrol, a reconnaissance or an airborne early warning
//!   aircraft) switches its radars off while its side's picture puts it within a threat: an
//!   enemy surface or ground air defence (reach of its type when identified, of its domain when
//!   not, plus `THREAT_MARGIN`), an enemy aircraft within `AIR_THREAT`, or an enemy unit whose type
//!   carries an ESM receiver within `ESM_THREAT` and its radio horizon. It flies on its passive
//!   sensors and the picture it receives, and switches them back on to fire (a hostile air
//!   contact within reach of its air-to-air weapons, weapons free or ordered to attack it) or to
//!   guide a missile (crank), and back to its former posture once out of the threat. A unit set
//!   silent by its player is never switched on.
//! - **Attack profile** (`PROFILE`): an aircraft of a strike or SEAD mission in its attack leg
//!   steers around the known air defence bubbles that do not cover its target (reach plus
//!   `THREAT_MARGIN`, when the detour adds less than `DETOUR_MAX`), goes down to `LOW_AGL` above the
//!   ground (terrain following, ground read `TF_AHEAD` ahead) within `LOW_INGRESS` of any bubble's
//!   edge, and climbs back to its mission altitude for release (pop-up) when only free-fall or
//!   gliding bombs are left for its targets, within their range plus the climb distance
//!   (`POPUP_CLIMB`) plus `POPUP_LEAD`. A low-observable aircraft (frontal radar cross-section
//!   under `LOW_OBSERVABLE_RCS`, lot P44) never goes down: it keeps its mission altitude, detours
//!   only. A bomb is released at 90 % of the mission altitude at least (`weapons.rs`).
//!
//! Physics behind the crank and the notch (point 7.2, same rules for every side):
//! - a radar-guided air-to-air missile fired by an aircraft gets its course updates (and a
//!   semi-active seeker its illumination) only while the shooter's air radar is on, holds the
//!   target within `GIMBAL` of its nose and within its range, and, for a pulse-Doppler radar
//!   looking down, outside the clutter notch (`supported_by`); otherwise it flies to the last
//!   point it was given and its seeker searches there;
//! - a radar seeker (active or semi-active) looking down at a target whose radial speed is under
//!   `sense::NOTCH` cannot acquire it, and loses a lock with the probability `SEEKER_NOTCH_LOSS`
//!   per second (one draw a tick on `Stream::Notch`).
//!
//! Known air defences for the escort jamming (`known_air_defence`, lot M31d, point 26.10): the
//! bubbles above, and (TA-05, H) a battery whose command post or radar the side's picture holds
//! identified, but none of its launchers (they do not emit), counts as an air defence centred on
//! that unit with the air reach of the battery's launchers (the largest of their types): its type
//! tells which battery it serves. Once a launcher of the battery is identified, only the bubbles
//! above count. The emission control and the attack profile use this rule only for the aircraft
//! with the game rule `RADAR_BATTERY` on (registry 48.15, off by default).
//!
//! Each start and end of a behaviour is written to the decision log (level tactical) with its
//! reason. Everything uses the side's picture (an honest crew), except what the warning receiver
//! tells (bearing of a radar guiding a missile on the aircraft, as the evasion of lot P8.4).
//!
//! Hypotheses (H): `GIMBAL`, `CRANK_ANGLE`, `TACTICAL_N`, `NOTCH_BELOW`, `NOTCH_FLOOR`,
//! `SEEKER_NOTCH_LOSS`, `AIR_THREAT`, `ESM_THREAT`, `THREAT_MARGIN`, `AEW_RANGE`, `LOW_INGRESS`,
//! `LOW_AGL`, `TF_AHEAD`, `POPUP_LEAD`, `POPUP_CLIMB`, `POPUP_MIN_SPEED`, `LOW_OBSERVABLE_RCS`, `DETOUR_MAX`, `DETOUR_CLEAR`, `FIRE_LEAD`, `EMCON_HOLD`, the reaches assumed for
//! unidentified defences, the reach of a battery known only by its command post or radar (TA-05), the defaults (`DEFAULTS`).

use super::ai::{Decision, Level};
use super::missions::MissionKind;
use super::sense::{self, Emcon, AIR, LAND, SURFACE};
use super::weapons::{Aim, Munition, SeekerKind, WeaponKind, WeaponModel};
use super::{Command, Engine, Mission, Motion, Task, Tick, Unit, UnitId};
use crate::math::{self, DEG, R_EARTH};
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Index of each behaviour in the option arrays.
pub const CRANK: usize = 0;
pub const NOTCH: usize = 1;
pub const EMCON: usize = 2;
pub const PROFILE: usize = 3;
pub const TACTICS: usize = 4;
/// Names of the behaviours (scenario keys, interface).
pub const NAMES: [&str; TACTICS] = ["crank", "notch", "emcon", "profile"];
/// Behaviours on when neither the unit nor its side says otherwise (H: all on, as the reflexes).
pub const DEFAULTS: [bool; TACTICS] = [true, true, true, true];

/// Registry 48.15 and 48.17 (decision of P, 27/12/2026): game rules of the air tactics, switched
/// on or off for a side or a unit like the behaviours above (same command, `Command::SetAirTactic`
/// with `tactic` = the index below, same scenario table `[[air_tactics]]`, keys `RULE_NAMES`), all
/// off by default (the behaviour of v0.0.226, same fingerprints). Kept in their own resource
/// (`AirRules`) so that the saved `AirTactics` keep their shape.
/// - `RADAR_BATTERY` (48.15): the rule of TA-05 (a battery whose command post or radar the side's
///   picture holds identified, but none of its launchers, is a known air defence) also feeds the
///   emission control by threat and the attack profile (radars off, low flight, detour), not only
///   the escort jamming.
/// - `PLAN_FIRST` (48.17): an aircraft of a strike mission with a strict release line
///   (`strikes::ReleaseLines`) and a custom flight plan flies its plan up to the release line, then
///   the strict release applies (hold at the line, `missions::RELEASE_WINDOW_S`, home). Off, the
///   strict line takes priority over the plan, as before.
pub const RADAR_BATTERY: usize = TACTICS;
pub const PLAN_FIRST: usize = TACTICS + 1;
/// Number of rules, and their scenario keys (in the order of the indices above).
pub const RULES: usize = 2;
pub const RULE_NAMES: [&str; RULES] = ["radar_battery", "plan_first"];
/// Rules on when neither the unit nor its side says otherwise (off: the behaviour before them).
pub const RULE_DEFAULTS: [bool; RULES] = [false, false];

/// Options of the game rules by side and by unit: 0 inherited, 1 on, 2 off, by rule (index minus
/// `TACTICS`). In the save from format 67; in the fingerprint once not empty.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AirRules {
    pub sides: BTreeMap<u8, [u8; RULES]>,
    pub units: BTreeMap<UnitId, [u8; RULES]>,
}

impl AirRules {
    pub fn is_empty(&self) -> bool { self.sides.is_empty() && self.units.is_empty() }

    /// Whether rule `k` (`RADAR_BATTERY`, `PLAN_FIRST`) is on for a unit: its own option, else its
    /// side's, else the default.
    pub fn enabled(&self, side: u8, unit: UnitId, k: usize) -> bool {
        let Some(r) = k.checked_sub(TACTICS).filter(|r| *r < RULES) else { return false };
        let pick = |a: Option<&[u8; RULES]>| a.and_then(|a| match a[r] { 1 => Some(true), 2 => Some(false), _ => None });
        pick(self.units.get(&unit)).or_else(|| pick(self.sides.get(&side))).unwrap_or(RULE_DEFAULTS[r])
    }
}

/// Azimuth limit of an airborne fire-control radar (rad, H): ±60° for the mechanically scanned
/// antennas and the fixed AESA panels of the fighters of the theatre.
pub const GIMBAL: f64 = 60.0 * DEG;
/// Angle off the nose at which a cranking shooter holds its target (rad, H): 50°, 10° inside the
/// antenna limit for the turn and the error of the track.
pub const CRANK_ANGLE: f64 = 50.0 * DEG;
/// Load factor of the tactical turns (crank, notch), within the aircraft's limit (H).
pub const TACTICAL_N: f64 = 4.0;
/// A notching aircraft goes this far under the radar that guides the missile (m, H), not below
/// `NOTCH_FLOOR` above the sea.
pub const NOTCH_BELOW: f64 = 1000.0;
pub const NOTCH_FLOOR: f64 = 1000.0;
/// Share of radar seekers that lose a target held in their Doppler notch within one second (H).
pub const SEEKER_NOTCH_LOSS: f64 = 0.9;
/// Enemy aircraft closer than this make a threat for emission control (m, H): beyond the reach of
/// the long-range air-to-air missiles of the theatre and the detection range of a fighter radar.
pub const AIR_THREAT: f64 = 150_000.0;
/// ESM receivers of an enemy type make a threat within this distance and their horizon (m, H).
pub const ESM_THREAT: f64 = 300_000.0;
/// How long a silenced aircraft remembers a threat it no longer sees (s, H), by kind: an air
/// defence and an ESM receiver move little (15 min), an aircraft a lot (10 min; 2 min until
/// registry 29.2, which made a patrol switch its radars on every two minutes to find again the
/// fighters it had lost by switching them off). Its own radar off, the side may lose the track
/// that silenced it: without this memory it would switch on again.
pub const EMCON_HOLD: [f64; 3] = [900.0, 600.0, 900.0];
/// A silenced aircraft switches its radars on when a hostile air contact comes within this share
/// of the reach of its air-to-air weapons (H): a few seconds before the shot, for a firing track.
pub const FIRE_LEAD: f64 = 1.15;
/// P, 21/12/2026: a radar lit to fire stays on while a target is within this many times the
/// distance that lit it (hysteresis against switching on and off every second).
pub const EMCON_FIRE_HOLD: f64 = 1.5;
/// Margin added to the reach of a known air defence (m, H).
pub const THREAT_MARGIN: f64 = 20_000.0;
/// Registry 29.2: a silenced aircraft keeps its radars off until it is this much farther from the
/// remembered threat than the distance that silenced it (m, H): without this margin a patrol flying
/// along the edge of a threat switched its radars off and on every few minutes.
pub const EMCON_EXIT_MARGIN: f64 = 30_000.0;
/// An aircraft with a radar of this range or more is an early warning aircraft: it radiates (m, H).
pub const AEW_RANGE: f64 = 250_000.0;
/// A strike aircraft goes low within this distance of a known bubble's edge (m, H).
pub const LOW_INGRESS: f64 = 40_000.0;
/// Height above the ground of the low-level ingress (m, H): automatic terrain following of the
/// strike aircraft of the theatre, 200 to 500 ft.
pub const LOW_AGL: f64 = 100.0;
/// Registry 27.6 (decision of P, 06/12/2026): minimum safe height of any aircraft in flight above
/// the ground under and ahead of it (m, hypothesis H: 150 m, about 500 ft, the usual minimum
/// height over open country). Only a floor on the ordered altitude, no collision. A low-level
/// profile (`Alt::Agl`) keeps its own terrain following. Over water (no ground above sea level
/// under or ahead) there is no relief to clear and no floor: a dipping helicopter or a maritime
/// patrol flies as low as ordered.
pub const MIN_SAFE_AGL: f64 = 150.0;
/// Distances ahead at which the terrain is read for terrain following (m, H).
pub const TF_AHEAD: [f64; 3] = [0.0, 2_000.0, 5_000.0];
/// Pop-up starts this far beyond the range of the bombs plus the climb distance (m, H).
pub const POPUP_LEAD: f64 = 3_000.0;
/// Climb rate assumed for the pop-up, and the least speed used to turn it into a distance (m/s, H).
pub const POPUP_CLIMB: f64 = 60.0;
pub const POPUP_MIN_SPEED: f64 = 200.0;
/// Lot P44: an aircraft whose frontal radar cross-section (E-M bands) is under this value is low
/// observable and keeps its mission altitude on its attack leg (m², H).
pub const LOW_OBSERVABLE_RCS: f64 = 0.01;
/// A detour around a bubble is flown when it adds less than this share of the direct way (H).
pub const DETOUR_MAX: f64 = 1.5;
/// The detour is flown along the tangent to the bubble (reach and margin) grown by this factor (H).
pub const DETOUR_CLEAR: f64 = 1.1;
/// Air reach assumed for an enemy defence not identified (m, H, as the AI's situation map).
const ASSUMED_AIR_REACH_SURFACE: f64 = 40_000.0;
const ASSUMED_AIR_REACH_LAND: f64 = 8_000.0;

/// Altitude flown instead of the commanded one.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Alt { Agl(f64), Msl(f64) }

/// A shooter supporting its missile.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Crank { pub munition: u32, pub sign: i8, pub hdg: f64, pub since: Tick }

/// An aircraft beaming the radar that guides a missile on it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Notch { pub munition: u32, pub hdg: f64, pub alt: Option<f64>, pub since: Tick }

/// An aircraft silenced in a threat: posture to give back, radars on again to fire, and the
/// threat remembered (kind 0 air defence, 1 aircraft, 2 ESM; contact; centre; radius; last seen).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Silent { pub restore: Emcon, pub lit: bool, pub why: u8, pub contact: u32, pub lat: f64, pub lon: f64, pub r: f64, pub seen: Tick }

/// A strike aircraft on its attack profile (`popup`: at its mission altitude for the release,
/// popped up or low observable).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profile { pub low: bool, pub popup: bool, pub hdg: Option<f64>, pub detour: Option<u32> }

/// Options and what is going on (saved, format 41; in the fingerprint once not empty).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AirTactics {
    /// Options by side and by unit: 0 inherited, 1 on, 2 off, by behaviour.
    pub sides: BTreeMap<u8, [u8; TACTICS]>,
    pub units: BTreeMap<UnitId, [u8; TACTICS]>,
    pub cranks: BTreeMap<UnitId, Crank>,
    pub notches: BTreeMap<UnitId, Notch>,
    pub silent: BTreeMap<UnitId, Silent>,
    pub profiles: BTreeMap<UnitId, Profile>,
}

impl AirTactics {
    pub fn is_empty(&self) -> bool {
        self.sides.is_empty() && self.units.is_empty() && self.cranks.is_empty() && self.notches.is_empty() && self.silent.is_empty() && self.profiles.is_empty()
    }

    /// Whether behaviour `k` is on for a unit: its own option, else its side's, else the default.
    pub fn enabled(&self, side: u8, unit: UnitId, k: usize) -> bool {
        let pick = |a: Option<&[u8; TACTICS]>| a.and_then(|a| match a[k] { 1 => Some(true), 2 => Some(false), _ => None });
        pick(self.units.get(&unit)).or_else(|| pick(self.sides.get(&side))).unwrap_or(DEFAULTS[k])
    }

    /// Heading, altitude and load factor the motion step flies instead of the task's: notch first,
    /// then crank, then the attack profile (its altitude stays during a crank).
    pub fn steer(&self, id: UnitId) -> Option<(Option<f64>, Option<Alt>, f64)> {
        if let Some(n) = self.notches.get(&id) { return Some((Some(n.hdg), n.alt.map(Alt::Msl), TACTICAL_N)); }
        let p = self.profiles.get(&id);
        let alt = p.and_then(|p| (p.low && !p.popup).then_some(Alt::Agl(LOW_AGL)));
        if let Some(c) = self.cranks.get(&id) { return Some((Some(c.hdg), alt, TACTICAL_N)); }
        let hdg = p.and_then(|p| p.hdg);
        (hdg.is_some() || alt.is_some()).then_some((hdg, alt, crate::flight::N_NAV))
    }
}

/// Altitude above the sea to fly `agl` over the ground under and ahead of a unit.
pub fn terrain_follow(land: &dyn crate::ground::Land, u: &Unit, agl: f64) -> f64 {
    let ground = TF_AHEAD.iter().map(|&d| {
        let (la, lo) = super::motion::destination(u.lat, u.lon, u.hdg, d);
        land.elevation(la, lo).max(0.0)
    }).fold(0.0, f64::max);
    ground + agl
}

/// Registry 27.6: lowest altitude above the sea (m) an aircraft may be ordered to fly at
/// (`MIN_SAFE_AGL` over the highest ground read `TF_AHEAD` ahead), or `None` over water.
pub fn safety_floor(land: &dyn crate::ground::Land, u: &Unit) -> Option<f64> {
    let ground = terrain_follow(land, u, 0.0);
    (ground > 0.0).then_some(ground + MIN_SAFE_AGL)
}

/// Whether a missile of this model still needs its shooter (semi-active to the end, active until
/// its seeker locks, command guidance always).
pub fn needs_support(w: &WeaponModel, m: &Munition) -> bool {
    w.kind == WeaponKind::Missile && w.kin.is_some() && match w.seeker.map(|s| s.kind) {
        None | Some(SeekerKind::SemiActive) => true,
        Some(SeekerKind::ActiveRadar | SeekerKind::HitToKill) => m.lock.is_none(),
        _ => false,
    }
}

/// Whether a missile is guided by a radar the target's warning receiver hears (radar seekers and
/// command guidance).
fn radar_guided(w: &WeaponModel) -> bool {
    w.kind == WeaponKind::Missile && matches!(w.seeker.map(|s| s.kind), None | Some(SeekerKind::SemiActive | SeekerKind::ActiveRadar | SeekerKind::HitToKill))
}

/// Point 7.2: whether an aircraft's air radar supports a missile against a target at (lat, lon,
/// alt) moving at `vel` (speed, heading): radar on, target within `GIMBAL` of the nose and within
/// range, and not in the clutter notch of a pulse-Doppler radar looking down.
pub fn supported_by(s: &Unit, fits: &sense::Fits, models: &sense::SensorModels, lat: f64, lon: f64, alt: f64, vel: Option<(f64, f64)>) -> bool {
    let Some(list) = fits.0.get(&s.id) else { return false };
    let (d, brg) = super::motion::distance_bearing(s.lat, s.lon, lat, lon);
    if math::wrap_pi(brg - s.hdg).abs() > GIMBAL { return false; }
    let r = math::sqrt(d * d + (alt - s.alt) * (alt - s.alt));
    list.iter().filter(|f| f.on).filter_map(|f| models.0.get(f.model as usize)).filter(|m| m.kind == sense::SensorKind::Radar && m.domains & AIR != 0)
        .any(|m| {
            let Some(rp) = m.radar else { return false };
            if r > m.range_max { return false; }
            if rp.doppler && s.alt > alt + 300.0 && let Some((spd, hdg)) = vel {
                let (_, back) = super::motion::distance_bearing(lat, lon, s.lat, s.lon);
                if (spd * math::cos(back - hdg)).abs() < sense::NOTCH { return false; }
            }
            true
        })
}

/// Whether a radar seeker at `m` looking down sees `u` in its Doppler notch.
pub fn seeker_notched(m: &Munition, u: &Unit) -> bool {
    if m.alt <= u.alt + 300.0 { return false; }
    let (_, back) = super::motion::distance_bearing(u.lat, u.lon, m.lat, m.lon);
    (u.spd * math::cos(back - u.hdg)).abs() < sense::NOTCH
}

/// Local east, north offsets (m) of a point from an origin (flat, for a few hundred km).
fn local(lat0: f64, lon0: f64, lat: f64, lon: f64) -> (f64, f64) {
    (math::wrap_pi(lon - lon0) * math::cos(lat0) * R_EARTH, (lat - lat0) * R_EARTH)
}

/// A known enemy air defence: centre, reach (m), contact.
#[derive(Clone, Copy, Debug)]
struct Bubble { lat: f64, lon: f64, r: f64, contact: u32 }

/// What a side knows of the threats to its aircraft (its picture and type knowledge).
struct Threats { bubbles: Vec<Bubble>, air: Vec<(f64, f64, u32)>, esm: Vec<(f64, f64, f64, u32)> }

fn msg(key: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut s = format!("@{key}");
    for a in args { s.push('|'); s.push_str(&a.to_string().replace('|', "/")); }
    s
}

impl Engine {
    /// Set behaviour `k` on, off or back to inherited (`None`) for a side or a unit.
    pub(crate) fn set_air_tactic(&mut self, side: u8, unit: Option<UnitId>, k: usize, on: Option<bool>) -> bool {
        if k >= TACTICS + RULES { return false; }
        if let Some(id) = unit && self.unit(id).is_none_or(|u| u.side != side) { return false; }
        let code = match on { None => 0, Some(true) => 1, Some(false) => 2 };
        // Registry 48.15 / 48.17: the game rules.
        if k >= TACTICS {
            let mut ar = self.world.resource_mut::<AirRules>();
            let e = match unit { Some(id) => ar.units.entry(id).or_default(), None => ar.sides.entry(side).or_default() };
            e[k - TACTICS] = code;
            if *e == [0; RULES] { match unit { Some(id) => { ar.units.remove(&id); } None => { ar.sides.remove(&side); } } }
            return true;
        }
        let mut at = self.world.resource_mut::<AirTactics>();
        let e = match unit { Some(id) => at.units.entry(id).or_default(), None => at.sides.entry(side).or_default() };
        e[k] = code;
        if *e == [0; TACTICS] { match unit { Some(id) => { at.units.remove(&id); } None => { at.sides.remove(&side); } } }
        true
    }

    /// Use the saved per-unit setting so a scenario or player can override it.
    pub fn set_surveillance_profile(&mut self, unit: UnitId) {
        if let Some(u) = self.unit(unit) && self.set_air_tactic(u.side, Some(unit), PROFILE, Some(false)) {
            self.note_tactic(self.tick(), u.side, msg("air.profile_scout", &[&unit.0]));
        }
    }

    /// Air tactics options and states.
    pub fn air_tactics(&self) -> &AirTactics { self.world.resource::<AirTactics>() }

    /// Whether behaviour `k` (or game rule `k`, `RADAR_BATTERY`, `PLAN_FIRST`) is on for a unit.
    pub fn air_tactic_on(&self, unit: UnitId, k: usize) -> bool {
        self.unit(unit).is_some_and(|u| if k < TACTICS { self.world.resource::<AirTactics>().enabled(u.side, unit, k) } else { self.air_rule_on(u.side, unit, k) })
    }

    /// Options of the game rules of the air tactics (registry 48.15, 48.17).
    pub fn air_rules(&self) -> &AirRules { self.world.resource::<AirRules>() }

    /// Whether game rule `k` (`RADAR_BATTERY`, `PLAN_FIRST`) is on for a unit of `side`.
    pub(crate) fn air_rule_on(&self, side: u8, unit: UnitId, k: usize) -> bool {
        self.world.resource::<AirRules>().enabled(side, unit, k)
    }

    fn note_tactic(&mut self, t: Tick, side: u8, text: String) {
        self.world.resource_mut::<super::ai::AiData>().log.push(Decision { tick: t, side, level: Level::Tactical, text });
    }

    /// Ten times a second (phase 5, after the evasion): crank and notch; once a second (phase 85):
    /// emission control and attack profiles.
    pub(crate) fn run_air_tactics(&mut self, t: Tick) {
        if t.0 % 10 != 5 { return; }
        // Registry 27.2: the air tactics have their own settings (side, aircraft); switching the
        // side's reflexes off no longer switches them off as well, without the interface saying so.
        let busy = !self.world.resource::<AirTactics>().is_empty();
        let live: Vec<Munition> = self.world.resource::<super::weapons::Munitions>().live.values().copied().collect();
        if !live.is_empty() || busy {
            let models = self.world.resource::<super::weapons::WeaponModels>().0.clone();
            self.run_cranks(t, &live, &models);
            self.run_notches(t, &live, &models);
        }
        if t.0 % 100 == 85 {
            let air: Vec<Unit> = self.units().into_iter().filter(|u| u.alive && matches!(u.motion, Motion::Air(_)) && !matches!(u.task, Task::Grounded { .. })).collect();
            if air.is_empty() && !busy { return; }
            let mut threats: BTreeMap<u8, Threats> = BTreeMap::new();
            // Registry 48.15: the batteries known by their radar alone, by side (rule `RADAR_BATTERY`).
            let mut bats: BTreeMap<u8, Vec<Bubble>> = BTreeMap::new();
            self.run_emcon(t, &air, &mut threats, &mut bats);
            self.run_profiles(t, &air, &mut threats, &mut bats);
        }
    }

    /// Where the shooter's side believes the aim of a munition is.
    fn aim_seen(&self, side: u8, aim: Aim) -> Option<(f64, f64, f64)> {
        match aim {
            Aim::Contact(c) => self.world.resource::<sense::Pictures>().0.get(&side).and_then(|p| p.tracks.get(&c)).map(|t| (t.lat, t.lon, t.alt)),
            Aim::Unit(id) => self.unit(id).map(|u| (u.lat, u.lon, u.alt)),
            _ => None,
        }
    }

    /// Whether a unit has an air radar on.
    fn air_radar_on(&self, id: UnitId) -> bool {
        let models = &self.world.resource::<sense::SensorModels>().0;
        self.fits(id).iter().any(|f| f.on && models.get(f.model as usize).is_some_and(|m| m.kind == sense::SensorKind::Radar && m.domains & AIR != 0))
    }

    fn has_air_radar(&self, id: UnitId) -> bool {
        let models = &self.world.resource::<sense::SensorModels>().0;
        self.fits(id).iter().any(|f| models.get(f.model as usize).is_some_and(|m| m.kind == sense::SensorKind::Radar && m.domains & AIR != 0))
    }

    fn run_cranks(&mut self, t: Tick, live: &[Munition], models: &[WeaponModel]) {
        // The first missile (in munition order) of each shooter that still needs it.
        let mut want: BTreeMap<UnitId, (u32, f64)> = BTreeMap::new();
        for m in live {
            if m.domain != 0 || want.contains_key(&m.shooter) { continue; }
            let Some(w) = models.get(m.weapon as usize) else { continue };
            if !needs_support(w, m) { continue; }
            let Some(u) = self.unit(m.shooter).filter(|u| u.alive && matches!(u.motion, Motion::Air(_)) && !matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase)) else { continue };
            if !self.world.resource::<AirTactics>().enabled(u.side, u.id, CRANK) { continue; }
            let Some((la, lo, _)) = self.aim_seen(u.side, m.aim) else { continue };
            let (_, brg) = super::motion::distance_bearing(u.lat, u.lon, la, lo);
            want.insert(u.id, (m.id, brg));
        }
        let ending: Vec<(UnitId, Crank)> = self.world.resource::<AirTactics>().cranks.iter().filter(|(id, _)| !want.contains_key(id)).map(|(id, c)| (*id, *c)).collect();
        for (id, c) in ending {
            self.world.resource_mut::<AirTactics>().cranks.remove(&id);
            let Some(u) = self.unit(id) else { continue };
            let locked = live.iter().any(|m| m.id == c.munition && m.lock.is_some());
            self.note_tactic(t, u.side, msg("air.crank_end", &[&id.0, &c.munition, &if locked { "~air.why.autonomous" } else { "~air.why.missile_gone" }]));
        }
        for (id, (mid, brg)) in want {
            let Some(u) = self.unit(id) else { continue };
            let existing = self.world.resource::<AirTactics>().cranks.get(&id).copied();
            match existing {
                Some(c) => {
                    let hdg = math::wrap_tau(brg + f64::from(c.sign) * CRANK_ANGLE);
                    self.world.resource_mut::<AirTactics>().cranks.insert(id, Crank { munition: mid, hdg, ..c });
                }
                None => {
                    let (a, b) = (math::wrap_tau(brg + CRANK_ANGLE), math::wrap_tau(brg - CRANK_ANGLE));
                    let sign: i8 = if math::wrap_pi(a - u.hdg).abs() <= math::wrap_pi(b - u.hdg).abs() { 1 } else { -1 };
                    let hdg = if sign > 0 { a } else { b };
                    self.world.resource_mut::<AirTactics>().cranks.insert(id, Crank { munition: mid, sign, hdg, since: t });
                    let deg = format!("{:.0}", CRANK_ANGLE / DEG);
                    self.note_tactic(t, u.side, msg("air.crank", &[&id.0, &mid, &deg]));
                    // Late switch-on: the missile needs the radar the emission control silenced
                    // (a radar its player switched off stays off).
                    if !self.air_radar_on(id) && let Some(s) = self.world.resource::<AirTactics>().silent.get(&id).copied() {
                        let level = if matches!(s.restore, Emcon::Silent | Emcon::Navigation) { Emcon::Radars } else { s.restore };
                        self.world.resource_mut::<AirTactics>().silent.insert(id, Silent { lit: true, ..s });
                        self.exec(t, Command::SetEmcon { unit: id, level });
                        self.note_tactic(t, u.side, msg("air.radar_support", &[&id.0, &mid]));
                    }
                }
            }
        }
    }

    /// The unit a munition homes on (its lock, else what it is aimed at).
    fn homed(&self, m: &Munition) -> Option<UnitId> {
        if let Some(l) = m.lock { return Some(l); }
        match m.aim {
            Aim::Unit(id) => Some(id),
            Aim::Contact(c) => self.world.resource::<sense::Pictures>().0.get(&m.side).and_then(|p| p.tracks.get(&c)).map(|t| t.src),
            _ => None,
        }
    }

    fn run_notches(&mut self, t: Tick, live: &[Munition], models: &[WeaponModel]) {
        // Range of the last-ditch evasion of lot P8.4 against radar missiles.
        const EVADE_RANGE: f64 = 25_000.0;
        let mut want: BTreeMap<UnitId, (u32, f64, Option<f64>)> = BTreeMap::new();
        for m in live {
            if m.domain != 0 { continue; }
            let Some(w) = models.get(m.weapon as usize).filter(|w| radar_guided(w)) else { continue };
            let Some(target) = self.homed(m) else { continue };
            if want.contains_key(&target) { continue; }
            let Some(u) = self.unit(target).filter(|u| u.alive && u.side != m.side && matches!(u.motion, Motion::Air(_)) && !matches!(u.task, Task::Grounded { .. } | Task::Evade { .. })) else { continue };
            if !self.world.resource::<AirTactics>().enabled(u.side, u.id, NOTCH) { continue; }
            let d = super::motion::distance(u.lat, u.lon, m.lat, m.lon);
            if d <= EVADE_RANGE { continue; }
            // The radar the warning receiver hears guiding it: the shooter's while it needs it.
            let shooter = self.unit(m.shooter).filter(|s| s.alive);
            let (glat, glon, galt) = match shooter {
                Some(s) if needs_support(w, m) => (s.lat, s.lon, Some(s.alt)),
                _ => (m.lat, m.lon, None),
            };
            let (_, brg) = super::motion::distance_bearing(u.lat, u.lon, glat, glon);
            let (a, b) = (math::wrap_tau(brg + 0.5 * math::PI), math::wrap_tau(brg - 0.5 * math::PI));
            let hdg = if math::wrap_pi(a - u.hdg).abs() <= math::wrap_pi(b - u.hdg).abs() { a } else { b };
            // Under the guiding radar when the side's picture holds its carrier (its altitude).
            let seen = galt.and(shooter).and_then(|s| self.world.resource::<sense::Pictures>().0.get(&u.side)
                .and_then(|p| p.tracks.values().find(|tr| tr.src == s.id && tr.solved)).map(|tr| tr.alt));
            let alt = seen.map(|a| (a - NOTCH_BELOW).max(NOTCH_FLOOR)).filter(|a| *a < u.alt);
            want.insert(u.id, (m.id, hdg, alt));
        }
        let ending: Vec<(UnitId, Notch)> = self.world.resource::<AirTactics>().notches.iter().filter(|(id, _)| !want.contains_key(id)).map(|(id, n)| (*id, *n)).collect();
        for (id, n) in ending {
            self.world.resource_mut::<AirTactics>().notches.remove(&id);
            let Some(u) = self.unit(id) else { continue };
            let why = if matches!(u.task, Task::Evade { .. }) { "~air.why.evasion" } else { "~air.why.missile_gone" };
            self.note_tactic(t, u.side, msg("air.notch_end", &[&id.0, &n.munition, &why]));
        }
        for (id, (mid, hdg, alt)) in want {
            let Some(u) = self.unit(id) else { continue };
            let had = self.world.resource::<AirTactics>().notches.get(&id).copied();
            // The heading is chosen once (a notch does not swing from beam to beam); the altitude
            // follows the guiding radar.
            let (hdg, since) = match had { Some(n) if n.munition == mid => (n.hdg, n.since), _ => (hdg, t) };
            self.world.resource_mut::<AirTactics>().notches.insert(id, Notch { munition: mid, hdg, alt, since });
            if had.is_none_or(|n| n.munition != mid) {
                let deg = format!("{:.0}", hdg / DEG);
                self.note_tactic(t, u.side, msg("air.notch", &[&id.0, &mid, &deg]));
            }
        }
    }

    /// Type knowledge of the side's enemies: air reach and ESM of each platform in play.
    fn type_threats(&self) -> BTreeMap<u32, (f64, bool)> {
        let models = &self.world.resource::<super::weapons::WeaponModels>().0;
        let ars = &self.world.resource::<super::weapons::Arsenals>().0;
        let smodels = &self.world.resource::<sense::SensorModels>().0;
        let fits = &self.world.resource::<sense::Fits>().0;
        let mut out: BTreeMap<u32, (f64, bool)> = BTreeMap::new();
        for u in self.units() {
            let e = out.entry(u.platform).or_default();
            if let Some(a) = ars.get(&u.id) {
                for w in a.launchers.iter().map(|l| l.weapon).chain(a.stores.iter().map(|s| s.weapon)) {
                    if let Some(m) = models.get(w as usize) && m.decoy.is_none() { e.0 = e.0.max(m.range_max[0]); }
                }
            }
            if fits.get(&u.id).is_some_and(|v| v.iter().any(|f| smodels.get(f.model as usize).is_some_and(|m| m.kind == sense::SensorKind::Esm))) { e.1 = true; }
        }
        out
    }

    /// The threats a side knows of (its picture, type knowledge of identified contacts).
    fn side_threats(&self, side: u8, types: &BTreeMap<u32, (f64, bool)>) -> Threats {
        let mut th = Threats { bubbles: Vec::new(), air: Vec::new(), esm: Vec::new() };
        let pics = self.world.resource::<sense::Pictures>();
        let Some(p) = pics.0.get(&side) else { return th };
        for tr in p.confirmed().filter(|tr| tr.solved && !self.neutral_track(tr)) {
            let dom = if tr.domain != 0 { tr.domain } else { tr.sensed };
            let platform = (tr.class == sense::Class::Identified).then(|| self.unit(tr.src).map(|u| u.platform)).flatten();
            let known = platform.and_then(|p| types.get(&p)).copied();
            if dom & AIR != 0 { th.air.push((tr.lat, tr.lon, tr.contact)); }
            let reach = match known {
                Some((r, _)) => if dom & (SURFACE | LAND) != 0 { r } else { 0.0 },
                None if dom & SURFACE != 0 => ASSUMED_AIR_REACH_SURFACE,
                None if dom & LAND != 0 => ASSUMED_AIR_REACH_LAND,
                None => 0.0,
            };
            if reach > 0.0 { th.bubbles.push(Bubble { lat: tr.lat, lon: tr.lon, r: reach, contact: tr.contact }); }
            if known.is_some_and(|k| k.1) { th.esm.push((tr.lat, tr.lon, tr.alt.max(20.0), tr.contact)); }
        }
        th
    }

    /// Lot M31d (point 26.10): the contact of a known air defence of the side's picture (reach plus
    /// `THREAT_MARGIN`, as the emission control by threat) that covers one of the points, if any.
    pub(crate) fn known_air_defence(&self, side: u8, pts: &[(f64, f64)]) -> Option<u32> {
        if pts.is_empty() { return None; }
        let types = self.type_threats();
        let mut th = self.side_threats(side, &types);
        th.bubbles.extend(self.battery_bubbles(side, &types));
        th.bubbles.iter().find(|b| pts.iter().any(|&(la, lo)| super::motion::distance(b.lat, b.lon, la, lo) <= b.r + THREAT_MARGIN)).map(|b| b.contact)
    }

    /// TA-05 (H, escort jamming; emission control and attack profile under the rule
    /// `RADAR_BATTERY`, registry 48.15): the batteries of which the side's picture holds an identified
    /// command post or radar but no identified launcher. Each such known unit stands for its
    /// battery: a bubble centred on it with the air reach of the battery's launchers (the largest of
    /// their types). A battery with an identified launcher is left to `side_threats`.
    fn battery_bubbles(&self, side: u8, types: &BTreeMap<u32, (f64, bool)>) -> Vec<Bubble> {
        let mut out = Vec::new();
        let bats = &self.world.resource::<super::weapons::Batteries>().0;
        if bats.is_empty() { return out; }
        let Some(p) = self.world.resource::<sense::Pictures>().0.get(&side) else { return out };
        // Identified contacts of the picture by the unit they stand for (lowest contact first).
        let mut known: BTreeMap<UnitId, &sense::Track> = BTreeMap::new();
        for tr in p.confirmed().filter(|tr| tr.solved && tr.class == sense::Class::Identified && !self.neutral_track(tr)) {
            known.entry(tr.src).and_modify(|k| if tr.contact < k.contact { *k = tr }).or_insert(tr);
        }
        let reach_of = |id: &UnitId| self.unit(*id).and_then(|u| types.get(&u.platform)).map_or(0.0, |k| k.0);
        for b in bats {
            let units: Vec<UnitId> = b.cp.iter().chain(&b.members).copied().collect();
            let reach = units.iter().map(reach_of).fold(0.0, f64::max);
            if reach <= 0.0 || units.iter().any(|id| reach_of(id) > 0.0 && known.contains_key(id)) { continue; }
            let mut seen = BTreeSet::new();
            for id in units.iter().filter(|id| seen.insert(**id)) {
                if let Some(tr) = known.get(id) { out.push(Bubble { lat: tr.lat, lon: tr.lon, r: reach, contact: tr.contact }); }
            }
        }
        out
    }

    /// Whether an aircraft needs its radar for its task (H): combat air patrol, standing patrol,
    /// reconnaissance, airborne early warning.
    fn needs_radar(&self, u: &Unit) -> bool {
        if matches!(u.task, Task::Patrol { .. }) || matches!(u.mission, Mission::Patrol { .. }) { return true; }
        if self.mission_of(u.id).and_then(|id| self.missions().get(&id)).is_some_and(|m| matches!(m.kind, MissionKind::AirPatrol { .. } | MissionKind::Recon { .. } | MissionKind::Aew { .. })) { return true; }
        let models = &self.world.resource::<sense::SensorModels>().0;
        self.fits(u.id).iter().any(|f| models.get(f.model as usize).is_some_and(|m| m.kind == sense::SensorKind::Radar && m.range_max >= AEW_RANGE))
    }

    /// Registry 48.15: the bubbles of the batteries known by their radar alone, for an aircraft
    /// with the rule `RADAR_BATTERY` on (none otherwise), computed once a second per side.
    fn rule_bubbles(&self, u: &Unit, types: &mut Option<BTreeMap<u32, (f64, bool)>>, bats: &mut BTreeMap<u8, Vec<Bubble>>) -> Vec<Bubble> {
        if !self.air_rule_on(u.side, u.id, RADAR_BATTERY) { return Vec::new(); }
        bats.entry(u.side).or_insert_with(|| { let ty = types.get_or_insert_with(|| self.type_threats()); self.battery_bubbles(u.side, ty) }).clone()
    }

    fn run_emcon(&mut self, t: Tick, air: &[Unit], threats: &mut BTreeMap<u8, Threats>, bats: &mut BTreeMap<u8, Vec<Bubble>>) {
        const KEYS: [&str; 3] = ["~air.why.air_defence", "~air.why.fighters", "~air.why.esm"];
        let mut types: Option<BTreeMap<u32, (f64, bool)>> = None;
        // Registry 29.2: one line per side, reason and threat for the aircraft switched together.
        let mut notes: BTreeMap<(u8, &str, String), Vec<u32>> = BTreeMap::new();
        // Units silenced that are gone or on the ground: forgotten.
        let alive: BTreeSet<UnitId> = air.iter().map(|u| u.id).collect();
        let stale: Vec<UnitId> = self.world.resource::<AirTactics>().silent.keys().copied().filter(|id| !alive.contains(id)).collect();
        for id in stale { self.world.resource_mut::<AirTactics>().silent.remove(&id); }
        for u in air {
            let enabled = self.world.resource::<AirTactics>().enabled(u.side, u.id, EMCON);
            let state = self.world.resource::<AirTactics>().silent.get(&u.id).copied();
            if !enabled && state.is_none() { continue; }
            if !self.has_air_radar(u.id) { continue; }
            let extra = self.rule_bubbles(u, &mut types, bats);
            let th = threats.entry(u.side).or_insert_with(|| { let ty = types.get_or_insert_with(|| self.type_threats()); self.side_threats(u.side, ty) });
            // The threat it is in, if any: an air defence, an enemy aircraft, an ESM receiver of
            // the picture now (kind, contact, centre, radius); else the one remembered, as long as
            // it may still be there (its own radar off, the aircraft may have lost its track).
            let near = |la: f64, lo: f64| super::motion::distance(u.lat, u.lon, la, lo);
            let now: Option<(u8, u32, f64, f64, f64)> = th.bubbles.iter().chain(&extra).find(|b| near(b.lat, b.lon) <= b.r + THREAT_MARGIN).map(|b| (0, b.contact, b.lat, b.lon, b.r + THREAT_MARGIN))
                .or_else(|| th.air.iter().find(|a| near(a.0, a.1) <= AIR_THREAT).map(|a| (1, a.2, a.0, a.1, AIR_THREAT)))
                .or_else(|| th.esm.iter().map(|e| (e, ESM_THREAT.min(sense::horizon(u.alt, e.2)))).find(|(e, r)| near(e.0, e.1) <= *r).map(|(e, r)| (2, e.3, e.0, e.1, r)));
            let kept = state.filter(|s| s.seen.0 > 0 && t.0.saturating_sub(s.seen.0) as f64 * crate::time::TICK_S <= EMCON_HOLD[s.why as usize % 3] && near(s.lat, s.lon) <= s.r + EMCON_EXIT_MARGIN)
                .map(|s| (s.why, s.contact, s.lat, s.lon, s.r));
            let why = now.or(kept);
            let in_threat = enabled && why.is_some() && !self.needs_radar(u);
            // Radars needed to fire: a hostile air contact within reach, weapons free or attacked.
            let fire = if in_threat && self.rounds_for(u.id, AIR) > 0 {
                // P, 21/12/2026 (TA-03: F-35As lit their radars at over 100 km and never fired): the
                // lead over the distance at which an aircraft now fires at an aircraft
                // (`weapons::AIR_SHARE_CLOSING` of its reach), not over the published range.
                let reach = FIRE_LEAD * super::weapons::AIR_SHARE_CLOSING * self.weapon_reach(u.id, 0);
                // P, 21/12/2026 (TA-03: F-35A radars on and off every few seconds, the contact's
                // estimate moving across the threshold): once lit to fire, the radar stays on as
                // long as a target is within `EMCON_FIRE_HOLD` times that distance.
                let lit = state.is_some_and(|s| s.lit) && self.air_radar_on(u.id);
                let reach = if lit { reach * EMCON_FIRE_HOLD } else { reach };
                let free = self.world.resource::<super::weapons::Roe>().of_domain(u, self.world.resource::<super::weapons::Doctrine>(), self.world.resource::<super::weapons::DomainRoe>(), AIR) == super::weapons::RoeLevel::Free;
                let ordered = self.attack_of(u.id);
                th.air.iter().find(|a| near(a.0, a.1) <= reach && (free || ordered == Some(a.2))).map(|a| a.2)
            } else { None };
            let cranking = self.world.resource::<AirTactics>().cranks.contains_key(&u.id);
            let radiating = self.air_radar_on(u.id);
            let remember = |s: Silent| match now { Some((k, c, la, lo, r)) => Silent { why: k, contact: c, lat: la, lon: lo, r, seen: t, ..s }, None => s };
            match (in_threat, state) {
                (true, _) if fire.is_none() && !cranking && radiating => {
                    let restore = state.map_or_else(|| self.emcon(u.id), |s| s.restore);
                    let (k, c, la, lo, r) = why.expect("in a threat");
                    let s = remember(Silent { restore, lit: false, why: k, contact: c, lat: la, lon: lo, r, seen: state.map_or(t, |s| s.seen) });
                    self.world.resource_mut::<AirTactics>().silent.insert(u.id, s);
                    self.exec(t, Command::SetEmcon { unit: u.id, level: Emcon::Silent });
                    notes.entry((u.side, "air.emcon_off", format!("{}|{c}", KEYS[k as usize % 3]))).or_default().push(u.id.0);
                }
                (true, Some(s)) if fire.is_some() && !radiating => {
                    let level = if matches!(s.restore, Emcon::Silent | Emcon::Navigation) { Emcon::Radars } else { s.restore };
                    self.world.resource_mut::<AirTactics>().silent.insert(u.id, remember(Silent { lit: true, ..s }));
                    self.exec(t, Command::SetEmcon { unit: u.id, level });
                    self.note_tactic(t, u.side, msg("air.emcon_fire", &[&u.id.0, &fire.expect("checked")]));
                }
                (true, Some(s)) => { self.world.resource_mut::<AirTactics>().silent.insert(u.id, remember(s)); }
                (false, Some(s)) => {
                    self.world.resource_mut::<AirTactics>().silent.remove(&u.id);
                    if self.emcon(u.id) != s.restore { self.exec(t, Command::SetEmcon { unit: u.id, level: s.restore }); }
                    let k = if !enabled { "~air.why.switched_off" } else if why.is_some() { "~air.why.radar_needed" } else { "~air.why.threat_left" };
                    notes.entry((u.side, "air.emcon_restore", k.to_string())).or_default().push(u.id.0);
                }
                _ => {}
            }
        }
        for ((side, key, rest), ids) in notes {
            let who = ids.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
            self.note_tactic(t, side, format!("{}|{rest}", msg(key, &[&who])));
        }
    }

    fn run_profiles(&mut self, t: Tick, air: &[Unit], threats: &mut BTreeMap<u8, Threats>, bats: &mut BTreeMap<u8, Vec<Bubble>>) {
        let mut types: Option<BTreeMap<u32, (f64, bool)>> = None;
        let mut keep: BTreeSet<UnitId> = BTreeSet::new();
        for u in air {
            if !self.world.resource::<AirTactics>().enabled(u.side, u.id, PROFILE) { continue; }
            // An evasion is flown through: the profile is taken up again after it.
            if matches!(u.task, Task::Evade { .. }) { if self.world.resource::<AirTactics>().profiles.contains_key(&u.id) { keep.insert(u.id); } continue; }
            if u.task == Task::ReturnToBase { continue; }
            let Some(mid) = self.mission_of(u.id) else { continue };
            let Some(m) = self.missions().get(&mid) else { continue };
            let (zone, domains) = match m.kind {
                MissionKind::Strike { zone, domains, .. } => (zone, domains),
                MissionKind::Sead { zone, .. } => (zone, SURFACE | LAND),
                _ => continue,
            };
            if m.legs.get(&u.id).is_none_or(|l| l.stage != 1) { continue; }
            let extra = self.rule_bubbles(u, &mut types, bats);
            let th = threats.entry(u.side).or_insert_with(|| { let ty = types.get_or_insert_with(|| self.type_threats()); self.side_threats(u.side, ty) });
            // The bubbles of the picture, and the air defence its emission control remembers.
            let mut bubbles = th.bubbles.clone();
            bubbles.extend(extra);
            if let Some(s) = self.world.resource::<AirTactics>().silent.get(&u.id) && s.why == 0 && !bubbles.iter().any(|b| b.contact == s.contact) {
                bubbles.push(Bubble { lat: s.lat, lon: s.lon, r: s.r - THREAT_MARGIN, contact: s.contact });
            }
            // Approach a planned strike target first, then the nearest eligible contact.
            let strike = matches!(m.kind, MissionKind::Strike { .. });
            if strike && self.release_line(mid).is_some() { continue; }
            let pics = self.world.resource::<sense::Pictures>();
            let poly = self.shapes().missions.get(&mid);
            let (tl, tn) = pics.0.get(&u.side).and_then(|p| p.confirmed().filter(|tr| {
                let dom = if tr.domain != 0 { tr.domain } else { tr.sensed };
                tr.solved && !self.neutral_track(tr) && dom & domains != 0 && if strike {
                    super::strikes::in_strike_area(zone, poly, tr)
                } else { self.in_zone(poly, &zone, tr.lat, tr.lon) }
            }).min_by_key(|tr| (strike && !tr.planned(), super::motion::distance(u.lat, u.lon, tr.lat, tr.lon).to_bits(), tr.contact)))
                .map(|tr| (tr.lat, tr.lon)).unwrap_or((zone.lat, zone.lon));
            let d_t = super::motion::distance(u.lat, u.lon, tl, tn);
            let r_of = |b: &Bubble| b.r + THREAT_MARGIN;
            // Detour around the first bubble on the way that does not cover the target.
            let (tx, ty) = local(u.lat, u.lon, tl, tn);
            let len = math::sqrt(tx * tx + ty * ty).max(1.0);
            let (ux, uy) = (tx / len, ty / len);
            // (Inside the margin it still steers round; inside the reach itself it goes on.)
            // Lot M25 (point 7.9): the bubble being rounded is left only once the way to the target
            // clears it by `DETOUR_CLEAR` (it flies the tangent at that distance); before, the way
            // cleared the bare margin a moment after turning onto the tangent, the profile ended,
            // the aircraft turned back towards the bubble and the detour began again (every few
            // seconds in the campaign IA against IA).
            let rounding = self.world.resource::<AirTactics>().profiles.get(&u.id).and_then(|p| p.detour);
            let clear = |b: &Bubble| if rounding == Some(b.contact) { DETOUR_CLEAR * r_of(b) } else { r_of(b) };
            let on_way = bubbles.iter().filter(|b| super::motion::distance(b.lat, b.lon, tl, tn) > r_of(b) && super::motion::distance(u.lat, u.lon, b.lat, b.lon) > b.r)
                .filter_map(|b| {
                    let (bx, by) = local(u.lat, u.lon, b.lat, b.lon);
                    let along = bx * ux + by * uy;
                    let across = (bx * uy - by * ux).abs();
                    (along > 0.0 && along < len && across < clear(b)).then_some((along, *b))
                }).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.contact.cmp(&b.1.contact)));
            let mut hdg = None;
            let mut detour = None;
            if let Some((_, b)) = on_way {
                let off_by = DETOUR_CLEAR * r_of(&b);
                // The side: the shorter way through a point abeam the bubble, clear of the others.
                let (_, brg_t) = super::motion::distance_bearing(u.lat, u.lon, tl, tn);
                let cands = [1.0, -1.0].map(|s: f64| (s, super::motion::destination(b.lat, b.lon, brg_t + s * 0.5 * math::PI, off_by)));
                let best = cands.iter().filter(|(_, (la, lo))| bubbles.iter().all(|o| o.contact == b.contact || super::motion::distance(o.lat, o.lon, *la, *lo) > r_of(o)))
                    .map(|&(s, (la, lo))| (super::motion::distance(u.lat, u.lon, la, lo) + super::motion::distance(la, lo, tl, tn), s))
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((way, s)) = best && way <= DETOUR_MAX * d_t {
                    // Flown along the tangent to the bubble grown by `DETOUR_CLEAR`, on that side:
                    // taken again each second, the aircraft rounds the bubble outside it.
                    let (d_c, brg_c) = super::motion::distance_bearing(u.lat, u.lon, b.lat, b.lon);
                    hdg = Some(math::wrap_tau(brg_c + s * math::asin((off_by / d_c.max(1.0)).min(1.0))));
                    detour = Some(b.contact);
                }
            }
            let near_bubble = bubbles.iter().filter(|b| super::motion::distance(u.lat, u.lon, b.lat, b.lon) <= b.r + LOW_INGRESS)
                .min_by(|a, b| a.contact.cmp(&b.contact)).copied();
            // Lot P44 (decision of P, 28/12/2026): a low-observable aircraft (frontal radar
            // cross-section under `LOW_OBSERVABLE_RCS`) never goes down: it keeps the mission
            // altitude to its release (the detour still holds). The others go down near a bubble
            // and pop up early enough to be back at the mission altitude within the range of their
            // bombs (climb at `POPUP_CLIMB` at their speed, plus `POPUP_LEAD`); the release itself
            // waits for 90 % of the mission altitude (`weapons::BOMB_RELEASE_ALTITUDE_SHARE`).
            let stealth = {
                let sigs = self.world.resource::<sense::Signatures>();
                sigs.of.get(&u.id).and_then(|&i| sigs.models.get(i as usize)).is_some_and(|g| g.rcs[0] > 0.0 && g.rcs[0] < LOW_OBSERVABLE_RCS)
            };
            let mission_alt = match m.kind { MissionKind::Strike { alt, .. } | MissionKind::Sead { alt, .. } => alt, _ => 0.0 };
            let (bombs_only, bomb_reach) = self.world.resource::<super::weapons::Arsenals>().0.get(&u.id).map_or((false, 0.0), |ars| {
                let models = &self.world.resource::<super::weapons::WeaponModels>().0;
                let dis: Vec<usize> = [(SURFACE, 1usize), (LAND, 2usize)].iter().filter(|(b, _)| domains & b != 0).map(|(_, d)| *d).collect();
                let relevant: Vec<&WeaponModel> = ars.launchers.iter().map(|l| l.weapon).chain(ars.stores.iter().map(|s| s.weapon))
                    .filter(|&w| ars.rounds(w) > 0).filter_map(|w| models.get(w as usize))
                    .filter(|m| m.decoy.is_none() && dis.iter().any(|&d| m.range_max[d] > 0.0)).collect();
                let reach = relevant.iter().map(|m| dis.iter().map(|&d| m.range_max[d]).fold(0.0, f64::max)).fold(0.0, f64::max);
                (!relevant.is_empty() && relevant.iter().all(|m| m.kind == WeaponKind::Bomb), reach)
            });
            let climb = (mission_alt - LOW_AGL).max(0.0) / POPUP_CLIMB * u.spd.max(POPUP_MIN_SPEED);
            let popup = stealth || (bombs_only && d_t <= bomb_reach + climb + POPUP_LEAD);
            let low = near_bubble.is_some() && !popup;
            let was = self.world.resource::<AirTactics>().profiles.get(&u.id).copied();
            let now = Profile { low, popup, hdg, detour };
            if !low && !popup && hdg.is_none() {
                if let Some(p) = was {
                    self.world.resource_mut::<AirTactics>().profiles.remove(&u.id);
                    if p.low || p.detour.is_some() { self.note_tactic(t, u.side, msg("air.profile_end", &[&u.id.0, &"~air.why.threat_left"])); }
                }
                continue;
            }
            keep.insert(u.id);
            self.world.resource_mut::<AirTactics>().profiles.insert(u.id, now);
            let (was_low, was_popup, was_detour) = was.map_or((false, false, None), |p| (p.low, p.popup, p.detour));
            if low && !was_low && let Some(b) = near_bubble {
                let km = format!("{:.0}", super::motion::distance(u.lat, u.lon, b.lat, b.lon) / 1000.0);
                let agl = format!("{LOW_AGL:.0}");
                self.note_tactic(t, u.side, msg("air.profile_low", &[&u.id.0, &b.contact, &km, &agl]));
            }
            if let Some(c) = detour && detour != was_detour { self.note_tactic(t, u.side, msg("air.profile_detour", &[&u.id.0, &c])); }
            if stealth && !was_popup {
                self.note_tactic(t, u.side, msg("air.profile_stealth", &[&u.id.0]));
            } else if popup && !was_popup && was.is_some_and(|p| p.low) {
                let km = format!("{:.0}", d_t / 1000.0);
                self.note_tactic(t, u.side, msg("air.profile_popup", &[&u.id.0, &km]));
            }
        }
        // Aircraft that left their attack leg: the profile ends.
        let gone: Vec<(UnitId, Profile)> = self.world.resource::<AirTactics>().profiles.iter().filter(|(id, _)| !keep.contains(id)).map(|(id, p)| (*id, *p)).collect();
        for (id, p) in gone {
            // Those handled above (no threat left) are already out of the map.
            let Some(u) = self.unit(id) else { self.world.resource_mut::<AirTactics>().profiles.remove(&id); continue };
            let still = self.world.resource::<AirTactics>().profiles.contains_key(&id);
            if !still { continue; }
            self.world.resource_mut::<AirTactics>().profiles.remove(&id);
            if p.low || p.popup || p.detour.is_some() { self.note_tactic(t, u.side, msg("air.profile_end", &[&id.0, &"~air.why.leg_over"])); }
        }
    }
}
