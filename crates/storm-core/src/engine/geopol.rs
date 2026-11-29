//! Geopolitics (lot P12, decisions of P, 29/11/2026): game rules only.
//!
//! - **Escalation ladder** per side, four levels: 1 crisis, 2 limited conflict, 3 open conflict,
//!   4 deep strikes (nuclear weapons stay out of the game). Each level caps what the side may do
//!   (lot P12.2): rules of engagement, strikes on the adversary's territory, space weapons, cyber.
//! - **Mixed constraint**: a side asks to go one level up; the answer comes after a political
//!   delay set by the scenario (2 h by default), granted when its international legitimacy is at
//!   least the scenario's threshold, refused otherwise. Going down is immediate. Acting above the
//!   allowed level stays possible but costs dearly (lot P12.2-P12.3).
//! - **Territory** of each side: the land of its countries (Natural Earth 1:10m, de facto view),
//!   clipped to the theatre, plus polygons of the scenario. A point in no side's territory is
//!   neutral or at sea.
//! - The module is optional (Options and scenario section `[geopolitics]`); off, nothing changes
//!   and the fingerprints stay those of before. Saved (format 32); checked every 10 s.

use super::Engine;
use crate::time::Tick;
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};

/// Lowest and highest levels of the ladder.
pub const LEVEL_MIN: u8 = 1;
pub const LEVEL_MAX: u8 = 4;
/// Political delay of an escalation request by default (s).
pub const DELAY_S: f64 = 7200.0;
/// International legitimacy at the start, and the lowest that still lets a request through,
/// by default (0 to 100; the gauges move from lot P12.3).
pub const LEGITIMACY_START: f64 = 60.0;
pub const LEGITIMACY_MIN: f64 = 40.0;
/// Phase of the 10 s check (ticks of 10 ms, modulo 1,000).
pub(crate) const GEO_PHASE: u64 = 650;

/// Dictionary key of a level's name.
pub fn level_key(level: u8) -> &'static str {
    match level { 1 => "geo.crisis", 2 => "geo.limited", 3 => "geo.open", _ => "geo.deep" }
}

/// Reads a level from the scenario file: its number or its name (French or English).
pub fn parse_level(s: &str) -> Option<u8> {
    match s.to_lowercase().as_str() {
        "1" | "crise" | "crisis" => Some(1),
        "2" | "conflit limité" | "conflit limite" | "limited" | "limited conflict" => Some(2),
        "3" | "conflit ouvert" | "open" | "open conflict" => Some(3),
        "4" | "frappes en profondeur" | "deep" | "deep strikes" => Some(4),
        _ => None,
    }
}

/// An escalation request waiting for its answer.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request { pub to: u8, pub made: Tick, pub due: Tick }

/// Where a side stands.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SideGeo {
    /// Level the side is allowed to act at.
    pub allowed: u8,
    /// Highest level the side has acted at (lot P12.2).
    pub reached: u8,
    pub request: Option<Request>,
    /// International legitimacy, 0 to 100.
    pub legitimacy: f64,
}

impl Default for SideGeo {
    fn default() -> Self { SideGeo { allowed: LEVEL_MIN, reached: LEVEL_MIN, request: None, legitimacy: LEGITIMACY_START } }
}

/// Settings of the scenario.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GeoConfig {
    /// Political delay of an escalation request (s).
    pub delay_s: f64,
    /// Legitimacy below which a request is refused.
    pub legitimacy_min: f64,
}

impl Default for GeoConfig {
    fn default() -> Self { GeoConfig { delay_s: DELAY_S, legitimacy_min: LEGITIMACY_MIN } }
}

/// One ring of a territory: longitudes and latitudes (rad), with its bounding box.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ring {
    pub points: Vec<[f64; 2]>,
    /// West, south, east, north (rad).
    pub bbox: [f64; 4],
}

impl Ring {
    pub fn new(points: Vec<[f64; 2]>) -> Ring {
        let mut b = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for p in &points { b[0] = b[0].min(p[0]); b[1] = b[1].min(p[1]); b[2] = b[2].max(p[0]); b[3] = b[3].max(p[1]); }
        Ring { points, bbox: b }
    }

    /// Whether a horizontal ray from the point crosses the ring an odd number of times.
    fn odd(&self, lon: f64, lat: f64) -> bool {
        if lat < self.bbox[1] || lat > self.bbox[3] || lon > self.bbox[2] { return false; }
        let pts = &self.points;
        let mut inside = false;
        let mut j = pts.len() - 1;
        for i in 0..pts.len() {
            let ([x1, y1], [x2, y2]) = (pts[i], pts[j]);
            if (y1 > lat) != (y2 > lat) && lon < (x2 - x1) * (lat - y1) / (y2 - y1) + x1 { inside = !inside; }
            j = i;
        }
        inside
    }
}

/// Land of a side: its countries (ISO codes, for the display) and their rings clipped to the
/// theatre. A point is inside when an odd number of rings of one country surround it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Territory {
    pub countries: Vec<String>,
    /// Rings by country (same order as `countries`), then the scenario's polygons (one each).
    pub parts: Vec<Vec<Ring>>,
}

impl Territory {
    pub fn contains(&self, lat: f64, lon: f64) -> bool {
        self.parts.iter().any(|rings| rings.iter().filter(|r| r.odd(lon, lat)).count() % 2 == 1)
    }
}

/// What happened, for the journal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GeoKind {
    /// Escalation asked (level asked).
    Requested,
    /// Escalation granted (new level).
    Granted,
    /// Escalation refused for lack of legitimacy (level asked).
    Refused,
    /// The side went down (new level).
    Deescalated,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GeoEvent { pub tick: Tick, pub side: u8, pub kind: GeoKind, pub level: u8 }

/// Saved geopolitical state.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Resource)]
pub struct Geopolitics {
    pub enabled: bool,
    pub sides: [SideGeo; 2],
    pub config: GeoConfig,
    pub territory: [Territory; 2],
    pub events: Vec<GeoEvent>,
}

impl Geopolitics {
    /// Side whose territory holds the point, if any (rad).
    pub fn owner(&self, lat: f64, lon: f64) -> Option<u8> {
        (0..2u8).find(|s| self.territory[*s as usize].contains(lat, lon))
    }
}

impl Engine {
    pub fn geopolitics(&self) -> &Geopolitics { self.world.resource::<Geopolitics>() }
    pub fn geopolitics_enabled(&self) -> bool { self.geopolitics().enabled }

    /// Turns the module on with its settings, starting levels and territories (scenario loader).
    pub fn set_geopolitics(&mut self, config: GeoConfig, levels: [u8; 2], territory: [Territory; 2]) {
        let mut g = self.world.resource_mut::<Geopolitics>();
        g.enabled = true;
        g.config = config;
        for (sg, l) in g.sides.iter_mut().zip(levels) {
            let l = l.clamp(LEVEL_MIN, LEVEL_MAX);
            *sg = SideGeo { allowed: l, reached: l, ..SideGeo::default() };
        }
        g.territory = territory;
    }

    /// Command `RequestEscalation`: one level up, answered after the political delay; refused
    /// when the module is off, the side is at the top or a request is already waiting.
    pub(crate) fn request_escalation(&mut self, side: u8) -> bool {
        let t = self.tick();
        let mut g = self.world.resource_mut::<Geopolitics>();
        let delay = g.config.delay_s;
        if !g.enabled || side > 1 { return false; }
        let sg = &mut g.sides[side as usize];
        if sg.request.is_some() || sg.allowed >= LEVEL_MAX { return false; }
        let to = sg.allowed + 1;
        let due = Tick(t.0 + (delay.max(0.0) / crate::time::TICK_S).round() as u64);
        sg.request = Some(Request { to, made: t, due });
        g.events.push(GeoEvent { tick: t, side, kind: GeoKind::Requested, level: to });
        true
    }

    /// Command `RequestDeescalation`: a waiting request is withdrawn; with none, one level down,
    /// at once.
    pub(crate) fn request_deescalation(&mut self, side: u8) -> bool {
        let t = self.tick();
        let mut g = self.world.resource_mut::<Geopolitics>();
        if !g.enabled || side > 1 { return false; }
        let sg = &mut g.sides[side as usize];
        if sg.request.take().is_some() { return true; }
        if sg.allowed <= LEVEL_MIN { return false; }
        sg.allowed -= 1;
        let level = sg.allowed;
        g.events.push(GeoEvent { tick: t, side, kind: GeoKind::Deescalated, level });
        true
    }

    /// Answers of the requests that are due, every 10 s.
    pub(crate) fn run_geopolitics(&mut self, t: Tick) {
        if t.0 % 1000 != GEO_PHASE || !self.world.resource::<Geopolitics>().enabled { return; }
        let mut g = self.world.resource_mut::<Geopolitics>();
        let min = g.config.legitimacy_min;
        for side in 0..2u8 {
            let sg = &mut g.sides[side as usize];
            let Some(r) = sg.request.filter(|r| r.due <= t) else { continue };
            sg.request = None;
            let kind = if sg.legitimacy >= min { sg.allowed = sg.allowed.max(r.to); GeoKind::Granted } else { GeoKind::Refused };
            g.events.push(GeoEvent { tick: t, side, kind, level: r.to });
        }
    }
}
