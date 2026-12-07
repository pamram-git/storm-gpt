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
//! - **Caps** (lot P12.2, decisions of P, 29/11/2026): the level an act needs: fire at a munition
//!   0 (always allowed); return fire at a unit that fired on the side in the last 10 min 1; fire
//!   at the adversary's forces outside its territory (sea, air, our soil) 2; inside its territory
//!   3; at a fixed installation there 4; reversible space weapons 2, anti-satellite 4. A strike
//!   on a neutral country is an overstep at every level. Automatic fire stays under the allowed
//!   level; only an explicit order (fire, attack, offensive mission) can overstep. An overstep is
//!   carried out, counted and journaled, and lets the adversary go up to the level reached at
//!   once, without a request (its rules of engagement do not change by themselves). Lot M30a
//!   (point 27.13): laying mines is an act at the mine's place (2 outside the adversary's
//!   territory, 3 inside), as the AI's own mining rules assumed.
//! - **Gauges** (lot P12.3, decisions of P, 29/11/2026): international legitimacy, national
//!   opinion, alliance cohesion, 0 to 100 (60, 60, 70 at the start), back towards their start by
//!   1 point an hour. They move with oversteps, strikes on neutral countries, being the victim of
//!   an overstep, losses, objectives and the decisions of the menu (statement, diplomatic step,
//!   civil measure, each with its reload time). Opinion below 15 ends the scenario (political
//!   defeat); cohesion below 30 puts the allied units (other nations than the side's main one)
//!   weapons hold; legitimacy below the threshold refuses the requests. The political score is
//!   the mean of the three gauges.
//! - **Scenario events**: triggered by a time, a gauge below or above a value, a level reached;
//!   a message, gauge changes, a level imposed, reinforcements (units held until then), a neutral
//!   country joining a side, an end.
//! - The module is optional (Options and scenario section `[geopolitics]`); off, nothing changes
//!   and the fingerprints stay those of before. Saved (format 32); checked every 10 s.

use super::{Engine, Unit, UnitId};
use crate::time::Tick;
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Lowest and highest levels of the ladder.
pub const LEVEL_MIN: u8 = 1;
pub const LEVEL_MAX: u8 = 4;
/// Political delay of an escalation request by default (s).
pub const DELAY_S: f64 = 7200.0;
/// Gauges: legitimacy, opinion, cohesion (indices), their values at the start by default, and
/// the lowest legitimacy that still lets a request through by default (0 to 100).
pub const LEGITIMACY: usize = 0;
pub const OPINION: usize = 1;
pub const COHESION: usize = 2;
pub const GAUGES_START: [f64; 3] = [60.0, 60.0, 70.0];
pub const LEGITIMACY_START: f64 = GAUGES_START[LEGITIMACY];
pub const LEGITIMACY_MIN: f64 = 40.0;
/// Return of the gauges towards their start (points an hour).
pub const RECOVERY_PER_H: f64 = 1.0;
/// Costs and gains (legitimacy, opinion, cohesion), lot P12.3 (decisions of P, 29/11/2026).
pub const OVERSTEP_COST: [f64; 3] = [-10.0, 0.0, -5.0];
pub const NEUTRAL_COST: [f64; 3] = [-15.0, -3.0, -10.0];
pub const VICTIM_GAIN: [f64; 3] = [5.0, 5.0, 5.0];
pub const LOSS_HEAVY: f64 = -2.0;
pub const LOSS_LIGHT: f64 = -0.5;
pub const OBJECTIVE_GAIN: [f64; 3] = [0.0, 5.0, 2.0];
/// Opinion below which the side loses politically; cohesion below which its allies hold fire.
pub const OPINION_DEFEAT: f64 = 15.0;
pub const COHESION_DEFECTION: f64 = 30.0;
/// Decisions of the menu: effect, delay before it (s), reload time (s).
pub const DECISIONS: [([f64; 3], f64, f64); 3] = [
    ([0.0, 5.0, 0.0], 0.0, 6.0 * 3600.0),
    ([5.0, 0.0, 5.0], 4.0 * 3600.0, 12.0 * 3600.0),
    ([3.0, 3.0, 0.0], 0.0, 12.0 * 3600.0),
];

/// Dictionary key of a decision's name: 0 statement, 1 diplomatic step, 2 civil measure.
pub fn decision_key(k: u8) -> &'static str { match k { 0 => "geo.statement", 1 => "geo.diplomacy", _ => "geo.civil" } }
/// Phase of the 10 s check (ticks of 10 ms, modulo 1,000).
pub(crate) const GEO_PHASE: u64 = 650;
/// Phase of the check of the acts, every second (ticks, modulo 100).
pub(crate) const ACTS_PHASE: u64 = 65;
/// Level a strike on a neutral country, or on a unit of the neutral side (point 26.33), "needs":
/// above every level.
pub const NEUTRAL: u8 = 5;
/// How long a unit that fired on a side may be fired back at in self-defence (s).
pub const SELF_DEFENCE_S: f64 = 600.0;
/// Interval between two journal lines on oversteps of a side at the same level (s).
pub const REPORT_S: f64 = 600.0;
/// Grid of the territories: finest cell (rad, 0.01°) and most cells.
const GRID_STEP: f64 = 0.01 * crate::math::DEG;
const GRID_CELLS: f64 = 8.0e6;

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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SideGeo {
    /// Level the side is allowed to act at.
    pub allowed: u8,
    /// Highest level the side has acted at (lot P12.2).
    pub reached: u8,
    pub request: Option<Request>,
    /// Legitimacy, opinion, cohesion (0 to 100), and their values at the start (lot P12.3).
    pub gauges: [f64; 3],
    pub start: [f64; 3],
    /// When each decision of the menu is ready again, and effects still to come (lot P12.3).
    pub ready: [Tick; 3],
    pub coming: Vec<(Tick, [f64; 3])>,
    /// The allies were put weapons hold (cohesion below 30).
    pub defected: bool,
    /// Shots above the allowed level, and on neutral countries (lot P12.2).
    pub oversteps: u32,
    pub neutral_strikes: u32,
    /// Last journal line on an overstep (and its level), to space them out.
    pub reported: Option<(Tick, u8)>,
}

impl SideGeo {
    pub fn legitimacy(&self) -> f64 { self.gauges[LEGITIMACY] }
    /// Adds to the gauges, kept within 0 to 100.
    pub fn add(&mut self, d: [f64; 3]) { for (g, x) in self.gauges.iter_mut().zip(d) { *g = (*g + x).clamp(0.0, 100.0); } }
    /// Political score: mean of the gauges.
    pub fn score(&self) -> f64 { self.gauges.iter().sum::<f64>() / 3.0 }
}

impl Default for SideGeo {
    fn default() -> Self { SideGeo { allowed: LEVEL_MIN, reached: LEVEL_MIN, request: None, gauges: GAUGES_START, start: GAUGES_START, ready: [Tick(0); 3], coming: Vec::new(),
        defected: false, oversteps: 0, neutral_strikes: 0, reported: None } }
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
    /// The side acted above its allowed level (level of the act), lot P12.2.
    Overstep,
    /// The side struck a neutral country (lot P12.2).
    Neutral,
    /// The adversary overstepped: the side may go up to this level at once (lot P12.2).
    Reciprocal,
    /// A decision of the menu taken (`level` = decision 0 statement, 1 diplomatic step, 2 civil
    /// measure), lot P12.3.
    Decision,
    /// Cohesion fell below 30: the allies hold fire.
    Defection,
    /// Opinion fell below 15: political defeat.
    PoliticalDefeat,
    /// A scenario event fired (`level` = its index in `Geopolitics::scenario_events`).
    Scenario,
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
    /// Land of the countries of neither side (lot P12.2).
    pub neutral: Territory,
    /// Box the territories are clipped to: west, south, east, north (rad).
    pub area: [f64; 4],
    pub events: Vec<GeoEvent>,
    /// Units that fired on each side, and when (lot P12.2: self-defence).
    pub aggressors: [BTreeMap<UnitId, Tick>; 2],
    /// Engagement-log and counter-space events already checked.
    pub log_seen: u32,
    pub cs_seen: u32,
    /// Units lost already counted in the gauges, judgements of the objectives seen (lot P12.3).
    pub dead_seen: std::collections::BTreeSet<UnitId>,
    pub objectives_seen: BTreeMap<u32, super::missions::Status>,
    /// Units of each side from other nations than its main one (lot P12.3).
    pub allies: [Vec<UnitId>; 2],
    /// Scenario events, and the units held until an event brings them in.
    pub scenario_events: Vec<ScenarioEvent>,
    pub reserve: Vec<Unit>,
    /// Sides commanded by the AI (lot P12.7): their fire never oversteps, explicit or not.
    pub ai: [bool; 2],
}

/// What triggers a scenario event: every condition given must hold.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Trigger {
    pub at: Option<Tick>,
    /// Side the gauge and level conditions look at.
    pub side: Option<u8>,
    /// Gauge (index), below (true) or above, value.
    pub gauge: Option<(usize, bool, f64)>,
    /// Allowed level at least.
    pub level: Option<u8>,
}

/// How a scenario event ends the scenario: the winner, or a draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventEnd { Winner(u8), Draw }

/// What a scenario event does.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Effect {
    pub message: String,
    /// Side the gauge changes and the level apply to.
    pub side: Option<u8>,
    pub gauges: [f64; 3],
    pub set_level: Option<u8>,
    pub reinforce: Vec<UnitId>,
    /// A neutral country joins a side.
    pub join: Option<(String, u8)>,
    pub end: Option<EventEnd>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ScenarioEvent { pub name: String, pub trigger: Trigger, pub effect: Effect, pub fired: Option<Tick> }

impl Geopolitics {
    /// Side whose territory holds the point, if any (rad).
    pub fn owner(&self, lat: f64, lon: f64) -> Option<u8> {
        (0..2u8).find(|s| self.territory[*s as usize].contains(lat, lon))
    }

    /// Whether `unit` fired on `side` less than `SELF_DEFENCE_S` ago.
    pub fn aggressor(&self, side: u8, unit: UnitId, t: Tick) -> bool {
        self.aggressors.get(side as usize).and_then(|m| m.get(&unit)).is_some_and(|f| (t.0.saturating_sub(f.0)) as f64 * crate::time::TICK_S <= SELF_DEFENCE_S)
    }
}

/// Territories on a grid (not saved: built from the saved territories): 0 sea or outside the
/// box, 1 blue, 2 red, 3 neutral land. One cell is at most 0.01° (about 1 km).
#[derive(Clone, Debug, Default, Resource)]
pub struct GeoGrid(pub Option<Arc<Grid>>);

#[derive(Clone, Debug)]
pub struct Grid { pub area: [f64; 4], pub step: f64, pub w: usize, pub h: usize, pub cells: Vec<u8> }

impl Grid {
    /// Builds the grid by scanlines: on each row, the crossings of the rings of each part fill
    /// the cells between pairs (even-odd).
    pub fn build(g: &Geopolitics) -> Grid {
        let a = g.area;
        let (wd, ht) = ((a[2] - a[0]).max(0.0), (a[3] - a[1]).max(0.0));
        let step = GRID_STEP.max(crate::math::sqrt(wd * ht / GRID_CELLS));
        let (w, h) = (((wd / step).ceil() as usize).max(1), ((ht / step).ceil() as usize).max(1));
        let mut cells = vec![0u8; w * h];
        for (code, terr) in [(3u8, &g.neutral), (1, &g.territory[0]), (2, &g.territory[1])] {
            for part in &terr.parts {
                let (s, n) = part.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(s, n), r| (s.min(r.bbox[1]), n.max(r.bbox[3])));
                if !s.is_finite() { continue; }
                let j0 = (((s - a[1]) / step).floor().max(0.0)) as usize;
                let j1 = ((((n - a[1]) / step).ceil()) as usize).min(h);
                let mut xs: Vec<f64> = Vec::new();
                for j in j0..j1 {
                    let y = a[1] + (j as f64 + 0.5) * step;
                    xs.clear();
                    for r in part {
                        if y < r.bbox[1] || y > r.bbox[3] { continue; }
                        let pts = &r.points;
                        let mut k = pts.len() - 1;
                        for i in 0..pts.len() {
                            let ([x1, y1], [x2, y2]) = (pts[i], pts[k]);
                            if (y1 > y) != (y2 > y) { xs.push(x1 + (y - y1) * (x2 - x1) / (y2 - y1)); }
                            k = i;
                        }
                    }
                    xs.sort_by(f64::total_cmp);
                    for &[x0, x1] in xs.as_chunks::<2>().0 {
                        // Cells whose centre lies in [x0, x1).
                        let i0 = (((x0 - a[0]) / step - 0.5).ceil().max(0.0)) as usize;
                        let i1 = ((((x1 - a[0]) / step - 0.5).ceil()).max(0.0) as usize).min(w);
                        for c in &mut cells[j * w + i0.min(w)..j * w + i1.max(i0.min(w))] { *c = code; }
                    }
                }
            }
        }
        Grid { area: a, step, w, h, cells }
    }

    /// 0 sea or outside, 1 blue, 2 red, 3 neutral land (rad).
    pub fn at(&self, lat: f64, lon: f64) -> u8 {
        let (x, y) = ((lon - self.area[0]) / self.step, (lat - self.area[1]) / self.step);
        if x < 0.0 || y < 0.0 { return 0; }
        let (i, j) = (x as usize, y as usize);
        if i >= self.w || j >= self.h { 0 } else { self.cells[j * self.w + i] }
    }
}

/// Whether a mission makes its units' fire an explicit order (lot P12.2): sweep, strike,
/// suppression of air defences, ground attack.
pub fn offensive(k: &super::missions::MissionKind) -> bool {
    use super::missions::MissionKind as M;
    matches!(k, M::Sweep { .. } | M::Strike { .. } | M::Sead { .. } | M::GroundAttack { .. })
}

/// Whether a unit is a fixed installation (lot P12.2): an out-of-action rule other than a soft
/// ground system or a flight deck.
pub fn installation(st: &super::damage::Structures, unit: UnitId) -> bool {
    st.rules.get(&unit).is_some_and(|r| !matches!(r.function, super::damage::Function::GroundSystem | super::damage::Function::Deck))
}

/// A shot: side, shooter, target unit, position (rad), side of the target.
type Act = (u8, UnitId, Option<UnitId>, f64, f64, Option<u8>);
/// An act checked: side, level needed, (shooter, side fired on).
type Need = (u8, u8, Option<(UnitId, u8)>);

/// What the caps of lot P12.2 need from the world, for the engagement systems.
pub(crate) struct Caps<'a> {
    pub g: &'a Geopolitics,
    pub grid: Option<&'a Grid>,
    pub plans: &'a super::missions::Plans,
    pub st: &'a super::damage::Structures,
}

impl Caps<'_> {
    /// Level an act of `side` at a target (unit if known, position in rad) needs.
    pub fn need(&self, side: u8, target: Option<UnitId>, lat: f64, lon: f64, t: Tick) -> u8 {
        let zone = self.grid.map_or(0, |gr| gr.at(lat, lon));
        if zone == 3 { return NEUTRAL; }
        if target.is_some_and(|u| self.g.aggressor(side, u, t)) { return 1; }
        let adverse = zone != 0 && zone != side + 1;
        if !adverse { return 2; }
        let fixed = match target {
            Some(u) => installation(self.st, u),
            None => false,
        };
        if fixed { 4 } else { 3 }
    }

    /// Whether the shooter's fire is an explicit order of the player: offensive mission (attack
    /// orders are handled by the engagement systems). Never for a side of the AI (lot P12.7).
    pub fn explicit(&self, shooter: &Unit) -> bool {
        !self.ai_side(shooter.side) && self.plans.assigned.get(&shooter.id).and_then(|m| self.plans.missions.get(m)).is_some_and(|m| offensive(&m.kind))
    }

    /// Whether `side` is commanded by the AI, with the module on (lot P12.7).
    pub fn ai_side(&self, side: u8) -> bool { self.g.enabled && self.g.ai.get(side as usize).copied().unwrap_or(false) }

    /// Whether automatic fire of `shooter` at `target` stays under its side's allowed level
    /// (always true with the module off, or for an explicit order).
    pub fn auto_ok(&self, shooter: &Unit, target: Option<&Unit>, lat: f64, lon: f64, t: Tick) -> bool {
        if !self.g.enabled || shooter.side > 1 || self.explicit(shooter) { return true; }
        let (tid, la, lo) = target.map_or((None, lat, lon), |u| (Some(u.id), u.lat, u.lon));
        self.need(shooter.side, tid, la, lo, t) <= self.g.sides[shooter.side as usize].allowed
    }
}

/// Checks one act of `side` needing `need` against its allowed level (lots P12.2-P12.3).
fn apply_act(g: &mut Geopolitics, side: u8, need: u8, t: Tick) {
    if side > 1 { return; }
    let s = side as usize;
    let report = |sg: &SideGeo, level: u8| sg.reported.is_none_or(|(rt, rl)| level > rl || (t.0.saturating_sub(rt.0)) as f64 * crate::time::TICK_S >= REPORT_S);
    if need == NEUTRAL {
        g.sides[s].neutral_strikes += 1;
        if report(&g.sides[s], NEUTRAL) {
            g.sides[s].reported = Some((t, NEUTRAL));
            let level = g.sides[s].allowed;
            g.events.push(GeoEvent { tick: t, side, kind: GeoKind::Neutral, level });
            // Lot P12.3: the cost of a strike on a neutral country.
            g.sides[s].add(NEUTRAL_COST);
        }
        return;
    }
    if need > g.sides[s].allowed {
        g.sides[s].oversteps += 1;
        if report(&g.sides[s], need) {
            g.sides[s].reported = Some((t, need));
            g.events.push(GeoEvent { tick: t, side, kind: GeoKind::Overstep, level: need });
            // Lot P12.3: the cost by level overstepped; the victim gains sympathy.
            let k = f64::from(need - g.sides[s].allowed);
            g.sides[s].add(OVERSTEP_COST.map(|x| x * k));
            g.sides[1 - s].add(VICTIM_GAIN);
        }
        // The adversary may go up to the level reached, at once.
        let o = 1 - s;
        if g.sides[o].allowed < need {
            g.sides[o].allowed = need;
            if g.sides[o].request.is_some_and(|r| r.to <= need) { g.sides[o].request = None; }
            g.events.push(GeoEvent { tick: t, side: o as u8, kind: GeoKind::Reciprocal, level: need });
        }
    }
    g.sides[s].reached = g.sides[s].reached.max(need);
}

impl Engine {
    pub fn geopolitics(&self) -> &Geopolitics { self.world.resource::<Geopolitics>() }
    pub fn geopolitics_enabled(&self) -> bool { self.geopolitics().enabled }

    /// Turns the module on with its settings, starting levels, territories (blue, red, neutral)
    /// and the box they are clipped to (rad), scenario loader.
    pub fn set_geopolitics(&mut self, config: GeoConfig, levels: [u8; 2], territory: [Territory; 2], neutral: Territory, area: [f64; 4]) {
        let mut g = self.world.resource_mut::<Geopolitics>();
        g.enabled = true;
        g.config = config;
        g.neutral = neutral;
        g.area = area;
        for (sg, l) in g.sides.iter_mut().zip(levels) {
            let l = l.clamp(LEVEL_MIN, LEVEL_MAX);
            *sg = SideGeo { allowed: l, reached: l, ..SideGeo::default() };
        }
        // Units already lost do not count (lot P12.3).
        let dead: Vec<UnitId> = self.units().iter().filter(|u| !u.alive).map(|u| u.id).collect();
        let mut g = self.world.resource_mut::<Geopolitics>();
        g.dead_seen = dead.into_iter().collect();
        g.territory = territory;
        self.build_geo_grid();
    }

    /// Builds the territory grid from the saved territories (load and restore).
    pub(crate) fn build_geo_grid(&mut self) {
        let g = self.world.resource::<Geopolitics>();
        let grid = g.enabled.then(|| Arc::new(Grid::build(g)));
        self.world.insert_resource(GeoGrid(grid));
    }

    /// Zone of a point on the territory grid: 0 sea or outside, 1 blue, 2 red, 3 neutral land.
    pub fn geo_zone(&self, lat: f64, lon: f64) -> u8 { self.world.resource::<GeoGrid>().0.as_ref().map_or(0, |g| g.at(lat, lon)) }

    /// Level an act of `side` at the target would need (lot P12.2), for the interface and the AI.
    pub fn geo_need(&self, side: u8, target: Option<UnitId>, lat: f64, lon: f64) -> u8 {
        let grid = self.world.resource::<GeoGrid>().0.clone();
        let caps = Caps { g: self.geopolitics(), grid: grid.as_deref(), plans: self.world.resource::<super::missions::Plans>(), st: self.world.resource::<super::damage::Structures>() };
        caps.need(side, target, lat, lon, self.tick())
    }

    /// Acts of the last second (lot P12.2): shots and counter-space events, checked against the
    /// allowed levels; oversteps counted and journaled, the adversary allowed up at once.
    pub(crate) fn run_geo_acts(&mut self, t: Tick) {
        use super::weapons::{Aim, EngageLog, Event};
        if t.0 % 100 != ACTS_PHASE || !self.world.resource::<Geopolitics>().enabled { return; }
        // Shots: (side, shooter, target unit, lat, lon), in log order.
        let mut acts: Vec<Act> = Vec::new();
        let (from, to) = {
            let n = self.world.resource::<EngageLog>().0.len() as u32;
            (self.world.resource::<Geopolitics>().log_seen.min(n), n)
        };
        for i in from..to {
            let ev = self.world.resource::<EngageLog>().0[i as usize];
            let (shooter, target, point) = match ev {
                Event::Launch { shooter, aim, munition: launched, .. } => match aim {
                    Aim::Munition(_) => continue,
                    Aim::Contact(c) => {
                        // The unit behind the contact and its place as the launch saw them, logged
                        // right after it: the fusion may have given the contact another source since.
                        let log = &self.world.resource::<EngageLog>().0;
                        if let Some(&Event::Aimed { munition: m, target, lat, lon, .. }) = log.get(i as usize + 1)
                            && m == launched {
                            let Some(s) = self.unit(shooter) else { continue };
                            if s.side > 1 { continue; }
                            let tside = self.unit(target).map(|u| u.side);
                            if tside == Some(s.side) { continue; }
                            acts.push((s.side, shooter, Some(target), lat, lon, tside));
                            continue;
                        }
                        let Some(side) = self.unit(shooter).map(|u| u.side) else { continue };
                        let tr = self.world.resource::<super::sense::Pictures>().0.get(&side).and_then(|p| p.tracks.get(&c)).map(|tr| (tr.src, tr.lat, tr.lon));
                        let Some((src, la, lo)) = tr else { continue };
                        (shooter, Some(src), (la, lo))
                    }
                    Aim::Unit(u) => (shooter, Some(u), (0.0, 0.0)),
                    Aim::Point { lat, lon, .. } | Aim::Area { lat, lon, .. } => (shooter, None, (lat, lon)),
                },
                Event::DirectShot { shooter, target, .. } => (shooter, Some(target), (0.0, 0.0)),
                // Lot M30a (point 27.13): laying a mine is an act at the mine's place, counted once
                // per layer and per second (a field is laid mine by mine).
                Event::MineLaid { unit, mine, .. } => {
                    let Some(m) = self.world.resource::<super::navalops::NavalOps>().mines.get(&mine).map(|m| (m.lat, m.lon)) else { continue };
                    if acts.iter().any(|a| a.1 == unit && a.2.is_none()) { continue; }
                    (unit, None, m)
                }
                _ => continue,
            };
            let Some(s) = self.unit(shooter) else { continue };
            if s.side > 1 { continue; }
            // The target as it truly is, when known.
            let tu = target.and_then(|id| self.unit(id));
            let (la, lo) = tu.map_or(point, |u| (u.lat, u.lon));
            if tu.is_some_and(|u| u.side == s.side) { continue; }
            acts.push((s.side, shooter, target, la, lo, tu.map(|u| u.side)));
        }
        // Counter-space: anti-satellite shots need 4, dazzling and jamming 2.
        let cs_acts: Vec<(u8, u8)> = {
            use super::counterspace::{CounterSpace, CsKind};
            let cs = self.world.resource::<CounterSpace>();
            let seen = self.world.resource::<Geopolitics>().cs_seen.min(cs.events.len() as u32);
            cs.events[seen as usize..].iter().filter_map(|ev| match ev.kind {
                CsKind::Fired => Some((ev.side, 4)),
                CsKind::Dazzled | CsKind::Jammed => Some((ev.side, 2)),
                _ => None,
            }).collect()
        };
        let n_cs = self.world.resource::<super::counterspace::CounterSpace>().events.len() as u32;
        let grid = self.world.resource::<GeoGrid>().0.clone();
        let needs: Vec<Need> = {
            let plans = self.world.resource::<super::missions::Plans>();
            let st = self.world.resource::<super::damage::Structures>();
            let mut g = self.world.resource::<Geopolitics>().clone();
            let mut out = Vec::new();
            for (side, shooter, target, la, lo, tside) in acts {
                let caps = Caps { g: &g, grid: grid.as_deref(), plans, st };
                // Point 26.33: fire at a neutral unit counts as a strike on a neutral country.
                let need = if tside.is_some_and(super::is_neutral) { NEUTRAL } else { caps.need(side, target, la, lo, t) };
                // The shooter becomes an aggressor of the side it fired on.
                if let Some(ts) = tside.filter(|x| *x < 2) { g.aggressors[ts as usize].insert(shooter, t); }
                out.push((side, need, tside.map(|ts| (shooter, ts))));
            }
            out.extend(cs_acts.into_iter().map(|(s, n)| (s, n, None)));
            out
        };
        let mut g = self.world.resource_mut::<Geopolitics>();
        g.log_seen = to;
        g.cs_seen = n_cs;
        for (side, need, aggr) in needs {
            if let Some((shooter, ts)) = aggr && ts < 2 { g.aggressors[ts as usize].insert(shooter, t); }
            apply_act(&mut g, side, need, t);
        }
        // Old aggressors are forgotten.
        let keep = |f: &Tick| (t.0.saturating_sub(f.0)) as f64 * crate::time::TICK_S <= SELF_DEFENCE_S;
        for m in &mut g.aggressors { m.retain(|_, f| keep(f)); }
    }

    /// An act of `side` needing `level` (lot P12.4: a cyber operation that succeeds), checked
    /// as fire is; nothing with the module off.
    pub(crate) fn geo_act(&mut self, side: u8, level: u8, _victim: Option<u8>, t: Tick) {
        if !self.world.resource::<Geopolitics>().enabled { return; }
        let mut g = self.world.resource_mut::<Geopolitics>();
        apply_act(&mut g, side, level, t);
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

    /// Starting gauges of a side (scenario loader).
    pub fn set_geo_gauges(&mut self, side: u8, gauges: [f64; 3]) {
        let mut g = self.world.resource_mut::<Geopolitics>();
        if let Some(sg) = g.sides.get_mut(side as usize) { let v = gauges.map(|x| x.clamp(0.0, 100.0)); sg.gauges = v; sg.start = v; }
    }

    /// Sides commanded by the AI (scenario loader, lot P12.7).
    pub fn set_geo_ai(&mut self, ai: [bool; 2]) { self.world.resource_mut::<Geopolitics>().ai = ai; }

    /// Units of a side from other nations than its main one (scenario loader).
    pub fn set_geo_allies(&mut self, side: u8, units: Vec<UnitId>) {
        if let Some(a) = self.world.resource_mut::<Geopolitics>().allies.get_mut(side as usize) { *a = units; }
    }

    /// A scenario event (scenario loader).
    pub fn add_geo_event(&mut self, ev: ScenarioEvent) { self.world.resource_mut::<Geopolitics>().scenario_events.push(ev); }

    /// Holds a unit out of the world until a scenario event brings it in (scenario loader, after
    /// its setup): it neither moves, nor sees, nor is seen.
    pub fn hold_in_reserve(&mut self, id: UnitId) -> Result<(), String> {
        let Some(u) = self.unit(id) else { return Err(format!("unit {} unknown", id.0)) };
        let e = self.index.remove(&id).expect("indexed");
        self.world.despawn(e);
        self.world.resource_mut::<Geopolitics>().reserve.push(u);
        Ok(())
    }

    /// Political score (mean of the gauges) of blue and red; none with the module off.
    pub fn political_scores(&self) -> Option<[f64; 2]> {
        let g = self.geopolitics();
        g.enabled.then(|| [g.sides[0].score(), g.sides[1].score()])
    }

    /// Command `GeoDecision`: a decision of the menu, when it is ready (lot P12.3).
    pub(crate) fn geo_decision(&mut self, side: u8, kind: u8) -> bool {
        let t = self.tick();
        let mut g = self.world.resource_mut::<Geopolitics>();
        if !g.enabled || side > 1 || kind > 2 { return false; }
        let (effect, delay, reload) = DECISIONS[kind as usize];
        let sg = &mut g.sides[side as usize];
        if sg.ready[kind as usize] > t { return false; }
        sg.ready[kind as usize] = Tick(t.0 + (reload / crate::time::TICK_S).round() as u64);
        if delay > 0.0 { sg.coming.push((Tick(t.0 + (delay / crate::time::TICK_S).round() as u64), effect)); } else { sg.add(effect); }
        g.events.push(GeoEvent { tick: t, side, kind: GeoKind::Decision, level: kind });
        true
    }

    /// Gauges every 10 s (lot P12.3): effects coming due, return towards the start, losses,
    /// objectives; then the thresholds (political defeat, defection) and the scenario events.
    fn run_gauges(&mut self, t: Tick) {
        use super::missions::Status;
        // Losses of the last 10 s and judgements of the objectives (read before writing).
        let dead: Vec<(UnitId, u8, bool)> = {
            let g = self.world.resource::<Geopolitics>();
            self.units().iter().filter(|u| !u.alive && u.side < 2 && !g.dead_seen.contains(&u.id))
                .map(|u| (u.id, u.side, super::sense::domain_of(u) & (super::sense::AIR | super::sense::SURFACE | super::sense::SUBSURFACE) != 0)).collect()
        };
        let verdicts: Vec<(u32, u8, Status)> = self.objectives().iter().map(|o| (o.id, o.side, self.objective_verdict(o, false))).collect();
        let step = RECOVERY_PER_H * 10.0 / 3600.0;
        let mut g = self.world.resource_mut::<Geopolitics>();
        for sg in &mut g.sides {
            let due: Vec<[f64; 3]> = sg.coming.iter().filter(|(at, _)| *at <= t).map(|(_, d)| *d).collect();
            sg.coming.retain(|(at, _)| *at > t);
            for d in due { sg.add(d); }
            for (v, s) in sg.gauges.iter_mut().zip(sg.start) { *v = if *v < s { (*v + step).min(s) } else { (*v - step).max(s) }; }
        }
        for (id, side, heavy) in dead {
            g.dead_seen.insert(id);
            let d = if heavy { LOSS_HEAVY } else { LOSS_LIGHT };
            g.sides[side as usize].add([0.0, d, 0.0]);
        }
        for (id, side, v) in verdicts {
            if v == Status::Pending || side > 1 || g.objectives_seen.get(&id) == Some(&v) { continue; }
            g.objectives_seen.insert(id, v);
            let sign = if v == Status::Achieved { 1.0 } else { -1.0 };
            g.sides[side as usize].add(OBJECTIVE_GAIN.map(|x| x * sign));
        }
    }

    /// Thresholds of the gauges (lot P12.3).
    fn run_thresholds(&mut self, t: Tick) {
        for side in 0..2u8 {
            let (opinion, cohesion, defected) = { let sg = &self.geopolitics().sides[side as usize]; (sg.gauges[OPINION], sg.gauges[COHESION], sg.defected) };
            if opinion < OPINION_DEFEAT && self.ended().is_none() {
                self.world.resource_mut::<Geopolitics>().events.push(GeoEvent { tick: t, side, kind: GeoKind::PoliticalDefeat, level: 0 });
                self.force_end(t, super::ends::EndReason::Political { side });
            }
            if cohesion < COHESION_DEFECTION && !defected {
                let allies = {
                    let mut g = self.world.resource_mut::<Geopolitics>();
                    g.sides[side as usize].defected = true;
                    g.events.push(GeoEvent { tick: t, side, kind: GeoKind::Defection, level: 0 });
                    g.allies[side as usize].clone()
                };
                let mut roe = self.world.resource_mut::<super::weapons::Roe>();
                for id in allies { roe.units.insert(id, super::weapons::RoeLevel::Hold); }
            }
        }
    }

    /// Scenario events whose conditions hold (lot P12.3), each once.
    fn run_scenario_events(&mut self, t: Tick) {
        let due: Vec<usize> = {
            let g = self.geopolitics();
            g.scenario_events.iter().enumerate().filter(|(_, ev)| ev.fired.is_none() && {
                let tr = &ev.trigger;
                let sg = tr.side.and_then(|s| g.sides.get(s as usize));
                tr.at.is_none_or(|at| t >= at)
                    && tr.gauge.is_none_or(|(k, below, v)| sg.is_some_and(|sg| if below { sg.gauges[k] < v } else { sg.gauges[k] > v }))
                    && tr.level.is_none_or(|l| sg.is_some_and(|sg| sg.allowed >= l))
            }).map(|(i, _)| i).collect()
        };
        for i in due {
            let eff = {
                let mut g = self.world.resource_mut::<Geopolitics>();
                g.scenario_events[i].fired = Some(t);
                let side = g.scenario_events[i].effect.side.unwrap_or(0);
                g.events.push(GeoEvent { tick: t, side, kind: GeoKind::Scenario, level: i.min(255) as u8 });
                let eff = g.scenario_events[i].effect.clone();
                if let Some(s) = eff.side.filter(|s| *s < 2) {
                    let sg = &mut g.sides[s as usize];
                    sg.add(eff.gauges);
                    if let Some(l) = eff.set_level { sg.allowed = l.clamp(LEVEL_MIN, LEVEL_MAX); sg.request = None; }
                }
                eff
            };
            // Reinforcements come into the world where the scenario placed them.
            for id in &eff.reinforce {
                let u = {
                    let mut g = self.world.resource_mut::<Geopolitics>();
                    let k = g.reserve.iter().position(|u| u.id == *id);
                    k.map(|k| g.reserve.remove(k))
                };
                if let Some(u) = u { self.insert(u); }
            }
            // A neutral country joins a side: its land moves over.
            if let Some((c, s)) = &eff.join {
                let moved = {
                    let mut g = self.world.resource_mut::<Geopolitics>();
                    match g.neutral.countries.iter().position(|x| x == c) {
                        Some(k) if *s < 2 => {
                            let part = g.neutral.parts.remove(k);
                            g.neutral.countries.remove(k);
                            let terr = &mut g.territory[*s as usize];
                            terr.countries.push(c.clone());
                            terr.parts.push(part);
                            true
                        }
                        _ => false,
                    }
                };
                if moved { self.build_geo_grid(); }
            }
            if let Some(end) = eff.end && self.ended().is_none() {
                let winner = match end { EventEnd::Winner(s) => Some(s), EventEnd::Draw => None };
                self.force_end(t, super::ends::EndReason::Event { winner });
            }
        }
    }

    /// Answers of the requests that are due, every 10 s; then the gauges (lot P12.3).
    pub(crate) fn run_geopolitics(&mut self, t: Tick) {
        if t.0 % 1000 != GEO_PHASE || !self.world.resource::<Geopolitics>().enabled { return; }
        self.run_requests(t);
        self.run_gauges(t);
        self.run_thresholds(t);
        self.run_scenario_events(t);
    }

    fn run_requests(&mut self, t: Tick) {
        let mut g = self.world.resource_mut::<Geopolitics>();
        let min = g.config.legitimacy_min;
        for side in 0..2u8 {
            let sg = &mut g.sides[side as usize];
            let Some(r) = sg.request.filter(|r| r.due <= t) else { continue };
            sg.request = None;
            let kind = if sg.legitimacy() >= min { sg.allowed = sg.allowed.max(r.to); GeoKind::Granted } else { GeoKind::Refused };
            g.events.push(GeoEvent { tick: t, side, kind, level: r.to });
        }
    }
}
