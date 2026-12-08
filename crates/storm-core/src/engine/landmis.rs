//! Requirement F-31 (lot V0d): two ground missions of the mission planner.
//!
//! - **Screen** (`MissionKind::Screen`, "couverture"): the ground units of the mission take posts
//!   spread evenly along a line between two points (unit `i` of `n`, in id order, at
//!   `(i + 0.5) / n` of the way), hold them and report the land contacts their side's picture
//!   holds within `depth + WATCH` of the line (one report per contact, `LandEventKind::Contact`).
//!   When the local balance of forces turns bad — at least `ratio` enemy land contacts for each
//!   unit of the screen left, counted within `RATIO_RADIUS` of its units — the whole screen falls
//!   back to its fallback point (`LandEventKind::FellBack`) and holds there; it does not go back to
//!   the line by itself. A unit that dies leaves its post: the posts are shared again among those
//!   left. The screen runs until cancelled; the rules of engagement in force are left as they are.
//! - **Support** (`MissionKind::Support`, "soutien"): field and rocket artillery units (indirect
//!   weapons reaching at most `ai::FIRE_UNIT_MAX_REACH` on land, as the AI's fire units of lot
//!   M23) assigned to the mission serve first the calls for fire of the units of the mission they
//!   support, then those of the side's other ground units. A call for fire is a live enemy land
//!   contact of the side's picture within `CALL_DISTANCE` of a friendly ground unit, located within
//!   `MAX_ERROR` and not within `DANGER_CLOSE` of a friendly ground unit; nearest the friend first.
//!   Each call gets the nearest free unit of the mission that reaches it within `REACH_SHARE` of
//!   its reach, through the ordinary attack order (`Command::Attack`): fire mission, effects and
//!   damage assessment are those of the engine. A unit is free without an attack order (firing on
//!   its own or not); for a call of the mission supported, a unit whose attack order is not on
//!   one of that mission's enemies is taken off it. The rules of engagement in force apply (weapons
//!   tight: an identified or IFF-hostile contact, not a planned target; weapons held: none), and
//!   the escalation level allowed when geopolitics are on. The mission ends (done) when the
//!   mission it supports ends; its units then stop. The AI leaves the units of a support mission
//!   to it (`storm-ai`, artillery).
//!   Decision of P (08/12/2026): the side is told, by a mission event, when a unit starts serving a
//!   unit outside the mission supported (once per change, `ServesOther`) and when the mission takes
//!   a unit off an attack order it did not give (the player's, `OrderReplaced`).
//!
//! Hypotheses H (to be validated by P): `WATCH` 5 km, `RATIO_RADIUS` 5 km, ratio 3 (classic 3 to 1
//! of the attacker, contacts counted one for one with the units of the screen), `CALL_DISTANCE`
//! 4 km (the default of the AI doctrines), `REACH_SHARE`, `DANGER_CLOSE` and `MAX_ERROR` those of
//! the AI's artillery (lot M23).
//!
//! State (`LandMissions`, saved at the end of the image from format 54, field `land_missions`):
//! contacts reported and the mission events. Empty while no such mission ran, so that the state
//! fingerprint stays the one of before.

use super::missions::{Leg, MissionKind, MissionRec, MissionState, Plans};
use super::sense::LAND;
use super::{motion, Command, Engine, Motion, Task, Tick, Unit, UnitId};
use crate::math;
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// A screen reports the contacts within its depth plus this distance of its line (m, H).
pub const WATCH: f64 = 5_000.0;
/// Enemies counted for the balance of forces within this distance of a unit of the screen (m, H).
pub const RATIO_RADIUS: f64 = 5_000.0;
/// Enemy land contacts per unit of the screen that make it fall back, by default (H).
pub const RATIO_DEFAULT: f64 = 3.0;
/// Bounds of the ratio a scenario or the player may set.
pub const RATIO_MIN: f64 = 0.5;
pub const RATIO_MAX: f64 = 20.0;
/// Depth of a screen by default (m), and largest (m).
pub const DEPTH_DEFAULT: f64 = 2_000.0;
pub const DEPTH_MAX: f64 = 20_000.0;
/// Shortest and longest screen line (m).
pub const LINE_MIN: f64 = 200.0;
pub const LINE_MAX: f64 = 100_000.0;
/// A unit is on its post within this distance (m).
pub const POST_TOLERANCE: f64 = 300.0;
/// A friendly ground unit calls for fire on an enemy within this distance (m, H).
pub const CALL_DISTANCE: f64 = 4_000.0;
/// Share of its reach an artillery unit fires within (as `storm-ai` artillery, H).
pub const REACH_SHARE: f64 = 0.75;
/// No fire at a contact this close to a friendly ground unit (m, H).
pub const DANGER_CLOSE: f64 = 400.0;
/// No fire at a contact located worse than this (m, H).
pub const MAX_ERROR: f64 = 500.0;
/// Mission events kept (the oldest go first).
pub const LOG_MAX: usize = 2_000;

/// What happened in a screen or a support mission.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum LandEventKind {
    /// A screen reports a land contact (its number, position as the side sees it, rad).
    Contact { contact: u32, lat: f64, lon: f64 },
    /// A screen fell back: `enemy` contacts near its `own` units.
    FellBack { enemy: u32, own: u32 },
    /// A support mission's unit `gun` was given contact `contact`, called by `friend` of the
    /// mission supported (`priority` true; the calls of other units give `ServesOther`).
    Fire { gun: UnitId, contact: u32, friend: UnitId, priority: bool },
    /// A support mission's unit `gun` serves `friend`, a unit outside the mission supported; said
    /// once each time the unit it serves changes (decision of P, 08/12/2026).
    ServesOther { gun: UnitId, friend: UnitId, contact: u32 },
    /// A support mission's unit `gun` left the attack order it had on `old` (not one given by the
    /// mission: the player's) for contact `contact`, called by `friend` of the mission supported.
    OrderReplaced { gun: UnitId, old: u32, contact: u32, friend: UnitId },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LandEvent { pub tick: Tick, pub mission: u32, pub kind: LandEventKind }

/// State of the screen and support missions (saved, format 54).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LandMissions {
    /// Contacts already reported, by (mission, contact).
    pub reported: BTreeSet<(u32, u32)>,
    /// Events, oldest first (at most `LOG_MAX`).
    pub events: Vec<LandEvent>,
    /// Unit each artillery unit of a support mission last served (to say a change only once).
    pub served: BTreeMap<UnitId, UnitId>,
    /// Contact each artillery unit of a support mission was last ordered to attack by its mission
    /// (an attack order on another contact is not the mission's).
    pub given: BTreeMap<UnitId, u32>,
}

impl LandMissions {
    pub fn is_empty(&self) -> bool { self.reported.is_empty() && self.events.is_empty() && self.served.is_empty() && self.given.is_empty() }
    fn push(&mut self, e: LandEvent) {
        self.events.push(e);
        if self.events.len() > LOG_MAX { let n = self.events.len() - LOG_MAX; self.events.drain(..n); }
    }
}

/// Posts of `n` units along the line from `a` to `b` (rad): at `(i + 0.5) / n` of the way.
pub fn screen_posts(a: (f64, f64), b: (f64, f64), n: usize) -> Vec<(f64, f64)> {
    let (d, brg) = motion::distance_bearing(a.0, a.1, b.0, b.1);
    (0..n).map(|i| motion::move_by(a.0, a.1, brg, d * (i as f64 + 0.5) / n as f64)).collect()
}

/// Distance (m) of a point from the segment `a`–`b` (local flat projection around `a`; the
/// lines of a screen are at most `LINE_MAX` long).
pub fn segment_distance(a: (f64, f64), b: (f64, f64), p: (f64, f64)) -> f64 {
    let k = math::cos(a.0);
    let xy = |q: (f64, f64)| ((q.1 - a.1) * k * math::R_EARTH, (q.0 - a.0) * math::R_EARTH);
    let (bx, by) = xy(b);
    let (px, py) = xy(p);
    let l2 = bx * bx + by * by;
    let s = if l2 > 0.0 { ((px * bx + py * by) / l2).clamp(0.0, 1.0) } else { 0.0 };
    math::sqrt(math::sq(px - s * bx) + math::sq(py - s * by))
}

/// Whether a track is a land contact (classified or as sensed).
fn land_track(tr: &super::sense::Track) -> bool { tr.domain == LAND || (tr.domain == 0 && tr.sensed == LAND) }

impl MissionKind {
    /// Ground missions of requirement F-31 (`landmis`), run by their own steps.
    pub fn land(&self) -> bool { matches!(self, MissionKind::Screen { .. } | MissionKind::Support { .. }) }
}

impl Engine {
    /// Requirement F-31: checks of a screen or a support mission of `side` about to be defined as
    /// `id` (other kinds pass).
    pub(crate) fn check_land_kind(&self, id: u32, side: u8, kind: &MissionKind) -> Result<(), String> {
        let ok = |x: f64| x.is_finite();
        let on_globe = |p: (f64, f64)| ok(p.0) && ok(p.1) && p.0.abs() <= math::PI * 0.5 && p.1.abs() <= math::PI;
        match *kind {
            MissionKind::Screen { a, b, fallback, depth, ratio } => {
                if !on_globe(a) || !on_globe(b) || !on_globe(fallback) { return Err("screen: a point is outside the globe".into()); }
                let len = motion::distance(a.0, a.1, b.0, b.1);
                if !(LINE_MIN..=LINE_MAX).contains(&len) { return Err(format!("screen: line of {:.1} km ({} to {} km)", len / 1000.0, LINE_MIN / 1000.0, LINE_MAX / 1000.0)); }
                if !ok(depth) || !(0.0..=DEPTH_MAX).contains(&depth) { return Err(format!("screen: depth {depth} m (0 to {DEPTH_MAX})")); }
                if !ok(ratio) || !(RATIO_MIN..=RATIO_MAX).contains(&ratio) { return Err(format!("screen: ratio {ratio} ({RATIO_MIN} to {RATIO_MAX})")); }
                Ok(())
            }
            MissionKind::Support { mission } => {
                if mission == id { return Err("support: a mission cannot support itself".into()); }
                let p = self.world.resource::<Plans>();
                let s = p.missions.get(&mission).ok_or_else(|| format!("support: no mission {mission}"))?;
                if s.side != side { return Err(format!("support: mission {} is of the other side", s.name)); }
                if matches!(s.kind, MissionKind::Support { .. }) { return Err(format!("support: mission {} is a support mission itself", s.name)); }
                if !matches!(s.state, MissionState::Active | MissionState::Waiting) { return Err(format!("support: mission {} has ended", s.name)); }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// Longest reach (m) on land of the field or rocket artillery of a unit with rounds left, if it
    /// carries some (as the AI's fire units, lot M23).
    pub fn artillery_reach(&self, id: UnitId) -> Option<f64> {
        let u = self.unit(id).filter(|u| u.alive && matches!(u.motion, Motion::Ground(_)))?;
        let models = &self.world.resource::<super::weapons::WeaponModels>().0;
        let a = self.world.resource::<super::weapons::Arsenals>().0.get(&u.id)?;
        let arty = |w: u32| models.get(w as usize).is_some_and(|m| m.kind == super::weapons::WeaponKind::Indirect && m.range_max[2] > 0.0 && m.range_max[2] <= super::ai::FIRE_UNIT_MAX_REACH);
        let reach = a.launchers.iter().filter(|l| arty(l.weapon) && a.rounds(l.weapon) > 0).filter_map(|l| models.get(l.weapon as usize)).map(|m| m.range_max[2]).fold(0.0, f64::max);
        (reach > 0.0).then_some(reach)
    }

    /// Whether a unit carries field or rocket artillery (rounds left or not): what a support
    /// mission takes.
    pub fn is_artillery(&self, id: UnitId) -> bool {
        let models = &self.world.resource::<super::weapons::WeaponModels>().0;
        self.unit(id).is_some_and(|u| matches!(u.motion, Motion::Ground(_)))
            && self.world.resource::<super::weapons::Arsenals>().0.get(&id).is_some_and(|a| a.launchers.iter().any(|l| models.get(l.weapon as usize)
                .is_some_and(|m| m.kind == super::weapons::WeaponKind::Indirect && m.range_max[2] > 0.0 && m.range_max[2] <= super::ai::FIRE_UNIT_MAX_REACH)))
    }


    /// Events of the screen and support missions, oldest first.
    pub fn land_events(&self) -> &[LandEvent] { &self.world.resource::<LandMissions>().events }

    /// Contacts a screen mission has reported so far.
    pub fn screen_reports(&self, mission: u32) -> Vec<u32> {
        self.world.resource::<LandMissions>().reported.range((mission, 0)..=(mission, u32::MAX)).map(|(_, c)| *c).collect()
    }

    /// Posts of the units of a screen mission now (rad), in unit id order.
    pub fn screen_posts_of(&self, mission: u32) -> Vec<(UnitId, (f64, f64))> {
        let p = self.world.resource::<Plans>();
        let Some(m) = p.missions.get(&mission) else { return Vec::new() };
        let MissionKind::Screen { a, b, .. } = m.kind else { return Vec::new() };
        let ids: Vec<UnitId> = m.legs.keys().copied().filter(|u| self.unit(*u).is_some_and(|x| x.alive && matches!(x.motion, Motion::Ground(_)))).collect();
        ids.iter().copied().zip(screen_posts(a, b, ids.len())).collect()
    }

    /// Once a second, a screen or support mission (instead of the ordinary steering).
    pub(crate) fn land_step(&mut self, m: &MissionRec, legs: &mut BTreeMap<UnitId, Leg>, t: Tick, out: &mut Vec<Command>) {
        match m.kind {
            MissionKind::Screen { a, b, fallback, depth, ratio } => self.screen_step(m, a, b, fallback, depth, ratio, legs, t, out),
            MissionKind::Support { mission } => self.support_step(m, mission, legs, t, out),
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn screen_step(&mut self, m: &MissionRec, a: (f64, f64), b: (f64, f64), fallback: (f64, f64), depth: f64, ratio: f64,
                   legs: &mut BTreeMap<UnitId, Leg>, t: Tick, out: &mut Vec<Command>) {
        let units: Vec<Unit> = legs.keys().filter_map(|i| self.unit(*i)).filter(|u| matches!(u.motion, Motion::Ground(_))).collect();
        // Units that are not ground units take no post.
        for (id, l) in legs.iter_mut() { if !units.iter().any(|u| u.id == *id) && l.stage == 0 { l.stage = 1; l.since = t; } }
        if units.is_empty() { return; }
        let heading = |u: &Unit, p: (f64, f64)| match u.task {
            Task::Goto { lat, lon, .. } | Task::Drive { lat, lon, .. } => motion::distance(lat, lon, p.0, p.1) < 100.0,
            _ => false,
        };
        let fell = units.iter().any(|u| legs.get(&u.id).is_some_and(|l| l.stage == 3));
        // Contacts of the side within the screen's watch.
        let (reports, enemy) = {
            let pics = self.world.resource::<super::sense::Pictures>();
            let seen: Vec<(u32, f64, f64)> = pics.0.get(&m.side).into_iter().flat_map(|p| p.confirmed()).filter(|tr| land_track(tr) && !self.neutral_track(tr)).map(|tr| (tr.contact, tr.lat, tr.lon)).collect();
            let watch = depth + WATCH;
            let lm = self.world.resource::<LandMissions>();
            let reports: Vec<(u32, f64, f64)> = seen.iter().copied().filter(|&(c, la, lo)| !lm.reported.contains(&(m.id, c)) && segment_distance(a, b, (la, lo)) <= watch).collect();
            let enemy = seen.iter().filter(|&&(_, la, lo)| units.iter().any(|u| motion::distance(u.lat, u.lon, la, lo) <= RATIO_RADIUS)).count() as u32;
            (reports, enemy)
        };
        {
            let mut lm = self.world.resource_mut::<LandMissions>();
            for (contact, lat, lon) in reports {
                lm.reported.insert((m.id, contact));
                lm.push(LandEvent { tick: t, mission: m.id, kind: LandEventKind::Contact { contact, lat, lon } });
            }
        }
        if fell {
            // Holding at the fallback point; sent again once a minute to those that stopped short.
            if t.0 % 6000 == 80 {
                for u in &units { if u.task == Task::Idle && motion::distance(u.lat, u.lon, fallback.0, fallback.1) > POST_TOLERANCE { out.push(Command::Goto { unit: u.id, lat: fallback.0, lon: fallback.1, speed: u.max_speed }); } }
            }
            return;
        }
        let own = units.len() as u32;
        if enemy > 0 && f64::from(enemy) >= ratio * f64::from(own) {
            for u in &units { out.push(Command::Goto { unit: u.id, lat: fallback.0, lon: fallback.1, speed: u.max_speed }); }
            for l in legs.values_mut() { l.stage = 3; l.since = t; }
            self.world.resource_mut::<LandMissions>().push(LandEvent { tick: t, mission: m.id, kind: LandEventKind::FellBack { enemy, own } });
            return;
        }
        // To the posts, then hold them.
        for (u, p) in units.iter().zip(screen_posts(a, b, units.len())) {
            let Some(l) = legs.get_mut(&u.id) else { continue };
            if motion::distance(u.lat, u.lon, p.0, p.1) <= POST_TOLERANCE {
                if l.stage != 1 { l.stage = 1; l.since = t; }
                continue;
            }
            if l.stage == 1 { l.stage = 0; l.since = t; }
            if !heading(u, p) { out.push(Command::Goto { unit: u.id, lat: p.0, lon: p.1, speed: u.max_speed }); }
        }
    }

    /// Whether the rules of engagement in force let `gun` fire at the track (and the escalation
    /// level, geopolitics on).
    fn support_allows(&self, gun: UnitId, side: u8, tr: &super::sense::Track, t: Tick) -> bool {
        use super::weapons::RoeLevel;
        let roe = match self.roe_against(gun, LAND) {
            Some(RoeLevel::Free) => true,
            Some(RoeLevel::Tight) => !tr.planned() && (tr.class == super::sense::Class::Identified || super::sense::iff_hostile(tr, t)),
            _ => false,
        };
        roe && (!self.geopolitics_enabled() || self.geo_need(side, None, tr.lat, tr.lon) <= self.geopolitics().sides.get(side as usize).map_or(u8::MAX, |s| s.allowed))
    }

    fn support_step(&mut self, m: &MissionRec, supported: u32, legs: &mut BTreeMap<UnitId, Leg>, t: Tick, out: &mut Vec<Command>) {
        for l in legs.values_mut() { if l.stage == 0 { l.stage = 1; l.since = t; } }
        // Artillery of the mission with rounds left, by id, and the contact each is ordered to attack.
        let mut guns: Vec<(Unit, f64, Option<u32>)> = legs.keys().filter_map(|i| self.artillery_reach(*i).and_then(|r| self.unit(*i).map(|u| (u, r, self.attack_of(*i))))).collect();
        if guns.is_empty() { return; }
        let side = m.side;
        let first: BTreeSet<UnitId> = self.world.resource::<Plans>().missions.get(&supported).map(|s| s.legs.keys().copied().collect()).unwrap_or_default();
        let units = self.units();
        let friends: Vec<&Unit> = units.iter().filter(|u| u.alive && u.side == side && matches!(u.motion, Motion::Ground(_))).collect();
        // Contacts already given to a unit of the side (the mission's own included).
        let taken: BTreeSet<u32> = friends.iter().filter_map(|u| self.attack_of(u.id)).collect();
        // Calls for fire: (priority first, distance to the friend, contact, friend).
        let mut calls: Vec<(bool, f64, super::sense::Track, UnitId)> = Vec::new();
        {
            let pics = self.world.resource::<super::sense::Pictures>();
            let Some(pic) = pics.0.get(&side) else { return };
            for tr in pic.confirmed().filter(|tr| land_track(tr) && tr.solved && tr.error <= MAX_ERROR && !taken.contains(&tr.contact) && !self.neutral_track(tr)) {
                if friends.iter().any(|f| motion::distance(f.lat, f.lon, tr.lat, tr.lon) < DANGER_CLOSE) { continue; }
                let near = |only: bool| friends.iter().filter(|f| !only || first.contains(&f.id)).filter(|f| !legs.contains_key(&f.id))
                    .map(|f| (motion::distance(f.lat, f.lon, tr.lat, tr.lon), f.id)).filter(|(r, _)| *r <= CALL_DISTANCE)
                    .min_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
                if let Some((r, f)) = near(true) { calls.push((true, r, tr.clone(), f)); }
                else if let Some((r, f)) = near(false) { calls.push((false, r, tr.clone(), f)); }
            }
        }
        calls.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.total_cmp(&y.1)).then(x.2.contact.cmp(&y.2.contact)));
        // A unit already on a call of the mission supported keeps it; one on another contact (a
        // call of other units, or a target it took on its own order) is taken off it for an
        // unserved call of the mission supported. A unit firing on its own (no attack order) is
        // given the call: its next salvos serve the ordered contact first.
        let held: BTreeSet<u32> = self.world.resource::<super::sense::Pictures>().0.get(&side)
            .map(|p| p.tracks.values().filter(|tr| first.iter().any(|f| self.unit(*f).is_some_and(|u| u.alive && motion::distance(u.lat, u.lon, tr.lat, tr.lon) <= CALL_DISTANCE))).map(|tr| tr.contact).collect())
            .unwrap_or_default();
        guns.retain(|g| g.2.is_none_or(|c| !held.contains(&c)));
        if guns.is_empty() { return; }
        let mut events = Vec::new();
        let mut served: Vec<(UnitId, UnitId, u32)> = Vec::new();
        for (priority, _, tr, friend) in calls {
            if guns.is_empty() { break; }
            let best = guns.iter().enumerate()
                .filter(|(_, g)| priority || g.2.is_none())
                .map(|(i, (g, reach, _))| (i, motion::distance(g.lat, g.lon, tr.lat, tr.lon), *reach))
                .filter(|&(i, r, reach)| r <= REACH_SHARE * reach && self.support_allows(guns[i].0.id, side, &tr, t) && self.can_attack(guns[i].0.id, tr.contact))
                .min_by(|x, y| x.1.total_cmp(&y.1).then(guns[x.0].0.id.cmp(&guns[y.0].0.id)));
            let Some((i, _, _)) = best else { continue };
            let (g, _, old) = guns.remove(i);
            out.push(Command::Attack { unit: g.id, contact: tr.contact });
            let lm = self.world.resource::<LandMissions>();
            // Decision of P (08/12/2026): the player is told when the mission replaces an attack
            // order of theirs, and when a unit starts serving another unit than the mission supported.
            if let Some(old) = old && lm.given.get(&g.id) != Some(&old) {
                events.push(LandEvent { tick: t, mission: m.id, kind: LandEventKind::OrderReplaced { gun: g.id, old, contact: tr.contact, friend } });
            }
            if priority { events.push(LandEvent { tick: t, mission: m.id, kind: LandEventKind::Fire { gun: g.id, contact: tr.contact, friend, priority } }); }
            else if lm.served.get(&g.id) != Some(&friend) { events.push(LandEvent { tick: t, mission: m.id, kind: LandEventKind::ServesOther { gun: g.id, friend, contact: tr.contact } }); }
            served.push((g.id, friend, tr.contact));
        }
        let mut lm = self.world.resource_mut::<LandMissions>();
        for e in events { lm.push(e); }
        for (g, f, c) in served { lm.served.insert(g, f); lm.given.insert(g, c); }
    }
}
