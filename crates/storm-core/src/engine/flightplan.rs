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
//! Lot M31d (point 26.24, follow-ups of lot M24):
//! - **Time on target kept** (a): the first edit stores the time the plan takes from the departure
//!   to its target (or first station point), `PlanExt::ref_s`. Moving, inserting or deleting a
//!   point then recomputes the speeds of the legs up to the target, all by one factor, within the
//!   performance of the mission's aircraft (loiter speed to top speed at the leg's altitude, and
//!   `SPEED_MIN`, `SPEED_MAX`), so that the plan still takes that time; when the limits do not allow
//!   it, the speeds stay at the limit and `Engine::plan_timing` gives the shift, which the
//!   interface shows as a warning. A speed typed by the player is his: it sets the new time. With
//!   a chosen time on target, the speeds are left as they are and the departure of each aircraft
//!   follows from the time of its plan. Before any aircraft is assigned, the legs are not made
//!   faster than the transit speed (H).
//! - **Refuelling point** (b): a waypoint `WpKind::Refuel` names a tanker mission of the side; an
//!   aircraft reaching it goes to the nearest tanker of that mission on its racetrack
//!   (`Command::AirRefuel`, the join-up and transfer of `airlog`), then flies on to the next point;
//!   with no tanker there it flies on. The plan counts `REFUEL_S` for it. The chronology shows the
//!   rendezvous planned (`Engine::planned_refuels`, `Engine::planned_receivers`).
//! - **Escort plan** (c): an escort's plan is the route of the package it escorts, offset by
//!   `ESCORT_OFFSET` to the right and `ESCORT_ABOVE` higher. Registry 26.24 (rest): when the
//!   package has a custom plan, the escort flies this plan in transit (`Engine::escort_follow`:
//!   its points in order, at the package's speeds and altitudes plus `ESCORT_ABOVE`, a refuelling
//!   point flown over, H), until it reaches the target point or no aircraft of the package is
//!   in transit any more; it then flies with the package's aircraft, as before. Behind a generated
//!   plan it flies with the aircraft from the start (no change: same fingerprints). Its weapons
//!   stay free all along (it engages the threats it meets, as before); the plan re-orders a leg
//!   only at a waypoint or when the aircraft is idle, so that an engagement is not cut. Option `PlanExt::escort_jam` (point 26.10): the escort's
//!   aircraft switch their radar jammers on while an aircraft of the package is within a known air
//!   defence (reach and `airtactics::THREAT_MARGIN`). TA-05 (H): an escort already jamming
//!   covers the package's surface and land rounds until the last one leaves flight, even
//!   on the way home. Landing, reassignment or cancellation ends that cover.
//!
//! Simulation hypotheses (H): `IP_DIST`, `NEAR_HOME`, `MAX_WPS`, the speed and altitude bounds,
//! straight home at bingo, custom speeds over the coordinated times on target, `REFUEL_S`,
//! `ESCORT_OFFSET`, `ESCORT_ABOVE`, one factor for every leg up to the target.

use super::missions::{Leg, MissionKind, MissionRec, Plans, Zone, AIR_PATROL, AIR_TRANSIT, WP_REACHED};
use super::{Command, Engine, Motion, Task, Tick, Unit, UnitId};
use crate::math;
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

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
/// Time counted by the plan for the join-up and transfer at a refuelling point (s, H).
pub const REFUEL_S: f64 = 600.0;
/// Offset of an escort's plan from its package's route, to the right (m, H), and above it (m, H,
/// as the escort's own 1 000 m above its lead in `missions`).
pub const ESCORT_OFFSET: f64 = 5_000.0;
pub const ESCORT_ABOVE: f64 = 1_000.0;

/// Kind of a waypoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WpKind {
    Departure, Initial, Transit, Target, Station, Egress, Return,
    /// Lot M31d (point 26.24): refuelling from a tanker of the tanker mission `tanker`. Appended last.
    Refuel { tanker: u32 },
}

impl WpKind {
    pub fn code(self) -> &'static str {
        match self {
            WpKind::Departure => "departure", WpKind::Initial => "ip", WpKind::Transit => "transit", WpKind::Target => "target",
            WpKind::Station => "station", WpKind::Egress => "egress", WpKind::Return => "return", WpKind::Refuel { .. } => "refuel",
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
    pub fn movable(self) -> bool { matches!(self, WpKind::Initial | WpKind::Transit | WpKind::Station | WpKind::Egress | WpKind::Refuel { .. }) }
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
    /// Indices of the egress points (refuelling points after the target or the station included).
    pub fn egress(&self) -> Vec<usize> {
        let g = self.goal().unwrap_or(usize::MAX);
        (0..self.wps.len()).filter(|i| self.wps[*i].kind == WpKind::Egress || (*i > g && matches!(self.wps[*i].kind, WpKind::Refuel { .. }))).collect()
    }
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
                // A refuelling point on the way in, or on the way out (not between station points).
                WpKind::Refuel { .. } => if phase != 0 { phase = 2; },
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
    /// Lot M31d: insert a refuelling point on tanker mission `tanker` before index `at`. Appended last.
    InsertRefuel { at: u8, lat: f64, lon: f64, tanker: u32 },
}

/// The plan in force of a mission, whether it is custom, and the origin of its departure and return.
pub type PlanInForce = (FlightPlan, bool, Option<(f64, f64)>);

/// Custom plans by mission (saved, format 44).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FlightPlans { pub custom: BTreeMap<u32, FlightPlan> }

/// Missions whose aircraft fly a racetrack.
pub fn standing(kind: &MissionKind) -> bool { matches!(kind, MissionKind::AirPatrol { .. } | MissionKind::Sweep { .. } | MissionKind::Aew { .. } | MissionKind::Tanker { .. } | MissionKind::EwSupport { .. }) }

/// Whether a mission has a flight plan (air missions), and whether the player may edit it.
pub fn has_plan(kind: &MissionKind) -> bool {
    matches!(kind, MissionKind::AirPatrol { .. } | MissionKind::Sweep { .. } | MissionKind::Strike { .. } | MissionKind::Sead { .. } | MissionKind::Escort { .. }
        | MissionKind::Recon { .. } | MissionKind::Aew { .. } | MissionKind::Tanker { .. } | MissionKind::EwSupport { .. })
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
        MissionKind::EwSupport { zone, alt, speed, axis, .. } => {
            let (a, b) = super::missions::ew_track(zone, axis);
            let v = if *speed > 0.0 { *speed } else { AIR_PATROL };
            Some(FlightPlan { dep_alt: Some(*alt), dep_speed: AIR_TRANSIT, wps: vec![wp(a, Some(*alt), v, WpKind::Station), wp(b, Some(*alt), v, WpKind::Station)] })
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
        WpEdit::InsertRefuel { at, lat, lon, tanker } => {
            let at = at as usize;
            if at == 0 || at > n + 1 || n >= MAX_WPS || !ok_pos(lat, lon) { return false; }
            let (alt, speed) = p.leg_to(at - 1);
            p.wps.insert(at - 1, FlightWp { lat, lon, alt, speed, kind: WpKind::Refuel { tanker } });
        }
        WpEdit::Reset => return false,
    }
    p.valid(standing)
}

/// Lot M31d: timing references of the custom plans and escort jamming (saved, format 50).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PlanExt {
    /// Time (s) from the departure to the goal that the custom plan of each mission keeps.
    pub ref_s: BTreeMap<u32, f64>,
    /// Escort missions whose aircraft jam for their package (point 26.10).
    pub escort_jam: BTreeSet<u32>,
    /// Aircraft whose radar jammer the escort jamming switched on.
    pub jamming: BTreeSet<UnitId>,
}

impl PlanExt {
    pub fn is_empty(&self) -> bool { self.ref_s.is_empty() && self.escort_jam.is_empty() && self.jamming.is_empty() }
}

/// Planned time of a custom plan (s from the departure to its goal) and the time it must keep.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanTiming { pub reference: f64, pub planned: f64 }

/// Distance (m) of the leg that leads to waypoint `i` (from `origin` for the first; 0 without it).
pub fn leg_dist(p: &FlightPlan, origin: Option<(f64, f64)>, i: usize) -> f64 {
    let w = &p.wps[i];
    let from = if i == 0 { origin } else { Some((p.wps[i - 1].lat, p.wps[i - 1].lon)) };
    from.map_or(0.0, |(la, lo)| super::motion::distance(la, lo, w.lat, w.lon))
}

/// Time (s) the plan takes from `origin` to waypoint `i` (refuelling stops counted `REFUEL_S`).
pub fn time_to(p: &FlightPlan, origin: Option<(f64, f64)>, i: usize) -> f64 {
    (0..=i.min(p.wps.len().saturating_sub(1))).filter(|_| !p.wps.is_empty()).map(|k| {
        let stop = if k > 0 && matches!(p.wps[k - 1].kind, WpKind::Refuel { .. }) { REFUEL_S } else { 0.0 };
        leg_dist(p, origin, k) / p.leg_to(k).1.max(1.0) + stop
    }).sum()
}

/// Set the speeds of the legs up to the goal, all by one factor within `bounds` (lowest and highest
/// speed at the leg's altitude), so that the plan takes `target` seconds to its goal; true when it
/// does (within a second).
pub fn retime(p: &mut FlightPlan, origin: Option<(f64, f64)>, target: f64, bounds: &dyn Fn(Option<f64>) -> (f64, f64)) -> bool {
    let Some(g) = p.goal() else { return true };
    let legs: Vec<(f64, f64, f64, f64)> = (0..=g).map(|k| { let (alt, v) = p.leg_to(k); let (lo, hi) = bounds(alt); (leg_dist(p, origin, k), v.max(1.0), lo, hi.max(lo)) }).collect();
    let stops: f64 = (1..=g).filter(|k| matches!(p.wps[k - 1].kind, WpKind::Refuel { .. })).count() as f64 * REFUEL_S;
    let want = target - stops;
    if legs.iter().all(|l| l.0 <= 0.0) || !want.is_finite() { return true; }
    let time = |f: f64| legs.iter().map(|&(d, v, lo, hi)| d / (f * v).clamp(lo, hi)).sum::<f64>();
    // Bisection on the factor, on a log scale (time decreases as the factor grows).
    let (mut a, mut b) = (math::ln(1e-3), math::ln(1e3));
    let ok = want > 0.0 && time(math::exp(a)) >= want && time(math::exp(b)) <= want;
    let f = if want <= 0.0 || time(math::exp(b)) > want { math::exp(b) } else if time(math::exp(a)) < want { math::exp(a) } else {
        for _ in 0..80 { let m = 0.5 * (a + b); if time(math::exp(m)) > want { a = m; } else { b = m; } }
        math::exp(0.5 * (a + b))
    };
    for (k, &(_, v, lo, hi)) in legs.iter().enumerate() {
        let nv = (f * v).clamp(lo, hi).clamp(SPEED_MIN, SPEED_MAX);
        if k == 0 { p.dep_speed = nv; } else { p.wps[k - 1].speed = nv; }
    }
    ok && (time_to(p, origin, g) - target).abs() <= 1.0
}

/// The plan of an escort: its package's, offset to the right of the route and above it.
pub fn escort_plan(lead: &FlightPlan, origin: Option<(f64, f64)>) -> FlightPlan {
    let n = lead.wps.len();
    let pos = |i: usize| (lead.wps[i].lat, lead.wps[i].lon);
    let wps = (0..n).map(|i| {
        let w = lead.wps[i];
        let prev = if i == 0 { origin } else { Some(pos(i - 1)) };
        let next = (i + 1 < n).then(|| pos(i + 1));
        let brg = match (prev, next) {
            (Some(a), _) if super::motion::distance(a.0, a.1, w.lat, w.lon) > 1.0 => super::motion::distance_bearing(a.0, a.1, w.lat, w.lon).1,
            (_, Some(b)) => super::motion::distance_bearing(w.lat, w.lon, b.0, b.1).1,
            _ => 0.0,
        };
        let (lat, lon) = super::motion::destination(w.lat, w.lon, brg + math::PI / 2.0, ESCORT_OFFSET);
        FlightWp { lat, lon, alt: w.alt.map(|a| (a + ESCORT_ABOVE).min(ALT_MAX)), speed: w.speed, kind: w.kind }
    }).collect();
    FlightPlan { dep_alt: lead.dep_alt.map(|a| (a + ESCORT_ABOVE).min(ALT_MAX)), dep_speed: lead.dep_speed, wps }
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
        // Lot M31d (point 26.24 c): an escort's plan is its package's route, offset.
        if let MissionKind::Escort { lead } = m.kind {
            let l = self.world.resource::<Plans>().missions.get(&lead)?;
            if matches!(l.kind, MissionKind::Escort { .. }) { return None; }
            let (lp, _, _) = self.flight_plan(lead)?;
            return Some(escort_plan(&lp, self.plan_origin(l)));
        }
        let mut p = generate(&m.kind, self.plan_origin(m), None)?;
        // Registry 15.7: the stations of a racetrack in a polygon zone are those the engine flies.
        if standing(&m.kind) && let Some((a, b)) = self.mission_track(m) {
            let mut st = p.wps.iter_mut().filter(|w| w.kind == WpKind::Station);
            if let Some(w) = st.next() { (w.lat, w.lon) = a; }
            if let Some(w) = st.next() { (w.lat, w.lon) = b; }
        }
        Some(p)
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
            self.world.resource_mut::<PlanExt>().ref_s.remove(&id);
            self.restart_plan(id);
            return true;
        }
        // Lot M31d: a refuelling point names an active or waiting tanker mission of the side.
        if let WpEdit::InsertRefuel { tanker, .. } = e {
            let side = m.side;
            let ok = self.world.resource::<Plans>().missions.get(&tanker).is_some_and(|k| k.side == side && matches!(k.kind, MissionKind::Tanker { .. })
                && matches!(k.state, super::missions::MissionState::Active | super::missions::MissionState::Waiting));
            if !ok { return false; }
        }
        let origin = self.plan_origin(m);
        let Some(mut p) = self.custom_flight_plan(id).cloned().or_else(|| self.generated_flight_plan(id)) else { return false };
        // Lot M31d (point 26.24 a): the time to the goal the plan keeps, from its first edit.
        let reference = self.world.resource::<PlanExt>().ref_s.get(&id).copied().or_else(|| p.goal().map(|g| time_to(&p, origin, g)));
        if !apply_edit(&mut p, st, e) { return false; }
        let reference = match e {
            // A speed the player typed sets the time.
            WpEdit::Leg { .. } => p.goal().map(|g| time_to(&p, origin, g)),
            // With a chosen time on target, the departure follows the plan's time: the speeds stay.
            _ if self.chosen_tot(id).is_some() => p.goal().map(|g| time_to(&p, origin, g)),
            _ => {
                if let Some(r) = reference { let b = self.speed_bounds(id); retime(&mut p, origin, r, &b); }
                reference
            }
        };
        if let Some(r) = reference { self.world.resource_mut::<PlanExt>().ref_s.insert(id, r); }
        self.world.resource_mut::<FlightPlans>().custom.insert(id, p);
        self.restart_plan(id);
        true
    }

    /// Lowest and highest speed of the aircraft of a mission at an altitude (None: their
    /// present one): the highest loiter speed and the lowest top speed, within `SPEED_MIN` and
    /// `SPEED_MAX`; `SPEED_MIN` to the transit speed while it has no aircraft (H).
    fn speed_bounds(&self, id: u32) -> impl Fn(Option<f64>) -> (f64, f64) + '_ {
        let air: Vec<Unit> = self.world.resource::<Plans>().missions.get(&id).map(|m| m.legs.keys().filter_map(|u| self.unit(*u)).filter(|u| u.alive && matches!(u.motion, Motion::Air(_))).collect()).unwrap_or_default();
        move |alt: Option<f64>| {
            // Without aircraft yet: no faster than the transit speed (H).
            if air.is_empty() { return (SPEED_MIN, AIR_TRANSIT); }
            let (mut lo, mut hi) = (SPEED_MIN, SPEED_MAX);
            for u in &air {
                let Motion::Air(i) = u.motion else { continue };
                let h = alt.unwrap_or(u.alt).max(0.0);
                if let Some(am) = self.air_model(i) { lo = lo.max(am.v_loiter(h)); hi = hi.min(am.v_max(h)); }
                hi = hi.min(u.max_speed);
            }
            (lo.min(hi), hi)
        }
    }

    /// Time the custom plan of a mission takes to its goal and the time it must keep (None
    /// without a custom plan or a reference).
    pub fn plan_timing(&self, id: u32) -> Option<PlanTiming> {
        let p = self.custom_flight_plan(id)?;
        let reference = *self.world.resource::<PlanExt>().ref_s.get(&id)?;
        let m = self.world.resource::<Plans>().missions.get(&id)?;
        let g = p.goal()?;
        Some(PlanTiming { reference, planned: time_to(p, self.plan_origin(m), g) })
    }

    /// Lot M31d: time (s) an aircraft of a strike or SEAD mission with a custom plan takes from its
    /// base to the edge of the zone (of its release line, rule `PLAN_FIRST`) along the plan (None
    /// otherwise: the straight way is used).
    pub(crate) fn plan_transit_s(&self, m: &MissionRec, u: &Unit) -> Option<f64> {
        if !matches!(m.kind, MissionKind::Strike { .. } | MissionKind::Sead { .. }) { return None; }
        // Registry 48.17: with a strict release line, the plan is flown only under the rule
        // `airtactics::PLAN_FIRST`, up to the line (the straight way otherwise, as before).
        let line = self.release_line(m.id);
        if line.is_some() && !self.air_rule_on(m.side, u.id, super::airtactics::PLAN_FIRST) { return None; }
        let p = self.custom_flight_plan(m.id)?;
        let g = p.goal()?;
        let zone = m.kind.zone()?;
        let edge = line.map_or(zone.radius, |l| l.radius_m);
        let from = u.home.map_or((u.lat, u.lon), |(la, lo, _)| (la, lo));
        Some((time_to(p, Some(from), g) - edge / p.leg_to(g).1.max(1.0)).max(0.0))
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
            // Lot M31d: a refuelling point on the way out.
            if near(u, &w) && let WpKind::Refuel { tanker } = w.kind && self.refuel_tanker(u, tanker).is_some() {
                match eg.iter().find(|i| **i > c) { Some(&n) => { leg.wp = (n + 1) as u8; fly(u, p, n, out); } None => home(u, leg, out) }
                out.push(Command::AirRefuel { unit: u.id, mission: tanker });
                return true;
            }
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
                // Lot M31d: at a refuelling point, to the tanker (if one is there), then on.
                // (The order to the tanker comes last, so that it wins over the leg to the next point.)
                if near(u, &p.wps[c]) && c < g && let WpKind::Refuel { tanker } = p.wps[c].kind && self.refuel_tanker(u, tanker).is_some() {
                    let r = self.next_leg(m, u, leg, p, c + 1, g, t, out);
                    out.push(Command::AirRefuel { unit: u.id, mission: tanker });
                    return r;
                }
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

    /// Registry 46.3: the way home (m) of an aircraft of a mission whose custom plan has egress
    /// points: from where it is, by the egress points, then to its base; None without one.
    pub(crate) fn egress_way_home(&self, m: &MissionRec, u: &Unit) -> Option<f64> {
        let (hl, hn, _) = u.home?;
        let p = self.custom_flight_plan(m.id).filter(|_| editable(&m.kind))?;
        let eg = p.egress();
        if eg.is_empty() { return None; }
        let (mut d, mut at) = (0.0, (u.lat, u.lon));
        for i in eg { let w = &p.wps[i]; d += super::motion::distance(at.0, at.1, w.lat, w.lon); at = (w.lat, w.lon); }
        Some(d + super::motion::distance(at.0, at.1, hl, hn))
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

impl Engine {
    /// Registry 26.24 (rest): one aircraft of escort mission `id` of mission `lead` (a live aircraft of the
    /// package exists): while an aircraft of the package is in transit and the package has a
    /// custom plan, fly the escort's derived plan up to its target point. `leg.wp`: 0 not started,
    /// `k + 1` heading for point `k`, `u8::MAX` plan done (with the package from then on). Returns
    /// whether the plan steered the aircraft.
    pub(crate) fn escort_follow(&self, id: u32, lead: u32, u: &Unit, leg: &mut Leg, out: &mut Vec<Command>) -> bool {
        if leg.wp == u8::MAX || self.custom_flight_plan(lead).is_none() { return false; }
        let Some(l) = self.world.resource::<Plans>().missions.get(&lead) else { return false };
        if matches!(l.kind, MissionKind::Escort { .. }) { return false; }
        let transit = l.legs.iter().any(|(i, x)| x.stage == 0 && self.unit(*i).is_some_and(|v| v.alive && v.task != Task::ReturnToBase));
        let Some(p) = self.generated_flight_plan(id).filter(|_| transit) else { leg.wp = u8::MAX; return false };
        let Some(g) = p.goal() else { leg.wp = u8::MAX; return false };
        if leg.wp == 0 {
            let c = start_index(u, &p, g);
            leg.wp = (c + 1) as u8;
            fly(u, &p, c, out);
            return true;
        }
        let c = leg.wp as usize - 1;
        if c > g || c >= p.wps.len() { leg.wp = u8::MAX; return false; }
        if near(u, &p.wps[c]) {
            if c == g { leg.wp = u8::MAX; return false; }
            leg.wp = (c + 2) as u8;
            fly(u, &p, c + 1, out);
        } else if u.task == Task::Idle { fly(u, &p, c, out); }
        // Registry 46.13 (P, 18/12/2026): the escort keeps pace with its package on the derived
        // plan. It flew it at its own transit speed (250 m/s for a Su-30SM against 177 m/s for the
        // Il-20M it escorted), reached the target point some 20 min ahead, ran down to its bingo
        // waiting there and went home before the package arrived. Ahead of the package's aircraft
        // in transit (a point further on the plan, or nearer its own point by more than
        // `ESCORT_CLOSE`), it slows to 85 % of their speed; level with it, it holds that speed;
        // behind, it catches up.
        if let Some(v) = self.escort_pace(lead, u, c, &p) {
            let v = v.min(u.max_speed);
            if (v - u.cmd_spd).abs() > 2.0 || !u.cmd_spd.is_finite() {
                let w = p.wps[c];
                out.push(Command::Goto { unit: u.id, lat: w.lat, lon: w.lon, speed: v });
            }
        }
        true
    }

    /// Registry 46.13: the speed at which an escort heading for point `c` of its derived plan `p`
    /// keeps pace with the aircraft of mission `lead` in transit on the package's plan (the derived
    /// plan follows it point for point); `None` without such an aircraft.
    fn escort_pace(&self, lead: u32, u: &Unit, c: usize, p: &FlightPlan) -> Option<f64> {
        let lp = self.custom_flight_plan(lead)?;
        let l = self.world.resource::<Plans>().missions.get(&lead)?;
        let (lu, lw) = l.legs.iter().filter(|(_, x)| x.stage == 0 && x.wp > 0)
            .find_map(|(i, x)| self.unit(*i).filter(|v| v.alive && v.task != Task::ReturnToBase).map(|v| (v, x.wp as usize - 1)))?;
        let (lc, ec) = (lw.min(lp.wps.len() - 1), c.min(p.wps.len() - 1));
        let left_e = super::motion::distance(u.lat, u.lon, p.wps[ec].lat, p.wps[ec].lon);
        let left_l = super::motion::distance(lu.lat, lu.lon, lp.wps[lc].lat, lp.wps[lc].lon);
        let ahead = ec > lc || (ec == lc && left_e < left_l - super::missions::ESCORT_CLOSE);
        let behind = ec < lc || (ec == lc && left_e > left_l + super::missions::ESCORT_CLOSE);
        let base = lu.spd.max(1.0);
        Some(if ahead { 0.85 * base } else if behind { (base + super::missions::ESCORT_CATCH_UP).max(super::missions::AIR_TRANSIT) } else { base })
    }

    /// `Command::SetEscortJam`: the jamming option of an escort mission (active or waiting).
    pub fn set_escort_jam(&mut self, id: u32, on: bool) -> bool {
        let ok = self.world.resource::<Plans>().missions.get(&id).is_some_and(|m| matches!(m.kind, MissionKind::Escort { .. })
            && matches!(m.state, super::missions::MissionState::Active | super::missions::MissionState::Waiting));
        if !ok { return false; }
        let mut pe = self.world.resource_mut::<PlanExt>();
        if on { pe.escort_jam.insert(id); } else { pe.escort_jam.remove(&id); }
        true
    }

    /// Whether an escort mission jams for its package.
    pub fn escort_jam(&self, id: u32) -> bool { self.world.resource::<PlanExt>().escort_jam.contains(&id) }

    /// Whether a unit's radar jammer is run by the escort jamming (its mission jams, or it switched
    /// it on): the AI's own jammer rule leaves it alone.
    pub fn escort_jamming(&self, unit: UnitId) -> bool {
        let pe = self.world.resource::<PlanExt>();
        pe.jamming.contains(&unit) || self.mission_of(unit).is_some_and(|m| pe.escort_jam.contains(&m))
    }

    /// Lot M31d (point 26.10), once a second (phase 82): the aircraft of the escort missions that
    /// jam switch their radar jammers on while an airborne aircraft of their package is within a
    /// known air defence, then cover the rounds still in flight. Each switch is logged.
    pub(crate) fn run_escort_jam(&mut self, t: Tick) {
        if t.0 % 100 != 82 { return; }
        let (list, jamming) = {
            let pe = self.world.resource::<PlanExt>();
            if pe.escort_jam.is_empty() && pe.jamming.is_empty() { return; }
            (pe.escort_jam.iter().copied().collect::<Vec<u32>>(), pe.jamming.clone())
        };
        // (unit) -> (on wanted, side, mission, contact of the defence).
        let mut want: BTreeMap<UnitId, (bool, u8, u32, Option<u32>)> = BTreeMap::new();
        for id in list {
            let Some(m) = self.missions().get(&id).cloned() else { continue };
            let MissionKind::Escort { lead } = m.kind else { continue };
            use super::missions::MissionState;
            if !matches!(m.state, MissionState::Active | MissionState::Done) { continue; }
            let Some(package) = self.missions().get(&lead) else { continue };
            if package.state == MissionState::Cancelled { continue; }
            // Completed missions release their legs but retain their last roster. Bound the
            // launch time too, so another sortie by the same aircraft cannot extend cover.
            let in_flight = !jamming.is_empty() && self.world.resource::<super::weapons::Munitions>().live.values().any(|round| {
                matches!(round.domain, 1 | 2) && package.started.is_some_and(|start| start <= round.launched)
                    && package.ended.is_none_or(|end| round.launched <= end)
                    && (package.legs.contains_key(&round.shooter) || package.last_units.contains(&round.shooter))
            });
            if m.state == MissionState::Done && !in_flight { continue; }
            let pts: Vec<_> = package.legs.keys().filter_map(|u| self.unit(*u))
                .filter(|u| u.alive && matches!(u.motion, Motion::Air(_)) && !matches!(u.task, Task::Grounded { .. })).map(|u| (u.lat, u.lon)).collect();
            let threat = self.known_air_defence(m.side, &pts);
            for uid in m.legs.keys().chain(&m.last_units) {
                if m.state == MissionState::Done && (!jamming.contains(uid) || self.mission_of(*uid).is_some()) { continue; }
                let Some(u) = self.unit(*uid).filter(|u| u.alive && matches!(u.motion, Motion::Air(_))) else { continue };
                if !self.world.resource::<super::sense::Jammers>().0.contains_key(uid) { continue; }
                let on = !matches!(u.task, Task::Grounded { .. }) && ((in_flight && jamming.contains(uid))
                    || (threat.is_some() && u.task != Task::ReturnToBase));
                want.insert(*uid, (on, m.side, id, threat));
            }
        }
        for uid in &jamming { if !want.contains_key(uid) { want.insert(*uid, (false, self.unit(*uid).map_or(0, |u| u.side), u32::MAX, None)); } }
        for (uid, (on, side, mid, contact)) in want {
            let cur = self.world.resource::<super::sense::Jammers>().0.get(&uid).is_some_and(|v| v.iter().any(|j| j.on));
            let ours = jamming.contains(&uid);
            if on == cur || (!on && !ours) {
                if !on && ours { self.world.resource_mut::<PlanExt>().jamming.remove(&uid); }
                continue;
            }
            if !self.unit(uid).is_some_and(|u| u.alive) { self.world.resource_mut::<PlanExt>().jamming.remove(&uid); continue; }
            self.exec(t, Command::SetJammer { unit: uid, kind: super::JAM_RADAR, on });
            if on { self.world.resource_mut::<PlanExt>().jamming.insert(uid); } else { self.world.resource_mut::<PlanExt>().jamming.remove(&uid); }
            // A jammer switched off after its escort mission ended has no mission in `want`: name the
            // escort mission that last held it (lowest id first, deterministic).
            let mname = self.missions().get(&mid).map(|m| m.name.clone()).or_else(|| self.missions().values()
                .find(|m| matches!(m.kind, MissionKind::Escort { .. }) && (m.legs.contains_key(&uid) || m.last_units.contains(&uid)))
                .map(|m| m.name.clone())).unwrap_or_default();
            let text = if on { format!("@ai.escort_jam_on|{}|{}|{}", uid.0, mname.replace('|', "/"), contact.unwrap_or(0)) } else { format!("@ai.escort_jam_off|{}|{}", uid.0, mname.replace('|', "/")) };
            self.world.resource_mut::<super::ai::AiData>().log.push(super::ai::Decision { tick: t, side, level: super::ai::Level::Tactical, text });
        }
    }

    /// Lot M31d (point 26.24 b): the refuelling points of a mission's custom plan, with the
    /// tanker mission each names and when the mission's first aircraft is expected there (None:
    /// unknown, or passed).
    pub fn planned_refuels(&self, id: u32) -> Vec<PlannedRefuel> {
        let Some(m) = self.world.resource::<Plans>().missions.get(&id) else { return Vec::new() };
        let Some(p) = self.custom_flight_plan(id).filter(|_| editable(&m.kind)) else { return Vec::new() };
        let t = self.tick();
        let air: Vec<(Unit, Leg)> = m.legs.iter().filter_map(|(u, l)| self.unit(*u).filter(|u| u.alive && matches!(u.motion, Motion::Air(_))).map(|u| (u, *l))).collect();
        let origin = self.plan_origin(m);
        let sched = self.strike_schedule(id);
        let depart = sched.as_ref().and_then(|s| s.flights.iter().filter(|f| !f.departed).filter_map(|f| f.depart).min());
        let g = p.goal().unwrap_or(0);
        let secs = |s: f64| (s.max(0.0) / crate::time::TICK_S).round() as u64;
        (0..p.wps.len()).filter_map(|i| match p.wps[i].kind { WpKind::Refuel { tanker } => Some((i, tanker)), _ => None }).map(|(i, tanker)| {
            // An aircraft on its way to it (transit before the target, or egress): from where it is.
            let flying = air.iter().filter(|(u, l)| !matches!(u.task, Task::Grounded { .. }) && (l.wp as usize) >= 1 && (l.wp as usize) - 1 <= i
                    && ((l.stage == 0 && i < g) || (l.stage == 3 && i > g)))
                .map(|(u, l)| {
                    let c = l.wp as usize - 1;
                    let first = super::motion::distance(u.lat, u.lon, p.wps[c].lat, p.wps[c].lon) / p.leg_to(c).1.max(1.0);
                    let rest = if i > c { time_to(p, None, i) - time_to(p, None, c) } else { 0.0 };
                    Tick(t.0 + secs(first + rest))
                }).min();
            let eta = flying.or_else(|| (i < g && air.iter().all(|(_, l)| l.stage == 0)).then(|| depart.map(|d| Tick(d.0.max(t.0) + secs(super::strikes::TAKEOFF_S + time_to(p, origin, i))))).flatten());
            PlannedRefuel { mission: id, wp: i, tanker, eta }
        }).collect()
    }

    /// The refuelling points of the side's plans that name a tanker mission (its receivers to come).
    pub fn planned_receivers(&self, tanker: u32) -> Vec<PlannedRefuel> {
        let Some(side) = self.world.resource::<Plans>().missions.get(&tanker).map(|m| m.side) else { return Vec::new() };
        let ids: Vec<u32> = self.world.resource::<FlightPlans>().custom.keys().copied().collect();
        ids.into_iter().filter(|id| self.world.resource::<Plans>().missions.get(id).is_some_and(|m| m.side == side && matches!(m.state, super::missions::MissionState::Active | super::missions::MissionState::Waiting)))
            .flat_map(|id| self.planned_refuels(id)).filter(|r| r.tanker == tanker).collect()
    }
}

/// A refuelling point of a plan (lot M31d): mission, index of the point, tanker mission, expected time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlannedRefuel { pub mission: u32, pub wp: usize, pub tanker: u32, pub eta: Option<Tick> }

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
