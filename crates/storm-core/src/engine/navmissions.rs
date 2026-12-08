//! Naval missions of requirement F-30 (lot V0d): mine laying, mine clearance and convoy, as
//! missions that the player, the scenario or the AI give to a group (`missions::MissionKind`),
//! run once a second by `Engine::naval_step` with the mechanisms of lots M11 and M12
//! (`navalops`): laying orders, mine-hunting sonars, sweeps, neutralisation.
//!
//! **Mine laying** (`MineLay`): each layer of the mission (ship, submarine or aircraft carrying
//! mines) is given a laying order in the zone for its share of the field (the mines not yet laid
//! nor being laid by the others, at most its stock), with the mission's spacing between two
//! mines (`NavMissions::layers`, read by `navalops::naval_ops` in place of `MINE_SPACING`). The
//! mines laid are counted for the mission. Done when the field is laid; failed when every layer
//! has finished (stock spent, floor that does not suit the mine) short of it. A layer that has
//! finished stops (an aircraft goes home).
//!
//! **Mine clearance** (`MineClear`): the zone (circle, or polygon: a channel is drawn as a long
//! polygon) is cut into parallel lanes along its longest axis (north–south for a circle), spaced
//! `HUNT_LANE` when hunting (within the reach of the mine-hunting sonar on both sides) and
//! `SWEEP_LANE` when sweeping (the width of the sweeps). Each ship of the mission takes the next
//! free lane, joins its nearer end, then runs it at `HUNT_RUN` (under the hunting speed of the
//! engine: mines found, then neutralised) or `SWEEP_RUN` (sweeps streamed). A minehunter
//! neutralising a mine stops until it is done, then takes its lane up again. Once every lane has
//! been given out, the minehunters go to the mines of other sides known in the zone (to
//! `NEUTRALISE_AT`) until none is left. Done when every lane is searched and no known mine is
//! left in the zone (or no minehunter is left to neutralise them); failed when every unit of the
//! mission has finished short of it.
//!
//! **Convoy** (`Convoy`): the ships of the mission are the convoy proper, except its escorts:
//! those the scenario names (`NavMissions::escorts`), or else the armed ships (weapons against
//! surface or submarine targets) carrying no cargo for the others; a convoy of armed ships only
//! has no escort. The convoy ships keep a formation of `CONVOY_ABREAST` columns `CONVOY_SLOT`
//! apart: they gather on their places at `from` (`CONVOY_GATHER`), then sail from point to point
//! of the itinerary (`from`, the points of the mission's itinerary if any, `to`) at one speed, the
//! mission's or the slowest ship's if lower. The escorts keep stations evenly spread on a ring of
//! `SCREEN_RADIUS` (plus the convoy's own size) around its centre, the first one ahead. Done when
//! every convoy ship left has reached its place at `to`; failed once more than `loss_pct` % of the
//! convoy ships are lost.
//!
//! Simulation hypotheses (H), to be validated by P: every constant below.

use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use super::missions::{Leg, MissionEventKind, MissionKind, MissionRec, MissionState, Zone};
use super::navalops::{HUNT_RANGE, HUNT_SPEED, SWEEP_HALF_WIDTH, SWEEP_SPEED_MAX};
use super::{Command, Engine, Motion, Task, Tick, Unit, UnitId};
use crate::math::{self, PI};

/// Spacing of the hunting lanes (m): within the sonar's reach on both sides, with overlap.
pub const HUNT_LANE: f64 = 0.8 * 2.0 * HUNT_RANGE;
/// Spacing of the sweeping lanes (m): the width of the sweeps, with overlap.
pub const SWEEP_LANE: f64 = 0.9 * 2.0 * SWEEP_HALF_WIDTH;
/// Speed along a hunting lane (m/s), under the engine's hunting speed.
pub const HUNT_RUN: f64 = 0.9 * HUNT_SPEED;
/// Speed along a sweeping lane (m/s), between the hunting and the top sweeping speeds.
pub const SWEEP_RUN: f64 = 0.5 * (HUNT_SPEED + SWEEP_SPEED_MAX);
/// End of a lane reached within this distance (m).
pub const LANE_END: f64 = 300.0;
/// A minehunter stops this close to a known mine (m), within the engine's neutralising reach.
pub const NEUTRALISE_AT: f64 = 400.0;
/// Step of the search for the ends of a lane across a polygon (m).
const LANE_STEP: f64 = 100.0;
/// Mines laid at most this far apart and at least this close (m).
pub const SPACING_MIN: f64 = 50.0;
pub const SPACING_MAX: f64 = 2_000.0;
/// Convoy: places of the formation (m apart), ships abreast, gathering and arrival distances (m).
pub const CONVOY_SLOT: f64 = 1_000.0;
pub const CONVOY_ABREAST: usize = 3;
pub const CONVOY_GATHER: f64 = 1_500.0;
pub const CONVOY_ARRIVED: f64 = 1_500.0;
/// Convoy: radius of the escorts' ring around the convoy's centre, beyond its own size (m).
pub const SCREEN_RADIUS: f64 = 4_000.0;
/// Convoy: an order is given again only when its point moved farther than this (m).
const REORDER: f64 = 250.0;

/// Roles of a convoy's units, in `Leg::rounds` (the convoy uses no rounds).
const ROLE_SHIP: u32 = 0;
const ROLE_ESCORT: u32 = 1;
const ROLE_NONE: u32 = u32::MAX;

/// State of the naval missions (saved, format 54; recorded in the state fingerprint only when
/// not empty, so that scenarios without these missions keep theirs).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NavMissions {
    /// Mines laid so far by each minelaying mission.
    pub laid: BTreeMap<u32, u32>,
    /// Layers laying for a mission: (mission, spacing in m).
    pub layers: BTreeMap<UnitId, (u32, f64)>,
    /// Lanes of each mine clearance: (next lane to give out, lanes searched).
    pub lanes: BTreeMap<u32, (u32, u32)>,
    /// Escorts named for a convoy (by the scenario or the player); none: chosen by their weapons.
    pub escorts: BTreeMap<u32, BTreeSet<UnitId>>,
    /// Ships of each convoy proper (escorts left out), lost ones included, in id order.
    pub ships: BTreeMap<u32, BTreeSet<UnitId>>,
}

impl NavMissions {
    pub fn is_empty(&self) -> bool { self.laid.is_empty() && self.layers.is_empty() && self.lanes.is_empty() && self.escorts.is_empty() && self.ships.is_empty() }
}

/// Progress of a naval mission, for the interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct NavProgress {
    /// Mine laying: mines laid, of the field's.
    pub laid: u32,
    pub count: u32,
    /// Mine clearance: lanes searched, of the zone's.
    pub lanes: u32,
    pub total: u32,
    /// Convoy: ships of the convoy proper, and lost.
    pub ships: u32,
    pub lost: u32,
}

/// Ends of a lane to search (radians).
pub type Lane = ((f64, f64), (f64, f64));

/// Lanes of a zone to search, spaced `spacing` (m): bearing of the lanes and the ends of each one
/// (None: the lane does not cross the zone). Pure function of the zone and its polygon.
pub fn lanes(zone: &Zone, poly: Option<&Vec<(f64, f64)>>, spacing: f64) -> (f64, Vec<Option<Lane>>) {
    // Along the polygon's longest axis (the two points farthest apart), north–south for a circle.
    let brg = poly.and_then(|p| {
        let mut best: Option<(f64, f64)> = None;
        for i in 0..p.len() { for j in i + 1..p.len() {
            let (d, b) = super::motion::distance_bearing(p[i].0, p[i].1, p[j].0, p[j].1);
            if best.is_none_or(|x| d > x.0) { best = Some((d, b)); }
        } }
        best.map(|x| x.1)
    }).unwrap_or(0.0);
    let r = zone.radius.max(spacing);
    let n = (2.0 * r / spacing).ceil().clamp(1.0, 2_000.0) as usize;
    let inside = |la: f64, lo: f64| zone.contains(la, lo) && poly.is_none_or(|p| super::shapes::in_polygon(p, la, lo));
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let off = -r + (k as f64 + 0.5) * spacing;
        let (cl, co) = if off >= 0.0 { super::motion::move_by(zone.lat, zone.lon, brg + 0.5 * PI, off) } else { super::motion::move_by(zone.lat, zone.lon, brg - 0.5 * PI, -off) };
        let at = |s: f64| if s >= 0.0 { super::motion::move_by(cl, co, brg, s) } else { super::motion::move_by(cl, co, brg + PI, -s) };
        let lane = if poly.is_none() {
            let half = math::sqrt((zone.radius * zone.radius - off * off).max(0.0));
            (half >= 0.5 * LANE_STEP).then(|| (at(-half), at(half)))
        } else {
            let steps = (r / LANE_STEP).ceil() as i64;
            let pts: Vec<f64> = (-steps..=steps).map(|i| i as f64 * LANE_STEP).filter(|s| { let (la, lo) = at(*s); inside(la, lo) }).collect();
            match (pts.first(), pts.last()) { (Some(a), Some(b)) if b - a >= LANE_STEP => Some((at(*a), at(*b))), _ => None }
        };
        out.push(lane);
    }
    (brg, out)
}

/// Place of convoy ship `rank` (in id order among its ships) at point `p`, the convoy heading
/// `brg`: rows of `CONVOY_ABREAST` ships, `CONVOY_SLOT` apart, the first row on the point.
pub fn convoy_slot(p: (f64, f64), brg: f64, rank: usize, ships: usize) -> (f64, f64) {
    let cols = ships.clamp(1, CONVOY_ABREAST);
    let (row, col) = (rank / CONVOY_ABREAST, rank % CONVOY_ABREAST);
    let across = (col as f64 - 0.5 * (cols as f64 - 1.0)) * CONVOY_SLOT;
    let (la, lo) = if row > 0 { super::motion::move_by(p.0, p.1, brg + PI, row as f64 * CONVOY_SLOT) } else { p };
    if across.abs() < 1e-9 { (la, lo) } else if across > 0.0 { super::motion::move_by(la, lo, brg + 0.5 * PI, across) } else { super::motion::move_by(la, lo, brg - 0.5 * PI, -across) }
}

impl Engine {
    /// State of the naval missions (requirement F-30).
    pub fn nav_missions(&self) -> &NavMissions { self.world.resource::<NavMissions>() }

    /// Escorts of a convoy named by the scenario or the player (others of its units are its ships).
    pub fn set_convoy_escorts(&mut self, mission: u32, escorts: Vec<UnitId>) -> Result<(), String> {
        let m = self.missions().get(&mission).ok_or_else(|| format!("no mission {mission}"))?;
        if !matches!(m.kind, MissionKind::Convoy { .. }) { return Err(format!("mission {} is not a convoy", m.name)); }
        let set: BTreeSet<UnitId> = escorts.into_iter().collect();
        let mut nm = self.world.resource_mut::<NavMissions>();
        if set.is_empty() { nm.escorts.remove(&mission); } else { nm.escorts.insert(mission, set); }
        Ok(())
    }

    /// Itinerary of a convoy: `from`, the points of its polyline (scenario), `to`.
    pub fn convoy_route(&self, id: u32) -> Vec<(f64, f64)> {
        let Some(MissionKind::Convoy { from, to, .. }) = self.missions().get(&id).map(|m| m.kind) else { return Vec::new() };
        let mut pts = vec![from];
        if let Some(p) = self.world.resource::<super::shapes::Shapes>().missions.get(&id) { pts.extend(p.iter().copied()); }
        pts.push(to);
        pts
    }

    /// Progress of a naval mission (zeros for the others).
    pub fn nav_progress(&self, id: u32) -> NavProgress {
        let Some(m) = self.missions().get(&id) else { return NavProgress::default() };
        let nm = self.world.resource::<NavMissions>();
        match m.kind {
            MissionKind::MineLay { count, .. } => NavProgress { laid: nm.laid.get(&id).copied().unwrap_or(0), count, ..Default::default() },
            MissionKind::MineClear { zone, sweep } => {
                let poly = self.world.resource::<super::shapes::Shapes>().missions.get(&id);
                let total = lanes(&zone, poly, if sweep { SWEEP_LANE } else { HUNT_LANE }).1.len() as u32;
                NavProgress { lanes: nm.lanes.get(&id).map_or(0, |l| l.1).min(total), total, ..Default::default() }
            }
            MissionKind::Convoy { .. } => {
                let ships = nm.ships.get(&id);
                let lost = ships.map_or(0, |s| s.iter().filter(|u| self.unit(**u).is_none_or(|x| !x.alive)).count()) as u32;
                NavProgress { ships: ships.map_or(0, |s| s.len() as u32), lost, ..Default::default() }
            }
            _ => NavProgress::default(),
        }
    }

    /// A Goto order, unless the unit already goes there at that speed.
    fn nav_goto(&mut self, t: Tick, u: &Unit, lat: f64, lon: f64, speed: f64) {
        let speed = speed.min(u.max_speed).max(0.5);
        let same = matches!(u.task, Task::Goto { lat: a, lon: b, speed: v } if super::motion::distance(a, b, lat, lon) < REORDER && (v - speed).abs() < 0.05);
        if !same { self.exec(t, Command::Goto { unit: u.id, lat, lon, speed }); }
    }

    /// A Stop order, unless the unit already stopped.
    fn nav_stop(&mut self, t: Tick, u: &Unit) {
        if u.task != Task::Idle || u.spd > 0.1 { self.exec(t, Command::Stop { unit: u.id }); }
    }

    /// One second of a naval mission (requirement F-30): steers its units and judges it. Returns
    /// the end reached, with its journal event (the loss of every unit is judged by the caller).
    pub(crate) fn naval_step(&mut self, m: &MissionRec, legs: &mut BTreeMap<UnitId, Leg>, t: Tick) -> Option<(MissionState, MissionEventKind)> {
        match m.kind {
            MissionKind::MineLay { zone, count, spacing } => self.mine_lay_step(m, legs, t, zone, count, spacing),
            MissionKind::MineClear { zone, sweep } => self.mine_clear_step(m, legs, t, zone, sweep),
            MissionKind::Convoy { speed, loss_pct, .. } => self.convoy_step(m, legs, t, speed, loss_pct),
            _ => None,
        }
    }

    /// Journal event of a naval mission whose units were all lost.
    pub(crate) fn naval_lost_event(&self, m: &MissionRec) -> MissionEventKind {
        let p = self.nav_progress(m.id);
        match m.kind {
            MissionKind::MineLay { count, .. } => MissionEventKind::FieldLaid { mines: p.laid, count },
            MissionKind::MineClear { .. } => MissionEventKind::AreaSearched { lanes: p.lanes, total: p.total, known: 0 },
            _ => MissionEventKind::ConvoyEnded { arrived: 0, lost: p.lost, ships: p.ships },
        }
    }

    /// The mission's end: its layers stop laying for it, its units are released.
    pub(crate) fn naval_end(&mut self, id: u32, units: &[UnitId]) {
        {
            let mut nm = self.world.resource_mut::<NavMissions>();
            nm.layers.retain(|_, (mid, _)| *mid != id);
        }
        let laying: Vec<UnitId> = units.iter().copied().filter(|u| self.world.resource::<super::navalops::NavalOps>().lays.contains_key(u)).collect();
        if !laying.is_empty() {
            let mut ops = self.world.resource_mut::<super::navalops::NavalOps>();
            for u in &laying { ops.lays.remove(u); }
        }
        for u in units { self.release_unit(*u); }
    }

    /// First launcher of a unit loaded with mines that has some left: (launcher, stock).
    fn mine_stock(&self, id: UnitId) -> Option<(u16, u32)> {
        let models = &self.world.resource::<super::weapons::WeaponModels>().0;
        let a = self.world.resource::<super::weapons::Arsenals>().0.get(&id)?;
        a.launchers.iter().enumerate().filter(|(_, l)| models.get(l.weapon as usize).is_some_and(|m| m.kind == super::weapons::WeaponKind::Mine))
            .map(|(k, l)| (k as u16, l.ready + l.reserve + a.stores.iter().filter(|s| s.weapon == l.weapon).map(|s| s.count).sum::<u32>()))
            .find(|(_, n)| *n > 0)
    }

    fn mine_lay_step(&mut self, m: &MissionRec, legs: &mut BTreeMap<UnitId, Leg>, t: Tick, zone: Zone, count: u32, spacing: f64) -> Option<(MissionState, MissionEventKind)> {
        let id = m.id;
        let spacing = spacing.clamp(SPACING_MIN, SPACING_MAX);
        // Layers that left the mission no longer lay for it.
        self.world.resource_mut::<NavMissions>().layers.retain(|u, (mid, _)| *mid != id || legs.contains_key(u));
        let laid = self.world.resource::<NavMissions>().laid.get(&id).copied().unwrap_or(0);
        if laid >= count { return Some((MissionState::Done, MissionEventKind::FieldLaid { mines: laid, count })); }
        let ids: Vec<UnitId> = legs.keys().copied().collect();
        for uid in ids {
            let Some(u) = self.unit(uid) else { continue };
            let leg = legs.get_mut(&uid).expect("listed");
            match leg.stage {
                0 => {
                    // Its share: what the others are not laying yet, at most its stock.
                    let going: u32 = {
                        let ops = self.world.resource::<super::navalops::NavalOps>();
                        let nm = self.world.resource::<NavMissions>();
                        nm.layers.iter().filter(|(k, (mid, _))| *mid == id && **k != uid).filter_map(|(k, _)| ops.lays.get(k)).map(|l| l.left).sum()
                    };
                    let left = count.saturating_sub(laid).saturating_sub(going);
                    let Some((launcher, stock)) = self.mine_stock(uid).filter(|_| left > 0 && matches!(u.motion, Motion::Sea(_) | Motion::Air(_))) else {
                        leg.stage = 2; leg.since = t;
                        continue;
                    };
                    let share = stock.min(left);
                    let ok = self.exec(t, Command::LayMines { unit: uid, launcher, lat: zone.lat, lon: zone.lon, radius: zone.radius, count: share });
                    let leg = legs.get_mut(&uid).expect("listed");
                    leg.since = t;
                    if ok {
                        leg.stage = 1;
                        leg.rounds = share;
                        self.world.resource_mut::<NavMissions>().layers.insert(uid, (id, spacing));
                    } else { leg.stage = 2; }
                }
                1 => {
                    if self.world.resource::<super::navalops::NavalOps>().lays.contains_key(&uid) { continue; }
                    // Its share laid, its stock spent, or its order dropped: it has finished.
                    leg.stage = 2; leg.since = t;
                    self.world.resource_mut::<NavMissions>().layers.remove(&uid);
                    if matches!(u.motion, Motion::Air(_)) && u.home.is_some() { self.exec(t, Command::ReturnToBase { unit: uid }); }
                }
                _ => {}
            }
        }
        if !legs.is_empty() && legs.values().all(|l| l.stage == 2) {
            return Some((MissionState::Failed, MissionEventKind::FieldLaid { mines: laid, count }));
        }
        None
    }

    /// Mines of other sides known to `side` in the zone (with its polygon): (distance from the
    /// point, id, lat, lon), nearest first.
    fn known_mines_in(&self, id: u32, side: u8, zone: &Zone, from: (f64, f64)) -> Vec<(f64, u32, f64, f64)> {
        let poly = self.world.resource::<super::shapes::Shapes>().missions.get(&id);
        let mut v: Vec<(f64, u32, f64, f64)> = self.world.resource::<super::navalops::NavalOps>().mines.values()
            .filter(|x| x.side != side && x.known & (1 << side) != 0 && self.in_zone(poly, zone, x.lat, x.lon))
            .map(|x| (super::motion::distance(from.0, from.1, x.lat, x.lon), x.id, x.lat, x.lon)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        v
    }

    fn mine_hunter(&self, id: UnitId) -> bool {
        super::navalops::hunter(self.world.resource::<super::sense::Fits>(), self.world.resource::<super::sense::SensorModels>(), id)
    }

    fn mine_clear_step(&mut self, m: &MissionRec, legs: &mut BTreeMap<UnitId, Leg>, t: Tick, zone: Zone, sweep: bool) -> Option<(MissionState, MissionEventKind)> {
        let id = m.id;
        let (spacing, run) = if sweep { (SWEEP_LANE, SWEEP_RUN) } else { (HUNT_LANE, HUNT_RUN) };
        let all = {
            let poly = self.world.resource::<super::shapes::Shapes>().missions.get(&id);
            lanes(&zone, poly, spacing).1
        };
        let total = all.len() as u32;
        self.world.resource_mut::<NavMissions>().lanes.entry(id).or_insert((0, 0));
        // The next lane that crosses the zone (the empty ones count as searched).
        let take = |e: &mut Engine| -> Option<u32> {
            let mut nm = e.world.resource_mut::<NavMissions>();
            let l = nm.lanes.get_mut(&id).expect("set");
            while l.0 < total {
                let k = l.0;
                l.0 += 1;
                if all[k as usize].is_some() { return Some(k); }
                l.1 += 1;
            }
            None
        };
        let ids: Vec<UnitId> = legs.keys().copied().collect();
        for uid in ids {
            let Some(u) = self.unit(uid) else { continue };
            let mut leg = legs[&uid];
            if !matches!(u.motion, Motion::Sea(_)) { if leg.stage != 2 { leg.stage = 2; leg.since = t; } legs.insert(uid, leg); continue; }
            if leg.stage == 2 { continue; }
            let hunter = self.mine_hunter(uid);
            // Neutralising a mine: stopped until it is done.
            if hunter && self.world.resource::<super::navalops::NavalOps>().hunts.contains_key(&uid) { self.nav_stop(t, &u); continue; }
            if leg.stage == 0 { leg.stage = 1; leg.since = t; leg.rounds = ROLE_NONE; }
            if leg.rounds == ROLE_NONE && leg.wp < 4 {
                match take(self) {
                    Some(k) => {
                        let (a, b) = all[k as usize].expect("crosses");
                        let fwd = super::motion::distance(u.lat, u.lon, a.0, a.1) <= super::motion::distance(u.lat, u.lon, b.0, b.1);
                        leg.rounds = k;
                        leg.wp = if fwd { 0 } else { 2 };
                    }
                    None => leg.wp = 4,
                }
            }
            if leg.wp < 4 {
                let (a, b) = all[leg.rounds as usize].expect("crosses");
                let (start, end) = if leg.wp < 2 { (a, b) } else { (b, a) };
                if leg.wp.is_multiple_of(2) {
                    // To the start of the lane: fast while far.
                    let d = super::motion::distance(u.lat, u.lon, start.0, start.1);
                    if d <= LANE_END { leg.wp += 1; self.nav_goto(t, &u, end.0, end.1, run); }
                    else { self.nav_goto(t, &u, start.0, start.1, if d > 1_500.0 { u.max_speed } else { run }); }
                } else if super::motion::distance(u.lat, u.lon, end.0, end.1) <= LANE_END {
                    // Lane searched; the next one at the next second.
                    if let Some(l) = self.world.resource_mut::<NavMissions>().lanes.get_mut(&id) { l.1 += 1; }
                    leg.rounds = ROLE_NONE;
                    leg.wp = 0;
                } else { self.nav_goto(t, &u, end.0, end.1, run); }
                legs.insert(uid, leg);
                continue;
            }
            // Every lane given out: the minehunters go to the known mines left in the zone.
            let taken: BTreeSet<u32> = self.world.resource::<super::navalops::NavalOps>().hunts.values().map(|h| h.0).collect();
            let next = if hunter { self.known_mines_in(id, m.side, &zone, (u.lat, u.lon)).into_iter().find(|x| !taken.contains(&x.1)) } else { None };
            match next {
                Some((d, _, _, _)) if d <= NEUTRALISE_AT => self.nav_stop(t, &u),
                Some((_, _, la, lo)) => self.nav_goto(t, &u, la, lo, HUNT_RUN),
                None => {
                    let searched = self.world.resource::<NavMissions>().lanes.get(&id).is_some_and(|l| l.1 >= total);
                    self.nav_stop(t, &u);
                    if searched { leg.stage = 2; leg.since = t; }
                }
            }
            legs.insert(uid, leg);
        }
        let searched = self.world.resource::<NavMissions>().lanes.get(&id).map_or(0, |l| l.1).min(total);
        let any_hunter = legs.keys().any(|u| self.mine_hunter(*u));
        let known = self.known_mines_in(id, m.side, &zone, (zone.lat, zone.lon)).len() as u32;
        if searched >= total && (known == 0 || !any_hunter) {
            return Some((MissionState::Done, MissionEventKind::AreaSearched { lanes: searched, total, known }));
        }
        if !legs.is_empty() && legs.values().all(|l| l.stage == 2) {
            return Some((MissionState::Failed, MissionEventKind::AreaSearched { lanes: searched, total, known }));
        }
        None
    }

    /// Whether a unit counts as a convoy's escort when the scenario names none: an armed ship
    /// (weapons against surface or submarine targets) carrying no cargo for the others.
    fn auto_escort(&self, u: &Unit) -> bool {
        if matches!(u.motion, Motion::Air(_)) { return true; }
        let cargo = self.world.resource::<super::navalops::NavalOps>().cargo.get(&u.id).is_some_and(|c| *c > 0.0)
            || self.world.resource::<super::logistics::Logistics>().freight.contains_key(&u.id);
        !cargo && (self.weapon_reach(u.id, 1) > 0.0 || self.weapon_reach(u.id, 3) > 0.0)
    }

    fn convoy_step(&mut self, m: &MissionRec, legs: &mut BTreeMap<UnitId, Leg>, t: Tick, speed: f64, loss_pct: u8) -> Option<(MissionState, MissionEventKind)> {
        let id = m.id;
        // Roles of the units that joined.
        let new: Vec<UnitId> = legs.iter().filter(|(_, l)| l.rounds > ROLE_ESCORT).map(|(u, _)| *u).collect();
        if !new.is_empty() {
            let named = self.world.resource::<NavMissions>().escorts.get(&id).cloned();
            let mut roles: Vec<(UnitId, u32)> = new.iter().filter_map(|u| self.unit(*u)).map(|u| {
                let escort = match &named { Some(s) => s.contains(&u.id), None => self.auto_escort(&u) };
                (u.id, if escort { ROLE_ESCORT } else { ROLE_SHIP })
            }).collect();
            let have = self.world.resource::<NavMissions>().ships.get(&id).is_some_and(|s| !s.is_empty());
            // A convoy of armed ships only: they all are the convoy.
            if !have && named.is_none() && roles.iter().all(|r| r.1 == ROLE_ESCORT) {
                for r in roles.iter_mut() { if self.unit(r.0).is_some_and(|u| matches!(u.motion, Motion::Sea(_))) { r.1 = ROLE_SHIP; } }
            }
            let mut nm = self.world.resource_mut::<NavMissions>();
            for (u, r) in roles {
                if let Some(l) = legs.get_mut(&u) { l.rounds = r; l.stage = 1; l.since = t; l.wp = 0; }
                if r == ROLE_SHIP { nm.ships.entry(id).or_default().insert(u); }
            }
        }
        let ships: Vec<UnitId> = self.world.resource::<NavMissions>().ships.get(&id).map(|s| s.iter().copied().collect()).unwrap_or_default();
        let lost = ships.iter().filter(|u| self.unit(**u).is_none_or(|x| !x.alive)).count() as u32;
        let n = ships.len() as u32;
        let alive: Vec<(usize, Unit)> = ships.iter().enumerate().filter(|(_, u)| legs.contains_key(u)).filter_map(|(r, u)| self.unit(*u).map(|x| (r, x))).filter(|(_, x)| x.alive).collect();
        let arrived_n = |legs: &BTreeMap<UnitId, Leg>, pts: usize| alive.iter().filter(|(_, u)| legs.get(&u.id).is_some_and(|l| l.wp as usize >= pts)).count() as u32;
        if n > 0 && (lost * 100 > u32::from(loss_pct) * n || alive.is_empty()) {
            return Some((MissionState::Failed, MissionEventKind::ConvoyEnded { arrived: 0, lost, ships: n }));
        }
        if alive.is_empty() { return None; }
        let pts = self.convoy_route(id);
        if pts.len() < 2 { return None; }
        let brg_to = |i: usize| -> f64 {
            let (a, b) = if i == 0 { (pts[0], pts[1]) } else { (pts[i - 1], pts[i]) };
            let (d, b) = super::motion::distance_bearing(a.0, a.1, b.0, b.1);
            if d < 1.0 { 0.0 } else { b }
        };
        let common = alive.iter().map(|(_, u)| u.max_speed).fold(speed.max(0.5), f64::min);
        let phase = alive.iter().map(|(_, u)| legs[&u.id].wp as usize).min().unwrap_or(0);
        // Gathering at the start: every ship on its place, then all leave together.
        if phase == 0 {
            let mut all_in = true;
            for (r, u) in &alive {
                let (sl, so) = convoy_slot(pts[0], brg_to(0), *r, n as usize);
                let d = super::motion::distance(u.lat, u.lon, sl, so);
                if d > CONVOY_GATHER { all_in = false; }
                if d > 0.5 * CONVOY_GATHER { self.nav_goto(t, u, sl, so, u.max_speed); } else { self.nav_stop(t, u); }
            }
            if all_in { for (_, u) in &alive { if let Some(l) = legs.get_mut(&u.id) { l.wp = 1; l.since = t; } } }
        } else {
            for (r, u) in &alive {
                let Some(leg) = legs.get_mut(&u.id) else { continue };
                let i = leg.wp as usize;
                if i >= pts.len() { continue; }
                let (sl, so) = convoy_slot(pts[i], brg_to(i), *r, n as usize);
                if super::motion::distance(u.lat, u.lon, sl, so) <= CONVOY_ARRIVED {
                    leg.wp += 1;
                    if leg.wp as usize >= pts.len() { leg.stage = 2; leg.since = t; self.nav_stop(t, u); continue; }
                    let j = leg.wp as usize;
                    let (nl, no) = convoy_slot(pts[j], brg_to(j), *r, n as usize);
                    self.nav_goto(t, u, nl, no, common);
                } else { self.nav_goto(t, u, sl, so, common); }
            }
        }
        if arrived_n(legs, pts.len()) as usize == alive.len() {
            let arrived = arrived_n(legs, pts.len());
            return Some((MissionState::Done, MissionEventKind::ConvoyEnded { arrived, lost, ships: n }));
        }
        // The escorts' screen around the convoy's centre, the first station ahead.
        let k = alive.len() as f64;
        let (cl, co) = (alive.iter().map(|(_, u)| u.lat).sum::<f64>() / k, alive.iter().map(|(_, u)| u.lon).sum::<f64>() / k);
        let phase = alive.iter().map(|(_, u)| legs[&u.id].wp as usize).min().unwrap_or(0).min(pts.len() - 1);
        let hdg = if phase == 0 { brg_to(0) } else {
            let (d, b) = super::motion::distance_bearing(cl, co, pts[phase].0, pts[phase].1);
            if d < 1.0 { brg_to(phase) } else { b }
        };
        let rows = (alive.len().div_ceil(CONVOY_ABREAST)) as f64;
        let ring = SCREEN_RADIUS + 0.5 * rows.max(CONVOY_ABREAST.min(alive.len()) as f64) * CONVOY_SLOT;
        let escorts: Vec<Unit> = legs.iter().filter(|(_, l)| l.rounds == ROLE_ESCORT).filter_map(|(u, _)| self.unit(*u)).filter(|u| u.alive).collect();
        let ne = escorts.len().max(1) as f64;
        let moving = phase > 0;
        for (j, e) in escorts.iter().enumerate() {
            let (sl, so) = super::motion::move_by(cl, co, hdg + 2.0 * PI * j as f64 / ne, ring);
            let d = super::motion::distance(e.lat, e.lon, sl, so);
            let v = if d > 2_000.0 { e.max_speed } else if moving { common + 1.0 } else { 2.0 };
            if !moving && d < 500.0 { self.nav_stop(t, e); } else { self.nav_goto(t, e, sl, so, v); }
        }
        None
    }
}
