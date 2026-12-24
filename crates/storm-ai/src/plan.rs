//! Theatre and operational levels (lots P8.5 and P8.6, E10 §2.1–2.2).
//!
//! **Theatre**: the objectives of the present phase become sectors; each is scored from the
//! situation map (value, estimated forces, threat) and the doctrine; the best of the options
//! compared becomes the main effort, the next the secondary effort, part of the free forces stays
//! in reserve. The plan is kept unless a new one scores clearly better (inertia of the profile),
//! and is reconsidered at once when the enemy grows sharply in a sector (surprise).
//!
//! **Operational**: the plan becomes missions by methods of the doctrine (hierarchical tasks):
//! hold a zone → defence (and forward delaying action) by the formations there, the reserve sent
//! in when the zone is threatened, air patrol above; take a zone → attack when the force ratio
//! allows, strikes on the enemy known there, suppression of its air defence and escort first;
//! deny a sea zone → surface or anti-submarine patrol. Each mission has a key; missions no longer
//! wanted are cancelled, missions failed or done are replaced while still wanted (repair).

use crate::doctrine::Tuning;
use crate::msg;
use crate::situation::{dist, dom_index, Situation};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use storm_core::engine::ai::{Level, SideView, Thought};
use storm_core::engine::missions::{ChainLink, LinkOn, MissionKind, MissionLinks, MissionRec, MissionState, ObjectiveKind, Zone, AIR_TRANSIT};
use storm_core::engine::strikes::{StrikePlanning, TAKEOFF_S};
use storm_core::engine::sense::{AIR, LAND, SUBSURFACE, SURFACE};
use storm_core::engine::{Command, Motion, Task, UnitId};
use storm_core::time::{Tick, TICK_S};

/// A sector: an objective of the present phase, where it lies, what it is worth.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sector { pub objective: u32, pub name: String, pub zone: Zone, pub value: f64, pub offensive: bool, pub domains: u8 }

/// The theatre plan in force.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub main: Option<u32>,
    pub secondary: Option<u32>,
    pub score: f64,
    pub phase: u32,
    /// When the main effort was chosen (lot M25: kept while the main effort stays the same).
    pub made: Tick,
    /// Enemy forces estimated in each sector when the plan was made (surprise detection).
    pub enemy: BTreeMap<u32, f64>,
}

/// Registry 26.37: marks, in `Staff::deferred`, an attack called off for wear (objective id with
/// this bit), to be resumed above the hold threshold (no new field: the save format is unchanged).
const ABORTED: u32 = 1 << 31;
/// Registry 26.37: an attack called off is resumed when the force ratio is back above the hold
/// threshold times this margin (H, decision of P of 13/12/2026: the offensive goes on, resuming as
/// the ratio rises again).
const RESUME_MARGIN: f64 = 1.1;

/// The planner's own state (saved with the commander).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Staff {
    pub plan: Plan,
    pub last_theatre: Option<Tick>,
    pub last_ops: Option<Tick>,
    /// Mission of each task key.
    pub tasks: BTreeMap<String, u32>,
    pub next_id: u32,
    /// Attacks put off for want of a force ratio (objective ids), logged once; an attack called
    /// off is also listed with the `ABORTED` bit (registry 26.37).
    pub deferred: BTreeSet<u32>,
    /// Garrisons: formations that stood in a defended zone when the commander took over, by
    /// formation, with the objective they hold. The other formations manoeuvre.
    pub garrison: Option<BTreeMap<u32, u32>>,
}

/// The side's sectors for its present phase.
pub fn sectors(view: &SideView) -> Vec<Sector> {
    let phase = view.phase();
    view.objectives().into_iter().filter(|o| o.phase == phase).filter_map(|o| {
        let (zone, offensive, domains) = match &o.kind {
            ObjectiveKind::Hold { zone } => (*zone, false, LAND),
            ObjectiveKind::Take { zone } => (*zone, true, LAND),
            ObjectiveKind::Deny { zone, domains } | ObjectiveKind::DenyAtMost { zone, domains, .. } => (*zone, false, *domains),
            // Point 27.24: a zone to clear at sea is a surface one, on land a land one (both
            // when the side has no map of the place); formations were sent to sea zones.
            ObjectiveKind::Destroy { zone, .. } | ObjectiveKind::Neutralize { zone, .. } => (*zone, true, destroy_domains(view, zone)),
            // Point 27.24: the domains of the units protected (a patrol at sea only for ships).
            ObjectiveKind::Protect { units } => {
                let alive: Vec<_> = units.iter().filter_map(|id| view.unit(*id)).collect();
                if alive.is_empty() { return None; }
                let n = alive.len() as f64;
                let domains = alive.iter().fold(0u8, |a, u| a | view.domain(u));
                (Zone { lat: alive.iter().map(|u| u.lat).sum::<f64>() / n, lon: alive.iter().map(|u| u.lon).sum::<f64>() / n, radius: 20_000.0 }, false, domains)
            }
            ObjectiveKind::Endure { .. } => return None,
        };
        Some(Sector { objective: o.id, name: o.name.clone(), zone, value: o.value, offensive, domains })
    }).collect()
}

/// Point 27.24: domains of a zone to clear of enemies, from the land cover map at its centre:
/// surface at sea, land ashore, both without a map there (the depths alone do not tell: the
/// acoustic profiles have a default everywhere).
fn destroy_domains(view: &SideView, z: &Zone) -> u8 {
    use storm_core::ground::Cover;
    match view.cover(z.lat, z.lon) { Cover::Water => SURFACE, Cover::Unknown => SURFACE | LAND, _ => LAND }
}

/// Point 27.23: an enemy counts as an air defence for the suppression (SEAD) when it is not an
/// aircraft and its weapons (identified, or assumed for its domain: 8 km for an unidentified
/// ground unit, 40 km for a ship) reach aircraft at least this far (m, H): not the guns, nor the
/// memory of a fighter (which opened a suppression with no air defence known).
pub const SEAD_MIN_REACH: f64 = 5_000.0;

/// The zone of a sector grown to take in what threatens it.
fn around(z: &Zone) -> Zone { Zone { radius: z.radius + 20_000.0, ..*z } }

fn score(s: &Sector, sit: &Situation, tu: &Tuning) -> f64 {
    let (ours, theirs) = sit.forces(&around(&s.zone));
    if s.offensive { s.value * tu.offence * (1.0 + ours) / (1.0 + theirs) } else { s.value * (theirs + 0.5) / (ours + 1.0) / tu.offence }
}

fn secs(t: Tick) -> f64 { t.0 as f64 * TICK_S }

/// Point 27.24: whether the side keeps its patrols, early warning and tanker racetracks
/// continuously: its own setting (scenario, player) when it has one, else the doctrine's.
fn continuous(view: &SideView, tu: &Tuning) -> bool {
    match view.air_logistics_code(storm_core::engine::airlog::RELIEF) { 1 => true, 2 => false, _ => tu.d.continuous_cap }
}

/// Point 27.23: planning number of a ground unit in no formation (its id with this bit), planned
/// as a formation of its own.
pub const LONE_GROUP: u32 = 1 << 31;

/// Point 27.25: a defended zone gets its air patrol when an enemy aircraft or a ship able to
/// strike is known within this distance of it (m).
pub const CAP_THREAT_RADIUS: f64 = 300_000.0;
/// Registry 7.3: enemy aircraft within this distance of a patrol's zone threaten it (m, H).
pub const SUPPORT_THREAT: f64 = 50_000.0;

/// Most long-range launchers the AI puts in one strike (series 1, point 7.15).
const LAUNCHERS_MAX: usize = 4;

/// What kind of unit a friend is for planning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role { Fighter, Striker, Recon, Ship, Ground, Other, Tanker, Aew }

/// Point 7.4 (IA2.4): tankers and early warning aircraft are kept for their own missions.
/// Lot M22: ships carrying fuel cargo (replenishment) and unarmed ships (transports) are kept out
/// of the sea patrols, for the naval tasks.
fn role_v(view: &SideView, f: &crate::situation::Friend, motion: Motion) -> Role {
    // Registry 26.28 (b): a fighter whose radar reaches as far as an early warning one (Su-35S)
    // stays a fighter when it carries weapons (the A-50 carries none).
    if view.is_tanker(f.id) { Role::Tanker } else if view.is_aew(f.id) && f.reach == [0.0; 4] { Role::Aew }
    else if matches!(motion, Motion::Sea(_)) && (view.ras_cargo(f.id).is_some() || f.reach == [0.0; 4]) { Role::Other }
    else { role(f, motion, view.sees_ground(f.id)) }
}

fn role(f: &crate::situation::Friend, motion: Motion, eyes: bool) -> Role {
    match motion {
        Motion::Air(_) if f.reach[1] > 0.0 || f.reach[2] > 0.0 => Role::Striker,
        Motion::Air(_) if f.reach[0] > 0.0 => Role::Fighter,
        Motion::Air(_) if eyes => Role::Recon,
        Motion::Sea(_) => Role::Ship,
        Motion::Ground(_) => Role::Ground,
        Motion::Kinematic if f.domain == SURFACE => Role::Ship,
        _ => Role::Other,
    }
}

impl Staff {
    /// Point 7.13 (`crate::tanker`): racetracks where the patrols and strikes wanted lack fuel,
    /// sized by their need (relief included), out of the known air defences, protected when
    /// threatened from the air. Pushed to `want` with their reasons in `why`.
    #[allow(clippy::too_many_arguments)]
    fn plan_tankers<'a>(&self, view: &SideView, sit: &Situation, tu: &Tuning, own: &BTreeMap<UnitId, storm_core::engine::Unit>,
                        missions: &BTreeMap<u32, &MissionRec>, free: &BTreeSet<UnitId>, home: (f64, f64),
                        want: &mut Vec<(String, MissionKind, Vec<UnitId>, usize)>, why: &mut BTreeMap<String, Vec<(&'a str, Vec<String>)>>) {
        use crate::tanker as tk;
        let tankers: Vec<UnitId> = own.keys().copied().filter(|id| view.is_tanker(*id)).collect();
        let capacity = tk::capacity(view, &tankers);
        if capacity <= 0.0 { return; }
        let friends: BTreeMap<UnitId, crate::situation::Friend> = sit.friends.iter().map(|f| (f.id, *f)).collect();
        // Aircraft of each mission wanted: those of the mission when it runs, else those it would get.
        let mut needs: Vec<tk::Need> = Vec::new();
        let mut kinds: BTreeMap<String, MissionKind> = BTreeMap::new();
        for (key, kind, _, _) in want.iter() { kinds.insert(key.clone(), *kind); }
        for (key, kind, _, size) in want.iter() {
            let (role, k) = match kind {
                MissionKind::AirPatrol { .. } => (Role::Fighter, *kind),
                MissionKind::Strike { .. } | MissionKind::Sead { .. } if !key.starts_with("lr:") => (Role::Striker, *kind),
                // An escort flies its strike's mission.
                MissionKind::Escort { .. } => match kinds.get(&format!("strk:{}", &key[4..])) { Some(k) => (Role::Fighter, *k), None => continue },
                _ => continue,
            };
            let running: Vec<storm_core::engine::Unit> = self.tasks.get(key).and_then(|m| missions.get(m))
                .filter(|m| matches!(m.state, MissionState::Active | MissionState::Waiting))
                .map(|m| m.legs.keys().filter_map(|u| own.get(u)).copied().collect()).unwrap_or_default();
            let units: Vec<storm_core::engine::Unit> = if !running.is_empty() { running } else {
                let Some(z) = k.zone() else { continue };
                let mut c: Vec<(f64, UnitId)> = free.iter().filter_map(|id| friends.get(id)).filter(|f| role_v(view, f, own[&f.id].motion) == role)
                    .map(|f| (z.dist(f.lat, f.lon), f.id)).collect();
                c.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                c.into_iter().take(*size).map(|x| own[&x.1]).collect()
            };
            if let Some(n) = tk::need(view, key, &k, &units, *size, home) { needs.push(n); }
        }
        if needs.is_empty() { return; }
        let tracks = tk::tracks(needs, sit, home, capacity, continuous(view, tu));
        // Tankers free for the racetracks: not in another of the side's missions.
        let ours: BTreeSet<u32> = self.tasks.values().copied().collect();
        let mut left = tankers.iter().filter(|id| view.mission_of(**id).is_none_or(|m| ours.contains(&m))).count();
        let patrols: Vec<(String, Zone)> = want.iter().filter(|w| matches!(w.1, MissionKind::AirPatrol { .. })).filter_map(|w| w.1.zone().map(|z| (w.0.clone(), z)))
            .chain(missions.values().filter(|m| m.state == MissionState::Active && !ours.contains(&m.id)).filter_map(|m| match m.kind {
                MissionKind::AirPatrol { zone, .. } => Some((m.name.clone(), zone)), _ => None })).collect();
        let km = |x: f64| format!("{:.0}", x / 1000.0);
        let kg = |x: f64| format!("{x:.0}");
        let sector = |key: &str| -> String { key.split(':').nth(1).and_then(|o| o.parse::<u32>().ok()).and_then(|o| view.objectives().into_iter().find(|x| x.id == o).map(|x| x.name.clone())).unwrap_or_else(|| key.to_string()) };
        let mut extra: Vec<(String, MissionKind, Vec<UnitId>, usize)> = Vec::new();
        for t in &tracks {
            let lead = t.lead();
            let obj = lead.key.split(':').nth(1).unwrap_or("0").to_string();
            let key = format!("aar:{obj}");
            let z = t.zone();
            let size = t.size.min(left.max(1));
            let mut lines: Vec<(&'a str, Vec<String>)> = Vec::new();
            lines.push(("ai.aar_need", vec![t.needs.len().to_string(), sector(&lead.key), kg(t.kg), t.needs.iter().map(|n| n.aircraft).sum::<usize>().to_string(),
                                            kg(lead.per_aircraft), kg(lead.tanks), t.station.to_string(), kg(capacity), t.size.to_string(), km(z.dist(home.0, home.1))]));
            if t.size > size { lines.push(("ai.aar_short", vec![t.size.to_string(), size.to_string()])); }
            if t.pulled > 0.0 { lines.push(("ai.aar_pulled", vec![km(t.pulled), km(t.sam)])); }
            if tu.d.tanker_protect && let Some(d) = tk::air_threat(sit, t.centre) {
                match patrols.iter().find(|(_, pz)| tk::covers(pz, t.centre)) {
                    Some((k, _)) => lines.push(("ai.aar_covered", vec![km(d), if k.starts_with("cap:") { sector(k) } else { k.clone() }])),
                    None => {
                        lines.push(("ai.aar_protect", vec![km(d)]));
                        let ck = format!("aarcap:{obj}");
                        why.entry(ck.clone()).or_default().push(("ai.aar_protect_cap", vec![sector(&lead.key), km(d)]));
                        extra.push((ck, MissionKind::AirPatrol { zone: Zone { radius: tk::COVER_RADIUS, ..z }, alt: tu.d.cap_alt }, Vec::new(), tu.d.tanker_escort_size));
                    }
                }
            }
            left = left.saturating_sub(size);
            why.entry(key.clone()).or_default().extend(lines);
            want.push((key, MissionKind::Tanker { zone: z, alt: tu.d.tanker_alt }, Vec::new(), size));
        }
        want.extend(extra);
    }

    /// Registry 7.3: a patrol of the side under way outnumbered by the enemy aircraft seen over it
    /// gets one aircraft (airborne, the nearest to it) from the nearest other patrol within
    /// `mutual_support_km` that is not threatened and keeps at least one; once per patrol and
    /// cycle, in the order of the commander's tasks; `taken`: aircraft given a mission this cycle.
    fn mutual_support(&self, sit: &Situation, tu: &Tuning, own: &BTreeMap<UnitId, storm_core::engine::Unit>,
                      missions: &BTreeMap<u32, &MissionRec>, taken: &mut BTreeSet<UnitId>, th: &mut Thought) {
        let pats: Vec<(&MissionRec, Zone)> = self.tasks.iter().filter(|(k, _)| k.starts_with("cap:") || k.starts_with("aarcap:"))
            .filter_map(|(_, id)| missions.get(id).copied()).filter(|m| m.state == MissionState::Active && !th.cancel.contains(&m.id))
            .filter_map(|m| match m.kind { MissionKind::AirPatrol { zone, .. } => Some((m, zone)), _ => None }).collect();
        let threat = |z: &Zone| sit.enemies.iter().filter(|(e, _, _)| e.domain == AIR && e.live && z.dist(e.lat, e.lon) <= z.radius + SUPPORT_THREAT).count();
        // Aircraft received this cycle by each patrol (those given are in `taken`).
        let mut got: BTreeMap<u32, usize> = BTreeMap::new();
        let flying = |u: &UnitId| own.get(u).is_some_and(|x| matches!(x.motion, Motion::Air(_)) && !matches!(x.task, Task::Grounded { .. } | Task::ReturnToBase));
        let count = |m: &MissionRec, got: &BTreeMap<u32, usize>, taken: &BTreeSet<UnitId>| m.legs.keys().filter(|u| own.contains_key(u) && !taken.contains(u)).count() + got.get(&m.id).copied().unwrap_or(0);
        for (m, z) in &pats {
            let n = threat(z);
            let mine = count(m, &got, taken);
            if n == 0 || mine >= n { continue; }
            let helper = pats.iter().filter(|(h, hz)| h.id != m.id && threat(hz) == 0 && z.dist(hz.lat, hz.lon) <= tu.d.mutual_support_km * 1000.0 && count(h, &got, taken) >= 2)
                .min_by(|a, b| z.dist(a.1.lat, a.1.lon).total_cmp(&z.dist(b.1.lat, b.1.lon)).then(a.0.id.cmp(&b.0.id)));
            let Some((h, hz)) = helper else { continue };
            let pick = h.legs.keys().copied().filter(|u| flying(u) && !taken.contains(u))
                .min_by(|a, b| z.dist(own[a].lat, own[a].lon).total_cmp(&z.dist(own[b].lat, own[b].lon)).then(a.cmp(b)));
            let Some(u) = pick else { continue };
            th.orders.push(Command::AssignMission { unit: u, mission: m.id });
            taken.insert(u);
            *got.entry(m.id).or_default() += 1;
            th.decisions.push((Level::Operational, msg("ai.mutual_support", &[&m.name, &n, &mine, &h.name, &format!("{:.0}", z.dist(hz.lat, hz.lon) / 1000.0)])));
        }
    }

    /// One call of the commander: theatre when due, then operational when due.
    /// `reserved`: units the commander keeps for its naval tasks (lot M22), out of the missions.
    pub fn think(&mut self, view: &SideView, sit: &Situation, tu: &Tuning, reserved: &BTreeSet<UnitId>, man: &mut crate::maneuver::ManeuverAi, th: &mut Thought) {
        let t = view.tick();
        let secs_since = |x: Option<Tick>| x.map_or(f64::INFINITY, |x| secs(Tick(t.0.saturating_sub(x.0))));
        let sectors = sectors(view);
        // Surprise: the enemy has grown sharply in a sector since the plan was made.
        let surprise = sectors.iter().find(|s| {
            let now = sit.forces(&around(&s.zone)).1;
            let then = self.plan.enemy.get(&s.objective).copied().unwrap_or(0.0);
            now >= then + 1.0 && now >= 1.5 * then.max(0.5)
        }).map(|s| s.name.clone());
        let phase_changed = self.plan.phase != view.phase();
        // Point 7.8: how soon a surprise reopens the plan depends on the level.
        let surprise = surprise.filter(|_| self.last_theatre.is_some() && secs_since(self.last_theatre) >= tu.surprise_s);
        if secs_since(self.last_theatre) >= tu.theatre_s || phase_changed || surprise.is_some() {
            self.theatre(view, sit, tu, &sectors, surprise, th);
            self.last_theatre = Some(t);
            self.last_ops = None;
        }
        if secs_since(self.last_ops) >= tu.ops_s {
            self.operations(view, sit, tu, &sectors, reserved, man, th);
            self.last_ops = Some(t);
        }
    }

    fn theatre(&mut self, view: &SideView, sit: &Situation, tu: &Tuning, sectors: &[Sector], surprise: Option<String>, th: &mut Thought) {
        let t = view.tick();
        let enemy: BTreeMap<u32, f64> = sectors.iter().map(|s| (s.objective, sit.forces(&around(&s.zone)).1)).collect();
        if sectors.is_empty() {
            if self.plan.main.is_some() { th.decisions.push((Level::Theatre, msg("ai.no_objective", &[]))); }
            self.plan = Plan { phase: view.phase(), made: t, enemy, ..Plan::default() };
            return;
        }
        // Options: the first objectives of the phase (all for an expert).
        let mut opts: Vec<(f64, &Sector)> = sectors.iter().take(tu.options).map(|s| (score(s, sit, tu), s)).collect();
        opts.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.objective.cmp(&b.1.objective)));
        let (best_score, best) = opts[0];
        let current = self.plan.main.and_then(|m| opts.iter().find(|(_, s)| s.objective == m)).copied();
        // Lot M25 (point 7.9): a main effort is kept at least `effort_dwell_min` (doctrine, H) after
        // it was chosen, within the same phase; the picture filling up in the first hours made the
        // Russian commander change it six times in 80 min, each change recasting every mission.
        let young = secs(Tick(t.0.saturating_sub(self.plan.made.0))) < tu.d.effort_dwell_min * 60.0;
        let keep = matches!(current, Some((cs, cur)) if cur.objective != best.objective && (best_score < cs * (1.0 + tu.inertia) || young) && self.plan.phase == view.phase());
        let (main_score, main) = if keep { current.expect("matched") } else { (best_score, best) };
        let secondary = opts.iter().find(|(_, s)| s.objective != main.objective).map(|(_, s)| s.objective);
        let (ours, theirs) = sit.forces(&around(&main.zone));
        // A surprise is told by the "_surprise" form of the message, with the sector as last argument.
        let (sfx, at) = match &surprise { Some(n) => ("_surprise", n.clone()), None => ("", String::new()) };
        let f1 = |x: f64| format!("{x:.1}");
        let text = if self.plan.main != Some(main.objective) {
            match self.plan.main.and_then(|m| sectors.iter().find(|s| s.objective == m)) {
                Some(old) => msg(&format!("ai.effort_change{sfx}"), &[&old.name, &main.name, &f1(ours), &f1(theirs), &f1(main_score), &f1(current.map_or(0.0, |c| c.0)), &at]),
                None => msg(&format!("ai.effort_main{sfx}"), &[&main.name, &if main.offensive { "~ai.offensive" } else { "~ai.defensive" }, &f1(ours), &f1(theirs), &at]),
            }
        } else if keep {
            msg("ai.effort_kept_despite", &[&main.name, &best.name, &f1(main_score), &f1(best_score)])
        } else {
            msg(&format!("ai.effort_kept{sfx}"), &[&main.name, &at])
        };
        // Point 27.23: every review of the plan is logged, "effort kept" included (it was never written).
        th.decisions.push((Level::Theatre, text));
        // `made`: when the main effort was chosen (kept while it stays the same).
        let made = if self.plan.main == Some(main.objective) && self.plan.phase == view.phase() { self.plan.made } else { t };
        self.plan = Plan { main: Some(main.objective), secondary, score: main_score, phase: view.phase(), made, enemy };
    }

    #[allow(clippy::too_many_arguments)]
    fn operations(&mut self, view: &SideView, sit: &Situation, tu: &Tuning, sectors: &[Sector], reserved: &BTreeSet<UnitId>, man: &mut crate::maneuver::ManeuverAi, th: &mut Thought) {
        let side = view.side();
        let own: BTreeMap<UnitId, storm_core::engine::Unit> = view.own().into_iter().map(|u| (u.id, u)).collect();
        let friends: BTreeMap<UnitId, crate::situation::Friend> = sit.friends.iter().map(|f| (f.id, *f)).collect();
        let missions: BTreeMap<u32, &storm_core::engine::missions::MissionRec> = view.missions().into_iter().map(|m| (m.id, m)).collect();
        let ours: BTreeSet<u32> = self.tasks.values().copied().collect();
        // Units the commander may use: alive, in none of the scenario's missions.
        let mut free: BTreeSet<UnitId> = own.keys().copied().filter(|id| view.mission_of(*id).is_none_or(|m| ours.contains(&m))).collect();
        // Units already in our active missions stay there, and those held for our waiting ones
        // (point 7.4: held by design until their trigger fires).
        let mut busy: BTreeSet<UnitId> = BTreeSet::new();
        for mid in self.tasks.values() {
            if let Some(m) = missions.get(mid) && matches!(m.state, MissionState::Active | MissionState::Waiting) { busy.extend(m.legs.keys().copied()); }
        }
        free.retain(|id| !busy.contains(id) && !reserved.contains(id));
        let main = self.plan.main.and_then(|m| sectors.iter().find(|s| s.objective == m));
        let mut want: Vec<(String, MissionKind, Vec<UnitId>, usize)> = Vec::new();

        // ---- Ground: garrisons defend their zone, the free formations go to the main effort.
        let all_formations = view.formations();
        let mut formations: Vec<(u32, String, Vec<UnitId>)> = all_formations.iter()
            .filter(|(_, _, us)| us.iter().all(|id| free.contains(id) || busy.contains(id))).cloned().collect();
        // Point 27.23: a ground unit in no formation is planned as a formation of its own (it got
        // no mission); fixed units and support units (artillery, long-range launchers, air
        // defence: `crate::artillery` and the strikes use them) stay out.
        let grouped: BTreeSet<UnitId> = all_formations.iter().flat_map(|(_, _, us)| us.iter().copied()).collect();
        for u in own.values() {
            if !matches!(u.motion, Motion::Ground(_)) || u.max_speed <= 0.0 || grouped.contains(&u.id) || !(free.contains(&u.id) || busy.contains(&u.id)) { continue; }
            if friends.get(&u.id).is_none_or(|f| crate::maneuver::is_support(f.reach)) { continue; }
            formations.push((LONE_GROUP | u.id.0, format!("#{}", u.id.0), vec![u.id]));
        }
        let centre = |us: &[UnitId]| { let n = us.len() as f64; (us.iter().map(|i| own[i].lat).sum::<f64>() / n, us.iter().map(|i| own[i].lon).sum::<f64>() / n) };
        let mut loose: Vec<(f64, u32, Vec<UnitId>)> = Vec::new();
        if self.garrison.is_none() {
            let mut g = BTreeMap::new();
            for (fi, _, us) in &formations {
                let (la, lo) = centre(us);
                let home = sectors.iter().filter(|s| !s.offensive && s.domains & LAND != 0 && s.zone.dist(la, lo) <= s.zone.radius + 5_000.0)
                    .min_by(|a, b| a.zone.dist(la, lo).total_cmp(&b.zone.dist(la, lo)).then(a.objective.cmp(&b.objective)));
                if let Some(s) = home { g.insert(*fi, s.objective); }
            }
            self.garrison = Some(g);
        }
        let garrison = self.garrison.clone().unwrap_or_default();
        // Lot M27 (point 7.6): the manoeuvre's formations, and those falling back (out of the plan).
        let maneuver = crate::maneuver::enabled(tu);
        let groups: BTreeMap<u32, crate::maneuver::Group> = formations.iter().map(|(fi, name, us)| {
            let (la, lo) = centre(us);
            let power = us.iter().filter_map(|i| friends.get(i)).map(|f| f.power).fold(0.0, |a, b| a + b);
            let speed = us.iter().map(|i| own[i].max_speed).fold(f64::INFINITY, f64::min);
            let support = us.iter().filter_map(|i| friends.get(i)).any(|f| crate::maneuver::is_support(f.reach));
            (*fi, crate::maneuver::Group { id: *fi, name: name.clone(), units: us.clone(), lat: la, lon: lo, power, speed, support })
        }).collect();
        let withdrawn = if maneuver {
            man.note(&groups);
            man.withdrawals(view, sit, tu, sectors, &groups, th)
        } else { BTreeMap::new() };
        for (fi, z) in &withdrawn {
            want.push((format!("wdr:{fi}"), MissionKind::GroundDefend { zone: *z }, groups[fi].units.clone(), groups[fi].units.len()));
        }
        for (fi, _, us) in &formations {
            if withdrawn.contains_key(fi) { continue; }
            let (la, lo) = centre(us);
            match garrison.get(fi).and_then(|o| sectors.iter().find(|s| s.objective == *o)) {
                Some(s) => {
                    // Forward delaying action of the doctrine, by the first garrison of a threatened sector.
                    let threatened = sit.forces(&around(&s.zone)).1 > 0.0;
                    let first = garrison.iter().find(|(_, o)| **o == s.objective).map(|(f, _)| *f) == Some(*fi);
                    let kind = match sit.enemies.iter().filter(|(e, _, _)| e.domain == LAND).min_by(|a, b| s.zone.dist(a.0.lat, a.0.lon).total_cmp(&s.zone.dist(b.0.lat, b.0.lon))) {
                        Some((e, _, _)) if tu.d.delay_ahead_km > 0.0 && threatened && first && garrison.values().filter(|o| **o == s.objective).count() > 1 => {
                            let (d, brg) = storm_core::engine::motion::distance_bearing(s.zone.lat, s.zone.lon, e.lat, e.lon);
                            let (la2, lo2) = storm_core::engine::motion::move_by(s.zone.lat, s.zone.lon, brg, (tu.d.delay_ahead_km * 1000.0).min(d * 0.5));
                            MissionKind::GroundDelay { zone: Zone { lat: la2, lon: lo2, radius: 1_500.0 }, fallback: (s.zone.lat, s.zone.lon) }
                        }
                        _ => MissionKind::GroundDefend { zone: Zone { radius: s.zone.radius.min(3_000.0), ..s.zone } },
                    };
                    want.push((format!("def:{}:{fi}", s.objective), kind, us.clone(), us.len()));
                }
                None => loose.push((main.map_or(0.0, |m| m.zone.dist(la, lo)), *fi, us.clone())),
            }
        }
        loose.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        // Registry 26.35 (c): formations holding a breach outside an operation stay there; the
        // others (support formations aside) are the manoeuvre's.
        let plugged = man.plugged();
        let ids: Vec<u32> = loose.iter().map(|x| x.1).filter(|f| !groups[f].support && !plugged.contains(f)).collect();
        let k = ids.len();
        let man_reserve = if k >= 2 { ((k as f64) * tu.reserve).round().max(if tu.reserve >= 0.2 { 1.0 } else { 0.0 }) as usize } else { 0 };
        let ctx = crate::maneuver::Ctx { view, sit, tu, sectors, groups: &groups, garrison: &garrison, missions: &missions, tasks: &self.tasks };
        let mut standby: Option<&str> = None;
        if let Some(m) = main.filter(|m| m.domains & LAND != 0) {
            let n = loose.len();
            let reserve = if n >= 2 { ((n as f64) * tu.reserve).round().max(if tu.reserve >= 0.2 { 1.0 } else { 0.0 }) as usize } else { 0 };
            // Registry 26.37 (decisions of P of 12 and 13/12/2026, option 2): the enemy weighed
            // against the attack is its land forces in the zone of the objective (its radius, plus
            // the uncertainty of each estimate), no longer everything within 20 km more (aircraft
            // and long-range weapons around it made the attack stop on its way). Our side keeps the
            // wider count.
            let ours_m = sit.forces(&around(&m.zone)).0;
            let theirs_m = sit.land_forces(&m.zone);
            let commit_power: f64 = loose.iter().take(n - reserve).flat_map(|(_, _, us)| us.iter()).filter_map(|i| friends.get(i)).map(|f| f.power).fold(0.0, |a, b| a + b);
            // Lot M25 (point 7.9): an attack under way is kept while the ratio stays above the
            // doctrine's share of the ratio required to launch it (`attack_hold_share`, H); before,
            // the first estimate (picture still empty) launched it and the next one cancelled it.
            let ratio = (ours_m + commit_power) / theirs_m.max(0.5);
            // Lot M27: the flank, pause and exploitation missions of an operation are part of the attack.
            let engaged = m.offensive && self.tasks.keys().any(|k| ["eff:", "flk:", "hold:"].iter().any(|p| k.starts_with(&format!("{p}{}:", m.objective))));
            // Registry 26.37 (decision of P of 13/12/2026): an attack called off for wear is
            // resumed as soon as the ratio is back above the hold threshold by `RESUME_MARGIN` (H),
            // not only when it reaches the ratio required to launch a new one (the offensive stopped
            // for good at 0.62 for 0.63). The margin keeps it from stopping again at the next cycle.
            let aborted = self.deferred.contains(&(m.objective | ABORTED));
            let hold = tu.attack_ratio * tu.d.attack_hold_share;
            let need = if engaged { hold } else if aborted { (hold * RESUME_MARGIN).min(tu.attack_ratio) } else { tu.attack_ratio };
            let go = !m.offensive || ratio >= need;
            if go && aborted {
                self.deferred.remove(&(m.objective | ABORTED));
                th.decisions.push((Level::Operational, msg("ai.attack_resumed", &[&m.name, &format!("{ratio:.2}"), &format!("{need:.2}")])));
            }
            if go && maneuver {
                self.deferred.remove(&m.objective);
                // Support formations stay where they are, out of the manoeuvre (and of its reserve).
                for (key, kind, us) in man.ground(&ctx, m, &ids, man_reserve, th) { let n = us.len(); want.push((key, kind, us, n)); }
            } else if go {
                self.deferred.remove(&m.objective);
                for (_, fi, us) in loose.iter().take(n - reserve) {
                    // Lot M25 (point 7.9): a formation already in the zone of the attack holds it; an
                    // attack mission given to it ended at once (all its units in the zone) and was
                    // given again at the next cycle (1 170 attacks ended in 2 h of tempete-baltique).
                    let (la, lo) = centre(us);
                    let there = m.zone.dist(la, lo) <= m.zone.radius;
                    let kind = if m.offensive && !there { MissionKind::GroundAttack { zone: m.zone } } else { MissionKind::GroundDefend { zone: Zone { radius: m.zone.radius.min(3_000.0), ..m.zone } } };
                    want.push((format!("eff:{}:{fi}", m.objective), kind, us.clone(), us.len()));
                }
            } else if engaged {
                man.end();
                self.deferred.insert(m.objective);
                self.deferred.insert(m.objective | ABORTED);
                th.decisions.push((Level::Operational, msg("ai.attack_aborted", &[&m.name, &format!("{ratio:.2}"), &format!("{need:.2}")])));
                standby = Some("~ai.standby.deferred");
            } else {
                if self.deferred.insert(m.objective) {
                    th.decisions.push((Level::Operational, msg("ai.attack_deferred", &[&m.name, &format!("{ratio:.1}"), &format!("{:.1}", tu.attack_ratio)])));
                }
                standby = Some("~ai.standby.deferred");
            }
        } else {
            man.end();
            standby = Some(if main.is_some() { "~ai.standby.not_ground" } else { "~ai.standby.no_effort" });
        }
        // Registry 26.35 (c), 26.44: a reserve held and breaches plugged without a ground operation.
        if let Some(why) = standby.filter(|_| maneuver) {
            for (key, kind, us) in man.standby(&ctx, &ids, man_reserve, why, th) { let n = us.len(); want.push((key, kind, us, n)); }
        }

        // ---- Air.
        // A drone that would lose its satellites over the zone is kept out of the mission (lot P11.5, end).
        let pick = |pool: &BTreeSet<UnitId>, r: Role, z: &Zone, n: usize, taken: &BTreeSet<UnitId>, no_drones: bool| -> Vec<UnitId> {
            // Lot P11.6.h: a drone whose satellite link is cut gets no mission. Registry 26.28: nor an
            // aircraft at its bingo fuel (the mission ended at once and was given again, ten
            // reconnaissance missions in 20 min to the same Orlan-10).
            let mut c: Vec<(f64, UnitId)> = pool.iter().filter(|id| !taken.contains(id) && !(no_drones && view.gnss_drone(**id)) && !view.sat_cut(**id) && !view.at_bingo(**id)).filter_map(|id| {
                let f = friends.get(id)?;
                (role_v(view, f, own[id].motion) == r && !matches!(own[id].task, Task::ReturnToBase)).then(|| (z.dist(f.lat, f.lon), *id))
            }).collect();
            c.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            c.into_iter().take(n).map(|x| x.1).collect()
        };
        let enemy_air = sit.enemies.iter().any(|(e, _, _)| e.domain == AIR);
        if let Some(m) = main {
            want.push((format!("cap:{}", m.objective), MissionKind::AirPatrol { zone: Zone { radius: m.zone.radius.max(30_000.0), ..m.zone }, alt: tu.d.cap_alt }, Vec::new(), tu.d.cap_size));
            let targets = sit.enemies_in(&around(&m.zone), m.domains & (SURFACE | LAND));
            // A complete plan waits until its escort can fly.
            let fighters = free.iter().filter_map(|i| friends.get(i)).filter(|f| role_v(view, f, own[&f.id].motion) == Role::Fighter).count();
            let escort_ready = !(tu.d.escort_strikes && enemy_air) || fighters >= tu.d.cap_size + tu.d.escort_size || self.tasks.contains_key(&format!("esc:{}", m.objective));
            if !targets.is_empty() && (escort_ready || !tu.complete_plans) {
                let air_def = sit.air_defences(m.zone.lat, m.zone.lon, SEAD_MIN_REACH) > 0;
                if tu.d.sead_first && air_def { want.push((format!("sead:{}", m.objective), MissionKind::Sead { zone: around(&m.zone), alt: tu.d.strike_alt }, Vec::new(), tu.d.sead_size)); }
                want.push((format!("strk:{}", m.objective), MissionKind::Strike { zone: around(&m.zone), domains: m.domains & (SURFACE | LAND), alt: tu.d.strike_alt }, Vec::new(), tu.d.strike_size));
                // Series 1 (point 7.15): the free ships, submarines and ground launchers whose
                // long-range weapons reach the sector join the strike, firing from where they are.
                if tu.d.launcher_strikes {
                    let doms = m.domains & (SURFACE | LAND);
                    let z = around(&m.zone);
                    let mut lr: Vec<(f64, UnitId)> = free.iter().filter(|id| !matches!(own[id].motion, Motion::Air(_))).filter_map(|id| {
                        let r = view.strike_reach(*id, doms);
                        let d = z.dist(own[id].lat, own[id].lon);
                        (r > 0.0 && d <= r).then_some((d, *id))
                    }).collect();
                    lr.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                    let units: Vec<UnitId> = lr.into_iter().take(LAUNCHERS_MAX).map(|x| x.1).collect();
                    if !units.is_empty() { let n = units.len(); want.push((format!("lr:{}", m.objective), MissionKind::Strike { zone: z, domains: doms, alt: tu.d.strike_alt }, units, n)); }
                }
                if tu.d.escort_strikes && enemy_air { want.push((format!("esc:{}", m.objective), MissionKind::Escort { lead: 0 }, Vec::new(), tu.d.escort_size)); }
            }
        }
        // ---- Registry 26.28 (b), decision of P of 13/12/2026: close air support. Attack aircraft and
        // helicopters stayed on the ground for the whole scenario (the strike of the main effort
        // waits for an escort, and only it existed): each land sector with enemy ground forces
        // located in it and around it gets a strike of its own, without an escort (low and near
        // the own lines), unless the sector already has its strike.
        for s in sectors.iter().filter(|s| s.domains & LAND != 0) {
            if want.iter().any(|w| w.0 == format!("strk:{}", s.objective)) { continue; }
            let z = around(&s.zone);
            if sit.enemies_in(&z, LAND).is_empty() { continue; }
            want.push((format!("cas:{}", s.objective), MissionKind::Strike { zone: z, domains: LAND, alt: tu.d.strike_alt }, Vec::new(), tu.d.strike_size));
        }
        if tu.d.cap_defended {
            for s in sectors.iter().filter(|s| !s.offensive && Some(s.objective) != self.plan.main) {
                // Point 27.25: aircraft or ships able to strike, within 300 km of the zone (an enemy
                // aircraft anywhere on the theatre opened a patrol over every defended zone).
                if sit.enemies.iter().any(|(e, r, _)| (e.domain == AIR || r[dom_index(SURFACE)] > 0.0) && s.zone.dist(e.lat, e.lon) < CAP_THREAT_RADIUS) {
                    want.push((format!("cap:{}", s.objective), MissionKind::AirPatrol { zone: Zone { radius: s.zone.radius.max(30_000.0), ..s.zone }, alt: tu.d.cap_alt }, Vec::new(), tu.d.cap_size));
                }
            }
        }
        // ---- Point 7.4 (IA2.4): airborne early warning and tankers for the patrols far from home.
        let homes: Vec<(f64, f64)> = own.values().filter(|u| matches!(u.motion, Motion::Air(_))).filter_map(|u| u.home.map(|(la, lo, _)| (la, lo))).collect();
        let mut why: BTreeMap<String, Vec<(&str, Vec<String>)>> = BTreeMap::new();
        if !homes.is_empty() {
            let n = homes.len() as f64;
            let (hla, hlo) = (homes.iter().map(|h| h.0).sum::<f64>() / n, homes.iter().map(|h| h.1).sum::<f64>() / n);
            let size = if continuous(view, tu) { 2 } else { 1 };
            // A point `back` metres from a zone's centre towards the bases (never beyond them).
            let toward_home = |z: &Zone, back: f64| -> Zone {
                let (d, brg) = storm_core::engine::motion::distance_bearing(z.lat, z.lon, hla, hlo);
                let (la, lo) = storm_core::engine::motion::move_by(z.lat, z.lon, brg, back.min(d));
                Zone { lat: la, lon: lo, radius: 20_000.0 }
            };
            if tu.d.aew && own.keys().any(|id| view.is_aew(*id)) && let Some(m) = main {
                let d = m.zone.dist(hla, hlo);
                let z = toward_home(&m.zone, (m.zone.radius + tu.d.aew_standoff_km * 1000.0).min(0.8 * d));
                let key = format!("aew:{}", m.objective);
                why.entry(key.clone()).or_default().push(("ai.aew_why", vec![m.name.clone(), format!("{:.0}", z.dist(m.zone.lat, m.zone.lon) / 1000.0)]));
                want.push((key, MissionKind::Aew { zone: z, alt: tu.d.aew_alt }, Vec::new(), size));
            }
            if tu.d.air_refuel && tu.d.tanker_planning && own.keys().any(|id| view.is_tanker(*id)) {
                self.plan_tankers(view, sit, tu, &own, &missions, &free, (hla, hlo), &mut want, &mut why);
            } else if tu.d.air_refuel && own.keys().any(|id| view.is_tanker(*id)) {
                let caps: Vec<(String, Zone)> = want.iter().filter(|w| w.0.starts_with("cap:")).filter_map(|w| w.1.zone().map(|z| (w.0[4..].to_string(), z))).collect();
                for (obj, z) in caps {
                    let d = z.dist(hla, hlo);
                    if d <= tu.d.aar_far_km * 1000.0 { continue; }
                    let track = toward_home(&z, (z.radius + 150_000.0).max(0.5 * d));
                    let key = format!("aar:{obj}");
                    why.entry(key.clone()).or_default().push(("ai.aar_why", vec![format!("{:.0}", d / 1000.0), format!("{:.0}", tu.d.aar_far_km), format!("{:.0}", track.dist(hla, hlo) / 1000.0)]));
                    want.push((key, MissionKind::Tanker { zone: track, alt: tu.d.tanker_alt }, Vec::new(), size));
                }
            }
        }
        // ---- Reconnaissance of the land sectors and their approaches (uncertainty layer). Point
        // 27.23: the main and secondary efforts are always watched; another sector only when the
        // side's own sensors do not cover it (before, every sector had its flight).
        // A flight under way finishes (no cancellation when an own unit comes and goes nearby).
        let flying = |s: &Sector| self.tasks.get(&format!("rec:{}", s.objective)).and_then(|m| missions.get(m)).is_some_and(|m| m.state == MissionState::Active);
        let watched = |s: &Sector| Some(s.objective) == self.plan.main || Some(s.objective) == self.plan.secondary || !sit.covered(s.zone.lat, s.zone.lon) || flying(s);
        for s in sectors.iter().filter(|s| s.domains & LAND != 0 && watched(s)) {
            want.push((format!("rec:{}", s.objective), MissionKind::Recon { zone: Zone { radius: s.zone.radius + 15_000.0, ..s.zone } }, Vec::new(), 1));
        }
        // ---- Sea: patrols of the zones to deny at sea.
        for s in sectors.iter().filter(|s| !s.offensive && s.domains & (SURFACE | SUBSURFACE) != 0) {
            want.push((format!("sea:{}", s.objective), MissionKind::SeaPatrol { zone: s.zone, asw: s.domains & SUBSURFACE != 0 }, Vec::new(), 2));
        }
        // ---- Opportunities: an enemy ship seen within reach of a free striker.
        if tu.opportunities {
            for (e, _, _) in sit.enemies.iter().filter(|(e, _, _)| e.live && e.domain == SURFACE) {
                let near = free.iter().filter_map(|i| friends.get(i)).any(|f| role_v(view, f, own[&f.id].motion) == Role::Striker && dist(f.lat, f.lon, e.lat, e.lon) < 400_000.0);
                if near { want.push((format!("opp:{}", e.contact), MissionKind::Strike { zone: Zone { lat: e.lat, lon: e.lon, radius: 15_000.0 }, domains: SURFACE, alt: tu.d.strike_alt }, Vec::new(), 2)); }
            }
        }

        // ---- Reconcile: cancel what is no longer wanted, keep what runs, create or repair the rest.
        // Point 7.4: a waiting mission whose trigger can still fire is under way like an active one
        // (never unmanned, failed nor useless); one whose trigger can no longer fire is dead.
        let live = |m: &MissionRec| m.state == MissionState::Active || (m.state == MissionState::Waiting && view.link_can_fire(m.id));
        let keys: BTreeSet<String> = want.iter().map(|w| w.0.clone()).collect();
        // Registry 26.35 (g): a ground mission no longer wanted under its key whose units are
        // exactly those wanted for a new ground task (a formation changing role: fixing group to
        // consolidation, main effort to the next objective, reserve committed) keeps its mission,
        // given the new kind and zone in place, rather than being cancelled and replaced.
        let ground = |k: &MissionKind| matches!(k, MissionKind::GroundAttack { .. } | MissionKind::GroundDefend { .. } | MissionKind::GroundDelay { .. });
        let mut moved: BTreeSet<String> = BTreeSet::new();
        let olds: Vec<(String, u32)> = self.tasks.iter().filter(|(k, _)| !keys.contains(*k)).map(|(k, v)| (k.clone(), *v)).collect();
        for (k, mid) in olds {
            let Some(m) = missions.get(&mid).copied().filter(|m| m.state == MissionState::Active && ground(&m.kind)) else { continue };
            let units: BTreeSet<UnitId> = m.legs.keys().copied().filter(|u| own.contains_key(u)).collect();
            if units.is_empty() { continue; }
            let target = want.iter().find(|w| ground(&w.1) && !moved.contains(&w.0) && !w.2.is_empty() && w.2.iter().copied().collect::<BTreeSet<_>>() == units
                && self.tasks.get(&w.0).and_then(|id| missions.get(id)).is_none_or(|x| !live(x)));
            let Some((nk, kind, _, _)) = target else { continue };
            th.retask.push((mid, *kind));
            th.decisions.push((Level::Operational, msg("ai.mission_retasked", &[&m.name, &format!("~{}", kind.label())])));
            moved.insert(nk.clone());
            self.tasks.remove(&k);
            self.tasks.insert(nk.clone(), mid);
        }
        let stale: Vec<(String, u32)> = self.tasks.iter().filter(|(k, _)| !keys.contains(*k)).map(|(k, v)| (k.clone(), *v)).collect();
        for (k, mid) in stale {
            let active = missions.get(&mid).is_some_and(|m| live(m));
            let open = missions.get(&mid).is_some_and(|m| matches!(m.state, MissionState::Active | MissionState::Waiting));
            // A strike under way is left to finish (it ends by itself when it finds nothing), and
            // so is a strike package waiting for its suppression.
            if active && ["strk:", "sead:", "esc:", "opp:", "lr:"].iter().any(|p| k.starts_with(p)) { continue; }
            self.tasks.remove(&k);
            if open {
                // Units of the mission that are gone (destroyed) are not freed: only living units are planned.
                th.cancel.push(mid);
                for u in missions[&mid].legs.keys() { if own.contains_key(u) { free.insert(*u); } busy.remove(u); }
                let m = missions[&mid];
                let cause = m.links.cancel_with.and_then(|c| missions.get(&c)).filter(|c| matches!(c.state, MissionState::Failed | MissionState::Cancelled));
                th.decisions.push((Level::Operational, match cause {
                    _ if active => msg("ai.mission_cancelled", &[&m.name]),
                    Some(c) => msg("ai.link_cancelled", &[&m.name, &c.name]),
                    None => msg("ai.link_dead", &[&m.name]),
                }));
            }
        }
        let mut taken: BTreeSet<UnitId> = BTreeSet::new();
        let mut strike_id: BTreeMap<u32, u32> = BTreeMap::new();
        // Point 7.4: the suppression of each sector (under way or new), the links and names of the
        // missions made now, the strike and SEAD missions made now by sector and trigger, the
        // escorts made now with their lead.
        let mut sead_id: BTreeMap<u32, u32> = BTreeMap::new();
        let mut new_links: BTreeMap<u32, MissionLinks> = BTreeMap::new();
        let mut names: BTreeMap<u32, String> = BTreeMap::new();
        let mut packages: BTreeMap<(u32, Option<u32>), Vec<u32>> = BTreeMap::new();
        let mut escorts: Vec<(u32, u32)> = Vec::new();
        // Series 1: aircraft of the strike and SEAD missions made now, the long-range launcher
        // missions made now, strikes made earlier joining a package of launchers.
        let mut chosen_of: BTreeMap<u32, Vec<UnitId>> = BTreeMap::new();
        let mut lr_ids: BTreeSet<u32> = BTreeSet::new();
        let mut extra: Vec<((u32, Option<u32>), u32)> = Vec::new();
        let sector_of = |key: &str| -> Option<u32> { key.split(':').nth(1).and_then(|o| o.parse().ok()) };
        for (key, kind, units, size) in want {
            let current = self.tasks.get(&key).and_then(|m| missions.get(m));
            if current.is_some_and(|m| live(m)) {
                let id = self.tasks[&key];
                // Series 1: a launch threshold no longer within reach (aircraft lost while waiting) is lowered.
                let p = view.strike_plan(id);
                let alive = current.map_or(0, |m| m.legs.keys().filter(|u| own.get(u).is_some_and(|x| matches!(x.motion, Motion::Air(_)))).count());
                if p.min_launch as usize > alive && alive > 0 && current.is_some_and(|m| m.state == MissionState::Active) {
                    th.plans.push((id, StrikePlanning { min_launch: alive as u8, ..p }));
                    th.decisions.push((Level::Operational, msg("ai.min_launch_lowered", &[&current.map_or(String::new(), |m| m.name.clone()), &alive])));
                }
                if key.starts_with("strk:") { strike_id.insert(sector_of(&key).unwrap_or(0), id); }
                if key.starts_with("sead:") { sead_id.insert(sector_of(&key).unwrap_or(0), id); }
                // Registry 7.13: a tanker mission under way follows its need, as when it was made:
                // free tankers join it when it lacks some (tanker lost, need grown), and those it has
                // beyond its need leave it (receivers gone), the ones on the ground first, then the
                // farthest from the racetrack.
                if let (true, MissionKind::Tanker { zone, .. }, Some(m)) = (key.starts_with("aar:"), kind, current.filter(|m| m.state == MissionState::Active)) {
                    let mut have: Vec<UnitId> = m.legs.keys().copied().filter(|u| own.contains_key(u) && view.is_tanker(*u)).collect();
                    if have.len() < size {
                        let add = pick(&free, Role::Tanker, &zone, size - have.len(), &taken, false);
                        if !add.is_empty() {
                            th.decisions.push((Level::Operational, msg("ai.aar_resize_up", &[&m.name, &have.len(), &(have.len() + add.len()), &size])));
                            for u in add {
                                th.orders.push(Command::AssignMission { unit: u, mission: id });
                                taken.insert(u);
                                free.remove(&u);
                            }
                        }
                    } else if have.len() > size {
                        let grounded = |u: &UnitId| matches!(own[u].task, Task::Grounded { .. });
                        have.sort_by(|a, b| grounded(b).cmp(&grounded(a)).then(zone.dist(own[b].lat, own[b].lon).total_cmp(&zone.dist(own[a].lat, own[a].lon))).then(a.cmp(b)));
                        let n = have.len();
                        th.decisions.push((Level::Operational, msg("ai.aar_resize_down", &[&m.name, &n, &size])));
                        for u in have.into_iter().take(n - size) {
                            th.orders.push(Command::LeaveMission { unit: u });
                            busy.remove(&u);
                            free.insert(u);
                        }
                    }
                }
                continue;
            }
            let routine = key.starts_with("rec:");
            if let Some(old) = current.filter(|_| !routine) {
                let cause = old.links.cancel_with.and_then(|c| missions.get(&c)).filter(|c| matches!(c.state, MissionState::Failed | MissionState::Cancelled));
                let text = match (old.state, cause) {
                    (MissionState::Failed, _) => msg("ai.mission_failed", &[&old.name]),
                    (MissionState::Done, _) => msg("ai.mission_done", &[&old.name]),
                    // Cancelled with the mission it was linked to (or about to be, when the commander
                    // sees it first): repaired as a failed one.
                    (MissionState::Cancelled | MissionState::Waiting, Some(c)) => {
                        if old.state == MissionState::Waiting { th.cancel.push(old.id); for u in old.legs.keys() { if own.contains_key(u) { free.insert(*u); } busy.remove(u); } }
                        msg("ai.link_cancelled", &[&old.name, &c.name])
                    }
                    // Waiting for a trigger that can no longer fire: cancelled, then replaced.
                    (MissionState::Waiting, None) => {
                        th.cancel.push(old.id);
                        for u in old.legs.keys() { if own.contains_key(u) { free.insert(*u); } busy.remove(u); }
                        msg("ai.link_dead", &[&old.name])
                    }
                    _ => msg("ai.mission_stopped", &[&old.name]),
                };
                th.decisions.push((Level::Operational, text));
            }
            let zone = kind.zone().unwrap_or(Zone { lat: 0.0, lon: 0.0, radius: 0.0 });
            let mut gnss_note: Option<&str> = None;
            let chosen: Vec<UnitId> = if !units.is_empty() {
                units.into_iter().filter(|u| free.contains(u) && !taken.contains(u)).collect()
            } else {
                let r = match kind { MissionKind::AirPatrol { .. } | MissionKind::Escort { .. } => Role::Fighter, MissionKind::SeaPatrol { .. } => Role::Ship,
                                     MissionKind::Recon { .. } => Role::Recon, MissionKind::Aew { .. } => Role::Aew, MissionKind::Tanker { .. } => Role::Tanker, _ => Role::Striker };
                let z = if let MissionKind::Escort { .. } = kind { main.map_or(zone, |m| m.zone) } else { zone };
                // GNSS jamming known over the zone (lot P11.5, end): drones stay out; a strike in the
                // zone of full effect gets one aircraft more, its satellite-guided weapons being less
                // precise there (decision of P, 28/11/2026: options b and c).
                let jam = view.gnss_known(z.lat, z.lon, true);
                let jammed = jam >= storm_core::engine::gnss::LOST_THRESHOLD;
                let strike = matches!(kind, MissionKind::Strike { .. } | MissionKind::Sead { .. });
                // Lot P11.9 (point 8.9): only if the strike carries satellite-guided weapons.
                let first = pick(&free, r, &z, size, &taken, jammed);
                let reinforced = strike && jam >= 1.0 && first.iter().any(|u| view.gnss_armed(*u));
                let size = if reinforced { size + 1 } else { size };
                let mut c = if reinforced { pick(&free, r, &z, size, &taken, jammed) } else { first };
                // Fighters without a patrol to fly can sweep or escort; strikers can patrol only if no fighter is left.
                if c.len() < size && r == Role::Fighter && matches!(kind, MissionKind::AirPatrol { .. }) { c.extend(pick(&free, Role::Striker, &z, size - c.len(), &taken, jammed)); }
                if reinforced { gnss_note = Some("ai.gnss_strike"); }
                else if jammed && pick(&free, r, &z, size, &taken, false).iter().any(|u| view.gnss_drone(*u)) { gnss_note = Some("ai.gnss_no_drone"); }
                c
            };
            if chosen.is_empty() { self.tasks.remove(&key); continue; }
            // Strikes wait for their escort and suppression in a complete plan.
            let kind = match kind {
                MissionKind::Escort { .. } => match strike_id.get(&key[4..].parse().unwrap_or(0)) { Some(&l) => MissionKind::Escort { lead: l }, None => continue },
                k => k,
            };
            self.next_id += 1;
            let id = u32::from(side) << 24 | 0x80_0000 | self.next_id;
            let name = format!("{}-{}", kind.code(), self.next_id);
            if key.starts_with("strk:") { strike_id.insert(sector_of(&key).unwrap_or(0), id); }
            if key.starts_with("sead:") { sead_id.insert(sector_of(&key).unwrap_or(0), id); }
            // Reconnaissance flights follow one another: only the first is logged.
            if !(routine && self.tasks.contains_key(&key)) {
                let n = chosen.len();
                th.decisions.push((Level::Operational, match sectors.iter().find(|s| key.split(':').nth(1) == Some(s.objective.to_string().as_str())) {
                    Some(s) => msg("ai.mission_new_for", &[&name, &n, &s.name]),
                    None => msg("ai.mission_new", &[&name, &n]),
                }));
                if let Some(k) = gnss_note.filter(|k| !k.is_empty()) { th.decisions.push((Level::Operational, msg(k, &[&name]))); }
                for (k, args) in why.get(&key).map_or(&[][..], Vec::as_slice) {
                    let mut a: Vec<&dyn std::fmt::Display> = vec![&name];
                    for x in args { a.push(x); }
                    th.decisions.push((Level::Operational, msg(k, &a)));
                }
            }
            // ---- Links (point 7.4), set at the headquarters in the same second as the mission.
            let name_of = |m: u32| names.get(&m).cloned().or_else(|| missions.get(&m).map(|x| x.name.clone())).unwrap_or_default();
            let mut links = MissionLinks::default();
            // The doctrine's suppression before the strike: the strike leaves some minutes after
            // its SEAD has ended, and is cancelled with it.
            // Point 7.8: a recruit sends its strike at once, beside its suppression.
            if key.starts_with("strk:") && !tu.coordinated && let Some(&sead) = sector_of(&key).and_then(|o| sead_id.get(&o)) {
                th.decisions.push((Level::Operational, msg("ai.uncoordinated_sead", &[&name, &name_of(sead)])));
            }
            if key.starts_with("strk:") && tu.coordinated && let Some(&sead) = sector_of(&key).and_then(|o| sead_id.get(&o)) {
                let delay = Tick((tu.d.strike_after_sead_min.max(0.0) * 60.0 / TICK_S).round() as u64);
                links.after = Some(ChainLink { mission: sead, on: LinkOn::Ended, delay, take_units: false });
                links.cancel_with = Some(sead);
                th.decisions.push((Level::Operational, msg("ai.link_after_sead", &[&name, &name_of(sead), &format!("{:.0}", tu.d.strike_after_sead_min)])));
            }
            // Series 1 (point 7.15): the launchers follow the strike of their sector (its chain).
            if key.starts_with("lr:") && let Some(o) = sector_of(&key) && let Some(&sid) = strike_id.get(&o) {
                let sl = new_links.get(&sid).copied().or_else(|| missions.get(&sid).map(|x| x.links)).unwrap_or_default();
                if let Some(a) = sl.after { links.after = Some(a); links.cancel_with = sl.cancel_with; }
                if !names.contains_key(&sid) { extra.push(((o, links.after.map(|a| a.mission)), sid)); }
                th.decisions.push((Level::Operational, msg("ai.launchers", &[&name, &chosen.len(), &name_of(sid)])));
                lr_ids.insert(id);
            } else if key.starts_with("lr:") {
                let sector = sectors.iter().find(|s| sector_of(&key) == Some(s.objective)).map_or(String::new(), |s| s.name.clone());
                th.decisions.push((Level::Operational, msg("ai.launchers_alone", &[&name, &chosen.len(), &sector])));
                lr_ids.insert(id);
            }
            // An escort waits with its lead (it would end at once with a lead not yet started).
            if let MissionKind::Escort { lead } = kind {
                let waits = new_links.get(&lead).and_then(|l| l.after)
                    .or_else(|| missions.get(&lead).filter(|m| m.state == MissionState::Waiting).and_then(|m| m.links.after));
                if let Some(a) = waits.filter(|_| tu.coordinated) {
                    links.after = Some(a);
                    links.cancel_with = Some(lead);
                    th.decisions.push((Level::Operational, msg("ai.link_escort", &[&name, &name_of(lead)])));
                }
                escorts.push((id, lead));
            }
            // Strike and SEAD missions of a sector made in this cycle and leaving together share a
            // coordination group (below); an opportunity strike belongs to the main sector it lies in.
            if matches!(kind, MissionKind::Strike { .. } | MissionKind::Sead { .. }) {
                let sector = if key.starts_with("opp:") { main.filter(|m| around(&m.zone).dist(zone.lat, zone.lon) <= around(&m.zone).radius).map(|m| m.objective) } else { sector_of(&key) };
                if let Some(o) = sector { packages.entry((o, links.after.map(|a| a.mission))).or_default().push(id); }
            }
            if !links.is_empty() { th.links.push((id, links)); new_links.insert(id, links); }
            // Series 1 (point 7.16): the doctrine's flights and launch threshold for the aircraft
            // of a strike or SEAD (the threshold never above the aircraft chosen).
            let n_air = chosen.iter().filter(|u| matches!(own[u].motion, Motion::Air(_))).count();
            if matches!(kind, MissionKind::Strike { .. } | MissionKind::Sead { .. }) && n_air >= 2 {
                // Point 7.8: a recruit sets no launch threshold (aircraft leave as they are ready).
                let min_launch = if tu.coordinated { tu.d.strike_min_launch.min(n_air as u8) } else { 0 };
                let p = StrikePlanning { flight_size: tu.d.strike_flight_size, min_launch, tot: None };
                if !p.is_empty() {
                    th.plans.push((id, p));
                    // Point 27.24: without a launch threshold (recruit), the aircraft leave as they are
                    // ready ("leave when 0 aircraft are ready" was logged).
                    if p.min_launch == 0 { th.decisions.push((Level::Operational, msg("ai.flights_free", &[&name, &p.flight_size]))); }
                    else { th.decisions.push((Level::Operational, msg("ai.flights", &[&name, &p.flight_size, &p.min_launch]))); }
                }
                chosen_of.insert(id, chosen.clone());
            }
            names.insert(id, name.clone());
            th.missions.push((id, name, kind));
            for u in &chosen {
                th.orders.push(Command::AssignMission { unit: *u, mission: id });
                taken.insert(*u);
            }
            self.tasks.insert(key, id);
        }
        // ---- Coordination groups (point 7.4): one per sector, named after it; the escort of a
        // coordinated strike joins its group.
        for (k, sid) in extra { let v = packages.entry(k).or_default(); if !v.contains(&sid) { v.push(sid); } }
        for ((o, after), ids) in packages.iter().filter(|(_, ids)| ids.len() >= 2) {
            let Some(s) = sectors.iter().find(|s| s.objective == *o) else { continue };
            // Point 7.8: a recruit does not group its package (each mission leaves on its own,
            // without a common time on target).
            if !tu.coordinated {
                let name_of = |m: &u32| names.get(m).cloned().or_else(|| missions.get(m).map(|x| x.name.clone()));
                let list = ids.iter().filter_map(name_of).collect::<Vec<_>>().join(", ");
                th.decisions.push((Level::Operational, msg("ai.uncoordinated", &[&s.name, &list])));
                continue;
            }
            let group = format!("ia:{}", s.name);
            let mut members: Vec<u32> = ids.clone();
            members.extend(escorts.iter().filter(|(_, l)| ids.contains(l)).map(|(e, _)| *e));
            for m in &members { th.coord.push((*m, group.clone())); }
            let name_of = |m: &u32| names.get(m).cloned().or_else(|| missions.get(m).map(|x| x.name.clone()));
            let list = members.iter().filter_map(name_of).collect::<Vec<_>>().join(", ");
            th.decisions.push((Level::Operational, msg("ai.link_coord", &[&group, &list])));
            // Series 1 (point 7.14): a package with launchers and no chain gets a time on target:
            // the farthest aircraft's transit, plus the doctrine's planning margin.
            if after.is_none() && tu.d.package_tot_margin_min > 0.0 && ids.iter().any(|m| lr_ids.contains(m)) {
                let mut need = 0.0f64;
                for m in ids.iter().filter(|m| !lr_ids.contains(m)) {
                    let Some(zone) = th.missions.iter().find(|x| x.0 == *m).and_then(|x| x.2.zone()).or_else(|| missions.get(m).and_then(|x| x.kind.zone())) else { continue };
                    let us: Vec<UnitId> = chosen_of.get(m).cloned().or_else(|| missions.get(m).map(|x| x.legs.keys().copied().collect())).unwrap_or_default();
                    for u in us.iter().filter_map(|u| own.get(u)).filter(|u| matches!(u.motion, Motion::Air(_))) {
                        let d = (zone.dist(u.lat, u.lon) - zone.radius).max(0.0);
                        let ground = if matches!(u.task, Task::Grounded { .. }) { TAKEOFF_S } else { 0.0 };
                        need = need.max(d / AIR_TRANSIT.min(u.max_speed).max(1.0) + ground);
                    }
                }
                if need > 0.0 {
                    let tot = Tick(view.tick().0 + ((need + tu.d.package_tot_margin_min * 60.0) / TICK_S).round() as u64);
                    th.group_tot.push((group.clone(), tot));
                    th.decisions.push((Level::Operational, msg("ai.package_tot", &[&group, &format!("{:.0}", (need / 60.0) + tu.d.package_tot_margin_min), &format!("{:.0}", need / 60.0), &format!("{:.0}", tu.d.package_tot_margin_min)])));
                }
            }
        }
        // ---- Registry 7.3: mutual support between the side's air patrols under way.
        if tu.d.mutual_support { self.mutual_support(sit, tu, &own, &missions, &mut taken, th); }
        // ---- Aircraft with nothing to do wait at their base (they would fly until dry).
        for id in free.iter() {
            let u = &own[id];
            if !matches!(u.motion, Motion::Air(_)) || u.home.is_none() || taken.contains(id) { continue; }
            // Lot M22: helicopters with a dipping sonar stay up for the anti-submarine patrols.
            if tu.d.dipping_sonar && view.dipping_sonar(*id) && sectors.iter().any(|s| s.domains & SUBSURFACE != 0) { continue; }
            match u.task {
                Task::Idle => th.orders.push(Command::ReturnToBase { unit: *id }),
                Task::Grounded { until } if secs(Tick(until.0.saturating_sub(view.tick().0))) < 300.0 => {
                    th.orders.push(Command::HoldOnGround { unit: *id, until: Tick(view.tick().0 + (2.0 * 3600.0 / TICK_S) as u64) });
                }
                _ => {}
            }
        }

    }
}
