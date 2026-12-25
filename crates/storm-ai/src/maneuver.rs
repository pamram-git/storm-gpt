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
//!   than 90° apart (seen from the objective) already converge: no outflanking then, unless the
//!   doctrine asks for it by axis (`maneuver_flank_axis`, registry 26.35 (a)): the main axis of
//!   approach (the most formations within `AXIS_SPREAD`) outflanks alone, the others fix.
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
//!   holds where it stands, and the operation starts again (new split) after the same time; after
//!   `maneuver_pauses_max` pauses on the objective (registry 26.35 (f), 0: no limit) the attack has
//!   culminated and its formations go on holding until the operation ends. A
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
/// Registry 50.4 (H): shortest operational pause (s), and the share of the attack's remaining power
/// that formations new to the plan must bring to end a pause early.
pub const PAUSE_MIN_S: f64 = 15.0 * 60.0;
pub const REINFORCE_SHARE: f64 = 0.5;
/// Registry 50.4 (H): distance (km) within which the formations that joined a pause count as gathered.
pub const REJOIN_KM: f64 = 8.0;

/// Registry 50.4: where the formations of a paused operation hold, on average (radians).
fn hold_centre(op: &Operation) -> Option<(f64, f64)> {
    if op.hold.is_empty() { return None; }
    let n = op.hold.len() as f64;
    Some((op.hold.values().map(|p| p.0).sum::<f64>() / n, op.hold.values().map(|p| p.1).sum::<f64>() / n))
}
pub const THREAT_RATIO: f64 = 1.0;
/// Radius of the small zones the formations defend (rear line, reserve position, pause) (m).
pub const STEP_RADIUS: f64 = 1_500.0;

/// Phases of an operation.
pub const ASSAULT: u8 = 1;
pub const EXPLOIT: u8 = 2;
pub const PAUSE: u8 = 3;
/// Registry 26.35 (f): the attack has culminated (`maneuver_pauses_max` pauses without taking the
/// objective): its formations hold where they stand until the operation ends.
pub const CULMINATED: u8 = 4;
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
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct ManeuverAi {
    pub op: Option<Operation>,
    pub withdrawn: BTreeMap<u32, Withdrawal>,
    /// Units of each formation when first seen (losses of the garrisons).
    pub sizes: BTreeMap<u32, usize>,
    /// Centre of the side's ground formations when first seen (direction of the withdrawals).
    pub home: Option<(f64, f64)>,
    /// Registry 26.35: reserves rebuilt and the standby reserve. Written only when not empty (the
    /// states of lot M27 keep their bytes); a state without it is read as `ManeuverV1`.
    #[serde(default)]
    pub ext: ManeuverExt,
}

/// The manoeuvre's state of lot M27 (before registry 26.35), read and converted.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct ManeuverV1 {
    pub op: Option<Operation>,
    pub withdrawn: BTreeMap<u32, Withdrawal>,
    pub sizes: BTreeMap<u32, usize>,
    pub home: Option<(f64, f64)>,
}

impl From<ManeuverV1> for ManeuverAi {
    fn from(o: ManeuverV1) -> ManeuverAi { ManeuverAi { op: o.op, withdrawn: o.withdrawn, sizes: o.sizes, home: o.home, ext: ManeuverExt::default() } }
}

impl Serialize for ManeuverAi {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let ext = !self.ext.is_empty();
        let mut st = s.serialize_struct("ManeuverAi", 4 + usize::from(ext))?;
        st.serialize_field("op", &self.op)?;
        st.serialize_field("withdrawn", &self.withdrawn)?;
        st.serialize_field("sizes", &self.sizes)?;
        st.serialize_field("home", &self.home)?;
        if ext { st.serialize_field("ext", &self.ext)?; } else { st.skip_field("ext")?; }
        st.end()
    }
}

/// Registry 26.35 (b, c, f): what the manoeuvre of lot M27 did not keep.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ManeuverExt {
    /// Reserves of the operation committed before its present one: (formations, commitment, sector).
    pub spent: Vec<(Vec<u32>, u8, u32)>,
    /// No formation was found for a new reserve since the last commitment (logged once).
    pub rebuild_none: bool,
    /// Standby (no ground operation): whether it is on, the formations held in reserve.
    pub standby_on: bool,
    pub standby: Vec<u32>,
    /// Formations sent to plug a breach outside an operation, and the sector they hold (they stay).
    pub plugs: BTreeMap<u32, u32>,
    /// Registry 26.35 (f): operational pauses of the operation on its objective (counted only when
    /// the doctrine limits them). The last bytes of the commander's state: written only when not
    /// zero, read as zero when absent (states written before).
    pub pauses: u32,
}

impl Serialize for ManeuverExt {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let p = self.pauses != 0;
        let mut st = s.serialize_struct("ManeuverExt", 5 + usize::from(p))?;
        st.serialize_field("spent", &self.spent)?;
        st.serialize_field("rebuild_none", &self.rebuild_none)?;
        st.serialize_field("standby_on", &self.standby_on)?;
        st.serialize_field("standby", &self.standby)?;
        st.serialize_field("plugs", &self.plugs)?;
        if p { st.serialize_field("pauses", &self.pauses)?; } else { st.skip_field("pauses")?; }
        st.end()
    }
}

impl<'de> Deserialize<'de> for ManeuverExt {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> serde::de::Visitor<'de> for V {
            type Value = ManeuverExt;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("the manoeuvre's extension") }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut a: A) -> Result<ManeuverExt, A::Error> {
                let missing = |i| serde::de::Error::invalid_length(i, &"5 or 6 fields");
                let spent = a.next_element()?.ok_or_else(|| missing(0))?;
                let rebuild_none = a.next_element()?.ok_or_else(|| missing(1))?;
                let standby_on = a.next_element()?.ok_or_else(|| missing(2))?;
                let standby = a.next_element()?.ok_or_else(|| missing(3))?;
                let plugs = a.next_element()?.ok_or_else(|| missing(4))?;
                // Absent from the states written before registry 26.35 (f): they end here.
                let pauses = a.next_element().ok().flatten().unwrap_or(0);
                Ok(ManeuverExt { spent, rebuild_none, standby_on, standby, plugs, pauses })
            }
        }
        d.deserialize_struct("ManeuverExt", &["spent", "rebuild_none", "standby_on", "standby", "plugs", "pauses"], V)
    }
}

impl ManeuverExt {
    pub fn is_empty(&self) -> bool { self.spent.is_empty() && !self.rebuild_none && !self.standby_on && self.standby.is_empty() && self.plugs.is_empty() && self.pauses == 0 }
}

impl ManeuverAi {
    pub fn is_empty(&self) -> bool { self.op.is_none() && self.withdrawn.is_empty() && self.sizes.is_empty() && self.home.is_none() && self.ext.is_empty() }
    /// Formations holding a breach outside an operation (out of the next operation).
    pub fn plugged(&self) -> Vec<u32> { self.ext.plugs.keys().copied().collect() }
}

/// Registry 26.35 (b): a new reserve taken from the fixing group leaves at least this many
/// formations fixing (H).
pub const REBUILD_FIX_KEEP: usize = 2;
/// Registry 26.35 (d): a formation within a defended land zone grown by this is a defender (m, H).
pub const DEFENDER_MARGIN: f64 = 2_000.0;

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
    pub fn withdrawals(&mut self, view: &SideView, sit: &Situation, tu: &Tuning, sectors: &[Sector], groups: &BTreeMap<u32, Group>, th: &mut Thought) -> BTreeMap<u32, Zone> {
        let t = view.tick();
        let base = tu.d.maneuver_withdraw_ratio;
        self.withdrawn.retain(|f, _| groups.contains_key(f));
        if base <= 0.0 { self.withdrawn.clear(); return BTreeMap::new(); }
        for g in groups.values() {
            // Registry 26.35 (d): threshold of the doctrine, modulated by the profile and, in a
            // defended zone, by the defender's bonus.
            let defender = sectors.iter().any(|s| !s.offensive && s.domains & LAND != 0 && s.zone.dist(g.lat, g.lon) <= s.zone.radius + DEFENDER_MARGIN);
            let fd = if defender { tu.d.maneuver_withdraw_defender } else { 1.0 };
            let thr = base * tu.withdraw_profile * fd;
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
                    if thr != base { th.decisions.push((Level::Operational, msg("ai.withdraw_mod", &[&g.name, &f2(thr), &f2(base), &f2(tu.withdraw_profile), &f2(fd)]))); }
                }
                _ => {}
            }
        }
        self.withdrawn.iter().map(|(f, w)| (*f, Zone { lat: w.lat, lon: w.lon, radius: STEP_RADIUS })).collect()
    }

    /// The operation ends (attack called off, no ground main effort).
    pub fn end(&mut self) { self.op = None; self.ext.pauses = 0; }

    /// Ground missions for the main effort `m` (behaviours 1 to 3): `loose` the formations free for
    /// it, nearest first, `reserve` how many of them the doctrine keeps back.
    pub fn ground(&mut self, c: &Ctx, m: &Sector, loose: &[u32], reserve: usize, th: &mut Thought) -> Vec<(String, MissionKind, Vec<UnitId>)> {
        let t = c.view.tick();
        let d = &c.tu.d;
        // Registry 50.4 (TA-07: a 90 min pause at T+53 left the column standing until the end of
        // a 4 h scenario, its second wave held with it): the pause is cut to a quarter of the time
        // left to the scenario's end (never under `PAUSE_MIN_S`), and ends as soon as formations
        // new to the plan bring at least `REINFORCE_SHARE` of what the attack has left.
        let (pause_s, reinforced) = match &self.op {
            Some(op) if op.phase == PAUSE => {
                let full = d.maneuver_phase_min * 60.0;
                let cut = c.view.end_tick().map_or(full, |end| full.min((0.25 * secs(end, op.phase_since)).max(PAUSE_MIN_S)));
                // Formations held since the pause began, and those that joined it since (they
                // gather on the held ones, `hold_centre`, rather than attacking alone).
                let attack = || op.fix.iter().chain(op.flank.iter()).filter_map(|f| c.groups.get(f).map(|g| (f, g)));
                let left: f64 = attack().filter(|(f, _)| op.hold.contains_key(f)).map(|(_, g)| g.power).sum();
                let joined: Vec<&Group> = attack().filter(|(f, _)| !op.hold.contains_key(f)).map(|(_, g)| g).collect();
                let power: f64 = joined.iter().map(|g| g.power).sum();
                let gathered = hold_centre(op).is_some_and(|(la, lo)| joined.iter().all(|g| distance_bearing(g.lat, g.lon, la, lo).0 <= REJOIN_KM * 1000.0));
                (cut, secs(t, op.phase_since) >= PAUSE_MIN_S && power > 0.0 && power >= REINFORCE_SHARE * left && gathered)
            }
            _ => (d.maneuver_phase_min * 60.0, false),
        };
        let restart = match &self.op {
            None => true,
            Some(op) => op.objective != m.objective || op.scenario_phase != c.view.phase() || (op.phase == PAUSE && (secs(t, op.phase_since) >= pause_s || reinforced)),
        };
        let resuming = self.op.as_ref().is_some_and(|op| op.phase == PAUSE && op.objective == m.objective && op.scenario_phase == c.view.phase());
        // Registry 26.35 (f): after `maneuver_pauses_max` pauses without taking the objective the
        // attack has culminated: no new assault, the formations go on holding where they stand.
        let culminate = restart && resuming && d.maneuver_pauses_max > 0 && self.ext.pauses >= d.maneuver_pauses_max;
        if culminate && let Some(op) = self.op.as_mut() {
            op.phase = CULMINATED;
            op.phase_since = t;
            th.decisions.push((Level::Operational, msg("ai.phase_culminated", &[&m.name, &self.ext.pauses])));
        } else if restart {
            if let Some(op) = &self.op {
                if op.scenario_phase != c.view.phase() { th.decisions.push((Level::Operational, msg("ai.phase_scenario", &[&c.view.phase(), &m.name]))); }
                else if resuming && reinforced { th.decisions.push((Level::Operational, msg("ai.phase_resume_reinforced", &[&m.name, &format!("{:.0}", secs(t, op.phase_since) / 60.0)]))); }
                else if resuming { th.decisions.push((Level::Operational, msg("ai.phase_resume", &[&m.name, &format!("{:.0}", secs(t, op.phase_since) / 60.0)]))); }
            }
            if !resuming { self.ext.pauses = 0; }
            let op = self.start(c, m, loose, reserve, th);
            self.op = Some(op);
            self.ext.spent.clear();
            self.ext.rebuild_none = false;
        }
        // The standby reserve ends with the operation's start (its plugs stay, out of `loose`).
        self.ext.standby_on = false;
        self.ext.standby.clear();
        if !d.maneuver_reserve { self.ext.plugs.clear(); }
        self.ext.plugs.retain(|f, _| c.groups.contains_key(f));
        let op = self.op.as_mut().expect("started above");
        let ext = &mut self.ext;
        let in_spent = |f: &u32| ext.spent.iter().any(|x| x.0.contains(f));
        // Formations new to the plan (freed, back from a withdrawal).
        let mut fresh: Vec<u32> = loose.iter().copied().filter(|f| !op.fix.contains(f) && !op.flank.contains(f) && !op.reserve.contains(f) && !in_spent(f)).collect();
        // Registry 26.35 (b): a committed reserve is replaced by a new one, from the formations new
        // to the plan (the farthest first), else from the fixing group's rearmost.
        if d.maneuver_reserve && d.maneuver_reserve_rebuild && op.commit != HELD && !op.reserve.is_empty() {
            let need = op.reserve.len();
            let mut new: Vec<u32> = Vec::new();
            while new.len() < need && let Some(f) = fresh.pop() { new.push(f); }
            let from_fix = op.phase == ASSAULT || op.phase == PAUSE;
            while from_fix && new.len() < need && op.fix.len() > REBUILD_FIX_KEEP {
                let far = op.fix.iter().filter_map(|f| c.groups.get(f).filter(|_| loose.contains(f)))
                    .max_by(|a, b| m.zone.dist(a.lat, a.lon).total_cmp(&m.zone.dist(b.lat, b.lon)).then(b.id.cmp(&a.id))).map(|x| x.id);
                let Some(f) = far else { break };
                op.fix.retain(|x| *x != f);
                op.power0 = (op.power0 - c.groups[&f].power).max(0.0);
                new.push(f);
            }
            if new.is_empty() {
                if !ext.rebuild_none { th.decisions.push((Level::Operational, msg("ai.reserve_rebuild_none", &[&m.name]))); }
                ext.rebuild_none = true;
            } else {
                ext.rebuild_none = false;
                ext.spent.push((std::mem::take(&mut op.reserve), op.commit, op.commit_to));
                op.commit = HELD;
                op.commit_to = 0;
                let gs: Vec<&Group> = new.iter().filter_map(|f| c.groups.get(f)).collect();
                if let Some((rla, rlo)) = centre(&gs) {
                    let (dr, br) = distance_bearing(m.zone.lat, m.zone.lon, rla, rlo);
                    op.reserve_point = Some(move_by(m.zone.lat, m.zone.lon, br, dr.min(m.zone.radius + d.maneuver_reserve_km * 1000.0)));
                }
                op.reserve = new;
                let at = op.reserve_point.map_or(0.0, |(la, lo)| m.zone.dist(la, lo));
                th.decisions.push((Level::Operational, msg("ai.reserve_rebuilt", &[&names(c.groups, &op.reserve), &m.name, &km(at)])));
            }
        }
        // The other formations new to the plan join the fixing group.
        op.fix.extend(fresh);
        // Breaches, the zones already plugged by a reserve aside.
        let plugged: Vec<u32> = ext.plugs.values().copied().chain(ext.spent.iter().filter(|x| x.1 == COMMIT_PLUG).map(|x| x.2)).collect();
        let breach = if d.maneuver_reserve { breach(c, &self.sizes, &self.withdrawn, &plugged) } else { None };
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
                if d.maneuver_pauses_max > 0 { ext.pauses += 1; }
            }
        }

        // Registry 26.35 (f): formations joining a culminated attack hold where they stand too.
        if op.phase == CULMINATED {
            for f in op.fix.iter().chain(op.flank.iter()) {
                if let Some(x) = g(f) { op.hold.entry(*f).or_insert((x.lat, x.lon)); }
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
            // Registry 50.4: a formation that joined during the pause gathers on the held ones.
            let kind = if op.phase == PAUSE || op.phase == CULMINATED { op.hold.get(f).copied().or_else(|| hold_centre(op))
                .map(|p| MissionKind::GroundDefend { zone: Zone { lat: p.0, lon: p.1, radius: STEP_RADIUS } }) } else { None };
            match kind {
                Some(k) => out.push((format!("hold:{obj}:{f}"), k, gr.units.clone())),
                None => out.push((format!("eff:{obj}:{f}"), toward(m, gr), gr.units.clone())),
            }
        }
        for f in &op.flank {
            let Some(gr) = g(f) else { continue };
            match op.phase {
                PAUSE | CULMINATED => {
                    let p = op.hold.get(f).copied().or_else(|| hold_centre(op)).unwrap_or((gr.lat, gr.lon));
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
            // Registry 26.35 (b): the reserves committed before keep their commitment.
            for (fs, commit, to) in &ext.spent {
                for f in fs {
                    let Some(gr) = g(f) else { continue };
                    if *commit == COMMIT_PLUG { let s = sector(*to); out.push((format!("plug:{to}:{f}"), MissionKind::GroundDefend { zone: Zone { radius: s.zone.radius.min(3_000.0), ..s.zone } }, gr.units.clone())); }
                    else { out.push((format!("exp:{to}:{f}"), toward(sector(*to), gr), gr.units.clone())); }
                }
            }
        }
        out.extend(plug_missions(c, &self.ext.plugs));
        out
    }

    /// Registry 26.35 (c), 26.44: no ground operation (`why`: main effort not ground, attack
    /// deferred or called off). The doctrine's share of the free formations `loose` (the farthest
    /// from the main effort) is held as a reserve where it stands, and committed to plug a breach
    /// of a defended zone; the formations sent stay there. Returns their missions.
    pub fn standby(&mut self, c: &Ctx, loose: &[u32], reserve: usize, why: &str, th: &mut Thought) -> Vec<(String, MissionKind, Vec<UnitId>)> {
        self.op = None;
        self.ext.pauses = 0;
        let d = &c.tu.d;
        if !(d.maneuver_reserve && d.maneuver_reserve_standby) {
            self.ext.standby_on = false;
            self.ext.standby.clear();
            if !d.maneuver_reserve { self.ext.plugs.clear(); }
            self.ext.plugs.retain(|f, _| c.groups.contains_key(f));
            return plug_missions(c, &self.ext.plugs);
        }
        self.ext.spent.clear();
        self.ext.rebuild_none = false;
        self.ext.plugs.retain(|f, _| c.groups.contains_key(f));
        let free: Vec<u32> = loose.iter().copied().filter(|f| !self.ext.plugs.contains_key(f)).collect();
        self.ext.standby.retain(|f| free.contains(f));
        let pick = |n: usize, held: &[u32]| -> Vec<u32> { free.iter().rev().copied().filter(|f| !held.contains(f)).take(n.saturating_sub(held.len())).collect() };
        if !self.ext.standby_on {
            self.ext.standby_on = true;
            let new = pick(reserve, &[]);
            self.ext.standby = new;
            if !self.ext.standby.is_empty() { th.decisions.push((Level::Operational, msg("ai.reserve_standby", &[&names(c.groups, &self.ext.standby), &why]))); }
        }
        let plugged: Vec<u32> = self.ext.plugs.values().copied().collect();
        if !self.ext.standby.is_empty() && let Some((obj, reason)) = breach(c, &self.sizes, &self.withdrawn, &plugged) {
            let s = c.sectors.iter().find(|s| s.objective == obj).map_or(String::new(), |s| s.name.clone());
            th.decisions.push((Level::Operational, msg("ai.reserve_plug", &[&names(c.groups, &self.ext.standby), &s, &reason])));
            for f in std::mem::take(&mut self.ext.standby) { self.ext.plugs.insert(f, obj); }
            if d.maneuver_reserve_rebuild {
                let free: Vec<u32> = free.iter().copied().filter(|f| !self.ext.plugs.contains_key(f)).collect();
                let new: Vec<u32> = free.iter().rev().copied().take(reserve).collect();
                if !new.is_empty() {
                    self.ext.standby = new;
                    th.decisions.push((Level::Operational, msg("ai.reserve_standby", &[&names(c.groups, &self.ext.standby), &"~ai.standby.rebuilt"])));
                }
            }
        }
        plug_missions(c, &self.ext.plugs)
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
        let spread = || format!("{:.0}", brgs.iter().flat_map(|a| brgs.iter().map(move |b| angle(*a, *b))).fold(0.0, f64::max) / PI * 180.0);
        // Registry 26.35 (a): in a pincer, the axis with the most formations still outflanks on its
        // own (doctrine `maneuver_flank_axis`); the formations of the other axes fix from where they
        // come. Without it, or with one formation on each axis, nobody outflanks (lot M27).
        let axis: Vec<u32> = if !pincer { committed.clone() } else if d.maneuver_flank_axis { main_axis(&committed.iter().copied().filter(|f| c.groups.contains_key(f)).collect::<Vec<_>>(), &brgs) } else { Vec::new() };
        if m.offensive && d.maneuver_outflank && committed.len() >= 2 && pincer && axis.len() < 2 {
            th.decisions.push((Level::Operational, msg("ai.flank_pincer", &[&m.name, &spread()])));
        } else if m.offensive && d.maneuver_outflank && axis.len() >= 2 && let Some((sla, slo)) = centre(&gs(&axis)) {
            let point = flank_point(c, m, (sla, slo));
            // A main axis already at the objective converges like the others: the pincer of lot M27.
            if pincer && point.is_none() { th.decisions.push((Level::Operational, msg("ai.flank_pincer", &[&m.name, &spread()]))); }
            else if pincer { th.decisions.push((Level::Operational, msg("ai.flank_axis", &[&m.name, &spread(), &names(c.groups, &axis)]))); }
            match point {
                None if pincer => {}
                Some(((wla, wlo), side, el, er, why)) => {
                    // Registry 26.35: onto the nearest road (doctrine `maneuver_flank_roads`).
                    let road = if d.maneuver_flank_roads { on_road(c.view, (wla, wlo)) } else { None };
                    let (wla, wlo) = road.map_or((wla, wlo), |x| x.0);
                    let (_, b) = distance_bearing(sla, slo, m.zone.lat, m.zone.lon);
                    let lateral = |f: &u32| { let x = &c.groups[f]; let (dc, bc) = distance_bearing(sla, slo, x.lat, x.lon); dc * sin(bc - b) };
                    let mut order: Vec<(f64, u32)> = axis.iter().map(|f| (f64::from(side) * lateral(f), *f)).collect();
                    order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
                    let fix_n = (axis.len() / 2).max(1);
                    let flank: Vec<u32> = order.iter().take(axis.len() - fix_n).map(|x| x.1).collect();
                    op.fix = committed.iter().copied().filter(|f| !flank.contains(f)).collect();
                    let late = flank.iter().filter_map(|f| c.groups.get(f)).map(|x| dist(x.lat, x.lon, wla, wlo) / x.speed.max(1.0)).fold(0.0, f64::max);
                    op.deadline = Tick(t.0 + ((2.0 * late + 600.0) / TICK_S).round() as u64);
                    op.flank = flank;
                    op.waypoint = Some((wla, wlo));
                    op.side = side;
                    th.decisions.push((Level::Operational, msg("ai.flank", &[&m.name, &if side < 0 { "~ai.side.left" } else { "~ai.side.right" }, &km(m.zone.dist(wla, wlo)),
                        &f1(el), &f1(er), &names(c.groups, &op.flank), &names(c.groups, &op.fix)])));
                    if let Some((_, moved)) = road { th.decisions.push((Level::Operational, msg("ai.flank_road", &[&m.name, &format!("{moved:.0}")]))); }
                    // Registry 26.35 (e): why this flank when the picture shows both alike.
                    match why {
                        FlankWhy::Going(gl, gr) => th.decisions.push((Level::Operational, msg("ai.flank_going", &[&m.name, &if side < 0 { "~ai.side.left" } else { "~ai.side.right" }, &f2(gl), &f2(gr)]))),
                        FlankWhy::Default => th.decisions.push((Level::Operational, msg("ai.flank_default", &[&m.name]))),
                        FlankWhy::Enemy => {}
                    }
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

}

/// The first defended land zone of the phase (highest value) with a breach, and why; the zones
/// `plugged` already have their reserve. `sizes`, `withdrawn`: of the manoeuvre's state.
fn breach(c: &Ctx, sizes: &BTreeMap<u32, usize>, withdrawn: &BTreeMap<u32, Withdrawal>, plugged: &[u32]) -> Option<(u32, String)> {
    let mut def: Vec<&Sector> = c.sectors.iter().filter(|s| !s.offensive && s.domains & LAND != 0 && !plugged.contains(&s.objective)).collect();
    def.sort_by(|a, b| b.value.total_cmp(&a.value).then(a.objective.cmp(&b.objective)));
    let alive: BTreeMap<u32, usize> = c.view.formations().into_iter().map(|(f, _, us)| (f, us.len())).collect();
    for s in def {
        if enemy_near(c.sit, s.zone.lat, s.zone.lon, s.zone.radius).0 > 0.0 { return Some((s.objective, "~ai.breach.penetration".into())); }
        // Point 27.18: a threat before the breach: recent enemy land forces at the edge of the
        // zone stronger than the side's land forces in it.
        let theirs = enemy_near(c.sit, s.zone.lat, s.zone.lon, s.zone.radius + THREAT_MARGIN).0;
        if theirs > 0.0 && theirs > THREAT_RATIO * own_near(c.sit, s.zone.lat, s.zone.lon, s.zone.radius) { return Some((s.objective, "~ai.breach.threat".into())); }
        for (f, _) in c.garrison.iter().filter(|(_, o)| **o == s.objective) {
            let size = sizes.get(f).copied().unwrap_or(0);
            // A unit planned alone (point 27.23) is in no formation of the side.
            let now = alive.get(f).copied().or_else(|| c.groups.get(f).map(|g| g.units.len())).unwrap_or(0);
            if size > 0 && (now as f64) <= (1.0 - BREACH_LOSS) * size as f64 { return Some((s.objective, "~ai.breach.losses".into())); }
            let fell = withdrawn.contains_key(f) || c.tasks.get(&format!("def:{}:{f}", s.objective)).and_then(|id| c.missions.get(id))
                .is_some_and(|x| x.state == MissionState::Active && matches!(x.kind, MissionKind::GroundDelay { .. }) && x.legs.values().any(|l| l.stage == 3));
            if fell { return Some((s.objective, "~ai.breach.fallback".into())); }
        }
    }
    None
}

/// Missions of the formations holding a breach outside an operation.
fn plug_missions(c: &Ctx, plugs: &BTreeMap<u32, u32>) -> Vec<(String, MissionKind, Vec<UnitId>)> {
    plugs.iter().filter_map(|(f, o)| {
        let g = c.groups.get(f)?;
        let s = c.sectors.iter().find(|s| s.objective == *o)?;
        Some((format!("plug:{o}:{f}"), MissionKind::GroundDefend { zone: Zone { radius: s.zone.radius.min(3_000.0), ..s.zone } }, g.units.clone()))
    }).collect()
}

/// Registry 26.35 (a): two formations within this angle of each other, seen from the objective,
/// come by the same axis (rad, H: 45°).
pub const AXIS_SPREAD: f64 = 0.25 * PI;

/// The formations of the main axis of approach among `ids` (bearings `brgs` from the objective):
/// those within `AXIS_SPREAD` of the formation that has the most of them (the first in `ids`, the
/// nearest to the objective, on a tie).
fn main_axis(ids: &[u32], brgs: &[f64]) -> Vec<u32> {
    let mut best: Vec<u32> = Vec::new();
    for a in brgs {
        let v: Vec<u32> = ids.iter().zip(brgs).filter(|(_, b)| angle(*a, **b) <= AXIS_SPREAD).map(|(f, _)| *f).collect();
        if v.len() > best.len() { best = v; }
    }
    best
}

/// Whether a point is at sea or on a lake: water on the land cover map, or no cover known and a
/// water depth.
fn sea(view: &SideView, p: (f64, f64)) -> bool {
    use storm_core::ground::Cover;
    match view.cover(p.0, p.1) { Cover::Water => true, Cover::Unknown => view.water_depth(p.0, p.1).is_some(), _ => false }
}

/// Why a flank was chosen: the weaker enemy, the better going (left, right) when the enemy is
/// alike, by default (right).
#[derive(Clone, Copy, Debug, PartialEq)]
enum FlankWhy { Enemy, Going(f64, f64), Default }

/// Samples of the land cover along each leg of a flank's way (registry 26.35 (e), H).
const GOING_SAMPLES: usize = 8;

/// Registry 26.35: a sample of a flank's way within this distance of a road goes at the road's
/// speed (m, H); a flank waypoint within `ROAD_SNAP` of a road is moved onto it (m, H).
pub const ROAD_NEAR: f64 = 500.0;
pub const ROAD_SNAP: f64 = 2_000.0;

/// Mean share of the road speed kept (tracked) along s → w → objective, from the land cover (1
/// where unknown); with `roads` (doctrine `maneuver_flank_roads`), a sample near a road of the map
/// keeps the road's share when it is better (H).
fn going(view: &SideView, s: (f64, f64), w: (f64, f64), o: (f64, f64), roads: bool) -> f64 {
    let net = if roads { view.roads().filter(|n| !n.is_empty()) } else { None };
    let mut sum = 0.0;
    for (a, b) in [(s, w), (w, o)] {
        for k in 0..GOING_SAMPLES {
            let f = (k as f64 + 0.5) / GOING_SAMPLES as f64;
            let p = (a.0 + f * (b.0 - a.0), a.1 + f * (b.1 - a.1));
            let mut x = view.cover(p.0, p.1).factor(true);
            if let Some(n) = &net && let Some((sec, _)) = n.nearest_section(p.0, p.1, ROAD_NEAR) {
                x = x.max(n.data.sections[sec as usize].class.factor(true));
            }
            sum += x;
        }
    }
    sum / (2 * GOING_SAMPLES) as f64
}

/// Registry 26.35: the flank waypoint moved onto the nearest road of the map within `ROAD_SNAP`
/// (the formation reaches it on the road network), with the distance moved; unchanged otherwise.
fn on_road(view: &SideView, w: (f64, f64)) -> Option<((f64, f64), f64)> {
    let net = view.roads().filter(|n| !n.is_empty())?;
    let (sec, d) = net.nearest_section(w.0, w.1, ROAD_SNAP)?;
    Some((net.nearest_point(sec, w.0, w.1), d))
}

/// The flank waypoint for an attack on `m` from `s`: (point, side, enemy on the left, enemy on the
/// right, why), the side with the weaker enemy of the picture; when alike, the better going if
/// the doctrine asks for it, else the right; none at sea or when the force is already at the
/// objective.
#[allow(clippy::type_complexity)]
fn flank_point(c: &Ctx, m: &Sector, s: (f64, f64)) -> Option<((f64, f64), i8, f64, f64, FlankWhy)> {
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
    let tie = opts.len() == 2 && opts[0].0 == opts[1].0;
    if tie && c.tu.d.maneuver_flank_terrain {
        let o = (m.zone.lat, m.zone.lon);
        let roads = c.tu.d.maneuver_flank_roads;
        let gl = going(c.view, s, opts.iter().find(|x| x.1 < 0).expect("two sides").2, o, roads);
        let gr = going(c.view, s, opts.iter().find(|x| x.1 > 0).expect("two sides").2, o, roads);
        // Alike within 5 % (H): right, by default.
        if (gl - gr).abs() > 0.05 * gl.max(gr) {
            let side: i8 = if gl > gr { -1 } else { 1 };
            let w = opts.iter().find(|x| x.1 == side).expect("two sides").2;
            return Some((w, side, enemy[0], enemy[1], FlankWhy::Going(gl, gr)));
        }
        return opts.first().map(|(_, side, w)| (*w, *side, enemy[0], enemy[1], FlankWhy::Default));
    }
    let why = if tie { FlankWhy::Default } else { FlankWhy::Enemy };
    opts.first().map(|(_, side, w)| (*w, *side, enemy[0], enemy[1], why))
}
