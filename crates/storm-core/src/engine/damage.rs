//! System-by-system damage (lot P5.8, decision 3), by compartment since lot M10.
//!
//! **Ships (lot M10, decisions of P of 26/11/2026).** A ship is cut into four slices along its
//! length — fore, centre, machinery, aft — each above and below the waterline (eight zones). The
//! machinery slice holds the propulsion and the power plant. Its systems stand in their slice:
//! launchers by the place of their mount (the arcs given by the published place, as for the guns),
//! the others by a rule per kind (bow sonar fore and low, towed array aft and low, first radar and
//! command centre and high, other radars fore and aft in turn) unless the scenario gives the place
//! of the sensor (lot M28, point 1b.1: `SensorPlaces`, published in the base or by the loader's
//! rule by kind of sensor; a sonar stays below the waterline). The staying power of the ship
//! (Beall's law, the hypothesis of version 1) is shared between the slices by their volume.
//! - A hit costs damage points to the ship and to its slice, and may destroy or put out of action
//!   the systems of its zone (and, less likely, of the zones around), the severity reckoned against
//!   the slice's share; it may start a fire above the waterline or a leak below it, and breach the
//!   watertight bulkheads of its slice. A slice that has lost all its share is wrecked: its systems
//!   are destroyed and it floods.
//! - A torpedo or a mine bursting under the keel with enough charge breaks the hull girder: the
//!   slice of the burst floods fast, the next ones through their breached bulkheads (point 26.79).
//! - Water fills a zone at its leak rate until the damage control shores it; it passes into the next
//!   slice's lower zone once a bulkhead between them is breached, and into the upper zone of a full
//!   lower one. Fires grow, spread and burn unless the damage control puts them out; without power
//!   (power plant out of action) the pumps and fire mains are lost and the damage control does
//!   half as well, and the radars and active sonars fall silent. The damage control also shores
//!   the breached bulkheads (point 26.79). Its effectiveness is that of the crew left
//!   (`Hull::integrity`) times the damage-control quality of the ship's navy or class
//!   (`DamageControl`, from the base, 1 by default; decision of P of 10/12/2026).
//! - The ship sinks by loss of buoyancy (the volume flooded, lower zones first, past `RESERVE`, less
//!   with a broken keel) or when it has lost `SINK_MARGIN` times its damage points; capsizing is not
//!   modelled (P). It is out of combat (`Hull::out_of_combat`) once it cannot move, or has lost its
//!   power, or half of its damage points, or burns in a zone at `FIRE_OUT_OF_COMBAT` or more.
//!
//! Simulation hypotheses (H), to be sourced: the slice volumes, the coefficients of systems, fires,
//! leaks, bulkheads, the keel and the buoyancy reserve; calibrated on the HMS Sheffield (one
//! Exocet: out of combat) and the Moskva (two Neptune: sunk), ±15 %. Point 3.8 (09/12/2026): slice
//! volumes, reserve, keel, damage control without power and burning checked against naval
//! architecture criteria and four further cases (Stark, Samuel B. Roberts, General Belgrano,
//! Eilat). Registry 26.79 (10/12/2026): recalibrated so that each of the six cases matches its
//! historical outcome (lost or saved) in at least 70 % of 100 draws (decision of P of 09/12/2026),
//! with the damage-control quality by navy and the flooding rules below.
//!
//! Vehicles and installations only lose damage points (destroyed when they are gone, slowed past
//! half; armour per face comes in P6).
//!
//! Lot P10.92, out of action: an installation (runway, shelter, fuel tank…) is put out
//! of action when it has lost a share of its damage points, a soft ground system (radar, launcher,
//! truck) when a burst harms it without destroying it. It stays a target but loses its function
//! (sensors off, launchers blocked; a runway closes its base, a fuel tank stops the refuelling) and
//! comes back after a fixed repair delay by type. It is destroyed only when all is lost.

use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use super::sense::{self, Fits, SensorKind, SensorModels, AIR, LAND, SUBSURFACE};
use super::weapons::{Arsenals, EngageLog, Event, WeaponKind};
use super::{Clock, Unit, UnitId};
use crate::math;
use crate::rng::{uniform, Stream};
use crate::time::Tick;

/// What a system is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SysKind { Sensor(u16), Launcher(u16), Propulsion, Command,
    /// Power plant (lot M10), in the machinery slice: without it, radars and active sonars stop and
    /// the damage control loses its pumps.
    Power }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum SysState {
    Ok,
    /// Out of action until repaired.
    Damaged { until: Tick },
    Destroyed,
}

/// Slices of a ship (lot M10): fore, centre, machinery, aft.
pub const SLICES: usize = 4;
pub const ZONES: usize = 2 * SLICES;
/// Share of the hull volume and of the staying power in each slice (H). Point 3.8 (09/12/2026),
/// kept: each slice is 20 to 30 % of the length, about the extent of damage a warship is built to
/// survive (15 % of the waterline length, 21 m at least in the United Kingdom, three compartments
/// in practice; E. Boulougouris, S. Winnie, A. Papanikolaou, « Advanced damage stability
/// assessment for surface combatants », Ocean Engineering, 2016, University of Strathclyde; US Navy
/// damage control training, « Flooding 15 % LBP » for ships over 300 ft): one slice holed and
/// flooded leaves the ship afloat, as the design criteria require.
pub const VOLUME: [f64; SLICES] = [0.20, 0.30, 0.30, 0.20];
/// Share of the hull's volume flooded (lower zones 80 %, upper 20 %) at which it sinks; with a
/// broken keel (H). Point 3.8 (09/12/2026), kept: a frigate built to the 15 % criterion fails its
/// reserve buoyancy criterion (margin line) in several cases at a damage of 24 % of its length
/// (Boulougouris et al., 2016), i.e. about 0.2 of the volume here (one slice and a half of lower
/// zones). Failing the criterion is not sinking (the margin line lies 3 in below the bulkhead
/// deck, the hull above it still floats), hence a reserve of 0.5, two slices and more flooded:
/// the Moskva (calibration) and the General Belgrano, torpedoed twice and sunk, reach it (test
/// `compartment_damage_checked_on_further_documented_cases`).
pub const RESERVE: f64 = 0.5;
/// Reserve with a broken keel (H). Registry 26.79 (10/12/2026): 0.3 → 0.4. At 0.3 the flooded
/// machinery slice alone (0.24 of the volume) used 80 % of it, and the USS Samuel B. Roberts, keel
/// broken and engine room flooded, saved after five hours of damage control (USNI News,
/// B. Peniston, 22/05/2015), was lost in every draw; 0.4 keeps a broken keel well below the
/// reserve of a sound hull (two slices flooded still sink her: General Belgrano).
pub const RESERVE_KEEL: f64 = 0.4;
/// Share of the staying power that a burst under the keel must reach to break the girder (H).
/// Point 3.8 (09/12/2026), kept: the 250 lb (113 kg) of TNT of the mine that broke the keel of
/// the USS Samuel B. Roberts (4 100 t; USNI News, B. Peniston, 22/05/2015) are about a third of
/// her staying power by Beall's law (335 kg): a quarter breaks it. Registry 26.79: the break floods
/// the slice of the burst at `KEEL_LEAK`, no longer the three slices around it at once; the next
/// ones fill through the breached bulkheads (`BULKHEAD_FLOW`), as the damage control lets them.
pub const KEEL_BREAK: f64 = 0.25;
/// Leak (share of the zone per minute) opened by a broken keel in the lower zone of the slice of
/// the burst (H, lot M10).
pub const KEEL_LEAK: f64 = 1.5;
/// Water passing a breached bulkhead, per second, per unit of difference of filling between the
/// two lower zones (H). Registry 26.79 (10/12/2026): 0.002 → 0.0005: at 0.002 the next slice was
/// a third full within five minutes and one holed slice flooded the ship within the hour (USS
/// Samuel B. Roberts, INS Eilat, both afloat after hours); 0.0005 gives the damage control the
/// half-hour or so it takes to shore and pump.
pub const BULKHEAD_FLOW: f64 = 0.0005;
/// Shoring of the breached bulkheads (H, registry 26.79): the flow through them is multiplied by
/// 1 − `SHORING` × the damage control's effectiveness (no less than 0). A crew at half strength or
/// better (or fewer, better trained: `DamageControl`) stops it; a ship wrecked or without power
/// keeps flooding (General Belgrano: the power failure kept the water from being pumped out).
/// The crew of the Samuel B. Roberts shored the bulkheads of the flooded engine room (USNI News,
/// B. Peniston, 22/05/2015).
pub const SHORING: f64 = 2.0;
/// Damage control without power: share of its effect (H). Point 3.8 (09/12/2026), kept: without
/// power the fire main and the electric pumps stop (General Belgrano: « the electrical power
/// failure » kept the water from being pumped out); the HMS Sheffield, her fire main breached,
/// fought her fire with portable pumps and buckets for almost four hours (Wikipedia, both
/// ships): about half the effect.
pub const NO_POWER_DC: f64 = 0.5;
/// Damage points a fire burns, per second, as a share of the staying power per unit of intensity (H).
/// Registry 26.79 (10/12/2026): 0.0005 → 0.00008. At 0.0005 a zone fully ablaze burnt 1.8 times
/// the staying power in an hour and ended a ship within twenty minutes, where the HMS Sheffield
/// burnt for days before she sank under tow (Wikipedia), the USS Stark fought her fire for almost a
/// day and was saved (M. Vlahos, « The Stark Report », Proceedings, May 1988) and the Moskva was
/// lost the next day. Now a zone ablaze burns 0.29 of it per hour: an uncontrolled fire spreading
/// through the ship ends her within hours, as before, but no longer within minutes.
pub const BURN: f64 = 0.00008;
/// Chance per second, per unit of intensity, that a zone burning at more than half its intensity
/// sets the next zone alight (H). Registry 26.79 (10/12/2026): 0.003 → 0.0005, one spread in about
/// half an hour for a zone fully ablaze instead of five minutes: steel decks and bulkheads hold a
/// fire for tens of minutes while the damage control sets the fire boundaries (the fire of the
/// Stark spread through the hull over hours, Proceedings, May 1988).
pub const FIRE_SPREAD: f64 = 0.0005;
/// Damage points, as a multiple of the staying power, at which a ship is lost (H). Registry 26.79
/// (10/12/2026): 1 → 1.5. Beall's staying power is the charge that puts a ship out of action
/// (`staying-power-beall-v1`), not the one that sinks her: the INS Eilat (2 570 t, 287 kg by
/// Beall) took two P-15 of 454 kg each and stayed afloat for about two hours until a third sank her
/// (Wikipedia). Ships sink by flooding first; a ship that has lost all her staying power is out of
/// combat (`Hull::out_of_combat` from half of it). Vehicles and installations keep 1.
pub const SINK_MARGIN: f64 = 1.5;
/// Damage points a hit costs a ship at most, as a multiple of the share of its slice (H). Registry
/// 26.79 (10/12/2026): a charge larger than what wrecks its slice vents into the air or the sea
/// (overkill) rather than wrecking the rest of the hull in proportion: the two P-15 of the Eilat
/// (454 kg each, 1.6 times her whole staying power) no longer end her at once.
pub const HIT_CAP: f64 = 1.0;
/// Leak (share per minute) of the lower zone of a slice wrecked by a burst above the waterline (H).
/// Registry 26.79 (10/12/2026): 1 → 0.02 (1 stays for a burst below it). A hit above the
/// waterline opens the hull above it: the slice takes water through its damaged plating and the
/// fire-fighting water, which the damage control can pump, not as a hull holed below the
/// waterline.
pub const WRECK_LEAK_ABOVE: f64 = 0.02;
/// Fire intensity in a zone from which the ship is out of combat (H, registry 26.79, 10/12/2026):
/// the HMS Sheffield, one Exocet, fire not under control, was out of combat within the hour
/// though her machinery aft was intact (Wikipedia).
pub const FIRE_OUT_OF_COMBAT: f64 = 0.5;

/// Damage-control quality of the ships (decision of P of 10/12/2026), by unit: multiplier of the
/// effectiveness of the damage control (fires fought, leaks shored, bulkheads shored), 1 for an
/// average navy. Given by the scenario loader from the base: the factor of the ship's class if a
/// source describes it, else of her navy (`storm_data::Base::damage_control`). A unit not listed
/// has 1. Save format 54.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DamageControl(pub BTreeMap<UnitId, f64>);

impl DamageControl {
    pub fn of(&self, u: UnitId) -> f64 { self.0.get(&u).copied().unwrap_or(1.0) }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct System {
    pub kind: SysKind,
    /// Zone: 2 × slice (0 fore, 1 centre, 2 machinery, 3 aft) + (0 above, 1 below the waterline).
    pub zone: u8,
    pub state: SysState,
    /// Emission state of a sensor before it was hit (restored on repair).
    pub was_on: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    /// Fire intensity (0 none, 1 fully ablaze); flooding (share of the zone filled); leak
    /// (filling rate, share per minute) until shored.
    pub fire: f64,
    pub flood: f64,
    pub leak: f64,
}

/// Damage state of a unit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hull {
    pub dp_max: f64,
    pub dp_lost: f64,
    pub zones: [Zone; ZONES],
    pub systems: Vec<System>,
    /// Maximum speed before any damage (m/s); `None` until first hit.
    pub base_speed: Option<f64>,
    /// Damage points lost in each slice; watertight bulkheads breached (between slices i and i+1);
    /// hull girder broken (lot M10).
    pub slice_lost: [f64; SLICES],
    pub bulkheads: [bool; SLICES - 1],
    pub keel: bool,
}

impl Hull {
    pub fn new(dp_max: f64) -> Hull {
        Hull { dp_max: dp_max.max(1.0), dp_lost: 0.0, zones: [Zone::default(); ZONES], systems: Vec::new(), base_speed: None,
               slice_lost: [0.0; SLICES], bulkheads: [false; SLICES - 1], keel: false }
    }
    /// Crew and structure left for damage control (1 intact, 0 wrecked).
    pub fn integrity(&self) -> f64 { (1.0 - self.dp_lost / self.dp_max).clamp(0.0, 1.0) }
    /// Share of the hull's volume flooded (lower zones weigh 80 %, upper 20 %).
    pub fn flooding(&self) -> f64 {
        (0..SLICES).map(|s| VOLUME[s] * (0.8 * self.zones[2 * s + 1].flood + 0.2 * self.zones[2 * s].flood)).sum::<f64>().min(1.0)
    }
    /// Share of the buoyancy reserve used (1: she sinks).
    pub fn buoyancy_used(&self) -> f64 { self.flooding() / if self.keel { RESERVE_KEEL } else { RESERVE } }
    pub fn burning(&self) -> bool { self.zones.iter().any(|z| z.fire > 0.0) }
    pub fn state_of(&self, k: SysKind) -> Option<SysState> { self.systems.iter().find(|s| s.kind == k).map(|s| s.state) }
    /// Whether the power plant works (a hull without one, or not laid out yet, has power).
    pub fn powered(&self) -> bool { self.state_of(SysKind::Power).is_none_or(|s| s == SysState::Ok) }
    /// Damage points a slice can take before it is wrecked.
    pub fn slice_share(&self, s: usize) -> f64 { VOLUME[s % SLICES] * self.dp_max }
    /// State of each zone for the display: 0 intact, 1 hit (damage, fire, water, a system out),
    /// 2 wrecked (its slice wrecked, or flooded).
    pub fn zone_states(&self) -> [u8; ZONES] {
        let mut out = [0u8; ZONES];
        for (z, o) in out.iter_mut().enumerate() {
            let s = z / 2;
            let zone = &self.zones[z];
            let wrecked = self.slice_lost[s] >= self.slice_share(s) || zone.flood >= 0.95;
            let hit = self.slice_lost[s] > 0.0 && (z % 2 == 0 || zone.flood > 0.02 || zone.leak > 0.0)
                || zone.fire > 0.0 || zone.flood > 0.02 || self.systems.iter().any(|x| x.zone as usize == z && x.state != SysState::Ok);
            *o = if wrecked { 2 } else if hit { 1 } else { 0 };
        }
        out
    }
    /// Out of combat (lot M10): cannot move, or no power (radars, weapons, pumps), or half its
    /// damage points lost, or sinking, or a zone burning at `FIRE_OUT_OF_COMBAT` (registry 26.79).
    pub fn out_of_combat(&self) -> bool {
        self.state_of(SysKind::Propulsion) == Some(SysState::Destroyed) || !self.powered()
            || self.dp_lost >= 0.5 * self.dp_max || self.buoyancy_used() >= 0.8
            || self.zones.iter().any(|z| z.fire >= FIRE_OUT_OF_COMBAT)
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hulls(pub BTreeMap<UnitId, Hull>);

/// Damage state of a unit in saves of format 22 and before (six zones), converted on loading.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct HullV22 { pub dp_max: f64, pub dp_lost: f64, pub zones: [Zone; 6], pub systems: Vec<System>, pub base_speed: Option<f64> }

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct HullsV22(pub BTreeMap<UnitId, HullV22>);

impl From<HullsV22> for Hulls {
    /// Old zones (fore, middle, aft × above, below) into the new slices: fore, centre, aft; the
    /// machinery slice takes the old aft lower zone's propulsion.
    fn from(o: HullsV22) -> Hulls {
        let map_zone = |z: u8| { let (st, lv) = (z / 2, z % 2); 2 * [0u8, 1, 3][st.min(2) as usize] + lv };
        Hulls(o.0.into_iter().map(|(id, h)| {
            let mut n = Hull::new(h.dp_max);
            n.dp_lost = h.dp_lost;
            n.base_speed = h.base_speed;
            for (z, zone) in h.zones.iter().enumerate() { n.zones[map_zone(z as u8) as usize] = *zone; }
            n.systems = h.systems.iter().map(|s| System { zone: if s.kind == SysKind::Propulsion { 5 } else { map_zone(s.zone) }, ..*s }).collect();
            let share = h.dp_lost / h.dp_max.max(1.0);
            for (k, v) in n.slice_lost.iter_mut().enumerate() { *v = share * VOLUME[k] * h.dp_max; }
            (id, n)
        }).collect())
    }
}

/// Default damage points when the base gives none.
pub fn default_dp(domain: u8) -> f64 { match domain { LAND => 30.0, SUBSURFACE => 400.0, _ => 500.0 } }

/// Time to repair a damaged system (s).
const REPAIR: f64 = 600.0;

/// Slice (0 fore, 1 centre, 3 aft) of a launcher from its arcs: the half it covers most (bits are
/// 22.5° sectors clockwise from the bow); all round: centre.
fn station_of_arcs(arcs: u16) -> u8 {
    if arcs == u16::MAX || arcs == 0 { return 1; }
    let fwd = (arcs & 0xF00F).count_ones();
    let aft = (arcs & 0x0FF0).count_ones();
    if fwd > aft { 0 } else if aft > fwd { 3 } else { 1 }
}

/// Places of the sensors of the ships (lot M28, point 1b.1), by unit: (index of the sensor in the
/// unit's fits, slice 0 fore, 1 centre, 2 machinery, 3 aft), published in the base or by the rule
/// of the scenario loader. A sensor not listed is placed by the rule of `layout`. Set when the
/// scenario is built (save format 47).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SensorPlaces(pub BTreeMap<UnitId, Vec<(u16, u8)>>);

fn is_sonar(k: SensorKind) -> bool { matches!(k, SensorKind::SonarActive | SensorKind::SonarPassive | SensorKind::MineHunting | SensorKind::SideScan) }

/// Lay out the systems of a ship before its first hit, with the published places of its sensors
/// (lot M28); `hit` lays out by the rule alone when this was not done.
pub(crate) fn lay_out(hull: &mut Hull, id: UnitId, fits: &Fits, smodels: &SensorModels, arsenals: &Arsenals, places: &SensorPlaces) {
    if !hull.systems.is_empty() { return; }
    let Some(p) = places.0.get(&id) else { return };
    hull.systems = layout(id, fits, smodels, arsenals, p);
}

/// Place the systems of a ship in its zones (first hit), lot M10; `places`: published places of
/// some of its sensors (lot M28).
fn layout(id: UnitId, fits: &Fits, smodels: &SensorModels, arsenals: &Arsenals, places: &[(u16, u8)]) -> Vec<System> {
    let mut v = Vec::new();
    if let Some(list) = fits.0.get(&id) {
        let mut radars = 0u8;
        for (i, f) in list.iter().enumerate() {
            let m = smodels.0.get(f.model as usize);
            // A published place: the slice of its mast or dome, below the waterline for a sonar.
            if let Some(&(_, slice)) = places.iter().find(|(k, _)| usize::from(*k) == i) {
                let low = u8::from(m.is_some_and(|m| is_sonar(m.kind)));
                if m.is_some_and(|m| m.kind == SensorKind::Radar) { radars += 1; }
                v.push(System { kind: SysKind::Sensor(i as u16), zone: 2 * slice.min(SLICES as u8 - 1) + low, state: SysState::Ok, was_on: f.on });
                continue;
            }
            let zone = match m.map(|m| (m.kind, m.sonar.is_some_and(|s| s.depth > 0.0))) {
                // Towed or variable-depth array: aft and low; hull or bow sonar: fore and low.
                Some((SensorKind::SonarActive | SensorKind::SonarPassive | SensorKind::MineHunting | SensorKind::SideScan, true)) => 7,
                Some((SensorKind::SonarActive | SensorKind::SonarPassive | SensorKind::MineHunting | SensorKind::SideScan, false)) => 1,
                // First radar on the main mast amidships, the others fore and aft in turn.
                Some((SensorKind::Radar, _)) => { let z = [2u8, 0, 6][(radars % 3) as usize]; radars += 1; z }
                _ => 2,
            };
            v.push(System { kind: SysKind::Sensor(i as u16), zone, state: SysState::Ok, was_on: f.on });
        }
    }
    if let Some(a) = arsenals.0.get(&id) {
        for (j, l) in a.launchers.iter().enumerate() { v.push(System { kind: SysKind::Launcher(j as u16), zone: 2 * station_of_arcs(l.arcs), state: SysState::Ok, was_on: false }); }
    }
    v.push(System { kind: SysKind::Propulsion, zone: 5, state: SysState::Ok, was_on: false });
    v.push(System { kind: SysKind::Power, zone: 5, state: SysState::Ok, was_on: false });
    v.push(System { kind: SysKind::Command, zone: 2, state: SysState::Ok, was_on: false });
    v
}

/// Weight of a hit in zone `b` on the systems of zone `a`: 1 in the zone, 0.4 next to it (same
/// slice other level, same level next slice), 0.2 on the diagonal.
fn weight(a: u8, b: u8) -> f64 {
    let (sa, la, sb, lb) = (a / 2, a % 2, b / 2, b % 2);
    if a == b { 1.0 } else if (sa == sb && la != lb) || (la == lb && sa.abs_diff(sb) == 1) { 0.4 } else if sa.abs_diff(sb) == 1 { 0.2 } else { 0.0 }
}

fn adjacent(a: u8, b: u8) -> bool { weight(a, b) == 0.4 }

/// Zones a system spans: the power plant feeds the ship through mains running along the centre and
/// machinery slices (HMS Sheffield lost power and fire main to one hit amidships), the others
/// stand in their zone.
fn spans(s: &System) -> &'static [u8] {
    const ZS: [[u8; 1]; ZONES] = [[0], [1], [2], [3], [4], [5], [6], [7]];
    if s.kind == SysKind::Power { &[2, 3, 4, 5] } else { &ZS[(s.zone as usize).min(ZONES - 1)] }
}

/// A hit on a ship, submarine, vehicle or installation (called by the weapon effects).
#[allow(clippy::too_many_arguments)]
pub(crate) fn hit(u: &mut Unit, hull: &mut Hull, t: Tick, seed: u64, damage: f64, rel: f64, below: bool, kind: WeaponKind,
                  fits: &mut Fits, smodels: &SensorModels, arsenals: &mut Arsenals, log: &mut EngageLog, salt: u64) {
    let dom = sense::domain_of(u);
    if hull.base_speed.is_none() { hull.base_speed = Some(u.max_speed); }
    if dom & LAND != 0 || dom == AIR { hull.dp_lost += damage; return; }
    if hull.systems.is_empty() { hull.systems = layout(u.id, fits, smodels, arsenals, &[]); }
    let d = |k: u64| uniform(seed, Stream::Damage, (u64::from(u.id.0) << 24) ^ t.0, salt, k);
    let a = rel.abs();
    let slice: u8 = if a < 35.0 * math::DEG { 0 } else if a > 145.0 * math::DEG { 3 }
        else { let x = d(0); if x < 0.15 { 0 } else if x < 0.5 { 1 } else if x < 0.85 { 2 } else { 3 } };
    let level = if below || dom == SUBSURFACE || (kind == WeaponKind::Missile && d(1) < 0.3) { 1 } else { 0 };
    let zone = 2 * slice + level;
    let s = slice as usize;
    // Registry 26.79: a hit costs the ship at most `HIT_CAP` times the share of its slice.
    let cost = damage.min(HIT_CAP * hull.slice_share(s));
    hull.dp_lost += cost;
    hull.slice_lost[s] += cost;
    // Severity against the slice's share of the staying power.
    let sev = damage / hull.slice_share(s).max(1.0);
    for (i, sy) in hull.systems.iter_mut().enumerate() {
        let w = spans(sy).iter().map(|&z| weight(z, zone)).fold(0.0, f64::max);
        if w == 0.0 || sy.state == SysState::Destroyed { continue; }
        let x = d(10 + i as u64);
        let (pd, pk) = ((2.5 * sev * w).min(1.0), (1.0 * sev * w).min(1.0));
        let new = if x < pk { SysState::Destroyed } else if x < pd { SysState::Damaged { until: Tick(t.0 + (REPAIR * 100.0) as u64) } } else { continue };
        sy.state = new;
        log.push(Event::SystemHit { t, unit: u.id, system: sy.kind, destroyed: new == SysState::Destroyed });
    }
    let z = &mut hull.zones[zone as usize];
    if level == 0 {
        if d(2) < (0.2 + 1.2 * sev).min(0.95) { z.fire = z.fire.max((0.2 + sev).min(1.0)); }
    } else {
        z.leak += sev * if below { 0.6 } else { 0.15 };
    }
    // Watertight bulkheads of the slice (lot M10).
    if sev > 0.3 {
        if s > 0 && d(3) < sev { hull.bulkheads[s - 1] = true; }
        if s + 1 < SLICES && d(4) < sev { hull.bulkheads[s] = true; }
    }
    // Hull girder broken by a burst under the keel.
    if below && matches!(kind, WeaponKind::Torpedo | WeaponKind::Mine) && damage >= KEEL_BREAK * hull.dp_max && !hull.keel {
        hull.keel = true;
        hull.zones[2 * s + 1].leak += KEEL_LEAK;
        if s > 0 { hull.bulkheads[s - 1] = true; }
        if s + 1 < SLICES { hull.bulkheads[s] = true; }
    }
    // A slice that has lost all its share is wrecked.
    if hull.slice_lost[s] >= hull.slice_share(s) {
        for sy in hull.systems.iter_mut().filter(|x| x.zone as usize / 2 == s && x.state != SysState::Destroyed) {
            sy.state = SysState::Destroyed;
            log.push(Event::SystemHit { t, unit: u.id, system: sy.kind, destroyed: true });
        }
        let leak = if level == 0 { WRECK_LEAK_ABOVE } else { 1.0 };
        hull.zones[2 * s + 1].leak = hull.zones[2 * s + 1].leak.max(leak);
    }
    effects(u, hull, fits, smodels, arsenals, t);
}

/// Bring the unit in line with its damage: sensors and launchers out of action, speed; without
/// power, the radars and active sonars stop (lot M10).
fn effects(u: &mut Unit, hull: &Hull, fits: &mut Fits, smodels: &SensorModels, arsenals: &mut Arsenals, t: Tick) {
    let powered = hull.powered();
    for s in &hull.systems {
        match (s.kind, s.state) {
            (SysKind::Sensor(i), SysState::Ok) => if let Some(f) = fits.0.get_mut(&u.id).and_then(|v| v.get_mut(i as usize)) {
                let emits = smodels.0.get(f.model as usize).is_some_and(|m| m.kind.emits());
                if s.was_on && (powered || !emits) { f.on = true; } else if !powered && emits { f.on = false; }
            },
            (SysKind::Sensor(i), _) => if let Some(f) = fits.0.get_mut(&u.id).and_then(|v| v.get_mut(i as usize)) { f.on = false; },
            (SysKind::Launcher(j), SysState::Destroyed) => if let Some(l) = arsenals.0.get_mut(&u.id).and_then(|a| a.launchers.get_mut(j as usize)) {
                l.ready = 0; l.reserve = 0; l.capacity = 0; l.loading = None; l.salvo = None;
            },
            (SysKind::Launcher(j), SysState::Damaged { until }) => if let Some(l) = arsenals.0.get_mut(&u.id).and_then(|a| a.launchers.get_mut(j as usize))
                && l.next < until { l.next = until; },
            (SysKind::Command, SysState::Destroyed) => if let Some(a) = arsenals.0.get_mut(&u.id) { a.channels = 0; },
            _ => {}
        }
    }
    let base = hull.base_speed.unwrap_or(u.max_speed);
    let prop = match hull.state_of(SysKind::Propulsion) { Some(SysState::Destroyed) => 0.0, Some(SysState::Damaged { .. }) => 0.5, _ => 1.0 };
    let land_factor = if hull.systems.is_empty() && hull.dp_lost >= 0.5 * hull.dp_max { 0.5 } else { 1.0 };
    u.max_speed = base * prop * land_factor * (1.0 - hull.buoyancy_used()).max(0.0);
    if u.spd > u.max_speed { u.spd = u.max_speed; }
    if u.cmd_spd > u.max_speed { u.cmd_spd = u.max_speed; }
    let _ = t;
}

/// TA-05: record radar loss in the same system state as ordinary ship damage.
pub(crate) fn disable_radars(id: UnitId, hull: &mut Hull, t: Tick, fits: &mut Fits, models: &SensorModels, log: &mut EngageLog) {
    let Some(list) = fits.0.get_mut(&id) else { return };
    for sy in &mut hull.systems {
        let SysKind::Sensor(i) = sy.kind else { continue };
        let Some(f) = list.get_mut(usize::from(i)) else { continue };
        if sy.state == SysState::Destroyed || !models.0.get(f.model as usize).is_some_and(|s| s.kind == SensorKind::Radar) { continue; }
        sy.state = SysState::Destroyed;
        f.on = false;
        log.push(Event::SystemHit { t, unit: id, system: sy.kind, destroyed: true });
    }
}

/// Destroyed or sunk (lot M10: loss of buoyancy). A ship (systems laid out) is lost past
/// `SINK_MARGIN` times its damage points (registry 26.79), a vehicle or an installation when they
/// are all gone.
pub fn lost(h: &Hull) -> bool {
    let margin = if h.systems.is_empty() { 1.0 } else { SINK_MARGIN };
    h.dp_lost >= margin * h.dp_max || h.buoyancy_used() >= 1.0
}

/// Fires, flooding, damage control and repairs, once a second (lot P5.8, compartments lot M10).
#[allow(clippy::too_many_arguments)]
pub(crate) fn evolve(mut q: Query<&mut Unit>, clock: Res<Clock>, mut hulls: ResMut<Hulls>, mut fits: ResMut<Fits>, smodels: Res<SensorModels>, mut arsenals: ResMut<Arsenals>, mut log: ResMut<EngageLog>,
                     dcq: Res<DamageControl>) {
    if hulls.0.is_empty() { return; }
    let t = clock.tick;
    let mut units: Vec<Mut<Unit>> = q.iter_mut().filter(|u| hulls.0.contains_key(&u.id)).collect();
    units.sort_by_key(|u| u.id);
    for u in units.iter_mut() {
        if !u.alive { continue; }
        let h = hulls.0.get_mut(&u.id).expect("filtered");
        let dc = dcq.of(u.id);
        evolve_one(u, h, dc, clock.seed, t, &mut fits, &smodels, &mut arsenals, &mut log);
    }
}

/// One second of a damaged unit: fires, water, damage control (quality `dc`, 1 for an average
/// navy), repairs; true when it is lost.
#[allow(clippy::too_many_arguments)]
pub(crate) fn evolve_one(u: &mut Unit, h: &mut Hull, dc: f64, seed: u64, t: Tick, fits: &mut Fits, smodels: &SensorModels, arsenals: &mut Arsenals, log: &mut EngageLog) -> bool {
    if h.systems.is_empty() && !h.burning() && h.zones.iter().all(|z| z.leak <= 0.0) {
        if lost(h) { u.alive = false; u.spd = 0.0; log.push(Event::Sunk { t, unit: u.id }); return true; }
        return false;
    }
    let crew = dc * h.integrity() * if h.powered() { 1.0 } else { NO_POWER_DC };
    let fires = h.zones.iter().filter(|z| z.fire > 0.0).count().max(1) as f64;
    let d = |k: u64| uniform(seed, Stream::Damage, (u64::from(u.id.0) << 24) ^ t.0, 0xF1, k);
    let mut ignite = [false; ZONES];
    for (i, z) in h.zones.iter_mut().enumerate() {
        if z.fire > 0.0 {
            // Growth 0.2 %/s of itself, damage control 0.6 %/s shared between the fires.
            z.fire = (z.fire * 1.002 + 0.0005 - 0.006 * crew / fires).min(1.0);
            if z.fire <= 0.0 { z.fire = 0.0; }
            if z.fire > 0.5 && d(i as u64) < FIRE_SPREAD * z.fire { ignite[i] = true; }
        }
        if z.leak > 0.0 {
            z.flood = (z.flood + z.leak / 60.0).min(1.0);
            z.leak = (z.leak - 0.0005 * crew).max(0.0);
        }
    }
    // Progressive flooding (lot M10): through a breached bulkhead into the next lower zone, slowed
    // by the shoring of the damage control (registry 26.79), and from a full lower zone into the
    // upper one.
    let shored = (1.0 - SHORING * crew).max(0.0);
    for b in 0..SLICES - 1 {
        if !h.bulkheads[b] { continue; }
        let (i, j) = (2 * b + 1, 2 * b + 3);
        let flow = BULKHEAD_FLOW * shored * (h.zones[i].flood - h.zones[j].flood);
        if flow.abs() > 1e-6 && h.zones[i].flood.max(h.zones[j].flood) > 0.3 {
            h.zones[i].flood = (h.zones[i].flood - flow).clamp(0.0, 1.0);
            h.zones[j].flood = (h.zones[j].flood + flow).clamp(0.0, 1.0);
        }
    }
    let deep = h.keel || h.flooding() > 0.25;
    for s in 0..SLICES {
        if h.zones[2 * s + 1].flood >= 0.95 && deep { h.zones[2 * s].flood = (h.zones[2 * s].flood + 0.0005).min(1.0); }
    }
    let burn: f64 = h.zones.iter().map(|z| z.fire).sum();
    h.dp_lost += burn * h.dp_max * BURN;
    for i in 0..ZONES as u8 {
        if !ignite[i as usize] { continue; }
        for j in 0..ZONES as u8 { if adjacent(i, j) && h.zones[j as usize].fire == 0.0 && j % 2 == 0 { h.zones[j as usize].fire = 0.2; break; } }
    }
    // Systems in a burning zone may fail, those of a flooded zone drown; damaged ones come back
    // after their repair time.
    let zones = h.zones;
    let can_repair = h.integrity() > 0.3;
    for (k, s) in h.systems.iter_mut().enumerate() {
        let f = spans(s).iter().map(|&z| zones[z as usize].fire).fold(0.0, f64::max);
        if s.state == SysState::Ok && f > 0.0 && d(100 + k as u64) < 0.001 * f {
            s.state = SysState::Damaged { until: Tick(t.0 + (REPAIR * 100.0) as u64) };
            log.push(Event::SystemHit { t, unit: u.id, system: s.kind, destroyed: false });
        }
        if s.state != SysState::Destroyed && zones[s.zone as usize].flood >= 0.95 {
            s.state = SysState::Destroyed;
            log.push(Event::SystemHit { t, unit: u.id, system: s.kind, destroyed: true });
        }
        if let SysState::Damaged { until } = s.state && t >= until && can_repair && f == 0.0 { s.state = SysState::Ok; }
    }
    let hull = h.clone();
    effects(u, &hull, fits, smodels, arsenals, t);
    if lost(&hull) { u.alive = false; u.spd = 0.0; log.push(Event::Sunk { t, unit: u.id }); return true; }
    false
}

/// What an installation or a soft ground system is for (lot P10.92).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Function { Runway, AircraftShelter, Hangar, FuelTank, Depot, Industrial, Barracks, Command, GroundSystem,
    /// Flight deck of a ship (lot 123 ter): a runway that moves; set by `decks`, never a rule.
    Deck }

/// Out-of-action rule of a unit (lot P10.92): share of its damage points that puts it out of action,
/// repair delay (s), radius of its footprint (m, the circle of the same area), struck anywhere on it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rule { pub function: Function, pub threshold: f64, pub repair: f64, pub radius: f64 }

/// A unit out of action: until when, which of its sensors were on, its top speed before (m/s).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outage { pub until: Tick, pub was_on: Vec<bool>, pub speed: f64 }

/// Rules and outages (lot P10.92).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Structures { pub rules: BTreeMap<UnitId, Rule>, pub out: BTreeMap<UnitId, Outage> }

/// Distance (m) from an aircraft's home base within which a runway or fuel tank of its side
/// serves that base.
pub const BASE_RADIUS: f64 = 3000.0;

/// State of a base for its aircraft (lot P10.92): runways and fuel tanks of each side, and
/// whether each is in action. Rebuilt every second; empty when there is none.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Closures(pub Vec<(u8, f64, f64, Function, bool)>, pub Vec<(f64, f64)>);

impl Closures {
    /// (can take off and land, can refuel) at the base `home` of side `side`: a function is lost when
    /// the base has some of it within `BASE_RADIUS` and none in action.
    pub fn at(&self, side: u8, home: (f64, f64)) -> (bool, bool) {
        if self.0.is_empty() { return (true, true); }
        // A flight deck counts as a runway (lot 123 ter).
        let is = |c: Function, f: Function| c == f || (f == Function::Runway && c == Function::Deck);
        let near = |f: Function| self.0.iter().filter(move |c| c.0 == side && is(c.3, f) && super::motion::distance(c.1, c.2, home.0, home.1) <= BASE_RADIUS);
        let open = |f: Function| { let mut it = near(f).peekable(); it.peek().is_none() || near(f).any(|c| c.4) };
        (open(Function::Runway), open(Function::FuelTank))
    }
    /// Registry 26.42: whether the base `home` keeps a fuel stock (its aircraft are refuelled from
    /// it during the turnaround, not topped up at take-off).
    pub fn stocked(&self, home: (f64, f64)) -> bool { self.1.iter().any(|p| super::motion::distance(p.0, p.1, home.0, home.1) <= BASE_RADIUS) }
    /// Nearest runway of the side in action, other than within `BASE_RADIUS` of `home` (diversion).
    pub fn divert(&self, side: u8, home: (f64, f64), from: (f64, f64)) -> Option<(f64, f64)> {
        self.0.iter().filter(|c| c.0 == side && c.3 == Function::Runway && c.4 && super::motion::distance(c.1, c.2, home.0, home.1) > BASE_RADIUS)
            .map(|c| (super::motion::distance(c.1, c.2, from.0, from.1), c.1, c.2))
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.total_cmp(&b.2))).map(|(_, la, lo)| (la, lo))
    }
}

/// Put a unit out of action until `t + repair` (nothing if it already is): sensors off, launchers
/// blocked.
#[allow(clippy::too_many_arguments)]
pub(crate) fn put_out(u: &Unit, speed: f64, rule: &Rule, t: Tick, st: &mut Structures, fits: &mut Fits, arsenals: &mut Arsenals, log: &mut EngageLog) {
    if st.out.contains_key(&u.id) || !u.alive { return; }
    let until = Tick(t.0 + (rule.repair * 100.0) as u64);
    let was_on = fits.0.get_mut(&u.id).map(|v| v.iter_mut().map(|f| { let on = f.on; f.on = false; on }).collect()).unwrap_or_default();
    if let Some(a) = arsenals.0.get_mut(&u.id) { for l in a.launchers.iter_mut() { if l.next < until { l.next = until; } l.salvo = None; } }
    st.out.insert(u.id, Outage { until, was_on, speed });
    log.push(Event::OutOfAction { t, unit: u.id, until });
}

/// After a hit on a unit with a rule: out of action once its damage passes the threshold.
pub(crate) fn check_out(u: &Unit, hull: &Hull, t: Tick, st: &mut Structures, fits: &mut Fits, arsenals: &mut Arsenals, log: &mut EngageLog) {
    if let Some(rule) = st.rules.get(&u.id).copied() && hull.dp_lost >= rule.threshold * hull.dp_max && !lost(hull) {
        put_out(u, u.max_speed, &rule, t, st, fits, arsenals, log);
    }
}

/// Damage points delivered to an installation by a burst `miss` metres from its centre: all of
/// them on its footprint, falling off to nothing one lethal radius beyond.
pub fn structure_damage(damage: f64, miss: f64, radius: f64, explosive: f64) -> f64 {
    if miss <= radius { return damage; }
    let lethal = super::weapons::lethal_radius(explosive).max(1.0);
    damage * (1.0 - (miss - radius) / lethal).max(0.0)
}

/// Repairs and base closures, once a second (lot P10.92). A repaired installation keeps half of
/// the damage that put it out of action (the craters are filled, the wreckage stays).
#[allow(clippy::too_many_arguments)]
/// The air-base resources `repairs` reads (registry 27.4: weapon models and flight decks too).
type BaseRes<'w> = (ResMut<'w, Airbases>, ResMut<'w, Arsenals>, ResMut<'w, super::weapons::Harms>, Res<'w, super::AirModels>, Res<'w, super::weapons::WeaponModels>, Res<'w, super::decks::Decks>);

#[allow(clippy::too_many_arguments)]
pub(crate) fn repairs(mut q: Query<&mut Unit>, clock: Res<Clock>, mut st: ResMut<Structures>, mut hulls: ResMut<Hulls>, mut fits: ResMut<Fits>,
                      mut vehicles: ResMut<super::combat::Vehicles>, mut closures: ResMut<Closures>, mut log: ResMut<EngageLog>,
                      (mut ab, mut arsenals, mut harms, air, models, decks): BaseRes) {
    // Registry 27.4: an aircraft on the ground not yet rearmed for this turnaround rearms even at a
    // base without a declared stock (one is opened for it).
    let to_rearm = || q.iter().any(|u| u.alive && matches!(u.motion, super::Motion::Air(_)) && u.home.is_some()
        && matches!(u.task, super::Task::Grounded { until } if ab.rearmed.get(&u.id) != Some(&until)));
    if st.rules.is_empty() && ab.is_empty() && !to_rearm() { return; }
    if !ab.is_empty() || st.rules.values().any(|r| matches!(r.function, Function::AircraftShelter | Function::Hangar | Function::Depot)) || to_rearm() {
        let mut units: Vec<Mut<Unit>> = q.iter_mut().collect();
        units.sort_by_key(|u| u.id);
        airbases(&mut units, clock.tick, clock.seed, &st, &mut ab, &mut arsenals, &mut harms, &mut log, &models, &decks);
        refuel(&mut units, &st, &mut ab, &air, &arsenals, &models);
    }
    let t = clock.tick;
    let due: Vec<UnitId> = st.out.iter().filter(|(_, o)| t >= o.until).map(|(id, _)| *id).collect();
    for id in due {
        let Some(o) = st.out.remove(&id) else { continue };
        let Some(mut u) = q.iter_mut().find(|u| u.id == id && u.alive) else { continue };
        if let Some(v) = fits.0.get_mut(&id) { for (f, on) in v.iter_mut().zip(o.was_on.iter()) { f.on = *on; } }
        // A soft ground system moves and fires again.
        if let Some(v) = vehicles.0.get_mut(&id) { v.damage.immobilised = false; v.damage.weapons_out = false; u.max_speed = o.speed; }
        if let (Some(r), Some(h)) = (st.rules.get(&id), hulls.0.get_mut(&id)) { h.dp_lost = h.dp_lost.min(0.5 * r.threshold * h.dp_max); }
        log.push(Event::BackInAction { t, unit: id });
    }
    *closures = closures_of(q.iter(), &st);
    closures.1 = stocked_bases(&ab);
}

/// Places of the base stocks holding fuel (registry 26.42), as `Closures::stocked` reads them.
pub(crate) fn stocked_bases(ab: &Airbases) -> Vec<(f64, f64)> {
    ab.stocks.iter().filter(|s| s.items.contains_key(&FUEL_ITEM)).map(|s| (s.lat, s.lon)).collect()
}

/// Runways and fuel tanks of each side and whether each is in action, in unit order.
pub(crate) fn closures_of<'a>(units: impl Iterator<Item = &'a Unit>, st: &Structures) -> Closures {
    let mut v: Vec<&Unit> = units.filter(|u| st.rules.get(&u.id).is_some_and(|r| matches!(r.function, Function::Runway | Function::FuelTank))).collect();
    v.sort_by_key(|u| u.id);
    Closures(v.into_iter().map(|u| (u.side, u.lat, u.lon, st.rules[&u.id].function, u.alive && !st.out.contains_key(&u.id))).collect(), Vec::new())
}

/// Overall state of a unit (lot P10.92).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status { Operational, Damaged, OutOfAction { until: Option<Tick> }, Destroyed }

// ---- Air bases (lot P10.95, decisions of P, 23/11/2026) ------------------------------------------
// - Aircraft on the ground: each takes a hardened shelter of its base, then a hangar place; the
//   others stand on the open parking. A shelter or hangar destroyed destroys the aircraft inside;
//   out of action, the aircraft is damaged and kept on the ground until the repair. An aircraft on
//   the parking is exposed to every burst near it (blast and fragments against a soft target).
// - Munition stocks by base, given by the scenario: an aircraft on the ground rearms from the
//   stock of its base (what it fired, launcher by launcher), once per turnaround, as long as one
//   ammunition depot of the base is in action (any base without a depot rearms freely from its
//   stock). A depot destroyed takes its share of the stock with it.

/// Aircraft a hangar holds (game template: a 60 m x 50 m hangar, four fighters).
pub const HANGAR_PLACES: usize = 4;
/// Time a damaged aircraft on the open parking is kept on the ground for repair (s), game template.
pub const PARKED_REPAIR_S: f64 = 6.0 * 3600.0;

/// Registry 26.42: the fuel of a base's stock is kept among its items under this key, in kg (it
/// travels in the resupply missions like a munition of 1 kg).
pub const FUEL_ITEM: u32 = u32::MAX;
/// Registry 26.42 (H, to be validated by P): fuel stock of a base whose scenario gives it a stock
/// but no fuel: this many full loads of the aircraft based there when the first is refuelled.
pub const DEFAULT_FUEL_LOADS: f64 = 10.0;
/// Registry 27.4 (decision of P, H): munition stock given to a base whose scenario declares none,
/// when its first aircraft rearms: this many full loads (launcher capacities) of each aircraft of
/// the side based there.
pub const DEFAULT_MUNITION_LOADS: f64 = 3.0;
/// Name prefix of such a stock (followed by the number of the aircraft that opened it). It holds
/// munitions only: its aircraft refuel freely at take-off, as at any base without a declared stock.
pub const DEFAULT_STOCK: &str = "@default-";

impl BaseStock {
    /// Whether the engine opened this stock for a base without one (registry 27.4).
    pub fn is_default(&self) -> bool { self.name.starts_with(DEFAULT_STOCK) }
}

/// Whether a weapon model is a decoy (chaff, flare, towed or acoustic decoy).
fn is_decoy(models: &super::weapons::WeaponModels, w: u32) -> bool { models.0.get(w as usize).is_some_and(|m| m.decoy.is_some()) }

/// Munition stock of a base (lot P10.95): weapon model index and rounds left; fuel (kg) under
/// `FUEL_ITEM` (registry 26.42).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BaseStock { pub name: String, pub lat: f64, pub lon: f64, pub items: BTreeMap<u32, u32>, pub depots_lost: BTreeSet<UnitId> }

/// A burst on the ground near which aircraft on the open parking may be harmed.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Burst { pub lat: f64, pub lon: f64, pub explosive: f64, pub miss: f64, pub salt: u64 }

/// Air base state (lot P10.95).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Airbases {
    pub stocks: Vec<BaseStock>,
    /// Turnaround (its end tick) for which each aircraft has rearmed.
    pub rearmed: BTreeMap<UnitId, Tick>,
    /// Shelter or hangar of each aircraft on the ground; absent: on the open parking.
    pub shelter: BTreeMap<UnitId, UnitId>,
    /// Shelters and hangars hit since the last second: (structure, destroyed, out of action until).
    pub hit_shelters: Vec<(UnitId, bool, Tick)>,
    pub bursts: Vec<Burst>,
}

impl Airbases {
    pub fn is_empty(&self) -> bool { self.stocks.is_empty() && self.rearmed.is_empty() && self.shelter.is_empty() && self.hit_shelters.is_empty() && self.bursts.is_empty() }
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool { super::motion::distance(a.0, a.1, b.0, b.1) <= BASE_RADIUS }

/// Registry 26.42: aircraft on the ground at a base with a stock are refuelled from its fuel, once
/// a second, while one of its fuel tanks is in action (any base without one refuels freely from
/// its stock); a stock without fuel gets `DEFAULT_FUEL_LOADS` loads of the aircraft based there
/// when the first is refuelled. Electric aircraft (a battery) are left out. Bases without a stock
/// refuel freely at take-off, as before.
fn refuel(units: &mut [Mut<Unit>], st: &Structures, ab: &mut Airbases, air: &super::AirModels, arsenals: &Arsenals, models: &super::weapons::WeaponModels) {
    if ab.stocks.is_empty() { return; }
    // Registry 46.1: the drop tanks fitted are filled too.
    let tank = |u: &Unit| match u.motion { super::Motion::Air(i) => air.0.get(i as usize).filter(|m| m.store_mass != 0.0)
        .map(|m| m.fuel_max + super::weapons::drop_tanks(arsenals.0.get(&u.id), &models.0).0), _ => None };
    for i in 0..units.len() {
        let u = &units[i];
        if !(u.alive && matches!(u.task, super::Task::Grounded { .. })) { continue; }
        let (Some((hl, hn, _)), Some(max)) = (u.home, tank(u)) else { continue };
        if u.fuel >= max { continue; }
        let Some(si) = ab.stocks.iter().position(|s| near((s.lat, s.lon), (hl, hn))) else { continue };
        // A stock the engine opened (registry 27.4) holds no fuel: free refuelling at take-off.
        if ab.stocks[si].is_default() { continue; }
        let side = u.side;
        let tanks: Vec<bool> = units.iter().filter(|d| d.side == side && st.rules.get(&d.id).is_some_and(|r| r.function == Function::FuelTank) && near((d.lat, d.lon), (hl, hn)))
            .map(|d| d.alive && !st.out.contains_key(&d.id)).collect();
        if !tanks.is_empty() && !tanks.iter().any(|x| *x) { continue; }
        if !ab.stocks[si].items.contains_key(&FUEL_ITEM) {
            let (sl, sn) = (ab.stocks[si].lat, ab.stocks[si].lon);
            let loads: f64 = units.iter().filter(|a| a.alive && a.home.is_some_and(|h| near((h.0, h.1), (sl, sn)))).filter_map(|a| tank(a)).sum();
            ab.stocks[si].items.insert(FUEL_ITEM, (DEFAULT_FUEL_LOADS * loads).round().min(f64::from(u32::MAX - 1)) as u32);
        }
        let have = ab.stocks[si].items.get_mut(&FUEL_ITEM).expect("inserted above");
        let take = (max - units[i].fuel).ceil().min(f64::from(*have));
        if take <= 0.0 { continue; }
        *have -= take as u32;
        let u = &mut units[i];
        u.fuel = (u.fuel + take).min(max);
    }
}

/// Shelters, hangars, parking, rearming, once a second (called by `repairs`).
#[allow(clippy::too_many_arguments)]
fn airbases(units: &mut [Mut<Unit>], t: Tick, seed: u64, st: &Structures, ab: &mut Airbases, arsenals: &mut Arsenals, harms: &mut super::weapons::Harms, log: &mut EngageLog,
            models: &super::weapons::WeaponModels, decks: &super::decks::Decks) {
    let grounded = |u: &Unit| u.alive && matches!(u.motion, super::Motion::Air(_)) && matches!(u.task, super::Task::Grounded { .. }) && u.home.is_some();
    let any_ground = units.iter().any(|u| grounded(u));
    // 1. Places: shelters first, then hangar places, by unit order; the rest on the parking.
    ab.shelter.clear();
    if any_ground {
        let mut places: Vec<(UnitId, u8, (f64, f64), usize)> = units.iter()
            .filter(|u| u.alive && !st.out.contains_key(&u.id))
            .filter_map(|u| st.rules.get(&u.id).and_then(|r| match r.function {
                Function::AircraftShelter => Some((u.id, u.side, (u.lat, u.lon), 1)),
                Function::Hangar => Some((u.id, u.side, (u.lat, u.lon), HANGAR_PLACES)),
                _ => None,
            })).collect();
        // Shelters before hangars, each in unit order.
        places.sort_by_key(|p| (p.3, p.0));
        let mut used: BTreeMap<UnitId, usize> = BTreeMap::new();
        for u in units.iter().filter(|u| grounded(u)) {
            let (hl, hn, _) = u.home.expect("grounded aircraft have a home");
            if let Some(p) = places.iter().find(|p| p.1 == u.side && near(p.2, (hl, hn)) && used.get(&p.0).copied().unwrap_or(0) < p.3) {
                *used.entry(p.0).or_insert(0) += 1;
                ab.shelter.insert(u.id, p.0);
            }
        }
    }
    // 2. Shelters and hangars hit: the aircraft inside share their fate.
    let hits = std::mem::take(&mut ab.hit_shelters);
    for (sid, destroyed, until) in hits {
        let inside: Vec<UnitId> = ab.shelter.iter().filter(|(_, s)| **s == sid).map(|(a, _)| *a).collect();
        for id in inside {
            let Some(u) = units.iter_mut().find(|u| u.id == id) else { continue };
            if destroyed { u.alive = false; u.spd = 0.0; log.push(Event::Sunk { t, unit: id }); continue; }
            harms.0.entry(id).or_default().hits += 1;
            if let super::Task::Grounded { until: g } = u.task && g < until { u.task = super::Task::Grounded { until }; }
        }
    }
    // 3. Bursts near the open parking.
    let bursts = std::mem::take(&mut ab.bursts);
    for b in bursts {
        for u in units.iter_mut().filter(|u| grounded(u) && !ab.shelter.contains_key(&u.id)) {
            let d = super::motion::distance(b.lat, b.lon, u.lat, u.lon);
            let r = math::sqrt(d * d + b.miss * b.miss);
            if r > super::weapons::blast_reach(b.explosive) { continue; }
            let p = super::weapons::soft_kill(b.explosive, r);
            let x = uniform(seed, Stream::Damage, b.salt, u64::from(u.id.0), 0xA1);
            if x < p {
                u.alive = false; u.spd = 0.0; log.push(Event::Sunk { t, unit: u.id });
            } else if x < (2.0 * p).min(1.0) {
                harms.0.entry(u.id).or_default().hits += 1;
                let until = Tick(t.0 + (PARKED_REPAIR_S * 100.0) as u64);
                if let super::Task::Grounded { until: g } = u.task && g < until { u.task = super::Task::Grounded { until }; }
            }
        }
    }
    // 4. Depots lost take their share of the munitions, fuel tanks lost of the fuel (registry 26.42).
    for stock in ab.stocks.iter_mut() {
        for (f, fuel) in [(Function::Depot, false), (Function::FuelTank, true)] {
            let depots: Vec<&Mut<Unit>> = units.iter().filter(|u| st.rules.get(&u.id).is_some_and(|r| r.function == f) && near((u.lat, u.lon), (stock.lat, stock.lon))).collect();
            let standing = depots.iter().filter(|u| u.alive).count();
            let newly: Vec<UnitId> = depots.iter().filter(|u| !u.alive && !stock.depots_lost.contains(&u.id)).map(|u| u.id).collect();
            for id in newly {
                let before = standing + 1;
                for (_, n) in stock.items.iter_mut().filter(|(w, _)| (**w == FUEL_ITEM) == fuel) { *n -= *n / before as u32; }
                stock.depots_lost.insert(id);
            }
        }
    }
    // 5. Rearming, once per turnaround.
    for i in 0..units.len() {
        let u = &units[i];
        if !grounded(u) { continue; }
        let super::Task::Grounded { until } = u.task else { continue };
        if ab.rearmed.get(&u.id) == Some(&until) { continue; }
        let (hl, hn, _) = u.home.expect("grounded aircraft have a home");
        let si = match ab.stocks.iter().position(|s| near((s.lat, s.lon), (hl, hn))) {
            Some(si) => si,
            // Registry 27.4 (decision of P, H): a base without a declared stock gets one, of
            // `DEFAULT_MUNITION_LOADS` loads of each aircraft of the side based there. Flight decks
            // keep their own stocks (`decks`).
            None if !decks.hosted.contains_key(&u.id) => {
                let (side, id) = (u.side, u.id);
                let mut items: BTreeMap<u32, u32> = BTreeMap::new();
                for a in units.iter().filter(|a| a.alive && a.side == side && matches!(a.motion, super::Motion::Air(_)) && !decks.hosted.contains_key(&a.id)
                    && a.home.is_some_and(|h| near((h.0, h.1), (hl, hn)))) {
                    let Some(ars) = arsenals.0.get(&a.id) else { continue };
                    for l in ars.launchers.iter().filter(|l| !is_decoy(models, l.weapon)) {
                        *items.entry(l.weapon).or_insert(0) += (DEFAULT_MUNITION_LOADS * f64::from(l.capacity)).round() as u32;
                    }
                }
                ab.stocks.push(BaseStock { name: format!("{DEFAULT_STOCK}{}", id.0), lat: hl, lon: hn, items, depots_lost: BTreeSet::new() });
                ab.stocks.len() - 1
            }
            None => continue,
        };
        // A base with depots rearms only while one of them is in action.
        let depots: Vec<&Mut<Unit>> = units.iter().filter(|d| d.side == u.side && st.rules.get(&d.id).is_some_and(|r| r.function == Function::Depot) && near((d.lat, d.lon), (hl, hn))).collect();
        if !depots.is_empty() && !depots.iter().any(|d| d.alive && !st.out.contains_key(&d.id)) { continue; }
        let Some(a) = arsenals.0.get_mut(&u.id) else { ab.rearmed.insert(u.id, until); continue };
        let stock = &mut ab.stocks[si];
        for l in a.launchers.iter_mut() {
            // Registry 27.4: chaff, flares and towed decoys are made up at every turnaround, with
            // no stock (consumables of the base, not counted).
            if is_decoy(models, l.weapon) { l.ready = l.capacity; continue; }
            let want = l.capacity.saturating_sub(l.ready);
            let have = stock.items.get_mut(&l.weapon);
            let Some(have) = have else { continue };
            let n = want.min(*have);
            *have -= n;
            l.ready += n;
        }
        ab.rearmed.insert(u.id, until);
    }
}
