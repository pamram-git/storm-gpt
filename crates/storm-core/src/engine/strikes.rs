//! Strike planning (series 1, decided by P on 03/12/2026, points 7.14, 7.15 and 7.16).
//!
//! - **Flights and launch threshold** (7.16): a mission may group its aircraft in flights of
//!   `flight_size` (0: no flights, each aircraft leaves when ready, as before) and hold every
//!   aircraft on the ground until `min_launch` of its assigned aircraft are available. A flight
//!   leaves when all its members are ready; its members are held on the ground meanwhile.
//! - **Chosen time on target** (7.14): a strike or SEAD mission, or a coordination group, may be
//!   given a time on target (`tot`, absolute simulation tick). Each aircraft leaves its base at the
//!   departure computed backwards from its transit distance (`TAKEOFF_S`, then the distance at
//!   `DEPART_SHARE` of transit speed, the slack taken back by the speed trimmed once a second in
//!   transit). An aircraft that cannot make it even at full transit speed leaves at once and the
//!   mission is flagged late (`StrikeState::late`, journal event `Late`).
//! - **Multi-domain strikes** (7.15): ships, submarines and ground units with a long-range weapon
//!   (`LONG_RANGE` or more against the mission's domains) assigned to a strike or SEAD mission do
//!   not move into the zone: they fire at the targets of the zone (contacts of the side's picture,
//!   same rules of engagement as an ordered fire) at the time that makes their weapons arrive at
//!   the time on target of the mission or of its group; the flight time comes from the missile
//!   model (energy model along the profile, `missile::profile_time`; ballistic lob for indirect
//!   fire), recomputed once a second while the shooter or the target moves. Without any time on
//!   target they fire as soon as a target is known and in range, unless aircraft of the mission
//!   or of its group have yet to leave (they wait for the time on target those set).
//!
//! Everything lives in the `StrikePlans` resource (save format 39); it enters the state
//! fingerprint only once it is not empty, so scenarios that use none of this keep theirs.
//!
//! Standoff (H): an optional player-defined release circle centred on the mission zone.
//! The declared transit duration is a planning allowance only. Neither setting is derived
//! from the equipment catalogue or from enemy positions.
//!
//! TA-05 (H): allow 500 m for track error around a strike circle or polygon. The planned
//! targets of the side take priority over other contacts in that area.
//!
//! Simulation hypotheses (H): `TAKEOFF_S`, `DEPART_SHARE`, `LATE_TOLERANCE_S`, `LONG_RANGE`,
//! `LAUNCHER_IDLE_S`, `STATION_S`.

use super::missions::{Leg, MissionKind, MissionRec, MissionState, Plans, Zone, AIR_TRANSIT};
use super::sense::{LAND, SURFACE};
use super::weapons::{Aim, WeaponKind, WeaponModel};
use super::{Command, Engine, Motion, Task, Tick, Unit, UnitId};
use crate::time::TICK_S;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReleaseLine {
    pub radius_m: f64,
    pub transit: Tick,
}

#[derive(bevy_ecs::prelude::Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReleaseLines(pub BTreeMap<u32, ReleaseLine>);

/// Mission leg during which automatic surface/land fire is allowed.
pub(super) const RELEASING: u8 = 4;

impl Engine {
    pub fn set_release_line(&mut self, id: u32, radius_m: f64, transit: Tick) -> Result<(), String> {
        if !matches!(self.missions().get(&id).map(|m| &m.kind), Some(MissionKind::Strike { .. })) {
            return Err("standoff requires a strike mission".into());
        }
        if !radius_m.is_finite() || radius_m <= 0.0 { return Err("invalid release distance".into()); }
        self.world.resource_mut::<ReleaseLines>().0.insert(id, ReleaseLine { radius_m, transit });
        Ok(())
    }

    /// Lot P26: `Command::SetReleaseLine`, the player's change of a strike mission's stand-off
    /// release during the game: only an open (active or waiting) strike mission; the distance
    /// positive and finite. Taking it off sends the aircraft holding at the line on into the zone
    /// (stage 1, the ordinary strike from there).
    pub fn order_release_line(&mut self, id: u32, line: Option<ReleaseLine>) -> Result<(), String> {
        let Some(m) = self.missions().get(&id) else { return Err("no such mission".into()) };
        if !matches!(m.state, MissionState::Active | MissionState::Waiting) { return Err("mission ended".into()); }
        match line {
            Some(l) => self.set_release_line(id, l.radius_m, l.transit),
            None => {
                if !matches!(m.kind, MissionKind::Strike { .. }) { return Err("standoff requires a strike mission".into()); }
                self.world.resource_mut::<ReleaseLines>().0.remove(&id);
                if let Some(m) = self.world.resource_mut::<Plans>().missions.get_mut(&id) {
                    for leg in m.legs.values_mut() { if leg.stage == RELEASING { leg.stage = 1; } }
                }
                Ok(())
            }
        }
    }

    pub(super) fn air_leg(&self, mid: u32, mut zone: Zone) -> (Zone, f64) {
        if let Some(line) = self.release_line(mid) {
            zone.radius = line.radius_m;
            (zone, secs(line.transit))
        } else { (zone, 0.0) }
    }

    pub(super) fn release_time(&self, mid: u32) -> Option<Tick> {
        self.chosen_tot(mid).map(|t| Tick(t.0.saturating_sub(self.release_line(mid).map_or(0, |l| l.transit.0))))
    }

    pub fn release_line(&self, id: u32) -> Option<ReleaseLine> {
        self.world.resource::<ReleaseLines>().0.get(&id).copied()
    }
}

/// Shortest reach (m) against the mission's domains that makes a ship, submarine or ground unit
/// a launcher of a strike (H): artillery rockets (GMLRS 70 km) and beyond.
pub const LONG_RANGE: f64 = 50_000.0;
/// Time from the release of a held aircraft to its transit at speed (s, H): take-off and climb.
pub const TAKEOFF_S: f64 = 60.0;
/// Share of transit speed the departure is computed at (H): the slack is taken back in transit.
pub const DEPART_SHARE: f64 = 0.9;
/// Expected arrival later than the time on target by more than this is flagged (s, H).
pub const LATE_TOLERANCE_S: f64 = 30.0;
/// A launcher of a mission without aircraft is done when it has had nothing to fire for this
/// long after its last round arrived (s, H).
pub const LAUNCHER_IDLE_S: f64 = 300.0;
/// Time over the zone assumed by the schedule before the way home (s, H; display only).
pub const STATION_S: f64 = 300.0;

/// Planning of a mission set by the player, the scenario or the AI (`Command::SetStrikePlan`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StrikePlanning {
    /// Aircraft per flight; 0: no flights (each aircraft leaves when ready).
    pub flight_size: u8,
    /// Aircraft available before any takes off; 0: no threshold.
    pub min_launch: u8,
    /// Chosen time on target (strike and SEAD missions only).
    pub tot: Option<Tick>,
}

impl StrikePlanning {
    pub fn is_empty(&self) -> bool { self.flight_size == 0 && self.min_launch == 0 && self.tot.is_none() }
}

/// Where a planned mission stands (kept between steps).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StrikeState {
    /// The launch threshold has been reached once.
    pub launched: bool,
    /// Flight of each aircraft (flight_size > 0), and when each flight left (without flights:
    /// when the first aircraft was released, under key 0).
    pub flights: BTreeMap<UnitId, u16>,
    pub left: BTreeMap<u16, Tick>,
    /// Aircraft allowed to start their transit.
    pub cleared: BTreeSet<UnitId>,
    /// Expected (then actual) lateness on the chosen time on target, when beyond the tolerance.
    pub late: Option<Tick>,
    pub late_logged: bool,
    /// Available aircraft last logged while below the launch threshold.
    pub waiting_logged: Option<u8>,
    /// Time on target computed by the departure of the aircraft (missions with launchers only).
    pub tot: Option<Tick>,
}

/// State of a planned launch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FireState { Planned, Fired, Refused }

/// A launch of a launcher of a strike at one target (point 7.15).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FirePlan {
    pub unit: UnitId,
    /// Launcher index on the unit and its weapon (index in `WeaponModels`).
    pub launcher: u16,
    pub weapon: u32,
    pub rounds: u32,
    /// Domain index of the target (1 surface, 2 land).
    pub domain: u8,
    /// Distance (m) and flight time (s) when last computed; launch tick wanted (None: not yet).
    pub dist: f64,
    pub flight_s: f64,
    pub fire_at: Option<Tick>,
    pub state: FireState,
    pub fired: Option<Tick>,
    /// Expected arrival of the last round.
    pub arrive: Option<Tick>,
}

/// What happened to a planned mission, for the journal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StrikeEventKind {
    /// Below the launch threshold: `have` aircraft available of `need`.
    WaitingAircraft { have: u8, need: u8 },
    /// Launch threshold reached with `have` aircraft.
    Launched { have: u8 },
    /// Flight `flight` (from 0) released with `units` aircraft.
    FlightOff { flight: u16, units: u8 },
    /// The chosen time on target cannot be met: expected `by` late.
    Late { by: Tick },
    /// A launcher fired `rounds` at `contact`, arriving at `arrive`.
    Fired { unit: UnitId, contact: u32, rounds: u32, arrive: Tick },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StrikeEvent { pub tick: Tick, pub mission: u32, pub kind: StrikeEventKind }

/// Strike planning of every side (saved, format 39).
#[derive(bevy_ecs::prelude::Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StrikePlans {
    /// Planning by mission.
    pub plans: BTreeMap<u32, StrikePlanning>,
    /// Chosen time on target by coordination group.
    pub group_tot: BTreeMap<u32, Tick>,
    /// State of the planned missions (and of the missions with launchers).
    pub state: BTreeMap<u32, StrikeState>,
    /// Aircraft held on the ground by the planning, with the tick they are ready from.
    pub held: BTreeMap<UnitId, Tick>,
    /// Launches by (mission, contact).
    pub fires: BTreeMap<(u32, u32), FirePlan>,
    pub events: Vec<StrikeEvent>,
}

impl StrikePlans {
    pub fn is_empty(&self) -> bool {
        self.plans.is_empty() && self.group_tot.is_empty() && self.state.is_empty() && self.held.is_empty() && self.fires.is_empty() && self.events.is_empty()
    }
}

/// Planned times of one flight, for the chronological view (point 7.17).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FlightSchedule {
    /// Flight number (from 0; all aircraft in flight 0 when the mission has no flights).
    pub flight: u16,
    pub units: Vec<UnitId>,
    /// Departure: actual once left, else planned (None: unknown, e.g. below the launch threshold).
    pub depart: Option<Tick>,
    pub departed: bool,
    /// Arrival at the zone's edge (time on target) and estimated return to base.
    pub arrive: Option<Tick>,
    pub back: Option<Tick>,
    /// Held: below the launch threshold or waiting for the rest of its flight.
    pub waiting: bool,
}

/// Planned launch of a launcher.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LaunchSchedule {
    pub unit: UnitId,
    pub contact: u32,
    pub weapon: u32,
    pub rounds: u32,
    /// Launch tick (planned, or actual once fired; None while waiting for a time on target or out of range).
    pub fire_at: Option<Tick>,
    pub arrive: Option<Tick>,
    pub fired: bool,
    pub refused: bool,
}

/// Schedule of a mission (`Engine::strike_schedule`).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MissionSchedule {
    pub mission: u32,
    /// Time on target in force and whether it was chosen (else computed by the departures).
    pub tot: Option<Tick>,
    pub tot_chosen: bool,
    pub late: Option<Tick>,
    /// Aircraft still missing for the launch threshold (0 when reached or none).
    pub missing: u8,
    pub flights: Vec<FlightSchedule>,
    pub launches: Vec<LaunchSchedule>,
}

fn secs(t: Tick) -> f64 { t.0 as f64 * TICK_S }
fn ticks(s: f64) -> u64 { (s.max(0.0) / TICK_S).round() as u64 }
fn transit(u: &Unit) -> f64 { AIR_TRANSIT.min(u.max_speed).max(1.0) }

/// Shared by the approach profile, automatic fire and the stand-off launch schedule.
pub(super) fn in_strike_area(zone: Zone, polygon: Option<&Vec<(f64, f64)>>, tr: &super::sense::Track) -> bool {
    const MARGIN: f64 = 500.0;
    if zone.dist(tr.lat, tr.lon) > zone.radius + MARGIN { return false; }
    let Some(poly) = polygon else { return true };
    super::shapes::in_polygon(poly, tr.lat, tr.lon) || poly.iter().zip(poly.iter().cycle().skip(1))
        .any(|(&a, &b)| super::landmis::segment_distance(a, b, (tr.lat, tr.lon)) <= MARGIN)
}

/// Mission domains for launchers (strike: its domains; SEAD: surface and land).
fn strike_zone(k: &MissionKind) -> Option<(Zone, u8)> {
    match k {
        MissionKind::Strike { zone, domains, .. } => Some((*zone, *domains)),
        MissionKind::Sead { zone, .. } => Some((*zone, SURFACE | LAND)),
        _ => None,
    }
}

/// Flight time (s) of a weapon fired from rest at `h_launch` to a fixed target `dist` metres
/// away at `h_target`, against domain index `d` (point 7.15).
pub fn flight_time(models: &[WeaponModel], w: u32, d: usize, dist: f64, h_launch: f64, h_target: f64) -> f64 {
    let Some(m) = models.get(w as usize) else { return 0.0 };
    let plain = dist / m.speed.max(1.0);
    if m.kind == WeaponKind::Indirect { return super::weapons::lob(dist, m.range_max[d.min(3)]).1; }
    let Some(p) = &m.kin else { return plain };
    let prof = crate::missile::Profile { cruise_alt: if m.profile.cruise_alt > 0.0 { m.profile.cruise_alt } else { h_launch }, ..m.profile };
    let (first, rest) = match m.stage { Some((_, at)) if at > 0.0 && at < dist => (dist - at, at), _ => (dist, 0.0) };
    let r = crate::missile::Reference { h_launch, v_launch: 0.0, gamma0: if d == 0 { 0.6 } else { 0.3 }, h_target, v_target: 0.0 };
    let Some((t1, v1)) = crate::missile::profile_time(p, &r, &prof, first) else { return plain };
    if rest <= 0.0 { return t1; }
    // Second stage (e.g. the supersonic terminal stage of the 3M54 Kalibr).
    let Some(sm) = m.stage.and_then(|(i, _)| models.get(i as usize)) else { return t1 + rest / v1.max(1.0) };
    let t2 = match &sm.kin {
        Some(sp) => {
            let sprof = crate::missile::Profile { cruise_alt: if sm.profile.cruise_alt > 0.0 { sm.profile.cruise_alt } else { prof.cruise_alt }, ..sm.profile };
            let r2 = crate::missile::Reference { h_launch: prof.cruise_alt.max(10.0), v_launch: v1, gamma0: 0.0, h_target, v_target: 0.0 };
            crate::missile::profile_time(sp, &r2, &sprof, rest).map_or(rest / v1.max(1.0), |x| x.0)
        }
        None => rest / sm.speed.max(1.0),
    };
    t1 + t2
}

impl Engine {
    // ---------------------------------------------------------------- public API

    /// Set the planning of a mission (`Command::SetStrikePlan`): flights, launch threshold, time
    /// on target. The mission must be active or waiting; a time on target needs a strike or SEAD
    /// mission. An empty planning takes it off.
    pub fn set_strike_plan(&mut self, id: u32, plan: StrikePlanning) -> Result<(), String> {
        {
            let p = self.world.resource::<Plans>();
            let m = p.missions.get(&id).ok_or_else(|| format!("no mission {id}"))?;
            if !matches!(m.state, MissionState::Active | MissionState::Waiting) { return Err(format!("mission {} has ended", m.name)); }
            if plan.tot.is_some() && !matches!(m.kind, MissionKind::Strike { .. } | MissionKind::Sead { .. }) {
                return Err(format!("mission {}: a time on target needs a strike or SEAD mission", m.name));
            }
        }
        let mut s = self.world.resource_mut::<StrikePlans>();
        if plan.is_empty() { s.plans.remove(&id); } else { s.plans.insert(id, plan); }
        Ok(())
    }

    /// Set or take off the chosen time on target of a coordination group (`Command::SetGroupTot`).
    pub fn set_group_tot(&mut self, group: u32, tot: Option<Tick>) -> Result<(), String> {
        if !self.world.resource::<Plans>().groups.contains_key(&group) { return Err(format!("no coordination group {group}")); }
        let mut s = self.world.resource_mut::<StrikePlans>();
        match tot { Some(x) => { s.group_tot.insert(group, x); } None => { s.group_tot.remove(&group); } }
        Ok(())
    }

    /// Planning of a mission (empty when none).
    pub fn strike_plan(&self, id: u32) -> StrikePlanning { self.world.resource::<StrikePlans>().plans.get(&id).copied().unwrap_or_default() }

    /// Chosen time on target of a coordination group.
    pub fn group_tot(&self, group: u32) -> Option<Tick> { self.world.resource::<StrikePlans>().group_tot.get(&group).copied() }

    /// Chosen time on target that applies to a mission: its group's, else its own.
    pub fn chosen_tot(&self, id: u32) -> Option<Tick> {
        let s = self.world.resource::<StrikePlans>();
        let group = self.world.resource::<Plans>().missions.get(&id).and_then(|m| m.links.coord);
        group.and_then(|g| s.group_tot.get(&g).copied()).or_else(|| s.plans.get(&id).and_then(|p| p.tot))
    }

    /// Time on target in force for a mission, and whether it was chosen: chosen (group, then
    /// mission), else the one its group's or its own aircraft set by leaving.
    pub fn mission_tot(&self, id: u32) -> Option<(Tick, bool)> {
        if let Some(t) = self.chosen_tot(id) { return Some((t, true)); }
        let p = self.world.resource::<Plans>();
        let group = p.missions.get(&id).and_then(|m| m.links.coord);
        group.and_then(|g| p.coord_tot.get(&g).copied())
            .or_else(|| self.world.resource::<StrikePlans>().state.get(&id).and_then(|s| s.tot)).map(|t| (t, false))
    }

    /// State of a planned mission (or of a mission with launchers).
    pub fn strike_state(&self, id: u32) -> Option<&StrikeState> { self.world.resource::<StrikePlans>().state.get(&id) }

    /// Lateness on the chosen time on target, when beyond the tolerance (`tot_late`).
    pub fn tot_late(&self, id: u32) -> Option<Tick> { self.strike_state(id).and_then(|s| s.late) }

    /// Events of the strike planning (waits, flights released, lateness, launches), oldest first.
    pub fn strike_events(&self) -> &[StrikeEvent] { &self.world.resource::<StrikePlans>().events }

    /// Launches of a mission by contact.
    pub fn fire_plans(&self, id: u32) -> Vec<(u32, FirePlan)> {
        self.world.resource::<StrikePlans>().fires.range((id, 0)..=(id, u32::MAX)).map(|((_, c), f)| (*c, *f)).collect()
    }

    /// Long-range launchers of a unit against the domains (bits): (launcher index, weapon). Empty
    /// for aircraft: those fly to the zone.
    pub fn strike_launchers(&self, unit: UnitId, domains: u8) -> Vec<(u16, u32)> {
        let Some(u) = self.unit(unit) else { return Vec::new() };
        if matches!(u.motion, Motion::Air(_)) { return Vec::new(); }
        let models = &self.world.resource::<super::weapons::WeaponModels>().0;
        let Some(a) = self.world.resource::<super::weapons::Arsenals>().0.get(&unit) else { return Vec::new() };
        a.launchers.iter().enumerate().filter(|(_, l)| models.get(l.weapon as usize).is_some_and(|m| long_range(m, domains))).map(|(i, l)| (i as u16, l.weapon)).collect()
    }

    /// Whether a unit fires from where it is when assigned to a strike or SEAD mission (point 7.15).
    pub fn is_strike_launcher(&self, unit: UnitId, domains: u8) -> bool { !self.strike_launchers(unit, domains).is_empty() }

    /// Planned times of a mission for the chronological view: flights (departure, time on target,
    /// return) and launches. None for an unknown mission.
    pub fn strike_schedule(&self, id: u32) -> Option<MissionSchedule> {
        let m = self.world.resource::<Plans>().missions.get(&id)?;
        let s = self.world.resource::<StrikePlans>();
        let st = s.state.get(&id).cloned().unwrap_or_default();
        let plan = s.plans.get(&id).copied().unwrap_or_default();
        let t = self.tick();
        let tot = self.mission_tot(id);
        let chosen = tot.filter(|x| x.1).map(|x| x.0);
        let zone = m.kind.zone();
        let air: Vec<Unit> = m.legs.keys().filter_map(|u| self.unit(*u)).filter(|u| u.alive && matches!(u.motion, Motion::Air(_))).collect();
        let ready_n = air.iter().filter(|u| !matches!(u.task, Task::Grounded { .. }) || s.held.get(&u.id).is_some_and(|r| *r <= t)).count();
        let missing = if st.launched || plan.min_launch == 0 { 0 } else { (plan.min_launch as usize).saturating_sub(ready_n) as u8 };
        let mut by_flight: BTreeMap<u16, Vec<&Unit>> = BTreeMap::new();
        for u in &air { by_flight.entry(if plan.flight_size > 0 { st.flights.get(&u.id).copied().unwrap_or(u16::MAX) } else { 0 }).or_default().push(u); }
        let planned = self.needs_planning(id);
        // An aircraft has left: on station or beyond, or airborne and released by the planning
        // (every airborne one when the mission is not planned).
        let gone = |u: &Unit| m.legs.get(&u.id).is_some_and(|l| l.stage > 0) || (!matches!(u.task, Task::Grounded { .. }) && (!planned || st.cleared.contains(&u.id)));
        let mut flights = Vec::new();
        for (f, us) in by_flight {
            let departed = (plan.flight_size > 0 && st.left.contains_key(&f)) || us.iter().all(|u| gone(u));
            // Actual departure of the aircraft gone: their flight's; without flights, the first
            // release of the planned mission (point 23.2), else when the mission became active.
            let actual = |u: &Unit| if plan.flight_size > 0 { st.left.get(&f).copied() } else if gone(u) { st.left.get(&0).copied() } else { None }
                .or_else(|| gone(u).then(|| m.started.unwrap_or(m.created)));
            let mut depart: Option<Tick> = None;
            let mut arrive: Option<Tick> = None;
            let mut back: Option<Tick> = None;
            for u in &us {
                let left = actual(u);
                if let Some(x) = left { depart = Some(depart.map_or(x, |y| y.min(x))); }
                let Some(z) = zone else { continue };
                let (z, allowance) = self.air_leg(id, z);
                let d = (z.dist(u.lat, u.lon) - z.radius).max(0.0);
                let v = transit(u);
                let grounded = matches!(u.task, Task::Grounded { .. });
                let ready = if grounded { s.held.get(&u.id).copied().or(match u.task { Task::Grounded { until } if until != super::decks::AWAITING => Some(until), _ => None }).unwrap_or(t).max(t) } else { t };
                // Lot M31d (point 26.24): an aircraft on the ground with a custom plan, the plan's time.
                let way = if grounded { self.plan_transit_s(m, u) } else { None };
                let (go, go_dep) = way.map_or((d / v, d / (DEPART_SHARE * v)), |w| (w, w));
                let dep = match chosen { Some(x) => Tick(x.0.saturating_sub(ticks(go_dep + allowance + if grounded { TAKEOFF_S } else { 0.0 }))).max(ready), None => ready };
                let dep = left.map_or(dep, |x| x.min(t));
                if left.is_none() && missing == 0 { depart = Some(depart.map_or(dep, |x| x.min(dep))); }
                let arr = match chosen { Some(x) => Tick(x.0.max(t.0.saturating_add(ticks(go + allowance)))), None => Tick(dep.0.max(t.0).saturating_add(ticks(go + allowance + if grounded { TAKEOFF_S } else { 0.0 }))) };
                let arr = if missing > 0 && left.is_none() { None } else { Some(arr) };
                if let Some(a) = arr {
                    arrive = Some(arrive.map_or(a, |x| x.max(a)));
                    let home = u.home.map_or(0.0, |(la, lo, _)| (z.dist(la, lo) - z.radius).max(0.0));
                    let b = if self.release_line(id).is_some() {
                        Tick(a.0.saturating_sub(ticks(allowance)).saturating_add(ticks(home / v)))
                    } else { Tick(a.0 + ticks(STATION_S + home / v)) };
                    back = Some(back.map_or(b, |x| x.max(b)));
                }
            }
            let waiting = !departed && (missing > 0 || us.iter().any(|u| s.held.contains_key(&u.id)));
            flights.push(FlightSchedule { flight: if f == u16::MAX { 0 } else { f }, units: us.iter().map(|u| u.id).collect(), depart, departed, arrive, back, waiting });
        }
        let launches = s.fires.range((id, 0)..=(id, u32::MAX)).map(|((_, c), f)| LaunchSchedule {
            unit: f.unit, contact: *c, weapon: f.weapon, rounds: f.rounds, fire_at: f.fired.or(f.fire_at), arrive: f.arrive.or(f.fire_at.map(|x| Tick(x.0 + ticks(f.flight_s)))),
            fired: f.state == FireState::Fired, refused: f.state == FireState::Refused,
        }).collect();
        Some(MissionSchedule { mission: id, tot: tot.map(|x| x.0), tot_chosen: chosen.is_some(), late: st.late, missing, flights, launches })
    }

    /// Registry 48.10: earliest time on target the mission's aircraft can hold, read only (the
    /// package planner refuses an earlier one): for each aircraft alive, from when it is ready (now
    /// when airborne), take-off when on the ground, then transit to the zone's edge (or release
    /// line) at the speed of `strike_schedule`, as its arrival without a chosen time on target.
    /// None for an unknown mission, one without a zone or aircraft, or below its launch threshold.
    pub fn earliest_tot(&self, id: u32) -> Option<Tick> {
        let m = self.world.resource::<Plans>().missions.get(&id)?;
        let s = self.world.resource::<StrikePlans>();
        let st = s.state.get(&id);
        let plan = s.plans.get(&id).copied().unwrap_or_default();
        let t = self.tick();
        let (z, allowance) = self.air_leg(id, m.kind.zone()?);
        let air: Vec<Unit> = m.legs.keys().filter_map(|u| self.unit(*u)).filter(|u| u.alive && matches!(u.motion, Motion::Air(_))).collect();
        let ready_n = air.iter().filter(|u| !matches!(u.task, Task::Grounded { .. }) || s.held.get(&u.id).is_some_and(|r| *r <= t)).count();
        if !st.is_some_and(|x| x.launched) && plan.min_launch > 0 && ready_n < plan.min_launch as usize { return None; }
        air.iter().map(|u| {
            let d = (z.dist(u.lat, u.lon) - z.radius).max(0.0);
            let grounded = matches!(u.task, Task::Grounded { .. });
            let ready = if grounded { s.held.get(&u.id).copied().or(match u.task { Task::Grounded { until } if until != super::decks::AWAITING => Some(until), _ => None }).unwrap_or(t).max(t) } else { t };
            let go = if grounded { self.plan_transit_s(m, u) } else { None }.unwrap_or(d / transit(u));
            Tick(ready.0.saturating_add(ticks(go + allowance + if grounded { TAKEOFF_S } else { 0.0 })))
        }).max()
    }

    // ---------------------------------------------------------------- engine side

    /// Whether the mission's aircraft are under the planning (flights, threshold, chosen ToT).
    pub(crate) fn needs_planning(&self, id: u32) -> bool {
        let s = self.world.resource::<StrikePlans>();
        if s.plans.is_empty() && s.group_tot.is_empty() { return false; }
        s.plans.get(&id).is_some_and(|p| !p.is_empty())
            || self.world.resource::<Plans>().missions.get(&id).and_then(|m| m.links.coord).is_some_and(|g| s.group_tot.contains_key(&g))
    }

    /// Aircraft of a planned mission not yet allowed to start their transit.
    pub(crate) fn gated(&self, m: &MissionRec) -> BTreeSet<UnitId> {
        if !self.needs_planning(m.id) { return BTreeSet::new(); }
        let s = self.world.resource::<StrikePlans>();
        let cleared = s.state.get(&m.id).map(|x| &x.cleared);
        m.legs.iter().filter(|(u, l)| l.stage == 0 && !cleared.is_some_and(|c| c.contains(u)))
            .filter(|(u, _)| self.unit(**u).is_some_and(|x| matches!(x.motion, Motion::Air(_)))).map(|(u, _)| *u).collect()
    }

    /// An aircraft joins a planned active mission (from `assign`): on the ground, it is held there
    /// until the planning releases it.
    pub(crate) fn plan_hold(&mut self, unit: UnitId, mission: u32, t: Tick) {
        if !self.needs_planning(mission) { return; }
        self.hold_aircraft(unit, t);
    }

    fn hold_aircraft(&mut self, unit: UnitId, t: Tick) {
        let Some(&e) = self.index.get(&unit) else { return };
        let Some(u) = self.world.get::<Unit>(e).copied() else { return };
        if !matches!(u.motion, Motion::Air(_)) || self.world.resource::<StrikePlans>().held.contains_key(&unit) { return; }
        // An aircraft just over its base (scenario start, or about to land) is put on the ground,
        // as for a waiting mission (point 7.4).
        let Task::Grounded { until } = u.task else {
            if at_base(&u) {
                self.world.resource_mut::<StrikePlans>().held.insert(unit, t);
                self.exec(t, Command::HoldOnGround { unit, until: super::decks::AWAITING });
            }
            return;
        };
        let ready = if until == super::decks::AWAITING { t } else { until.max(t) };
        self.world.resource_mut::<StrikePlans>().held.insert(unit, ready);
        if let Some(mut x) = self.world.get_mut::<Unit>(e) { x.task = Task::Grounded { until: super::decks::AWAITING }; }
    }

    /// A held aircraft may take off (at the next tick, or when ready).
    fn unhold(&mut self, unit: UnitId, t: Tick) {
        let Some(ready) = self.world.resource_mut::<StrikePlans>().held.remove(&unit) else { return };
        if let Some(&e) = self.index.get(&unit) && let Some(mut x) = self.world.get_mut::<Unit>(e) && x.task == (Task::Grounded { until: super::decks::AWAITING }) {
            x.task = Task::Grounded { until: ready.max(t) };
        }
    }

    /// Once a second, after the links and before the missions run: holds and releases of the
    /// planned missions' aircraft, lateness.
    pub(crate) fn run_strike_plans(&mut self, t: Tick) {
        {
            let s = self.world.resource::<StrikePlans>();
            if s.plans.is_empty() && s.group_tot.is_empty() && s.held.is_empty() { return; }
        }
        // Aircraft held for a mission they are no longer waiting in go back to their own time.
        let held: Vec<UnitId> = self.world.resource::<StrikePlans>().held.keys().copied().collect();
        for u in held {
            let keep = self.unit(u).is_some_and(|x| x.alive) && self.mission_of(u).is_some_and(|mid| {
                self.needs_planning(mid) && self.world.resource::<Plans>().missions.get(&mid).is_some_and(|m| m.state == MissionState::Active && m.legs.get(&u).is_some_and(|l| l.stage == 0))
            });
            if keep { continue; }
            let waiting = self.mission_of(u).and_then(|mid| self.world.resource::<Plans>().missions.get(&mid).map(|m| m.state == MissionState::Waiting)).unwrap_or(false);
            if waiting { self.world.resource_mut::<StrikePlans>().held.remove(&u); } else { self.unhold(u, t); }
        }
        let ids: Vec<u32> = self.world.resource::<Plans>().missions.values().filter(|m| m.state == MissionState::Active).map(|m| m.id).collect();
        for id in ids { if self.needs_planning(id) { self.plan_mission(id, t); } }
    }

    fn plan_mission(&mut self, id: u32, t: Tick) {
        let m = self.world.resource::<Plans>().missions[&id].clone();
        let plan = self.strike_plan(id);
        let tot = self.release_time(id);
        let zone = m.kind.zone().map(|z| self.air_leg(id, z).0);
        let members: Vec<Unit> = m.legs.iter().filter(|(_, l)| l.stage == 0).filter_map(|(u, _)| self.unit(*u))
            .filter(|u| u.alive && matches!(u.motion, Motion::Air(_)) && u.task != Task::ReturnToBase).collect();
        let mut st = self.world.resource::<StrikePlans>().state.get(&id).cloned().unwrap_or_default();
        // Aircraft on the ground (or just over their base) not yet cleared are held there.
        for u in &members {
            if (matches!(u.task, Task::Grounded { .. }) || at_base(u)) && !st.cleared.contains(&u.id) { self.hold_aircraft(u.id, t); }
        }
        let members: Vec<Unit> = members.iter().filter_map(|u| self.unit(u.id)).collect();
        let held = self.world.resource::<StrikePlans>().held.clone();
        let grounded = |u: &Unit| matches!(u.task, Task::Grounded { .. });
        let ready = |u: &Unit| !grounded(u) || held.get(&u.id).is_some_and(|r| *r <= t);
        let geom = |u: &Unit| zone.map_or((0.0, transit(u)), |z| ((z.dist(u.lat, u.lon) - z.radius).max(0.0), transit(u)));
        // Departure for the chosen time on target.
        // Lot M31d (point 26.24): with a custom flight plan, the time of the plan from the base.
        let way = |u: &Unit| self.plan_transit_s(&m, u).unwrap_or_else(|| { let (d, v) = geom(u); d / (DEPART_SHARE * v) });
        let dep = |u: &Unit| tot.map(|x| Tick(x.0.saturating_sub(ticks(way(u) + if grounded(u) { TAKEOFF_S } else { 0.0 }))));
        let k = plan.flight_size as usize;
        if k > 0 {
            for u in &members {
                if st.flights.contains_key(&u.id) { continue; }
                let mut count: BTreeMap<u16, usize> = BTreeMap::new();
                for (x, f) in &st.flights { if m.legs.contains_key(x) && !st.left.contains_key(f) { *count.entry(*f).or_default() += 1; } }
                let f = count.iter().filter(|(_, n)| **n < k).map(|(f, _)| *f).next_back()
                    .unwrap_or_else(|| st.flights.values().chain(st.left.keys()).copied().max().map_or(0, |x| x + 1));
                st.flights.insert(u.id, f);
            }
        }
        let mut events: Vec<StrikeEventKind> = Vec::new();
        let mut release: Vec<UnitId> = Vec::new();
        let open: Vec<&Unit> = members.iter().filter(|u| !st.cleared.contains(&u.id)).collect();
        let gate = if st.launched { true } else {
            let have = members.iter().filter(|u| ready(u)).count().min(255) as u8;
            if have < plan.min_launch {
                if st.waiting_logged != Some(have) { events.push(StrikeEventKind::WaitingAircraft { have, need: plan.min_launch }); st.waiting_logged = Some(have); }
                false
            } else {
                st.launched = true;
                if plan.min_launch > 0 { events.push(StrikeEventKind::Launched { have }); }
                true
            }
        };
        if gate {
            if k == 0 {
                for u in &open { if ready(u) && dep(u).is_none_or(|d| t >= d) { release.push(u.id); } }
                // First release without flights: the mission's actual departure (point 23.2).
                if !release.is_empty() { st.left.entry(0).or_insert(t); }
            } else {
                let mut flights: BTreeMap<u16, Vec<&Unit>> = BTreeMap::new();
                for u in &open { flights.entry(st.flights.get(&u.id).copied().unwrap_or(0)).or_default().push(u); }
                for (f, us) in flights {
                    if !us.iter().all(|u| ready(u)) { continue; }
                    let d = us.iter().filter_map(|u| dep(u)).min();
                    if d.is_some_and(|d| t < d) { continue; }
                    release.extend(us.iter().map(|u| u.id));
                    st.left.entry(f).or_insert(t);
                    events.push(StrikeEventKind::FlightOff { flight: f, units: us.len().min(255) as u8 });
                }
            }
        }
        for u in &release { st.cleared.insert(*u); }
        // Lateness on the chosen time on target, while it is ahead.
        if let (Some(x), Some(z)) = (tot, zone) && t <= x {
            let mut worst = 0.0f64;
            for (uid, l) in m.legs.iter().filter(|(_, l)| l.stage <= 1) {
                let Some(u) = self.unit(*uid).filter(|u| u.alive && matches!(u.motion, Motion::Air(_))) else { continue };
                let d = (z.dist(u.lat, u.lon) - z.radius).max(0.0);
                if l.stage == 1 && d <= 0.0 { continue; }
                let v = transit(&u);
                let start = if st.cleared.contains(uid) || l.stage == 1 { secs(t) }
                    else { let r = held.get(uid).copied().unwrap_or(t).max(t); secs(r.max(dep(&u).unwrap_or(t))) };
                let est = start + if grounded(&u) { way(&u) * if self.plan_transit_s(&m, &u).is_some() { 1.0 } else { DEPART_SHARE } + TAKEOFF_S } else { d / v };
                worst = worst.max(est - secs(x));
            }
            if worst > LATE_TOLERANCE_S {
                st.late = Some(Tick(ticks(worst)));
                if !st.late_logged { st.late_logged = true; events.push(StrikeEventKind::Late { by: Tick(ticks(worst)) }); }
            } else { st.late = None; }
        }
        {
            let mut s = self.world.resource_mut::<StrikePlans>();
            s.state.insert(id, st);
            for k in events { s.events.push(StrikeEvent { tick: t, mission: id, kind: k }); }
        }
        for u in release { self.unhold(u, t); }
    }

    /// Point 7.14: the aircraft in transit of a mission with a chosen time on target trim their
    /// speed once a second (60 % to 100 % of transit speed) to reach the zone's edge on time.
    pub(crate) fn tot_trim(&self, m: &MissionRec, legs: &BTreeMap<UnitId, Leg>, t: Tick, out: &mut Vec<Command>) {
        let Some((zone, _)) = strike_zone(&m.kind) else { return };
        let Some(x) = self.release_time(m.id) else { return };
        let zone = self.air_leg(m.id, zone).0;
        if t >= x || self.custom_flight_plan(m.id).is_some() { return; }
        let rem = secs(Tick(x.0 - t.0));
        for (uid, _) in legs.iter().filter(|(_, l)| l.stage == 1) {
            let Some(u) = self.unit(*uid) else { continue };
            let Task::Goto { lat, lon, speed } = u.task else { continue };
            if !matches!(u.motion, Motion::Air(_)) || lat != zone.lat || lon != zone.lon { continue; }
            let d = zone.dist(u.lat, u.lon) - zone.radius;
            if d <= 0.0 { continue; }
            let v = transit(&u);
            let want = (d / rem).clamp(0.6 * v, v);
            if (want - speed).abs() > 3.0 { out.push(Command::Goto { unit: *uid, lat, lon, speed: want }); }
        }
    }

    /// Store the time on target the aircraft of a mission with launchers set by leaving.
    pub(crate) fn note_strike_tot(&mut self, id: u32, tot: Tick) {
        let mut s = self.world.resource_mut::<StrikePlans>();
        let st = s.state.entry(id).or_default();
        if st.tot.is_none_or(|x| x <= tot) { st.tot = Some(tot); }
    }

    /// Whether aircraft of the mission or of its group have yet to leave (launchers without a
    /// time on target wait for theirs).
    fn air_pending(&self, m: &MissionRec) -> bool {
        let p = self.world.resource::<Plans>();
        let air_left = |x: &MissionRec| matches!(x.state, MissionState::Active | MissionState::Waiting)
            && x.legs.iter().any(|(u, l)| l.stage == 0 && self.unit(*u).is_some_and(|u| u.alive && matches!(u.motion, Motion::Air(_))));
        match m.links.coord {
            Some(g) => p.missions.values().filter(|x| x.links.coord == Some(g)).any(air_left),
            None => air_left(m),
        }
    }

    /// Lot P12.2: a launch of a strike stays under the side's allowed escalation level, as the
    /// automatic fire does (`geopol::Caps::auto_ok`).
    fn geo_ok(&self, u: &Unit, tr: &super::sense::Track, t: Tick) -> bool {
        let geo = self.world.resource::<super::geopol::Geopolitics>();
        if !geo.enabled { return true; }
        let grid = self.world.resource::<super::geopol::GeoGrid>().0.clone();
        let caps = super::geopol::Caps { g: geo, grid: grid.as_deref(), plans: self.world.resource::<Plans>(), st: self.world.resource::<super::damage::Structures>() };
        caps.auto_ok(u, self.unit(tr.src).as_ref(), tr.lat, tr.lon, t)
    }

    /// Point 7.15, once a second: the launchers of a strike or SEAD mission (`launchers`, legs
    /// of `legs`) pick the targets of the zone and fire so that their rounds arrive on time.
    pub(crate) fn run_launchers(&mut self, m: &MissionRec, legs: &mut BTreeMap<UnitId, Leg>, launchers: &BTreeSet<UnitId>, t: Tick) {
        let Some((zone, domains)) = strike_zone(&m.kind) else { return };
        let side = m.side;
        let tot = self.mission_tot(m.id).map(|x| x.0);
        let pending = tot.is_none() && self.air_pending(m);
        let poly = self.world.resource::<super::shapes::Shapes>().missions.get(&m.id).cloned();
        let strike = matches!(m.kind, MissionKind::Strike { .. });
        let mut targets: Vec<super::sense::Track> = self.world.resource::<super::sense::Pictures>().0.get(&side).map(|p| p.confirmed().filter(|tr| {
            let dom = if tr.domain != 0 { tr.domain } else { tr.sensed };
            dom & domains != 0 && tr.solved && !self.neutral_track(tr) && if strike {
                in_strike_area(zone, poly.as_ref(), tr)
            } else { self.in_zone(poly.as_ref(), &zone, tr.lat, tr.lon) }
        }).cloned().collect()).unwrap_or_default();
        let models = self.world.resource::<super::weapons::WeaponModels>().0.clone();
        if strike { targets.sort_by_key(|tr| !tr.planned()); }
        let mut fires: BTreeMap<u32, FirePlan> = self.fire_plans(m.id).into_iter().collect();
        // Plans whose target left the zone or the picture, or whose shooter is gone, are dropped.
        fires.retain(|c, f| f.state != FireState::Planned || (targets.iter().any(|tr| tr.contact == *c) && launchers.contains(&f.unit)));
        // Rounds already promised by each shooter and weapon.
        let promised = |fires: &BTreeMap<u32, FirePlan>, u: UnitId, w: u32| fires.values().filter(|f| f.state == FireState::Planned && f.unit == u && f.weapon == w).map(|f| f.rounds).sum::<u32>();
        // New targets: the first launcher (by id) with a weapon in reach takes each.
        for tr in &targets {
            if fires.contains_key(&tr.contact) { continue; }
            let dom = if tr.domain != 0 { tr.domain } else { tr.sensed };
            let Some(d) = super::weapons::domain_index(dom & domains) else { continue };
            'shooters: for &uid in launchers {
                let Some(u) = self.unit(uid).filter(|u| u.alive) else { continue };
                // Rules of engagement as for an ordered fire.
                let roe = self.world.resource::<super::weapons::Roe>().of(&u, self.world.resource::<super::weapons::Doctrine>());
                let allowed = match roe { super::weapons::RoeLevel::Hold => false, super::weapons::RoeLevel::Tight => tr.class == super::sense::Class::Identified || tr.planned(), super::weapons::RoeLevel::Free => true };
                if !allowed || !self.geo_ok(&u, tr, t) { continue; }
                let dist = super::motion::distance(u.lat, u.lon, tr.lat, tr.lon);
                let Some(a) = self.world.resource::<super::weapons::Arsenals>().0.get(&uid).cloned() else { continue };
                for (li, w) in self.strike_launchers(uid, if d == 1 { SURFACE } else { LAND }) {
                    let Some(wm) = models.get(w as usize) else { continue };
                    if wm.range_max[d] <= 0.0 || dist > wm.range_max[d] || dist < wm.range_min[d] { continue; }
                    let left = a.rounds(w).saturating_sub(promised(&fires, uid, w));
                    if left == 0 { continue; }
                    let rounds = self.world.resource::<super::weapons::WeaponDoctrine>().rounds(side, uid, d).max(1).min(left);
                    let flight_s = flight_time(&models, w, d, dist, u.alt.max(10.0), tr.alt.max(0.0));
                    fires.insert(tr.contact, FirePlan { unit: uid, launcher: li, weapon: w, rounds, domain: d as u8, dist, flight_s, fire_at: None,
                        state: FireState::Planned, fired: None, arrive: None });
                    break 'shooters;
                }
            }
        }
        // Launch times, and the launches due.
        let mut shots = Vec::new();
        for (c, f) in fires.iter_mut().filter(|(_, f)| f.state == FireState::Planned) {
            let (Some(u), Some(tr)) = (self.unit(f.unit), targets.iter().find(|x| x.contact == *c)) else { continue };
            let dist = super::motion::distance(u.lat, u.lon, tr.lat, tr.lon);
            let d = f.domain as usize;
            let wm = &models[f.weapon as usize];
            if dist > wm.range_max[d] || dist < wm.range_min[d] { f.fire_at = None; continue; }
            if (dist - f.dist).abs() > 1000.0 { f.flight_s = flight_time(&models, f.weapon, d, dist, u.alt.max(10.0), tr.alt.max(0.0)); f.dist = dist; }
            f.fire_at = match tot { Some(x) => Some(Tick(x.0.saturating_sub(ticks(f.flight_s)))), None if pending => None, None => Some(t) };
            // Lot P12.2: the side's allowed escalation level, checked again at the launch.
            if f.fire_at.is_some_and(|x| x <= t) && self.geo_ok(&u, tr, t) { shots.push((tr, *f)); }
        }
        let mut events: Vec<StrikeEventKind> = Vec::new();
        let mut late: Option<f64> = None;
        let mut busy: BTreeSet<(UnitId, u16)> = BTreeSet::new();
        if strike { shots.sort_by_key(|(tr, _)| !tr.planned()); }
        for (tr, f) in shots {
            let c = tr.contact;
            // One salvo at a time per launcher: another waits for the next second.
            let free = self.world.resource::<super::weapons::Arsenals>().0.get(&f.unit).and_then(|a| a.launchers.get(f.launcher as usize)).is_some_and(|l| l.salvo.is_none());
            if !free || !busy.insert((f.unit, f.launcher)) { continue; }
            let aim = if self.loiter_endurance(f.weapon).is_some() && poly.is_none() {
                Aim::Area { lat: zone.lat, lon: zone.lon, radius: zone.radius }
            } else if strike && models[f.weapon as usize].seeker.is_some() {
                Aim::Unit(tr.src)
            } else { Aim::Contact(c) };
            let ok = self.exec(t, Command::Fire { unit: f.unit, launcher: f.launcher, aim, salvo: f.rounds });
            let cycle = self.world.resource::<super::weapons::Arsenals>().0.get(&f.unit).and_then(|a| a.launchers.get(f.launcher as usize)).map_or(0, |l| l.cycle);
            let x = fires.get_mut(&c).expect("listed");
            if ok {
                let arrive = Tick(t.0 + ticks(f.flight_s) + cycle * u64::from(f.rounds.saturating_sub(1)));
                *x = FirePlan { state: FireState::Fired, fired: Some(t), arrive: Some(arrive), ..f };
                events.push(StrikeEventKind::Fired { unit: f.unit, contact: c, rounds: f.rounds, arrive });
                if let Some(l) = legs.get_mut(&f.unit) { l.stage = 1; l.since = t; }
                if let Some(tt) = tot { let by = secs(arrive) - secs(tt); if by > LATE_TOLERANCE_S { late = Some(late.map_or(by, |y: f64| y.max(by))); } }
            } else {
                *x = FirePlan { state: FireState::Refused, ..f };
            }
        }
        // A launcher is done when spent, or when it has nothing left to fire and its rounds have
        // arrived: once the mission's aircraft are done, or (without aircraft) after a quiet spell.
        let aircraft: Vec<&Leg> = legs.iter().filter(|(u, _)| !launchers.contains(u)).map(|(_, l)| l).collect();
        let air_done = aircraft.iter().all(|l| l.stage == 2);
        let no_air = aircraft.is_empty();
        let mut done: Vec<UnitId> = Vec::new();
        for &uid in launchers {
            let Some(l) = legs.get(&uid) else { continue };
            if l.stage == 2 { continue; }
            let spent = self.strike_launchers(uid, domains).iter().all(|(_, w)| self.world.resource::<super::weapons::Arsenals>().0.get(&uid).is_none_or(|a| a.rounds(*w) == 0));
            let unfired = fires.values().any(|f| f.unit == uid && f.state == FireState::Planned);
            let last = fires.values().filter(|f| f.unit == uid).filter_map(|f| f.arrive).max();
            let arrived = last.is_none_or(|a| t.0 >= a.0 + ticks(60.0));
            let quiet = l.stage == 1 && t.0.saturating_sub(l.since.0) >= ticks(LAUNCHER_IDLE_S);
            if spent || (!unfired && arrived && ((!no_air && air_done) || (no_air && quiet))) { done.push(uid); }
        }
        for uid in done { if let Some(l) = legs.get_mut(&uid) { l.stage = 2; l.since = t; } }
        let mut s = self.world.resource_mut::<StrikePlans>();
        let keys: Vec<(u32, u32)> = s.fires.range((m.id, 0)..=(m.id, u32::MAX)).map(|(k, _)| *k).collect();
        for k in keys { s.fires.remove(&k); }
        for (c, f) in fires { s.fires.insert((m.id, c), f); }
        if let Some(by) = late {
            let st = s.state.entry(m.id).or_default();
            st.late = Some(Tick(ticks(by).max(st.late.map_or(0, |x| x.0))));
            if !st.late_logged { st.late_logged = true; events.push(StrikeEventKind::Late { by: Tick(ticks(by)) }); }
        }
        for k in events { s.events.push(StrikeEvent { tick: t, mission: m.id, kind: k }); }
    }
}

/// An aircraft in the air just over its home base, low (within 3 km and 500 m, as `missions::hold`).
fn at_base(u: &Unit) -> bool {
    !matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase) && u.home.is_some_and(|(la, lo, h)| super::motion::distance(u.lat, u.lon, la, lo) < 3000.0 && u.alt < h + 500.0)
}

/// A weapon that makes its carrier a launcher of a strike against the domains (bits).
pub(crate) fn long_range(m: &WeaponModel, domains: u8) -> bool {
    if m.decoy.is_some() || matches!(m.kind, WeaponKind::Gun | WeaponKind::Decoy | WeaponKind::Mine | WeaponKind::Contact | WeaponKind::Torpedo) { return false; }
    [(SURFACE, 1usize), (LAND, 2usize)].iter().any(|&(b, d)| domains & b != 0 && m.range_max[d] >= LONG_RANGE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::save::Snapshot;

    #[test]
    fn a_save_of_format_38_is_read_without_strike_planning() {
        let mut e = Engine::new(7);
        e.run_until(Tick(250));
        let snap = e.snapshot();
        let bytes = snap.to_bytes();
        let mut raw = lz4_flex::decompress_size_prepended(&bytes[20..]).unwrap();
        // Registry 26.73: the whole end of the image from the strike planning on (format 39 and later).
        let tail = bincode::serialize(&StrikePlans::default()).unwrap();
        assert!(raw[raw.len() - crate::engine::save::tail_len(&snap, "strike_plans")..].starts_with(&tail));
        raw.truncate(raw.len() - crate::engine::save::tail_len(&snap, "strike_plans"));
        let mut old = bytes[..8].to_vec();
        old.extend_from_slice(&38u32.to_le_bytes());
        old.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
        assert_eq!(Snapshot::from_bytes(&old).unwrap(), snap);
    }

    #[test]
    fn flight_time_of_indirect_fire_is_the_lob() {
        let m = WeaponModel { kind: WeaponKind::Indirect, range_max: [0.0, 0.0, 300_000.0, 0.0], ..test_model() };
        let t = flight_time(&[m], 0, 2, 200_000.0, 10.0, 0.0);
        assert_eq!(t, super::super::weapons::lob(200_000.0, 300_000.0).1);
        let plain = WeaponModel { speed: 250.0, range_max: [0.0, 0.0, 100_000.0, 0.0], ..test_model() };
        assert_eq!(flight_time(&[plain], 0, 2, 50_000.0, 10.0, 0.0), 200.0);
    }

    fn test_model() -> WeaponModel {
        WeaponModel { name: String::new(), kind: WeaponKind::Missile, range_min: [0.0; 4], range_max: [0.0; 4], speed: 1.0, explosive: 0.0, pok: [0.0; 4],
            needs_channel: false, kin: None, profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None,
            lethal_radius: 0.0, decoy: None, cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 0.0, rcs: 0.0 }
    }
}
