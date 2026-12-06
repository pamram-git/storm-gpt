//! Lot M27 (point 7.6, registry 7.6): operational manoeuvre of the ground forces.
//!
//! Four behaviours, each switched by the doctrine (`data/doctrines`, all off when a doctrine file
//! leaves them out, which keeps the planning of lot M25):
//! - **fix and outflank** (`maneuver_outflank`): the formations of a ground offensive are split;
//!   the fixing group (the formations nearest to the objective, half of them rounded down, at
//!   least one) attacks the objective at once, the main effort (the others, those lying most on
//!   the chosen side) goes first to a waypoint off the axis, `maneuver_flank_km` beyond the edge
//!   of the objective's zone laterally and halfway back towards the line of departure (at most as
//!   far back as it is out), then converges on the objective. The side is the flank where the
//!   side's picture shows the weaker enemy (forces near the waypoint and halfway to it), the right
//!   one when both are alike; a waypoint at sea is not used. The fixing attack starts first (its
//!   way is the shorter one); the main effort turns in at the waypoint, or when it is late (twice
//!   its transit at its slowest unit's speed, plus 10 min). Formations coming from directions more
//!   than 90° apart (seen from the objective) already converge: no outflanking then.
//! - **reserve** (`maneuver_reserve`): the doctrine's share of the free formations (`reserve`,
//!   adjusted by the profile, as before) is kept out of the first attack and held behind, on the
//!   line from the objective to the reserve, `maneuver_reserve_km` beyond the zone's edge (never
//!   farther back than it stands). It is committed once, with its reason logged: to plug a breach
//!   (a recent enemy land contact inside a defended zone, recent enemy land forces within
//!   `THREAT_MARGIN` of its edge stronger than the side's land forces in it (point 27.18), a
//!   garrison of that zone having lost half of its units or fallen back), else to exploit success (a formation of the attack in the
//!   objective's zone and the enemy estimated around it fallen to `maneuver_exploit_share` of its
//!   peak since the start of the operation), or when the objective is taken (phases).
//! - **phases** (`maneuver_phases`): the operation on an objective has phases of its own, with
//!   explicit transitions, logged: 1 assault (fix and outflank); → 2 exploitation when the
//!   objective is taken as the side sees it (a formation of the attack in the zone, no recent enemy
//!   land contact within it and 2 km around): the fixing group consolidates the objective, the main
//!   effort and the reserve go on to the next offensive objective of the scenario's phase (the
//!   nearest), or consolidate when there is none; → 3 operational pause when the attack has lost
//!   `maneuver_phase_losses` of its combat power or lasted `maneuver_phase_min`: each formation
//!   holds where it stands, and the operation starts again (new split) after the same time. A
//!   change of the scenario's phase (`Objective.phase`, `SideView::phase`) or of the main effort
//!   ends the operation and starts the next one.
//! - **withdrawal** (`maneuver_withdraw_ratio`, 0: off): a formation whose local force ratio (own
//!   land forces against the enemy land forces of the side's recent picture, within 5 km) falls
//!   below the doctrine's threshold falls back `maneuver_withdraw_km`, away from the enemy (towards
//!   where the side's ground forces stood at the start when that is not towards the enemy), and
//!   defends there; it rejoins the plan after at least 20 min once the ratio is back above twice
//!   the threshold.
//!
//! Support formations (a unit with weapons beyond `SUPPORT_REACH`: artillery, rockets, long-range
//! missiles, area air defence) are kept out of the manoeuvre and stay where they are (they fire
//! from there, `crate::artillery`); the garrisons hold their zones as before.
//!
//! Stability: every role, waypoint and commitment is kept in the commander's state and changes
//! only on the transitions above (no recasting at each cycle); an operation is tied to the main
//! effort, itself kept by the inertia and dwell of lot M25.
//!
//! Honesty: everything is read from the side's situation map (picture and memory) and its own
//! units; the scenario's own judgement of the objectives is not used.
//!
//! Hypotheses H (to be validated by P), common to the doctrines: `LOCAL_RADIUS` 5 km,
//! `RECENT_S` 10 min, `WITHDRAW_MIN_S` 20 min, `WAYPOINT_REACHED` 2.5 km, `BREACH_LOSS` half the
//! units, `TAKEN_MARGIN` 2 km; per doctrine in `data/doctrines/*.toml`.

use crate::doctrine::Tuning;
use crate::msg;
use crate::plan::Sector;
use crate::situation::{dist, Situation, INTEL_CONTACTS};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use storm_core::engine::ai::{Level, SideView, Thought};
use storm_core::engine::missions::{MissionKind, MissionRec, MissionState, Zone};
use storm_core::engine::motion::{distance_bearing, move_by};
use storm_core::engine::sense::LAND;
use storm_core::engine::UnitId;
use storm_core::math::{sin, PI};
use storm_core::time::{Tick, TICK_S};

/// Radius of the local force ratio of a formation (m, H).
pub const LOCAL_RADIUS: f64 = 5_000.0;
/// A remembered contact counts for the local ratios and breaches this long after it was seen (s, H).
pub const RECENT_S: f64 = 600.0;
/// Shortest withdrawal (s, H).
pub const WITHDRAW_MIN_S: f64 = 1_200.0;
/// The main effort has reached its flank waypoint within this distance (m, H).
pub const WAYPOINT_REACHED: f64 = 2_500.0;
/// A garrison that has lost this share of its units opens a breach (H).
pub const BREACH_LOSS: f64 = 0.5;
/// An objective is taken when no recent enemy land contact is within its zone grown by this (m, H).
pub const TAKEN_MARGIN: f64 = 2_000.0;
/// Point 27.18: the reserve is also committed to a defended zone threatened by recent enemy land
/// forces within this distance of its edge (m, H) stronger than this many times the side's land
/// forces in it (H).
pub const THREAT_MARGIN: f64 = 5_000.0;
pub const THREAT_RATIO: f64 = 1.0;
/// Radius of the small zones the formations defend (rear line, reserve position, pause) (m).
pub const STEP_RADIUS: f64 = 1_500.0;

/// Phases of an operation.
pub const ASSAULT: u8 = 1;
pub const EXPLOIT: u8 = 2;
pub const PAUSE: u8 = 3;
/// Commitments of the reserve.
pub const HELD: u8 = 0;
pub const COMMIT_EXPLOIT: u8 = 1;
pub const COMMIT_PLUG: u8 = 2;

/// A formation the commander may manoeuvre, as it stands now.
#[derive(Clone, Debug, PartialEq)]
pub struct Group { pub id: u32, pub name: String, pub units: Vec<UnitId>, pub lat: f64, pub lon: f64, pub power: f64, pub speed: f64, pub support: bool }

/// Weapons beyond these reaches (m: air, surface, land) make a formation a support one (artillery,
/// rockets, long-range missiles, area air defence), kept out of the manoeuvre (H).
pub const SUPPORT_REACH: [f64; 3] = [20_000.0, 30_000.0, 15_000.0];

/// Whether a unit of these weapon reaches (air, surface, land, sub) is a support unit.
pub fn is_support(reach: [f64; 4]) -> bool { reach[0] > SUPPORT_REACH[0] || reach[1] > SUPPORT_REACH[1] || reach[2] > SUPPORT_REACH[2] }

/// The operation on the main effort.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Operation {
    pub objective: u32,
    /// Scenario phase it was started in.
    pub scenario_phase: u32,
    pub phase: u8,
    pub phase_since: Tick,
    pub started: Tick,
    pub fix: Vec<u32>,
    pub flank: Vec<u32>,
    pub reserve: Vec<u32>,
    /// Flank waypoint and side (-1 left, 1 right) of the main effort.
    pub waypoint: Option<(f64, f64)>,
    pub side: i8,
    /// The main effort turns in at the latest then.
    pub deadline: Tick,
    /// Formations of the main effort past their waypoint.
    pub converging: Vec<u32>,
    pub reserve_point: Option<(f64, f64)>,
    pub commit: u8,
    pub commit_to: u32,
    /// Next objective (exploitation).
    pub next: Option<u32>,
    /// Combat power of the attack at the start; enemy estimated around the objective at its peak.
    pub power0: f64,
    pub enemy_peak: f64,
    /// Where each formation holds during a pause.
    pub hold: BTreeMap<u32, (f64, f64)>,
}

/// A formation falling back, to its rear position.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Withdrawal { pub since: Tick, pub lat: f64, pub lon: f64 }

/// The manoeuvre's state (saved with the commander, left out while empty).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ManeuverAi {
    pub op: Option<Operation>,
    pub withdrawn: BTreeMap<u32, Withdrawal>,
    /// Units of each formation when first seen (losses of the garrisons).
    pub sizes: BTreeMap<u32, usize>,
    /// Centre of the side's ground formations when first seen (direction of the withdrawals).
    pub home: Option<(f64, f64)>,
}

impl ManeuverAi {
    pub fn is_empty(&self) -> bool { self.op.is_none() && self.withdrawn.is_empty() && self.sizes.is_empty() && self.home.is_none() }
}

/// Whether the doctrine asks for any of the manoeuvre's behaviours.
pub fn enabled(tu: &Tuning) -> bool {
    let d = &tu.d;
    d.maneuver_outflank || d.maneuver_reserve || d.maneuver_phases || d.maneuver_withdraw_ratio > 0.0
}

fn secs(t: Tick, since: Tick) -> f64 { t.0.saturating_sub(since.0) as f64 * TICK_S }
fn f1(x: f64) -> String { format!("{x:.1}") }
fn f2(x: f64) -> String { format!("{x:.2}") }
fn km(x: f64) -> String { format!("{:.0}", x / 1000.0) }

/// Recent enemy land forces near a point, as the side sees them: power and power-weighted centre.
fn enemy_near(sit: &Situation, lat: f64, lon: f64, r: f64) -> (f64, f64, f64) {
    let (mut p, mut la, mut lo) = (0.0, 0.0, 0.0);
    for (e, _, pw) in &sit.enemies {
        if e.domain != LAND || e.contact >= INTEL_CONTACTS { continue; }
        if !e.live && secs(sit.tick, e.seen) > RECENT_S { continue; }
        if dist(lat, lon, e.lat, e.lon) > r + sit.spread(e).min(2_000.0) { continue; }
        p += pw; la += pw * e.lat; lo += pw * e.lon;
    }
    if p > 0.0 { (p, la / p, lo / p) } else { (0.0, lat, lon) }
}

/// Own land forces near a point.
fn own_near(sit: &Situation, lat: f64, lon: f64, r: f64) -> f64 {
    sit.friends.iter().filter(|f| f.domain == LAND && dist(lat, lon, f.lat, f.lon) <= r).map(|f| f.power).fold(0.0, |a, b| a + b)
}

fn centre(gs: &[&Group]) -> Option<(f64, f64)> {
    if gs.is_empty() { return None; }
    let n = gs.len() as f64;
    Some((gs.iter().map(|g| g.lat).sum::<f64>() / n, gs.iter().map(|g| g.lon).sum::<f64>() / n))
}

fn names(groups: &BTreeMap<u32, Group>, ids: &[u32]) -> String { ids.iter().filter_map(|f| groups.get(f)).map(|g| g.name.clone()).collect::<Vec<_>>().join(", ") }

/// Angle between two bearings (rad, 0..π).
fn angle(a: f64, b: f64) -> f64 { let d = (a - b).rem_euclid(2.0 * PI); if d > PI { 2.0 * PI - d } else { d } }

/// What the ground planning reads, from the commander's operational cycle.
pub struct Ctx<'a> {
    pub view: &'a SideView<'a>,
    pub sit: &'a Situation,
    pub tu: &'a Tuning,
    pub sectors: &'a [Sector],
    /// Formations the commander may manoeuvre (alive), by formation.
    pub groups: &'a BTreeMap<u32, Group>,
    pub garrison: &'a BTreeMap<u32, u32>,
    pub missions: &'a BTreeMap<u32, &'a MissionRec>,
    pub tasks: &'a BTreeMap<String, u32>,
}

/// The mission wanted for a formation sent to a sector: attack it, or hold it once there (lot M25).
fn toward(s: &Sector, g: &Group) -> MissionKind {
    if s.offensive && s.zone.dist(g.lat, g.lon) > s.zone.radius { MissionKind::GroundAttack { zone: s.zone } } else { MissionKind::GroundDefend { zone: Zone { radius: s.zone.radius.min(3_000.0), ..s.zone } } }
}

impl ManeuverAi {
    /// Remembers the formations' sizes and where the ground forces stand at first sight.
    pub fn note(&mut self, groups: &BTreeMap<u32, Group>) {
        for g in groups.values() { self.sizes.entry(g.id).or_insert(g.units.len()); }
        if self.home.is_none() {
            let all: Vec<&Group> = groups.values().collect();
            self.home = centre(&all);
        }
    }

    /// Withdrawals (behaviour 4): formations falling back and their rear zones.
    pub fn withdrawals(&mut self, view: &SideView, sit: &Situation, tu: &Tuning, groups: &BTreeMap<u32, Group>, th: &mut Thought) -> BTreeMap<u32, Zone> {
        let t = view.tick();
        let thr = tu.d.maneuver_withdraw_ratio;
        self.withdrawn.retain(|f, _| groups.contains_key(f));
        if thr <= 0.0 { self.withdrawn.clear(); return BTreeMap::new(); }
        for g in groups.values() {
            let (theirs, ela, elo) = enemy_near(sit, g.lat, g.lon, LOCAL_RADIUS);
            let ours = own_near(sit, g.lat, g.lon, LOCAL_RADIUS).max(g.power);
            let ratio = if theirs > 0.0 { ours / theirs } else { f64::INFINITY };
            match self.withdrawn.get(&g.id) {
                Some(w) => {
                    if secs(t, w.since) >= WITHDRAW_MIN_S && ratio >= 2.0 * thr {
                        self.withdrawn.remove(&g.id);
                        let r = if ratio.is_finite() { f2(ratio) } else { "-".to_string() };
                        th.decisions.push((Level::Operational, msg("ai.withdraw_end", &[&g.name, &r])));
                    }
                }
                None if theirs > 0.0 && ratio < thr => {
                    let (_, away) = distance_bearing(ela, elo, g.lat, g.lon);
                    let mut brg = away;
                    if let Some((hla, hlo)) = self.home {
                        let (dh, bh) = distance_bearing(g.lat, g.lon, hla, hlo);
                        if dh > 2_000.0 && angle(bh, away) < 0.5 * PI { brg = bh; }
                    }
                    let d = tu.d.maneuver_withdraw_km * 1000.0;
                    let (la, lo) = move_by(g.lat, g.lon, brg, d);
                    self.withdrawn.insert(g.id, Withdrawal { since: t, lat: la, lon: lo });
                    th.decisions.push((Level::Operational, msg("ai.withdraw", &[&g.name, &f2(ratio), &f2(thr), &km(d)])));
                }
                _ => {}
            }
        }
        self.withdrawn.iter().map(|(f, w)| (*f, Zone { lat: w.lat, lon: w.lon, radius: STEP_RADIUS })).collect()
    }

    /// The operation ends (attack called off, no ground main effort).
    pub fn end(&mut self) { self.op = None; }

    /// Ground missions for the main effort `m` (behaviours 1 to 3): `loose` the formations free for
    /// it, nearest first, `reserve` how many of them the doctrine keeps back.
    pub fn ground(&mut self, c: &Ctx, m: &Sector, loose: &[u32], reserve: usize, th: &mut Thought) -> Vec<(String, MissionKind, Vec<UnitId>)> {
        let t = c.view.tick();
        let d = &c.tu.d;
        let restart = match &self.op {
            None => true,
            Some(op) => op.objective != m.objective || op.scenario_phase != c.view.phase() || (op.phase == PAUSE && secs(t, op.phase_since) >= d.maneuver_phase_min * 60.0),
        };
        if restart {
            if let Some(op) = &self.op {
                if op.scenario_phase != c.view.phase() { th.decisions.push((Level::Operational, msg("ai.phase_scenario", &[&c.view.phase(), &m.name]))); }
                else if op.phase == PAUSE && op.objective == m.objective { th.decisions.push((Level::Operational, msg("ai.phase_resume", &[&m.name, &format!("{:.0}", d.maneuver_phase_min)]))); }
            }
            let op = self.start(c, m, loose, reserve, th);
            self.op = Some(op);
        }
        let breach = if d.maneuver_reserve { self.breach(c) } else { None };
        let op = self.op.as_mut().expect("started above");
        // Formations new to the plan (freed, back from a withdrawal) join the fixing group.
        for f in loose { if !op.fix.contains(f) && !op.flank.contains(f) && !op.reserve.contains(f) { op.fix.push(*f); } }
        let g = |f: &u32| c.groups.get(f).filter(|_| loose.contains(f));
        let around = Zone { radius: m.zone.radius + 20_000.0, ..m.zone };
        let theirs_m = c.sit.forces(&around).1;
        op.enemy_peak = op.enemy_peak.max(theirs_m);

        // ---- Flank: the main effort turns in at its waypoint (or late).
        if op.phase == ASSAULT && let Some((wla, wlo)) = op.waypoint {
            for f in op.flank.clone() {
                if op.converging.contains(&f) { continue; }
                let Some(gr) = g(&f) else { continue };
                let reached = dist(gr.lat, gr.lon, wla, wlo) <= WAYPOINT_REACHED
                    || c.tasks.get(&format!("flk:{}:{f}", m.objective)).and_then(|id| c.missions.get(id)).is_some_and(|x| x.state == MissionState::Done);
                if reached || t >= op.deadline {
                    op.converging.push(f);
                    th.decisions.push((Level::Operational, msg("ai.flank_turn", &[&gr.name, &m.name, &if reached { "~ai.flank.reached" } else { "~ai.flank.late" }])));
                }
            }
        }
        let attackers: Vec<&Group> = op.fix.iter().chain(op.flank.iter().filter(|f| op.converging.contains(f) || op.waypoint.is_none())).filter_map(g).collect();
        let in_zone = attackers.iter().any(|a| m.zone.contains(a.lat, a.lon));
        let near = enemy_near(c.sit, m.zone.lat, m.zone.lon, m.zone.radius + TAKEN_MARGIN).0;
        let taken = m.offensive && in_zone && near <= 0.0;

        // ---- Phases.
        if d.maneuver_phases && m.offensive && op.phase == ASSAULT {
            let power: f64 = op.fix.iter().chain(op.flank.iter()).filter_map(|f| c.groups.get(f)).map(|x| x.power).sum();
            if taken {
                op.phase = EXPLOIT;
                op.phase_since = t;
                op.next = c.sectors.iter().filter(|s| s.offensive && s.domains & LAND != 0 && s.objective != m.objective)
                    .min_by(|a, b| m.zone.dist(a.zone.lat, a.zone.lon).total_cmp(&m.zone.dist(b.zone.lat, b.zone.lon)).then(a.objective.cmp(&b.objective))).map(|s| s.objective);
                let next = op.next.and_then(|n| c.sectors.iter().find(|s| s.objective == n)).map_or("~ai.phase.consolidate".to_string(), |s| s.name.clone());
                th.decisions.push((Level::Operational, msg("ai.phase_taken", &[&m.name, &next])));
                if d.maneuver_reserve && op.commit == HELD && op.reserve.iter().any(|f| g(f).is_some()) {
                    op.commit = COMMIT_EXPLOIT;
                    op.commit_to = op.next.unwrap_or(m.objective);
                    let to = c.sectors.iter().find(|s| s.objective == op.commit_to).map_or(m.name.clone(), |s| s.name.clone());
                    th.decisions.push((Level::Operational, msg("ai.reserve_exploit_taken", &[&names(c.groups, &op.reserve), &to])));
                }
            } else if op.power0 > 0.0 && power <= (1.0 - d.maneuver_phase_losses) * op.power0 {
                op.phase = PAUSE;
                op.phase_since = t;
                th.decisions.push((Level::Operational, msg("ai.phase_losses", &[&m.name, &format!("{:.0}", 100.0 * (1.0 - power / op.power0)), &format!("{:.0}", 100.0 * d.maneuver_phase_losses)])));
            } else if secs(t, op.phase_since) >= d.maneuver_phase_min * 60.0 {
                op.phase = PAUSE;
                op.phase_since = t;
                th.decisions.push((Level::Operational, msg("ai.phase_time", &[&m.name, &format!("{:.0}", d.maneuver_phase_min)])));
            }
            if op.phase == PAUSE {
                op.hold = op.fix.iter().chain(op.flank.iter()).filter_map(|f| g(f).map(|x| (*f, (x.lat, x.lon)))).collect();
            }
        }

        // ---- Reserve: committed once, to a breach first, else to exploit success.
        if d.maneuver_reserve && op.commit == HELD && op.reserve.iter().any(|f| g(f).is_some()) {
            if let Some((obj, why)) = breach {
                op.commit = COMMIT_PLUG;
                op.commit_to = obj;
                let s = c.sectors.iter().find(|s| s.objective == obj).map_or(String::new(), |s| s.name.clone());
                th.decisions.push((Level::Operational, msg("ai.reserve_plug", &[&names(c.groups, &op.reserve), &s, &why])));
            } else if m.offensive && op.phase == ASSAULT && in_zone && op.enemy_peak >= 1.0 && theirs_m <= d.maneuver_exploit_share * op.enemy_peak {
                op.commit = COMMIT_EXPLOIT;
                op.commit_to = m.objective;
                th.decisions.push((Level::Operational, msg("ai.reserve_exploit", &[&names(c.groups, &op.reserve), &m.name, &f1(theirs_m), &f1(op.enemy_peak)])));
            }
        }

        // ---- Missions wanted.
        let mut out: Vec<(String, MissionKind, Vec<UnitId>)> = Vec::new();
        let obj = m.objective;
        let sector = |o: u32| c.sectors.iter().find(|s| s.objective == o).unwrap_or(m);
        for f in &op.fix {
            let Some(gr) = g(f) else { continue };
            let kind = if op.phase == PAUSE { op.hold.get(f).map(|p| MissionKind::GroundDefend { zone: Zone { lat: p.0, lon: p.1, radius: STEP_RADIUS } }) } else { None };
            match kind {
                Some(k) => out.push((format!("hold:{obj}:{f}"), k, gr.units.clone())),
                None => out.push((format!("eff:{obj}:{f}"), toward(m, gr), gr.units.clone())),
            }
        }
        for f in &op.flank {
            let Some(gr) = g(f) else { continue };
            match op.phase {
                PAUSE => {
                    let p = op.hold.get(f).copied().unwrap_or((gr.lat, gr.lon));
                    out.push((format!("hold:{obj}:{f}"), MissionKind::GroundDefend { zone: Zone { lat: p.0, lon: p.1, radius: STEP_RADIUS } }, gr.units.clone()));
                }
                EXPLOIT => match op.next {
                    Some(n) => out.push((format!("exp:{n}:{f}"), toward(sector(n), gr), gr.units.clone())),
                    None => out.push((format!("eff:{obj}:{f}"), toward(m, gr), gr.units.clone())),
                },
                _ => match op.waypoint.filter(|_| !op.converging.contains(f)) {
                    Some((wla, wlo)) => out.push((format!("flk:{obj}:{f}"), MissionKind::GroundAttack { zone: Zone { lat: wla, lon: wlo, radius: STEP_RADIUS } }, gr.units.clone())),
                    None => out.push((format!("eff:{obj}:{f}"), toward(m, gr), gr.units.clone())),
                },
            }
        }
        if d.maneuver_reserve {
            for f in &op.reserve {
                let Some(gr) = g(f) else { continue };
                match op.commit {
                    COMMIT_PLUG => { let s = sector(op.commit_to); out.push((format!("plug:{}:{f}", op.commit_to), MissionKind::GroundDefend { zone: Zone { radius: s.zone.radius.min(3_000.0), ..s.zone } }, gr.units.clone())); }
                    COMMIT_EXPLOIT => out.push((format!("exp:{}:{f}", op.commit_to), toward(sector(op.commit_to), gr), gr.units.clone())),
                    _ => if let Some((la, lo)) = op.reserve_point {
                        out.push((format!("res:{obj}:{f}"), MissionKind::GroundDefend { zone: Zone { lat: la, lon: lo, radius: STEP_RADIUS } }, gr.units.clone()));
                    },
                }
            }
        }
        out
    }

    /// A new operation on `m`: the split of the formations, the flank and the reserve's position.
    fn start(&self, c: &Ctx, m: &Sector, loose: &[u32], reserve: usize, th: &mut Thought) -> Operation {
        let t = c.view.tick();
        let d = &c.tu.d;
        let n = loose.len();
        let reserve = reserve.min(n);
        let committed: Vec<u32> = loose[..n - reserve].to_vec();
        let kept: Vec<u32> = loose[n - reserve..].to_vec();
        let gs = |ids: &[u32]| -> Vec<&Group> { ids.iter().filter_map(|f| c.groups.get(f)).collect() };
        let mut op = Operation { objective: m.objective, scenario_phase: c.view.phase(), phase: ASSAULT, phase_since: t, started: t, side: 0, deadline: t, ..Operation::default() };
        op.fix = committed.clone();
        // Formations coming from directions more than 90° apart already converge (pincer).
        let brgs: Vec<f64> = gs(&committed).iter().map(|x| distance_bearing(m.zone.lat, m.zone.lon, x.lat, x.lon).1).collect();
        let pincer = brgs.iter().any(|a| brgs.iter().any(|b| angle(*a, *b) > 0.5 * PI));
        if m.offensive && d.maneuver_outflank && committed.len() >= 2 && pincer {
            th.decisions.push((Level::Operational, msg("ai.flank_pincer", &[&m.name, &format!("{:.0}", brgs.iter().flat_map(|a| brgs.iter().map(move |b| angle(*a, *b))).fold(0.0, f64::max) / PI * 180.0)])));
        } else if m.offensive && d.maneuver_outflank && committed.len() >= 2 && let Some((sla, slo)) = centre(&gs(&committed)) {
            match flank_point(c, m, (sla, slo)) {
                Some(((wla, wlo), side, el, er)) => {
                    let (_, b) = distance_bearing(sla, slo, m.zone.lat, m.zone.lon);
                    let lateral = |f: &u32| { let x = &c.groups[f]; let (dc, bc) = distance_bearing(sla, slo, x.lat, x.lon); dc * sin(bc - b) };
                    let mut order: Vec<(f64, u32)> = committed.iter().map(|f| (f64::from(side) * lateral(f), *f)).collect();
                    order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
                    let fix_n = (committed.len() / 2).max(1);
                    let flank: Vec<u32> = order.iter().take(committed.len() - fix_n).map(|x| x.1).collect();
                    op.fix = committed.iter().copied().filter(|f| !flank.contains(f)).collect();
                    let late = flank.iter().filter_map(|f| c.groups.get(f)).map(|x| dist(x.lat, x.lon, wla, wlo) / x.speed.max(1.0)).fold(0.0, f64::max);
                    op.deadline = Tick(t.0 + ((2.0 * late + 600.0) / TICK_S).round() as u64);
                    op.flank = flank;
                    op.waypoint = Some((wla, wlo));
                    op.side = side;
                    th.decisions.push((Level::Operational, msg("ai.flank", &[&m.name, &if side < 0 { "~ai.side.left" } else { "~ai.side.right" }, &km(m.zone.dist(wla, wlo)),
                        &f1(el), &f1(er), &names(c.groups, &op.flank), &names(c.groups, &op.fix)])));
                }
                None => th.decisions.push((Level::Operational, msg("ai.flank_none", &[&m.name]))),
            }
        }
        op.power0 = op.fix.iter().chain(op.flank.iter()).filter_map(|f| c.groups.get(f)).map(|x| x.power).sum();
        op.enemy_peak = c.sit.forces(&Zone { radius: m.zone.radius + 20_000.0, ..m.zone }).1;
        if let Some((rla, rlo)) = centre(&gs(&kept)) {
            let (dr, br) = distance_bearing(m.zone.lat, m.zone.lon, rla, rlo);
            let back = dr.min(m.zone.radius + d.maneuver_reserve_km * 1000.0);
            op.reserve_point = Some(move_by(m.zone.lat, m.zone.lon, br, back));
        }
        op.reserve = kept;
        th.decisions.push((Level::Operational, msg("ai.op_start", &[&m.name, &op.fix.len(), &op.flank.len(), &op.reserve.len()])));
        let support: Vec<u32> = c.groups.values().filter(|x| x.support && !c.garrison.contains_key(&x.id)).map(|x| x.id).collect();
        if !support.is_empty() { th.decisions.push((Level::Operational, msg("ai.op_support", &[&names(c.groups, &support)]))); }
        if d.maneuver_reserve && let Some((la, lo)) = op.reserve_point && !op.reserve.is_empty() {
            th.decisions.push((Level::Operational, msg("ai.reserve_hold", &[&names(c.groups, &op.reserve), &m.name, &km(m.zone.dist(la, lo))])));
        }
        op
    }

    /// The first defended land zone of the phase (highest value) with a breach, and why.
    fn breach(&self, c: &Ctx) -> Option<(u32, String)> {
        let mut def: Vec<&Sector> = c.sectors.iter().filter(|s| !s.offensive && s.domains & LAND != 0).collect();
        def.sort_by(|a, b| b.value.total_cmp(&a.value).then(a.objective.cmp(&b.objective)));
        let alive: BTreeMap<u32, usize> = c.view.formations().into_iter().map(|(f, _, us)| (f, us.len())).collect();
        for s in def {
            if enemy_near(c.sit, s.zone.lat, s.zone.lon, s.zone.radius).0 > 0.0 { return Some((s.objective, "~ai.breach.penetration".into())); }
            // Point 27.18: a threat before the breach: recent enemy land forces at the edge of the
            // zone stronger than the side's land forces in it.
            let theirs = enemy_near(c.sit, s.zone.lat, s.zone.lon, s.zone.radius + THREAT_MARGIN).0;
            if theirs > 0.0 && theirs > THREAT_RATIO * own_near(c.sit, s.zone.lat, s.zone.lon, s.zone.radius) { return Some((s.objective, "~ai.breach.threat".into())); }
            for (f, _) in c.garrison.iter().filter(|(_, o)| **o == s.objective) {
                let size = self.sizes.get(f).copied().unwrap_or(0);
                // A unit planned alone (point 27.23) is in no formation of the side.
                let now = alive.get(f).copied().or_else(|| c.groups.get(f).map(|g| g.units.len())).unwrap_or(0);
                if size > 0 && (now as f64) <= (1.0 - BREACH_LOSS) * size as f64 { return Some((s.objective, "~ai.breach.losses".into())); }
                let fell = self.withdrawn.contains_key(f) || c.tasks.get(&format!("def:{}:{f}", s.objective)).and_then(|id| c.missions.get(id))
                    .is_some_and(|x| x.state == MissionState::Active && matches!(x.kind, MissionKind::GroundDelay { .. }) && x.legs.values().any(|l| l.stage == 3));
                if fell { return Some((s.objective, "~ai.breach.fallback".into())); }
            }
        }
        None
    }
}

/// Whether a point is at sea or on a lake: water on the land cover map, or no cover known and a
/// water depth.
fn sea(view: &SideView, p: (f64, f64)) -> bool {
    use storm_core::ground::Cover;
    match view.cover(p.0, p.1) { Cover::Water => true, Cover::Unknown => view.water_depth(p.0, p.1).is_some(), _ => false }
}

/// The flank waypoint for an attack on `m` from `s`: (point, side, enemy on the left, enemy on the
/// right), the side with the weaker enemy of the picture (right when alike); none at sea or when
/// the force is already at the objective.
fn flank_point(c: &Ctx, m: &Sector, s: (f64, f64)) -> Option<((f64, f64), i8, f64, f64)> {
    let (l, b) = distance_bearing(s.0, s.1, m.zone.lat, m.zone.lon);
    if l <= m.zone.radius + 1_000.0 { return None; }
    let lat_d = m.zone.radius + c.tu.d.maneuver_flank_km * 1000.0;
    let (bla, blo) = move_by(m.zone.lat, m.zone.lon, b + PI, (0.5 * l).min(lat_d));
    let mut opts: Vec<(f64, i8, (f64, f64))> = Vec::new();
    let mut enemy = [0.0f64; 2];
    for (k, side) in [-1i8, 1].into_iter().enumerate() {
        let w = move_by(bla, blo, b + f64::from(side) * 0.5 * PI, lat_d);
        let mid = ((s.0 + w.0) * 0.5, (s.1 + w.1) * 0.5);
        let e = c.sit.forces(&Zone { lat: w.0, lon: w.1, radius: 0.75 * lat_d }).1 + c.sit.forces(&Zone { lat: mid.0, lon: mid.1, radius: 0.75 * lat_d }).1;
        enemy[k] = e;
        if sea(c.view, w) || sea(c.view, mid) { continue; }
        opts.push((e, side, w));
    }
    opts.sort_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
    opts.first().map(|(_, side, w)| (*w, *side, enemy[0], enemy[1]))
}
