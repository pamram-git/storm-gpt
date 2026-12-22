//! Naval operations of lots M11 and M12 (decisions of P, 26/11/2026): mine warfare, replenishment
//! at sea and dipping sonars.
//!
//! **Mines (M11; sweeping since point 3.9, see `SWEEP_SPEED_MAX`; channels since point 25.3).**
//! - *Laying*: a ship, submarine or aircraft carrying mines is sent to lay them in a zone (centre,
//!   radius, number). It goes to the zone, then crosses it on legs drawn inside it, at most at the
//!   published laying speed of the mine (surface ship or submarine), and drops one mine every
//!   `MINE_SPACING` metres where the sea floor lies within the mine's published depths. A mine is
//!   armed `ARM_DELAY_S` after it is laid. A scenario may also lay minefields before the start.
//! - *Firing*: a bottom influence mine fires under a ship or submarine of another side when the
//!   target's signature reaches it: the slant distance from the mine to the keel falls under its
//!   actuation radius. The mine is set to fire at the keel shock factor `KSF_DESIGN` against a
//!   reference hull of `REF_LENGTH` metres; the actuation radius grows with the hull's length
//!   (magnetic moment), with its speed (radiated noise), and shrinks for a minehunter (amagnetic
//!   hull, `MCM_SIGNATURE`). The damage follows the keel shock factor KSF = √W / R at the burst
//!   (W kg TNT, R m): nothing under `KSF_MIN`, the whole charge from `KSF_FULL`, linear between.
//! - *Hunting*: a ship with a mine-hunting sonar finds the mines within `HUNT_RANGE` while it goes
//!   no faster than `HUNT_SPEED` (a chance `HUNT_P` a second each); a mine found is known to its
//!   side. A minehunter stopped or slow neutralises the known mines within `NEUTRALISE_RANGE`, one
//!   at a time, in `NEUTRALISE_S` each (underwater vehicle and charge).
//! - *Side-scan survey* (point 24.28): an unmanned underwater vehicle with a side-scan sonar
//!   (`SensorKind::SideScan`, model `crate::uuv::SideScan`) images the bottom on both beams while
//!   it moves. Each time a ground mine of another side comes abeam (it was ahead one second
//!   before and is now abeam or behind), one draw on `Stream::SideScan` keyed by the vehicle, the
//!   mine and the pass (the second of the pass) says whether it is seen, at the lateral offset
//!   of the pass, from the height of the sonar above the mine (depth of the floor where the
//!   mine lies, from the bathymetry, less the vehicle's depth), on the theatre's default bottom
//!   (registry 24.38: `side_scan_bed`, Baltic mud or sand by depth, Black Sea mud, sand
//!   elsewhere; no seabed data yet). A mine seen is known to the side, as one found by a
//!   minehunter, which may then neutralise it. Point 24.38 (rest): a moored mine is seen the same
//!   way when it comes abeam within the swath at its depth: from the height of the sonar above
//!   its case (case depth less the vehicle's depth), not when the case is above the vehicle (H).
//! - A side knows its own mines; the others see a mine only once found, or when it fires.
//!
//! **Replenishment at sea (M12).** A ship ordered to replenish from a friendly ship carrying fuel
//! cargo takes station abeam of it and matches its course and speed; once within `RAS_DISTANCE`
//! with the tanker no faster than `RAS_SPEED_MAX`, fuel flows at `RAS_RATE` until the receiver is
//! full or the cargo empty, then the receiver keeps the tanker's course and speed. A tanker slower
//! than `RAS_UNDER_WAY` counts as stopped: the receiver steers on the station point itself,
//! whether it comes from astern or from ahead (point 26.18: a receiver ahead of a stopped
//! tanker used to stop short and wait for ever; the AI made its tankers steam on).
//! Registry 26.18 (rest): a supply ship may also carry munitions for the others (scenario
//! `supply`, `Engine::set_supply`, kept as its freight in `logistics::Logistics`). Alongside, a
//! surface receiver takes them launcher by launcher for the launchers of the weapons carried
//! (compatible ships: same weapon), up to each launcher's capacity: one launcher's load crosses
//! in one go every `ras_load_s` seconds of the simulation clock (`RAS_STORES_RATE`, launch mass
//! of the rounds), logged as `Event::Rearmed`. The replenishment ends when the fuel and the
//! munitions are both done. Mounts' reserves and magazines are not refilled (no reference load).
//!
//! **Dipping sonar (M12).** A helicopter's dipping sonar works only while it hovers (slower than
//! `DIP_SPEED`) low over the water (below `DIP_ALT_MAX`); a dip order sends the helicopter to a
//! point where it stops and comes down to `DIP_ALT`.
//!
//! **Channels (point 25.3, lot M22).** A laying side may declare channels through its fields:
//! polylines with a width (scenario section `[[mine_channel]]`, or the AI when it lays a defensive
//! field along its own sea routes). No mine is laid inside a channel of its side (scenario fields
//! and laying orders), and a mine does not fire at a ship or submarine inside a channel of the
//! mine's side that the unit's side knows: the laying side always knows its channels, the others
//! only when the scenario says so (`known_by`). Units of the other side that do not know the
//! channel stay exposed to the mines near its edges. Without channels nothing changes (same
//! draws, same fingerprints). The channels are saved since format 43 (`MineChannels`).
//!
//! Simulation hypotheses (H): every constant below. Point 3.7 (09/12/2026): replenishment
//! sourced on NWP 4-01.4 (speed, fuel and stores rates changed, distances checked); hunting,
//! neutralisation, dipping and mines kept with their justification.

use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use super::sense::{self, Acoustics, Fits, SensorKind, SensorModels, AIR, SUBSURFACE, SURFACE};
use super::weapons::{Arsenals, EngageLog, Event, Hit, Outcome, PendingEffects, WeaponKind, WeaponModels};
use super::{Clock, Epoch, Motion, SeaModels, Task, Unit, UnitId};
use crate::math;
use crate::rng::{uniform, Stream};
use crate::time::{Tick, TICK_S};

/// Distance between two mines of a line (m). Point 3.7 (09/12/2026), kept (H): no published
/// spacing found in admitted sources; 150 m keeps a ground mine out of the sympathetic
/// detonation of its neighbour (a few tens of metres for charges of hundreds of kg) while a
/// line still bars a channel to a ship crossing it.
pub const MINE_SPACING: f64 = 150.0;
/// Delay before a mine laid is armed (s): the layer leaves the field. Point 3.7, kept (H): no
/// published arming delay found; 10 min takes a layer at 10 kn about 3 km away, clear of a field.
pub const ARM_DELAY_S: f64 = 600.0;
/// Keel shock factor at which a mine is set to fire against the reference hull.
pub const KSF_DESIGN: f64 = 0.6;
/// Keel shock factors of no damage and of the whole charge.
pub const KSF_MIN: f64 = 0.1;
pub const KSF_FULL: f64 = 1.0;
/// Length of the reference hull (m): a frigate.
pub const REF_LENGTH: f64 = 130.0;
/// Speed of the reference hull (m/s, 10 kn): its radiated noise.
pub const REF_SPEED: f64 = 5.14;
/// Signature of a minehunter against the others (amagnetic hull, quiet propulsion).
pub const MCM_SIGNATURE: f64 = 0.3;
/// Draught of a surface ship as a share of its length (frigate 130 m: 5.9 m).
pub const DRAUGHT_RATIO: f64 = 0.045;
/// Reach of a mine-hunting sonar (m), top speed while hunting (m/s, 6 kn), chance a second to
/// find a mine within reach. Point 3.7 (09/12/2026), all kept (H):
/// - `HUNT_SPEED`: 6 kn, below the 7 kn top speed of the Tripartite minehunters on their
///   minehunting propulsion (Wikipedia « Tripartite-class minehunter »).
/// - `HUNT_RANGE`: no published detection range of a current hull or variable-depth mine-hunting
///   sonar was found; the only figure found, 80 m to detect and classify for the old DUBM 21B
///   (same page), is far shorter and stays a registry point (to compare with Sonar 2093 or
///   later sonars when a figure is published).
/// - `HUNT_P`: 2 % a second gives, for a mine passed abeam at 6 kn inside the reach (about
///   300 s in reach), a near-certain find; the losses come from the reach and the lanes.
pub const HUNT_RANGE: f64 = 500.0;
pub const HUNT_SPEED: f64 = 3.1;
pub const HUNT_P: f64 = 0.02;
/// Distance (m) at which a minehunter neutralises a known mine, time per mine (s). Point 3.7
/// (09/12/2026), kept (H): a mine disposal vehicle runs at « better than 5 kts » (Atlas
/// Elektronik, SeaFox) and pinpoints a detected object « within minutes »: 1 km out and the
/// identification take about 10 min, the charge, the return and the recovery the rest of 15 min.
pub const NEUTRALISE_RANGE: f64 = 1000.0;
pub const NEUTRALISE_S: f64 = 900.0;
/// Replenishment (point 3.7, hypotheses H2 of 09/12/2026, source: US Navy NWP 4-01.4
/// « Underway Replenishment », 1996, change 1 of 2001, §2.2.2.4, §2.2.5 and figure 1-2):
/// - `RAS_DISTANCE`, distance centre to centre within which the ships count as alongside (m),
///   kept at 120 m: the publication's widest separation side to side is 200 ft (61 m) for the
///   STREAM fuel rig and 300 ft (91 m) for STREAM solids, to which the half-beams of the two
///   ships (about 25 m for a frigate beside a fleet tanker) are added.
/// - `RAS_SPEED_MAX`, top speed of the tanker (m/s): 16 kn (was 15 kn), the top of the « 12 to 16
///   knots » the publication calls usually advisable (faster only in good weather, further apart).
/// - `RAS_RATE`, fuel flow through one rig (kg/s): 85 (was 70), the mean of the four average
///   rates of F-76 through one hose of figure 1-2 (2 070 to 2 600 barrels an hour, 329 to 413 m³/h,
///   mean 362 m³/h) at a density of 0.85 t/m³.
/// - `RAS_ABEAM`, station abeam centre to centre (m), kept at 60 m: about 35 to 40 m side to side
///   (115 to 130 ft) once the half-beams are taken off, inside the normal 80 to 180 ft of the
///   STREAM fuel rig.
pub const RAS_DISTANCE: f64 = 120.0;
pub const RAS_SPEED_MAX: f64 = 8.23;
pub const RAS_RATE: f64 = 85.0;
pub const RAS_ABEAM: f64 = 60.0;
/// Lot M30a (point 27.13): rigs of a tanker (one each side) and spacing of the ships waiting
/// their turn in line astern of it (m). Hypotheses H.
pub const RAS_RIGS: usize = 2;
pub const RAS_ASTERN: f64 = 800.0;
/// Below this speed (m/s, H: 1 m/s, 2 kn) the tanker counts as stopped: the receiver steers on
/// the station point itself (point 26.18).
pub const RAS_UNDER_WAY: f64 = 1.0;
/// Registry 26.18: munitions crossing from a supply ship to a ship alongside (kg/s). Point 3.7
/// (09/12/2026): 8.8 kg/s (was 8), the 35 short tons (31.7 t) an hour of palletised ordnance
/// through one connected-replenishment rig of NWP 4-01.4, figure 1-2.
pub const RAS_STORES_RATE: f64 = 8.8;

/// Registry 26.18: seconds for the load of one launcher (`n` rounds of `mass` kg) to cross.
pub fn ras_load_s(mass: f64, n: u32) -> u64 { ((mass.max(1.0) * f64::from(n.max(1))) / RAS_STORES_RATE).ceil().max(1.0) as u64 }

/// Dipping sonar: hover (m/s), top height of the hover (m), height of a dip order (m), distance at
/// which a dip order stops the helicopter (m). Point 3.7 (09/12/2026), kept (H): no published
/// hover height or speed of a dipping helicopter found in admitted sources (the makers give the
/// cable, 2 500 ft for the AN/AQS-22, and the depths, 500 m for the FLASH family). 2.5 m/s is a
/// hover held by the automatic coupler (the drift a cable of hundreds of metres can bear), 30 m
/// keeps rotor clearance over the swell and 150 m bounds the band where the body can be lowered.
pub const DIP_SPEED: f64 = 2.5;
pub const DIP_ALT_MAX: f64 = 150.0;
pub const DIP_ALT: f64 = 30.0;
pub const DIP_ARRIVE: f64 = 300.0;
/// Point 3.9 (03/12/2026): sweeping. A minehunter going faster than its hunting speed, up to
/// SWEEP_SPEED_MAX (10 kt, the usual towing speed of sweeps), streams its sweeps: within
/// SWEEP_HALF_WIDTH of its track it cuts moored mines (mechanical sweep, SWEEP_CUT_P a second)
/// and makes bottom influence mines fire away from it in water up to SWEEP_WATER_MAX deep
/// (influence sweep, SWEEP_FIRE_P a second; a ship counter counts the sweep as a ship). Playful
/// values (H), to source.
pub const SWEEP_SPEED_MAX: f64 = 5.2;
pub const SWEEP_HALF_WIDTH: f64 = 100.0;
pub const SWEEP_CUT_P: f64 = 0.5;
pub const SWEEP_FIRE_P: f64 = 0.3;
pub const SWEEP_WATER_MAX: f64 = 60.0;
/// A moored mine fires on contact (or close influence): within this horizontal distance of a
/// hull reaching down to its case (m).
pub const MOORED_REACH: f64 = 8.0;

/// Point 24.28: size of a ground mine imaged by a side-scan sonar (m): the weapon models carry
/// no dimensions; hypothesis H, the 1 to 3 m of length of usual ground influence mines (shorter
/// side of a cylinder seen from the beam taken as about half the length).
pub const SIDE_SCAN_MINE_SIZE: f64 = 1.5;
/// Point 24.28: nature of the seabed under a side-scan sonar while the ocean data carries none
/// (hypothesis H: sand, the clearest bottom; to replace by seabed data, register point).
pub const SIDE_SCAN_BED: crate::uuv::Seabed = crate::uuv::Seabed::Sand;
/// Registry 24.38 (rest): water depth (m) below which a Baltic floor counts as mud (H: the
/// Baltic's deep basins are covered with soft mud, its coastal shelves mostly with sand).
pub const BALTIC_MUD_DEPTH: f64 = 50.0;

/// Registry 24.38 (rest): seabed under a side-scan sonar by theatre, while the ocean data carries
/// no seabed (hypothesis H, broad defaults): Baltic (53–66° N, 9–31° E) mud deeper than
/// `BALTIC_MUD_DEPTH`, sand shallower; Black Sea (40.5–47.5° N, 27–42° E) mud (its shelf and
/// basin floors are mostly mud and silty mud); elsewhere `SIDE_SCAN_BED`. `water`: depth of the
/// floor (m). Position in radians.
pub fn side_scan_bed(lat: f64, lon: f64, water: f64) -> crate::uuv::Seabed {
    use crate::uuv::Seabed;
    match crate::naval::Basin::at(lat, lon) {
        crate::naval::Basin::Baltic => if water > BALTIC_MUD_DEPTH { Seabed::Mud } else { Seabed::Sand },
        crate::naval::Basin::BlackSea => Seabed::Mud,
        crate::naval::Basin::Open => SIDE_SCAN_BED,
    }
}

/// Point 3.9: what scenario minefields add to their mines, kept apart from the mines (save format
/// 37): ship counters (a mine fires at the n-th ship that actuates it) and moored mines (case at a
/// depth under the surface, m). `fields` follows `NavalOps::fields`, one entry per field still to lay.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MineSettings {
    /// Mine → (ships needed, ships counted so far, last ship counted).
    pub counters: BTreeMap<u32, (u8, u8, u32)>,
    /// Mine → depth of its case under the surface (m).
    pub moored: BTreeMap<u32, f64>,
    /// Options of the fields still to lay: (ship count, moored case depth), in field order.
    pub fields: Vec<(u8, f64)>,
}

/// Point 3.9 (rest, lot M15): mines that their own side's ships and submarines actuate like any
/// other (option `own_risk` of a scenario minefield, off by default: the laying side is assumed to
/// know the channels through its fields and never fires its own mines). No channel is modelled:
/// with the option, the whole field is dangerous to its side. Kept apart (save format 40);
/// `fields` follows `NavalOps::fields`, one entry per field still to lay.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MineRisk {
    pub mines: BTreeSet<u32>,
    pub fields: Vec<bool>,
}

impl MineRisk {
    /// Nothing recorded (the state fingerprint leaves it out then).
    pub fn is_empty(&self) -> bool { self.mines.is_empty() && !self.fields.iter().any(|x| *x) }
}

/// Point 25.3: a declared channel through the minefields of a side: polyline (radians), full
/// width (m), sides that know it (bit per side; the laying side always).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Channel { pub side: u8, pub points: Vec<(f64, f64)>, pub width: f64, pub known: u32 }

impl Channel {
    /// Whether a point (radians) lies inside the channel: within half the width of one of its
    /// legs, measured across the leg (local great-circle offsets).
    pub fn contains(&self, lat: f64, lon: f64) -> bool {
        let half = 0.5 * self.width;
        self.points.windows(2).any(|w| {
            let ((la, lo), (lb, lb2)) = (w[0], w[1]);
            let (len, brg) = super::motion::distance_bearing(la, lo, lb, lb2);
            let (d, b) = super::motion::distance_bearing(la, lo, lat, lon);
            if d <= half { return true; }
            let (along, across) = (d * math::cos(b - brg), d * math::sin(b - brg));
            along >= -half && along <= len + half && across.abs() <= half
        })
    }
}

/// Point 25.3: the channels declared, in declaration order. Not saved yet (the save format
/// belongs to the parallel lot M22-art: to append in format 43); recorded in the state
/// fingerprint only when there is one, so that scenarios without channels keep theirs.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MineChannels(pub Vec<Channel>);

impl MineChannels {
    /// Whether a mine of `mine_side` spares a unit of `unit_side` at a point: inside a channel of
    /// the mine's side that the unit's side knows.
    pub fn safe(&self, mine_side: u8, unit_side: u8, lat: f64, lon: f64) -> bool {
        self.0.iter().any(|c| c.side == mine_side && c.known & (1 << unit_side) != 0 && c.contains(lat, lon))
    }
    /// Whether a point lies in a channel of `side` (no mine of that side is laid there).
    pub fn in_lane(&self, side: u8, lat: f64, lon: f64) -> bool { self.0.iter().any(|c| c.side == side && c.contains(lat, lon)) }
}

/// A mine on the sea floor.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mine {
    pub id: u32,
    pub side: u8,
    /// Index in `WeaponModels`.
    pub weapon: u32,
    pub lat: f64,
    pub lon: f64,
    /// Depth of the sea floor where it lies (m, positive).
    pub water: f64,
    pub armed: Tick,
    /// Sides that know it (bit per side).
    pub known: u32,
    pub laid_by: UnitId,
}

/// A laying order in progress.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lay {
    pub launcher: u16,
    pub lat: f64,
    pub lon: f64,
    pub radius: f64,
    /// Mines still to lay; position of the last one laid.
    pub left: u32,
    pub last: Option<(f64, f64)>,
    /// Legs drawn so far (for the next point).
    pub legs: u32,
}

/// A replenishment in progress: the tanker, and fuel received so far (kg).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ras { pub tanker: UnitId, pub received: f64, pub alongside: bool }

/// State of the naval operations (save format 22).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NavalOps {
    pub mines: BTreeMap<u32, Mine>,
    pub next_mine: u32,
    pub lays: BTreeMap<UnitId, Lay>,
    /// Mine being neutralised by each minehunter, and when it is done.
    pub hunts: BTreeMap<UnitId, (u32, Tick)>,
    /// Fuel cargo of replenishment ships (kg left).
    pub cargo: BTreeMap<UnitId, f64>,
    pub ras: BTreeMap<UnitId, Ras>,
    /// Dip point of each helicopter sent to dip (radians).
    pub dips: BTreeMap<UnitId, (f64, f64)>,
    /// Minefields of the scenario still to lay (at the first second, once the ocean data is there).
    pub fields: Vec<Field>,
}

/// A minefield of the scenario: side, weapon model, centre (radians), radius (m), number of mines.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Field { pub side: u8, pub weapon: u32, pub lat: f64, pub lon: f64, pub radius: f64, pub count: u32 }

impl NavalOps {
    /// Nothing to do this second.
    pub fn quiet(&self) -> bool { self.mines.is_empty() && self.lays.is_empty() && self.ras.is_empty() && self.dips.is_empty() && self.fields.is_empty() }
    /// Mines a side knows (its own and those found).
    pub fn known_to(&self, side: u8) -> impl Iterator<Item = &Mine> { self.mines.values().filter(move |m| m.side == side || m.known & (1 << side) != 0) }
    /// Add a mine (scenario minefields and laying).
    #[allow(clippy::too_many_arguments)]
    pub fn add_mine(&mut self, side: u8, weapon: u32, lat: f64, lon: f64, water: f64, armed: Tick, by: UnitId) -> u32 {
        let id = self.next_mine;
        self.next_mine += 1;
        self.mines.insert(id, Mine { id, side, weapon, lat, lon, water, armed, known: 1 << side, laid_by: by });
        id
    }
}

/// Depth of the sea floor at a point (m), from the ocean data; `None` on land or off the grid.
pub fn water_depth(ac: &Acoustics, epoch: &Epoch, t: Tick, lat: f64, lon: f64) -> Option<f64> {
    let month = crate::acoustic::month_of(epoch.unix_start + t.0 as f64 * TICK_S);
    let season = crate::acoustic::season_of(month);
    // Lot M30a (point 27.14): the fine square of the floor, not the 0.25° cell of the sonar tables.
    ac.floor_fine(lat, lon, crate::acoustic::SEASON_MONTH[season as usize % 4]).filter(|f| *f > 0.0)
}

/// Actuation radius of a mine of `explosive` kg TNT against a hull of `length` metres at `speed`
/// (m/s); `mcm` for a minehunter.
pub fn actuation_radius(explosive: f64, length: f64, speed: f64, mcm: bool) -> f64 {
    let design = math::sqrt(explosive.max(0.0)) / KSF_DESIGN;
    let size = (length / REF_LENGTH).clamp(0.1, 3.0);
    let noise = (0.6 + 0.4 * (speed / REF_SPEED)).clamp(0.6, 1.4);
    design * size * noise * if mcm { MCM_SIGNATURE } else { 1.0 }
}

/// Share of the charge's damage delivered at a slant distance `r` (m): keel shock factor.
pub fn keel_damage_share(explosive: f64, r: f64) -> f64 {
    let ksf = math::sqrt(explosive.max(0.0)) / r.max(1.0);
    ((ksf - KSF_MIN) / (KSF_FULL - KSF_MIN)).clamp(0.0, 1.0)
}

/// Whether a unit carries a mine-hunting sonar.
pub(crate) fn hunter(fits: &Fits, smodels: &SensorModels, id: UnitId) -> bool {
    fits.0.get(&id).is_some_and(|v| v.iter().any(|f| smodels.0.get(f.model as usize).is_some_and(|m| m.kind == SensorKind::MineHunting)))
}

/// Side-scan sonar of a unit (point 24.28): the first one fitted, range per side from the model's
/// reach and beamwidth from its angular accuracy (the high-frequency default when none).
pub fn side_scan(fits: &Fits, smodels: &SensorModels, id: UnitId) -> Option<crate::uuv::SideScan> {
    let m = fits.0.get(&id)?.iter().filter_map(|f| smodels.0.get(f.model as usize)).find(|m| m.kind == SensorKind::SideScan)?;
    if m.range_max <= 0.0 { return None; }
    let beamwidth = if m.accuracy_angle > 0.0 { m.accuracy_angle } else { crate::uuv::SideScan::HIGH_FREQUENCY.beamwidth };
    Some(crate::uuv::SideScan { range: m.range_max, beamwidth })
}

/// Point 24.28: one second of side-scan survey by a submerged vehicle moving at `u.spd` on its
/// heading. Returns the mines of other sides, not yet known to its side, that come abeam this
/// second and are seen. Pure function of the state and the seed.
pub fn side_scan_pass(seed: u64, t: Tick, u: &Unit, sonar: &crate::uuv::SideScan, mines: &BTreeMap<u32, Mine>, moored: &BTreeMap<u32, f64>) -> Vec<u32> {
    let mut found = Vec::new();
    if !u.alive || u.spd <= 0.0 || u.alt >= 0.0 { return found; }
    // The naval operations run once a second: the vehicle moved `step` metres along its heading.
    let step = u.spd;
    let pass = t.0 * crate::time::TICK_MS / 1000;
    for m in mines.values() {
        if m.side == u.side || m.known & (1 << u.side) != 0 { continue; }
        let (d, brg) = super::motion::distance_bearing(u.lat, u.lon, m.lat, m.lon);
        if d > sonar.range + step { continue; }
        let rel = brg - u.hdg;
        let (along, offset) = (d * math::cos(rel), d * math::sin(rel));
        // Abeam this second: ahead (or abeam) one second ago, abeam or behind now.
        if !(along <= 0.0 && along + step > 0.0) { continue; }
        // Point 24.38 (rest): a moored case is imaged in the water column like an object on the
        // floor, from the height of the sonar above it (case depth less the vehicle's depth); a
        // case above the vehicle is out of the downward-looking beams (hypothesis H).
        let altitude = match moored.get(&m.id) { Some(&case) => case + u.alt, None => m.water + u.alt };
        if altitude <= 0.0 { continue; }
        // Registry 24.38 (rest): the theatre's bottom under a ground mine; a moored case is seen
        // against the water column (no burial nor bottom clutter: the clear bottom's factor, H).
        let bed = if moored.contains_key(&m.id) { SIDE_SCAN_BED } else { side_scan_bed(m.lat, m.lon, m.water) };
        if sonar.detects(seed, u64::from(u.id.0), u64::from(m.id), pass, offset, altitude, SIDE_SCAN_MINE_SIZE, bed) { found.push(m.id); }
    }
    found
}

/// Whether a helicopter hovers low enough for its dipping sonar.
pub fn dipping(u: &Unit) -> bool { u.alt > 0.0 && u.alt <= DIP_ALT_MAX && u.spd < DIP_SPEED }

/// Mines, replenishment and dips, once a second, after the units moved.
#[allow(clippy::too_many_arguments)]
pub(crate) fn naval_ops(mut q: Query<&mut Unit>, clock: Res<Clock>, mut ops: ResMut<NavalOps>, mut arsenals: ResMut<Arsenals>, models: Res<WeaponModels>,
                        sea: Res<SeaModels>, (fits, smodels): (Res<Fits>, Res<SensorModels>), ac: Res<Acoustics>, epoch: Res<Epoch>,
                        (mut pending, mut log, mut ms, mut risk): (ResMut<PendingEffects>, ResMut<EngageLog>, ResMut<MineSettings>, ResMut<MineRisk>), (ch, mut logi, mut nm): (Res<MineChannels>, ResMut<super::logistics::Logistics>, ResMut<super::navmissions::NavMissions>)) {
    if ops.quiet() { return; }
    let t = clock.tick;
    let seed = clock.seed;
    let mut units: Vec<Mut<Unit>> = q.iter_mut().collect();
    units.sort_by_key(|u| u.id);
    let idx: BTreeMap<UnitId, usize> = units.iter().enumerate().map(|(i, u)| (u.id, i)).collect();
    let o = &mut *ops;
    let draw = |a: u64, b: u64, k: u64| uniform(seed, Stream::Damage, t.0 ^ 0x4D49_4E45, (a << 20) ^ b, k);
    let length_of = |u: &Unit| match u.motion { Motion::Sea(i) => sea.0.get(i as usize).map(|m| m.length).unwrap_or(50.0), _ => 0.0 };

    // 0. Minefields of the scenario (point 3.9: with their ship counter and moored depth).
    let opts = std::mem::take(&mut ms.fields);
    let own = std::mem::take(&mut risk.fields);
    for (k, f) in std::mem::take(&mut o.fields).into_iter().enumerate() {
        let (count, moored) = opts.get(k).copied().unwrap_or((0, 0.0));
        let own_risk = own.get(k).copied().unwrap_or(false);
        let band = models.0.get(f.weapon as usize).map(|m| (m.range_min[0], m.range_min[1].max(m.range_min[0]))).unwrap_or((0.0, f64::INFINITY));
        // A moored mine needs water below its case, not a floor at the depth of a ground mine.
        let band = if moored > 0.0 { (moored + 5.0, 500.0) } else { band };
        for mid in lay_field(o, &ac, &epoch, seed, t, f, band, &ch) {
            if count > 1 { ms.counters.insert(mid, (count, 0, u32::MAX)); }
            if moored > 0.0 { ms.moored.insert(mid, moored); }
            if own_risk { risk.mines.insert(mid); }
        }
    }

    // 1. Laying.
    let lays: Vec<(UnitId, Lay)> = o.lays.iter().map(|(k, v)| (*k, *v)).collect();
    for (uid, mut lay) in lays {
        let Some(&i) = idx.get(&uid) else { o.lays.remove(&uid); continue };
        if !units[i].alive { o.lays.remove(&uid); continue; }
        let Some(l) = arsenals.0.get(&uid).and_then(|a| a.launchers.get(lay.launcher as usize)).copied() else { o.lays.remove(&uid); continue };
        let Some(m) = models.0.get(l.weapon as usize).filter(|m| m.kind == WeaponKind::Mine) else { o.lays.remove(&uid); continue };
        let stock = l.ready + l.reserve + arsenals.0.get(&uid).map(|a| a.stores.iter().filter(|s| s.weapon == l.weapon).map(|s| s.count).sum::<u32>()).unwrap_or(0);
        let u = &mut units[i];
        if lay.left == 0 || stock == 0 {
            o.lays.remove(&uid);
            u.task = Task::Idle;
            continue;
        }
        let sub = sense::domain_of(u) == SUBSURFACE;
        let limit = match u.motion { Motion::Air(_) => f64::INFINITY, _ if sub => m.cep[0].max(0.5), _ => m.speed.max(0.5) };
        let d = super::motion::distance(u.lat, u.lon, lay.lat, lay.lon);
        if d <= lay.radius {
            // Drop a mine every MINE_SPACING metres where the floor suits it.
            // Requirement F-30: a minelaying mission sets its own spacing.
            let spacing = nm.layers.get(&uid).map_or(MINE_SPACING, |x| x.1);
            let far = lay.last.is_none_or(|(a, b)| super::motion::distance(u.lat, u.lon, a, b) >= spacing);
            // Point 25.3: nothing is dropped inside a channel of the layer's side.
            let lane = !ch.0.is_empty() && ch.in_lane(u.side, u.lat, u.lon);
            if far && !lane && let Some(water) = water_depth(&ac, &epoch, t, u.lat, u.lon) && water >= m.range_min[0] && water <= m.range_min[1].max(m.range_min[0]) {
                let armed = Tick(t.0 + (ARM_DELAY_S / TICK_S) as u64);
                let mid = o.add_mine(u.side, l.weapon, u.lat, u.lon, water, armed, uid);
                if let Some(a) = arsenals.0.get_mut(&uid) {
                    let ln = &mut a.launchers[lay.launcher as usize];
                    if ln.ready > 0 { ln.ready -= 1; } else if ln.reserve > 0 { ln.reserve -= 1; }
                    else if let Some(s) = a.stores.iter_mut().find(|s| s.weapon == l.weapon && s.count > 0) { s.count -= 1; }
                }
                lay.left -= 1;
                lay.last = Some((u.lat, u.lon));
                log.push(Event::MineLaid { t, unit: uid, mine: mid });
                if let Some(&(mission, _)) = nm.layers.get(&uid) { *nm.laid.entry(mission).or_insert(0) += 1; }
            }
            // Next leg inside the zone when the current one is done.
            let arrived = match u.task { Task::Goto { lat, lon, .. } => super::motion::distance(u.lat, u.lon, lat, lon) < 2.0 * MINE_SPACING, _ => true };
            if arrived {
                lay.legs += 1;
                let a = 2.0 * math::PI * draw(u64::from(uid.0), u64::from(lay.legs), 1);
                let r = lay.radius * 0.85 * math::sqrt(draw(u64::from(uid.0), u64::from(lay.legs), 2));
                let (la, lo) = super::motion::destination(lay.lat, lay.lon, a, r);
                u.task = Task::Goto { lat: la, lon: lo, speed: limit.min(u.max_speed) };
                u.cmd_spd = limit.min(u.max_speed);
            }
        } else if !matches!(u.task, Task::Goto { lat, lon, .. } if lat == lay.lat && lon == lay.lon) {
            u.task = Task::Goto { lat: lay.lat, lon: lay.lon, speed: u.max_speed };
            u.cmd_spd = u.max_speed;
        }
        if let Task::Goto { speed, .. } = &mut u.task && d <= lay.radius * 1.2 { *speed = speed.min(limit); }
        if let Some(x) = o.lays.get_mut(&uid) { *x = lay; }
    }

    // 2. Mines fire under the ships and submarines of other sides (and of their own side for the
    // mines of a field with `own_risk`, point 3.9).
    if !o.mines.is_empty() {
        let mut fired: Vec<u32> = Vec::new();
        for (mid, mine) in &o.mines {
            if t < mine.armed { continue; }
            let Some(m) = models.0.get(mine.weapon as usize) else { continue };
            let reach = actuation_radius(m.explosive, 3.0 * REF_LENGTH, 1.4 * REF_SPEED, false);
            let mut best: Option<(f64, usize)> = None;
            for (j, u) in units.iter().enumerate() {
                if !u.alive || (u.side == mine.side && !risk.mines.contains(mid)) { continue; }
                let dom = sense::domain_of(u);
                if dom & (SURFACE | SUBSURFACE) == 0 { continue; }
                let dh = super::motion::distance(u.lat, u.lon, mine.lat, mine.lon);
                if dh > reach { continue; }
                // Point 25.3: a unit inside a channel of the mine's side that its side knows.
                if !ch.0.is_empty() && ch.safe(mine.side, u.side, u.lat, u.lon) { continue; }
                let len = length_of(u);
                let keel = if dom == SUBSURFACE { (-u.alt).max(0.0) + 0.05 * len } else { DRAUGHT_RATIO * len };
                // Point 3.9: a moored mine fires when a hull reaching down to its case passes over it.
                let (r, act) = match ms.moored.get(mid) {
                    Some(&case) => {
                        // The hull spans from its top to its keel; the case must lie within it.
                        let (top, bottom) = if dom == SUBSURFACE { let d = (-u.alt).max(0.0); (d - 0.1 * len, d + 0.1 * len) } else { (0.0, keel) };
                        if case > bottom + 1.0 || case < top - 1.0 { continue; }
                        (dh, MOORED_REACH.max(0.06 * len))
                    }
                    None => {
                        let dz = (mine.water - keel).max(0.0);
                        (math::sqrt(dh * dh + dz * dz), actuation_radius(m.explosive, len, u.spd, hunter(&fits, &smodels, u.id)))
                    }
                };
                if r <= act && best.is_none_or(|(b, _)| r < b) { best = Some((r, j)); }
            }
            if let Some((r, j)) = best {
                let u = &units[j];
                // Point 3.9: a ship counter lets the first ships pass (each ship counted once).
                if let Some(c) = ms.counters.get_mut(mid) {
                    if c.2 == u.id.0 { continue; }
                    if c.1 + 1 < c.0 { c.1 += 1; c.2 = u.id.0; continue; }
                }
                let share = keel_damage_share(m.explosive, r);
                fired.push(*mid);
                log.push(Event::MineFired { t, mine: *mid, target: u.id, miss: r });
                log.push(Event::MineBurst { t, mine: *mid, side: mine.side, target: u.id, lat: mine.lat, lon: mine.lon });
                if share > 0.0 {
                    pending.0.push(Hit { target: u.id, radar_hit: false, outcome: Outcome::Impact, explosive: m.explosive * share, hits: 1, rel: 0.5 * math::PI,
                        below: true, damage: m.damage * share, kind: WeaponKind::Mine, miss: r, salt: *mid });
                }
            }
        }
        for mid in fired { o.mines.remove(&mid); ms.counters.remove(&mid); ms.moored.remove(&mid); risk.mines.remove(&mid); }
    }

    // 2 bis. Point 3.9: minehunters streaming their sweeps.
    if !o.mines.is_empty() {
        let sweepers: Vec<usize> = (0..units.len()).filter(|&j| units[j].alive && units[j].spd > HUNT_SPEED && units[j].spd <= SWEEP_SPEED_MAX
            && sense::domain_of(&units[j]) == SURFACE && hunter(&fits, &smodels, units[j].id)).collect();
        for j in sweepers {
            let (uid, side, la, lo) = (units[j].id, units[j].side, units[j].lat, units[j].lon);
            let near: Vec<u32> = o.mines.values().filter(|m| m.side != side && t >= m.armed && super::motion::distance(la, lo, m.lat, m.lon) <= SWEEP_HALF_WIDTH).map(|m| m.id).collect();
            for mid in near {
                let moored = ms.moored.contains_key(&mid);
                let Some(water) = o.mines.get(&mid).map(|m| m.water) else { continue };
                if !moored && water > SWEEP_WATER_MAX { continue; }
                let p = if moored { SWEEP_CUT_P } else { SWEEP_FIRE_P };
                if draw(u64::from(uid.0), u64::from(mid), 5) >= p { continue; }
                if !moored && let Some(c) = ms.counters.get_mut(&mid) {
                    if c.2 == uid.0 { continue; }
                    if c.1 + 1 < c.0 { c.1 += 1; c.2 = uid.0; continue; }
                }
                o.mines.remove(&mid);
                ms.counters.remove(&mid);
                ms.moored.remove(&mid);
                o.hunts.retain(|_, h| h.0 != mid);
                log.push(Event::MineCleared { t, unit: uid, mine: mid });
            }
        }
    }

    // 2 ter. Point 24.28: side-scan survey by unmanned underwater vehicles.
    if !o.mines.is_empty() {
        for u in units.iter() {
            let Some(sonar) = side_scan(&fits, &smodels, u.id) else { continue };
            for mid in side_scan_pass(seed, t, u, &sonar, &o.mines, &ms.moored) {
                if let Some(m) = o.mines.get_mut(&mid) {
                    m.known |= 1 << u.side;
                    log.push(Event::MineDetected { t, unit: u.id, mine: mid });
                }
            }
        }
    }

    // 3. Minehunters find and neutralise mines.
    if !o.mines.is_empty() {
        let hunters: Vec<usize> = (0..units.len()).filter(|&j| units[j].alive && hunter(&fits, &smodels, units[j].id)).collect();
        for j in hunters {
            let u = &units[j];
            let (uid, side) = (u.id, u.side);
            if u.spd <= HUNT_SPEED {
                let near: Vec<u32> = o.mines.values().filter(|m| m.side != side && m.known & (1 << side) == 0
                    && super::motion::distance(u.lat, u.lon, m.lat, m.lon) <= HUNT_RANGE).map(|m| m.id).collect();
                for mid in near {
                    if draw(u64::from(uid.0), u64::from(mid), 3) < HUNT_P && let Some(m) = o.mines.get_mut(&mid) { m.known |= 1 << side; }
                }
            }
            match o.hunts.get(&uid).copied() {
                Some((mid, until)) => {
                    let still = o.mines.get(&mid).is_some_and(|m| super::motion::distance(u.lat, u.lon, m.lat, m.lon) <= NEUTRALISE_RANGE) && u.spd <= HUNT_SPEED;
                    if !still { o.hunts.remove(&uid); }
                    else if t >= until {
                        o.mines.remove(&mid);
                        ms.counters.remove(&mid);
                        ms.moored.remove(&mid);
                        o.hunts.remove(&uid);
                        log.push(Event::MineCleared { t, unit: uid, mine: mid });
                    }
                }
                None if u.spd <= HUNT_SPEED => {
                    let taken: Vec<u32> = o.hunts.values().map(|h| h.0).collect();
                    let next = o.mines.values().filter(|m| m.side != side && m.known & (1 << side) != 0 && !taken.contains(&m.id))
                        .map(|m| (super::motion::distance(u.lat, u.lon, m.lat, m.lon), m.id)).filter(|(d, _)| *d <= NEUTRALISE_RANGE)
                        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                    if let Some((_, mid)) = next { o.hunts.insert(uid, (mid, Tick(t.0 + (NEUTRALISE_S / TICK_S) as u64))); }
                }
                None => {}
            }
        }
    }

    // 4. Replenishment at sea.
    let ras: Vec<(UnitId, Ras)> = o.ras.iter().map(|(k, v)| (*k, *v)).collect();
    // Lot M30a (point 27.13): one receiver per rig: the first receiver of a tanker (in id order)
    // takes station to starboard, the second to port, the others wait in line astern.
    let mut per_tanker: BTreeMap<UnitId, usize> = BTreeMap::new();
    let ranks: BTreeMap<UnitId, usize> = ras.iter().filter(|(u, r)| idx.get(u).is_some_and(|&i| units[i].alive)
        && idx.get(&r.tanker).is_some_and(|&k| units[k].alive)).map(|(u, r)| {
        let n = per_tanker.entry(r.tanker).or_insert(0);
        *n += 1;
        (*u, *n - 1)
    }).collect();
    for (uid, mut r) in ras {
        let (Some(&i), Some(&k)) = (idx.get(&uid), idx.get(&r.tanker)) else { o.ras.remove(&uid); continue };
        // Registry 26.18: a supply ship carries fuel, munitions (`Logistics::freight`), or both.
        let fuel_aboard = o.cargo.get(&r.tanker).is_some_and(|c| *c > 0.0);
        let stores_aboard = logi.freight.get(&r.tanker).is_some_and(|f| f.values().any(|n| *n > 0));
        if !units[i].alive || !units[k].alive || (!fuel_aboard && !stores_aboard) { o.ras.remove(&uid); continue; }
        let (tl, tn, th, ts) = (units[k].lat, units[k].lon, units[k].hdg, units[k].spd);
        let fuel_max = match units[i].motion { Motion::Sea(m) => sea.0.get(m as usize).map(|s| s.fuel_max).unwrap_or(0.0), _ => 0.0 };
        let u = &mut units[i];
        // Station abeam to starboard (port for the second receiver, in line astern for the
        // others); steer on a point of the station line well ahead, and close the along-track
        // gap by speed.
        let rank = ranks.get(&uid).copied().unwrap_or(0);
        let (sl, sn) = match rank {
            0 => super::motion::destination(tl, tn, th + 0.5 * math::PI, RAS_ABEAM),
            1 => super::motion::destination(tl, tn, th - 0.5 * math::PI, RAS_ABEAM),
            k => super::motion::destination(tl, tn, th + math::PI, RAS_ASTERN * (k - 1) as f64),
        };
        let d = if rank < RAS_RIGS { super::motion::distance(u.lat, u.lon, tl, tn) } else { f64::INFINITY };
        let (gap, brg) = super::motion::distance_bearing(u.lat, u.lon, sl, sn);
        let along = gap * math::cos(brg - th);
        // Point 26.18: a tanker (nearly) stopped is joined on its station point itself, from
        // ahead as from astern (the ship's model slows down on the approach); the station line
        // ahead and the speed matching only make sense under way.
        let stopped = ts < RAS_UNDER_WAY;
        let speed = if gap > 1500.0 || stopped { u.max_speed } else { (ts + along / 30.0).clamp(0.0, u.max_speed) };
        let (gl, gn) = if gap > 1500.0 || stopped { (sl, sn) } else { super::motion::destination(sl, sn, th, 3000.0) };
        u.task = Task::Goto { lat: gl, lon: gn, speed };
        u.cmd_spd = speed;
        r.alongside = d <= RAS_DISTANCE && ts <= RAS_SPEED_MAX;
        if r.alongside {
            let mut fuel_done = true;
            if let Some(cargo) = o.cargo.get_mut(&r.tanker).filter(|c| **c > 0.0) {
                let take = RAS_RATE.min(*cargo).min((fuel_max - u.fuel).max(0.0));
                u.fuel += take;
                *cargo -= take;
                r.received += take;
                fuel_done = take <= 0.0 || u.fuel >= fuel_max - 1.0;
            }
            // Registry 26.18: munitions, launcher by launcher, for the launchers of a weapon the
            // supply ship carries (compatible ships: same weapon; surface receivers only).
            let mut stores_done = true;
            if stores_aboard && sense::domain_of(u) == SURFACE
                && let Some(a) = arsenals.0.get_mut(&uid) && let Some(freight) = logi.freight.get(&r.tanker) {
                let need = a.launchers.iter().enumerate().find(|(_, l)| l.capacity > l.ready && freight.get(&l.weapon).is_some_and(|n| *n > 0))
                    .map(|(j, l)| (j, l.weapon, (l.capacity - l.ready).min(freight[&l.weapon])));
                if let Some((j, w, n)) = need {
                    stores_done = false;
                    // The load of a launcher crosses in one go, every `ras_load_s` seconds of the
                    // simulation clock (stateless: same schedule after a load).
                    let mass = logi.masses.get(&w).copied().unwrap_or(super::logistics::UNKNOWN_MASS);
                    let period = ras_load_s(mass, n);
                    if (t.0 / 100).is_multiple_of(period) {
                        a.launchers[j].ready += n;
                        if let Some(c) = logi.freight.get_mut(&r.tanker).and_then(|f| f.get_mut(&w)) { *c -= n; }
                        log.push(Event::Rearmed { t, unit: uid, tanker: r.tanker, weapon: w, rounds: n });
                    }
                }
            }
            if fuel_done && stores_done {
                if r.received > 0.0 || !stores_aboard { log.push(Event::Replenished { t, unit: uid, tanker: r.tanker, kg: r.received }); }
                o.ras.remove(&uid);
                // Keeps the tanker's course and speed.
                let (gl, gn) = super::motion::destination(u.lat, u.lon, th, 50_000.0);
                u.task = Task::Goto { lat: gl, lon: gn, speed: ts };
                u.cmd_spd = ts;
                continue;
            }
        }
        if let Some(x) = o.ras.get_mut(&uid) { *x = r; }
    }

    // 5. Dips: stop and come down over the point.
    let dips: Vec<(UnitId, (f64, f64))> = o.dips.iter().map(|(k, v)| (*k, *v)).collect();
    for (uid, (la, lo)) in dips {
        let Some(&i) = idx.get(&uid) else { o.dips.remove(&uid); continue };
        let u = &mut units[i];
        // Lot M30a (point 27.12): a helicopter on the ground keeps its dip until it takes off.
        let grounded = matches!(u.task, Task::Grounded { .. });
        if !u.alive || (sense::domain_of(u) != AIR && !grounded) { o.dips.remove(&uid); continue; }
        match u.task {
            Task::Grounded { .. } => {}
            Task::Goto { lat, lon, .. } if lat == la && lon == lo => {
                if super::motion::distance(u.lat, u.lon, la, lo) <= DIP_ARRIVE {
                    u.task = Task::Idle;
                    u.cmd_spd = 0.0;
                    u.cmd_alt = DIP_ALT;
                }
            }
            Task::Idle => { u.cmd_spd = 0.0; u.cmd_alt = DIP_ALT; }
            // Another order took the helicopter elsewhere.
            _ => { o.dips.remove(&uid); }
        }
    }
}

impl super::Engine {
    /// Naval operations state (mines, laying, cargo, replenishments, dips).
    pub fn naval_ops(&self) -> &NavalOps { self.world.resource::<NavalOps>() }
    /// Give a ship a fuel cargo for the others (kg), from the base (lot M12).
    pub fn set_cargo(&mut self, ship: UnitId, kg: f64) -> Result<(), String> {
        if self.unit(ship).is_none() { return Err(format!("unit {} unknown", ship.0)); }
        if kg > 0.0 { self.world.resource_mut::<NavalOps>().cargo.insert(ship, kg); }
        Ok(())
    }
    /// Registry 26.18: munitions a supply ship carries for the others (weapon → rounds), handed
    /// over by replenishment at sea; kept as its freight (`Logistics::freight`), lost if it sinks.
    pub fn set_supply(&mut self, ship: UnitId, items: BTreeMap<u32, u32>) -> Result<(), String> {
        let s = self.unit(ship).ok_or_else(|| format!("unit {} unknown", ship.0))?;
        if !matches!(s.motion, Motion::Sea(_)) { return Err(format!("unit {} is not a ship", ship.0)); }
        let items: BTreeMap<u32, u32> = items.into_iter().filter(|(_, n)| *n > 0).collect();
        if !items.is_empty() { self.world.resource_mut::<super::logistics::Logistics>().freight.insert(ship, items); }
        Ok(())
    }
    /// Lay a minefield before the start (scenario, lot M11): `count` mines of weapon model `weapon`
    /// of side `side`, drawn in a circle (centre in radians, radius m) where the sea floor suits the
    /// mine, already armed. They are laid at the first second, once the ocean data is attached.
    pub fn add_minefield(&mut self, side: u8, weapon: u32, lat: f64, lon: f64, radius: f64, count: u32) -> Result<(), String> {
        let m = self.world.resource::<WeaponModels>().0.get(weapon as usize).cloned().ok_or("unknown weapon")?;
        if m.kind != WeaponKind::Mine { return Err(format!("{} is not a mine", m.name)); }
        self.world.resource_mut::<NavalOps>().fields.push(Field { side, weapon, lat, lon, radius: radius.max(100.0), count });
        self.world.resource_mut::<MineSettings>().fields.push((0, 0.0));
        self.world.resource_mut::<MineRisk>().fields.push(false);
        Ok(())
    }
    /// Point 3.9 (rest): the mines of the last minefield added are dangerous to their own side too.
    pub fn set_minefield_own_risk(&mut self, on: bool) {
        if let Some(x) = self.world.resource_mut::<MineRisk>().fields.last_mut() { *x = on; }
    }
    /// Point 3.9 (rest): mines dangerous to their own side.
    pub fn mine_risk(&self) -> &MineRisk { self.world.resource::<MineRisk>() }
    /// Point 3.9: the last minefield added fires at the `ships`-th ship (1 or less: the first),
    /// and is moored with its case `moored` metres under the surface (0: a ground mine).
    pub fn set_minefield_options(&mut self, ships: u8, moored: f64) {
        if let Some(x) = self.world.resource_mut::<MineSettings>().fields.last_mut() { *x = (ships, moored.max(0.0)); }
    }
    /// Point 3.9: ship counters and moored mines.
    pub fn mine_settings(&self) -> &MineSettings { self.world.resource::<MineSettings>() }
    /// Point 25.3: declare a channel of `side` through its minefields: polyline (radians, at
    /// least two points), full width (m, 50 to 5 000), other sides that know it (bit per side).
    pub fn add_mine_channel(&mut self, side: u8, points: Vec<(f64, f64)>, width: f64, known: u32) -> Result<(), String> {
        if points.len() < 2 { return Err("channel: at least two points".into()); }
        if !(50.0..=5000.0).contains(&width) { return Err(format!("channel: width {width} m (50 to 5000)")); }
        if side > 31 { return Err(format!("channel: side {side}")); }
        self.world.resource_mut::<MineChannels>().0.push(Channel { side, points, width, known: known | 1 << side });
        Ok(())
    }
    /// Point 25.3: the channels declared.
    pub fn mine_channels(&self) -> &MineChannels { self.world.resource::<MineChannels>() }
}

/// Lay a minefield of the scenario: mines drawn in the circle where the floor suits the mine.
#[allow(clippy::too_many_arguments)]
fn lay_field(o: &mut NavalOps, ac: &Acoustics, epoch: &Epoch, seed: u64, t: Tick, f: Field, band: (f64, f64), ch: &MineChannels) -> Vec<u32> {
    let mut ids = Vec::new();
    let mut placed = 0u32;
    let mut k = 0u64;
    while placed < f.count && k < u64::from(f.count) * 20 {
        let salt = u64::from(f.weapon) << 32 | u64::from(f.side) << 24 | k;
        let a = 2.0 * math::PI * uniform(seed, Stream::Damage, 0x4D46, salt, 1);
        let r = f.radius * math::sqrt(uniform(seed, Stream::Damage, 0x4D46, salt, 2));
        k += 1;
        let (la, lo) = super::motion::destination(f.lat, f.lon, a, r);
        let Some(w) = water_depth(ac, epoch, t, la, lo) else { continue };
        if w < band.0 || w > band.1 { continue; }
        // Point 25.3: the channels of the field's side stay clear.
        if !ch.0.is_empty() && ch.in_lane(f.side, la, lo) { continue; }
        ids.push(o.add_mine(f.side, f.weapon, la, lo, w, t, UnitId(u32::MAX)));
        placed += 1;
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_bottom_mine_fires_under_a_frigate_and_spares_a_minehunter() {
        // MDM-1: 1 120 kg TNT. Frigate 130 m at 10 kn: about 56 m.
        let frigate = actuation_radius(1120.0, 130.0, REF_SPEED, false);
        assert!((frigate - 55.8).abs() < 0.5, "{frigate}");
        // In 30 m of water under a 5.9 m draught, the frigate fires it within ~50 m horizontally.
        let dz: f64 = 30.0 - DRAUGHT_RATIO * 130.0;
        assert!(dz < frigate);
        // Keel shock factor at the actuation: about 0.6, two thirds of the charge's damage.
        let share = keel_damage_share(1120.0, frigate);
        assert!(share > 0.5 && share < 0.65, "{share}");
        // A 58 m minehunter at 4 kn: under 10 m, the mine at 30 m depth stays silent.
        let mcm = actuation_radius(1120.0, 58.5, 2.06, true);
        assert!(mcm < 10.0, "{mcm}");
        // Far: nothing.
        assert_eq!(keel_damage_share(1120.0, 400.0), 0.0);
    }
}
