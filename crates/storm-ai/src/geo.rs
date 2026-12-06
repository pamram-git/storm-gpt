//! The AI and the geopolitics (lot P12.7): escalation, decisions of the menu, cyber.
//!
//! Provisional choices (P asked to go on without stopping, 29/11/2026; to be confirmed):
//! - **Never an overstep**: the engine caps every shot of an AI side, attack orders and offensive
//!   missions included; the AI's satellite communications jammers stay off below level 2 and its
//!   anti-satellite missiles below level 4.
//! - **Escalation requests** by profile, only while in contact with the enemy and with enough
//!   legitimacy (threshold + 5): aggressive asks one level up every 30 min up to 4; methodical one
//!   level every 6 h up to 3; opportunist asks to match the adversary's level, then one more when
//!   its legitimacy is high (≥ 60); cautious never asks (the reciprocity of an adverse overstep
//!   still raises it).
//! - **Decisions** (Veteran and Expert), every 10 min: statement when opinion falls 10 below its
//!   start, diplomatic step when legitimacy is within 15 of the threshold or cohesion below 45,
//!   civil measure when opinion is below 35.
//! - **Cyber** (Veteran: one operation at a time, Expert: every team), every 5 min, never twice on
//!   the same target within 24 h, only operations at or under its allowed level: radar
//!   neutralisation on an enemy air defence near its strike or SEAD zones, command jamming on an
//!   enemy command post, base paralysis on an installation of an enemy air base while enemy
//!   aircraft are known (level 3), satellite products on an enemy ground station (point 27.18),
//!   network cut on an enemy unit in contact, reconnaissance on an enemy not seen for an hour.
//! - **Posture**: reinforced after a detected intrusion in the last 6 h, maximum at Expert after
//!   two, back to normal after 12 h without.
//!
//! Its state is saved with the commander.

use crate::{msg, Difficulty, Profile};
use serde::{Deserialize, Serialize};
use storm_core::engine::ai::{Level, SideView, Thought};
use storm_core::engine::motion::distance;
use storm_core::engine::Command;
use storm_core::time::{Tick, TICK_S};

/// Enemy contacts within this distance of an own unit make the side "in contact" (m).
pub const CONTACT_RADIUS: f64 = 100_000.0;
/// Air defences within this distance of a strike or SEAD zone are cyber targets (m).
pub const STRIKE_RADIUS: f64 = 150_000.0;

/// Geopolitical state of the commander.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GeoAi {
    /// Last escalation request.
    pub last_request: Option<Tick>,
}

impl GeoAi {
    pub fn think(&mut self, view: &SideView, profile: Profile, difficulty: Difficulty, th: &mut Thought) {
        if !view.geo_on() { return; }
        let t = view.tick().0;
        if t % 18_000 == 175 { self.escalation(view, profile, th); }
        if t % 60_000 == 275 && difficulty != Difficulty::Recruit { decisions(view, th); }
        if t % 30_000 == 375 && difficulty != Difficulty::Recruit { cyber(view, difficulty, th); }
        if t % 30_000 == 475 { posture(view, difficulty, th); }
    }

    fn escalation(&mut self, view: &SideView, profile: Profile, th: &mut Thought) {
        let (own, foe) = (view.geo_allowed(), view.geo_foe_allowed());
        if own >= 4 || view.geo_request_pending() || view.geo_gauges()[0] < view.geo_legitimacy_min() + 5.0 { return; }
        let contacts = view.contacts();
        let ours = view.own();
        let engaged = contacts.iter().any(|c| ours.iter().any(|u| distance(u.lat, u.lon, c.lat, c.lon) <= CONTACT_RADIUS));
        if !engaged { return; }
        let since = |s: f64| self.last_request.is_none_or(|l| (view.tick().0.saturating_sub(l.0)) as f64 * TICK_S >= s);
        let want = match profile {
            Profile::Aggressive => since(1800.0),
            Profile::Methodical => own < 3 && since(6.0 * 3600.0),
            Profile::Opportunist => own < foe || (view.geo_gauges()[0] >= 60.0 && since(6.0 * 3600.0)),
            Profile::Cautious => false,
        };
        if !want { return; }
        th.orders.push(Command::RequestEscalation { side: view.side() });
        self.last_request = Some(view.tick());
        th.decisions.push((Level::Theatre, msg("ai.geo_request", &[&(own + 1)])));
    }
}

/// Decisions of the menu when a gauge falls.
fn decisions(view: &SideView, th: &mut Thought) {
    let g = view.geo_gauges();
    let start = view.geo_start();
    let min = view.geo_legitimacy_min();
    let mut take = |k: u8, key: &str| {
        if view.geo_decision_ready(k) {
            th.orders.push(Command::GeoDecision { side: view.side(), kind: k });
            th.decisions.push((Level::Theatre, msg(key, &[])));
        }
    };
    if g[1] < start[1] - 10.0 { take(0, "ai.geo_statement"); }
    if g[0] < min + 15.0 || g[2] < 45.0 { take(1, "ai.geo_diplomacy"); }
    if g[1] < 35.0 { take(2, "ai.geo_civil"); }
}

/// A choice of targets among the contacts.
type Pick<'a> = dyn Fn(&storm_core::engine::ai::ContactView) -> bool + 'a;

/// Cyber operations of the free teams.
fn cyber(view: &SideView, difficulty: Difficulty, th: &mut Thought) {
    let mut free = view.cyber_free();
    if difficulty == Difficulty::Veteran { free = free.min(1u8.saturating_sub(view.cyber_preparing())); }
    if free == 0 { return; }
    let level = view.geo_allowed();
    let contacts = view.contacts();
    let ours = view.own();
    let zones: Vec<(f64, f64)> = view.missions().iter().filter(|m| matches!(m.kind, storm_core::engine::missions::MissionKind::Strike { .. } | storm_core::engine::missions::MissionKind::Sead { .. }))
        .filter_map(|m| m.kind.zone().map(|z| (z.lat, z.lon))).collect();
    let mut used: Vec<u32> = Vec::new();
    // (operation, level, which contacts)
    let near_zone = |c: &storm_core::engine::ai::ContactView| zones.iter().any(|z| distance(c.lat, c.lon, z.0, z.1) <= STRIKE_RADIUS);
    let in_contact = |c: &storm_core::engine::ai::ContactView| ours.iter().any(|u| distance(u.lat, u.lon, c.lat, c.lon) <= CONTACT_RADIUS);
    let stale = |c: &storm_core::engine::ai::ContactView| (view.tick().0.saturating_sub(c.last.0)) as f64 * TICK_S > 3600.0;
    // Point 27.18: base paralysis on an enemy air base (installation of the base) while enemy
    // aircraft are known, satellite products on an enemy ground station (both were never used).
    let enemy_air = contacts.iter().any(|c| c.domain == storm_core::engine::sense::AIR);
    let air_base = |_: &storm_core::engine::ai::ContactView| enemy_air;
    let any = |_: &storm_core::engine::ai::ContactView| true;
    let plans: [(u8, u8, &Pick); 6] = [
        (3, 2, &near_zone), (2, 2, &any), (4, 3, &air_base), (5, 2, &any), (1, 2, &in_contact), (0, 1, &stale),
    ];
    for (kind, need, pick) in plans {
        if free == 0 { break; }
        if need > level { continue; }
        for c in contacts.iter().filter(|c| pick(c)) {
            if free == 0 { break; }
            if used.contains(&c.contact) || view.cyber_tried(c.contact) || !view.cyber_suits(kind, c.contact) { continue; }
            th.orders.push(Command::CyberStart { side: view.side(), kind, contact: c.contact });
            th.decisions.push((Level::Operational, msg("ai.cyber_op", &[&format!("~cyber.{}", ["recon", "network", "command", "radar", "base", "station"][kind as usize]), &c.contact])));
            used.push(c.contact);
            free -= 1;
        }
    }
}

/// Defensive posture from the intrusions detected.
fn posture(view: &SideView, difficulty: Difficulty, th: &mut Thought) {
    let recent = view.cyber_intrusions(6.0 * 3600.0);
    let want = if recent >= 2 && difficulty == Difficulty::Expert { 2 } else if recent >= 1 { 1 } else if view.cyber_intrusions(12.0 * 3600.0) == 0 { 0 } else { view.cyber_posture() };
    if want != view.cyber_posture() {
        th.orders.push(Command::SetCyberPosture { side: view.side(), level: want });
        th.decisions.push((Level::Theatre, msg("ai.cyber_posture", &[&format!("~cyber.p{want}")])));
    }
}
