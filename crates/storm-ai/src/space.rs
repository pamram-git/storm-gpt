//! The AI and space (lot P11.9, decisions of P, 29/11/2026).
//!
//! - **Discretion during the enemy passes**: while an enemy imaging or listening satellite known
//!   to the side passes over the theatre, the ground units without mission nor contact stop and
//!   fall silent (radars and radio), then take their route and their emissions back. Expert:
//!   every pass; Veteran: one pass in two; Recruit: never.
//! - **Pictures**: at the start over its objectives, then over the enemy groups it has not seen
//!   for more than 6 h; at most 4 requests waiting; the products feed its situation map like
//!   any sighting (same information as the player).
//! - **Anti-satellite**: only at Expert, and only if the scenario allows "everything" (the AI
//!   never raises its rule): the enemy imaging satellite passing most often over the theatre.
//!
//! Its state is saved with the commander.

use crate::{msg, Difficulty};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use storm_core::engine::ai::{Level, SideView, Thought};
use storm_core::engine::motion::distance;
use storm_core::engine::sense::Emcon;
use storm_core::engine::{Command, Motion, Task, UnitId};

/// Lead before a pass for the units to stop and fall silent (s).
pub const HIDE_LEAD_S: f64 = 60.0;
/// A unit with an enemy contact closer than this is in contact and does not hide (m).
pub const CONTACT_RADIUS: f64 = 15_000.0;
/// Age of the information on an enemy group before the AI asks for a picture of it (s): 6 h,
/// less the two minutes before its situation map forgets a ground group.
pub const STALE_S: f64 = 6.0 * 3600.0 - 120.0;
/// Requests waiting at most.
pub const MAX_REQUESTS: usize = 4;
/// Radius of an AI request (m).
pub const REQUEST_RADIUS: f64 = 10_000.0;

/// A unit hidden for a pass: what it was doing, until when (Unix s).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hidden { pub task: Task, pub emcon: Emcon, pub silent: bool, pub until: f64 }

/// Space state of the commander.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SpaceAi {
    pub hidden: BTreeMap<UnitId, Hidden>,
    /// Pass already handled (satellite, start), so that the decision is taken once.
    pub pass: Option<(u32, i64)>,
    /// Objectives already asked for.
    pub asked_objectives: bool,
    /// Products already read up to this delivery time (Unix s).
    pub read_to: f64,
}

/// Lot M30a (point 27.17): dazzling lasers, switched off from the start, are switched on
/// `HIDE_LEAD_S` before an enemy imaging or listening pass the side knows of and off after it,
/// only when the side's rule "space weapons" allows reversible weapons.
fn lasers(view: &SideView, th: &mut Thought) {
    use storm_core::engine::counterspace::SpaceRoe;
    let pass = view.enemy_isr_pass(HIDE_LEAD_S).is_some();
    let allowed = view.space_roe() >= SpaceRoe::Reversible;
    for u in view.own() {
        let Some(on) = view.laser(u.id) else { continue };
        if !view.reachable(u.id) { continue; }
        let want = pass && allowed;
        if want != on {
            th.orders.push(Command::SetJammer { unit: u.id, kind: storm_core::engine::JAM_LASER, on: want });
            th.decisions.push((Level::Tactical, msg(if want { "ai.laser_on" } else { "ai.laser_off" }, &[&u.id.0])));
        }
    }
}

/// Synthetic contact numbers of the enemies seen by satellite in the situation map.
pub const SPACE_CONTACTS: u32 = 0x7e00_0000;

impl SpaceAi {
    /// Every call, space on: discretion, pictures, anti-satellite.
    pub fn think(&mut self, view: &SideView, difficulty: Difficulty, memory: &mut crate::situation::Memory, th: &mut Thought) {
        if !view.space_on() { return; }
        self.discretion(view, difficulty, th);
        lasers(view, th);
        self.read_products(view, memory);
        if view.tick().0 % 6000 == 75 || !self.asked_objectives { self.pictures(view, memory, th); }
        if difficulty == Difficulty::Expert && view.tick().0 % 6000 == 75 { asat(view, th); }
    }

    fn discretion(&mut self, view: &SideView, difficulty: Difficulty, th: &mut Thought) {
        let now = view.now_unix();
        let pass = view.enemy_isr_pass(HIDE_LEAD_S);
        let contacts = view.contacts();
        let in_contact = |lat: f64, lon: f64| contacts.iter().any(|c| distance(lat, lon, c.lat, c.lon) <= CONTACT_RADIUS);
        // Units back to work: the pass is over, or they got a mission or a contact.
        let back: Vec<UnitId> = self.hidden.iter().filter(|(id, h)| {
            let u = view.unit(**id);
            u.is_none_or(|u| !u.alive) || now > h.until || view.mission_of(**id).is_some() || u.is_some_and(|u| in_contact(u.lat, u.lon))
        }).map(|(k, _)| *k).collect();
        let mut resumed = 0;
        for id in back {
            let h = self.hidden.remove(&id).expect("listed");
            if view.unit(id).is_none_or(|u| !u.alive) { continue; }
            if view.mission_of(id).is_none() && let Task::Goto { lat, lon, speed } | Task::Drive { lat, lon, speed, .. } = h.task {
                th.orders.push(Command::Goto { unit: id, lat, lon, speed });
            }
            if h.emcon != Emcon::Silent { th.orders.push(Command::SetEmcon { unit: id, level: h.emcon }); }
            if !h.silent { th.orders.push(Command::SetRadioSilence { unit: id, on: false }); }
            resumed += 1;
        }
        if resumed > 0 { th.decisions.push((Level::Operational, msg("ai.space_resume", &[&resumed]))); }
        let Some((sat, aos, los)) = pass else { return };
        let key = (sat, aos as i64);
        if self.pass == Some(key) { return; }
        self.pass = Some(key);
        let hide = match difficulty {
            Difficulty::Expert => true,
            // One pass in two, by the parity of the pass (deterministic).
            Difficulty::Veteran => (u64::from(sat) ^ (aos as i64 as u64 / 60)).is_multiple_of(2),
            Difficulty::Recruit => false,
        };
        if !hide { return; }
        let mut n = 0;
        for u in view.own() {
            if !matches!(u.motion, Motion::Ground(_)) || self.hidden.contains_key(&u.id) || !view.reachable(u.id) { continue; }
            if view.mission_of(u.id).is_some() || view.attacking(u.id) || in_contact(u.lat, u.lon) { continue; }
            let emcon = view.emcon(u.id).unwrap_or(Emcon::Silent);
            let silent = view.radio_silent(u.id);
            if matches!(u.task, Task::Goto { .. } | Task::Drive { .. }) { th.orders.push(Command::Stop { unit: u.id }); }
            if emcon != Emcon::Silent { th.orders.push(Command::SetEmcon { unit: u.id, level: Emcon::Silent }); }
            if !silent { th.orders.push(Command::SetRadioSilence { unit: u.id, on: true }); }
            self.hidden.insert(u.id, Hidden { task: u.task, emcon, silent, until: los + 30.0 });
            n += 1;
        }
        if n > 0 { th.decisions.push((Level::Operational, msg("ai.space_hide", &[&n, &((los - now).max(0.0) / 60.0).round()]))); }
    }

    /// The side's products: every object seen becomes an enemy estimate of the situation map.
    fn read_products(&mut self, view: &SideView, memory: &mut crate::situation::Memory) {
        let seen = view.products_since(self.read_to);
        if seen.is_empty() { return; }
        let start = view.now_unix() - view.tick().0 as f64 * storm_core::time::TICK_S;
        for (k, (product, lat, lon, error, domain, platform, ready, shot)) in seen.into_iter().enumerate() {
            let contact = SPACE_CONTACTS + (product & 0xffff) * 64 + (k as u32 & 63);
            // Lot M30a (point 27.17): the estimate dates from the shot, not from the delivery.
            let tick = storm_core::time::Tick(((shot - start).max(0.0) / storm_core::time::TICK_S) as u64);
            memory.enemies.insert(contact, crate::situation::Estimate { contact, lat, lon, domain, platform, seen: tick, error, live: false });
            self.read_to = self.read_to.max(ready);
        }
    }

    /// Requests: the objectives at the start, then the enemy groups not seen for 6 h.
    fn pictures(&mut self, view: &SideView, memory: &crate::situation::Memory, th: &mut Thought) {
        if !view.can_image() { self.asked_objectives = true; return; }
        let mut pending = view.pending_requests();
        let mut targets: Vec<(f64, f64)> = Vec::new();
        if !self.asked_objectives {
            self.asked_objectives = true;
            use storm_core::engine::missions::ObjectiveKind as K;
            for o in view.objectives() {
                if let K::Hold { zone } | K::Take { zone } | K::Deny { zone, .. } | K::DenyAtMost { zone, .. } | K::Destroy { zone, .. } | K::Neutralize { zone, .. } = &o.kind { targets.push((zone.lat, zone.lon)); }
            }
        }
        let t = view.tick();
        let mut stale: Vec<&crate::situation::Estimate> = memory.enemies.values()
            .filter(|e| !e.live && t.0.saturating_sub(e.seen.0) as f64 * storm_core::time::TICK_S > STALE_S).collect();
        stale.sort_by(|a, b| a.seen.cmp(&b.seen).then(a.contact.cmp(&b.contact)));
        targets.extend(stale.iter().map(|e| (e.lat, e.lon)));
        let mut id = view.next_space_request();
        let mut asked = 0;
        for (lat, lon) in targets {
            if pending.len() >= MAX_REQUESTS { break; }
            if pending.iter().any(|&(a, b)| distance(a, b, lat, lon) < 2.0 * REQUEST_RADIUS) { continue; }
            th.orders.push(Command::SpaceRequest { id, side: view.side(), lat, lon, radius: REQUEST_RADIUS, priority: 1 });
            pending.push((lat, lon));
            id += 1;
            asked += 1;
        }
        if asked > 0 { th.decisions.push((Level::Operational, msg("ai.space_request", &[&asked]))); }
    }
}

/// Anti-satellite (Expert, rule "everything" given by the scenario): every launcher with a
/// missile and no order aims the enemy imaging satellite passing most often over the theatre.
fn asat(view: &SideView, th: &mut Thought) {
    if view.space_roe() < storm_core::engine::counterspace::SpaceRoe::All { return; }
    // Lot P12.7: an anti-satellite shot is an act of level 4: never above the allowed level.
    if view.geo_on() && view.geo_allowed() < 4 { return; }
    for (id, rounds, ceiling) in view.asat_launchers() {
        if rounds == 0 || view.asat_busy(id) || !view.reachable(id) { continue; }
        let Some(sat) = view.asat_target(ceiling) else { continue };
        th.orders.push(Command::AsatTarget { unit: id, sat });
        th.decisions.push((Level::Theatre, msg("ai.asat", &[&view.sat_name(sat)])));
    }
}
