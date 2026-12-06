//! Jamming of the communications by satellite (lots P11.6.e and P11.6.f), a playful
//! approximation like the GNSS jamming of lot P11.5 (decisions of P, 28/11/2026).
//!
//! - A satellite communications jammer switched on (`Command::SetJamming`), or a jamming zone of
//!   the scenario, cuts the satellite terminals near it: full effect up to a third of its radius,
//!   then a linear fall to zero at the radius (the GNSS curve, `gnss::jam_intensity`); a terminal
//!   is cut at an intensity of 0.5 or more. Like a GNSS jammer, it hampers every side.
//! - A jammer (not a zone) also neutralises one satellite: the military communications satellite
//!   of another side highest in its sky (above 10°); no terminal goes through it any more.
//! - Starlink terminals can be jammed only with the scenario's Starlink option (lot P11.6.d).
//! - A drone steered by satellite whose link is cut for two minutes returns to its base, or to
//!   its starting point without one; it resumes its task or mission when the link comes back.
//!
//! Sources and neutralised satellites are taken every 10 s with the space checks; everything is
//! saved (format 29), so that a resumed run is the same as a continuous one.

use super::gnss::{jam_intensity, GnssGrid, LOST_THRESHOLD};
use super::space::{ecef, elevation, site, Space, SpaceCache, MIN_ELEVATION};
use super::{Command, Engine, Task, UnitId};
use crate::time::{Tick, TICK_S};
use bevy_ecs::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Time without a satellite link after which a drone returns (s), decision of P.
pub const RETURN_AFTER_S: f64 = 120.0;

/// A satellite communications jammer fitted to a unit: radius (m) of its effect on the terminals.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SatcomJammer { pub range: f64, pub on: bool }

/// Lot M30a (point 27.17): radiated power (W, isotropic) and frequency (Hz, X band of the
/// military satellite downlinks) of a satellite communications jammer as the electronic
/// intelligence satellites hear it. Hypotheses H (no published figure for the Tirada-2S).
pub const JAMMER_ERP: f64 = 1_000.0;
pub const JAMMER_FREQUENCY: f64 = 7.5e9;

/// A satellite communications jamming zone of the scenario: centre (rad) and radius (m).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SatcomZone { pub name: String, pub lat: f64, pub lon: f64, pub range: f64 }

/// A drone steered by satellite (lot P11.6.f): through a military satellite or Starlink, and
/// where it started (rad), to return to without a base.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SatDrone { pub military: bool, pub origin: (f64, f64) }

/// What a drone was doing when it turned back (restored when the link comes back).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Before { pub task: Task, pub mission: Option<u32> }

/// What happened to a satellite link (journal of the application).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SatEventKind { Lost, Returning, Regained, Abandoned }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SatEvent { pub tick: Tick, pub unit: UnitId, pub side: u8, pub kind: SatEventKind }

/// Saved state of the satellite communications jamming.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Resource)]
pub struct SatcomJam {
    pub jammers: BTreeMap<UnitId, Vec<SatcomJammer>>,
    pub zones: Vec<SatcomZone>,
    /// The scenario's Starlink option (lot P11.6.d): the Starlink terminals can be jammed.
    pub starlink: bool,
    pub drones: BTreeMap<UnitId, SatDrone>,
    /// Drones whose link is cut, since when.
    pub cut: BTreeMap<UnitId, Tick>,
    /// Drones returning for want of a link, with what they were doing.
    pub returning: BTreeMap<UnitId, Before>,
    /// Returning drones whose link is back, since when (resumed after 2 min of link).
    #[serde(default)]
    pub regained: BTreeMap<UnitId, Tick>,
    /// How many times each drone turned back; at the second, it gives up its mission.
    #[serde(default)]
    pub turned_back: BTreeMap<UnitId, u8>,
    /// Satellite link events, the last 200.
    pub events: Vec<SatEvent>,
    /// Sources taken at the last check (every 10 s), jammers in unit order then zones.
    pub active: Vec<SatSource>,
    /// Satellites neutralised at the last check (indices in `Space.sats`).
    pub jammed: BTreeSet<usize>,
}

impl SatcomJam {
    pub fn is_empty(&self) -> bool { self.jammers.is_empty() && self.zones.is_empty() && self.drones.is_empty() }
}

/// A jamming source active at the last check: a jammer switched on (unit, side) or a zone.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SatSource { pub unit: Option<UnitId>, pub side: Option<u8>, pub lat: f64, pub lon: f64, pub range: f64 }

/// Jamming intensity (0 to 1) on a satellite terminal at a point (rad).
pub fn terminal_jamming(st: &SatcomJam, lat: f64, lon: f64) -> f64 {
    st.active.iter().map(|s| jam_intensity(super::motion::distance(s.lat, s.lon, lat, lon), s.range)).fold(0.0, f64::max)
}

/// Whether a military satellite terminal of a side at a point (rad) reaches its side: covered
/// by a satellite of its side that no jammer neutralises (lot P11.6.b), and not cut by a jammer
/// near it. Always when space is off or the side has no communications satellite.
pub fn milsat_link(space: &Space, grid: &GnssGrid, st: &SatcomJam, side: u8, lat: f64, lon: f64) -> bool {
    if !space.enabled { return true; }
    if terminal_jamming(st, lat, lon) >= LOST_THRESHOLD { return false; }
    if grid.minute.is_none() || !space.sats.iter().any(|s| s.side == Some(side) && s.category == "milsatcom-satellite") { return true; }
    grid.comms_in_view(side, lat, lon).iter().any(|i| !st.jammed.contains(&(*i as usize)))
}

/// Whether a Starlink terminal at a point (rad) keeps its link: always, unless the Starlink
/// option is on and a jammer cuts it (covered everywhere, lot P11.6.d).
pub fn starlink_link(sj: &SatcomJam, lat: f64, lon: f64) -> bool {
    !(sj.starlink && terminal_jamming(sj, lat, lon) >= LOST_THRESHOLD)
}

impl Engine {
    /// Satellite communications jammers of a unit.
    pub fn fit_satcom_jammers(&mut self, unit: UnitId, v: Vec<SatcomJammer>) -> Result<(), String> {
        if !self.index.contains_key(&unit) { return Err(format!("unknown unit {}", unit.0)); }
        if v.is_empty() { return Ok(()); }
        self.world.resource_mut::<SatcomJam>().jammers.insert(unit, v);
        Ok(())
    }
    pub fn satcom_jammers(&self, unit: UnitId) -> Option<&Vec<SatcomJammer>> { self.world.resource::<SatcomJam>().jammers.get(&unit) }
    pub fn add_satcom_zone(&mut self, z: SatcomZone) { self.world.resource_mut::<SatcomJam>().zones.push(z); }
    pub fn set_starlink(&mut self, on: bool) { self.world.resource_mut::<SatcomJam>().starlink = on; }
    /// Registers a drone steered by satellite (lot P11.6.f), at its present position.
    pub fn set_sat_drone(&mut self, unit: UnitId, military: bool) {
        let Some(u) = self.unit(unit) else { return };
        self.world.resource_mut::<SatcomJam>().drones.insert(unit, SatDrone { military, origin: (u.lat, u.lon) });
    }
    pub fn satcom_jam(&self) -> &SatcomJam { self.world.resource::<SatcomJam>() }

    /// Whether a unit's satellite link is cut now (lot P11.6.e/f): a military terminal or a
    /// military-steered drone out of coverage or jammed; a Starlink terminal or drone jammed with
    /// the option on.
    pub fn sat_link_cut(&self, unit: UnitId) -> bool {
        let Some(u) = self.unit(unit) else { return false };
        let (space, grid, sj) = (self.world.resource::<Space>(), self.world.resource::<GnssGrid>(), self.world.resource::<SatcomJam>());
        let c = self.world.resource::<super::comms::Comms>();
        let fams: Vec<u32> = c.fits.get(&unit).map(|v| v.iter().filter_map(|f| c.models.get(f.model as usize).map(|m| m.family)).collect()).unwrap_or_default();
        use super::comms::{MILSATCOM_FAMILY, OPERATOR_MILSAT_FAMILY, OPERATOR_SAT_FAMILY};
        let mil = fams.iter().any(|f| *f == MILSATCOM_FAMILY || *f == OPERATOR_MILSAT_FAMILY);
        let star = fams.iter().any(|f| *f == 2 || *f == OPERATOR_SAT_FAMILY);
        (mil && !milsat_link(space, grid, sj, u.side, u.lat, u.lon)) || (star && !starlink_link(sj, u.lat, u.lon))
    }

    /// The satellite communications jamming sources as they are now: jammers switched on of living
    /// units, then the zones (also read by the display before the first check, defect D3).
    pub fn satcom_sources(&self) -> Vec<SatSource> {
        let st = self.world.resource::<SatcomJam>();
        let mut active = Vec::new();
        for (u, v) in &st.jammers {
            let Some(unit) = self.unit(*u).filter(|x| x.alive) else { continue };
            for j in v.iter().filter(|j| j.on) {
                active.push(SatSource { unit: Some(*u), side: Some(unit.side), lat: unit.lat, lon: unit.lon, range: j.range });
            }
        }
        for z in &st.zones { active.push(SatSource { unit: None, side: None, lat: z.lat, lon: z.lon, range: z.range }); }
        active
    }

    /// Takes the active sources and the neutralised satellites (every 10 s with the space checks),
    /// then follows the links of the drones steered by satellite.
    pub(crate) fn run_satcom(&mut self) {
        if !self.space_enabled() || self.world.resource::<SatcomJam>().is_empty() { return; }
        let active = self.satcom_sources();
        // One satellite per jammer: the military communications satellite of another side highest
        // in its sky (decision of P).
        let mut jammed = BTreeSet::new();
        {
            let (space, cache) = (self.world.resource::<Space>(), self.world.resource::<SpaceCache>());
            let t = self.now_unix();
            // Lot M30a (point 27.17): neutralising a satellite is a reversible space weapon, under
            // the rule "space weapons" of the jammer's side (the terminals near it stay jammed).
            for s in active.iter().filter(|s| s.unit.is_some() && s.side.is_some_and(|sd| self.space_roe(sd) >= super::counterspace::SpaceRoe::Reversible)) {
                let here = site(s.lat, s.lon);
                let mut best: Option<(f64, usize)> = None;
                for (i, sat) in space.sats.iter().enumerate() {
                    if sat.category != "milsatcom-satellite" || sat.side.is_none() || sat.side == s.side { continue; }
                    let Some(p) = cache.0.get(i).and_then(|rec| ecef(rec, t)) else { continue };
                    let el = elevation(here, s.lat, s.lon, Some(p));
                    if el >= MIN_ELEVATION && best.is_none_or(|(b, _)| el > b) { best = Some((el, i)); }
                }
                if let Some((_, i)) = best { jammed.insert(i); }
            }
        }
        { let mut sj = self.world.resource_mut::<SatcomJam>(); sj.active = active; sj.jammed = jammed; }
        self.run_sat_drones();
    }

    /// Links of the drones steered by satellite (lot P11.6.f).
    fn run_sat_drones(&mut self) {
        let t = self.tick();
        let drones: Vec<(UnitId, SatDrone)> = self.world.resource::<SatcomJam>().drones.iter().map(|(u, d)| (*u, *d)).collect();
        for (id, d) in drones {
            let Some(u) = self.unit(id).filter(|x| x.alive) else { continue };
            let cut = self.sat_link_cut(id);
            let (since, back) = { let sj = self.world.resource::<SatcomJam>(); (sj.cut.get(&id).copied(), sj.returning.get(&id).copied()) };
            if cut {
                self.world.resource_mut::<SatcomJam>().regained.remove(&id);
                match since {
                    None => { self.world.resource_mut::<SatcomJam>().cut.insert(id, t); self.sat_event(id, u.side, SatEventKind::Lost); }
                    Some(s) if back.is_none() && (t.0 - s.0) as f64 * TICK_S >= RETURN_AFTER_S => {
                        let mission = self.mission_of(id);
                        {
                            let mut sj = self.world.resource_mut::<SatcomJam>();
                            sj.returning.insert(id, Before { task: u.task, mission });
                            *sj.turned_back.entry(id).or_insert(0) += 1;
                        }
                        if mission.is_some() { self.exec(t, Command::LeaveMission { unit: id }); }
                        if u.home.is_some() { self.exec(t, Command::ReturnToBase { unit: id }); }
                        else { self.exec(t, Command::Goto { unit: id, lat: d.origin.0, lon: d.origin.1, speed: u.max_speed }); }
                        self.sat_event(id, u.side, SatEventKind::Returning);
                    }
                    _ => {}
                }
            } else if since.is_some() {
                let Some(b) = back else {
                    // Cut for less than 2 minutes: the drone carries on.
                    self.world.resource_mut::<SatcomJam>().cut.remove(&id);
                    self.sat_event(id, u.side, SatEventKind::Regained);
                    continue;
                };
                // Returning: it resumes only after 2 minutes of link back (hysteresis), and only
                // the first time; turned back twice, it gives up and goes on home.
                let r = *self.world.resource_mut::<SatcomJam>().regained.entry(id).or_insert(t);
                if ((t.0 - r.0) as f64 * TICK_S) < RETURN_AFTER_S { continue; }
                let times = {
                    let mut sj = self.world.resource_mut::<SatcomJam>();
                    sj.cut.remove(&id); sj.returning.remove(&id); sj.regained.remove(&id);
                    sj.turned_back.get(&id).copied().unwrap_or(0)
                };
                if times >= 2 { self.sat_event(id, u.side, SatEventKind::Abandoned); continue; }
                match b.mission {
                    Some(m) => { self.exec(t, Command::AssignMission { unit: id, mission: m }); }
                    None => { if let Some(&e) = self.index.get(&id) && let Some(mut x) = self.world.get_mut::<super::Unit>(e) { x.task = b.task; } }
                }
                self.sat_event(id, u.side, SatEventKind::Regained);
            }
        }
    }

    fn sat_event(&mut self, unit: UnitId, side: u8, kind: SatEventKind) {
        let tick = self.tick();
        let mut sj = self.world.resource_mut::<SatcomJam>();
        sj.events.push(SatEvent { tick, unit, side, kind });
        if sj.events.len() > 200 { let n = sj.events.len() - 200; sj.events.drain(..n); }
    }
}
