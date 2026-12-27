//! What the player sees of space (lot P11.3): satellites known to the viewer, their positions and
//! ground tracks, the footprint of the selected one, the passes over the theatre and the adverse
//! intelligence passes about to start. Built from the engine for the map and the Space panel.

use serde::Serialize;
use storm_core::engine::space::{SatPosition, MIN_ELEVATION};
use storm_core::engine::Engine;
use storm_core::math::{acos, cos, sin, asin, atan2, DEG, PI, TAU};
use storm_data::Base;

/// Earth radius for the footprints (m).
const R: f64 = 6_371_000.0;

#[derive(Clone, Debug, Serialize)]
pub struct SatView {
    pub i: u32,
    pub name: String,
    pub system: String,
    pub system_name: String,
    /// 0 blue, 1 red, −1 none.
    pub side: i8,
    pub family: &'static str,
    pub category: String,
    pub public: bool,
    /// Sub-satellite point (degrees) and height (m); none once decayed.
    pub lon: f64,
    pub lat: f64,
    pub alt: f64,
    /// Above the theatre now (elevation ≥ 10° from the reference point).
    pub above: bool,
    /// Period (s).
    pub period: f64,
    /// Ground radius it sees above 10° of elevation (km): « covers the map » test.
    pub reach_km: f64,
    /// Ground track, past ten minutes then ahead, in segments split at the antimeridian.
    pub track: Vec<Vec<[f64; 2]>>,
}

#[derive(Clone, Copy, Debug, Serialize)]
/// A pass; `open` while it lasts beyond the computed window (geostationary satellites).
pub struct PassView { pub sat: u32, pub aos: f64, pub los: f64, pub max_elev: f64, pub open: bool }

#[derive(Clone, Debug, Serialize)]
pub struct SpaceView {
    pub enabled: bool,
    pub now: f64,
    pub start: f64,
    /// Reference point of the theatre (degrees: lon, lat).
    pub point: [f64; 2],
    pub elements_date: String,
    pub notes: Vec<String>,
    pub sats: Vec<SatView>,
    /// Passes known to the viewer, from an hour ago to 24 h ahead.
    pub passes: Vec<PassView>,
    /// Adverse intelligence passes starting within the warning lead (or under way).
    pub upcoming: Vec<PassView>,
    /// Footprints of the selected satellite: horizon circle (elevation 10°) and swath strip along
    /// its track for the next ten minutes, when the base gives a swath.
    pub horizon: Vec<[f64; 2]>,
    pub swath: Vec<[f64; 2]>,
    /// Lot P11.8: rule "space weapons" of the viewer's side (0 forbidden, 1 reversible, 2 all),
    /// its anti-satellite launchers and orders, the satellites destroyed.
    pub roe: u8,
    /// Side of the viewer (−1 for the arbiter).
    pub viewer: i8,
    pub asats: Vec<AsatView>,
    pub orders: Vec<AsatOrderView>,
    pub destroyed: Vec<String>,
    /// Registry 26.44: regions of the theatre the passes can be computed over (the viewer's
    /// objectives, every side's for the arbiter), and the one the passes are over (none: the
    /// theatre's reference point).
    pub regions: Vec<RegionView>,
    pub region: Option<usize>,
}

/// Registry 26.44: passes over a region kept for the views, by (region, viewer, 5-min slot,
/// satellites): read only, not part of the simulation.
type RegionKey = (u64, u64, Option<u8>, u64, usize);
static REGION_CACHE: std::sync::Mutex<Option<(RegionKey, Vec<storm_core::engine::space::Pass>)>> = std::sync::Mutex::new(None);
const REGION_SLOT_S: f64 = 300.0;

/// A region of the theatre for the passes (registry 26.44): name, centre (degrees).
#[derive(Clone, Debug, Serialize)]
pub struct RegionView { pub name: String, pub lat: f64, pub lon: f64 }

/// Registry 26.44: regions of the theatre: the zones of the objectives of `viewer` (all for the
/// arbiter), in objective order, one per name.
pub fn regions(e: &Engine, viewer: Option<u8>) -> Vec<RegionView> {
    let mut out: Vec<RegionView> = Vec::new();
    for o in e.objectives().iter().filter(|o| viewer.is_none_or(|v| o.side == v)) {
        let Some(z) = o.kind.zone() else { continue };
        if out.iter().any(|r| r.name == o.name) { continue; }
        out.push(RegionView { name: o.name.clone(), lat: z.lat / DEG, lon: z.lon / DEG });
    }
    out
}

/// Registry 54.5: the region named `name` among the regions of `viewer` (its index), none when
/// no name is given or no objective of the viewer bears it any more.
pub fn region_named(e: &Engine, viewer: Option<u8>, name: Option<&str>) -> Option<usize> {
    let name = name.filter(|n| !n.is_empty())?;
    regions(e, viewer).iter().position(|r| r.name == name)
}

/// Registry 54.5: the passes the alerts of the player's side follow (banner of the Space window,
/// log lines and automatic stop ten minutes ahead, sounds): over the region chosen in « Passages
/// sur » (by name; the adverse imaging and listening satellites, the only ones alerted), else over
/// the theatre's reference point.
pub fn alert_passes(e: &Engine, viewer: Option<u8>, region: Option<&str>) -> Vec<storm_core::engine::space::Pass> {
    match region.and_then(|n| regions(e, viewer).into_iter().find(|r| r.name == n)) {
        Some(r) => e.isr_passes_over(r.lat * DEG, r.lon * DEG, viewer),
        None => e.known_passes(viewer),
    }
}

/// An anti-satellite launcher of the viewer's side (lot P11.8).
#[derive(Clone, Debug, Serialize)]
pub struct AsatView { pub unit: u32, pub name: String, pub rounds: u8 }

/// An anti-satellite order of the viewer's side: state `waiting`, `flying`, `hit`, `missed`,
/// `cancelled`, `void`.
#[derive(Clone, Debug, Serialize)]
pub struct AsatOrderView { pub id: u32, pub unit: u32, pub sat: u32, pub sat_name: String, pub state: &'static str, pub hit_at: f64 }

/// Ring of points at an angular radius `ang` (rad) around (lat, lon) (rad), as [lon, lat] degrees.
fn cap(lat: f64, lon: f64, ang: f64) -> Vec<[f64; 2]> {
    (0..=72).map(|k| {
        let b = TAU * k as f64 / 72.0;
        let la = asin(sin(lat) * cos(ang) + cos(lat) * sin(ang) * cos(b));
        let lo = lon + atan2(sin(b) * sin(ang) * cos(lat), cos(ang) - sin(lat) * sin(la));
        [wrap180(lo / DEG), la / DEG]
    }).collect()
}

fn wrap180(x: f64) -> f64 { let mut y = (x + 180.0).rem_euclid(360.0) - 180.0; if y == -180.0 { y = 180.0; } y }

/// Positions as line segments, split where the track crosses the antimeridian.
fn segments(pts: &[Option<SatPosition>]) -> Vec<Vec<[f64; 2]>> {
    let mut out: Vec<Vec<[f64; 2]>> = Vec::new();
    let mut cur: Vec<[f64; 2]> = Vec::new();
    for p in pts {
        let Some(p) = p else { if cur.len() > 1 { out.push(std::mem::take(&mut cur)); } cur.clear(); continue };
        let q = [wrap180(p.lon / DEG), p.lat / DEG];
        if let Some(last) = cur.last() && (q[0] - last[0]).abs() > 180.0 {
            if cur.len() > 1 { out.push(std::mem::take(&mut cur)); }
            cur.clear();
        }
        cur.push(q);
    }
    if cur.len() > 1 { out.push(cur); }
    out
}

/// Angular radius (rad) of the ground seen above `MIN_ELEVATION` from height `h` (m).
pub fn horizon_angle(h: f64) -> f64 {
    let e = MIN_ELEVATION;
    (acos((R / (R + h.max(0.0)) * cos(e)).clamp(-1.0, 1.0)) - e).max(0.0)
}

/// The space view of a viewer (a side, or the arbiter with `None`): satellites of the given
/// families (`isr`, `warning`, `nav`, `comms`, `other`; the panel lists all, the map draws these),
/// tracks when `tracks`, footprints of `selected`.
pub fn view(e: &Engine, base: &Base, viewer: Option<u8>, families: &[String], tracks: bool, selected: Option<u32>) -> SpaceView {
    view_region(e, base, viewer, families, tracks, selected, None)
}

/// Registry 54.5: same, the region given by its name (`region_named`).
pub fn view_named(e: &Engine, base: &Base, viewer: Option<u8>, families: &[String], tracks: bool, selected: Option<u32>, region: Option<&str>) -> SpaceView {
    view_region(e, base, viewer, families, tracks, selected, region_named(e, viewer, region))
}

/// Same, the passes over region `region` of `regions` (registry 26.44) when given.
pub fn view_region(e: &Engine, base: &Base, viewer: Option<u8>, families: &[String], tracks: bool, selected: Option<u32>, region: Option<usize>) -> SpaceView {
    let sp = e.space();
    let (now, start) = (e.now_unix(), e.start());
    let mut v = SpaceView { enabled: sp.enabled, now, start, point: [sp.lon / DEG, sp.lat / DEG], elements_date: sp.elements_date.clone(),
        notes: sp.notes.clone(), sats: Vec::new(), passes: Vec::new(), upcoming: Vec::new(), horizon: Vec::new(), swath: Vec::new(),
        roe: 0, viewer: viewer.map_or(-1, |x| x as i8), asats: Vec::new(), orders: Vec::new(), destroyed: Vec::new(),
        regions: regions(e, viewer), region: None };
    if !sp.enabled { return v; }
    // Lot P11.8: counter-space of the viewer (the arbiter sees the red side's, which alone has it).
    {
        use storm_core::engine::counterspace::AsatState;
        let cs = e.counter_space();
        let side = viewer.unwrap_or(1);
        v.roe = cs.roe_of(side) as u8;
        let name = |id: storm_core::engine::UnitId| e.unit(id).and_then(|u| base.platforms.get(u.platform as usize)).map(|p| p.name.clone()).unwrap_or_default();
        for (id, a) in &cs.asats {
            if e.unit(*id).is_some_and(|u| u.alive && u.side == side) { v.asats.push(AsatView { unit: id.0, name: name(*id), rounds: a.rounds }); }
        }
        for o in cs.orders.iter().filter(|o| o.side == side) {
            let (state, hit_at) = match o.state {
                AsatState::Waiting => ("waiting", 0.0), AsatState::Flying { hit_at } => ("flying", hit_at), AsatState::Hit => ("hit", 0.0),
                AsatState::Missed => ("missed", 0.0), AsatState::Cancelled => ("cancelled", 0.0), AsatState::Void => ("void", 0.0),
            };
            v.orders.push(AsatOrderView { id: o.id, unit: o.unit.0, sat: o.sat, sat_name: sp.sats.get(o.sat as usize).map(|s| s.name.clone()).unwrap_or_default(), state, hit_at });
        }
        v.destroyed = cs.destroyed.iter().filter_map(|i| sp.sats.get(*i as usize)).map(|s| s.name.clone()).collect();
    }
    let pos = e.satellite_positions();
    let above: std::collections::BTreeSet<u32> = sp.passes.iter().filter(|p| p.aos <= now && p.los >= now).map(|p| p.sat).collect();
    for (i, s) in sp.sats.iter().enumerate() {
        if !s.known_to(viewer) { continue; }
        let Some(p) = pos.get(i).copied().flatten() else { continue };
        let period = e.satellite_period(i).unwrap_or(0.0);
        let fam = s.family();
        let track = if tracks && families.iter().any(|f| f == fam) && period > 0.0 && period < 20_000.0 {
            // Low orbits: ten minutes back, one revolution ahead (at most 100 min), every 30 s.
            let ahead = period.min(6000.0);
            segments(&e.satellite_track(i, now - 600.0, now + ahead, 30.0))
        } else if tracks && families.iter().any(|f| f == fam) && (20_000.0..80_000.0).contains(&period) {
            // Medium and highly elliptical orbits: two hours back and four ahead, every 5 min.
            segments(&e.satellite_track(i, now - 7200.0, now + 14_400.0, 300.0))
        } else { Vec::new() };
        let sys = base.satellites.iter().find(|b| b.key == s.system);
        v.sats.push(SatView { i: i as u32, name: s.name.clone(), system: s.system.clone(), system_name: sys.map(|b| b.name.clone()).unwrap_or_default(),
            side: s.side.map_or(-1, |x| x as i8), family: fam, category: s.category.clone(), public: s.public,
            lon: wrap180(p.lon / DEG), lat: p.lat / DEG, alt: p.alt, above: above.contains(&(i as u32)), period, reach_km: horizon_angle(p.alt) * R / 1000.0, track });
        if selected == Some(i as u32) {
            v.horizon = cap(p.lat, p.lon, horizon_angle(p.alt));
            if let Some(w) = sys.and_then(|b| b.swath).filter(|w| *w > 0.0) {
                // Strip of half-width w/2 along the next ten minutes of the track.
                let pts: Vec<SatPosition> = e.satellite_track(i, now, now + 600.0, 20.0).into_iter().flatten().collect();
                let half = w / 2.0 / R;
                let mut left = Vec::new();
                let mut right = Vec::new();
                for k in 0..pts.len() {
                    let (a, b) = if k + 1 < pts.len() { (pts[k], pts[k + 1]) } else if k > 0 { (pts[k - 1], pts[k]) } else { break };
                    // Bearing of the track, then the two points abeam at the half-swath.
                    let brg = atan2(sin(b.lon - a.lon) * cos(b.lat), cos(a.lat) * sin(b.lat) - sin(a.lat) * cos(b.lat) * cos(b.lon - a.lon));
                    let q = pts[k];
                    for (side_brg, list) in [(brg + PI / 2.0, &mut right), (brg - PI / 2.0, &mut left)] {
                        let la = asin(sin(q.lat) * cos(half) + cos(q.lat) * sin(half) * cos(side_brg));
                        let lo = q.lon + atan2(sin(side_brg) * sin(half) * cos(q.lat), cos(half) - sin(q.lat) * sin(la));
                        list.push([wrap180(lo / DEG), la / DEG]);
                    }
                }
                if left.len() > 1 && left.iter().chain(right.iter()).all(|p| p[0].abs() < 179.0) {
                    left.reverse();
                    let mut ring = right;
                    ring.extend(left);
                    ring.push(ring[0]);
                    v.swath = ring;
                }
            }
        }
    }
    let known = e.known_passes(viewer);
    v.passes = known.iter().filter(|p| p.los >= now - 3600.0 && p.aos <= now + 86_400.0)
        .map(|p| PassView { sat: p.sat, aos: p.aos, los: p.los, max_elev: p.max_elev / DEG, open: p.open }).collect();
    // Registry 26.44: the passes over a region of the theatre instead, computed for the view.
    if let Some(r) = region.and_then(|i| v.regions.get(i).map(|r| (i, r.lat, r.lon))) {
        v.region = Some(r.0);
        // Computed for a window of 5 min more and kept while the window holds (views poll often).
        let slot = (now / REGION_SLOT_S).floor();
        let key = (r.1.to_bits(), r.2.to_bits(), viewer, slot.to_bits(), sp.sats.len());
        let mut cache = REGION_CACHE.lock().unwrap_or_else(|p| p.into_inner());
        let list = match cache.as_ref().filter(|c| c.0 == key) {
            Some(c) => c.1.clone(),
            None => {
                let l = e.passes_over(r.1 * DEG, r.2 * DEG, viewer, slot * REGION_SLOT_S - 3600.0, slot * REGION_SLOT_S + 86_400.0 + REGION_SLOT_S);
                *cache = Some((key, l.clone()));
                l
            }
        };
        v.passes = list.into_iter().filter(|p| p.los >= now - 3600.0 && p.aos <= now + 86_400.0)
            .map(|p| PassView { sat: p.sat, aos: p.aos, los: p.los, max_elev: p.max_elev / DEG, open: p.open }).collect();
    }
    // Registry 54.5: the banner follows the region chosen, as the log, the stop and the sounds.
    let alert = match v.region.and_then(|i| v.regions.get(i)) {
        Some(r) => e.isr_passes_over(r.lat * DEG, r.lon * DEG, viewer),
        None => known,
    };
    v.upcoming = alert.iter().filter(|p| {
        let s = &sp.sats[p.sat as usize];
        s.family() == "isr" && s.side.is_some() && s.side != viewer && viewer.is_some()
            && p.aos - crate::log::SPACE_LEAD_S <= now && p.los >= now
    }).map(|p| PassView { sat: p.sat, aos: p.aos, los: p.los, max_elev: p.max_elev / DEG, open: p.open }).collect();
    v
}

/// Information card of a satellite (lot P11.3 bis): what the base and the engine know of it.
#[derive(Clone, Debug, Serialize)]
pub struct SatCard {
    pub i: u32,
    pub name: String,
    pub system: String,
    pub system_name: String,
    pub category: String,
    pub family: &'static str,
    pub mission: String,
    pub nations: Vec<String>,
    pub side: i8,
    pub public: bool,
    pub elements_date: String,
    /// Satellites of the system in service, with public elements, orbital planes.
    pub count: u32,
    pub published: u32,
    pub planes: u32,
    /// Now: sub-satellite point (degrees), height (m), above the theatre.
    pub lon: f64,
    pub lat: f64,
    pub alt: f64,
    pub above: bool,
    /// Orbit: period (s), inclination (degrees), eccentricity; reference perigee and apogee (m).
    pub period: f64,
    pub inclination: f64,
    pub eccentricity: f64,
    pub perigee: f64,
    pub apogee: f64,
    pub reach_km: f64,
    /// Ground resolution and swath (m), when the base gives them.
    pub resolution: Option<f64>,
    pub swath: Option<f64>,
    /// Next passes over the theatre known to the viewer (at most six).
    pub passes: Vec<PassView>,
}

/// The card of satellite `i` for a viewer, none if the viewer does not know it.
pub fn card(e: &Engine, base: &Base, viewer: Option<u8>, i: u32) -> Option<SatCard> {
    let sp = e.space();
    let s = sp.sats.get(i as usize)?;
    if !sp.enabled || !s.known_to(viewer) { return None; }
    let now = e.now_unix();
    let sys = base.satellites.iter().find(|b| b.key == s.system);
    let p = e.satellite_positions().get(i as usize).copied().flatten();
    let (incl, ecc) = e.satellite_elements(i as usize).unwrap_or((0.0, 0.0));
    let passes: Vec<PassView> = e.known_passes(viewer).into_iter().filter(|q| q.sat == i && q.los >= now).take(6)
        .map(|q| PassView { sat: q.sat, aos: q.aos, los: q.los, max_elev: q.max_elev / DEG, open: q.open }).collect();
    let above = passes.iter().any(|q| q.aos <= now);
    Some(SatCard {
        i, name: s.name.clone(), system: s.system.clone(), system_name: sys.map(|b| b.name.clone()).unwrap_or_default(),
        category: s.category.clone(), family: s.family(), mission: sys.map(|b| b.mission.clone()).unwrap_or_default(),
        nations: sys.map(|b| b.nations.clone()).unwrap_or_default(), side: s.side.map_or(-1, |x| x as i8), public: s.public,
        elements_date: sp.elements_date.clone(), count: sys.map_or(0, |b| b.count), published: sp.sats.iter().filter(|x| x.system == s.system && x.public).count() as u32,
        planes: sys.map_or(1, |b| b.planes),
        lon: p.map_or(0.0, |p| wrap180(p.lon / DEG)), lat: p.map_or(0.0, |p| p.lat / DEG), alt: p.map_or(0.0, |p| p.alt), above,
        period: e.satellite_period(i as usize).unwrap_or(0.0), inclination: incl / DEG, eccentricity: ecc,
        perigee: sys.map_or(0.0, |b| b.perigee), apogee: sys.map_or(0.0, |b| b.apogee), reach_km: p.map_or(0.0, |p| horizon_angle(p.alt) * R / 1000.0),
        resolution: sys.and_then(|b| b.resolution), swath: sys.and_then(|b| b.swath), passes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horizon_of_a_low_satellite() {
        // 500 km, 10° above the horizon: about 1 700 km of ground radius.
        let r = horizon_angle(500e3) * R / 1000.0;
        assert!((1500.0..1900.0).contains(&r), "{r}");
    }

    #[test]
    fn tracks_split_at_the_antimeridian() {
        let p = |lon: f64| Some(SatPosition { lat: 0.0, lon: lon * DEG, alt: 5e5 });
        let s = segments(&[p(170.0), p(178.0), p(-176.0), p(-170.0)]);
        assert_eq!(s.len(), 2);
    }
}
