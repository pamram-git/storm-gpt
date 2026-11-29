//! GNSS view for the map and the unit card (lot P11.5.g): jamming zones the viewer knows, cells
//! of degraded background quality for its side, its drones and ships without satellites.
//!
//! Fog of war: the viewer sees the zones of the scenario (Kaliningrad, drawn zones), its own
//! jammers switched on, and the enemy jammers switched on that its side holds as contacts
//! (a jammer radiates: ESM and listening satellites find it, lot P11.5.h). The arbiter sees all.

use storm_core::engine::gnss::{GnssQuality, CELL};
use storm_core::engine::{Engine, UnitId};
use storm_core::math::DEG;

/// A jamming zone on the map: centre (degrees), radius of full effect, maximum radii against
/// ground and airborne receivers (km), spoofing offset (km, 0 for a plain jammer).
#[derive(Clone, Debug, serde::Serialize)]
pub struct ZoneView {
    pub lat: f64,
    pub lon: f64,
    pub full_km: f64,
    pub ground_km: f64,
    pub air_km: f64,
    pub spoof_km: f64,
    /// 0 own jammer, 1 enemy jammer, 2 zone of the scenario.
    pub kind: u8,
    pub name: String,
    /// Jamming of the communications by satellite (lot P11.6.g), not of the navigation.
    pub sat: bool,
}

/// A grid cell (south-west corner and size, degrees) of moderate (1) or poor (2) quality.
#[derive(Clone, Debug, serde::Serialize)]
pub struct CellView {
    pub lat: f64,
    pub lon: f64,
    pub size: f64,
    pub level: u8,
    pub sats: u8,
}

/// A unit of the viewer navigating without satellites (`lost`) or whose position is doubtful
/// (spoofing noticed): position (degrees).
#[derive(Clone, Debug, serde::Serialize)]
pub struct UnitGnss {
    pub id: u32,
    pub lat: f64,
    pub lon: f64,
    pub doubtful: bool,
    /// Satellite link cut (lot P11.6.g), not navigation lost.
    pub sat: bool,
}

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct GnssView {
    pub enabled: bool,
    pub zones: Vec<ZoneView>,
    pub cells: Vec<CellView>,
    pub units: Vec<UnitGnss>,
}

/// The view of a side (`Some`) or of the arbiter (`None`, the cells of the blue side).
pub fn view(e: &Engine, viewer: Option<u8>, names: &std::collections::BTreeMap<u32, String>) -> GnssView {
    if !e.space_enabled() { return GnssView::default(); }
    let g = e.gnss_jam();
    let pic = viewer.map(|v| e.picture(v));
    let mut zones = Vec::new();
    // Before the first check (every 10 s), the sources as they are now (defect D3 of the manual).
    let gsrc = if g.active.is_empty() { e.gnss_sources() } else { g.active.clone() };
    for s in &gsrc {
        let (kind, name) = match s.unit {
            None => (2u8, String::new()),
            Some(u) => {
                let side = e.unit(u).map_or(255, |x| x.side);
                let own = viewer.is_none_or(|v| v == side);
                if !own && pic.as_ref().is_none_or(|p| p.track_of(u).is_none()) { continue; }
                (if viewer.is_none() { side.min(1) } else if own { 0 } else { 1 }, names.get(&u.0).cloned().unwrap_or_default())
            }
        };
        zones.push(ZoneView { lat: s.lat / DEG, lon: s.lon / DEG, full_km: s.range_ground / 3000.0, ground_km: s.range_ground / 1000.0,
            air_km: s.range_air / 1000.0, spoof_km: s.spoof_offset / 1000.0, kind, name, sat: false });
    }
    // Zone names of the scenario, in order after the jammers.
    let mut zn = g.zones.iter().map(|z| z.name.clone());
    for z in zones.iter_mut().filter(|z| z.kind == 2) { z.name = zn.next().unwrap_or_default(); }
    // Lot P11.6.g: satellite communications jammers and zones, with the same fog of war.
    let sj = e.satcom_jam();
    let mut szn = sj.zones.iter().map(|z| z.name.clone());
    let ssrc = if sj.active.is_empty() { e.satcom_sources() } else { sj.active.clone() };
    for s in &ssrc {
        let (kind, name) = match s.unit {
            None => (2u8, szn.next().unwrap_or_default()),
            Some(u) => {
                let side = e.unit(u).map_or(255, |x| x.side);
                let own = viewer.is_none_or(|v| v == side);
                if !own && pic.as_ref().is_none_or(|p| p.track_of(u).is_none()) { continue; }
                (if viewer.is_none() { side.min(1) } else if own { 0 } else { 1 }, names.get(&u.0).cloned().unwrap_or_default())
            }
        };
        zones.push(ZoneView { lat: s.lat / DEG, lon: s.lon / DEG, full_km: s.range / 3000.0, ground_km: s.range / 1000.0, air_km: s.range / 1000.0,
            spoof_km: 0.0, kind, name, sat: true });
    }
    let side = viewer.unwrap_or(0);
    let grid = e.gnss_grid();
    let cells = grid.centres().into_iter().filter_map(|(la, lo)| {
        let q = e.gnss_quality(side, la, lo);
        let level = match q { GnssQuality::Good => return None, GnssQuality::Moderate => 1, GnssQuality::Poor => 2 };
        Some(CellView { lat: (la - CELL / 2.0) / DEG, lon: (lo - CELL / 2.0) / DEG, size: CELL / DEG, level, sats: e.gnss_sats_in_view(side, la, lo) })
    }).collect();
    let mine = |id: UnitId| e.unit(id).is_some_and(|u| u.alive && viewer.is_none_or(|v| u.side == v));
    let mut units: Vec<UnitGnss> = g.lost.iter().filter(|u| mine(**u)).filter_map(|u| e.unit(*u)).map(|u| UnitGnss {
        id: u.id.0, lat: u.lat / DEG, lon: u.lon / DEG, doubtful: g.spoofed.get(&u.id).is_some_and(|s| s.noticed), sat: false }).collect();
    // The arbiter also sees the units led astray before anyone notices.
    if viewer.is_none() {
        for (id, _) in g.spoofed.iter().filter(|(id, s)| !s.noticed && !g.lost.contains(id)) {
            if let Some(u) = e.unit(*id).filter(|u| u.alive) { units.push(UnitGnss { id: u.id.0, lat: u.lat / DEG, lon: u.lon / DEG, doubtful: true, sat: false }); }
        }
    }
    // Lot P11.6.g: the viewer's drones whose satellite link is cut.
    for id in sj.cut.keys().filter(|u| mine(**u)) {
        if let Some(u) = e.unit(*id) { units.push(UnitGnss { id: u.id.0, lat: u.lat / DEG, lon: u.lon / DEG, doubtful: false, sat: true }); }
    }
    GnssView { enabled: true, zones, cells, units }
}

/// Satellite link state of a unit for its card (lot P11.6.g): a dictionary key, none for a unit
/// without satellite means or with space off — "sat.ok", "sat.out" (out of coverage or jammed),
/// "sat.returning" (a drone returning for want of a link).
pub fn sat_state(e: &Engine, unit: UnitId) -> Option<&'static str> {
    if !e.space_enabled() { return None; }
    let sj = e.satcom_jam();
    let c = e.comms();
    use storm_core::engine::comms::{MILSATCOM_FAMILY, OPERATOR_MILSAT_FAMILY, OPERATOR_SAT_FAMILY};
    let has = c.fits.get(&unit).is_some_and(|v| v.iter().any(|f| c.models.get(f.model as usize)
        .is_some_and(|m| matches!(m.family, 2 | MILSATCOM_FAMILY | OPERATOR_SAT_FAMILY | OPERATOR_MILSAT_FAMILY))));
    if !has { return None; }
    if sj.returning.contains_key(&unit) { return Some("sat.returning"); }
    Some(if e.sat_link_cut(unit) { "sat.out" } else { "sat.ok" })
}

/// GNSS state of a unit for its card (lot P11.5.g): a dictionary key, none when it does not
/// apply (space off) — "gnss.good", "gnss.moderate", "gnss.lost", "gnss.doubtful", "gnss.jammed".
/// The owner does not know an unnoticed spoofing: it reads the background quality.
pub fn unit_state(e: &Engine, unit: UnitId, owner_view: bool) -> Option<&'static str> {
    if !e.space_enabled() { return None; }
    let u = e.unit(unit)?;
    let g = e.gnss_jam();
    if g.spoofed.get(&unit).is_some_and(|s| s.noticed) { return Some("gnss.doubtful"); }
    if g.lost.contains(&unit) { return Some("gnss.lost"); }
    if !owner_view && g.spoofed.contains_key(&unit) { return Some("gnss.spoofed"); }
    let airborne = storm_core::engine::sense::domain_of(&u) == storm_core::engine::sense::AIR;
    if e.gnss_jamming(u.lat, u.lon, airborne) > 0.0 { return Some("gnss.jammed"); }
    // Good quality: shown only for the units that navigate by it (drones and ships).
    let navigates = g.drones.contains(&unit) || matches!(u.motion, storm_core::engine::Motion::Sea(_));
    match e.gnss_quality(u.side, u.lat, u.lon) {
        GnssQuality::Good => navigates.then_some("gnss.good"),
        GnssQuality::Moderate => Some("gnss.moderate"),
        GnssQuality::Poor => Some("gnss.lost"),
    }
}
