//! Planning of the tankers (point 7.13 of the register, after the first version of point 7.4):
//! the operational level works out how much fuel its patrols and strikes will lack, how many
//! tankers it needs and where, and protects them.
//!
//! - **Need**: for each combat air patrol, strike, suppression and escort the commander wants,
//!   the fuel each of its aircraft (those of the mission when it runs, else those it would pick)
//!   burns over the whole mission is compared with its tanks: the way out and back from its base
//!   to the zone at cruise (`SideView::fuel_rates`, 15 % for wind and manoeuvres, as the engine's
//!   bingo fuel), the time on the zone (`CAP_STATION_S` for a patrol at loiter flow,
//!   `STRIKE_COMBAT_S` for a strike, a suppression or an escort at `COMBAT_FLOW` times the loiter
//!   flow) and the reserve of the engine (`RESERVE` of the tanks). What exceeds the tanks is the
//!   aircraft's refuelling need; a mission whose aircraft lack `NEED_MIN` in all needs no tanker.
//! - **Where**: each mission in need gets a refuelling point on the way from the bases to its
//!   zone, `TRACK_STANDOFF` before the zone's edge and at least half-way (the receivers come back
//!   with their bingo fuel), but at least a fifth of the way out (`TRACK_NEAREST`); the points
//!   closer than `CLUSTER` share one racetrack, at the centroid of their points weighted by their
//!   needs (key of the mission in most need). A
//!   racetrack within the reach of a known surface-to-air defence plus `SAM_MARGIN` is moved back
//!   towards the bases, by steps of `PULL_STEP`, until out of it (or at the bases).
//! - **How many**: tankers on station = the need of the racetrack over what one tanker gives with
//!   full tanks (`SideView::tanker_capacity`, mean of the side's tankers), rounded up, at least
//!   one; a racetrack serving a patrol is kept continuously (doctrine `continuous_cap`): as many
//!   tankers again on the ground to relieve them, the engine's continuous patrol (`airlog`
//!   `RELIEF`) sharing them between station and relief. The mission gets no more than the side's
//!   free tankers (logged when short).
//! - **Protection** (doctrine `tanker_protect`): when a known enemy aircraft is within
//!   `THREAT_AIR` of the racetrack, a combat air patrol whose zone covers the racetrack (its edge
//!   within `COVER` of the racetrack's centre: a patrol the commander wants, or one of the side's
//!   running) protects it; without one, a patrol of `tanker_escort_size` fighters is asked over
//!   the racetrack (key `aarcap:`), after the other patrols.
//!
//! Every racetrack is written to the decision log with its need, its tankers and the reasons of
//! its place and protection (when the mission is made). Doctrine switches: `tanker_planning`
//! (off: the first version, a racetrack for each patrol farther than `aar_far_km`),
//! `tanker_protect`, `tanker_escort_size`.
//!
//! Hypotheses (H): `CAP_STATION_S`, `STRIKE_COMBAT_S`, `COMBAT_FLOW`, `RESERVE`, `NEED_MIN`,
//! `TRACK_STANDOFF`, `TRACK_NEAREST`, `CLUSTER`, `SAM_MARGIN`, `PULL_STEP`, `THREAT_AIR`, `COVER`, one refuelling
//! per aircraft and sortie, every receiver compatible with every tanker (as the engine).

use crate::situation::{dom_index, Situation};
use storm_core::engine::ai::SideView;
use storm_core::engine::missions::{MissionKind, Zone};
use storm_core::engine::sense::AIR;
use storm_core::engine::{Motion, Unit, UnitId};
use std::collections::BTreeMap;

/// Time on station a patrol sortie should last (s, H): 1 h.
pub const CAP_STATION_S: f64 = 3600.0;
/// Time over the zone of a strike, a suppression or an escort (s, H): 15 min.
pub const STRIKE_COMBAT_S: f64 = 15.0 * 60.0;
/// Fuel flow in combat over the loiter flow (H).
pub const COMBAT_FLOW: f64 = 2.5;
/// Reserve kept in the tanks (share, as the engine's bingo fuel).
pub const RESERVE: f64 = 0.10;
/// Least need of a mission for a tanker (kg, the engine's `airlog::AAR_MIN`).
pub const NEED_MIN: f64 = storm_core::engine::airlog::AAR_MIN;
/// Refuelling point before the zone's edge (m, H, as the first version).
pub const TRACK_STANDOFF: f64 = 150_000.0;
/// A refuelling point is never nearer the bases than this share of the way (H): the racetrack
/// of a patrol close to its bases still lies out from them.
pub const TRACK_NEAREST: f64 = 0.8;
/// Refuelling points closer than this share a racetrack (m, H).
pub const CLUSTER: f64 = 150_000.0;
/// Margin beyond the reach of a surface-to-air defence (m, H) and step of the move back (m, H).
pub const SAM_MARGIN: f64 = 30_000.0;
pub const PULL_STEP: f64 = 10_000.0;
/// A known enemy aircraft within this distance of a racetrack threatens it (m, H).
pub const THREAT_AIR: f64 = 250_000.0;
/// A patrol whose zone's edge is within this distance of a racetrack's centre covers it (m, H).
pub const COVER: f64 = 100_000.0;
/// Radius of a racetrack and of the patrol over it (m, as the first version).
pub const TRACK_RADIUS: f64 = 20_000.0;
pub const COVER_RADIUS: f64 = 30_000.0;

/// What a mission lacks: kg in all, by aircraft, its aircraft, and where it should refuel.
#[derive(Clone, Debug, PartialEq)]
pub struct Need { pub key: String, pub kg: f64, pub per_aircraft: f64, pub tanks: f64, pub aircraft: usize, pub point: (f64, f64), pub standing: bool }

/// Fuel an aircraft burns over a mission of `kind` from its base (or where it is), kg, with its
/// tanks; None when it is not an aircraft of the side.
pub fn mission_fuel(view: &SideView, u: &Unit, kind: &MissionKind) -> Option<(f64, f64)> {
    let (zone, alt, station) = match kind {
        MissionKind::AirPatrol { zone, alt } => (*zone, *alt, None),
        MissionKind::Strike { zone, alt, .. } | MissionKind::Sead { zone, alt } => (*zone, *alt, Some(())),
        _ => return None,
    };
    let r = view.fuel_rates(u.id, alt)?;
    let (hl, hn) = u.home.map_or((u.lat, u.lon), |h| (h.0, h.1));
    let d = zone.dist(hl, hn);
    let on_zone = match station { None => CAP_STATION_S * r.loiter, Some(()) => STRIKE_COMBAT_S * COMBAT_FLOW * r.loiter };
    Some((2.0 * d * r.per_m + on_zone + RESERVE * r.fuel_max, r.fuel_max))
}

/// The need of one wanted mission (`kind` of an escort: its strike's), from its aircraft
/// (`units`, the mission's size `size`), and its refuelling point; None below `NEED_MIN`.
pub fn need(view: &SideView, key: &str, kind: &MissionKind, units: &[Unit], size: usize, home: (f64, f64)) -> Option<Need> {
    let zone = kind.zone()?;
    let mut kg = 0.0;
    let (mut per, mut tanks, mut n) = (0.0f64, 0.0f64, 0usize);
    for u in units.iter().filter(|u| matches!(u.motion, Motion::Air(_))) {
        let Some((burn, t)) = mission_fuel(view, u, kind) else { continue };
        kg += (burn - t).max(0.0);
        per = per.max(burn);
        tanks = if n == 0 { t } else { tanks.min(t) };
        n += 1;
    }
    if n == 0 { return None; }
    // Aircraft still to be found count as the average of those known.
    let kg = kg * (size.max(n) as f64 / n as f64);
    if kg < NEED_MIN { return None; }
    let d = zone.dist(home.0, home.1);
    let point = toward(&zone, home, (zone.radius + TRACK_STANDOFF).max(0.5 * d).min(TRACK_NEAREST * d));
    Some(Need { key: key.to_string(), kg, per_aircraft: per, tanks, aircraft: size.max(n), point, standing: matches!(kind, MissionKind::AirPatrol { .. }) })
}

/// A point `back` metres from a zone's centre towards `home` (never beyond it).
pub fn toward(z: &Zone, home: (f64, f64), back: f64) -> (f64, f64) {
    let (d, brg) = storm_core::engine::motion::distance_bearing(z.lat, z.lon, home.0, home.1);
    storm_core::engine::motion::move_by(z.lat, z.lon, brg, back.min(d))
}

/// A racetrack: the needs it serves (in the order given), its centre, its tankers.
#[derive(Clone, Debug, PartialEq)]
pub struct Track { pub needs: Vec<Need>, pub centre: (f64, f64), pub kg: f64, pub station: usize, pub size: usize, pub pulled: f64, pub sam: f64 }

impl Track {
    /// The key of the mission in most need (the first one on a tie).
    pub fn lead(&self) -> &Need { self.needs.iter().fold(&self.needs[0], |a, b| if b.kg > a.kg { b } else { a }) }
    pub fn zone(&self) -> Zone { Zone { lat: self.centre.0, lon: self.centre.1, radius: TRACK_RADIUS } }
}

/// The racetracks for the needs: clusters within `CLUSTER`, moved out of the known surface-to-air
/// defences; `capacity` (kg a tanker gives), `continuous` (doctrine).
pub fn tracks(needs: Vec<Need>, sit: &Situation, home: (f64, f64), capacity: f64, continuous: bool) -> Vec<Track> {
    let mut out: Vec<Track> = Vec::new();
    for n in needs {
        let near = out.iter_mut().find(|t| storm_core::engine::motion::distance(t.centre.0, t.centre.1, n.point.0, n.point.1) <= CLUSTER);
        match near {
            Some(t) => {
                let w = t.kg + n.kg;
                t.centre = ((t.centre.0 * t.kg + n.point.0 * n.kg) / w, (t.centre.1 * t.kg + n.point.1 * n.kg) / w);
                t.kg = w;
                t.needs.push(n);
            }
            None => out.push(Track { centre: n.point, kg: n.kg, needs: vec![n], station: 0, size: 0, pulled: 0.0, sam: 0.0 }),
        }
    }
    for t in &mut out {
        // Out of the known surface-to-air defences.
        let reach = |c: (f64, f64)| sit.enemies.iter().filter(|(e, r, _)| e.domain != AIR && r[dom_index(AIR)] > 0.0)
            .filter(|(e, r, _)| storm_core::engine::motion::distance(c.0, c.1, e.lat, e.lon) <= r[dom_index(AIR)] + SAM_MARGIN)
            .map(|(_, r, _)| r[dom_index(AIR)]).fold(0.0, f64::max);
        let z = t.zone();
        let to_home = z.dist(home.0, home.1);
        let mut back = 0.0;
        let first = reach(t.centre);
        while back < to_home && reach(toward(&z, home, back)) > 0.0 { back += PULL_STEP; }
        if back > 0.0 { t.centre = toward(&z, home, back); t.pulled = back.min(to_home); t.sam = first; }
        (t.station, t.size) = tankers_for(t.kg, capacity, continuous && t.needs.iter().any(|n| n.standing));
    }
    out
}

/// Tankers for a need of `kg` (on station, and in all): on station, the need over what one tanker
/// gives (`capacity`), rounded up, at least one; a racetrack serving a continuous patrol has as
/// many again on the ground to relieve them (shared with STORM Editor's mission panel, lot P18.3).
pub fn tankers_for(kg: f64, capacity: f64, continuous_patrol: bool) -> (usize, usize) {
    let station = ((kg / capacity.max(1.0)).ceil() as usize).max(1);
    (station, if continuous_patrol { 2 * station } else { station })
}

/// Distance (m) from a racetrack to the nearest known enemy aircraft within `THREAT_AIR`.
pub fn air_threat(sit: &Situation, centre: (f64, f64)) -> Option<f64> {
    sit.enemies.iter().filter(|(e, _, _)| e.domain == AIR).map(|(e, _, _)| storm_core::engine::motion::distance(centre.0, centre.1, e.lat, e.lon))
        .filter(|d| *d <= THREAT_AIR).min_by(|a, b| a.total_cmp(b))
}

/// Whether a patrol zone covers a racetrack.
pub fn covers(patrol: &Zone, centre: (f64, f64)) -> bool { patrol.dist(centre.0, centre.1) <= patrol.radius + COVER }

/// Mean fuel a tanker of the side gives with full tanks (kg), 0 without tankers.
pub fn capacity(view: &SideView, tankers: &[UnitId]) -> f64 {
    let v: Vec<f64> = tankers.iter().filter_map(|k| view.tanker_capacity(*k)).collect();
    if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 }
}

/// The side's racetracks keyed by their lead mission's key (deterministic order).
pub fn by_key(tracks: &[Track]) -> BTreeMap<String, usize> { tracks.iter().enumerate().map(|(i, t)| (t.lead().key.clone(), i)).collect() }
