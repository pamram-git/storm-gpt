//! Naval missions of the AI (lot M22, points 7.5 naval part and 3.9 of the register): mine
//! warfare, replenishment at sea, dipping sonars and convoy escort, with the engine's mechanisms
//! of lots M11, M12 and point 3.9 (`storm_core::engine::navalops`). Each behaviour is switched by
//! the doctrine (`data/doctrines/*.toml`) and each decision is logged with its reason.
//!
//! The commander looks at its naval means once a naval cycle (`PERIOD_S`), before the operational
//! level: the units it gives a naval task are kept out of the plan's missions while the task runs
//! (`NavalAi::reserved`), a unit taken from one of the commander's own missions leaves it first.
//! Units of the scenario's missions are never touched.
//!
//! Behaviours (hypotheses H, to be validated by P):
//! - **Defensive mining** (`defensive_mining`): each sea zone to deny (objective `deny`, not
//!   `protect`: lot M30a, point 27.12, mines around the ships to protect were a danger to them) of
//!   the present phase gets one
//!   field, laid by the nearest free unit carrying mines that suit the depth at the zone's centre,
//!   `FIELD_MINES` = 20 mines at most, radius `FIELD_SHARE` = half the zone's (500 m to
//!   `FIELD_RADIUS_MAX` = 5 km). A channel `CHANNEL_WIDTH` = 600 m wide is left across the field
//!   along the bearing of the side's own ships (its sea route), `CHANNEL_MARGIN` = 2 km beyond the
//!   field each way (point 25.3). With geopolitics on, the side's allowed level must be at least
//!   `DEFENSIVE_LEVEL` = 2 (limited conflict).
//! - **Offensive mining** (`offensive_mining`): each offensive sector at sea (destroy, surface)
//!   gets a field, only when the allowed level is at least `OFFENSIVE_LEVEL` = 3 (open conflict)
//!   and at least the level the act needs there (`Engine::geo_need`, a field in the adversary's
//!   territorial waters needs 3); otherwise the laying is put off and logged once. Without port data
//!   in the scenarios, the enemy's harbour approaches are the offensive sectors at sea. No channel.
//!   The AI lays only where its charts (the ocean data) give a depth.
//! - **Mine hunting** (`mine_hunting`): mines of other sides known to the side within `USE_MARGIN`
//!   = 20 km of its ships or of its sea zones, and the places where its ships were hit by a mine in
//!   the last `SUSPECT_S` = 6 h (mines suspected), are cleared by the nearest free mine
//!   countermeasure vessel (a ship with a mine-hunting sonar: lot M30a, point 27.12, a vehicle with
//!   a side-scan sonar finds mines but neither neutralises them nor dives, and is not sent). It goes at full speed to
//!   `HUNT_APPROACH` = 3 km, then at `HUNT_SLOW` = 2.5 m/s (under the hunting speed of the engine);
//!   on a known mine it stops within `NEUTRALISE_AT` = 400 m (the engine neutralises it); on a
//!   suspected area it searches `HUNT_LEGS` = 6 legs on a circle of 60 % of `HUNT_AREA` = 1.5 km.
//!   The area is then cleared (not searched again for `SUSPECT_S`). Registry 26.18: a known
//!   moored mine is swept rather than hunted (sweeping cuts it in seconds, hunting takes 15 min a
//!   mine once found): the vessel runs over it at `SWEEP_PASS`, `SWEEP_RUN` = 1 km beyond it each
//!   way, until it is cut.
//! - **Replenishment at sea** (`replenish_at_sea`): a surface ship below `RAS_BELOW` = 40 % of its
//!   fuel replenishes from the nearest friendly ship with fuel cargo within `RAS_RANGE` = 300 km
//!   rather than go home; registry 26.18: a ship with an empty launcher of a weapon that a supply
//!   ship of the side carries (`Engine::set_supply`) replenishes its munitions from it the same way. One tanker
//!   per active surface or anti-submarine patrol keeps station `RAS_STANDOFF` = 40 km from the
//!   patrol's ships towards its own position (behind them), moved when more than `RAS_SLACK` =
//!   15 km off and never while a ship replenishes from it. A tanker replenishes under way: stopped
//!   with ships coming to it, it steams on at `RAS_TANKER_SPEED` = 6 m/s (12 kn, under the 15 kn
//!   of the engine) for `RAS_RUN` = 50 km on its heading (replenishment under way is the usual
//!   practice; since point 26.18 the engine also brings receivers alongside a stopped tanker, and
//!   since lot M30a, point 27.13, one receiver per side, the others waiting astern). Tankers and unarmed ships
//!   are kept out of the patrols.
//! - **Dipping sonar** (`dipping_sonar`): up to `DIP_HELOS` = 2 free helicopters with a dipping
//!   sonar per active anti-submarine patrol dip on a ring of `DIP_RING` = 15 km around the patrol's
//!   ships, `DIP_STATIONS` = 6 stations, `DIP_DWELL_S` = 10 min each; below `DIP_FUEL_HOME` = 30 %
//!   of its fuel a helicopter goes home. Lot M30a (point 27.12): helicopters on the ground (deck or
//!   base within `DIP_LAUNCH_RANGE` = 150 km of the patrol) are sent too; they take off when their
//!   turnaround ends.
//! - **Convoy escort** (`convoy_escorts`, number of escorts): a transport or supply ship under way
//!   (unarmed surface ship or ship with fuel cargo, in no mission, ordered more than `CONVOY_TRIP`
//!   = 5 km away, faster than 1 m/s) gets the doctrine's number of escorts among the free armed
//!   surface ships within `ESCORT_RANGE` = 150 km (anti-submarine ships first when enemy
//!   submarines are known), kept `ESCORT_AHEAD` = 3 km ahead of it until it arrives.
//! - **Naval missions** (requirement F-30, doctrine `naval_missions`, off by default): the known
//!   mines are cleared by a mine clearance mission (`MineClear`, zone around the mines, the
//!   nearest free mine countermeasure vessel) rather than by orders to the vessel, and a transport
//!   under way gets a convoy mission (`Convoy`) to its destination with the doctrine's number of
//!   escorts in place of the escorts kept ahead of it.

use crate::doctrine::Tuning;
use crate::msg;
use crate::plan::sectors;
use crate::situation::{dist, Situation};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use storm_core::engine::ai::{Level, SideView, Thought};
use storm_core::engine::missions::{MissionKind, MissionState, ObjectiveKind, Zone};
use storm_core::engine::motion::{distance_bearing, move_by};
use storm_core::engine::navalops::Channel;
use storm_core::engine::sense::{SUBSURFACE, SURFACE};
use storm_core::engine::{Command, Motion, Task, Unit, UnitId};
use storm_core::math::{self, PI};
use storm_core::time::{Tick, TICK_S};

pub const PERIOD_S: u64 = 60;
pub const DEFENSIVE_LEVEL: u8 = 2;
pub const OFFENSIVE_LEVEL: u8 = 3;
pub const FIELD_MINES: u32 = 20;
pub const FIELD_SHARE: f64 = 0.5;
pub const FIELD_RADIUS_MAX: f64 = 5_000.0;
pub const CHANNEL_WIDTH: f64 = 600.0;
pub const CHANNEL_MARGIN: f64 = 2_000.0;
pub const USE_MARGIN: f64 = 20_000.0;
pub const SUSPECT_S: f64 = 6.0 * 3600.0;
pub const HUNT_APPROACH: f64 = 3_000.0;
pub const HUNT_SLOW: f64 = 2.5;
pub const NEUTRALISE_AT: f64 = 400.0;
pub const HUNT_AREA: f64 = 1_500.0;
/// Registry 26.18: a minehunter sweeps a known moored mine: passes over it at `SWEEP_PASS` (between
/// the engine's hunting speed and its top sweeping speed), `SWEEP_RUN` beyond it each way (H).
pub const SWEEP_PASS: f64 = 0.5 * (storm_core::engine::navalops::HUNT_SPEED + storm_core::engine::navalops::SWEEP_SPEED_MAX);
pub const SWEEP_RUN: f64 = 1_000.0;
pub const HUNT_LEGS: u8 = 6;
pub const RAS_BELOW: f64 = 0.4;
pub const RAS_RANGE: f64 = 300_000.0;
pub const RAS_STANDOFF: f64 = 40_000.0;
pub const RAS_SLACK: f64 = 15_000.0;
pub const RAS_TANKER_SPEED: f64 = 6.0;
pub const RAS_RUN: f64 = 50_000.0;
pub const DIP_HELOS: usize = 2;
pub const DIP_RING: f64 = 15_000.0;
pub const DIP_STATIONS: u8 = 6;
pub const DIP_DWELL_S: f64 = 600.0;
pub const DIP_FUEL_HOME: f64 = 0.3;
pub const DIP_LAUNCH_RANGE: f64 = 150_000.0;
pub const CONVOY_TRIP: f64 = 5_000.0;
pub const ESCORT_RANGE: f64 = 150_000.0;
pub const ESCORT_AHEAD: f64 = 3_000.0;
/// Requirement F-30: numbers of the missions the naval AI defines (`side << 24 | NAVAL_IDS | n`),
/// apart from the plan's (`0x80_0000`); a mine clearance covers the known mines within
/// `MCM_CLUSTER` of the first, `MCM_MARGIN` beyond the farthest (m); a convoy fails beyond
/// `CONVOY_LOSS_PCT` % of its ships lost (H).
pub const NAVAL_IDS: u32 = 0x40_0000;
pub const MCM_CLUSTER: f64 = 5_000.0;
pub const MCM_MARGIN: f64 = 1_000.0;
pub const CONVOY_LOSS_PCT: u8 = 50;
/// Time (s) an order is given to reach its unit before its absence in the engine ends the task.
const ORDER_GRACE_S: f64 = 120.0;

/// A field ordered: layer, offensive, when.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FieldRec { pub layer: UnitId, pub offensive: bool, pub ordered: Tick, pub done: bool }

/// A mine countermeasure task: area (rad), suspected (after a hit) or known mines, search legs done.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hunt { pub lat: f64, pub lon: f64, pub suspect: bool, pub leg: u8 }

/// A helicopter dipping for a patrol: mission, station, since.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dip { pub mission: u32, pub station: u8, pub since: Tick }

/// The naval tasks under way (saved with the commander, left out of its state while empty so that
/// sides without naval tasks keep their fingerprints).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NavalAi {
    /// Fields by objective (one per sector).
    pub fields: BTreeMap<u32, FieldRec>,
    /// Offensive fields put off by the escalation level (logged once).
    pub capped: BTreeSet<u32>,
    pub hunts: BTreeMap<UnitId, Hunt>,
    /// Areas cleared (lat, lon, when): not searched again after a hit there before `SUSPECT_S`.
    pub cleared: Vec<(f64, f64, Tick)>,
    /// Ships sent to replenish, and when.
    pub ras: BTreeMap<UnitId, Tick>,
    /// Tankers on station, by the patrol they follow.
    pub stations: BTreeMap<UnitId, u32>,
    pub dips: BTreeMap<UnitId, Dip>,
    /// Escorts and the transport each follows.
    pub escorts: BTreeMap<UnitId, UnitId>,
}

fn secs(t: Tick) -> f64 { t.0 as f64 * TICK_S }
fn age(now: Tick, then: Tick) -> f64 { secs(Tick(now.0.saturating_sub(then.0))) }

impl NavalAi {
    pub fn is_empty(&self) -> bool { *self == NavalAi::default() }

    /// Units kept for a naval task (out of the plan's missions).
    pub fn reserved(&self) -> BTreeSet<UnitId> {
        let mut r: BTreeSet<UnitId> = self.fields.values().filter(|f| !f.done).map(|f| f.layer).collect();
        r.extend(self.hunts.keys().copied());
        r.extend(self.ras.keys().copied());
        r.extend(self.stations.keys().copied());
        r.extend(self.dips.keys().copied());
        r.extend(self.escorts.keys().copied());
        r
    }

    /// One call of the commander. `ours`: missions of the commander's plan (their units may be
    /// taken). Runs once every `PERIOD_S` seconds; returns the units kept for naval tasks.
    pub fn think(&mut self, view: &SideView, sit: &Situation, tu: &Tuning, ours: &BTreeSet<u32>, th: &mut Thought) -> BTreeSet<UnitId> {
        let t = view.tick();
        if !(t.0 / 100).is_multiple_of(PERIOD_S) { return self.reserved(); }
        let own: BTreeMap<UnitId, Unit> = view.own().into_iter().map(|u| (u.id, u)).collect();
        // Tasks of units lost end.
        self.hunts.retain(|id, _| own.contains_key(id));
        self.ras.retain(|id, _| own.contains_key(id));
        self.stations.retain(|id, _| own.contains_key(id));
        self.dips.retain(|id, _| own.contains_key(id));
        self.cleared.retain(|c| age(t, c.2) < SUSPECT_S);
        for f in self.fields.values_mut() { if !f.done && !own.contains_key(&f.layer) { f.done = true; } }
        let d = &tu.d;
        if d.defensive_mining || d.offensive_mining { self.mining(view, &own, ours, (d.defensive_mining, d.offensive_mining), th); }
        if d.mine_hunting { self.hunting(view, &own, ours, !d.naval_missions, th); }
        // Requirement F-30: mine clearance and convoy missions.
        if d.naval_missions { self.naval_missions(view, sit, &own, ours, (d.mine_hunting, d.convoy_escorts), th); }
        if d.replenish_at_sea { self.replenishment(view, &own, ours, th); }
        if d.dipping_sonar { self.dipping(view, &own, th); }
        if d.convoy_escorts > 0 && !d.naval_missions { self.convoys(view, sit, &own, d.convoy_escorts, th); } else { self.escorts.clear(); }
        self.reserved()
    }

    /// Whether the commander may give an own unit a naval task now.
    fn free(&self, view: &SideView, id: UnitId, ours: &BTreeSet<u32>, taken: &BTreeSet<UnitId>) -> bool {
        !taken.contains(&id) && view.mission_of(id).is_none_or(|m| ours.contains(&m)) && view.reachable(id)
    }

    /// Leave the commander's own mission first, so that it does not steer the unit back.
    fn take(view: &SideView, id: UnitId, th: &mut Thought) {
        if view.mission_of(id).is_some() { th.orders.push(Command::LeaveMission { unit: id }); }
    }

    fn mining(&mut self, view: &SideView, own: &BTreeMap<UnitId, Unit>, ours: &BTreeSet<u32>, (allow_def, allow_off): (bool, bool), th: &mut Thought) {
        let t = view.tick();
        // Fields under way: done once the engine no longer lays them.
        for f in self.fields.values_mut() {
            if !f.done && age(t, f.ordered) >= ORDER_GRACE_S && !view.laying(f.layer) { f.done = true; }
        }
        let mut taken = self.reserved();
        let ships: Vec<&Unit> = own.values().filter(|u| matches!(u.motion, Motion::Sea(_))).collect();
        // Lot M30a (point 27.12): defensive fields only in the zones to deny, never around units to protect.
        let deny: BTreeSet<u32> = view.objectives().into_iter().filter(|o| matches!(o.kind, ObjectiveKind::Deny { .. } | ObjectiveKind::DenyAtMost { .. })).map(|o| o.id).collect();
        for s in sectors(view) {
            if self.fields.contains_key(&s.objective) { continue; }
            let defensive = !s.offensive && s.domains & (SURFACE | SUBSURFACE) != 0 && deny.contains(&s.objective);
            let offensive = s.offensive && s.domains & SURFACE != 0;
            if !(defensive && allow_def) && !(offensive && allow_off) { continue; }
            let (la, lo) = (s.zone.lat, s.zone.lon);
            let Some(depth) = view.water_depth(la, lo) else { continue };
            // Escalation (lot P12.2): the level the act needs.
            if view.geo_on() {
                let allowed = view.geo_allowed();
                let need = if offensive { OFFENSIVE_LEVEL.max(view.geo_need_at(la, lo)) } else { DEFENSIVE_LEVEL };
                if allowed < need {
                    if offensive && self.capped.insert(s.objective) { th.decisions.push((Level::Operational, msg("ai.mine_lay_capped", &[&s.name, &need, &allowed]))); }
                    continue;
                }
            }
            let layer = ships.iter().filter(|u| self.free(view, u.id, ours, &taken))
                .filter_map(|u| view.mine_launcher(u.id).filter(|m| depth >= m.2 && depth <= m.3).map(|m| (dist(u.lat, u.lon, la, lo), u.id, m)))
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let Some((_, id, (launcher, stock, _, _))) = layer else { continue };
            let radius = (s.zone.radius * FIELD_SHARE).clamp(500.0, FIELD_RADIUS_MAX);
            let count = stock.min(FIELD_MINES);
            if defensive {
                // Channel along the side's own sea route: the bearing of its other ships (else of the layer).
                let others: Vec<&&Unit> = ships.iter().filter(|u| u.id != id).collect();
                let (cl, co) = if others.is_empty() { (own[&id].lat, own[&id].lon) } else {
                    let n = others.len() as f64;
                    (others.iter().map(|u| u.lat).sum::<f64>() / n, others.iter().map(|u| u.lon).sum::<f64>() / n)
                };
                let (dc, brg) = distance_bearing(la, lo, cl, co);
                let brg = if dc < 1.0 { 0.0 } else { brg };
                let reach = radius + CHANNEL_MARGIN;
                let points = vec![move_by(la, lo, brg + PI, reach), move_by(la, lo, brg, reach)];
                th.channels.push(Channel { side: view.side(), points, width: CHANNEL_WIDTH, known: 1 << view.side() });
                let deg = math::wrap_tau(brg) / math::DEG;
                th.decisions.push((Level::Operational, msg("ai.mine_channel", &[&format!("{CHANNEL_WIDTH:.0}"), &format!("{deg:.0}"), &s.name])));
            }
            Self::take(view, id, th);
            th.orders.push(Command::LayMines { unit: id, launcher, lat: la, lon: lo, radius, count });
            let km = format!("{:.1}", radius / 1000.0);
            th.decisions.push((Level::Operational, if defensive { msg("ai.mine_lay_def", &[&id.0, &s.name, &count, &km]) }
                else { msg("ai.mine_lay_off", &[&id.0, &s.name, &count, &km, &view.geo_allowed().min(4)]) }));
            self.fields.insert(s.objective, FieldRec { layer: id, offensive, ordered: t, done: false });
            taken.insert(id);
        }
    }

    fn hunting(&mut self, view: &SideView, own: &BTreeMap<UnitId, Unit>, ours: &BTreeSet<u32>, known_areas: bool, th: &mut Thought) {
        let t = view.tick();
        let known = view.known_mines();
        // Tasks under way.
        let hunts: Vec<(UnitId, Hunt)> = self.hunts.iter().map(|(k, v)| (*k, *v)).collect();
        for (id, mut h) in hunts {
            let u = own[&id];
            let d = dist(u.lat, u.lon, h.lat, h.lon);
            let go = |th: &mut Thought, la: f64, lo: f64, spd: f64| th.orders.push(Command::Goto { unit: id, lat: la, lon: lo, speed: spd.min(u.max_speed) });
            if d > HUNT_APPROACH {
                if !matches!(u.task, Task::Goto { lat, lon, .. } if lat == h.lat && lon == h.lon) { go(th, h.lat, h.lon, u.max_speed); }
                continue;
            }
            // The nearest known mine of the area.
            let near = known.iter().filter(|m| dist(h.lat, h.lon, m.1, m.2) <= HUNT_AREA)
                .map(|m| (dist(u.lat, u.lon, m.1, m.2), m.0, m.1, m.2)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            match near {
                // Registry 26.18: a moored mine is swept (sweeps streamed, about 0.5 a second within
                // 100 m in the engine) rather than hunted (found, then 15 min to neutralise): runs
                // over it from one side to the other until it is cut.
                Some((_, mid, la, lo)) if view.mine_moored(mid) => {
                    let (dc, b) = distance_bearing(h.lat, h.lon, la, lo);
                    let b = if dc < 1.0 { 0.0 } else { b };
                    let ends = [move_by(la, lo, b, SWEEP_RUN), move_by(la, lo, b + PI, SWEEP_RUN)];
                    let running = ends.iter().any(|e| matches!(u.task, Task::Goto { lat, lon, .. } if lat == e.0 && lon == e.1) && dist(u.lat, u.lon, e.0, e.1) > 300.0);
                    if !running {
                        let far = if dist(u.lat, u.lon, ends[0].0, ends[0].1) >= dist(u.lat, u.lon, ends[1].0, ends[1].1) { ends[0] } else { ends[1] };
                        go(th, far.0, far.1, SWEEP_PASS);
                    }
                }
                Some((dm, _, _, _)) if dm <= NEUTRALISE_AT => { if u.spd > 0.1 || u.task != Task::Idle { th.orders.push(Command::Stop { unit: id }); } }
                Some((_, _, la, lo)) => { if !matches!(u.task, Task::Goto { lat, lon, .. } if lat == la && lon == lo) { go(th, la, lo, HUNT_SLOW); } }
                None if h.suspect && h.leg < HUNT_LEGS => {
                    let arrived = u.task == Task::Idle || !matches!(u.task, Task::Goto { .. }) || matches!(u.task, Task::Goto { lat, lon, .. } if lat == h.lat && lon == h.lon);
                    if arrived {
                        let (la, lo) = move_by(h.lat, h.lon, f64::from(h.leg) * 2.0 * PI / f64::from(HUNT_LEGS), 0.6 * HUNT_AREA);
                        go(th, la, lo, HUNT_SLOW);
                        h.leg += 1;
                    }
                }
                None => {
                    // Clear: the last search leg reached, or no known mine left.
                    let busy = h.suspect && matches!(u.task, Task::Goto { .. }) && u.spd > 0.1;
                    if busy { continue; }
                    self.cleared.push((h.lat, h.lon, t));
                    self.hunts.remove(&id);
                    th.decisions.push((Level::Operational, msg("ai.mine_hunt_done", &[&id.0])));
                    continue;
                }
            }
            self.hunts.insert(id, h);
        }
        // New areas: mines known near the side's ships or sea zones, places where its ships were hit.
        let ships: Vec<&Unit> = own.values().filter(|u| matches!(u.motion, Motion::Sea(_)) && !view.mine_hunter(u.id)).collect();
        let zones: Vec<_> = sectors(view).into_iter().filter(|s| s.domains & (SURFACE | SUBSURFACE) != 0).map(|s| s.zone).collect();
        let used = |la: f64, lo: f64| ships.iter().any(|u| dist(u.lat, u.lon, la, lo) <= USE_MARGIN) || zones.iter().any(|z| z.dist(la, lo) <= z.radius + USE_MARGIN);
        let since = Tick(t.0.saturating_sub((SUSPECT_S / TICK_S) as u64));
        let mut areas: Vec<(f64, f64, bool, Option<Tick>)> = Vec::new();
        for (ht, la, lo) in view.mine_hits_since(since) { areas.push((la, lo, true, Some(ht))); }
        // Requirement F-30: with missions, the known mines are cleared by mine clearance missions.
        if known_areas { for (_, la, lo) in known.iter().copied() { if used(la, lo) { areas.push((la, lo, false, None)); } } }
        let mut taken = self.reserved();
        for (la, lo, suspect, at) in areas {
            // An area already being cleared; a hit already searched since (a known mine is always cleared).
            if self.hunts.values().any(|h| dist(h.lat, h.lon, la, lo) <= HUNT_AREA) { continue; }
            if suspect && self.cleared.iter().any(|c| dist(c.0, c.1, la, lo) <= HUNT_AREA && at.is_none_or(|s| c.2 >= s)) { continue; }
            let pick = own.values().filter(|u| matches!(u.motion, Motion::Sea(_)) && view.mine_neutraliser(u.id) && self.free(view, u.id, ours, &taken))
                .map(|u| (dist(u.lat, u.lon, la, lo), u.id)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let Some((d, id)) = pick else { continue };
            Self::take(view, id, th);
            th.orders.push(Command::Goto { unit: id, lat: la, lon: lo, speed: own[&id].max_speed });
            let km = format!("{:.0}", d / 1000.0);
            if suspect { th.decisions.push((Level::Operational, msg("ai.mine_hunt_suspect", &[&id.0, &km]))); }
            else {
                let n = known.iter().filter(|m| dist(la, lo, m.1, m.2) <= HUNT_AREA).count();
                let swept = known.iter().filter(|m| dist(la, lo, m.1, m.2) <= HUNT_AREA).all(|m| view.mine_moored(m.0));
                th.decisions.push((Level::Operational, msg(if swept { "ai.mine_sweep" } else { "ai.mine_hunt" }, &[&id.0, &km, &n])));
            }
            self.hunts.insert(id, Hunt { lat: la, lon: lo, suspect, leg: 0 });
            taken.insert(id);
        }
    }

    fn replenishment(&mut self, view: &SideView, own: &BTreeMap<UnitId, Unit>, ours: &BTreeSet<u32>, th: &mut Thought) {
        let t = view.tick();
        // Ships replenished (or whose order failed) go back to the plan.
        self.ras.retain(|id, at| age(t, *at) < ORDER_GRACE_S || view.replenishing(*id));
        let tankers: Vec<UnitId> = own.keys().copied().filter(|id| view.ras_cargo(*id).is_some() || view.ras_supply(*id)).collect();
        if tankers.is_empty() { self.stations.clear(); return; }
        let mut taken = self.reserved();
        for u in own.values() {
            if !matches!(u.motion, Motion::Sea(_)) || view.domain(u) != SURFACE || tankers.contains(&u.id) || self.ras.contains_key(&u.id) || view.replenishing(u.id) { continue; }
            // A unit on another naval task finishes it first.
            if taken.contains(&u.id) || !self.free(view, u.id, ours, &BTreeSet::new()) { continue; }
            // Low on fuel (a tanker with fuel), or (registry 26.18) a launcher empty of a weapon
            // that a supply ship carries.
            let share = view.fuel_share(u.id).unwrap_or(1.0);
            let fuel = share < RAS_BELOW;
            let best = tankers.iter().filter(|k| (fuel && view.ras_cargo(**k).is_some()) || view.ras_wants_stores(u.id, **k))
                .map(|k| (dist(u.lat, u.lon, own[k].lat, own[k].lon), *k)).filter(|x| x.0 <= RAS_RANGE)
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let Some((d, k)) = best else { continue };
            Self::take(view, u.id, th);
            th.orders.push(Command::Replenish { unit: u.id, tanker: k });
            if fuel && view.ras_cargo(k).is_some() {
                th.decisions.push((Level::Operational, msg("ai.ras", &[&u.id.0, &format!("{:.0}", share * 100.0), &k.0, &format!("{:.0}", d / 1000.0)])));
            } else {
                th.decisions.push((Level::Operational, msg("ai.ras_stores", &[&u.id.0, &k.0, &format!("{:.0}", d / 1000.0)])));
            }
            self.ras.insert(u.id, t);
            taken.insert(u.id);
        }
        // A tanker replenishes under way (the engine's station keeping follows its course and
        // speed): stopped with ships coming alongside, it steams on at `RAS_TANKER_SPEED`.
        for k in &tankers {
            let tk = own[k];
            if view.ras_receivers(*k) == 0 || (tk.spd >= 1.0 && matches!(tk.task, Task::Goto { .. })) { continue; }
            let (la, lo) = move_by(tk.lat, tk.lon, tk.hdg, RAS_RUN);
            th.orders.push(Command::Goto { unit: *k, lat: la, lon: lo, speed: RAS_TANKER_SPEED.min(tk.max_speed) });
        }
        // Tankers on station behind the surface and anti-submarine patrols.
        let patrols: Vec<(u32, Vec<UnitId>)> = view.missions().into_iter().filter(|m| m.state == MissionState::Active && matches!(m.kind, MissionKind::SeaPatrol { .. }))
            .map(|m| (m.id, m.legs.keys().copied().filter(|u| own.get(u).is_some_and(|x| matches!(x.motion, Motion::Sea(_)))).collect::<Vec<_>>()))
            .filter(|(_, us)| !us.is_empty()).collect();
        self.stations.retain(|_, m| patrols.iter().any(|p| p.0 == *m));
        for (mid, us) in &patrols {
            let k = match self.stations.iter().find(|(_, m)| **m == *mid).map(|(k, _)| *k) {
                Some(k) => k,
                None => {
                    let Some(k) = tankers.iter().copied().find(|k| !self.stations.contains_key(k) && !self.escorts.contains_key(k) && self.free(view, *k, ours, &BTreeSet::new())) else { continue };
                    Self::take(view, k, th);
                    self.stations.insert(k, *mid);
                    let name = view.missions().into_iter().find(|m| m.id == *mid).map_or(String::new(), |m| m.name.clone());
                    th.decisions.push((Level::Operational, msg("ai.ras_station", &[&k.0, &name, &format!("{:.0}", RAS_STANDOFF / 1000.0)])));
                    k
                }
            };
            if view.ras_receivers(k) > 0 { continue; }
            let n = us.len() as f64;
            let (cl, co) = (us.iter().map(|u| own[u].lat).sum::<f64>() / n, us.iter().map(|u| own[u].lon).sum::<f64>() / n);
            let tk = own[&k];
            let (_, brg) = distance_bearing(cl, co, tk.lat, tk.lon);
            let (sl, so) = move_by(cl, co, brg, RAS_STANDOFF);
            if dist(tk.lat, tk.lon, sl, so) > RAS_SLACK { th.orders.push(Command::Goto { unit: k, lat: sl, lon: so, speed: tk.max_speed }); }
        }
    }

    fn dipping(&mut self, view: &SideView, own: &BTreeMap<UnitId, Unit>, th: &mut Thought) {
        let t = view.tick();
        let patrols: BTreeMap<u32, Vec<UnitId>> = view.missions().into_iter().filter(|m| m.state == MissionState::Active && matches!(m.kind, MissionKind::SeaPatrol { asw: true, .. }))
            .map(|m| (m.id, m.legs.keys().copied().filter(|u| own.get(u).is_some_and(|x| matches!(x.motion, Motion::Sea(_)))).collect::<Vec<_>>()))
            .filter(|(_, us)| !us.is_empty()).collect();
        let centre = |us: &[UnitId]| { let n = us.len() as f64; (us.iter().map(|u| own[u].lat).sum::<f64>() / n, us.iter().map(|u| own[u].lon).sum::<f64>() / n) };
        let station = |us: &[UnitId], k: u8| { let (la, lo) = centre(us); move_by(la, lo, f64::from(k % DIP_STATIONS) * 2.0 * PI / f64::from(DIP_STATIONS), DIP_RING) };
        // Dips under way: home when short of fuel or the patrol is over, next station when due.
        let dips: Vec<(UnitId, Dip)> = self.dips.iter().map(|(k, v)| (*k, *v)).collect();
        for (id, mut dp) in dips {
            // A helicopter still on the ground refuels before it takes off.
            let grounded = own.get(&id).is_some_and(|u| matches!(u.task, Task::Grounded { .. }));
            let share = if grounded { 1.0 } else { view.fuel_share(id).unwrap_or(1.0) };
            let Some(us) = patrols.get(&dp.mission).filter(|_| share >= DIP_FUEL_HOME) else {
                th.orders.push(Command::ReturnToBase { unit: id });
                if share < DIP_FUEL_HOME { th.decisions.push((Level::Tactical, msg("ai.dip_home", &[&id.0, &format!("{:.0}", share * 100.0)]))); }
                self.dips.remove(&id);
                continue;
            };
            if age(t, dp.since) >= DIP_DWELL_S || (!view.dip_ordered(id) && age(t, dp.since) >= ORDER_GRACE_S) {
                dp.station = (dp.station + 1) % DIP_STATIONS;
                dp.since = t;
                let (la, lo) = station(us, dp.station);
                th.orders.push(Command::Dip { unit: id, lat: la, lon: lo });
                self.dips.insert(id, dp);
            }
        }
        // New helicopters for the patrols short of them.
        let taken = self.reserved();
        for (mid, us) in &patrols {
            let have = self.dips.values().filter(|d| d.mission == *mid).count();
            if have >= DIP_HELOS { continue; }
            let (cl, co) = centre(us);
            let mut helos: Vec<(f64, UnitId)> = own.values().filter(|u| view.dipping_sonar(u.id) && !taken.contains(&u.id) && !self.dips.contains_key(&u.id)
                && view.mission_of(u.id).is_none() && view.reachable(u.id) && dist(u.lat, u.lon, cl, co) <= DIP_LAUNCH_RANGE
                && (matches!(u.task, Task::Grounded { .. }) || view.fuel_share(u.id).is_none_or(|s| s >= 2.0 * DIP_FUEL_HOME)))
                .map(|u| (dist(u.lat, u.lon, cl, co), u.id)).collect();
            helos.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let name = view.missions().into_iter().find(|m| m.id == *mid).map_or(String::new(), |m| m.name.clone());
            for (k, (_, id)) in helos.into_iter().take(DIP_HELOS - have).enumerate() {
                // Helicopters of one patrol start on opposite stations.
                let st = ((have + k) as u8 * (DIP_STATIONS / 2)) % DIP_STATIONS;
                let (la, lo) = station(us, st);
                th.orders.push(Command::Dip { unit: id, lat: la, lon: lo });
                th.decisions.push((Level::Operational, msg("ai.dip", &[&id.0, &name, &format!("{:.0}", DIP_RING / 1000.0)])));
                self.dips.insert(id, Dip { mission: *mid, station: st, since: t });
            }
        }
    }

    fn convoys(&mut self, view: &SideView, sit: &Situation, own: &BTreeMap<UnitId, Unit>, per: usize, th: &mut Thought) {
        let under_way = |u: &Unit| match u.task { Task::Goto { lat, lon, .. } => dist(u.lat, u.lon, lat, lon) > CONVOY_TRIP && u.spd > 1.0, _ => false };
        let armed = |id: UnitId| { let r = view.unit_reach(id); r[1] > 0.0 || r[3] > 0.0 };
        let transport = |u: &Unit| matches!(u.motion, Motion::Sea(_)) && view.domain(u) == SURFACE && view.mission_of(u.id).is_none()
            && (view.ras_cargo(u.id).is_some() || (view.unit_reach(u.id) == [0.0; 4] && view.mine_launcher(u.id).is_none() && !view.mine_hunter(u.id))) && !self.stations.contains_key(&u.id) && !self.ras.contains_key(&u.id);
        // Escorts whose transport arrived or was lost are released.
        let ended: Vec<(UnitId, UnitId)> = self.escorts.iter().filter(|(e, k)| !own.contains_key(e) || own.get(k).is_none_or(|x| !under_way(x))).map(|(e, k)| (*e, *k)).collect();
        for (e, k) in ended {
            self.escorts.remove(&e);
            if own.contains_key(&e) { th.decisions.push((Level::Operational, msg("ai.convoy_done", &[&e.0, &k.0]))); }
        }
        let subs = sit.enemies.iter().any(|(e, _, _)| e.domain == SUBSURFACE);
        let mut taken = self.reserved();
        for k in own.values().filter(|u| transport(u) && under_way(u)) {
            let have = self.escorts.values().filter(|x| **x == k.id).count();
            if have >= per { continue; }
            let mut c: Vec<(bool, f64, UnitId)> = own.values().filter(|u| matches!(u.motion, Motion::Sea(_)) && view.domain(u) == SURFACE && u.id != k.id
                && !taken.contains(&u.id) && view.mission_of(u.id).is_none() && view.reachable(u.id) && armed(u.id) && !view.mine_hunter(u.id))
                .map(|u| (!(subs && view.unit_reach(u.id)[3] > 0.0), dist(u.lat, u.lon, k.lat, k.lon), u.id)).filter(|x| x.1 <= ESCORT_RANGE).collect();
            c.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
            for (not_asw, d, e) in c.into_iter().take(per - have) {
                let why = if !not_asw { "~ai.convoy.asw" } else { "~ai.convoy.surface" };
                th.decisions.push((Level::Operational, msg("ai.convoy_escort", &[&e.0, &k.id.0, &format!("{:.0}", d / 1000.0), &why])));
                self.escorts.insert(e, k.id);
                taken.insert(e);
            }
        }
        // Station ahead of the transport (several escorts spread across its bow).
        let mut rank: BTreeMap<UnitId, usize> = BTreeMap::new();
        for (e, k) in &self.escorts {
            let (Some(eu), Some(ku)) = (own.get(e), own.get(k)) else { continue };
            let n = rank.entry(*k).or_insert(0);
            let off = [0.0, 0.5, -0.5, 1.0, -1.0][*n % 5];
            *n += 1;
            let (sl, so) = move_by(ku.lat, ku.lon, ku.hdg + off, ESCORT_AHEAD);
            let d = dist(eu.lat, eu.lon, sl, so);
            let spd = if d > 2.0 * ESCORT_AHEAD { eu.max_speed } else { (ku.spd + 1.0).min(eu.max_speed) };
            th.orders.push(Command::Goto { unit: *e, lat: sl, lon: so, speed: spd });
        }
    }

    /// Requirement F-30 (doctrine `naval_missions`): the known mines of other sides near the
    /// side's ships or sea zones get a mine clearance mission (zone around them, `MCM_MARGIN`
    /// beyond the farthest within `MCM_CLUSTER`) with the nearest free mine countermeasure vessel,
    /// unless one of the side's active clearances covers them; a transport under way gets a
    /// convoy mission to its destination with the doctrine's number of escorts (the armed ships
    /// of a convoy are its escorts).
    fn naval_missions(&mut self, view: &SideView, sit: &Situation, own: &BTreeMap<UnitId, Unit>, ours: &BTreeSet<u32>, (hunt, per): (bool, usize), th: &mut Thought) {
        let mine = view.missions();
        let base = u32::from(view.side()) << 24 | NAVAL_IDS;
        let mut next = mine.iter().map(|m| m.id).filter(|id| (base..base + NAVAL_IDS).contains(id)).max().map_or(base + 1, |x| x + 1);
        let mut taken = self.reserved();
        if hunt {
            let covered: Vec<Zone> = mine.iter().filter(|m| m.state == MissionState::Active).filter_map(|m| match m.kind { MissionKind::MineClear { zone, .. } => Some(zone), _ => None }).collect();
            let ships: Vec<&Unit> = own.values().filter(|u| matches!(u.motion, Motion::Sea(_)) && !view.mine_hunter(u.id)).collect();
            let zones: Vec<_> = sectors(view).into_iter().filter(|s| s.domains & (SURFACE | SUBSURFACE) != 0).map(|s| s.zone).collect();
            let used = |la: f64, lo: f64| ships.iter().any(|u| dist(u.lat, u.lon, la, lo) <= USE_MARGIN) || zones.iter().any(|z| z.dist(la, lo) <= z.radius + USE_MARGIN);
            let mut fresh: Vec<Zone> = Vec::new();
            for (_, la, lo) in view.known_mines() {
                if !used(la, lo) || covered.iter().chain(fresh.iter()).any(|z| z.dist(la, lo) <= z.radius) { continue; }
                let far = view.known_mines().iter().map(|m| dist(la, lo, m.1, m.2)).filter(|d| *d <= MCM_CLUSTER).fold(0.0, f64::max);
                let zone = Zone { lat: la, lon: lo, radius: far + MCM_MARGIN };
                let pick = own.values().filter(|u| matches!(u.motion, Motion::Sea(_)) && view.mine_neutraliser(u.id) && self.free(view, u.id, ours, &taken))
                    .map(|u| (dist(u.lat, u.lon, la, lo), u.id)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                let Some((d, id)) = pick else { continue };
                let kind = MissionKind::MineClear { zone, sweep: false };
                let name = format!("{}-{}", kind.code(), next & 0xffff);
                Self::take(view, id, th);
                th.missions.push((next, name.clone(), kind));
                th.orders.push(Command::AssignMission { unit: id, mission: next });
                let n = view.known_mines().iter().filter(|m| zone.dist(m.1, m.2) <= zone.radius).count();
                th.decisions.push((Level::Operational, msg("ai.mcm_mission", &[&name, &id.0, &n, &format!("{:.0}", d / 1000.0)])));
                taken.insert(id);
                fresh.push(zone);
                next += 1;
            }
        }
        if per == 0 { return; }
        let under_way = |u: &Unit| match u.task { Task::Goto { lat, lon, .. } => dist(u.lat, u.lon, lat, lon) > CONVOY_TRIP && u.spd > 1.0, _ => false };
        let armed = |id: UnitId| { let r = view.unit_reach(id); r[1] > 0.0 || r[3] > 0.0 };
        let transport = |u: &Unit| matches!(u.motion, Motion::Sea(_)) && view.domain(u) == SURFACE && view.mission_of(u.id).is_none()
            && (view.ras_cargo(u.id).is_some() || (view.unit_reach(u.id) == [0.0; 4] && view.mine_launcher(u.id).is_none() && !view.mine_hunter(u.id))) && !self.stations.contains_key(&u.id) && !self.ras.contains_key(&u.id);
        let subs = sit.enemies.iter().any(|(e, _, _)| e.domain == SUBSURFACE);
        let transports: Vec<&Unit> = own.values().filter(|u| transport(u) && under_way(u) && !taken.contains(&u.id)).collect();
        for k in transports {
            if taken.contains(&k.id) { continue; }
            let Task::Goto { lat, lon, speed } = k.task else { continue };
            let mut c: Vec<(bool, f64, UnitId)> = own.values().filter(|u| matches!(u.motion, Motion::Sea(_)) && view.domain(u) == SURFACE && u.id != k.id
                && !taken.contains(&u.id) && view.mission_of(u.id).is_none() && view.reachable(u.id) && armed(u.id) && !view.mine_hunter(u.id))
                .map(|u| (!(subs && view.unit_reach(u.id)[3] > 0.0), dist(u.lat, u.lon, k.lat, k.lon), u.id)).filter(|x| x.1 <= ESCORT_RANGE).collect();
            c.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
            let escorts: Vec<UnitId> = c.into_iter().take(per).map(|x| x.2).collect();
            let kind = MissionKind::Convoy { from: (k.lat, k.lon), to: (lat, lon), speed: speed.max(2.0), loss_pct: CONVOY_LOSS_PCT };
            let name = format!("{}-{}", kind.code(), next & 0xffff);
            th.missions.push((next, name.clone(), kind));
            for u in std::iter::once(k.id).chain(escorts.iter().copied()) {
                th.orders.push(Command::AssignMission { unit: u, mission: next });
                taken.insert(u);
            }
            th.decisions.push((Level::Operational, msg("ai.convoy_mission", &[&name, &k.id.0, &escorts.len(), &format!("{:.0}", dist(k.lat, k.lon, lat, lon) / 1000.0)])));
            next += 1;
        }
    }
}
