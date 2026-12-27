//! Space (lot P11.2): satellites on SGP4 orbits, passes over the theatre.
//!
//! Rules of P (27/11/2026): the whole domain is switched on or off in Options (off = the engine
//! of before, fingerprint identical); never a satellite-by-satellite simulation of a large
//! constellation; minimal cost (at most 5 % of the computation).
//!
//! Positions are a pure function of time (SGP4 on public elements, or a reference orbit for the
//! satellites without published elements): nothing moves tick by tick. The engine keeps only the
//! passes over the theatre for the next 24 hours, computed at the start and extended every hour
//! (sampling, then bisection of the entries and exits to 0.05 s), in parallel by satellite and
//! merged in a fixed order: identical on every machine and thread count.

use super::{Engine, Epoch};
use crate::math::{asin, atan2, cos, sin, sqrt, DEG, PI, TAU};
use crate::sgp4::{gstime, Satrec};
use bevy_ecs::prelude::Resource;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// Elevation above which a satellite counts as over the theatre (rad): 10°.
pub const MIN_ELEVATION: f64 = 10.0 * DEG;
/// Passes kept ahead of the simulated time (s): 24 h, extended by the hour.
pub const HORIZON_S: f64 = 24.0 * 3600.0;
const EXTEND_S: f64 = 3600.0;
/// Past passes kept (s): 48 h.
const PAST_S: f64 = 48.0 * 3600.0;
/// Tick phase of the hourly check (every 10 s of simulated time).
pub(crate) const SPACE_PHASE: u64 = 250;
/// Element sets older (or newer) than this are flown without drag (s): operational satellites
/// keep their orbit, a 30-day-old drag term would only make them decay.
pub const DRAG_MAX_AGE_S: f64 = 30.0 * 86_400.0;
const WGS84_A: f64 = 6378.137;
const WGS84_F: f64 = 1.0 / 298.257223563;

/// Reference orbit of a satellite without public elements (mean elements at `epoch_unix`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RefOrbit {
    pub epoch_unix: f64,
    pub ecc: f64,
    pub incl: f64,
    pub raan: f64,
    pub argp: f64,
    pub mean_anomaly: f64,
    /// Mean motion (rad/min).
    pub mean_motion: f64,
}

/// What a satellite flies on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Orbit {
    /// Public two-line elements; `no_drag` when they are far from the scenario date.
    Tle { line1: String, line2: String, no_drag: bool },
    Reference(RefOrbit),
}

/// A satellite of the scenario.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpaceSat {
    /// System key in the base (`dbs:satellite:…`) and name of the satellite.
    pub system: String,
    pub name: String,
    /// Side it serves (0 blue, 1 red), none for the others (catalogue only).
    pub side: Option<u8>,
    pub orbit: Orbit,
    /// Taxonomy category of the system (`imint-radar-satellite`…, format 25).
    pub category: String,
    /// Published elements (public catalogue): known to both sides; otherwise only to its own
    /// side (decision of P, 27/11/2026, lot P11.3).
    pub public: bool,
}

impl SpaceSat {
    /// Family for the display and the alerts: `isr` (optical, radar, electronic intelligence),
    /// `warning`, `nav`, `comms`, `other`.
    pub fn family(&self) -> &'static str { family(&self.category) }
    /// Whether a viewer (a side, or the arbiter) knows this satellite and its passes.
    pub fn known_to(&self, viewer: Option<u8>) -> bool { viewer.is_none() || self.public || self.side == viewer }
}

/// Family of a satellite category (lot P11.3).
pub fn family(category: &str) -> &'static str {
    match category {
        "imint-optical-satellite" | "imint-radar-satellite" | "sigint-satellite" | "ocean-surveillance-satellite" => "isr",
        "early-warning-satellite" => "warning",
        "navigation-constellation" => "nav",
        "milsatcom-satellite" | "commercial-constellation" => "comms",
        _ => "other",
    }
}

/// Format 24 satellite (lot P11.2): no category, public by its orbit.
#[derive(Clone, Debug, Deserialize)]
pub struct SpaceSatV24 { pub system: String, pub name: String, pub side: Option<u8>, pub orbit: Orbit }

/// Format 24 space domain.
#[derive(Clone, Debug, Deserialize)]
pub struct SpaceV24 {
    pub enabled: bool, pub sats: Vec<SpaceSatV24>, pub lat: f64, pub lon: f64, pub passes: Vec<Pass>,
    pub computed_to: f64, pub elements_date: String, pub notes: Vec<String>,
}
impl From<SpaceV24> for Space {
    fn from(o: SpaceV24) -> Space {
        let sats = o.sats.into_iter().map(|s| { let public = matches!(s.orbit, Orbit::Tle { .. });
            SpaceSat { system: s.system, name: s.name, side: s.side, orbit: s.orbit, category: String::new(), public } }).collect();
        Space { enabled: o.enabled, sats, lat: o.lat, lon: o.lon, passes: o.passes, computed_to: o.computed_to, elements_date: o.elements_date, notes: o.notes }
    }
}

/// A pass over the theatre: entry and exit above `MIN_ELEVATION` (Unix seconds), highest
/// elevation (rad). `open` while the satellite is still above at the end of the computed window.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pass {
    pub sat: u32,
    pub aos: f64,
    pub los: f64,
    pub max_elev: f64,
    pub open: bool,
}

/// The space domain of the simulation (saved, format 24).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Resource)]
pub struct Space {
    pub enabled: bool,
    pub sats: Vec<SpaceSat>,
    /// Reference point of the theatre (rad) for the passes.
    pub lat: f64,
    pub lon: f64,
    /// Passes in (entry, satellite) order, and the end of the computed window (Unix s).
    pub passes: Vec<Pass>,
    pub computed_to: f64,
    /// Date of the element sets, and notes for the player (old elements, reference orbits).
    pub elements_date: String,
    pub notes: Vec<String>,
}

/// Initialised orbits, rebuilt from `Space::sats` (not saved).
#[derive(Clone, Debug, Default, Resource)]
pub struct SpaceCache(pub Vec<Satrec>);

/// Registry 54.5: passes of the adverse imaging and listening satellites over other points of
/// the theatre (the zones of the objectives), by (latitude, longitude, viewer). Computed on demand
/// in one-hour windows aligned on the start of the scenario, so that a continuous run and a run
/// resumed from a save hold the same passes; not saved (rebuilt from the orbits).
#[derive(Debug, Default, Resource)]
pub struct ZonePasses(std::sync::Mutex<std::collections::BTreeMap<ZoneKey, ZoneList>>);

/// Point of the zone passes (latitude and longitude bits, rad) and viewer.
type ZoneKey = (u64, u64, Option<u8>);

/// Passes over one point, computed up to `to` (Unix s).
#[derive(Clone, Debug, Default)]
struct ZoneList { to: f64, passes: Vec<Pass> }

/// Window of the zone passes (s).
const ZONE_CHUNK_S: f64 = 3600.0;

/// Registry 54.5: passes of several lists as one, in (entry, satellite) order: the passes of the
/// same satellite that overlap in time (the same overflight seen from two points) are one, from
/// the first entry to the last exit.
pub fn merge_passes(mut all: Vec<Pass>) -> Vec<Pass> {
    all.sort_by(|a, b| a.aos.total_cmp(&b.aos).then(a.sat.cmp(&b.sat)).then(a.los.total_cmp(&b.los)));
    let mut out: Vec<Pass> = Vec::with_capacity(all.len());
    for p in all {
        if let Some(q) = out.iter_mut().rev().find(|q| q.sat == p.sat) && q.los >= p.aos {
            q.los = q.los.max(p.los);
            q.max_elev = q.max_elev.max(p.max_elev);
            q.open |= p.open;
            continue;
        }
        out.push(p);
    }
    out
}

/// Where a satellite is: geodetic latitude and longitude (rad), height (m).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct SatPosition {
    pub lat: f64,
    pub lon: f64,
    pub alt: f64,
}

/// Julian date (UT) of a Unix time, split into whole days and fraction for precision.
fn jd_split(unix: f64) -> (f64, f64) {
    let days = unix / 86_400.0;
    let whole = days.floor();
    (whole + 2_440_587.5, days - whole)
}

/// Builds the SGP4 record of a satellite.
pub fn satrec(o: &Orbit) -> Result<Satrec, String> {
    match o {
        Orbit::Tle { line1, line2, no_drag } => {
            if *no_drag {
                // Same elements with the drag term blanked (columns 54-61 of line 1).
                let mut l1 = line1.clone();
                if l1.len() >= 61 { l1.replace_range(53..61, " 00000-0"); }
                Satrec::from_tle(&l1, line2).map_err(|e| e.0)
            } else {
                Satrec::from_tle(line1, line2).map_err(|e| e.0)
            }
        }
        Orbit::Reference(r) => {
            let (jd, fr) = jd_split(r.epoch_unix);
            Ok(Satrec::from_elements(jd, fr, r.ecc, r.incl, r.raan, r.argp, r.mean_anomaly, r.mean_motion))
        }
    }
}

/// Minutes since the epoch of the record at Unix time `t`.
fn tsince(rec: &Satrec, t: f64) -> f64 {
    let (jd, fr) = jd_split(t);
    ((jd - rec.epoch_jd) + (fr - rec.epoch_fr)) * 1440.0
}

/// Earth-fixed position (km) at Unix time `t`, or none once decayed.
pub fn ecef(rec: &Satrec, t: f64) -> Option<[f64; 3]> {
    let (r, _) = rec.propagate(tsince(rec, t)).ok()?;
    let (jd, fr) = jd_split(t);
    let g = gstime(jd + fr);
    let (s, c) = (sin(g), cos(g));
    Some([c * r[0] + s * r[1], -s * r[0] + c * r[1], r[2]])
}

/// Geodetic position of an Earth-fixed point (km) on WGS-84.
pub fn geodetic(p: [f64; 3]) -> SatPosition {
    let e2 = WGS84_F * (2.0 - WGS84_F);
    let lon = atan2(p[1], p[0]);
    let rxy = sqrt(p[0] * p[0] + p[1] * p[1]);
    let mut lat = atan2(p[2], rxy);
    let mut h = 0.0;
    for _ in 0..6 {
        let s = sin(lat);
        let n = WGS84_A / sqrt(1.0 - e2 * s * s);
        h = rxy / cos(lat) - n;
        lat = atan2(p[2], rxy * (1.0 - e2 * n / (n + h)));
    }
    SatPosition { lat, lon, alt: h * 1000.0 }
}

/// Earth-fixed position (km) of a ground point (rad) on WGS-84, at sea level.
pub fn site(lat: f64, lon: f64) -> [f64; 3] {
    let e2 = WGS84_F * (2.0 - WGS84_F);
    let s = sin(lat);
    let n = WGS84_A / sqrt(1.0 - e2 * s * s);
    [n * cos(lat) * cos(lon), n * cos(lat) * sin(lon), n * (1.0 - e2) * s]
}

/// Elevation (rad) of an Earth-fixed point seen from a site; −π/2 once decayed.
pub fn elevation(site_ecef: [f64; 3], lat: f64, lon: f64, p: Option<[f64; 3]>) -> f64 {
    let Some(p) = p else { return -PI / 2.0 };
    let d = [p[0] - site_ecef[0], p[1] - site_ecef[1], p[2] - site_ecef[2]];
    // Up vector of the geodetic site.
    let up = [cos(lat) * cos(lon), cos(lat) * sin(lon), sin(lat)];
    let r = sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
    if r <= 0.0 { return PI / 2.0; }
    asin(((d[0] * up[0] + d[1] * up[1] + d[2] * up[2]) / r).clamp(-1.0, 1.0))
}

/// Passes of one satellite over a site within [t0, t1] (Unix s): samples every
/// min(60 s, period / 100), catches a peak between samples by a golden-section search, bisects
/// entries and exits to 0.05 s.
pub fn passes_of(rec: &Satrec, sat: u32, lat: f64, lon: f64, t0: f64, t1: f64) -> Vec<Pass> {
    let st = site(lat, lon);
    let el = |t: f64| elevation(st, lat, lon, ecef(rec, t));
    let step = (rec.period_s() / 100.0).clamp(5.0, 60.0);
    let cross = |mut a: f64, mut b: f64, rising: bool| -> f64 {
        // a below (rising) or above (setting) the threshold, b the other way.
        while b - a > 0.05 {
            let m = 0.5 * (a + b);
            if (el(m) >= MIN_ELEVATION) == rising { b = m; } else { a = m; }
        }
        0.5 * (a + b)
    };
    let peak = |mut a: f64, mut b: f64| -> (f64, f64) {
        let g = 0.618_033_988_749_894_9;
        let (mut c, mut d) = (b - g * (b - a), a + g * (b - a));
        let (mut fc, mut fd) = (el(c), el(d));
        while b - a > 0.5 {
            if fc > fd { b = d; d = c; fd = fc; c = b - g * (b - a); fc = el(c); } else { a = c; c = d; fc = fd; d = a + g * (b - a); fd = el(d); }
        }
        let t = 0.5 * (a + b);
        (t, el(t))
    };
    let mut out = Vec::new();
    let mut t = t0;
    let mut e = el(t);
    let mut cur: Option<Pass> = if e >= MIN_ELEVATION { Some(Pass { sat, aos: t0, los: t1, max_elev: e, open: true }) } else { None };
    let (mut tp, mut ep) = (t, e); // previous sample
    while t < t1 {
        let tn = (t + step).min(t1);
        let en = el(tn);
        match &mut cur {
            Some(p) => {
                p.max_elev = p.max_elev.max(en);
                if en < MIN_ELEVATION {
                    p.los = cross(t, tn, false);
                    p.open = false;
                    let (_, pe) = peak(p.aos.max(t0), p.los);
                    p.max_elev = p.max_elev.max(pe);
                    out.push(*p);
                    cur = None;
                }
            }
            None => {
                if en >= MIN_ELEVATION {
                    cur = Some(Pass { sat, aos: cross(t, tn, true), los: t1, max_elev: en, open: true });
                } else if e > ep && e >= en && e > MIN_ELEVATION - 10.0 * DEG {
                    // A peak between the previous and the next sample may reach the threshold.
                    let (pt, pe) = peak(tp, tn);
                    if pe >= MIN_ELEVATION {
                        out.push(Pass { sat, aos: cross(tp.min(pt), pt, true), los: cross(pt, tn, false), max_elev: pe, open: false });
                    }
                }
            }
        }
        tp = t;
        ep = e;
        t = tn;
        e = en;
    }
    if let Some(p) = cur { out.push(p); }
    out
}

impl Engine {
    /// Installs the space domain (lot P11.2): satellites, reference point of the theatre (rad).
    /// The passes of the first 24 hours are computed here.
    pub fn init_space(&mut self, sats: Vec<SpaceSat>, lat: f64, lon: f64, elements_date: &str, notes: Vec<String>) -> Result<(), String> {
        let recs = sats.iter().map(|s| satrec(&s.orbit).map_err(|e| format!("{}: {e}", s.name))).collect::<Result<Vec<_>, _>>()?;
        let now = self.now_unix();
        {
            let mut sp = self.world.resource_mut::<Space>();
            *sp = Space { enabled: true, sats, lat, lon, passes: Vec::new(), computed_to: now, elements_date: elements_date.to_string(), notes };
        }
        // Registry 54.5: the zone passes of former orbits are dropped.
        if let Some(z) = self.world.get_resource::<ZonePasses>() { z.0.lock().unwrap_or_else(|p| p.into_inner()).clear(); }
        self.world.resource_mut::<SpaceCache>().0 = recs;
        self.extend_passes(now + HORIZON_S);
        Ok(())
    }

    /// Rebuilds the orbits after loading a save.
    pub(crate) fn rebuild_space(&mut self) -> Result<(), String> {
        let recs = self.world.resource::<Space>().sats.iter().map(|s| satrec(&s.orbit)).collect::<Result<Vec<_>, _>>()?;
        self.world.resource_mut::<SpaceCache>().0 = recs;
        // Lot P11.8: the satellites destroyed stay lost.
        self.reapply_destroyed();
        Ok(())
    }

    /// Unix time of the current tick.
    pub fn now_unix(&self) -> f64 { self.world.resource::<Epoch>().unix_start + self.tick().0 as f64 * crate::time::TICK_S }

    /// Whether the space domain is on in this simulation.
    pub fn space_enabled(&self) -> bool { self.world.resource::<Space>().enabled }

    /// The space domain (satellites, passes).
    pub fn space(&self) -> &Space { self.world.resource::<Space>() }

    /// Position of every satellite now (in the order of `space().sats`), none once decayed.
    pub fn satellite_positions(&self) -> Vec<Option<SatPosition>> {
        let t = self.now_unix();
        self.world.resource::<SpaceCache>().0.iter().map(|r| ecef(r, t).map(geodetic)).collect()
    }

    /// Positions of a satellite from `from` to `to` (Unix s) every `step` seconds (ground track).
    pub fn satellite_track(&self, sat: usize, from: f64, to: f64, step: f64) -> Vec<Option<SatPosition>> {
        let Some(r) = self.world.resource::<SpaceCache>().0.get(sat) else { return Vec::new() };
        let n = (((to - from) / step.max(1.0)).floor() as usize).min(10_000);
        (0..=n).map(|k| ecef(r, from + k as f64 * step).map(geodetic)).collect()
    }

    /// Mean inclination (rad) and eccentricity of a satellite's elements.
    pub fn satellite_elements(&self, sat: usize) -> Option<(f64, f64)> { self.world.resource::<SpaceCache>().0.get(sat).map(|r| (r.inclo, r.ecco)) }

    /// Orbital period of a satellite (s).
    pub fn satellite_period(&self, sat: usize) -> Option<f64> { self.world.resource::<SpaceCache>().0.get(sat).map(Satrec::period_s) }

    /// Passes known to a viewer (a side, or the arbiter with `None`): the public catalogue and
    /// its own side's satellites (lot P11.3).
    pub fn known_passes(&self, viewer: Option<u8>) -> Vec<Pass> {
        let sp = self.world.resource::<Space>();
        sp.passes.iter().filter(|p| sp.sats[p.sat as usize].known_to(viewer)).copied().collect()
    }

    /// Registry 26.44: passes over another point of the theatre (rad) within [t0, t1] (Unix s), of
    /// the satellites known to `viewer` (as `known_passes`), in (entry, satellite) order. Computed
    /// on demand for the views; not part of the simulated state (the passes kept by the engine are
    /// those over the theatre's reference point).
    pub fn passes_over(&self, lat: f64, lon: f64, viewer: Option<u8>, t0: f64, t1: f64) -> Vec<Pass> {
        let sp = self.world.resource::<Space>();
        let recs = &self.world.resource::<SpaceCache>().0;
        let mut out: Vec<Pass> = recs.par_iter().enumerate()
            .filter(|(i, _)| sp.sats.get(*i).is_some_and(|s| s.known_to(viewer)))
            .flat_map_iter(|(i, r)| passes_of(r, i as u32, lat, lon, t0, t1)).collect();
        out.sort_by(|a, b| a.aos.total_cmp(&b.aos).then(a.sat.cmp(&b.sat)));
        out
    }

    /// Registry 54.5: passes over the point (lat, lon) (rad) of the adverse imaging and listening
    /// satellites known to `viewer` (every satellite of a side for the arbiter, `None`), from the
    /// start of the scenario (the last 48 hours) to 24 hours ahead, in (entry, satellite) order.
    /// Kept in the engine between calls (`ZonePasses`), extended by the hour; a destroyed
    /// satellite has no pass from its loss on. Not part of the simulated state.
    pub fn isr_passes_over(&self, lat: f64, lon: f64, viewer: Option<u8>) -> Vec<Pass> {
        let sp = self.world.resource::<Space>();
        if !sp.enabled { return Vec::new(); }
        let sats: Vec<u32> = sp.sats.iter().enumerate()
            .filter(|(_, s)| s.family() == "isr" && s.side.is_some() && s.side != viewer && s.known_to(viewer)).map(|(i, _)| i as u32).collect();
        if sats.is_empty() { return Vec::new(); }
        let (start, now) = (self.start(), self.now_unix());
        let target = now + HORIZON_S;
        let recs = &self.world.resource::<SpaceCache>().0;
        let extend = |l: &mut ZoneList| {
            if l.to < target {
                while l.to < target {
                    let (from, to) = (l.to, l.to + ZONE_CHUNK_S);
                    let new: Vec<Vec<Pass>> = sats.par_iter().map(|&i| recs.get(i as usize).map(|r| passes_of(r, i, lat, lon, from, to)).unwrap_or_default()).collect();
                    for p in new.into_iter().flatten() {
                        // A pass open at the end of the previous window continues.
                        if p.aos == from && let Some(q) = l.passes.iter_mut().find(|q| q.sat == p.sat && q.open) {
                            q.los = p.los;
                            q.open = p.open;
                            q.max_elev = q.max_elev.max(p.max_elev);
                            continue;
                        }
                        l.passes.push(p);
                    }
                    l.to = to;
                }
                l.passes.retain(|p| p.open || p.los >= now - PAST_S);
                l.passes.sort_by(|a, b| a.aos.total_cmp(&b.aos).then(a.sat.cmp(&b.sat)));
            }
        };
        let destroyed = &self.world.resource::<super::counterspace::CounterSpace>().destroyed;
        let keep = |l: &ZoneList| -> Vec<Pass> { l.passes.iter().filter(|p| !(p.los >= now && destroyed.contains(&p.sat))).copied().collect() };
        let fresh = || ZoneList { to: start, passes: Vec::new() };
        match self.world.get_resource::<ZonePasses>() {
            Some(c) => {
                let mut m = c.0.lock().unwrap_or_else(|p| p.into_inner());
                let l = m.entry((lat.to_bits(), lon.to_bits(), viewer)).or_insert_with(fresh);
                extend(l);
                keep(l)
            }
            None => { let mut l = fresh(); extend(&mut l); keep(&l) }
        }
    }

    /// Registry 54.5: the adverse imaging and listening passes a side watches: over the theatre's
    /// reference point and over the zones of its own objectives, as one list (`merge_passes`).
    /// Without objective zones, the reference passes alone, as before.
    pub fn watched_isr_passes(&self, side: u8) -> Vec<Pass> {
        let sp = self.world.resource::<Space>();
        let isr = |p: &Pass| sp.sats.get(p.sat as usize).is_some_and(|s| s.family() == "isr" && s.side.is_some_and(|x| x != side));
        let mut all: Vec<Pass> = self.known_passes(Some(side)).into_iter().filter(isr).collect();
        let mut zones: Vec<(u64, u64)> = self.objectives().iter().filter(|o| o.side == side).filter_map(|o| o.kind.zone()).map(|z| (z.lat.to_bits(), z.lon.to_bits())).collect();
        zones.sort_unstable();
        zones.dedup();
        if zones.is_empty() || !sp.enabled { return all; }
        for (la, lo) in zones { all.extend(self.isr_passes_over(f64::from_bits(la), f64::from_bits(lo), Some(side))); }
        merge_passes(all)
    }

    /// Passes of the satellites serving a side (or all, `None`) still to end, from now.
    pub fn passes_ahead(&self, side: Option<u8>) -> Vec<Pass> {
        let now = self.now_unix();
        let sp = self.world.resource::<Space>();
        sp.passes.iter().filter(|p| p.los >= now && side.is_none_or(|s| sp.sats[p.sat as usize].side == Some(s))).copied().collect()
    }

    /// Computes the passes up to `to` (Unix s) without running the simulation (tools).
    pub fn space_extend_to(&mut self, to: f64) { if self.space_enabled() { self.extend_passes(to); } }

    /// Computes the passes up to `to` (Unix s), merging the passes still open.
    fn extend_passes(&mut self, to: f64) {
        let (from, lat, lon) = { let sp = self.world.resource::<Space>(); (sp.computed_to, sp.lat, sp.lon) };
        if to <= from { return; }
        let recs = &self.world.resource::<SpaceCache>().0;
        let new: Vec<Vec<Pass>> = recs.par_iter().enumerate().map(|(i, r)| passes_of(r, i as u32, lat, lon, from, to)).collect();
        let now = self.now_unix();
        let mut sp = self.world.resource_mut::<Space>();
        for (i, list) in new.into_iter().enumerate() {
            for p in list {
                // A pass open at the end of the previous window continues.
                if p.aos == from && let Some(q) = sp.passes.iter_mut().find(|q| q.sat == i as u32 && q.open) {
                    q.los = p.los;
                    q.open = p.open;
                    q.max_elev = q.max_elev.max(p.max_elev);
                    continue;
                }
                sp.passes.push(p);
            }
        }
        // Passes ended more than 48 hours ago are dropped (the journal shows the recent ones).
        sp.passes.retain(|p| p.open || p.los >= now - PAST_S);
        sp.passes.sort_by(|a, b| a.aos.total_cmp(&b.aos).then(a.sat.cmp(&b.sat)));
        sp.computed_to = to;
    }

    /// Hourly extension of the passes (every 10 s of simulated time, nothing when space is off).
    pub(crate) fn run_space(&mut self, t: crate::time::Tick) {
        if t.0 % 1000 != SPACE_PHASE || !self.world.resource::<Space>().enabled { return; }
        let now = self.now_unix();
        if self.world.resource::<Space>().computed_to - now < HORIZON_S - EXTEND_S {
            self.extend_passes(now + HORIZON_S);
        }
        // Lot P11.5.a: background GNSS quality, every minute; P11.5.c: active jamming sources.
        self.run_gnss();
        self.run_gnss_jam();
        self.run_gnss_drift();
        // Lot P11.6.e/f: satellite communications jamming, drones steered by satellite.
        self.run_satcom();
        // Lot P11.8: anti-satellite orders.
        self.run_counterspace();
        // Lot P11.4: shots, products, electronic intelligence.
        self.run_space_intel();
    }
}

/// Reference orbit of the `k`-th of `count` satellites of a system without public elements:
/// perigee and apogee heights (m), inclination (rad), `planes` evenly spread in right ascension,
/// satellites evenly spread in each plane, `phase` (0..1) turning the whole pattern.
#[allow(clippy::too_many_arguments)]
pub fn reference_orbit(epoch_unix: f64, perigee: f64, apogee: f64, incl: f64, planes: u32, count: u32, k: u32, phase: f64) -> RefOrbit {
    let re = 6_378_137.0;
    let (rp, ra) = (re + perigee, re + apogee.max(perigee));
    let a = 0.5 * (rp + ra);
    let ecc = (ra - rp) / (ra + rp);
    let mu = 3.986_004_418e14;
    let n = sqrt(mu / (a * a * a)) * 60.0; // rad/min
    let planes = planes.clamp(1, count.max(1));
    let per_plane = count.div_ceil(planes).max(1);
    let (p, j) = (k % planes, k / planes);
    let raan = crate::math::wrap_tau(TAU * (phase + p as f64 / planes as f64));
    let ma = crate::math::wrap_tau(TAU * (phase * 3.0 + j as f64 / per_plane as f64 + p as f64 / (planes * per_plane) as f64));
    RefOrbit { epoch_unix, ecc, incl, raan, argp: 0.0, mean_anomaly: ma, mean_motion: n }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ISS: (&str, &str) = (
        "1 25544U 98067A   26331.50000000  .00010000  00000-0  18000-3 0  9990",
        "2 25544  51.6400 120.0000 0005000  90.0000 270.0000 15.50000000400000",
    );

    #[test]
    fn positions_and_passes_are_sane() {
        let rec = satrec(&Orbit::Tle { line1: ISS.0.into(), line2: ISS.1.into(), no_drag: false }).unwrap();
        let t0 = crate::astro::unix_time(2026, 11, 27, 12, 0, 0.0);
        let p = geodetic(ecef(&rec, t0).unwrap());
        assert!(p.alt > 350e3 && p.alt < 450e3, "{p:?}");
        assert!(p.lat.abs() <= 51.7 * DEG);
        // About four to six passes a day over Kaliningrad above 10°.
        let ps = passes_of(&rec, 0, 54.7 * DEG, 20.5 * DEG, t0, t0 + 86_400.0);
        assert!((2..=8).contains(&ps.len()), "{ps:?}");
        for w in &ps { assert!(w.los > w.aos && w.los - w.aos < 900.0 && w.max_elev >= MIN_ELEVATION); }
    }

    #[test]
    fn reference_orbit_period_matches_kepler() {
        let r = reference_orbit(0.0, 548e3, 773e3, 98.0 * DEG, 2, 5, 3, 0.25);
        let rec = satrec(&Orbit::Reference(r)).unwrap();
        // KH-11 reference orbit: about 97.9 min.
        assert!((rec.period_s() / 60.0 - 97.9).abs() < 0.5, "{}", rec.period_s() / 60.0);
    }

    #[test]
    fn no_drag_blanks_bstar() {
        let rec = satrec(&Orbit::Tle { line1: ISS.0.into(), line2: ISS.1.into(), no_drag: true }).unwrap();
        assert_eq!(rec.bstar, 0.0);
    }
}
