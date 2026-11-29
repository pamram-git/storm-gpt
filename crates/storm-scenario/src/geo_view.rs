//! What the player sees of the geopolitics and the cyber operations (lot P12.6): levels,
//! request, gauges, decisions, own cyber operations and detected intrusions, alerts for the
//! automatic stops, and the territories for the map layer.

use crate::i18n::{tr, Lang};
use serde::Serialize;
use std::collections::BTreeMap;
use storm_core::engine::cyber::{CyberEventKind, OpState};
use storm_core::engine::geopol::{decision_key, level_key, GeoKind, COHESION, DECISIONS, OPINION};
use storm_core::engine::{Engine, UnitId};
use storm_core::math::DEG;
use storm_core::time::TICK_S;

/// Opinion and cohesion under which the "critical gauge" stop fires (before the thresholds).
pub const OPINION_ALERT: f64 = 25.0;
pub const COHESION_ALERT: f64 = 40.0;

#[derive(Clone, Debug, Serialize)]
pub struct DecisionView { pub kind: u8, pub name: String, pub effect: [f64; 3], pub delay_h: f64, pub ready_in_s: f64 }

#[derive(Clone, Debug, Serialize)]
pub struct OpView {
    pub id: u32,
    pub kind: u8,
    pub name: String,
    pub target: String,
    /// preparing, active, failed, ended, cancelled, void.
    pub state: &'static str,
    /// Seconds until the end of the preparation, or of the effect.
    pub left_s: f64,
    pub chance: f64,
    pub detected: bool,
    pub attributed: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
pub struct IntrusionView { pub at_s: f64, pub name: String, pub target: String, pub attributed: bool }

#[derive(Clone, Debug, Serialize)]
pub struct AlertView { pub key: String, pub kind: &'static str, pub text: String, pub at: Option<[f64; 2]> }

#[derive(Clone, Debug, Serialize)]
pub struct GeoView {
    pub enabled: bool,
    pub side: u8,
    /// Allowed level of each side, highest level the viewer acted at.
    pub allowed: [u8; 2],
    pub reached: u8,
    pub level_names: [String; 4],
    /// Level asked and seconds left.
    pub request: Option<(u8, f64)>,
    pub gauges: [f64; 3],
    pub start: [f64; 3],
    pub legitimacy_min: f64,
    pub oversteps: u32,
    pub neutral_strikes: u32,
    /// Political scores of blue and red (God eyes only).
    pub scores: Option<[f64; 2]>,
    pub decisions: Vec<DecisionView>,
    pub countries: [Vec<String>; 3],
    pub teams: u8,
    pub busy: u8,
    pub posture: u8,
    pub ops: Vec<OpView>,
    pub intrusions: Vec<IntrusionView>,
    pub alerts: Vec<AlertView>,
}

fn secs(ticks: u64) -> f64 { ticks as f64 * TICK_S }

/// The view of `viewer` (None: God eyes, seen from blue).
pub fn view(e: &Engine, names: &BTreeMap<u32, String>, platform_name: &dyn Fn(u32) -> String, viewer: Option<u8>, lang: Lang) -> GeoView {
    let t = |k: &str, a: &[&str]| tr(lang, k, a);
    let g = e.geopolitics();
    let side = viewer.unwrap_or(0).min(1);
    let now = e.tick();
    let sg = &g.sides[side as usize];
    let pic = e.picture(side);
    let unit_name = |id: UnitId| -> String {
        let own = e.unit(id).is_some_and(|u| u.side == side);
        if own || viewer.is_none() { return names.get(&id.0).cloned().unwrap_or_else(|| e.unit(id).map(|u| platform_name(u.platform)).unwrap_or_default()); }
        match pic.track_of(id) { Some(tr) => t("log.contact", &[&tr.contact.to_string()]), None => t("log.a_target", &[]) }
    };
    let decisions = DECISIONS.iter().enumerate().map(|(k, (eff, delay, _))| DecisionView {
        kind: k as u8, name: t(decision_key(k as u8), &[]), effect: *eff, delay_h: delay / 3600.0,
        ready_in_s: secs(sg.ready[k].0.saturating_sub(now.0)),
    }).collect();
    let cy = e.cyber();
    let ops = cy.ops.iter().filter(|o| viewer.is_none() || o.side == side).rev().take(40).map(|o| {
        let (state, left) = match o.state {
            OpState::Preparing => ("preparing", secs(o.ready.0.saturating_sub(now.0))),
            OpState::Active { until } => ("active", secs(until.0.saturating_sub(now.0))),
            OpState::Failed => ("failed", 0.0),
            OpState::Ended => ("ended", 0.0),
            OpState::Cancelled => ("cancelled", 0.0),
            OpState::Void => ("void", 0.0),
        };
        OpView { id: o.id, kind: o.kind as u8, name: t(o.kind.key(), &[]), target: unit_name(o.target), state, left_s: left, chance: o.chance,
            detected: o.detected, attributed: o.attributed }
    }).collect();
    let intrusions: Vec<IntrusionView> = cy.ops.iter().filter(|o| o.target_side == side && o.side != side && o.detected).map(|o| {
        let at = cy.events.iter().find(|ev| ev.op == o.id && ev.kind == CyberEventKind::Detected).map_or(0.0, |ev| secs(ev.tick.0));
        IntrusionView { at_s: at, name: t(o.kind.key(), &[]), target: unit_name(o.target), attributed: o.attributed == Some(true) }
    }).collect();
    // Alerts for the automatic stops: each has a stable key, the map stops on the new ones.
    let mut alerts = Vec::new();
    for (i, ev) in g.events.iter().enumerate() {
        if ev.side != side { continue; }
        match ev.kind {
            GeoKind::Reciprocal => alerts.push(AlertView { key: format!("rec:{i}"), kind: "escalation", text: t("stop.escalation", &[&t(level_key(ev.level), &[])]), at: None }),
            GeoKind::Scenario => {}
            _ => {}
        }
    }
    for (i, se) in g.scenario_events.iter().enumerate() {
        if se.fired.is_some() && !se.effect.message.is_empty() { alerts.push(AlertView { key: format!("ev:{i}"), kind: "geo_event", text: se.effect.message.clone(), at: None }); }
    }
    for o in cy.ops.iter().filter(|o| o.target_side == side && o.side != side && o.detected) {
        let at = e.unit(o.target).map(|u| [u.lon / DEG, u.lat / DEG]);
        alerts.push(AlertView { key: format!("cy:{}", o.id), kind: "intrusion", text: t("stop.intrusion", &[&t(o.kind.key(), &[]), &unit_name(o.target)]), at });
    }
    if sg.gauges[OPINION] < OPINION_ALERT { alerts.push(AlertView { key: "gauge:opinion".into(), kind: "gauge", text: t("stop.gauge_opinion", &[&format!("{:.0}", sg.gauges[OPINION])]), at: None }); }
    if sg.gauges[COHESION] < COHESION_ALERT { alerts.push(AlertView { key: "gauge:cohesion".into(), kind: "gauge", text: t("stop.gauge_cohesion", &[&format!("{:.0}", sg.gauges[COHESION])]), at: None }); }
    GeoView {
        enabled: g.enabled, side, allowed: [g.sides[0].allowed, g.sides[1].allowed], reached: sg.reached,
        level_names: [1, 2, 3, 4].map(|l| t(level_key(l), &[])),
        request: sg.request.map(|r| (r.to, secs(r.due.0.saturating_sub(now.0)))),
        gauges: sg.gauges, start: sg.start, legitimacy_min: g.config.legitimacy_min, oversteps: sg.oversteps, neutral_strikes: sg.neutral_strikes,
        scores: if viewer.is_none() { e.political_scores() } else { None },
        decisions,
        countries: [g.territory[0].countries.clone(), g.territory[1].countries.clone(), g.neutral.countries.clone()],
        teams: cy.teams[side as usize], busy: cy.busy(side), posture: cy.posture[side as usize],
        ops, intrusions, alerts,
    }
}

/// A territory part for the map: side (0 blue, 1 red, 2 neutral) and its rings in degrees.
#[derive(Clone, Debug, Serialize)]
pub struct TerritoryPart { pub side: u8, pub rings: Vec<Vec<[f64; 2]>> }

/// Territories for the map layer, rings thinned to about 0.02° (2 km) between kept points.
pub fn territories(e: &Engine) -> Vec<TerritoryPart> {
    let g = e.geopolitics();
    if !g.enabled { return Vec::new(); }
    let step = 0.02 * DEG;
    let mut out = Vec::new();
    for (side, terr) in [(0u8, &g.territory[0]), (1, &g.territory[1]), (2, &g.neutral)] {
        for part in &terr.parts {
            let rings: Vec<Vec<[f64; 2]>> = part.iter().filter_map(|r| {
                let mut v: Vec<[f64; 2]> = Vec::new();
                for p in &r.points {
                    if v.last().is_none_or(|q: &[f64; 2]| (q[0] - p[0] / DEG).abs() * DEG + (q[1] - p[1] / DEG).abs() * DEG >= step) { v.push([p[0] / DEG, p[1] / DEG]); }
                }
                (v.len() >= 3).then(|| { let f = v[0]; v.push(f); v })
            }).collect();
            if !rings.is_empty() { out.push(TerritoryPart { side, rings }); }
        }
    }
    out
}
