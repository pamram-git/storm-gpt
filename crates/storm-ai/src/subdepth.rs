//! Depth of the AI's submarines (point 26.3): a tactical behaviour of the commander, which picks
//! each submarine's ordered depth (`Command::SetAltitude`) from the sea floor, the sound layer
//! and the threat it knows, and logs why.
//!
//! Order of the reasons, first that applies (hypotheses H, to be validated by P):
//! 1. **launch**: a submarine in an active strike mission with long-range missiles comes to its
//!    launch depth, `LAUNCH_DEPTH` = 30 m (missiles leave the tubes or cells from shallow depth);
//! 2. **anti-submarine threat**: an enemy known with weapons against submarines within their
//!    reach plus `ASW_MARGIN` = 20 km (sonar beyond weapon reach) sends it deep, at
//!    `DEEP_SHARE` = 80 % of its operating depth, and slow, at `QUIET_SPEED` = 5 kn (quiet speed of
//!    diesel and nuclear boats), unless a mission sets its speed;
//! 3. **snorkel**: a diesel-electric boat whose battery is below `SNORKEL_BELOW` = 30 % comes up
//!    to `SNORKEL_DEPTH` = 15 m (never deeper than its diesel plant allows) to recharge, unless an
//!    enemy surface ship is known within `HIDE_RANGE`; below `SNORKEL_FORCED` = 10 % it snorkels
//!    anyway (no threat of point 2); once snorkelling it stays up until `SNORKEL_UNTIL` = 90 %;
//! 4. **hide**: an enemy surface ship known within `HIDE_RANGE` = 60 km (hull sonar ranges) sends
//!    it `BELOW_LAYER` = 30 m below the sonic layer of the ocean data (shadow zone of the hull
//!    sonars above it); without ocean data the layer is assumed at `LAYER_H` = 50 m (mid-latitude
//!    mixed layer); with ocean data and no layer, or at recruit level (E10 §6: the recruit does
//!    not use the layer), it goes to half its operating depth;
//! 5. **patrol**: otherwise `PATROL_DEPTH` = 50 m.
//!
//! Every depth is kept above `DEEP_SHARE` of the operating depth and above the sea-floor limit of
//! the engine (`Engine::seabed_limit`); a depth cut by the floor is logged with it. An order is
//! given when the reason changes or the depth moves by more than `REORDER` = 10 m, and only to a
//! submarine the side's network reaches (a deep submarine hears no order: it keeps its depth until
//! it comes back up). Unmanned underwater vehicles are left to their missions.

use crate::msg;
use crate::situation::{dist, dom_index, Situation};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use storm_core::engine::ai::{Level, SideView, SubDepth, Thought};
use storm_core::engine::missions::{MissionKind, MissionState};
use storm_core::engine::sense::{LAND, SUBSURFACE, SURFACE};
use storm_core::engine::{Command, Motion, UnitId};

pub const LAUNCH_DEPTH: f64 = -30.0;
pub const ASW_MARGIN: f64 = 20_000.0;
pub const DEEP_SHARE: f64 = 0.8;
pub const QUIET_SPEED: f64 = 5.0 * 1852.0 / 3600.0;
pub const SNORKEL_BELOW: f64 = 0.3;
pub const SNORKEL_FORCED: f64 = 0.1;
pub const SNORKEL_UNTIL: f64 = 0.9;
pub const SNORKEL_DEPTH: f64 = -15.0;
pub const HIDE_RANGE: f64 = 60_000.0;
pub const BELOW_LAYER: f64 = 30.0;
pub const LAYER_H: f64 = 50.0;
pub const PATROL_DEPTH: f64 = -50.0;
pub const REORDER: f64 = 10.0;

/// Why a depth was chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Reason { Launch, Asw, Snorkel, Layer, LayerAssumed, Hide, Patrol }

/// Last depth ordered to each submarine (m) and its reason (saved with the commander).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SubAi { pub ordered: BTreeMap<UnitId, (f64, Reason)> }

/// Depth (m, negative) and reason for one submarine; also whether the sea floor cut it.
/// `snorkelling`: the last depth ordered was for snorkelling.
pub fn choose(d: &SubDepth, launch: bool, asw: bool, surface: bool, recruit: bool, snorkelling: bool) -> (f64, Reason, bool) {
    let floor = d.seabed.map_or(f64::NEG_INFINITY, |s| s.0);
    let deepest = (DEEP_SHARE * d.max_depth).min(0.0);
    let snorkel = if d.snorkel < 0.0 { SNORKEL_DEPTH.max(d.snorkel) } else { SNORKEL_DEPTH };
    let (want, reason) = if launch {
        (LAUNCH_DEPTH, Reason::Launch)
    } else if asw {
        (deepest, Reason::Asw)
    } else if d.diesel && (d.battery < SNORKEL_FORCED || (d.battery < if snorkelling { SNORKEL_UNTIL } else { SNORKEL_BELOW } && !surface)) {
        (snorkel, Reason::Snorkel)
    } else if surface {
        match (recruit, d.ocean, d.layer) {
            (false, true, Some(l)) => (-(l + BELOW_LAYER), Reason::Layer),
            (false, false, _) => (-(LAYER_H + BELOW_LAYER), Reason::LayerAssumed),
            _ => (0.5 * d.max_depth, Reason::Hide),
        }
    } else {
        (PATROL_DEPTH, Reason::Patrol)
    };
    let kept = want.max(deepest);
    let depth = kept.max(floor).min(0.0);
    (depth, reason, depth > kept)
}

impl SubAi {
    pub fn think(&mut self, view: &SideView, sit: &Situation, recruit: bool, th: &mut Thought) {
        let missions: BTreeMap<u32, (MissionState, bool)> = view.missions().into_iter()
            .map(|m| (m.id, (m.state, matches!(m.kind, MissionKind::Strike { .. })))).collect();
        let own = view.own();
        self.ordered.retain(|id, _| own.iter().any(|u| u.id == *id));
        for u in own.iter().filter(|u| matches!(u.motion, Motion::Sea(_))) {
            let Some(d) = view.sub_depth(u.id) else { continue };
            if d.uuv || !view.reachable(u.id) { continue; }
            let mission = view.mission_of(u.id).and_then(|m| missions.get(&m).copied());
            let launch = mission == Some((MissionState::Active, true)) && view.strike_reach(u.id, SURFACE | LAND) > 0.0;
            let sub = dom_index(SUBSURFACE);
            let asw = sit.enemies.iter().filter(|(_, r, _)| r[sub] > 0.0).filter(|(e, r, _)| dist(u.lat, u.lon, e.lat, e.lon) <= r[sub] + ASW_MARGIN).count();
            let surface = sit.enemies.iter().any(|(e, _, _)| e.domain == SURFACE && dist(u.lat, u.lon, e.lat, e.lon) <= HIDE_RANGE);
            let snorkelling = self.ordered.get(&u.id).is_some_and(|o| o.1 == Reason::Snorkel);
            let (depth, reason, cut) = choose(&d, launch, asw > 0, surface, recruit, snorkelling);
            if self.ordered.get(&u.id).is_some_and(|(z, r)| *r == reason && (z - depth).abs() <= REORDER) { continue; }
            self.ordered.insert(u.id, (depth, reason));
            th.orders.push(Command::SetAltitude { unit: u.id, alt: depth });
            let m = format!("{:.0}", -depth);
            let id = u.id.0;
            let text = match reason {
                Reason::Launch => msg("ai.sub_launch", &[&id, &m]),
                Reason::Asw => msg("ai.sub_deep", &[&id, &m, &asw]),
                Reason::Snorkel => msg("ai.sub_snorkel", &[&id, &m, &format!("{:.0}", 100.0 * d.battery)]),
                Reason::Layer => msg("ai.sub_layer", &[&id, &m, &format!("{:.0}", d.layer.unwrap_or(0.0))]),
                Reason::LayerAssumed => msg("ai.sub_layer_h", &[&id, &m, &format!("{LAYER_H:.0}")]),
                Reason::Hide => msg("ai.sub_hide", &[&id, &m]),
                Reason::Patrol => msg("ai.sub_patrol", &[&id, &m]),
            };
            th.decisions.push((Level::Tactical, text));
            if cut { th.decisions.push((Level::Tactical, msg("ai.sub_floor", &[&id, &m, &format!("{:.0}", d.seabed.map_or(0.0, |s| s.1))]))); }
            if reason == Reason::Asw && mission.is_none() && u.cmd_spd > QUIET_SPEED {
                th.orders.push(Command::SetSpeed { unit: u.id, speed: QUIET_SPEED });
            }
        }
    }
}
