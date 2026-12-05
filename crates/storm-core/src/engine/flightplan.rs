//! Flight plans of the air missions (point 7.12 of the register).
//!
//! Every air mission (combat air patrol, sweep, strike, suppression, escort, reconnaissance,
//! airborne early warning, tanker) has a flight plan: departure, transit legs, initial point,
//! attack or station leg, egress legs, return. Each waypoint carries the altitude and the speed of
//! the leg that starts from it (the departure carries those of the first leg; the return none).
//!
//! - **Generated plan.** Without anything set, the engine shows the plan it flies today (no
//!   change of behaviour, so that the scenarios and saves without a plan keep their fingerprints):
//!   a strike or suppression goes from its base to the zone at transit speed and the mission's
//!   altitude, through an initial point `IP_DIST` before the edge of the zone on the way in
//!   (display only: it lies on the straight way), attacks, then goes home; a patrol, sweep, early
//!   warning or tanker mission goes to its racetrack (two station points across the zone, as
//!   flown by `missions`) and flies it at patrol speed; a reconnaissance goes to the zone and
//!   searches it; an escort follows its lead (its plan is shown, not edited). The aircraft of a
//!   mission with a generated plan, the AI's included, keep the code of `missions` unchanged.
//! - **Custom plan.** The player edits the plan on the map (move, insert, delete waypoints) or in
//!   the table (altitude, speed of each leg), and may reset it to the generated plan
//!   (`Command::EditFlightPlan`, planning at the headquarters: no order delay); a scenario may
//!   give the waypoints of a mission (`waypoints`). The first edit takes the generated plan of the
//!   moment as its base. The departure, the target point (centre of the zone) and the return stay
//!   where they are (each aircraft leaves from where it is and goes home to its own base); the
//!   initial point, transit, station and egress points move. The aircraft then fly the plan:
//!   transit points in order (from the first when near their base, else from the point that gives
//!   the shortest way to the target), the station points in a loop, the egress points before going
//!   home. At bingo fuel an aircraft goes straight home (H). Coordinated times on target (points
//!   7.3, 7.14) leave the speeds of a custom plan as the player set them (H).
//!
//! Saved in format 44 (`Snapshot::flight_plans`); enters the state fingerprint only once a custom
//! plan exists.
//!
//! Simulation hypotheses (H): `IP_DIST`, `NEAR_HOME`, `MAX_WPS`, the speed and altitude bounds,
//! straight home at bingo, custom speeds over the coordinated times on target.

use super::missions::{Leg, MissionKind, MissionRec, Plans, Zone, AIR_PATROL, AIR_TRANSIT, WP_REACHED};
use super::{Command, Engine, Motion, Task, Tick, Unit, UnitId};
use crate::math;
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Distance of the generated initial point before the edge of a strike's zone (m, H).
pub const IP_DIST: f64 = 40_000.0;
/// An aircraft starting its plan within this distance of its base flies it from the first point (m, H).
pub const NEAR_HOME: f64 = 30_000.0;
/// Most waypoints between the departure and the return (H).
pub const MAX_WPS: usize = 30;
/// Bounds of the speed (m/s) and altitude (m) of a leg (H).
pub const SPEED_MIN: f64 = 40.0;
pub const SPEED_MAX: f64 = 1200.0;
pub const ALT_MIN: f64 = 30.0;
pub const ALT_MAX: f64 = 25_000.0;

/// Kind of a waypoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WpKind { Departure, Initial, Transit, Target, Station, Egress, Return }

impl WpKind {
    pub fn code(self) -> &'static str {
        match self {
            WpKind::Departure => "departure", WpKind::Initial => "ip", WpKind::Transit => "transit", WpKind::Target => "target",
            WpKind::Station => "station", WpKind::Egress => "egress", WpKind::Return => "return",
        }
    }
    /// Scenario names (English or French).
    pub fn parse(s: &str) -> Option<WpKind> {
        match s {
            "ip" | "initial" | "pi" | "point-initial" => Some(WpKind::Initial),
            "transit" => Some(WpKind::Transit),
            "station" | "hippodrome" | "racetrack" => Some(WpKind::Station),
            "egress" | "sortie" | "degagement" | "dégagement" => Some(WpKind::Egress),
            _ => None,
        }
    }
    /// Whether the player may move or delete it.
    pub fn movable(self) -> bool { matches!(self, WpKind::Initial | WpKind::Transit | WpKind::Station | WpKind::Egress) }
}

/// A waypoint (radians, metres, m/s): altitude (None: kept as it is) and speed of the leg that
/// starts from it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FlightWp { pub lat: f64, pub lon: f64, pub alt: Option<f64>, pub speed: f64, pub kind: WpKind }

/// The plan of a mission between its departure and its return: the first leg's altitude and
/// speed, then the waypoints (one `Target`, or one run of `Station` points).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FlightPlan { pub dep_alt: Option<f64>, pub dep_speed: f64, pub wps: Vec<FlightWp> }

impl FlightPlan {
    /// Index of the waypoint the transit leads to: the target, or the first station point.
    pub fn goal(&self) -> Option<usize> { self.wps.iter().position(|w| matches!(w.kind, WpKind::Target | WpKind::Station)) }
    /// Indices of the station points.
    pub fn stations(&self) -> Vec<usize> { (0..self.wps.len()).filter(|i| self.wps[*i].kind == WpKind::Station).collect() }
    /// Indices of the egress points.
    pub fn egress(&self) -> Vec<usize> { (0..self.wps.len()).filter(|i| self.wps[*i].kind == WpKind::Egress).collect() }
    /// Altitude and speed of the leg that leads to waypoint `i`.
    pub fn leg_to(&self, i: usize) -> (Option<f64>, f64) {
        if i == 0 { (self.dep_alt, self.dep_speed) } else { (self.wps[i - 1].alt, self.wps[i - 1].speed) }
    }
    /// Whether the plan has the shape of its mission: transit points, the target or a run of
    /// station points, egress points.
    pub fn valid(&self, standing: bool) -> bool {
        if self.wps.len() > MAX_WPS { return false; }
        let mut phase = 0u8; // 0 transit, 1 goal, 2 egress
        let mut goals = 0;
        for w in &self.wps {
            match w.kind {
                WpKind::Initial | WpKind::Transit => if phase != 0 { return false; },
                WpKind::Target => { if standing || phase != 0 { return false; } phase = 1; goals += 1; }
                WpKind::Station => { if !standing || phase == 2 { return false; } phase = 1; goals += 1; }
                WpKind::Egress => { if phase == 0 { return false; } phase = 2; }
                WpKind::Departure | WpKind::Return => return false,
            }
        }
        if standing { goals >= 1 } else { goals == 1 }
    }
}

/// An edit of a mission's plan (indices of the full list: 0 the departure, then the waypoints, then
/// the return). The kind of an inserted point follows from where it is inserted.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum WpEdit {
    /// Insert a point before index `at` (1 to the return's index).
    Insert { at: u8, lat: f64, lon: f64 },
    /// Move a movable point.
    Move { at: u8, lat: f64, lon: f64 },
    /// Altitude (None: kept as it is) and speed of the leg that starts from point `at`.
    Leg { at: u8, alt: Option<f64>, speed: f64 },
    /// Delete a movable point (not the last station point).
    Delete { at: u8 },
    /// Back to the generated plan.
    Reset,
}

/// The plan in force of a mission, whether it is custom, and the origin of its departure and return.
pub type PlanInForce = (FlightPlan, bool, Option<(f64, f64)>);

/// Custom plans by mission (saved, format 44).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FlightPlans { pub custom: BTreeMap<u32, FlightPlan> }

/// Missions whose aircraft fly a racetrack.
pub fn standing(kind: &MissionKind) -> bool { matches!(kind, MissionKind::AirPatrol { .. } | MissionKind::Sweep { .. } | MissionKind::Aew { .. } | MissionKind::Tanker { .. }) }

/// Whether a mission has a flight plan (air missions), and whether the player may edit it.
pub fn has_plan(kind: &MissionKind) -> bool {
    matches!(kind, MissionKind::AirPatrol { .. } | MissionKind::Sweep { .. } | MissionKind::Strike { .. } | MissionKind::Sead { .. } | MissionKind::Escort { .. }
        | MissionKind::Recon { .. } | MissionKind::Aew { .. } | MissionKind::Tanker { .. })
}
pub fn editable(kind: &MissionKind) -> bool { has_plan(kind) && !matches!(kind, MissionKind::Escort { .. }) }

/// The racetrack of a standing mission, as flown by `missions` (north-west to south-east).
pub fn racetrack(zone: &Zone) -> [(f64, f64); 2] { [zone.at(math::PI * 1.75, zone.radius * 0.6), zone.at(math::PI * 0.75, zone.radius * 0.6)] }

/// The plan the engine flies for a mission today, from `origin` (the base of its first aircraft).
pub fn generate(kind: &MissionKind, origin: Option<(f64, f64)>, lead_zone: Option<Zone>) -> Option<FlightPlan> {
    let wp = |(lat, lon): (f64, f64), alt: Option<f64>, speed: f64, kind: WpKind| FlightWp { lat, lon, alt, speed, kind };
    match kind {
        MissionKind::AirPatrol { zone, alt } | MissionKind::Sweep { zone, alt } | MissionKind::Aew { zone, alt } | MissionKind::Tanker { zone, alt } => {
            let [a, b] = racetrack(zone);
            Some(FlightPlan { dep_alt: Some(*alt), dep_speed: AIR_TRANSIT, wps: vec![wp(a, Some(*alt), AIR_PATROL, WpKind::Station), wp(b, Some(*alt), AIR_PATROL, WpKind::Station)] })
        }
        MissionKind::Strike { zone, alt, .. } | MissionKind::Sead { zone, alt } => {
            let mut wps = Vec::new();
            if let Some((la, lo)) = origin {
                let (d, _) = super::motion::distance_bearing(zone.lat, zone.lon, la, lo);
                if d > zone.radius + IP_DIST * 1.5 {
                    let (_, brg) = super::motion::distance_bearing(zone.lat, zone.lon, la, lo);
                    wps.push(wp(zone.at(brg, zone.radius + IP_DIST), Some(*alt), AIR_TRANSIT, WpKind::Initial));
                }
            }
            wps.push(wp((zone.lat, zone.lon), Some(*alt), AIR_TRANSIT, WpKind::Target));
            Some(FlightPlan { dep_alt: Some(*alt), dep_speed: AIR_TRANSIT, wps })
        }
        MissionKind::Recon { zone } => Some(FlightPlan { dep_alt: None, dep_speed: AIR_TRANSIT, wps: vec![wp((zone.lat, zone.lon), None, AIR_TRANSIT, WpKind::Target)] }),
        MissionKind::Escort { .. } => {
            let z = lead_zone?;
            Some(FlightPlan { dep_alt: None, dep_speed: AIR_TRANSIT, wps: vec![wp((z.lat, z.lon), None, AIR_TRANSIT, WpKind::Target)] })
        }
        _ => None,
    }
}

fn clamp_speed(v: f64) -> f64 { if v.is_finite() { v.clamp(SPEED_MIN, SPEED_MAX) } else { AIR_TRANSIT } }
fn clamp_alt(a: Option<f64>) -> Option<f64> { a.filter(|x| x.is_finite()).map(|x| x.clamp(ALT_MIN, ALT_MAX)) }

/// Apply an edit to a plan; false when it does not fit.
pub fn apply_edit(p: &mut FlightPlan, standing: bool, e: WpEdit) -> bool {
    let n = p.wps.len();
    let ok_pos = |lat: f64, lon: f64| lat.is_finite() && lon.is_finite() && lat.abs() <= math::PI / 2.0 && lon.abs() <= math::PI * 2.0;
    match e {
        WpEdit::Insert { at, lat, lon } => {
            let at = at as usize;
            if at == 0 || at > n + 1 || n >= MAX_WPS || !ok_pos(lat, lon) { return false; }
            let i = at - 1; // index in `wps`
            let before = if i == 0 { None } else { Some(p.wps[i - 1].kind) };
            let after = p.wps.get(i).map(|w| w.kind);
            let kind = match (before, after) {
                (Some(WpKind::Station), Some(WpKind::Station)) => WpKind::Station,
                (Some(WpKind::Target | WpKind::Station | WpKind::Egress), _) => WpKind::Egress,
                _ => WpKind::Transit,
            };
            let (alt, speed) = p.leg_to(i);
            p.wps.insert(i, FlightWp { lat, lon, alt, speed, kind });
        }
        WpEdit::Move { at, lat, lon } => {
            let Some(w) = (at as usize).checked_sub(1).and_then(|i| p.wps.get_mut(i)) else { return false };
            if !w.kind.movable() || !ok_pos(lat, lon) { return false; }
            w.lat = lat;
            w.lon = lon;
        }
        WpEdit::Leg { at, alt, speed } => {
            let (alt, speed) = (clamp_alt(alt), clamp_speed(speed));
            if at == 0 { p.dep_alt = alt; p.dep_speed = speed; }
            else { let Some(w) = p.wps.get_mut(at as usize - 1) else { return false }; w.alt = alt; w.speed = speed; }
        }
        WpEdit::Delete { at } => {
            let Some(i) = (at as usize).checked_sub(1).filter(|i| *i < n) else { return false };
            if !p.wps[i].kind.movable() { return false; }
            if p.wps[i].kind == WpKind::Station && p.stations().len() <= 1 { return false; }
            p.wps.remove(i);
        }
        WpEdit::Reset => return false,
    }
    p.valid(standing)
}

impl Engine {
    /// Base (else position) of the first aircraft of a mission, the origin of its generated plan.
    fn plan_origin(&self, m: &MissionRec) -> Option<(f64, f64)> {
        m.legs.keys().filter_map(|u| self.unit(*u)).find(|u| u.alive && matches!(u.motion, Motion::Air(_)))
            .map(|u| u.home.map_or((u.lat, u.lon), |(la, lo, _)| (la, lo)))
    }

    /// The plan the engine generates for a mission (None for a mission without one).
    pub fn generated_flight_plan(&self, id: u32) -> Option<FlightPlan> {
        let m = self.world.resource::<Plans>().missions.get(&id)?;
        let lead_zone = match m.kind { MissionKind::Escort { lead } => self.world.resource::<Plans>().missions.get(&lead).and_then(|l| l.kind.zone()), _ => None };
        generate(&m.kind, self.plan_origin(m), lead_zone)
    }

    /// The custom plan of a mission, if any.
    pub fn custom_flight_plan(&self, id: u32) -> Option<&FlightPlan> { self.world.resource::<FlightPlans>().custom.get(&id) }

    /// The plan in force of a mission (custom, else generated), whether it is custom, and the
    /// origin shown for its departure and return (base of its first aircraft).
    pub fn flight_plan(&self, id: u32) -> Option<PlanInForce> {
        let m = self.world.resource::<Plans>().missions.get(&id)?;
        let origin = self.plan_origin(m);
        match self.custom_flight_plan(id) {
            Some(p) => Some((p.clone(), true, origin)),
            None => self.generated_flight_plan(id).map(|p| (p, false, origin)),
        }
    }

    /// Give a mission a custom plan (scenario).
    pub fn set_flight_plan(&mut self, id: u32, plan: FlightPlan) -> Result<(), String> {
        let m = self.world.resource::<Plans>().missions.get(&id).ok_or("no such mission")?;
        if !editable(&m.kind) { return Err("this mission has no editable flight plan".into()); }
        if !plan.valid(standing(&m.kind)) { return Err("flight plan of the wrong shape (transit points, then the target or the station points, then egress points)".into()); }
        self.world.resource_mut::<FlightPlans>().custom.insert(id, plan);
        self.restart_plan(id);
        Ok(())
    }

    /// `Command::EditFlightPlan`.
    pub(crate) fn edit_flight_plan(&mut self, id: u32, e: WpEdit) -> bool {
        let Some(m) = self.world.resource::<Plans>().missions.get(&id) else { return false };
        if !editable(&m.kind) || !matches!(m.state, super::missions::MissionState::Active | super::missions::MissionState::Waiting) { return false; }
        let st = standing(&m.kind);
        if e == WpEdit::Reset {
            if self.world.resource_mut::<FlightPlans>().custom.remove(&id).is_none() { return false; }
            self.restart_plan(id);
            return true;
        }
        let Some(mut p) = self.custom_flight_plan(id).cloned().or_else(|| self.generated_flight_plan(id)) else { return false };
        if !apply_edit(&mut p, st, e) { return false; }
        self.world.resource_mut::<FlightPlans>().custom.insert(id, p);
        self.restart_plan(id);
        true
    }

    /// After a change of plan, the aircraft of the mission pick their next point again.
    fn restart_plan(&mut self, id: u32) {
        let mut pl = self.world.resource_mut::<Plans>();
        let Some(m) = pl.missions.get_mut(&id) else { return };
        let st = standing(&m.kind);
        for l in m.legs.values_mut() { if l.stage == 0 || l.stage == 3 || (st && l.stage == 1) { l.wp = 0; } }
    }

    /// One aircraft of a mission with a custom plan (or in its egress): fly the plan. Returns
    /// whether the plan steered it (else the mission's own code does).
    pub(crate) fn follow_plan(&self, m: &MissionRec, u: &Unit, leg: &mut Leg, t: Tick, out: &mut Vec<Command>) -> bool {
        let plan = self.custom_flight_plan(m.id).filter(|_| editable(&m.kind));
        // Egress (stage 3): its points in order, then home.
        if leg.stage == 3 {
            let eg = plan.map(|p| p.egress()).unwrap_or_default();
            let cur = (leg.wp as usize).checked_sub(1).filter(|i| eg.contains(i)).or_else(|| eg.first().copied());
            let Some((p, c)) = plan.zip(cur) else { home(u, leg, out); return true };
            let w = p.wps[c];
            if near(u, &w) {
                match eg.iter().find(|i| **i > c) { Some(&n) => { leg.wp = (n + 1) as u8; fly(u, p, n, out); } None => home(u, leg, out) }
            } else if leg.wp as usize != c + 1 || u.task == Task::Idle { leg.wp = (c + 1) as u8; fly(u, p, c, out); }
            return true;
        }
        let Some(p) = plan else { return false };
        let Some(g) = p.goal() else { return false };
        let st = standing(&m.kind);
        match leg.stage {
            0 => {
                let first = leg.wp == 0 || leg.wp as usize > g + 1;
                if first {
                    if matches!(m.kind, MissionKind::Sweep { .. } | MissionKind::Strike { .. } | MissionKind::Sead { .. }) { out.push(Command::SetRoe { unit: u.id, level: super::weapons::RoeLevel::Free }); }
                    let c = start_index(u, p, g);
                    leg.since = t;
                    return self.next_leg(m, u, leg, p, c, g, t, out);
                }
                let c = leg.wp as usize - 1;
                if near(u, &p.wps[c]) && c < g { return self.next_leg(m, u, leg, p, c + 1, g, t, out); }
                if near(u, &p.wps[c]) && st { leg.stage = 1; leg.since = t; return self.station(m, u, leg, p, t, out); }
                if u.task == Task::Idle { fly(u, p, c, out); }
                true
            }
            1 if st => self.station(m, u, leg, p, t, out),
            _ => false,
        }
    }

    /// Head for point `c` of the plan in transit; at the target, the mission's own attack takes over.
    #[allow(clippy::too_many_arguments)]
    fn next_leg(&self, m: &MissionRec, u: &Unit, leg: &mut Leg, p: &FlightPlan, c: usize, g: usize, t: Tick, out: &mut Vec<Command>) -> bool {
        leg.wp = (c + 1) as u8;
        fly(u, p, c, out);
        if c == g && !standing(&m.kind) {
            // Over to the strike or reconnaissance of `missions`, as when it starts its transit.
            leg.stage = 1;
            leg.since = t;
            leg.wp = 0;
            leg.rounds = match &m.kind {
                MissionKind::Strike { domains, .. } => self.rounds_for(u.id, *domains),
                MissionKind::Sead { .. } => self.rounds_for(u.id, super::sense::SURFACE | super::sense::LAND),
                _ => leg.rounds,
            };
        }
        true
    }

    /// On station: the station points in a loop (a sweep goes home after 20 min, as in `missions`).
    fn station(&self, m: &MissionRec, u: &Unit, leg: &mut Leg, p: &FlightPlan, t: Tick, out: &mut Vec<Command>) -> bool {
        if matches!(m.kind, MissionKind::Sweep { .. }) && t.0.saturating_sub(leg.since.0) >= 20 * 60 * 100 {
            out.push(Command::ReturnToBase { unit: u.id });
            leg.stage = 2;
            self.plan_egress(m, u, leg, out);
            return true;
        }
        let s = p.stations();
        let Some(&s0) = s.first() else { return false };
        let cur = (leg.wp as usize).checked_sub(1).filter(|i| s.contains(i));
        let c = match cur {
            Some(c) if near(u, &p.wps[c]) => { let k = s.iter().position(|i| *i == c).unwrap_or(0); s[(k + 1) % s.len()] }
            Some(c) => { if u.task == Task::Idle || !matches!(u.task, Task::Goto { .. }) { fly_station(u, p, &s, c, out); } return true; }
            None => s0,
        };
        leg.wp = (c + 1) as u8;
        fly_station(u, p, &s, c, out);
        true
    }

    /// An aircraft of a mission with a custom plan just sent home (`ReturnToBase` last in `out`):
    /// it flies the plan's egress points first.
    pub(crate) fn plan_egress(&self, m: &MissionRec, u: &Unit, leg: &mut Leg, out: &mut Vec<Command>) {
        if leg.stage != 2 || out.last() != Some(&Command::ReturnToBase { unit: u.id }) || !matches!(u.motion, Motion::Air(_)) { return; }
        let Some(p) = self.custom_flight_plan(m.id).filter(|_| editable(&m.kind)) else { return };
        let Some(&e0) = p.egress().first() else { return };
        out.pop();
        leg.stage = 3;
        leg.wp = (e0 + 1) as u8;
        fly(u, p, e0, out);
    }
}

fn near(u: &Unit, w: &FlightWp) -> bool { super::motion::distance(u.lat, u.lon, w.lat, w.lon) < WP_REACHED }

/// Go to point `i` with the altitude and speed of the leg leading to it.
fn fly(u: &Unit, p: &FlightPlan, i: usize, out: &mut Vec<Command>) {
    let (alt, spd) = p.leg_to(i);
    let w = p.wps[i];
    if let Some(a) = alt { out.push(Command::SetAltitude { unit: u.id, alt: a }); }
    out.push(Command::Goto { unit: u.id, lat: w.lat, lon: w.lon, speed: spd.min(u.max_speed) });
}

/// Go to station point `c`: the leg from the station point before it in the loop.
fn fly_station(u: &Unit, p: &FlightPlan, s: &[usize], c: usize, out: &mut Vec<Command>) {
    let k = s.iter().position(|i| *i == c).unwrap_or(0);
    let from = p.wps[s[(k + s.len() - 1) % s.len()]];
    let w = p.wps[c];
    if let Some(a) = from.alt { out.push(Command::SetAltitude { unit: u.id, alt: a }); }
    out.push(Command::Goto { unit: u.id, lat: w.lat, lon: w.lon, speed: from.speed.min(u.max_speed) });
}

fn home(u: &Unit, leg: &mut Leg, out: &mut Vec<Command>) {
    if u.home.is_some() { out.push(Command::ReturnToBase { unit: u.id }); } else { out.push(Command::Stop { unit: u.id }); }
    leg.stage = 2;
    leg.wp = 0;
}

/// First point an aircraft flies to: the first near its base, else the one that gives the
/// shortest way to the goal `g` from where it is.
fn start_index(u: &Unit, p: &FlightPlan, g: usize) -> usize {
    let near_home = u.home.is_none_or(|(la, lo, _)| super::motion::distance(u.lat, u.lon, la, lo) <= NEAR_HOME);
    if near_home || g == 0 { return 0; }
    let d = |a: &FlightWp, b: &FlightWp| super::motion::distance(a.lat, a.lon, b.lat, b.lon);
    let mut best = (f64::INFINITY, 0usize);
    for k in 0..=g {
        let rest: f64 = (k..g).map(|i| d(&p.wps[i], &p.wps[i + 1])).sum();
        let x = super::motion::distance(u.lat, u.lon, p.wps[k].lat, p.wps[k].lon) + rest;
        if x < best.0 { best = (x, k); }
    }
    best.1
}

/// A tanker of a tanker mission on the timeline (point 7.17): when it is (or is expected) on its
/// racetrack and until when, from its fuel (H: fuel above its bingo burnt at patrol speed and the
/// racetrack's altitude), and the fuel it can still give (kg).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TankerSlot { pub unit: UnitId, pub on_station: bool, pub from: Option<Tick>, pub until: Option<Tick>, pub offload: f64 }

/// A receiver going to a tanker of the mission or refuelling from it: since when, and when it
/// meets the tanker (now when in contact; else at transit speed).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rendezvous { pub receiver: UnitId, pub tanker: UnitId, pub mission: u32, pub contact: bool, pub since: Tick, pub meet: Tick }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TankerSchedule { pub tankers: Vec<TankerSlot>, pub rendezvous: Vec<Rendezvous> }

impl Engine {
    /// The tankers of a tanker mission and their rendezvous (None for another mission).
    pub fn tanker_schedule(&self, id: u32) -> Option<TankerSchedule> {
        let m = self.world.resource::<Plans>().missions.get(&id)?;
        let MissionKind::Tanker { zone, alt } = m.kind else { return None };
        let t = self.tick();
        let secs = |s: f64| Tick(t.0 + (s.max(0.0) / crate::time::TICK_S).round() as u64);
        let mut tankers = Vec::new();
        for (uid, leg) in &m.legs {
            let Some(u) = self.unit(*uid).filter(|u| u.alive && matches!(u.motion, Motion::Air(_))) else { continue };
            let Motion::Air(i) = u.motion else { continue };
            let on_station = leg.stage == 1 && !matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase);
            let v = AIR_TRANSIT.min(u.max_speed).max(1.0);
            let d = (zone.dist(u.lat, u.lon) - zone.radius).max(0.0);
            let from = if on_station { Some(leg.since.min(t)) } else if leg.stage == 2 { None } else {
                let grounded = matches!(u.task, Task::Grounded { .. });
                let ready = match u.task { Task::Grounded { until } if until == super::decks::AWAITING => None, Task::Grounded { until } => Some(until.max(t)), _ => Some(t) };
                let go = if grounded { super::strikes::TAKEOFF_S } else { 0.0 } + d / v;
                ready.map(|r| Tick(r.0 + (go / crate::time::TICK_S).round() as u64))
            };
            let until = from.and_then(|f| {
                let am = self.world.resource::<super::AirModels>().0.get(i as usize)?;
                let bingo = super::motion::bingo_fuel(am, &u);
                let burn_to = if on_station { 0.0 } else { am.flow_speed(alt, v) * d / v };
                let flow = am.flow_speed(alt, AIR_PATROL.min(u.max_speed)).max(1e-6);
                let left = (u.fuel - bingo - burn_to).max(0.0) / flow;
                Some(Tick(f.max(t).0 + (left / crate::time::TICK_S).round() as u64))
            });
            tankers.push(TankerSlot { unit: *uid, on_station, from, until, offload: self.tanker_offload(*uid).unwrap_or(0.0) });
        }
        let al = self.world.resource::<super::airlog::AirLogistics>();
        let rendezvous = al.refuel.iter().filter(|(_, r)| m.legs.contains_key(&r.tanker)).filter_map(|(rid, r)| {
            let (a, b) = (self.unit(*rid)?, self.unit(r.tanker)?);
            let d = super::motion::distance(a.lat, a.lon, b.lat, b.lon);
            let meet = if r.contact { t } else { secs((d - super::airlog::AAR_CONTACT).max(0.0) / AIR_TRANSIT.min(a.max_speed).max(1.0)) };
            Some(Rendezvous { receiver: *rid, tanker: r.tanker, mission: r.mission, contact: r.contact, since: r.since, meet })
        }).collect();
        Some(TankerSchedule { tankers, rendezvous })
    }
}
