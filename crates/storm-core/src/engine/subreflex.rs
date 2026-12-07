//! Depth reflex of the submarines (point 26.14, decision of P of 05/12/2026): the depth of a
//! manned submarine is chosen by its crew, as an engine reflex, for the units of every side (the
//! player's as the AI's) under the same rules. It was a behaviour of the AI commander (point 26.3,
//! `storm-ai` subdepth), which only worked while the submarine heard its orders: with the networks
//! on, a submarine below 20 m hears nothing (`comms::can_talk`), so a submarine sent deep kept
//! its depth for ever. The crew now acts on what it knows itself.
//!
//! Switched on or off for a side or a unit (`Command::SetSubReflex`, scenario table
//! `[[sub_reflex]]`), inherited from the side, else the default: on for the sides of the AI
//! (`DEFAULT_AI`) and on for the player's side too (`DEFAULT_PLAYER`, H): it is what a crew does
//! without being told (as the evasion of the aircraft and the air tactics, on for every side), and
//! without it a player's submarine sent deep with the networks on never hears another order; the
//! player keeps the last word (explicit depth order, side or unit switch).
//!
//! **Explicit depth order**: a depth order of the player or of the scenario (journaled order
//! `SetAltitude`) to a submarine the reflex is steering switches the reflex off for that unit
//! (unit option off, written to the decision log), until the player switches it back on (unit
//! option on or inherited): the reflex then takes the depth ordered last as its patrol depth. The
//! depth given by the scenario at the start (before the reflex first acts) is only the starting
//! and patrol depth, not an override. The AI commanders give no depth orders any more.
//!
//! Order of the reasons, first that applies (hypotheses H):
//! 1. **launch**: a submarine in an active strike mission with long-range missiles or rockets
//!    against surface or land targets comes to its launch depth, `LAUNCH_DEPTH` = 30 m;
//! 2. **anti-submarine threat**: a contact of the side's picture with weapons against submarines
//!    (its type's reach when identified, `ASSUMED_ASW` by domain when not) within that reach plus
//!    `ASW_MARGIN` = 20 km sends it deep, at `DEEP_SHARE` = 80 % of its operating depth, and slow,
//!    at `QUIET_SPEED` = 5 kn, unless it is in a mission (its speed is given back afterwards if
//!    nobody changed it);
//! 3. **snorkel**: a diesel-electric boat whose battery is below `SNORKEL_BELOW` = 30 % comes up
//!    to `SNORKEL_DEPTH` = 15 m (never deeper than its diesel plant allows) unless a surface
//!    contact is known within `HIDE_RANGE`; below `SNORKEL_FORCED` = 10 % it snorkels anyway (no
//!    anti-submarine threat); once snorkelling it stays up until `SNORKEL_UNTIL` = 90 %;
//! 4. **hide**: a surface contact of the side's picture within `HIDE_RANGE` = 60 km sends it
//!    `BELOW_LAYER` = 30 m below the sonic layer of the ocean data; without ocean data the layer is
//!    assumed at `LAYER_H` = 50 m; with ocean data and no layer, half its operating depth;
//! 5. **communications**: with the side's networks on and a radio aboard, a submarine that has not
//!    been above 20 m for `COMMS_WINDOW_S` = 10 min in the last `COMMS_INTERVAL_S` = 2 h comes up
//!    to `COMMS_DEPTH` = 18 m (antenna mast, above the 20 m limit of the networks) for 10 min, so
//!    that the held orders and the picture reach it (broadcast schedule of the submarines);
//! 6. **patrol**: otherwise its patrol depth: the depth given by the scenario or ordered last when
//!    it is deeper than 20 m, else `PATROL_DEPTH` = 50 m.
//!
//! Only the contacts located within `MAX_FIX_ERROR` = 10 km count for reasons 2 and 4, and a threat
//! or a surface contact keeps acting `HOLD_S` = 5 min after it was last seen (lot M25).
//!
//! Every depth is kept above `DEEP_SHARE` of the operating depth and above the sea-floor limit
//! (`motion::seabed_limit`); a depth cut by the floor is logged with it. The reflex acts every
//! `PERIOD` (10 s); it writes to the decision log (level tactical) when the reason changes or the
//! depth moves by more than `REORDER` = 10 m. The recruit level of the AI no longer changes the
//! choice (crew reflex, not commander's skill). Unmanned underwater vehicles are left to their
//! missions.
//!
//! Hypotheses (H): the values above, `ASSUMED_ASW`, the defaults `DEFAULT_AI` and `DEFAULT_PLAYER`.

use super::ai::{Decision, Level};
use super::missions::{MissionKind, MissionState};
use super::sense::{self, LAND, SUBSURFACE, SURFACE};
use super::{Command, Engine, Motion, Tick, Unit, UnitId};
use crate::time::TICK_S;
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Reflex on for the units of a side played by the AI, and of the player's side, when neither the
/// unit nor its side says otherwise (H, see the module header).
pub const DEFAULT_AI: bool = true;
pub const DEFAULT_PLAYER: bool = true;
/// Launch depth of missiles and rockets from tubes or cells (m, H).
pub const LAUNCH_DEPTH: f64 = -30.0;
/// Margin added to the anti-submarine reach of a contact (m, H): sonar beyond weapon reach.
pub const ASW_MARGIN: f64 = 20_000.0;
/// Share of the operating depth a threatened submarine goes down to, and the deepest it goes (H).
pub const DEEP_SHARE: f64 = 0.8;
/// Quiet speed of diesel and nuclear boats (m/s, H): 5 kn.
pub const QUIET_SPEED: f64 = 5.0 * 1852.0 / 3600.0;
/// Battery thresholds of the snorkel (share, H).
pub const SNORKEL_BELOW: f64 = 0.3;
pub const SNORKEL_FORCED: f64 = 0.1;
pub const SNORKEL_UNTIL: f64 = 0.9;
/// Snorkel depth (m, H).
pub const SNORKEL_DEPTH: f64 = -15.0;
/// Surface contacts within this distance send the submarine below the layer (m, H): hull sonars.
pub const HIDE_RANGE: f64 = 60_000.0;
/// Depth below the sonic layer (m, H), and the layer assumed without ocean data (m, H).
pub const BELOW_LAYER: f64 = 30.0;
pub const LAYER_H: f64 = 50.0;
/// Patrol depth when none was given (m, H).
pub const PATROL_DEPTH: f64 = -50.0;
/// Depth above which a submarine talks on the networks (m, `comms::can_talk`).
pub const COMMS_LIMIT: f64 = -20.0;
/// Depth of the communication window (m, H): antenna mast, 2 m above the limit.
pub const COMMS_DEPTH: f64 = -18.0;
/// A networked submarine comes up at least this often (s, H) for this long (s, H).
pub const COMMS_INTERVAL_S: f64 = 2.0 * 3600.0;
pub const COMMS_WINDOW_S: f64 = 10.0 * 60.0;
/// The decision log is written when the depth moves by more than this (m, H).
pub const REORDER: f64 = 10.0;
/// The reflex acts every `PERIOD` ticks (10 s), at `PHASE`.
pub const PERIOD: u64 = 1000;
pub const PHASE: u64 = 345;
/// Lot M25 (point 7.9): a contact located worse than this is not acted on (m, H). Passive fixes
/// of 30 to 90 km error jumped by tens of km from one scan to the next and sent the boats deep,
/// back to patrol depth and below the layer every 10 to 20 s (campaign IA against IA).
pub const MAX_FIX_ERROR: f64 = 10_000.0;
/// Lot M25 (point 7.9): an anti-submarine threat or a surface contact keeps acting this long after
/// it was last in the side's picture (s, H): contacts that come and go between scans no longer
/// swing the boat between its depths.
pub const HOLD_S: f64 = 300.0;
/// Anti-submarine reach assumed for a contact not identified, by domain (m, H, as the situation
/// map of the AI): surface ships 10 km, submarines 20 km, aircraft and land none.
pub const ASSUMED_ASW: [(u8, f64); 2] = [(SURFACE, 10_000.0), (SUBSURFACE, 20_000.0)];

/// Why a depth was chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Reason { Launch, Asw, Snorkel, Layer, LayerAssumed, Hide, Comms, Patrol }

/// What the reflex keeps of a submarine: depth and reason last written, patrol depth, last
/// communication window, start of the present stay above 20 m, speed to give back after a quiet
/// run.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SubState { pub depth: f64, pub reason: Reason, pub patrol: f64, pub heard: Tick, pub shallow: Option<Tick>, pub quiet: Option<f64> }

/// Options and what is going on (saved, format 43; in the fingerprint once not empty).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SubReflex {
    /// Options by side and by unit: 0 inherited, 1 on, 2 off.
    pub sides: BTreeMap<u8, u8>,
    pub units: BTreeMap<UnitId, u8>,
    pub subs: BTreeMap<UnitId, SubState>,
}

impl SubReflex {
    pub fn is_empty(&self) -> bool { self.sides.is_empty() && self.units.is_empty() && self.subs.is_empty() }

    /// Whether the reflex is on for a unit: its own option, else its side's, else the default
    /// (`ai`: the side is played by the AI).
    pub fn enabled(&self, side: u8, unit: UnitId, ai: bool) -> bool {
        let pick = |c: Option<&u8>| match c { Some(1) => Some(true), Some(2) => Some(false), _ => None };
        pick(self.units.get(&unit)).or_else(|| pick(self.sides.get(&side))).unwrap_or(if ai { DEFAULT_AI } else { DEFAULT_PLAYER })
    }
}

/// Last anti-submarine threat (tick, number of threats) and last surface contact (tick) acting on
/// each boat (lot M25; saved, format 45; in the fingerprint once not empty).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Held { pub asw: Option<(Tick, u32)>, pub surface: Option<Tick> }

#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SubHold(pub BTreeMap<UnitId, Held>);

/// What the choice of a depth reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inputs {
    /// Deepest operating depth of the model and deepest depth of its diesel plant (m, negative).
    pub max_depth: f64,
    pub snorkel: f64,
    /// Deepest depth the sea floor allows (m, negative).
    pub floor: Option<f64>,
    /// Ocean data loaded, and the sonic layer depth where it is (m, positive).
    pub ocean: bool,
    pub layer: Option<f64>,
    /// Share of the battery left, diesel-electric boat that must snorkel, snorkelling now.
    pub battery: f64,
    pub diesel: bool,
    pub snorkelling: bool,
    /// Active strike with long-range weapons; anti-submarine threats known; surface contact known
    /// within `HIDE_RANGE`; communication window due.
    pub launch: bool,
    pub asw: u32,
    pub surface: bool,
    pub comms: bool,
    /// Patrol depth (m, negative).
    pub patrol: f64,
}

/// Depth (m, negative) and reason for one submarine, and whether the sea floor cut it.
pub fn choose(i: &Inputs) -> (f64, Reason, bool) {
    let floor = i.floor.unwrap_or(f64::NEG_INFINITY);
    let deepest = (DEEP_SHARE * i.max_depth).min(0.0);
    let snorkel = if i.snorkel < 0.0 { SNORKEL_DEPTH.max(i.snorkel) } else { SNORKEL_DEPTH };
    let low = i.battery < if i.snorkelling { SNORKEL_UNTIL } else { SNORKEL_BELOW };
    let (want, reason) = if i.launch {
        (LAUNCH_DEPTH, Reason::Launch)
    } else if i.asw > 0 {
        (deepest, Reason::Asw)
    } else if i.diesel && (i.battery < SNORKEL_FORCED || (low && !i.surface)) {
        (snorkel, Reason::Snorkel)
    } else if i.surface {
        match (i.ocean, i.layer) {
            (true, Some(l)) => (-(l + BELOW_LAYER), Reason::Layer),
            (false, _) => (-(LAYER_H + BELOW_LAYER), Reason::LayerAssumed),
            (true, None) => (0.5 * i.max_depth, Reason::Hide),
        }
    } else if i.comms {
        (COMMS_DEPTH, Reason::Comms)
    } else {
        (i.patrol, Reason::Patrol)
    };
    let kept = want.max(deepest);
    let depth = kept.max(floor).min(0.0);
    (depth, reason, depth > kept)
}

fn msg(key: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut s = format!("@{key}");
    for a in args { s.push('|'); s.push_str(&a.to_string().replace('|', "/")); }
    s
}

fn ticks(s: f64) -> u64 { (s / TICK_S).round() as u64 }

/// Anti-submarine threats (lat, lon, reach) and surface contacts (lat, lon) of a side's picture.
type SubThreats = (Vec<(f64, f64, f64)>, Vec<(f64, f64)>);

/// A submarine the reflex steers: unit, model data (operating depth, snorkel depth, diesel boat,
/// battery share).
struct Boat { u: Unit, max_depth: f64, snorkel: f64, diesel: bool, battery: f64 }

impl Engine {
    /// Set the reflex on, off or back to inherited (`None`) for a side or one of its units.
    pub(crate) fn set_sub_reflex(&mut self, side: u8, unit: Option<UnitId>, on: Option<bool>) -> bool {
        if let Some(id) = unit && self.unit(id).is_none_or(|u| u.side != side) { return false; }
        let code = match on { None => 0, Some(true) => 1, Some(false) => 2 };
        let mut sr = self.world.resource_mut::<SubReflex>();
        fn put<K: Ord>(m: &mut BTreeMap<K, u8>, k: K, c: u8) { if c == 0 { m.remove(&k); } else { m.insert(k, c); } }
        match unit { Some(id) => put(&mut sr.units, id, code), None => put(&mut sr.sides, side, code) }
        true
    }

    /// Depth reflex options and states.
    pub fn sub_reflex(&self) -> &SubReflex { self.world.resource::<SubReflex>() }

    /// Whether a unit is a manned submarine (the reflex steers it when on).
    pub fn manned_sub(&self, id: UnitId) -> bool {
        self.unit(id).is_some_and(|u| matches!(u.motion, Motion::Sea(i) if self.sea_model(i).is_some_and(|m| m.submarine && !m.battery_only())))
    }

    /// Whether the depth reflex is on for a unit (whatever its kind).
    pub fn sub_reflex_on(&self, id: UnitId) -> bool {
        self.unit(id).is_some_and(|u| self.world.resource::<SubReflex>().enabled(u.side, id, self.has_commander(u.side)))
    }

    fn note_sub(&mut self, t: Tick, side: u8, text: String) {
        self.world.resource_mut::<super::ai::AiData>().log.push(Decision { tick: t, side, level: Level::Tactical, text });
    }

    /// A journaled order about to be applied (player, scenario): a depth order to a submarine the
    /// reflex steers switches the reflex off for that unit.
    pub(crate) fn sub_depth_order(&mut self, t: Tick, c: &Command) {
        let Command::SetAltitude { unit, alt } = *c else { return };
        if !self.world.resource::<SubReflex>().subs.contains_key(&unit) || !self.sub_reflex_on(unit) || !self.manned_sub(unit) { return; }
        let Some(u) = self.unit(unit) else { return };
        {
            let mut sr = self.world.resource_mut::<SubReflex>();
            sr.units.insert(unit, 2);
            sr.subs.remove(&unit);
        }
        self.note_sub(t, u.side, msg("ai.sub_reflex_off", &[&unit.0, &format!("{:.0}", -alt.min(0.0))]));
    }

    /// Anti-submarine reach (m) of each platform in play (type knowledge): longest reach of its
    /// weapons against submarines.
    fn asw_reach(&self, platform: u32) -> f64 {
        let models = &self.world.resource::<super::weapons::WeaponModels>().0;
        let ars = &self.world.resource::<super::weapons::Arsenals>().0;
        let mut r: f64 = 0.0;
        for u in self.index.values().filter_map(|&e| self.world.get::<Unit>(e)).filter(|u| u.platform == platform) {
            let Some(a) = ars.get(&u.id) else { continue };
            for w in a.launchers.iter().map(|l| l.weapon).chain(a.stores.iter().map(|s| s.weapon)) {
                if let Some(m) = models.get(w as usize) && m.decoy.is_none() { r = r.max(m.range_max[3]); }
            }
        }
        r
    }

    /// What a side's picture holds against its submarines: anti-submarine threats (lat, lon,
    /// reach) and surface contacts (lat, lon).
    fn sub_threats(&self, side: u8, types: &mut BTreeMap<u32, f64>) -> SubThreats {
        let (mut asw, mut surface) = (Vec::new(), Vec::new());
        let pics = self.world.resource::<sense::Pictures>();
        let Some(p) = pics.0.get(&side) else { return (asw, surface) };
        for tr in p.confirmed().filter(|tr| tr.solved && tr.error <= MAX_FIX_ERROR && !self.neutral_track(tr)) {
            let dom = if tr.domain != 0 { tr.domain } else { tr.sensed };
            let platform = (tr.class == sense::Class::Identified).then(|| self.unit(tr.src).map(|u| u.platform)).flatten();
            let reach = match platform {
                Some(pf) => *types.entry(pf).or_insert_with(|| self.asw_reach(pf)),
                None => ASSUMED_ASW.iter().filter(|(b, _)| dom & b != 0).map(|(_, r)| *r).fold(0.0, f64::max),
            };
            if reach > 0.0 { asw.push((tr.lat, tr.lon, reach)); }
            if dom & SURFACE != 0 { surface.push((tr.lat, tr.lon)); }
        }
        (asw, surface)
    }

    /// Whether a unit in an active strike mission carries long-range weapons with rounds left
    /// against surface or land targets.
    fn sub_launch(&self, id: UnitId) -> bool {
        let Some(m) = self.mission_of(id).and_then(|m| self.missions().get(&m)) else { return false };
        if m.state != MissionState::Active || !matches!(m.kind, MissionKind::Strike { .. }) { return false; }
        let models = &self.world.resource::<super::weapons::WeaponModels>().0;
        let Some(a) = self.world.resource::<super::weapons::Arsenals>().0.get(&id) else { return false };
        self.strike_launchers(id, SURFACE | LAND).iter().filter(|(_, w)| a.rounds(*w) > 0)
            .any(|(_, w)| models.get(*w as usize).is_some_and(|m| m.range_max[1] > 0.0 || m.range_max[2] > 0.0))
    }

    /// Every 10 s (phase 345): the depth of each manned submarine whose reflex is on.
    pub(crate) fn run_sub_reflex(&mut self, t: Tick) {
        if t.0 % PERIOD != PHASE { return; }
        use crate::naval::Store;
        let boats: Vec<Boat> = self.units().into_iter().filter(|u| u.alive).filter_map(|u| {
            let Motion::Sea(i) = u.motion else { return None };
            let m = self.sea_model(i).filter(|m| m.submarine && !m.battery_only())?;
            let has = |st: Store| m.plants.iter().any(|p| p.store == st);
            let diesel = has(Store::Fuel) && !has(Store::Unlimited) && m.battery_max > 0.0 && u.aip <= 0.0 && u.fuel > 0.0;
            let battery = if m.battery_max > 0.0 { (u.battery / m.battery_max).clamp(0.0, 1.0) } else { 1.0 };
            Some(Boat { u, max_depth: m.max_depth, snorkel: m.snorkel, diesel, battery })
        }).collect();
        {
            let mut sr = self.world.resource_mut::<SubReflex>();
            if boats.is_empty() && sr.subs.is_empty() { return; }
            sr.subs.retain(|id, _| boats.iter().any(|b| b.u.id == *id));
        }
        self.world.resource_mut::<SubHold>().0.retain(|id, _| boats.iter().any(|b| b.u.id == *id));
        let ocean = self.world.resource::<sense::Acoustics>().ocean.identity() != super::motion::NO_OCEAN;
        let month = crate::acoustic::month_of(self.now_unix());
        let mut types: BTreeMap<u32, f64> = BTreeMap::new();
        let mut threats: BTreeMap<u8, SubThreats> = BTreeMap::new();
        for b in boats {
            let u = b.u;
            let id = u.id;
            let state = self.world.resource::<SubReflex>().subs.get(&id).copied();
            if !self.sub_reflex_on(id) {
                // Switched off: the speed of a quiet run is given back, the state forgotten.
                self.world.resource_mut::<SubHold>().0.remove(&id);
                if let Some(st) = state {
                    self.world.resource_mut::<SubReflex>().subs.remove(&id);
                    if let Some(v) = st.quiet && (u.cmd_spd - QUIET_SPEED).abs() < 0.01 { self.exec(t, Command::SetSpeed { unit: id, speed: v }); }
                }
                continue;
            }
            let patrol = state.map_or(if u.cmd_alt <= COMMS_LIMIT { u.cmd_alt } else { PATROL_DEPTH }, |s| s.patrol);
            let mut heard = state.map_or(t, |s| s.heard);
            let mut shallow = state.and_then(|s| s.shallow);
            if u.alt >= COMMS_LIMIT {
                let since = *shallow.get_or_insert(t);
                if t.0.saturating_sub(since.0) >= ticks(COMMS_WINDOW_S) { heard = t; }
            } else { shallow = None; }
            let networked = {
                let cm = self.world.resource::<super::comms::Comms>();
                cm.networked.contains(&u.side) && cm.fits.contains_key(&id)
            };
            // Due when it has not completed a window for the interval, until the window is done.
            let comms = networked && (t.0.saturating_sub(heard.0) >= ticks(COMMS_INTERVAL_S) || state.is_some_and(|s| s.reason == Reason::Comms && heard != t));
            let th = threats.entry(u.side).or_insert_with(|| self.sub_threats(u.side, &mut types));
            let near = |la: f64, lo: f64| super::motion::distance(u.lat, u.lon, la, lo);
            let mut asw = th.0.iter().filter(|(la, lo, r)| near(*la, *lo) <= r + ASW_MARGIN).count() as u32;
            let mut surface = th.1.iter().any(|(la, lo)| near(*la, *lo) <= HIDE_RANGE);
            // Lot M25: what was seen less than `HOLD_S` ago still acts.
            {
                let hold = ticks(HOLD_S);
                let mut h = self.world.resource::<SubHold>().0.get(&id).copied().unwrap_or_default();
                if asw > 0 { h.asw = Some((t, asw)); } else if let Some((ta, n)) = h.asw { if t.0.saturating_sub(ta.0) <= hold { asw = n; } else { h.asw = None; } }
                if surface { h.surface = Some(t); } else if let Some(ts) = h.surface { if t.0.saturating_sub(ts.0) <= hold { surface = true; } else { h.surface = None; } }
                let mut sh = self.world.resource_mut::<SubHold>();
                if h == Held::default() { sh.0.remove(&id); } else { sh.0.insert(id, h); }
            }
            let seabed = self.seabed_limit(id);
            let layer = if ocean { crate::acoustic::sonic_layer_depth(&self.world.resource::<sense::Acoustics>().ocean.profile(u.lat, u.lon, crate::acoustic::propagation_month(month))) } else { None };
            let inputs = Inputs { max_depth: b.max_depth, snorkel: b.snorkel, floor: seabed.map(|s| s.0), ocean, layer, battery: b.battery, diesel: b.diesel,
                                  snorkelling: state.is_some_and(|s| s.reason == Reason::Snorkel), launch: self.sub_launch(id), asw, surface, comms, patrol };
            let (depth, reason, cut) = choose(&inputs);
            let write = state.is_none_or(|s| s.reason != reason || (s.depth - depth).abs() > REORDER);
            if (u.cmd_alt - depth).abs() > 0.5 { self.exec(t, Command::SetAltitude { unit: id, alt: depth }); }
            // Quiet run under a threat, outside a mission; the speed is given back afterwards.
            let mut quiet = state.and_then(|s| s.quiet);
            if reason == Reason::Asw {
                if quiet.is_none() && self.mission_of(id).is_none() && u.cmd_spd > QUIET_SPEED {
                    quiet = Some(u.cmd_spd);
                    self.exec(t, Command::SetSpeed { unit: id, speed: QUIET_SPEED });
                }
            } else if let Some(v) = quiet.take() && (u.cmd_spd - QUIET_SPEED).abs() < 0.01 {
                self.exec(t, Command::SetSpeed { unit: id, speed: v });
            }
            let logged = if write { depth } else { state.map_or(depth, |s| s.depth) };
            self.world.resource_mut::<SubReflex>().subs.insert(id, SubState { depth: logged, reason, patrol, heard, shallow, quiet });
            if !write { continue; }
            let m = format!("{:.0}", -depth);
            let n = id.0;
            let text = match reason {
                Reason::Launch => msg("ai.sub_launch", &[&n, &m]),
                Reason::Asw => msg("ai.sub_deep", &[&n, &m, &asw]),
                Reason::Snorkel => msg("ai.sub_snorkel", &[&n, &m, &format!("{:.0}", 100.0 * b.battery)]),
                Reason::Layer => msg("ai.sub_layer", &[&n, &m, &format!("{:.0}", layer.unwrap_or(0.0))]),
                Reason::LayerAssumed => msg("ai.sub_layer_h", &[&n, &m, &format!("{LAYER_H:.0}")]),
                Reason::Hide => msg("ai.sub_hide", &[&n, &m]),
                Reason::Comms => msg("ai.sub_comms", &[&n, &m, &format!("{:.1}", t.0.saturating_sub(heard.0) as f64 * TICK_S / 3600.0)]),
                Reason::Patrol => msg("ai.sub_patrol", &[&n, &m]),
            };
            self.note_sub(t, u.side, text);
            if cut { self.note_sub(t, u.side, msg("ai.sub_floor", &[&n, &m, &format!("{:.0}", seabed.map_or(0.0, |s| s.1))])); }
        }
    }
}
