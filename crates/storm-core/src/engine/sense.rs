//! Detection and the tactical picture of each side (lot P4.2).
//!
//! - A unit carries sensors (`Fit`): an index into the engine's sensor models and an on/off
//!   state (emission control, lot P4.8). Each sensor scans with its own period; the scans of
//!   the different sensors are spread over the seconds by a phase taken from the unit and slot.
//! - Once a second, every sensor due looks at the targets of the other sides within its range
//!   (spatial grid, domain filter, horizon). The physics of each kind (radar, ESM, optics,
//!   sonar) gives a single-scan probability of detection (P4.3 to P4.6); the draw is a
//!   counter-based random number of (seed, tick, sensor, target), so the outcome does not depend
//!   on the order of evaluation or on the number of threads.
//! - A detection is a noisy measurement: a position fix (radar, active sonar, optics) or a bearing
//!   alone (ESM, passive sonar). The side's picture is built from those only (module `fusion`,
//!   lot P4.7): association by gated nearest neighbour, filtering, target motion analysis of the
//!   bearings. Tracks age and are dropped when no sensor has seen them for a while.
//!
//! Everything here is part of the saved image and of the fingerprint.

use super::{Clock, Motion, Unit, UnitId};
use crate::math::{self, R_EARTH};
use crate::rng::{uniform, Stream};
use crate::time::{Tick, TICK_S};
use bevy_ecs::prelude::*;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Kind of sensor, which decides the physics and what the detection tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SensorKind { Radar, Esm, Visual, Infrared, SonarPassive, SonarActive,
    /// Mine-hunting sonar (lot M11): it looks for mines only (`navalops`), never for units.
    MineHunting,
    /// Side-scan sonar of an unmanned underwater vehicle (point 24.28): it images the seabed on
    /// both beams and finds the mines lying there (`navalops`), never units. Range per side in
    /// `range_max`, horizontal beamwidth in `accuracy_angle` (`crate::uuv::SideScan`).
    SideScan }

impl SensorKind {
    /// Bit of this kind in `Track::by`.
    pub fn bit(self) -> u8 { 1 << (self as u8) }
    /// The sensor radiates (seen by ESM or an intercept receiver, silenced by EMCON).
    pub fn emits(self) -> bool { matches!(self, SensorKind::Radar | SensorKind::SonarActive) }
}

/// Emission control state of a unit (lot P4.8): what it lets radiate. Passive sensors always
/// listen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Emcon {
    /// Nothing radiates.
    Silent,
    /// Navigation radars only (short-range surface radars).
    Navigation,
    /// All radars, active sonars off: the usual watch of a ship, an aircraft or a SAM site.
    Radars,
    /// Everything, active sonars included.
    Active,
}

impl Emcon {
    /// Dictionary key of the posture's name (`storm_scenario::i18n`).
    pub fn label(self) -> &'static str {
        match self { Emcon::Silent => "emcon.silent", Emcon::Navigation => "emcon.navigation", Emcon::Radars => "emcon.radars", Emcon::Active => "emcon.active" }
    }
    /// Parse a scenario or interface keyword (French or English).
    pub fn parse(s: &str) -> Option<Emcon> {
        match s.to_lowercase().as_str() {
            "silence" | "silent" => Some(Emcon::Silent),
            "navigation" | "nav" => Some(Emcon::Navigation),
            "radars" | "radar" | "veille" => Some(Emcon::Radars),
            "actif" | "tout actif" | "active" | "all" => Some(Emcon::Active),
            _ => None,
        }
    }
}

/// A navigation radar: a surface radar of short range (60 km or less), unable to see aircraft.
pub fn is_navigation_radar(m: &SensorModel) -> bool { m.kind == SensorKind::Radar && m.domains & AIR == 0 && m.range_max <= 60_000.0 }

/// Whether a sensor works under an emission state.
pub fn emcon_allows(m: &SensorModel, level: Emcon) -> bool {
    if !m.kind.emits() { return true; }
    match level {
        Emcon::Silent => false,
        Emcon::Navigation => is_navigation_radar(m),
        Emcon::Radars => m.kind != SensorKind::SonarActive,
        Emcon::Active => true,
    }
}

/// Emission postures set on a side, a mission or a formation (lot P9.5): applied to the units of
/// the level when set, and to a unit that joins the mission later. The nearest level counts
/// (formation, then mission, then side); a unit set one by one keeps its own until the next change.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LevelEmcon {
    pub sides: BTreeMap<u8, Emcon>,
    pub missions: BTreeMap<u32, Emcon>,
    pub formations: BTreeMap<u32, Emcon>,
}

impl LevelEmcon {
    pub fn is_empty(&self) -> bool { self.sides.is_empty() && self.missions.is_empty() && self.formations.is_empty() }
}

/// Emission state that matches what a unit's sensors do now (the highest level reached).
pub fn emcon_of(fits: &[Fit], models: &[SensorModel]) -> Emcon {
    let on: Vec<&SensorModel> = fits.iter().filter(|f| f.on).filter_map(|f| models.get(f.model as usize)).filter(|m| m.kind.emits()).collect();
    if on.iter().any(|m| m.kind == SensorKind::SonarActive) { Emcon::Active }
    else if on.iter().any(|m| !is_navigation_radar(m)) { Emcon::Radars }
    else if !on.is_empty() { Emcon::Navigation }
    else { Emcon::Silent }
}

/// Target domains a sensor can see (bit set).
pub const AIR: u8 = 1;
pub const SURFACE: u8 = 2;
pub const SUBSURFACE: u8 = 4;
pub const LAND: u8 = 8;
/// Mark in a radar's domains (not a domain of units): it makes synthetic aperture images of the
/// ground, which show vehicles standing still (lot P10.97 bis).
pub const SAR: u8 = 16;
/// A radar makes one SAR image every this many seconds (it maps one patch at a time), ahead of the
/// aircraft (within `SAR_SECTOR` of its heading), out to `SAR_REACH`; a vehicle in the image is
/// weighed with the ground clutter loss of a radar without Doppler processing (templates).
pub const SAR_PERIOD: u64 = 60;
pub const SAR_SECTOR: f64 = 60.0 * math::DEG;
pub const SAR_REACH: f64 = 50_000.0;

/// A sensor type in play. Its physical parameters are added by the tasks of lot P4.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SensorModel {
    pub name: String,
    pub kind: SensorKind,
    /// Domains it can see (AIR | SURFACE …).
    pub domains: u8,
    /// Maximum instrumented range (m).
    pub range_max: f64,
    /// Time for one scan (s), at least 1.
    pub scan: f64,
    /// Range accuracy (m) and angular accuracy (rad), for the error of the position it reports.
    pub accuracy_range: f64,
    pub accuracy_angle: f64,
    /// What it radiates when on (radars, active sonars): seen by ESM (P4.4).
    pub emitter: Option<Emitter>,
    /// ESM: sensitivity (dBm) and whether it identifies the exact emitter.
    pub esm_dbm: f64,
    pub precise_id: bool,
    /// Optics: magnification for detection and for classification (1 = naked eye), P4.5.
    pub zoom: (f64, f64),
    /// Radar performance (P4.3).
    pub radar: Option<RadarPhys>,
    /// Sonar performance (P4.6).
    pub sonar: Option<SonarPhys>,
}

/// Sonar performance (lot P4.6). The imported source gives no directivity index nor recognition differential:
/// they come from templates by sonar type (storm-scenario).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SonarPhys {
    /// Directivity index (dB), recognition differentials passive and active (dB).
    pub di: f64,
    pub rd_passive: f64,
    pub rd_active: f64,
    /// Active source level (dB re 1 µPa at 1 m), 0 for a passive-only sonar.
    pub sl_active: f64,
    /// Noise bands listened to (bits: 1 VLF, 2 LF, 4 MF, 8 HF); active band index.
    pub bands: u8,
    pub active_band: u8,
    /// Depth of a towed, variable-depth or dipping body (m); 0 for a hull sonar.
    pub depth: f64,
    /// Own-ship noise at 5 kn (spectrum level dB), and whether it grows with speed (hull).
    pub self_noise: f64,
    pub hull: bool,
}

/// Radar performance (decision 8 of lot P4, option c): the range at a 50 % chance per scan
/// against 5 m² head-on (published, or imported range times a global factor); the rest is physics.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RadarPhys {
    pub r50_5m2: f64,
    /// Pulse-Doppler (airborne fire-control radars): no sea or ground clutter, but a notch on
    /// targets with almost no radial speed when looking down.
    pub doppler: bool,
    /// Carrier frequency (Hz), for rain attenuation.
    pub frequency: f64,
}

/// Signal-to-noise ratio giving a 50 % chance per scan at a false-alarm probability of 10⁻⁶
/// (Swerling 1: Pd = Pfa^(1/(1+SNR))).
const PFA: f64 = 1e-6;
/// ln(PFA).
const LN_PFA: f64 = -13.815_510_557_964_274;
fn snr50() -> f64 { math::ln(PFA) / math::ln(0.5) - 1.0 }

impl RadarPhys {
    /// Range (m) at a given single-scan probability against a cross-section (m²), free space.
    pub fn range_at(&self, pd: f64, rcs: f64) -> f64 {
        let snr = math::ln(PFA) / math::ln(pd.clamp(1e-6, 0.999_999)) - 1.0;
        self.r50_5m2 * math::sqrt(math::sqrt(snr50() / snr * rcs / 5.0))
    }
}

/// Radial speed (m/s) below which a pulse-Doppler radar looking down loses a target in the clutter notch.
pub const NOTCH: f64 = 25.0;
/// Slowest radial speed a ground moving target mode sees (m/s, lot P10.97): a vehicle at a walking
/// pace, the domain of the dismount modes, stays hidden in the ground clutter (estimate).
pub const GMTI_NOTCH: f64 = 2.0;
/// Lot M30a (point 27.21): loss of the sea-search mode of a pulse-Doppler radar against the same
/// radar's usual clutter processing (dB). Hypothesis H.
pub const SEA_SEARCH_LOSS_DB: f64 = 3.0;

/// A radiating sensor as an ESM receiver sees it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Emitter {
    /// Peak power (W), main-lobe gain (dBi), carrier frequency (Hz).
    pub peak_power: f64,
    pub gain_dbi: f64,
    pub frequency: f64,
    /// Half-width of the sector it scans (rad): π for a rotating antenna; the main lobe only
    /// sweeps a receiver inside that sector.
    pub sector: f64,
}

/// Noise jammer fitted to a unit (lot P5.6): peak power (W), antenna gain (dB), bandwidth
/// (Hz) over which the power is spread.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Jammer { pub power: f64, pub gain_db: f64, pub bandwidth: f64, pub on: bool }

impl Jammer {
    /// Effective radiated power falling in a radar's receiver bandwidth (W).
    pub fn erp_in_band(&self) -> f64 { self.power * math::pow(10.0, self.gain_db / 10.0) * (RADAR_BANDWIDTH / self.bandwidth.max(RADAR_BANDWIDTH)) }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Jammers(pub BTreeMap<UnitId, Vec<Jammer>>);

/// Instantaneous bandwidth of a radar receiver (Hz) and the processing gain of the radar on its
/// own echo (pulse compression, coherent integration) that noise jamming does not share. Imported
/// gives neither: typical values, documented in the P5 fiche.
pub const RADAR_BANDWIDTH: f64 = 1e6;
pub const PROCESSING_GAIN: f64 = 1e3;
/// Half-width of a radar's main lobe for jamming (rad) and its sidelobe level.
const JAM_LOBE: f64 = 2.0 * math::DEG;
const SIDELOBE: f64 = 1e-3;

/// A jammer radiating, as the radars see it.
#[derive(Clone, Copy, Debug)]
pub struct JamSource { pub unit: UnitId, pub side: u8, pub lat: f64, pub lon: f64, pub alt: f64, pub erp: f64 }

/// Active jammers of the alive units, in id order.
pub fn jam_sources<'a>(units: impl Iterator<Item = &'a Unit>, jammers: &Jammers) -> Vec<JamSource> {
    if jammers.0.is_empty() { return Vec::new(); }
    let mut v: Vec<JamSource> = units.filter(|u| u.alive).filter_map(|u| {
        let erp: f64 = jammers.0.get(&u.id)?.iter().filter(|j| j.on).map(Jammer::erp_in_band).sum();
        (erp > 0.0).then_some(JamSource { unit: u.id, side: u.side, lat: u.lat, lon: u.lon, alt: u.alt, erp })
    }).collect();
    v.sort_by_key(|j| j.unit);
    v
}

/// Jamming-to-signal ratio at a radar against a target of cross-section `sigma` at range `r`
/// (lot P5.6): J/S = ERP·G·4π·R⁴ / (Pt·Gt·σ·Rj²·Gp), main lobe when the jammer is the target
/// (self-protection) or within 2° of it, sidelobe −30 dB otherwise (stand-off escort).
pub fn jam_to_signal(em: &Emitter, sigma: f64, s: &Unit, tg: &Unit, r: f64, jam: &[JamSource]) -> f64 {
    if jam.is_empty() { return 0.0; }
    let gt = math::pow(10.0, em.gain_dbi / 10.0);
    let brg_t = bearing(s, tg);
    let mut js = 0.0;
    for j in jam.iter().filter(|j| j.side != s.side) {
        let (rj, g) = if j.unit == tg.id { (r, 1.0) } else {
            let (d, b) = super::motion::distance_bearing(s.lat, s.lon, j.lat, j.lon);
            let dz = j.alt - s.alt;
            if d > horizon(s.alt.max(2.0), j.alt.max(2.0)) { continue; }
            (math::sqrt(d * d + dz * dz), if math::wrap_pi(b - brg_t).abs() <= JAM_LOBE { 1.0 } else { SIDELOBE })
        };
        js += j.erp * g * 4.0 * math::PI * r * r * r * r / (em.peak_power.max(1.0) * gt * sigma.max(1e-4) * (rj * rj).max(1.0) * PROCESSING_GAIN);
    }
    js
}

/// Range (m) at which a radar gets a 50 % chance per scan on a self-protection jammer of ERP in
/// band `erp` and cross-section `sigma`: the burn-through range, from the jamming equation alone
/// (noise neglected), J/S = 1/SNR50.
pub fn burn_through(em: &Emitter, sigma: f64, erp: f64) -> f64 {
    let gt = math::pow(10.0, em.gain_dbi / 10.0);
    math::sqrt(em.peak_power * gt * sigma * PROCESSING_GAIN / (snr50() * erp * 4.0 * math::PI))
}

/// Signatures of a target type by aspect [front, side, rear, top] (lot P4).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Signature {
    /// Radar cross-section, E-M and A-D bands (m²).
    pub rcs: [f64; 4],
    pub rcs_low: [f64; 4],
    /// Daylight clear-air ranges (m): visual and infrared, detection and classification.
    pub visual: [f64; 4],
    pub visual_class: [f64; 4],
    pub ir: [f64; 4],
    pub ir_class: [f64; 4],
    /// Radiated noise by band (dB re 1 µPa at 1 m): VLF, LF, MF, HF.
    pub noise: [[f64; 4]; 4],
    /// Active sonar return by aspect (m², imported: 10·log₁₀ gives the target strength).
    pub sonar_area: [f64; 4],
}

/// Signature types in play and the type of each unit.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Signatures { pub models: Vec<Signature>, pub of: BTreeMap<UnitId, u32> }

/// Value of an aspect table [front, side, rear, top] seen from a sensor: `rel` is the angle (rad)
/// between the target's heading and the direction from the target to the sensor, `elev` the
/// sensor's elevation seen from the target (rad). Linear between front, side and rear; the top
/// blends in with the elevation.
pub fn aspect(a: &[f64; 4], rel: f64, elev: f64) -> f64 {
    let x = math::wrap_pi(rel).abs() / (0.5 * math::PI); // 0 front, 1 side, 2 rear
    let flat = if x <= 1.0 { a[0] + (a[1] - a[0]) * x } else { a[1] + (a[2] - a[1]) * (x - 1.0) };
    let k = math::sin(elev.abs().min(0.5 * math::PI));
    flat + (a[3] - flat) * k * k
}

/// A sensor fitted to a unit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fit { pub model: u32, pub on: bool }

/// Sensor models in play, indexed by `Fit::model`.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SensorModels(pub Vec<SensorModel>);

/// Sensors fitted to each unit.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fits(pub BTreeMap<UnitId, Vec<Fit>>);

/// Classification level of a track (E9 §4): detected (frame only), classified (category),
/// identified (exact type).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Class { Detected, Classified, Identified }

/// What a side believes about one object.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track {
    /// Contact number shown to the player (never the object's id).
    pub contact: u32,
    pub first: Tick,
    pub last: Tick,
    /// Estimated position (rad, m), course (rad) and speed (m/s).
    pub lat: f64,
    pub lon: f64,
    pub alt: f64,
    pub hdg: f64,
    pub spd: f64,
    /// Radius of the position error (m, about 2 sigma).
    pub error: f64,
    pub class: Class,
    /// Domain of the object once classified (bit of AIR, SURFACE…), 0 before.
    pub domain: u8,
    /// Kinds of sensor that saw it at the last scan that did (bits of `SensorKind::bit`).
    pub by: u8,
    pub hits: u32,
    /// Estimated velocity (m/s, north and east).
    pub vn: f64,
    pub ve: f64,
    /// Kalman filter covariance per axis, besides the position variance (`error` = 2 sigma):
    /// position–velocity (m²/s) and velocity (m²/s²).
    pub cpv: f64,
    pub cvv: f64,
    /// Last position fix (radar, active sonar, optics).
    pub fix: Tick,
    /// The position is known (a recent fix or a motion analysis), not only a bearing.
    pub solved: bool,
    /// Domain reported by the sensors (air, surface, subsurface…), used to gate associations.
    pub sensed: u8,
    /// Bearings kept for the motion analysis of a passive track.
    pub bearings: Vec<Bearing>,
    /// Engine bookkeeping only, never shown: the object behind the last measurement associated
    /// (for the platform of an identified track, and to drop the track when it is destroyed).
    pub src: UnitId,
    /// Engine bookkeeping only, never shown (registry 24.39): the objects whose latest
    /// measurement of this side was fused into this contact (a ground radar lumps a column into
    /// one contact). When `src` is destroyed the contact passes to the nearest living one of them
    /// (`fusion::reattach`). At most `COVER_MAX` ids. Not in the serialised track (the layout of
    /// `Pictures` is shared by every save format): saved apart, in `TrackCover` (format 55).
    #[serde(skip)]
    pub covered: BTreeSet<UnitId>,
}

/// Most objects a contact keeps as covered (registry 24.39): a column larger than this keeps the
/// first ones it saw until some of them are destroyed or seen in another contact. Bounds the
/// memory of a track and the work of the fusion step.
pub const COVER_MAX: usize = 32;

/// The covered objects of every contact (registry 24.39, save format 55): side, contact number,
/// set; contacts with an empty set are left out. Saved after the image of the pictures and put
/// back into the tracks at loading; formats 54 and before are read with none (empty sets: a
/// contact then passes on only by the association gate, as before).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrackCover(pub BTreeMap<u8, BTreeMap<u32, BTreeSet<UnitId>>>);

impl TrackCover {
    /// The covered sets of the pictures.
    pub fn of(pics: &Pictures) -> TrackCover {
        TrackCover(pics.0.iter().filter_map(|(side, p)| {
            let m: BTreeMap<u32, BTreeSet<UnitId>> = p.tracks.iter().filter(|(_, tr)| !tr.covered.is_empty()).map(|(c, tr)| (*c, tr.covered.clone())).collect();
            (!m.is_empty()).then_some((*side, m))
        }).collect())
    }
    /// Puts the sets back into the tracks of the pictures (the tracks without one get an empty set).
    pub fn apply(&self, pics: &mut Pictures) {
        for (side, p) in pics.0.iter_mut() {
            let m = self.0.get(side);
            for (c, tr) in p.tracks.iter_mut() { tr.covered = m.and_then(|m| m.get(c)).cloned().unwrap_or_default(); }
        }
    }
}

/// P, 20/12/2026: how long a measured position (radar, optics, fix) keeps a contact located (s).
pub const LOCATED_S: f64 = 30.0;

impl Track {
    /// P, 20/12/2026: the contact's position comes from a measurement less than `LOCATED_S` old,
    /// not from bearings only (motion analysis, or the last bearing at a guessed range): only such
    /// a contact may be shot at with an air-to-air missile, and it is shown as located.
    pub fn located(&self, t: Tick) -> bool { self.solved && self.fix.0 > 0 && (t.0.saturating_sub(self.fix.0) as f64) * crate::time::TICK_S <= LOCATED_S }
    /// What the player is shown as an estimated position: a contact on bearings only, and an air
    /// contact not `located` (P, 20/12/2026: such contacts sat 10 to 20 km off their aircraft).
    pub fn estimated(&self, t: Tick) -> bool { !self.solved || ((if self.domain != 0 { self.domain } else { self.sensed }) == AIR && !self.located(t)) }

    /// A planned target (see `PLANNED_HITS`).
    pub fn planned(&self) -> bool { self.hits >= PLANNED_HITS }
    /// Position fixed within `IFF_FRESH_S` of `t` (iff-v1): an air contact is fixed by a radar, or
    /// by an eye or a camera that would also see it answer or not.
    pub fn by_radar_at(&self, t: Tick) -> bool {
        self.fix.0 > 0 && t.0.saturating_sub(self.fix.0) as f64 * crate::time::TICK_S <= IFF_FRESH_S
    }
}

/// One bearing of a passive sensor: when, from where (rad), the bearing (rad, clockwise from
/// north), its standard deviation (rad), and how many raw bearings it averages.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bearing { pub t: Tick, pub lat: f64, pub lon: f64, pub brg: f64, pub sigma: f64, pub n: u32 }

/// The tactical picture of one side, by contact number. Built from measurements only: the
/// association does not know which object a detection comes from.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Picture { pub tracks: BTreeMap<u32, Track>, pub next_contact: u32 }

impl Picture {
    /// The track whose last measurement came from an object (tests and statistics only: the
    /// side itself does not know).
    pub fn track_of(&self, id: UnitId) -> Option<&Track> { self.tracks.values().find(|t| t.src == id) }
    /// Confirmed contacts (three hits or more): the ones shown to the player; a tentative contact
    /// may be noise or a duplicate and is dropped if not seen again.
    pub fn confirmed(&self) -> impl Iterator<Item = &Track> { self.tracks.values().filter(|t| t.hits >= 3) }
    /// Number of tracks whose last measurement came from an object.
    pub fn tracks_of(&self, id: UnitId) -> usize { self.tracks.values().filter(|t| t.src == id).count() }
}

/// Pictures of every side, by side number.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pictures(pub BTreeMap<u8, Picture>);

/// A track nobody has seen for this long (s) is dropped.
pub const TRACK_DROP_S: f64 = 30.0 * 60.0;
/// Hits given to a planned target (lot P10.105): a fixed installation the side's intelligence
/// located before the start. Such a track never ages out and is known to every unit of the side,
/// without a link; it is dropped only when the installation is destroyed.
pub const PLANNED_HITS: u32 = 1 << 31;
/// Position error of a planned target (m, about 2 sigma): a surveyed fixed site.
pub const PLANNED_ERROR: f64 = 50.0;

/// Domain of a unit as a target; 0 for an aircraft parked at its base (part of the base, not a
/// flying target).
pub fn domain_of(u: &Unit) -> u8 {
    if matches!(u.task, super::Task::Grounded { .. }) { return 0; }
    match u.motion {
        Motion::Air(_) => AIR,
        Motion::Sea(_) => if u.alt < -2.0 { SUBSURFACE } else { SURFACE },
        Motion::Ground(_) => LAND,
        Motion::Kinematic => if u.alt > 50.0 { AIR } else { SURFACE },
    }
}

/// Height above the surface used for horizons (m): altitude, or a mast height for ships and
/// vehicles at the surface.
fn height(u: &Unit, domain: u8) -> f64 {
    match domain { AIR => u.alt.max(10.0), SURFACE => u.alt.max(0.0) + 15.0, LAND => 3.0, SUBSURFACE if at_mast_depth(u) => MAST_HEIGHT, _ => 0.0 }
}

/// Lot M30a (point 27.11): deepest depth (m) at which a submarine can raise its masts (periscope,
/// radar, radar detector, antennas, snorkel); the same limit as its radios (`comms::can_talk`)
/// and the immersion reflex (`subreflex::COMMS_LIMIT`). Hypothesis H to validate.
pub const MAST_DEPTH: f64 = 20.0;
/// Height of a raised mast above the water (m), for horizons and terrain masking. Hypothesis H.
pub const MAST_HEIGHT: f64 = 2.0;
/// True for a submarine shallow enough to raise its masts (and for any unit above the water).
pub fn at_mast_depth(u: &Unit) -> bool { u.alt >= -MAST_DEPTH }
pub(crate) fn height_of(u: &Unit, domain: u8) -> f64 { height(u, domain) }

/// Line-of-sight horizon with standard refraction (4/3 earth), between two heights (m).
pub fn horizon(h1: f64, h2: f64) -> f64 { 4120.0 * (math::sqrt(h1.max(0.0)) + math::sqrt(h2.max(0.0))) }

/// Single-scan probability of detection. Placeholder of lot P4.2, replaced kind by kind by the
/// physics of P4.3 to P4.6: half the maximum range gives certainty, the maximum range one chance
/// in ten, a fourth-power fall-off between.
fn p_detect(m: &SensorModel, r: f64) -> f64 {
    let x = r / m.range_max.max(1.0);
    if x <= 0.5 { 1.0 } else if x >= 1.0 { 0.0 } else { 1.0 / (1.0 + 9.0 * math::sq(math::sq((x - 0.5) / 0.5))) }
}

/// Weather and time for the optics.
struct Light<'a> { weather: &'a crate::weather::Weather, tick: Tick }

/// Bearing (rad) from `a` to `b` on a local flat earth (sensor ranges).
fn bearing(a: &Unit, b: &Unit) -> f64 {
    math::atan2(math::wrap_pi(b.lon - a.lon) * math::cos(0.5 * (a.lat + b.lat)), b.lat - a.lat)
}

/// Infrared detection range of an aircraft on afterburner, relative to military power: about
/// 2.85 (OLS-35 against an F-16-type target from the rear: 85 to 100 km on afterburner, 30 to
/// 35 km at maximum dry power, www1.ru, 14/09/2024). The afterburning plume radiates about eight
/// times as much in the 3-5 µm band.
pub const IR_AFTERBURNER: f64 = 2.85;

/// Physical infrared model of an aircraft (lot P10.73, decision 1b of P10.2): the reference ranges
/// of the base hold at military power and Mach 0.8 at sea level; the engine scales them by the
/// square root of the radiant intensity in the 3–5 µm band (point source), summed over two parts:
/// - hot parts and plume, at a temperature that rises with the power setting, from
///   `IR_T_IDLE` to `IR_T_MIL` at maximum dry power (1 200 K, the cap of Antonakis, Nikolaidis and
///   Pilidis, Journal of Aircraft 56-6, 2019) and `IR_T_AB` on afterburner, the plume then larger
///   (area factor calibrated so that the rear range grows by `IR_AFTERBURNER`, the published
///   OLS-35 figure); the power setting is taken as (speed / top dry speed)², drag growing as the
///   square of the speed;
/// - the skin, at the recovery temperature T∞ (1 + 0.164 M²) (same source), T∞ from the
///   standard atmosphere.
///
/// The share of the hot parts in the reference intensity goes from `IR_HOT_FRONT` (seen from
/// ahead, inlets and skin) to `IR_HOT_REAR` (from behind). Band radiances by Planck's law.
/// Templates to be sourced: idle temperature, the two shares.
pub const IR_T_IDLE: f64 = 750.0;
pub const IR_T_MIL: f64 = 1200.0;
pub const IR_T_AB: f64 = 1900.0;
pub const IR_HOT_FRONT: f64 = 0.3;
pub const IR_HOT_REAR: f64 = 0.9;

/// Ships (lot P10.80): exhaust gas at the funnel from 420 K at idle to 650 K at full power (diesel
/// and gas-turbine exhausts of 150 to 380 °C), power as the cube of the speed fraction (propeller
/// law). Half of the reference intensity comes from the funnel and its plume, half from the hull
/// at ambient temperature. The base ranges hold at `IR_SEA_P_REF` of full power (about 60 % of the
/// top speed, a cruise). A submarine below the surface shows no exhaust.
pub const IR_SEA_T_IDLE: f64 = 420.0;
pub const IR_SEA_T_MAX: f64 = 650.0;
pub const IR_SEA_HOT: f64 = 0.5;
pub const IR_SEA_P_REF: f64 = 0.2;
/// Ground vehicles (lot P10.80): engine deck and exhaust from 450 K at idle to 750 K at full load,
/// load as the speed fraction; share of the hot parts from 0.2 seen from ahead to 0.6 from behind
/// (engine at the rear on most vehicles). The base ranges (1.3 x the visual ones) hold at half
/// load, a road march.
pub const IR_GND_T_IDLE: f64 = 450.0;
pub const IR_GND_T_MAX: f64 = 750.0;
pub const IR_GND_HOT_FRONT: f64 = 0.2;
pub const IR_GND_HOT_REAR: f64 = 0.6;
pub const IR_GND_P_REF: f64 = 0.5;

/// Radiance of a black body in the 3–5 µm band (W m⁻² sr⁻¹), Planck's law by Simpson's rule.
pub fn band_radiance(t: f64) -> f64 {
    const H: f64 = 6.626_070_15e-34;
    const C: f64 = 2.997_924_58e8;
    const K: f64 = 1.380_649e-23;
    if t <= 0.0 { return 0.0; }
    let (a, b, n) = (3.0e-6, 5.0e-6, 40usize);
    let f = |l: f64| 2.0 * H * C * C / math::pow(l, 5.0) / (math::exp(H * C / (l * K * t)) - 1.0);
    let step = (b - a) / n as f64;
    let mut sum = f(a) + f(b);
    for i in 1..n { sum += f(a + i as f64 * step) * if i % 2 == 1 { 4.0 } else { 2.0 }; }
    sum * step / 3.0
}

/// Band radiance tabulated every kelvin from 0 to 2 500 K (computed once, pure function of the
/// temperature: the same on every machine), linear between two kelvins; and the constants of
/// `ir_factor` derived from it.
struct IrTable { l: Vec<f64>, l_mil: f64, ab_area: f64, skin_ref: f64 }
fn ir_table() -> &'static IrTable {
    static T: std::sync::OnceLock<IrTable> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let l: Vec<f64> = (0..=2500).map(|k| band_radiance(k as f64)).collect();
        let l_mil = band_radiance(IR_T_MIL);
        let ab_area = (math::sq(IR_AFTERBURNER) - (1.0 - IR_HOT_REAR)) / IR_HOT_REAR / (band_radiance(IR_T_AB) / l_mil);
        IrTable { l, l_mil, ab_area, skin_ref: band_radiance(288.15 * (1.0 + 0.164 * 0.64)) }
    })
}
fn band_radiance_fast(t: f64) -> f64 {
    let tb = &ir_table().l;
    let x = t.clamp(0.0, 2499.999);
    let i = x as usize;
    let f = x - i as f64;
    tb[i] + (tb[i + 1] - tb[i]) * f
}

/// Standard-atmosphere temperature (K) at altitude `h` (m).
fn isa_temp(h: f64) -> f64 { (288.15 - 0.0065 * h.clamp(0.0, 11_000.0)).max(216.65) }

/// Factor on the infrared ranges of an aircraft, a ship or a ground vehicle in its present state,
/// seen at angle `rel` from its nose (0: from ahead). 1 for anything else.
pub fn ir_factor(u: &Unit, air: &[crate::flight::AirModel], rel: f64, afterburner: bool) -> f64 {
    match u.motion {
        super::Motion::Sea(_) => return ir_factor_sea(u),
        super::Motion::Ground(_) => return ir_factor_ground(u, rel),
        _ => {}
    }
    let super::Motion::Air(i) = u.motion else { return 1.0 };
    let Some(m) = air.get(i as usize) else { return 1.0 };
    let tab = ir_table();
    let t_hot = if afterburner { IR_T_AB } else {
        let p = math::sq(u.spd / m.v_mil(u.alt).max(1.0)).clamp(0.0, 1.0);
        IR_T_IDLE + (IR_T_MIL - IR_T_IDLE) * p
    };
    // Plume area on afterburner (tab.ab_area): the rear range is IR_AFTERBURNER times the dry one.
    let hot = band_radiance_fast(t_hot) / tab.l_mil * if afterburner { tab.ab_area } else { 1.0 };
    let ta = isa_temp(u.alt);
    let mach = u.spd / math::sqrt(1.4 * 287.05 * ta);
    let skin = band_radiance_fast(ta * (1.0 + 0.164 * mach * mach)) / tab.skin_ref;
    let w = IR_HOT_FRONT + (IR_HOT_REAR - IR_HOT_FRONT) * 0.5 * (1.0 - math::cos(rel));
    math::sqrt(w * hot + (1.0 - w) * skin)
}

/// Infrared factor of a ship (lot P10.80): sqrt(w L(T) / L(T_ref) + 1 - w), T the funnel
/// temperature at the present power.
fn ir_factor_sea(u: &Unit) -> f64 {
    let t = |p: f64| IR_SEA_T_IDLE + (IR_SEA_T_MAX - IR_SEA_T_IDLE) * p;
    if u.alt < -1.0 { return math::sqrt(1.0 - IR_SEA_HOT); }
    let p = (u.spd / u.max_speed.max(1.0)).clamp(0.0, 1.0);
    let hot = band_radiance_fast(t(p * p * p)) / band_radiance_fast(t(IR_SEA_P_REF));
    math::sqrt(IR_SEA_HOT * hot + 1.0 - IR_SEA_HOT)
}

/// Infrared factor of a ground vehicle (lot P10.80), seen at angle `rel` from its front.
fn ir_factor_ground(u: &Unit, rel: f64) -> f64 {
    let t = |p: f64| IR_GND_T_IDLE + (IR_GND_T_MAX - IR_GND_T_IDLE) * p;
    let p = (u.spd / u.max_speed.max(1.0)).clamp(0.0, 1.0);
    let hot = band_radiance_fast(t(p)) / band_radiance_fast(t(IR_GND_P_REF));
    let w = IR_GND_HOT_FRONT + (IR_GND_HOT_REAR - IR_GND_HOT_FRONT) * 0.5 * (1.0 - math::cos(rel));
    math::sqrt(w * hot + 1.0 - w)
}

/// True when an aircraft flies faster than its top speed without afterburner at its altitude,
/// which needs afterburner (or emergency) power.
pub fn on_afterburner(u: &Unit, air: &[crate::flight::AirModel]) -> bool {
    let super::Motion::Air(i) = u.motion else { return false };
    let Some(m) = air.get(i as usize) else { return false };
    m.v_max(u.alt) > m.v_mil(u.alt) + 1.0 && u.spd > m.v_mil(u.alt) + 1.0
}

/// Detection and classification reference ranges of an aircraft for a thermal imager (lot M17,
/// point 24.36): the larger of the heat term (`det`, `cls`: the stored infrared ranges, engines and
/// plume, already scaled by the power setting) and the airframe term, the visual reference ranges
/// (visual-johnson-v1: a thermal imager sees the airframe against the cold sky as the eye sees it
/// against the bright one, and needs no light). `k_sig` scales both (cover, firing).
pub fn thermal_airframe(sg: &Signature, rel: f64, elev: f64, k_sig: f64, det: f64, cls: f64) -> (f64, f64) {
    (det.max(aspect(&sg.visual, rel, elev) * k_sig), cls.max(aspect(&sg.visual_class, rel, elev) * k_sig))
}

/// Probability of one look of an optical sensor (eye, camera, thermal imager), and the
/// classification it reaches (decision 3 of lot P4: reference ranges, physical factors).
/// - The reference ranges are the target's daylight clear-air ranges by aspect (imported), stretched
///   by the square root of the optics' magnification.
/// - Light (visual only): full above 10 000 lux, about a third at sunset, a sixth under a full
///   moon, a twentieth on a dark night; a thermal imager does not need light.
/// - Air: the visibility at the middle of the path bounds the range (a thermal imager sees half
///   again as far in haze, not through rain or snow); a solid cloud layer between sensor and
///   target hides it.
#[allow(clippy::too_many_arguments)]
fn optical(m: &SensorModel, sg: &Signature, s: &Unit, tg: &Unit, r: f64, lux: f64, env: &Light, k_sig: f64, ir_k: f64) -> (f64, Class) {
    let ir = m.kind == SensorKind::Infrared;
    let rel = bearing(tg, s) - tg.hdg;
    // `r` is the slant range (lot P10.97): the elevation from the distance over the ground.
    let dz = s.alt.max(0.0) - tg.alt.max(0.0);
    let elev = math::atan2(dz, math::sqrt((r * r - dz * dz).max(0.0)).max(1.0));
    let (det, cls) = if ir { (aspect(&sg.ir, rel, elev), aspect(&sg.ir_class, rel, elev)) } else { (aspect(&sg.visual, rel, elev), aspect(&sg.visual_class, rel, elev)) };
    let k_heat = if ir { k_sig * ir_k } else { k_sig };
    let (det, cls) = (det * k_heat, cls * k_heat);
    // Lot M17 (point 24.36): a thermal imager also sees the airframe of an aircraft against the
    // cold sky, as far as the eye sees it against the bright one (the visual reference ranges,
    // `thermal_airframe`); the stored infrared ranges are the heat of the engines and plume alone,
    // what an infrared seeker locks on.
    let (det, cls) = if ir && domain_of(tg) == AIR { thermal_airframe(sg, rel, elev, k_sig, det, cls) } else { (det, cls) };
    if det <= 0.0 { return (0.0, Class::Detected); }
    let (zd, zc) = (math::sqrt(m.zoom.0.max(1.0)), math::sqrt(m.zoom.1.max(1.0)));
    let light: f64 = if ir { 1.0 } else { (0.3 + 0.175 * math::log10(lux.max(1e-6))).clamp(0.05, 1.0) };
    let (mlat, mlon) = (0.5 * (s.lat + tg.lat), tg.lon + 0.5 * math::wrap_pi(s.lon - tg.lon));
    let c = env.weather.at(env.tick, mlat, mlon);
    // Solid cloud between the two.
    if c.cloud_cover >= 0.75 {
        let (lo, hi) = (s.alt.min(tg.alt), s.alt.max(tg.alt));
        if lo < c.cloud_base && hi > c.cloud_top { return (0.0, Class::Detected); }
    }
    let wet = c.precip != crate::weather::Precip::None;
    // "10 km or more" in the scenario means clear air.
    let vis = if c.visibility >= 10_000.0 { 40_000.0 } else { c.visibility } * if ir && !wet { 1.5 } else { 1.0 };
    // Smooth minimum of the lit range and the visibility (fourth-power norm).
    let vis_m4 = 1.0 / math::sq(math::sq(vis));
    let shorten = |r0: f64| { let r0 = (r0 * light).max(1.0); 1.0 / math::sqrt(math::sqrt(1.0 / math::sq(math::sq(r0)) + vis_m4)) };
    let (rd, rc) = (shorten(det * zd), shorten(cls * zc));
    let p = if r <= 0.5 * rd { 1.0 } else if r >= rd { 0.0 } else { 1.0 / (1.0 + 9.0 * math::sq(math::sq((r / rd - 0.5) / 0.5))) };
    (p, if r <= rc { Class::Identified } else { Class::Classified })
}

/// Ocean data and the memo of transmission-loss tables (not saved: the tables are pure
/// functions of the ocean data, re-attached like the land data).
#[derive(Resource, Clone)]
pub struct Acoustics {
    pub ocean: std::sync::Arc<dyn crate::acoustic::OceanEnv>,
    pub memo: std::sync::Arc<std::sync::RwLock<TlTables>>,
    /// Canonical profile of each (cell, season), and the profiles by content hash.
    cells: Shared<BTreeMap<(i32, i32, u8), u64>>,
    profiles: Shared<BTreeMap<u64, Profile>>,
    /// Lot M30a (point 27.14): sea floor of each `FLOOR_CELL` square and season, from the
    /// climatology at the square's centre (memo of a pure function).
    floors: Shared<BTreeMap<(i32, i32, u8), Option<f64>>>,
}

/// Lot M30a (point 27.14): square of the sea-floor depth read by the submarines and the mines
/// (15″, about 460 m): the ocean data interpolated there, as "Water or terrain here" shows it,
/// instead of the 0.25° cell (about 25 km) of the transmission-loss tables.
pub const FLOOR_CELL: f64 = math::DEG / 240.0;

/// State shared between the copies of the acoustic resource (memo of pure functions).
type Shared<T> = std::sync::Arc<std::sync::RwLock<T>>;
/// A canonical sound-speed profile (depth m, speed m/s).
type Profile = std::sync::Arc<Vec<(f64, f64)>>;

/// Transmission-loss tables by key (shared, read far more often than written), quantised.
pub type TlTables = BTreeMap<TlKey, std::sync::Arc<Vec<u8>>>;

/// Key of a transmission-loss table: content hash of the canonical sound-speed profile (cells of
/// the same water share their tables), source and receiver depths in 10 m steps, index of the
/// stored sea state (0, 3 or 6). One table serves the four bands: absorption is added at lookup.
pub type TlKey = (u64, u16, u16, u8);

impl Acoustics {
    pub fn new(ocean: std::sync::Arc<dyn crate::acoustic::OceanEnv>) -> Acoustics {
        Acoustics { ocean, memo: Default::default(), cells: Default::default(), profiles: Default::default(), floors: Default::default() }
    }
    /// Number of tables known so far.
    pub fn tables(&self) -> usize { self.memo.read().map(|m| m.len()).unwrap_or(0) }
    /// Number of distinct profiles met so far (cells of the same water count once).
    pub fn profiles(&self) -> usize { self.profiles.read().map(|m| m.len()).unwrap_or(0) }
    /// Cell of 0.25° of a point (radians).
    pub fn cell(lat: f64, lon: f64) -> (i32, i32) { ((lat / TL_CELL).floor() as i32, (lon / TL_CELL).floor() as i32) }
    /// Canonical profile of a cell in a season (hash), and its floor (m); `None` on land.
    pub fn cell_profile(&self, cell: (i32, i32), season: u8) -> Option<(u64, f64)> {
        let k = (cell.0, cell.1, season);
        let known = self.cells.read().ok().and_then(|m| m.get(&k).copied());
        let h = match known {
            Some(h) => h,
            None => {
                let (clat, clon) = ((f64::from(cell.0) + 0.5) * TL_CELL, (f64::from(cell.1) + 0.5) * TL_CELL);
                let prof = self.ocean.profile(clat, clon, crate::acoustic::SEASON_MONTH[season as usize % 4]);
                let (h, p) = crate::acoustic::canonical_profile(&prof);
                if let Ok(mut m) = self.profiles.write() { m.entry(h).or_insert_with(|| std::sync::Arc::new(p)); }
                if let Ok(mut m) = self.cells.write() { m.insert(k, h); }
                h
            }
        };
        let floor = self.profiles.read().ok().and_then(|m| m.get(&h).and_then(|p| p.last().map(|x| x.0)))?;
        Some((h, floor))
    }
    /// Floor depth (m) of the cell of a point in the season of `month`; `None` on land.
    pub fn floor(&self, lat: f64, lon: f64, month: u32) -> Option<f64> {
        self.cell_profile(Self::cell(lat, lon), crate::acoustic::season_of(month)).map(|x| x.1)
    }
    /// Lot M30a (point 27.14): depth of the sea floor (m) at a point, on the fine square
    /// `FLOOR_CELL`, in the season of `month`; `None` on land or off the grid.
    pub fn floor_fine(&self, lat: f64, lon: f64, month: u32) -> Option<f64> {
        let season = crate::acoustic::season_of(month);
        let k = ((lat / FLOOR_CELL).floor() as i32, (lon / FLOOR_CELL).floor() as i32, season);
        if let Some(v) = self.floors.read().ok().and_then(|m| m.get(&k).copied()) { return v; }
        let (clat, clon) = ((f64::from(k.0) + 0.5) * FLOOR_CELL, (f64::from(k.1) + 0.5) * FLOOR_CELL);
        let v = self.ocean.profile(clat, clon, crate::acoustic::SEASON_MONTH[season as usize % 4]).last().map(|p| p.0);
        if let Ok(mut m) = self.floors.write() { m.insert(k, v); }
        v
    }
    /// Key of the table that serves a path whose midpoint is at (lat, lon) radians, for a stored
    /// sea state `level` (index into `TL_SEA_STATES`).
    pub fn key(&self, lat: f64, lon: f64, month: u32, zs: f64, zr: f64, level: usize) -> TlKey {
        let h = self.cell_profile(Self::cell(lat, lon), crate::acoustic::season_of(month)).map(|x| x.0).unwrap_or(0);
        (h, (zs.max(0.0) / 10.0).round() as u16, (zr.max(0.0) / 10.0).round() as u16, level as u8)
    }
    /// The table of a key, computed from its profile (pure function of the key's profile).
    pub fn compute(&self, key: TlKey) -> Vec<u8> {
        let prof = self.profiles.read().ok().and_then(|m| m.get(&key.0).cloned()).unwrap_or_default();
        crate::acoustic::quantise(&crate::acoustic::geometric_loss(&prof, f64::from(key.1) * 10.0, f64::from(key.2) * 10.0, crate::acoustic::TL_SEA_STATES[key.3 as usize % 3]))
    }
    fn table(&self, key: TlKey) -> std::sync::Arc<Vec<u8>> {
        if let Some(t) = self.memo.read().ok().and_then(|m| m.get(&key).cloned()) { return t; }
        let t = std::sync::Arc::new(self.compute(key));
        if let Ok(mut m) = self.memo.write() { m.insert(key, t.clone()); }
        t
    }
    /// Transmission loss (dB) at range `r` between depths `zs` and `zr` (m) in band `band`: the
    /// stored geometric loss, interpolated between the two stored sea states around `ss`, plus
    /// the absorption of the band (Thorp).
    #[allow(clippy::too_many_arguments)]
    pub fn tl(&self, lat: f64, lon: f64, month: u32, zs: f64, zr: f64, band: usize, ss: f64, r: f64) -> f64 {
        let st = crate::acoustic::TL_SEA_STATES;
        let ss = ss.clamp(st[0], st[2]);
        let lo = if ss <= st[1] { 0 } else { 1 };
        let k = (ss - st[lo]) / (st[lo + 1] - st[lo]);
        let at = |level: usize| crate::acoustic::tlq_at(&self.table(self.key(lat, lon, month, zs, zr, level)), r);
        let geo = if k <= 0.0 { at(lo) } else if k >= 1.0 { at(lo + 1) } else { at(lo) * (1.0 - k) + at(lo + 1) * k };
        geo + crate::acoustic::absorption(crate::acoustic::BAND_HZ[band.min(3)]) / 1000.0 * r
    }
    /// Keys of every table of a sea cell in a season: depths in 10 m steps to the floor (at most
    /// `zmax`), the three stored sea states. Empty on land.
    pub fn cell_keys(&self, cell: (i32, i32), season: u8, zmax: f64) -> Vec<TlKey> {
        let Some((h, floor)) = self.cell_profile(cell, season) else { return Vec::new() };
        let nz = (floor.min(zmax) / 10.0).round() as u16;
        let mut out = Vec::new();
        for zs in 0..=nz { for zr in 0..=nz { for level in 0..3u8 { out.push((h, zs, zr, level)); } } }
        out
    }
    /// Computes ahead of the run the tables of `keys` not yet known, on all cores (decision of P,
    /// 21/11/2026: no transmission-loss computation during play). Returns the number computed.
    pub fn precompute(&self, keys: &[TlKey]) -> usize {
        use rayon::prelude::*;
        let mut missing: Vec<TlKey> = { let m = self.memo.read().map(|m| m.clone()).unwrap_or_default(); keys.iter().copied().filter(|k| !m.contains_key(k)).collect() };
        missing.sort_unstable();
        missing.dedup();
        let done: Vec<(TlKey, Vec<u8>)> = missing.par_iter().map(|&k| (k, self.compute(k))).collect();
        let n = done.len();
        if let Ok(mut m) = self.memo.write() { for (k, t) in done { m.insert(k, std::sync::Arc::new(t)); } }
        n
    }
    /// The tables known so far, as a file: magic, format, model tag, then the tables keyed by
    /// profile hash (each coded by differences), bincode then deflate. Tables do not depend on the
    /// ocean file itself, only on the profiles: a cell's profile is found again from the data.
    pub fn export(&self) -> Vec<u8> {
        let tables: Vec<(TlKey, Vec<u8>)> = self.memo.read().map(|m| m.iter().map(|(k, t)| (*k, crate::acoustic::delta_encode(t))).collect()).unwrap_or_default();
        let raw = bincode::serialize(&(TL_FILE_FORMAT, tl_model_tag(), tables)).expect("tables serialisation cannot fail");
        let mut out = TL_FILE_MAGIC.to_vec();
        out.extend_from_slice(&miniz_oxide::deflate::compress_to_vec(&raw, 9));
        out
    }
    /// Adds the tables of a file made by `export` with the same model. Returns how many.
    pub fn import(&self, bytes: &[u8]) -> Result<usize, String> {
        if bytes.len() < 8 || &bytes[..8] != TL_FILE_MAGIC { return Err("not a STORM transmission-loss file".into()); }
        let raw = miniz_oxide::inflate::decompress_to_vec(&bytes[8..]).map_err(|e| format!("{e:?}"))?;
        type File = (u32, u64, Vec<(TlKey, Vec<u8>)>);
        let (format, tag, tables): File = bincode::deserialize(&raw).map_err(|e| e.to_string())?;
        if format != TL_FILE_FORMAT { return Err(format!("transmission-loss file format {format} not supported")); }
        if tag != tl_model_tag() { return Err("transmission-loss file made with another propagation model".into()); }
        let n = tables.len();
        if let Ok(mut m) = self.memo.write() { for (k, d) in tables { m.insert(k, std::sync::Arc::new(crate::acoustic::delta_decode(&d))); } }
        Ok(n)
    }
}

/// Tag of the propagation model and table layout: a file of tables is used only with the same.
pub fn tl_model_tag() -> u64 {
    use crate::acoustic as a;
    let mut b = Vec::new();
    for x in [a::TL_STEP, a::TL_MAX, a::BOTTOM.0, a::BOTTOM.1, a::BOTTOM.2, a::SURFACE_LOSS_PER_SS, a::TLQ_BASE, a::TLQ_STEP, a::PROFILE_DC] { b.extend_from_slice(&x.to_le_bytes()); }
    for &i in a::tl_grid() { b.extend_from_slice(&(i as u64).to_le_bytes()); }
    for x in a::TL_SEA_STATES { b.extend_from_slice(&x.to_le_bytes()); }
    for m in a::SEASON_MONTH { b.extend_from_slice(&m.to_le_bytes()); }
    a::fnv1a(&b)
}

/// Cell of the transmission-loss tables: 0.25° (about 25 km) of the path's midpoint.
pub const TL_CELL: f64 = 0.25 * math::DEG;
/// File of precomputed transmission-loss tables.
pub const TL_FILE_MAGIC: &[u8; 8] = b"STORMTL\0";
pub const TL_FILE_FORMAT: u32 = 3;

/// Single-scan probability of a sonar detection (lot P4.6), by the sonar equation:
/// passive SE = SL − TL − (NL − DI) − RD; active SE = SL − 2·TL + TS − (NL − DI) − RD, both
/// with the transmission loss of the Baltic profile of the month. Noise: ambient (sea state,
/// shipping) plus own-ship noise for a hull sonar, growing with speed. A 6 dB fluctuation
/// turns the signal excess into a probability.
#[allow(clippy::too_many_arguments)]
fn sonar_pd(m: &SensorModel, sp: SonarPhys, sg: &Signature, s: &Unit, tg: &Unit, r: f64, env: &Light, ac: &Acoustics, month: u32, battery_noise: Option<&[[f64; 4]; 4]>) -> f64 {
    let (mlat, mlon) = (0.5 * (s.lat + tg.lat), tg.lon + 0.5 * math::wrap_pi(s.lon - tg.lon));
    let c = env.weather.at(env.tick, mlat, mlon);
    let ss = crate::naval::sea_state(c.wind_speed, mlat, mlon);
    let ship_db = crate::naval::Basin::at(mlat, mlon).shipping_db();
    let zr = if sp.depth > 0.0 { sp.depth } else { (-s.alt).max(5.0) };
    let zt = (-tg.alt).max(3.0);
    let rel = bearing(tg, s) - tg.hdg;
    let kn = s.spd / 0.514_444;
    let noise = |band: usize| {
        let amb = crate::acoustic::ambient_spectrum(crate::acoustic::BAND_HZ[band], ss, ship_db);
        let own = if sp.hull { sp.self_noise + 20.0 * math::log10((kn / 5.0).max(1.0)) } else { sp.self_noise };
        10.0 * math::log10(math::pow(10.0, amb / 10.0) + math::pow(10.0, own / 10.0))
    };
    let se = if m.kind == SensorKind::SonarActive {
        let b = (sp.active_band as usize).min(3);
        let ts = 10.0 * math::log10(aspect(&sg.sonar_area, rel, 0.0).max(1e-3));
        let tl = ac.tl(mlat, mlon, month, zr, zt, b, ss, r);
        // Echo against the noise in the receiver band (500 Hz) and, lot M30a (point 27.11), the
        // reverberation of the same pulse off the sea surface and floor at that range.
        let nl = noise(b) + 27.0 - sp.di;
        let rl = reverberation(sp.sl_active, tl, r, ac.floor(mlat, mlon, month));
        let interference = 10.0 * math::log10(math::pow(10.0, nl / 10.0) + math::pow(10.0, rl / 10.0));
        sp.sl_active - 2.0 * tl + ts - interference - sp.rd_active
    } else {
        let mut best = f64::NEG_INFINITY;
        // Lots M17-M18 (points 1.6, 1.6 bis): a submarine without radiated noise in the base takes
        // the true spectrum levels of sub-noise-v1 for its plant in use (no offset to add).
        let (levels, offset) = match battery_noise { Some(n) => (n, 0.0), None => (&sg.noise, PASSIVE_SL_OFFSET) };
        for (b, band_noise) in levels.iter().enumerate() {
            if sp.bands & (1 << b) == 0 { continue; }
            let sl = aspect(band_noise, rel, 0.0) + offset;
            if sl <= offset { continue; }
            let tl = ac.tl(mlat, mlon, month, zt, zr, b, ss, r);
            best = best.max(sl - tl - (noise(b) - sp.di) - sp.rd_passive);
        }
        best
    };
    if !se.is_finite() { return 0.0; }
    1.0 / (1.0 + math::exp(-se / 3.3))
}

/// Lot M30a (point 27.11): reverberation of an active pulse (models after Urick, simplified):
/// RL = SL − 2·TL + S + 10·log10(A), the area A = r · (c·τ/2) · beam width lit at range r, and
/// the scattering strength S of the floor in shallow water (it dominates where the floor is
/// within `REVERB_SHALLOW_M`), of the sea surface otherwise. Reverberation is not lowered by the
/// directivity index (it comes in the beam): in the shallow Baltic an active sonar is limited
/// by it at long range, a strong pulse buying less than in deep water. Hypotheses H.
pub const REVERB_PULSE_S: f64 = 0.1;
pub const REVERB_BEAM_RAD: f64 = 10.0 * math::DEG;
pub const REVERB_BOTTOM_DB: f64 = -30.0;
pub const REVERB_SURFACE_DB: f64 = -45.0;
pub const REVERB_SHALLOW_M: f64 = 200.0;
pub fn reverberation(sl: f64, tl: f64, r: f64, floor: Option<f64>) -> f64 {
    let strength = if floor.is_some_and(|f| f < REVERB_SHALLOW_M) { REVERB_BOTTOM_DB } else { REVERB_SURFACE_DB };
    let area = r.max(1.0) * (1500.0 * REVERB_PULSE_S / 2.0) * REVERB_BEAM_RAD;
    sl - 2.0 * tl + strength + 10.0 * math::log10(area)
}

/// Lot M30a (point 27.11): probability that a passive sonar hears the pings of an active sonar
/// `pg` (source level, band, transducer depth) at range `r`: one-way loss against the noise in
/// the listener's band, without the recognition differential of a broadband search (a pulse is
/// unmistakable) but needing the band among those it listens to; same 3.3 dB fluctuation.
#[allow(clippy::too_many_arguments)]
fn ping_intercept_pd(sp: SonarPhys, pg: (f64, usize, f64), s: &Unit, tg: &Unit, r: f64, env: &Light, ac: &Acoustics, month: u32) -> f64 {
    let (sl, b, zs) = pg;
    // A listener hears a band beside its own (a pulse is strong): the nearest band it listens to.
    if sp.bands == 0 { return 0.0; }
    let (mlat, mlon) = (0.5 * (s.lat + tg.lat), tg.lon + 0.5 * math::wrap_pi(s.lon - tg.lon));
    let c = env.weather.at(env.tick, mlat, mlon);
    let ss = crate::naval::sea_state(c.wind_speed, mlat, mlon);
    let ship_db = crate::naval::Basin::at(mlat, mlon).shipping_db();
    let zr = if sp.depth > 0.0 { sp.depth } else { (-s.alt).max(5.0) };
    let kn = s.spd / 0.514_444;
    let amb = crate::acoustic::ambient_spectrum(crate::acoustic::BAND_HZ[b], ss, ship_db);
    let own = if sp.hull { sp.self_noise + 20.0 * math::log10((kn / 5.0).max(1.0)) } else { sp.self_noise };
    let nl = 10.0 * math::log10(math::pow(10.0, amb / 10.0) + math::pow(10.0, own / 10.0)) + 27.0 - sp.di;
    let off_band = if sp.bands & (1 << b) != 0 { 0.0 } else { PING_OFF_BAND_DB };
    let se = sl - ac.tl(mlat, mlon, month, zs, zr, b, ss, r) - nl - off_band;
    if !se.is_finite() { return 0.0; }
    1.0 / (1.0 + math::exp(-se / 3.3))
}
/// Loss (dB) for a listener whose bands do not include the pulse's band (out-of-band hearing
/// through its wider receiver). Hypothesis H.
pub const PING_OFF_BAND_DB: f64 = 15.0;

/// Imported radiated noise (VLF, LF, MF, HF bands) behaves as a spectrum level falling 6 dB per
/// octave (a Kilo on battery 95 / 66 / 58 / 49, a Steregushchiy corvette 135 / 106 / 98 / 89),
/// some 9 to 15 dB below published orders of magnitude (dB re 1 µPa²/Hz at 1 m): a quiet
/// 1980s diesel submarine about 90 at 1 kHz, so 80 at 3 kHz and 104 at 200 Hz (Miasnikov's
/// model, after Urick: SL(f) = SL(1 kHz) − 20 log f); a warship at cruise about 145 at 200 Hz.
/// The middle of that span is taken (risk R-D8 stays open: no published detection range
/// pins it closer). With the Knudsen ambient noise and the heavy Baltic shipping, a submarine
/// on battery is then all but silent to broadband passive sonar beyond a kilometre or two,
/// as open sources say of the Baltic; surface ships are heard by towed arrays at 30–40 km.
pub const PASSIVE_SL_OFFSET: f64 = 12.0;

/// sub-battery-noise-v1 (lot M17, point 1.6): radiated noise of a manned submarine running on its
/// battery (or its air-independent plant), for the submarines whose radiated noise the base does
/// not give (all of storm-dbs: no published value, and noise-ross-v1 is a surface-ship model). True
/// spectrum level (dB re 1 µPa²/Hz at 1 m) at 1 kHz:
///   SL(v) = `SUB_BATTERY_SL_1KHZ` + 10 log10(1 + (v / `SUB_FLOW_KNEE`)^5),
/// - floor: machinery (motor, auxiliaries, hotel load), independent of the speed (Papangelopoulos,
///   "Radiated noise signature of modern conventional submarines", Naval Analyses, 2018); 90 dB
///   at 1 kHz, the published order of magnitude for a quiet 1980s diesel-electric submarine in
///   its quietest mode (Miasnikov's model after Urick, see `PASSIVE_SL_OFFSET`);
/// - speed: propeller and flow noise, whose power grows as the fifth power of the speed (same
///   source), equal to the floor at the knee; the knee (5.9 kn) puts the level 7.5 dB above the
///   quietest mode at 8 kn, the middle of the 5 to 10 dB that Miasnikov gives for a patrol at
///   nearly 8 knots against "ultraquiet operation" (The Future of Russia's Strategic Nuclear
///   Forces, appendix 2, FAS, 1997);
/// - air-independent plant: as the battery ("the difference is minimal", Papangelopoulos).
///
/// Bands as the reconstructed base (200 Hz, 3, 7.5 and 20 kHz) with the −20 log f slope of the same
/// model; same level on every aspect. Hypotheses H: one floor for every diesel-electric and AIP
/// design (no generation or lithium-battery quieting), no cavitation (a submarine at high speed
/// near the surface would be louder), no tonal lines. Diesel (snorkelling) and nuclear plants:
/// sub-noise-v1 (lot M18, below); nuclear generations and cavitation: sub-noise-v2; unmanned
/// vehicles: uuv-noise-v1 (registry 26.5).
pub const SUB_BATTERY_SL_1KHZ: f64 = 90.0;
/// Speed (m/s) at which propeller and flow noise equal the machinery floor: 5.9 kn.
pub const SUB_FLOW_KNEE: f64 = 5.9 * 1852.0 / 3600.0;

/// True spectrum levels (dB re 1 µPa²/Hz at 1 m) by band [VLF, LF, MF, HF] and aspect of a
/// submarine on battery at speed `v` (m/s), sub-battery-noise-v1.
pub fn submarine_battery_noise(v: f64) -> [[f64; 4]; 4] {
    let sl = SUB_BATTERY_SL_1KHZ + 10.0 * math::log10(1.0 + math::pow(v.max(0.0) / SUB_FLOW_KNEE, 5.0));
    crate::acoustic::BAND_HZ.map(|f| [sl - 20.0 * math::log10(f / 1000.0); 4])
}

/// sub-noise-v1 (lot M18, point 1.6 bis): radiated noise of a manned submarine without published
/// noise for each plant in use, extending sub-battery-noise-v1 (unchanged for the battery and the
/// air-independent plant) to the diesel engines (snorkelling or surfaced) and the nuclear plant.
/// True spectrum level at 1 kHz: a machinery floor F of the plant, plus the same propeller and
/// flow noise as the battery boat, added as powers:
///   SL(v) = 10 log10(10^(F/10) + 10^(`SUB_BATTERY_SL_1KHZ`/10) · (v / `SUB_FLOW_KNEE`)^5),
/// with the bands and the −20 log f slope of sub-battery-noise-v1.
/// - Diesel engines running (`Store::Fuel`): F = `SUB_DIESEL_SL_1KHZ`, 20 dB above the battery
///   floor (110 dB at 1 kHz, so 124 at 200 Hz). No level is published in the admitted sources;
///   they agree that the diesel generators are "acoustically very noisy" and make snorting the
///   moment a conventional submarine gives itself away (K. Elphick, "The deterrence advantage of
///   nuclear-powered submarines in a contested Indo-Pacific", Parliamentary Library of Australia,
///   research paper 2024-25), which the boats keep short (one 15-minute snort per 12 hours in
///   Papangelopoulos, Naval Analyses, 2018). Order-of-magnitude check: 124 dB at 200 Hz lies in
///   the 120 to 140 dB that Miasnikov gives at low frequencies for the submarines of the Second
///   World War at 6 to 10 kn (Science & Global Security 4, 1994, p. 219), boats driven by their
///   diesels at the surface or at the snorkel.
/// - Nuclear plant (`Store::Unlimited`): F = `SUB_NUCLEAR_SL_1KHZ`, the "quiet" submarine of
///   Miasnikov (same article, p. 219: 120 dB at 30 Hz, 110 dB at 300 Hz), carried to 1 kHz with
///   the −20 log f of his model (FAS 1997, appendix 2): 99.5 dB, 9.5 dB above the battery floor.
///   The reactor runs at all times and its coolant pumps with it ("noisy pumps circulate cooling
///   water around the reactor core at all times", Walker and Krusz, "There's a Case for Diesels",
///   US Naval Institute Proceedings, June 2018; Elphick, above: "quiet, but not silent").
///
/// Hypotheses H: the +20 dB of the diesel engines (order of magnitude, not published); one floor
/// for every nuclear design (Miasnikov's "quiet" level; split into three generations, with
/// cavitation, by sub-noise-v2 below); propeller and flow noise of a nuclear hull taken equal to
/// a conventional one at the same speed (a larger hull would be louder); no tonal lines, no
/// cavitation of the diesel boats, no snorkel-mast flow noise; a surfaced diesel boat as a
/// snorkelling one.
pub const SUB_DIESEL_SL_1KHZ: f64 = SUB_BATTERY_SL_1KHZ + 20.0;
/// Machinery floor of a nuclear submarine at 1 kHz (dB re 1 µPa²/Hz at 1 m): 110 dB at 300 Hz
/// less 20 log10(1000 / 300).
pub const SUB_NUCLEAR_SL_1KHZ: f64 = 99.5;

/// True spectrum levels by band and aspect of a submarine whose machinery floor at 1 kHz is
/// `floor` (dB), at speed `v` (m/s), sub-noise-v1.
pub fn submarine_noise(floor: f64, v: f64) -> [[f64; 4]; 4] {
    let flow = math::pow(10.0, SUB_BATTERY_SL_1KHZ / 10.0) * math::pow(v.max(0.0) / SUB_FLOW_KNEE, 5.0);
    let sl = 10.0 * math::log10(math::pow(10.0, floor / 10.0) + flow);
    crate::acoustic::BAND_HZ.map(|f| [sl - 20.0 * math::log10(f / 1000.0); 4])
}

/// sub-noise-v2 (registry 26.5, designer decisions of 09/12/2026): the nuclear plant of sub-noise-v1
/// split into three acoustic generations, with propeller cavitation, all hypotheses H.
/// - Machinery floors at 1 kHz (dB re 1 µPa²/Hz at 1 m), `SUB_NUCLEAR_GEN_SL_1KHZ`: older 109.5,
///   intermediate 99.5 (the single floor of sub-noise-v1, Miasnikov's "quiet" submarine: 110 dB
///   at 300 Hz), recent 89.5. Miasnikov's three models are 140, 120 and 100 dB at 30 Hz for
///   "noisy", "quiet" and "very quiet" submarines, 10 dB lower at 300 Hz (Science & Global
///   Security 4, 1994, p. 219), so 119.5, 99.5 and 79.5 dB at 1 kHz with −20 log f; the designer
///   keeps 10 dB steps inside that span (older between noisy and quiet, recent between quiet and
///   very quiet: the same paper sees the latest US boats near the "very quiet" level, p. 242).
/// - Generation by the year of entry into service of the class (`nuclear_generation`): before
///   1980 older (first and second generations: Golf, Hotel, Yankee "noisy" in Miasnikov's note 4,
///   Victor I/II, Sturgeon, early Los Angeles), 1980 to 1996 intermediate (Akula, Sierra, Rubis,
///   Trafalgar, improved Los Angeles, Vanguard, Delta IV, Typhoon), from 1997 recent (Seawolf,
///   Triomphant, Virginia, Astute, Yasen, Borei, Suffren). Unknown year: intermediate.
/// - Cavitation: the propeller cavitates above the inception speed
///   v_c = v_c0 · sqrt(1 + d / `CAV_DEPTH_M`), d the depth (m): at a fixed inception cavitation
///   number σ = (p_atm + ρ g d − p_v) / (½ ρ V²), the speed grows as the square root of the
///   static pressure, which doubles every 10.3 m of sea water (definition of the cavitation
///   number: MIT OCW 2.611, "Cavitation", 2006). Surface inception speeds `SUB_CAV_V0_KN` 4, 6 and
///   8 kn by generation (H: better propellers and pump-jets cavitate later). Above v_c the level
///   rises by `SUB_CAV_DB` (15 dB, H) on every band, linearly over `SUB_CAV_RAMP_KN` (1.5 kn):
///   the cavitation continuum also falls as the square of the frequency above 100 Hz (Miasnikov,
///   1994, p. 218), the slope of the model. At 100 m the intermediate boat cavitates from 19.6 kn,
///   at periscope depth (18 m) from 10 kn.
///
/// Diesel-electric boats (battery, air-independent plant, diesels) keep sub-noise-v1.
pub const SUB_NUCLEAR_GEN_SL_1KHZ: [f64; 3] = [109.5, SUB_NUCLEAR_SL_1KHZ, 89.5];
pub const SUB_CAV_V0_KN: [f64; 3] = [4.0, 6.0, 8.0];
pub const SUB_CAV_DB: f64 = 15.0;
pub const SUB_CAV_RAMP_KN: f64 = 1.5;
/// Depth of sea water whose weight equals the atmospheric pressure (m).
pub const CAV_DEPTH_M: f64 = 10.3;
/// First year of service of the intermediate and of the recent generations.
pub const NUCLEAR_GEN_YEARS: [u16; 2] = [1980, 1997];

/// Acoustic generation (1 older, 2 intermediate, 3 recent) of a nuclear submarine class that
/// entered service in `year`, sub-noise-v2.
pub fn nuclear_generation(year: Option<u16>) -> u8 {
    match year {
        Some(y) if y > 0 && y < NUCLEAR_GEN_YEARS[0] => 1,
        Some(y) if y >= NUCLEAR_GEN_YEARS[1] => 3,
        _ => 2,
    }
}

/// Generation index (0..3) of an acoustic generation (`SubNoise`; 0 unspecified: intermediate).
fn gen_index(generation: u8) -> usize { match generation { 1 => 0, 3 => 2, _ => 1 } }

/// Cavitation inception speed (m/s) of a nuclear submarine of `generation` at `depth` (m, positive).
pub fn cavitation_speed(generation: u8, depth: f64) -> f64 {
    SUB_CAV_V0_KN[gen_index(generation)] * 1852.0 / 3600.0 * math::sqrt(1.0 + depth.max(0.0) / CAV_DEPTH_M)
}

/// Extra level (dB) of propeller cavitation at speed `v` (m/s) and `depth` (m, positive).
pub fn cavitation_db(generation: u8, v: f64, depth: f64) -> f64 {
    let over = (v - cavitation_speed(generation, depth)) / (SUB_CAV_RAMP_KN * 1852.0 / 3600.0);
    SUB_CAV_DB * over.clamp(0.0, 1.0)
}

/// True spectrum levels by band and aspect of a nuclear submarine of `generation` at speed `v`
/// (m/s) and `depth` (m, positive), sub-noise-v2.
pub fn nuclear_noise(generation: u8, v: f64, depth: f64) -> [[f64; 4]; 4] {
    let cav = cavitation_db(generation, v, depth);
    submarine_noise(SUB_NUCLEAR_GEN_SL_1KHZ[gen_index(generation)], v).map(|b| b.map(|x| x + cav))
}

/// uuv-noise-v1 (registry 26.5, designer decision of 09/12/2026): radiated noise of an unmanned
/// underwater vehicle (electric motor and small propeller), which sub-noise-v1 left silent. True
/// spectrum level at 1 kHz:
///   SL = `UUV_SL_1KHZ` + 10 log10(L / 1 m) + 50 log10(v / `UUV_REF_KN`),
/// the reference a 1 m-class vehicle at 3 kn, L its length; the v^5 law of propeller and flow
/// noise of sub-battery-noise-v1 (Papangelopoulos, Naval Analyses, 2018); the power taken as
/// growing with the length (H: wetted area and propeller grow with the hull, the 10 log L the
/// mildest choice). Below `UUV_MIN_KN` the vehicle holds that level (motor and control thrusters),
/// at rest (v below 0.05 m/s, drifting or lying on the floor) it is silent. Bands with the −20 log f
/// slope of sub-battery-noise-v1. No published level in the admitted sources: hypotheses H
/// (reference level, length law, no tonal line of the motor). Reference level: 85 dB, 5 dB under
/// the battery floor of a manned conventional boat (a far smaller hull and machinery), chosen for
/// the designer's aim, a vehicle audible at short range: a 1.6 m vehicle at 3 kn is heard by a
/// towed array with one chance in two at 500 to 800 m (test `ranges_26_5`); the 100 dB first
/// suggested made it heard at 15 to 30 km, further than an intermediate nuclear boat at 5 kn.
pub const UUV_SL_1KHZ: f64 = 85.0;
pub const UUV_REF_KN: f64 = 3.0;
pub const UUV_MIN_KN: f64 = 1.0;

/// True spectrum levels by band and aspect of an unmanned underwater vehicle `length` m long at
/// speed `v` (m/s), uuv-noise-v1; `None` at rest.
pub fn uuv_noise(length: f64, v: f64) -> Option<[[f64; 4]; 4]> {
    if v < 0.05 { return None; }
    let kn = (v * 3600.0 / 1852.0).max(UUV_MIN_KN);
    let sl = UUV_SL_1KHZ + 10.0 * math::log10(length.max(0.1)) + 50.0 * math::log10(kn / UUV_REF_KN);
    Some(crate::acoustic::BAND_HZ.map(|f| [sl - 20.0 * math::log10(f / 1000.0); 4]))
}

/// ship-noise-speed-v1 (registry 26.5, designer decision of 12/12/2026): the radiated noise of a
/// surface ship or surface drone varies with its speed. The base gives the true spectrum level at
/// 10 kn (noise-ross-v1 of storm-dbs, read with `PASSIVE_SL_OFFSET` added back); the level grows
/// as 60 log10(v / 10 kn), the speed law of the same model (Ross, "Mechanics of Underwater Noise",
/// 1976, as storm-dbs cites it). Below `SHIP_NOISE_MIN_KN` the level holds (machinery, generators
/// and hull, hypothesis H). A craft shorter than `SMALL_CRAFT_M` (surface drones) is silent at rest
/// (engine stopped or idling, H) and never louder than `SMALL_CRAFT_MAX_DB` broadband over
/// 100 Hz to 30 kHz, the top of the designer's order of magnitude for a fast drone with a
/// combustion engine (135 to 165 dB at 1 m; a Magura V5 reaches it at about 33 kn). Same bands,
/// −20 log f slope and aspects as the signature.
pub const SHIP_NOISE_REF_KN: f64 = 10.0;
pub const SHIP_NOISE_MIN_KN: f64 = 3.0;
pub const SMALL_CRAFT_M: f64 = 12.0;
pub const SMALL_CRAFT_MAX_DB: f64 = 165.0;
/// Broadband level over 100 Hz to 30 kHz less the spectrum level at 1 kHz, for a −20 log f
/// spectrum: 10 log10(10^6 · (1/100 − 1/30 000)) ≈ 39.96 dB.
pub fn broadband_over_1khz() -> f64 { 10.0 * math::log10(1.0e6 * (1.0 / 100.0 - 1.0 / 30_000.0)) }

/// True spectrum levels by band and aspect of a surface ship whose signature is `noise` (as
/// loaded, the engine's offset removed), `length` m long, at speed `v` (m/s), ship-noise-speed-v1.
pub fn surface_noise(noise: &[[f64; 4]; 4], length: f64, v: f64) -> [[f64; 4]; 4] {
    let small = length < SMALL_CRAFT_M;
    if small && v < 0.05 { return [[0.0; 4]; 4]; }
    let kn = (v * 3600.0 / 1852.0).max(SHIP_NOISE_MIN_KN);
    let gain = 60.0 * math::log10(kn / SHIP_NOISE_REF_KN);
    let cap_1k = SMALL_CRAFT_MAX_DB - broadband_over_1khz();
    let mut out = [[0.0; 4]; 4];
    for (b, band) in noise.iter().enumerate() {
        let cap = cap_1k - 20.0 * math::log10(crate::acoustic::BAND_HZ[b] / 1000.0);
        for (a, x) in band.iter().enumerate() {
            if *x <= 0.0 { continue; }
            let l = x + PASSIVE_SL_OFFSET + gain;
            out[b][a] = if small { l.min(cap) } else { l };
        }
    }
    out
}

/// The radiated noise of `u` from the submarine models when they apply, for a submarine whose
/// signature gives no radiated noise: manned boats by the plant in use, battery or air-independent
/// store (sub-battery-noise-v1), diesel engines (sub-noise-v1), nuclear plant by generation with
/// cavitation (sub-noise-v2); unmanned underwater vehicles (uuv-noise-v1). Surface ships: their
/// signature, varied with the speed (ship-noise-speed-v1).
/// `generations`: the acoustic generation of each sea model (`SubNoise`).
pub fn sub_noise_of(u: &Unit, sea: &[crate::naval::SeaModel], generations: &[u8], sig: Option<&Signature>) -> Option<[[f64; 4]; 4]> {
    use crate::naval::Store;
    let Motion::Sea(i) = u.motion else { return None };
    let m = sea.get(i as usize)?;
    if !m.submarine {
        let s = sig.filter(|s| s.noise.iter().flatten().any(|x| *x > 0.0))?;
        return Some(surface_noise(&s.noise, m.length, u.spd));
    }
    if sig.is_some_and(|s| s.noise.iter().flatten().any(|x| *x > 0.0)) { return None; }
    if m.battery_only() { return uuv_noise(m.length, u.spd); }
    let st = crate::naval::SeaState { v: u.spd, h: u.alt, hdg: u.hdg, fuel: u.fuel, battery: u.battery, aip: u.aip, vs: u.vs };
    Some(match m.plant(&st)?.store {
        // Registry 27.9: the air-independent plant (Stirling engines, fuel cells) keeps the battery
        // floor, as sub-battery-noise-v1 states after Papangelopoulos ("the difference is minimal");
        // hypothesis H: no separate level for a Stirling plant, whose combustion machinery is not
        // quantified in the admitted sources.
        Store::Battery | Store::Aip => submarine_battery_noise(u.spd),
        Store::Fuel => submarine_noise(SUB_DIESEL_SL_1KHZ, u.spd),
        Store::Unlimited => nuclear_noise(generations.get(i as usize).copied().unwrap_or(0), u.spd, -u.alt),
    })
}

/// Terrain and vegetation masking (lot P4.3) on the straight path between two units, with the
/// 4/3-earth curvature: true if the ground plus the height of what stands on it (trees,
/// buildings) rises above the line. Checked only when one end is below 3 000 m and the path is
/// longer than 2 km, and not between two points at sea; sampled every 3 km, 24 samples at most.
/// The ends are taken on a grid of 0.001° (about 100 m) and 10 m in height, so the answer is a
/// pure function of that key and can be kept in a memo (`LosMemo`).
fn masked(land: &dyn crate::ground::Land, memo: &LosMemo, s: &Unit, ds: u8, t: &Unit, dt: u8, r: f64) -> bool {
    let abs_h = |u: &Unit, d: u8| match d { AIR => u.alt, LAND => u.alt + 2.5, SURFACE => u.alt.max(0.0) + 15.0, SUBSURFACE if at_mast_depth(u) => MAST_HEIGHT, _ => u.alt };
    let (h1, h2) = (abs_h(s, ds), abs_h(t, dt));
    if h1.min(h2) > 3000.0 || r < 2000.0 { return false; }
    // Ends snapped to the 15″ squares of the sight grid (lot P4.9).
    const Q: f64 = math::DEG / 240.0;
    let q = |x: f64| (x / Q).round() as i32;
    let key = (q(s.lat), q(s.lon), (h1 / 10.0).round() as i32, q(t.lat), q(t.lon), (h2 / 10.0).round() as i32, ds, dt);
    if let Some(v) = memo.get(&key) { return v; }
    let (slat, slon, tlat, tlon) = (f64::from(key.0) * Q, f64::from(key.1) * Q, f64::from(key.3) * Q, f64::from(key.4) * Q);
    let (h1, h2) = (f64::from(key.2) * 10.0, f64::from(key.5) * 10.0);
    // Everything from the key alone: the memo is shared between threads, so the answer must
    // not depend on which pair computed it first (the true range would).
    let r = R_EARTH * math::sqrt(math::sq(tlat - slat) + math::sq(math::wrap_pi(tlon - slon) * math::cos(0.5 * (slat + tlat))));
    let v = masked_path(land, slat, slon, h1, tlat, tlon, h2, ds != LAND && dt != LAND, r);
    memo.put(key, v);
    v
}

/// Height of a ground unit's sights and of the top of a target vehicle above the ground (m); the
/// vehicle's own heights (`eye_height`, `target_height`) replace them when it has a combat vehicle.
pub const GROUND_EYE: f64 = 2.5;
pub const GROUND_TARGET: f64 = 2.2;

/// Registry 24.39: the sights of a vehicle (gunner's sight head on the turret roof, commander's
/// periscopes and panoramic sight; on the hull roof without turret) sit just under its overall
/// height, which the published figures measure to the top of the turret or of the commander's
/// sight: taken `EYE_UNDER_TOP` under the vehicle's height (hull plus turret, scaled to the
/// published height when the base gives one, point 24.31; the defaults of its class otherwise),
/// `EYE_MIN` at least. Hypothesis H, 0.3 m: the depth of a sight head or of a cupola.
pub const EYE_UNDER_TOP: f64 = 0.3;
pub const EYE_MIN: f64 = 1.0;

/// Registry 24.39: height (m) of a ground unit's sights above its ground: from its combat
/// vehicle's height (see `EYE_UNDER_TOP`), `GROUND_EYE` without one (infantry, sites).
pub fn eye_height(vehicles: &super::combat::Vehicles, id: UnitId) -> f64 {
    vehicles.0.get(&id).map(|v| v.hull_h + v.turret_h).filter(|h| h.is_finite() && *h > 0.0).map_or(GROUND_EYE, |h| (h - EYE_UNDER_TOP).max(EYE_MIN))
}

/// Height (m) of the top of a ground target above its ground, for the line of sight between two
/// ground units (point 24.31): hull plus turret of its combat vehicle (the scenario takes them
/// from the platform's published height when there is one), `GROUND_TARGET` otherwise.
pub fn target_height(vehicles: &super::combat::Vehicles, id: UnitId) -> f64 {
    vehicles.0.get(&id).map(|v| v.hull_h + v.turret_h).filter(|h| h.is_finite() && *h > 0.0).unwrap_or(GROUND_TARGET)
}
/// Step of the terrain profile between two ground units (m), and the stretch near each end left
/// out (a vehicle at the edge of a wood sees out of it). The step matches the 1″ land-cover pixel
/// (about 30 m), so a hedge or a strip of trees is not skipped or counted twice.
const GROUND_STEP: f64 = 30.0;
const GROUND_END: f64 = 40.0;
/// Depth of woodland (m) a line of sight between two ground units crosses before it is blocked,
/// besides the stretch near each end (decision of P, 04/12/2026: 100 m): a wood is seen
/// into over a hundred metres, not as a wall of tree tops.
pub const GROUND_WOOD_SEE: f64 = 100.0;

/// Terrain and vegetation between two ground units (lot P6.4): bare earth plus the height of
/// what stands on it, every 60 m, against the line from the observer's sights (`h_eye` above
/// its ground) to a point `h_target` above the target's ground, with the 4/3-earth curvature.
/// Ends snapped to 0.25″ (about 8 m; it was 1.5″, 45 m, which moved the path onto the next
/// land-cover pixel) and 1 m in height so the answer can be memorised. Woodland lets the line
/// through over `GROUND_WOOD_SEE`; the ground, buildings and other cover block it.
pub fn ground_masked(land: &dyn crate::ground::Land, memo: &LosMemo, s: &Unit, t: &Unit, h_eye: f64, h_target: f64) -> bool {
    const Q: f64 = math::DEG / 14400.0;
    let q = |x: f64| (x / Q).round() as i32;
    let (h1, h2) = (s.alt.max(0.0) + h_eye, t.alt.max(0.0) + h_target);
    let key = (q(s.lat), q(s.lon), h1.round() as i32, q(t.lat), q(t.lon), h2.round() as i32, 0xF0u8, 0xF0u8);
    if let Some(v) = memo.get(&key) { return v; }
    let (slat, slon, tlat, tlon) = (f64::from(key.0) * Q, f64::from(key.1) * Q, f64::from(key.3) * Q, f64::from(key.4) * Q);
    let (h1, h2) = (f64::from(key.2), f64::from(key.5));
    let r = R_EARTH * math::sqrt(math::sq(tlat - slat) + math::sq(math::wrap_pi(tlon - slon) * math::cos(0.5 * (slat + tlat))));
    let n = ((r / GROUND_STEP).ceil() as usize).clamp(2, 200);
    let re = R_EARTH * 4.0 / 3.0;
    let mut v = false;
    let mut wood = 0.0;
    for k in 1..n {
        let f = k as f64 / n as f64;
        let d = f * r;
        if d < GROUND_END || r - d < GROUND_END { continue; }
        let (la, lo) = (slat + f * (tlat - slat), slon + f * math::wrap_pi(tlon - slon));
        let line = h1 + f * (h2 - h1) - d * (r - d) / (2.0 * re);
        let ground = land.elevation(la, lo).max(0.0);
        if ground > line { v = true; break; }
        let cover = land.cover(la, lo);
        if ground + cover.obstacle_height() > line {
            if cover == crate::ground::Cover::Tree {
                wood += r / n as f64;
                if wood > GROUND_WOOD_SEE { v = true; break; }
            } else { v = true; break; }
        }
    }
    memo.put(key, v);
    v
}

/// Memo of the masking answers (not saved: pure function of positions and land data).
///
/// Lot R4 (performance): a direct-mapped table, one slot per hash of the key, the full key kept
/// and compared. It replaces sharded trees whose searches and locks cost a tenth of the run.
/// The answer is a function of the key alone, so a slot taken over by another key (or which
/// thread wrote it first) never changes a result, only whether it is computed again.
#[derive(Resource, Clone)]
pub struct LosMemo(std::sync::Arc<[LosShard; LOS_SHARDS]>);
type LosShard = std::sync::Mutex<Vec<Option<(LosKey, bool)>>>;

impl Default for LosMemo {
    fn default() -> LosMemo { LosMemo(std::sync::Arc::new(std::array::from_fn(|_| std::sync::Mutex::new(vec![None; LOS_SLOTS])))) }
}

impl LosMemo {
    fn slot(k: &LosKey) -> (usize, usize) {
        // FNV-1a over the key's fields: a fixed function, the same on every machine.
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for x in [k.0, k.1, k.2, k.3, k.4, k.5, i32::from(k.6), i32::from(k.7)] {
            h = (h ^ u64::from(x as u32)).wrapping_mul(0x0100_0000_01b3);
        }
        ((h >> 58) as usize % LOS_SHARDS, (h as usize) % LOS_SLOTS)
    }
    pub(crate) fn get(&self, k: &LosKey) -> Option<bool> {
        let (s, i) = Self::slot(k);
        let m = self.0[s].lock().ok()?;
        m[i].filter(|(key, _)| key == k).map(|(_, v)| v)
    }
    pub(crate) fn put(&self, k: LosKey, v: bool) {
        let (s, i) = Self::slot(&k);
        if let Ok(mut m) = self.0[s].lock() { m[i] = Some((k, v)); }
    }
}

/// The memo is split in shards so that many threads rarely wait on the same lock; each shard
/// holds `LOS_SLOTS` answers (about 500 000 in all, as the trees it replaces).
const LOS_SHARDS: usize = 64;
const LOS_SLOTS: usize = 8192;

/// Quantised ends of a path: lat, lon, height of each end, and their domains.
pub type LosKey = (i32, i32, i32, i32, i32, i32, u8, u8);

#[allow(clippy::too_many_arguments)]
fn masked_path(land: &dyn crate::ground::Land, slat: f64, slon: f64, h1: f64, tlat: f64, tlon: f64, h2: f64, sea_ok: bool, r: f64) -> bool {
    // Both ends at sea: open water between them (islands are not checked).
    let wet = |la: f64, lo: f64| land.cover(la, lo) == crate::ground::Cover::Water;
    if sea_ok && wet(slat, slon) && wet(tlat, tlon) { return false; }
    let n = ((r / 3000.0).ceil() as usize).clamp(4, 24);
    let re = R_EARTH * 4.0 / 3.0;
    for k in 1..n {
        let f = k as f64 / n as f64;
        let (la, lo) = (slat + f * (tlat - slat), slon + f * math::wrap_pi(tlon - slon));
        let d = f * r;
        // Height of the line above the curved earth at this point.
        let line = h1 + f * (h2 - h1) - d * (r - d) / (2.0 * re);
        if line > 2500.0 { continue; }
        if land.sight_height(la, lo) > line { return true; }
    }
    false
}

/// Half-angle (rad) about the target's nose within which an NCTR radar sees its engine faces
/// (jet engine modulation), nctr-v1: the modulation lines disappear beyond about 30° from nose-on
/// (Piazza, cited by A. French, Target recognition techniques for multifunction phased array
/// radar, UCL thesis, 2010; point 3.2 of the register, lot H1; 60° before).
pub const NCTR_ASPECT: f64 = 30.0 * math::DEG;
/// Share of the radar's detection range against the target (50 % per scan) within which an NCTR
/// mode identifies it, nctr-v1: about 12 dB more signal than detection needs. Hypothesis kept (no
/// published threshold found): the engine lines lie well below the skin echo (60 dB of
/// signal-to-noise needed by the Jindalee HF radar, French 2010), which a microwave radar offsets
/// by integrating a dwell of 16 to 32 pulses or more; no radar publishes its NCTR range.
pub const NCTR_RANGE_SHARE: f64 = 0.5;

/// nctr-v1 (lot P10.109, decision of P, 25/11/2026; aspect sourced in lot H1): a radar with a
/// published non-cooperative target recognition mode identifies the type of an aircraft it sees
/// within `NCTR_ASPECT` of its nose (engine faces in view) and within `NCTR_RANGE_SHARE` of its
/// detection range against it.
fn nctr_class(m: &SensorModel, rcs: &[f64; 4], s: &Unit, tg: &Unit, dom: u8, r: f64) -> Class {
    let Some(rp) = m.radar else { return Class::Detected };
    if !m.precise_id || dom != AIR { return Class::Detected; }
    let rel = math::wrap_pi(bearing(tg, s) - tg.hdg);
    if rel.abs() > NCTR_ASPECT { return Class::Detected; }
    let elev = math::atan2(s.alt - tg.alt, r.max(1.0));
    let sigma = aspect(rcs, rel, elev);
    let sigma = if sigma > 0.0 { sigma } else { 5.0 };
    let r_detect = rp.r50_5m2 * math::sqrt(math::sqrt(sigma / 5.0));
    if r <= NCTR_RANGE_SHARE * r_detect { Class::Identified } else { Class::Detected }
}

/// Freshness (s) of the radar fix behind an IFF judgement, iff-v1. Hypothesis kept (point 3.2,
/// lot H1): an interrogation answers in milliseconds, so the bound is the age of the radar fix, one
/// scan of the slowest search radar of the base (published rotation of 6 turns a minute, 10 s).
pub const IFF_FRESH_S: f64 = 10.0;

/// iff-v1 (lot P10.109, decision of P, 25/11/2026): the side's radars interrogate the aircraft
/// they hold (NATO and Russian combat aircraft, fighters and air defence radars carry IFF
/// interrogators, RTO MP-6, 1998); STORM has neither civil traffic nor neutrals, so an air contact
/// fixed by radar within `IFF_FRESH_S` that does not answer is hostile. That is enough to fire under
/// tight rules, without knowing the type. Hypothesis of the author: every radar-carrying unit has an
/// interrogator of the same reach. Worked out each time from the track (nothing is stored).
pub fn iff_hostile(tr: &Track, t: Tick) -> bool {
    let air = (if tr.domain != 0 { tr.domain } else { tr.sensed }) & AIR != 0;
    air && tr.solved && tr.hits >= 3 && !tr.planned() && tr.by_radar_at(t)
}

/// Single-scan probability of detection of a radar (lot P4.3).
/// - Signal: the reference range scales with the fourth root of the target's cross-section seen
///   from the radar (aspect and elevation); SNR ∝ (R50/R)⁴, Swerling 1.
/// - Rain: two-way attenuation 1e-4 · f²(GHz) dB/km per mm/h, at the middle of the path.
/// - Sea clutter: a radar without Doppler processing loses 1.5 dB per sea state on targets
///   below 100 m at sea; ground clutter costs it 10 dB on vehicles.
/// - Notch: a pulse-Doppler radar looking down does not see a target whose radial speed is
///   under 25 m/s (beaming, hovering, ships and vehicles).
#[allow(clippy::too_many_arguments)]
fn radar_pd(rp: RadarPhys, em: Option<&Emitter>, jam: &[JamSource], rcs: &[f64; 4], s: &Unit, tg: &Unit, dom: u8, r: f64, env: &Light, sar: bool) -> f64 {
    let rel = bearing(tg, s) - tg.hdg;
    let elev = math::atan2(s.alt - tg.alt, r.max(1.0));
    let mut sigma = aspect(rcs, rel, elev);
    if sigma <= 0.0 {
        // No imported value: a typical cross-section of the domain.
        sigma = match dom { AIR => 5.0, LAND => 10.0, _ => 1000.0 };
    }
    let mut loss_db = 0.0;
    let (mlat, mlon) = (0.5 * (s.lat + tg.lat), tg.lon + 0.5 * math::wrap_pi(s.lon - tg.lon));
    let c = env.weather.at(env.tick, mlat, mlon);
    if c.precip == crate::weather::Precip::Rain {
        let f = rp.frequency / 1e9;
        loss_db += 2.0 * 1e-4 * f * f * c.precip_rate * r / 1000.0;
    }
    let low = tg.alt < 100.0;
    // Lot M30a (point 27.21): a pulse-Doppler airborne radar searches the sea in its sea-search
    // mode (low repetition rate, no Doppler notch), against the sea clutter, with a small loss.
    if rp.doppler && dom == SURFACE {
        loss_db += 1.5 * crate::naval::sea_state(c.wind_speed, mlat, mlon) + SEA_SEARCH_LOSS_DB;
    } else if rp.doppler {
        if s.alt > tg.alt + 300.0 || dom != AIR {
            let radial = tg.spd * math::cos(rel);
            // Lot P10.97: a ground moving target mode (the only way a pulse-Doppler radar sees
            // vehicles) cancels the ground clutter down to a slower radial speed.
            if radial.abs() < if dom == LAND { GMTI_NOTCH } else { NOTCH } {
                // Lot P10.97 bis: a SAR image shows what stands still, ahead and within its reach.
                let ahead = math::wrap_pi(bearing(s, tg) - s.hdg).abs() <= SAR_SECTOR;
                if !(sar && dom == LAND && ahead && r <= SAR_REACH) { return 0.0; }
                loss_db += 10.0;
            }
        }
    } else if dom == SURFACE || dom == AIR && low {
        loss_db += 1.5 * crate::naval::sea_state(c.wind_speed, mlat, mlon);
    } else if dom == LAND {
        loss_db += 10.0;
    }
    let mut snr = snr50() * math::sq(math::sq(rp.r50_5m2 / r.max(1.0))) * (sigma / 5.0) * math::pow(10.0, -loss_db / 10.0);
    // Noise jamming (lot P5.6): S/(N+J).
    if let Some(em) = em && !jam.is_empty() {
        let js = jam_to_signal(em, sigma, s, tg, r, jam);
        if js > 0.0 { snr = 1.0 / (1.0 / snr.max(1e-30) + js); }
    }
    // PFA^(1/(1+SNR)) as an exponential (lot P10.75): one transcendental instead of two.
    math::exp(LN_PFA / (1.0 + snr))
}

/// ESM intercept of the strongest emitter of a target (lot P4.4): one-way link budget with the
/// emitter's main lobe, which sweeps the receiver once per scan when it lies in the scanned
/// sector. Certain 3 dB above the sensitivity, nothing 3 dB below.
fn esm_detect(m: &SensorModel, s: &Unit, tg: &Unit, r: f64, emitters: &[Emitter]) -> Option<(f64, Class)> {
    let off = math::wrap_pi(bearing(tg, s) - tg.hdg).abs();
    let mut best = f64::NEG_INFINITY;
    for e in emitters {
        // Outside the sector: sidelobes only, 30 dB below the main lobe.
        let g = if off <= e.sector { e.gain_dbi } else { e.gain_dbi - 30.0 };
        let lambda = 299_792_458.0 / e.frequency.max(1e6);
        let path = 20.0 * math::log10(lambda / (4.0 * math::PI * r.max(1.0)));
        let p_dbm = 10.0 * math::log10(e.peak_power.max(1e-3) * 1000.0) + g + path;
        best = best.max(p_dbm);
    }
    let margin = best - m.esm_dbm;
    let p = ((margin + 3.0) / 6.0).clamp(0.0, 1.0);
    (p > 0.0).then_some((p, if m.precise_id { Class::Identified } else { Class::Classified }))
}

/// Distance (m) on the sphere, fast and exact enough for sensor ranges.
fn dist(a: &Unit, b: &Unit) -> f64 {
    let dlat = b.lat - a.lat;
    let dlon = math::wrap_pi(b.lon - a.lon) * math::cos(0.5 * (a.lat + b.lat));
    R_EARTH * math::sqrt(dlat * dlat + dlon * dlon)
}

/// Grid cell of about 55 km (0.5°) used to find the targets near a sensor.
const CELL: f64 = 0.5 * math::DEG;
fn cell(u: &Unit) -> (i32, i32) { ((u.lat / CELL).floor() as i32, (u.lon / CELL).floor() as i32) }

/// Grid of the alive units by cell (lot P10.78, performance): a dense table over the cells the
/// units span, so that the many cell lookups of a long-range sensor are an index, not a tree
/// search; a sparse map when the units are spread too wide for a table. Same lists, same order.
pub(crate) enum UnitGrid { Dense { i0: i32, j0: i32, rows: i32, cols: i32, cells: Vec<Vec<usize>> }, Sparse(BTreeMap<(i32, i32), Vec<usize>>) }
impl UnitGrid {
    pub(crate) fn build(units: &[&Unit]) -> UnitGrid {
        let alive: Vec<(usize, (i32, i32))> = units.iter().enumerate().filter(|(_, u)| u.alive).map(|(i, u)| (i, cell(u))).collect();
        let (mut i0, mut i1, mut j0, mut j1) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
        for (_, (ci, cj)) in &alive { i0 = i0.min(*ci); i1 = i1.max(*ci); j0 = j0.min(*cj); j1 = j1.max(*cj); }
        let (rows, cols) = (i64::from(i1) - i64::from(i0) + 1, i64::from(j1) - i64::from(j0) + 1);
        if alive.is_empty() || rows * cols > 1 << 20 {
            let mut m: BTreeMap<(i32, i32), Vec<usize>> = BTreeMap::new();
            for (i, c) in alive { m.entry(c).or_default().push(i); }
            return UnitGrid::Sparse(m);
        }
        let (rows, cols) = (rows as i32, cols as i32);
        let mut cells = vec![Vec::new(); (rows * cols) as usize];
        for (i, (ci, cj)) in alive { cells[((ci - i0) * cols + (cj - j0)) as usize].push(i); }
        UnitGrid::Dense { i0, j0, rows, cols, cells }
    }
    pub(crate) fn get(&self, c: &(i32, i32)) -> Option<&Vec<usize>> {
        match self {
            UnitGrid::Dense { i0, j0, rows, cols, cells } => {
                let (a, b) = (c.0 - i0, c.1 - j0);
                if a < 0 || b < 0 || a >= *rows || b >= *cols { return None; }
                let v = &cells[(a * cols + b) as usize];
                (!v.is_empty()).then_some(v)
            }
            UnitGrid::Sparse(m) => m.get(c),
        }
    }
}

/// What a detection measures: a position (sigma per axis, m), or a bearing from the sensor's
/// position (rad, sigma in rad) with the reach of that sensor (m).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Meas {
    Fix { lat: f64, lon: f64, alt: f64, sigma: f64 },
    Bearing { lat: f64, lon: f64, brg: f64, sigma: f64, reach: f64 },
}

/// One detection, before it is written into a picture. `target` serves only to group the
/// detections of one object within the same second (perfect correlation between the sensors of
/// a side within one second) and as bookkeeping; the association to tracks ignores it.
/// `observer`: the unit whose sensor made it (lot P7.3: routes it through that unit's network).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Seen { pub side: u8, pub observer: UnitId, pub target: UnitId, pub kind: SensorKind, pub domain: u8, pub class: Class, pub meas: Meas }

/// A pair of independent standard normal draws from two counter-based uniforms (Box–Muller).
fn gauss2(seed: u64, t: Tick, key: u64, target: UnitId) -> (f64, f64) {
    let u1 = uniform(seed, Stream::Detection, t.0, key | 1 << 48, u64::from(target.0)).max(1e-12);
    let u2 = uniform(seed, Stream::Detection, t.0, key | 2 << 48, u64::from(target.0));
    let (r, a) = (math::sqrt(-2.0 * math::ln(u1)), math::TAU * u2);
    (r * math::cos(a), r * math::sin(a))
}

/// Communication emitters by unit, each with its band (Hz) (lot P7.7).
type CommEmitters = BTreeMap<UnitId, Vec<(Emitter, (f64, f64))>>;

/// The detection step (1 Hz).
#[allow(clippy::too_many_arguments)]
pub(crate) fn detect(q: Query<&Unit, Without<super::transport::Aboard>>, clock: Res<Clock>, models: Res<SensorModels>, fits: Res<Fits>, sigs: Res<Signatures>,
                     weather: Res<super::WeatherData>, epoch: Res<super::Epoch>, land: Res<super::LandData>, acoustics: Res<Acoustics>, los: Res<LosMemo>,
                     jammers: Res<Jammers>, (bf, vehicles): (Res<super::combat::Battlefield>, Res<super::combat::Vehicles>), mut pics: ResMut<Pictures>, mut comms: ResMut<super::comms::Comms>,
                     (air, sea, hulls, sub_noise): (Res<super::AirModels>, Res<super::SeaModels>, Res<super::damage::Hulls>, Res<super::SubNoise>),
                     (gjam, mut mun): (Res<super::gnss::GnssJam>, ResMut<super::weapons::Munitions>)) {
    let t = clock.tick;
    let second = t.0 / 100;
    // Units in id order, with their domain; a grid of the alive ones.
    let mut units: Vec<&Unit> = q.iter().collect();
    units.sort_by_key(|u| u.id);
    let doms: Vec<u8> = units.iter().map(|u| domain_of(u)).collect();
    // Point 24.31: height of each ground target above its ground, its own when known.
    let tops: Vec<f64> = units.iter().map(|u| target_height(&vehicles, u.id)).collect();
    let eyes: Vec<f64> = units.iter().map(|u| eye_height(&vehicles, u.id)).collect();
    let grid = UnitGrid::build(&units);
    // Per unit, once (lot P10.78): cosine of the latitude for a cheap lower bound of the distance,
    // and the root of the antenna height for the horizon (same arithmetic as `horizon`).
    let coslat: Vec<f64> = units.iter().map(|u| math::cos(u.lat)).collect();
    // Packed copy of what the candidate loop tests first (side, domain, position): read without
    // following the pointer to each unit.
    let hot: Vec<(_, u8, f64, f64)> = units.iter().zip(&doms).map(|(u, d)| (u.side, *d, u.lat, u.lon)).collect();
    let root_h: Vec<f64> = units.iter().zip(&doms).map(|(u, d)| math::sqrt(height(u, *d).max(0.0))).collect();
    let mast: Vec<bool> = units.iter().map(|u| at_mast_depth(u)).collect();
    // Lot M30a (point 27.11): ships and submarines pinging with an active sonar now (source
    // level, band, depth of the transducer), heard by the passive sonars of the other side.
    // Registry 26.44 (rest): a helicopter's dipping sonar pinging while it is lowered (hovering
    // low, `navalops::dipping`) is heard the same way, from the depth of its transducer.
    let pinging: Vec<Option<(f64, usize, f64)>> = units.iter().zip(&doms).map(|(u, d)| {
        let dip = *d == AIR && super::navalops::dipping(u);
        if *d & (SURFACE | SUBSURFACE) == 0 && !dip { return None; }
        fits.0.get(&u.id)?.iter().filter(|f| f.on).filter_map(|f| models.0.get(f.model as usize))
            .filter(|m| m.kind == SensorKind::SonarActive).filter_map(|m| m.sonar).filter(|sp| sp.sl_active > 0.0 && (!dip || sp.depth > 0.0))
            .map(|sp| (sp.sl_active, (sp.active_band as usize).min(3), if sp.depth > 0.0 { sp.depth } else { (-u.alt).max(5.0) }))
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }).collect();
    // Emitters: flying or sailing units with radiating sensors switched on (for ESM).
    // Lot M30a (point 27.11): a submarine below its mast depth radiates nothing in the air.
    let emitting: BTreeMap<UnitId, Vec<Emitter>> = units.iter().zip(&doms).filter(|(u, d)| **d != 0 && (**d != SUBSURFACE || at_mast_depth(u))).filter_map(|(u, _)| {
        let v: Vec<Emitter> = fits.0.get(&u.id)?.iter().filter(|f| f.on).filter_map(|f| models.0.get(f.model as usize)?.emitter).collect();
        (!v.is_empty()).then_some((u.id, v))
    }).collect();
    // Jammers radiating (lot P5.6): they jam the radars and are heard by ESM like any emitter.
    let jam = jam_sources(units.iter().copied(), &jammers);
    let mut emitting = emitting;
    for j in &jam {
        let list = jammers.0.get(&j.unit).map(|v| v.iter().filter(|x| x.on).map(|x| Emitter { peak_power: x.power, gain_dbi: x.gain_db, frequency: 9e9, sector: math::PI }).collect::<Vec<_>>()).unwrap_or_default();
        emitting.entry(j.unit).or_default().extend(list);
    }
    // Per unit index (lot R4, performance): what the candidate loop looked up in trees for every
    // pair (emitters, signature), read once here. Same values, same order.
    let emit_idx: Vec<Option<&Vec<Emitter>>> = units.iter().map(|u| emitting.get(&u.id)).collect();
    let sig_idx: Vec<Option<u32>> = units.iter().map(|u| sigs.of.get(&u.id).copied()).collect();
    // Lots M17-M18 (points 1.6, 1.6 bis): radiated noise of the submarines without published
    // noise, by the plant in use (sub-battery-noise-v1, sub-noise-v1); registry 26.5: surface
    // ships by their speed (ship-noise-speed-v1).
    let battery_noise: Vec<Option<[[f64; 4]; 4]>> = units.iter().zip(&sig_idx)
        .map(|(u, k)| sub_noise_of(u, &sea.0, &sub_noise.0, k.and_then(|k| sigs.models.get(k as usize)))).collect();
    let esm = |m: &SensorModel, s: &Unit, tg: &Unit, j: usize, r: f64| esm_detect(m, s, tg, r, emit_idx[j]?);
    // Radios and data links transmitting (lot P7.7), and communications jammers: heard only by
    // the ESM able to intercept communications (band of the model), each emitter in its band.
    let comm_emitting: CommEmitters = {
        let cm = &*comms;
        let mut out: CommEmitters = BTreeMap::new();
        if !cm.esm_bands.is_empty() {
            for (id, _) in cm.talking.iter().filter(|(id, _)| !cm.silent.contains(id)) {
                let Some(fits) = cm.fits.get(id) else { continue };
                for f in fits {
                    let Some(m) = cm.models.get(f.model as usize) else { continue };
                    if !matches!(m.role, super::comms::CommRole::Voice | super::comms::CommRole::TacticalLink) || super::comms::is_wired(m.family) { continue; }
                    let p = super::comms::tx_power(m) * if m.lpi { math::pow(10.0, -super::comms::LPI_DB / 10.0) } else { 1.0 };
                    out.entry(*id).or_default().push((Emitter { peak_power: p, gain_dbi: 0.0, frequency: 0.5 * (m.band.0 + m.band.1), sector: math::PI }, m.band));
                }
            }
            for (id, js) in &cm.jammers {
                for j in js.iter().filter(|j| j.on) {
                    let band = if j.band == (0.0, 0.0) { (3e7, 3e9) } else { j.band };
                    out.entry(*id).or_default().push((Emitter { peak_power: j.erp, gain_dbi: 0.0, frequency: 0.5 * (band.0 + band.1), sector: math::PI }, band));
                }
            }
            // GNSS jammers switched on (lot P11.5.h), in their band, units of living units only.
            for id in gjam.jammers.keys().filter(|id| units.iter().any(|u| u.id == **id && u.alive)) {
                for e in super::gnss::emitters_of(&gjam, *id) { out.entry(*id).or_default().push(e); }
            }
        }
        out
    };
    let comm_esm = |model: u32, m: &SensorModel, tg: &Unit, r: f64| -> Option<(f64, Class)> {
        let band = comms.esm_bands.get(&model)?;
        // Omnidirectional antennas: the strongest emitter in band (no allocation, hot loop).
        let mut best = f64::NEG_INFINITY;
        for (e, b) in comm_emitting.get(&tg.id)? {
            if b.0 > band.1 || band.0 > b.1 { continue; }
            let lambda = 299_792_458.0 / e.frequency.max(1e6);
            best = best.max(10.0 * math::log10(e.peak_power.max(1e-3) * 1000.0) + e.gain_dbi + 20.0 * math::log10(lambda / (4.0 * math::PI * r.max(1.0))));
        }
        // A radio is recognised as such, not identified as a type of platform.
        let p = ((best - m.esm_dbm + 3.0) / 6.0).clamp(0.0, 1.0);
        (p > 0.0).then_some((p, Class::Detected))
    };
    let comm_idx: Vec<bool> = units.iter().map(|u| comm_emitting.contains_key(&u.id)).collect();
    let env = Light { weather: &weather.0, tick: t };
    let moon_fraction = crate::astro::moon_illumination(epoch.unix_start + t.0 as f64 * TICK_S);
    let utc = epoch.unix_start + t.0 as f64 * TICK_S;
    let month = crate::acoustic::month_of(utc);
    let sky = crate::astro::Sky::at(utc);
    // Each sensing unit is independent: computed in parallel, gathered in id order.
    let per_unit: Vec<Vec<Seen>> = (0..units.len()).into_par_iter().map(|i| {
        let mut seen = Vec::new();
        let s = units[i];
        if !s.alive || doms[i] == 0 { return seen; }
        let Some(list) = fits.0.get(&s.id) else { return seen };
        // Light at the sensor (lux), computed once per unit carrying optics.
        // Computed lazily (lot P10.78): only when an optical sensor actually looks at a target.
        let has_visual = list.iter().any(|f| models.0.get(f.model as usize).is_some_and(|m| m.kind == SensorKind::Visual));
        let mut light_cache: Option<f64> = None;
        let mut light = || *light_cache.get_or_insert_with(|| if has_visual {
            let (sun, moon, _) = sky.altitudes(s.lat, s.lon);
            crate::astro::illuminance(sun, moon, moon_fraction, weather.0.at(t, s.lat, s.lon).cloud_cover)
        } else { 1.0 });
        for (slot, f) in list.iter().enumerate() {
            let Some(m) = models.0.get(f.model as usize) else { continue };
            if matches!(m.kind, SensorKind::MineHunting | SensorKind::SideScan) { continue; }
            // Lot M12: a dipping sonar works only while its helicopter hovers low over the water.
            if doms[i] == AIR && m.sonar.is_some() && !super::navalops::dipping(s) { continue; }
            // Passive sensors are never "off" for emission control, only active ones; lot M30a
            // (point 27.21): a damaged or destroyed sensor, passive ones included, sees nothing.
            if !f.on && m.kind.emits() { continue; }
            if hulls.0.get(&s.id).and_then(|h| h.state_of(super::damage::SysKind::Sensor(slot as u16))).is_some_and(|st| st != super::damage::SysState::Ok) { continue; }
            let period = (m.scan.round() as u64).max(1);
            if !(second + u64::from(s.id.0) + slot as u64).is_multiple_of(period) { continue; }
            // An ESM hears radio emitters only when its model has a communications band.
            let esm_comms = m.kind == SensorKind::Esm && comms.esm_bands.contains_key(&f.model);
            let reach = (m.range_max / (CELL * R_EARTH)).ceil() as i32 + 1;
            let lon_reach = (f64::from(reach) / math::cos(s.lat).max(0.2)).ceil() as i32;
            let (ci, cj) = cell(s);
            for di in -reach..=reach {
                for dj in -lon_reach..=lon_reach {
                    let Some(cands) = grid.get(&(ci + di, cj + dj)) else { continue };
                    for &j in cands {
                        let (side_j, dom_j, lat_j, lon_j) = hot[j];
                        // Lot M30a (point 27.11): a submarine at mast depth that radiates is heard
                        // by radar detectors as a mast at the surface.
                        let esm_mast = m.kind == SensorKind::Esm && dom_j == SUBSURFACE && mast[j];
                        // Registry 26.44 (rest): a passive sonar hears the pings of a dipping
                        // sonar (its helicopter is located through the transducer in the water).
                        let dip_ping = m.kind == SensorKind::SonarPassive && dom_j == AIR && pinging[j].is_some();
                        if side_j == s.side || m.domains & (if esm_mast || dip_ping { SURFACE } else { dom_j }) == 0 { continue; }
                        // Cheapest bound first: the distance is at least R·|Δlat|.
                        if R_EARTH * (lat_j - s.lat).abs() * (1.0 - 1e-9) > m.range_max { continue; }
                        let tg = units[j];
                        // An ESM hears emitters only: the others are skipped before any geometry.
                        if m.kind == SensorKind::Esm && emit_idx[j].is_none() && !(esm_comms && comm_idx[j]) { continue; }
                        // Lower bound of the distance (the cosine of the mean latitude is at least the
                        // smaller of the two): pairs surely out of reach skip the exact distance.
                        let lb = R_EARTH * math::sqrt(math::sq(lat_j - s.lat) + math::sq(math::wrap_pi(lon_j - s.lon) * coslat[i].min(coslat[j])));
                        if lb > m.range_max { continue; }
                        let r = dist(s, tg);
                        if r > m.range_max { continue; }
                        let sonar = matches!(m.kind, SensorKind::SonarPassive | SensorKind::SonarActive);
                        // Sonar works in the water; every other sensor needs the line of sight.
                        if sonar {
                            if doms[i] & (SURFACE | SUBSURFACE) == 0 && doms[i] != AIR { continue; }
                        } else {
                            // Lot M30a (point 27.11): a submarine uses its masts (radar detector
                            // included) only at mast depth; a submerged target is out of sight
                            // except for a radar detector hearing its mast.
                            if doms[j] == SUBSURFACE && !esm_mast || doms[i] == SUBSURFACE && !mast[i] { continue; }
                            if r > 4120.0 * (root_h[i] + root_h[j]) { continue; }
                        }
                        let (p, class) = match m.kind {
                            SensorKind::Esm => match (esm(m, s, tg, j, r), comm_esm(f.model, m, tg, r)) {
                                (Some(a), Some(b)) => if b.0 > a.0 { (b.0, a.1) } else { a },
                                (Some(a), None) | (None, Some(a)) => a,
                                (None, None) => continue,
                            },
                            SensorKind::Visual | SensorKind::Infrared => {
                                let Some(sg) = sig_idx[j] else { continue };
                                // Ground targets (lot P6.4): moving, firing or hidden under cover.
                                let k = if doms[j] == LAND { bf.sign_factor(t, tg, land.0.cover(tg.lat, tg.lon)) } else { 1.0 };
                                // Lot P10.97: the slant range (it was the distance over the ground: an
                                // aircraft at 9 000 m saw a tank 3 km away as from the ground, at night too).
                                let r3 = math::sqrt(r * r + math::sq(s.alt.max(0.0) - tg.alt.max(0.0)));
                                optical(m, &sigs.models[sg as usize], s, tg, r3, light(), &env, k,
                                    if m.kind == SensorKind::Infrared { ir_factor(tg, &air.0, bearing(tg, s) - tg.hdg, on_afterburner(tg, &air.0)) } else { 1.0 })
                            }
                            SensorKind::SonarPassive | SensorKind::SonarActive if m.sonar.is_some() => {
                                let sp = m.sonar.expect("checked");
                                // (A dipping helicopter is heard by its pings only, not as a radiated noise.)
                                let heard = if doms[j] == AIR { 0.0 } else { sig_idx[j].map_or(0.0, |sg| sonar_pd(m, sp, &sigs.models[sg as usize], s, tg, r, &env, &acoustics, month, battery_noise[j].as_ref())) };
                                // Lot M30a (point 27.11): the pings of an active sonar carry far
                                // beyond its echoes (one-way loss): heard by passive sonars.
                                let ping = match (m.kind, pinging[j]) {
                                    (SensorKind::SonarPassive, Some(pg)) => ping_intercept_pd(sp, pg, s, tg, r, &env, &acoustics, month),
                                    _ => 0.0,
                                };
                                (heard.max(ping), Class::Detected)
                            }
                            SensorKind::Radar if m.radar.is_some() => {
                                let rcs = sig_idx[j].map(|k| sigs.models[k as usize].rcs).unwrap_or([0.0; 4]);
                                (radar_pd(m.radar.expect("checked"), m.emitter.as_ref(), &jam, &rcs, s, tg, doms[j], r, &env,
                                    m.domains & SAR != 0 && (second + u64::from(s.id.0) + slot as u64).is_multiple_of(SAR_PERIOD.max(period))),
                                    nctr_class(m, &rcs, s, tg, doms[j], r))
                            }
                            _ => (p_detect(m, r), Class::Detected),
                        };
                        if p <= 0.0 { continue; }
                        let draw = uniform(clock.seed, Stream::Detection, t.0, (u64::from(s.id.0) << 8) | slot as u64, u64::from(tg.id.0));
                        // Masking last: only for a draw that would detect (the cost is in the terrain).
                        // Between two ground units (lot P6.4): fine terrain profile and smoke.
                        let hidden = |s: &Unit, tg: &Unit| if doms[i] == LAND && doms[j] == LAND {
                            bf.smoke_blocks(t, (s.lat, s.lon), (tg.lat, tg.lon)) || ground_masked(land.0.as_ref(), &los, s, tg, eyes[i], tops[j])
                        } else { masked(land.0.as_ref(), &los, s, doms[i], tg, doms[j], r) };
                        if draw < p && (sonar || !hidden(s, tg)) {
                            let key = (u64::from(s.id.0) << 8) | slot as u64;
                            let meas = if matches!(m.kind, SensorKind::Esm | SensorKind::SonarPassive) {
                                let sigma = m.accuracy_angle.max(1e-4);
                                let brg = math::wrap_tau(bearing(s, tg) + sigma * gauss2(clock.seed, t, key, tg.id).0);
                                Meas::Bearing { lat: s.lat, lon: s.lon, brg, sigma, reach: m.range_max }
                            } else {
                                // Range and angle errors combined into a circular error (sigma per axis).
                                let sigma = 0.5 * (m.accuracy_range + r * m.accuracy_angle).max(10.0);
                                let (gn, ge) = gauss2(clock.seed, t, key, tg.id);
                                let (dn, de) = (sigma * gn, sigma * ge);
                                Meas::Fix { lat: tg.lat + dn / R_EARTH, lon: tg.lon + de / (R_EARTH * math::cos(tg.lat)).max(1.0), alt: tg.alt, sigma }
                            };
                            seen.push(Seen { side: s.side, observer: s.id, target: tg.id, kind: m.kind, domain: doms[j], class, meas });
                        }
                    }
                }
            }
        }
        seen
    }).collect();
    // Gathered in one allocation (lot R4: the growing vector was copied over and over).
    let mut seen: Vec<Seen> = Vec::with_capacity(per_unit.iter().map(Vec::len).sum());
    for v in per_unit { seen.extend(v); }
    // Lot P7.3: through the networks of the sides (delays, local memories).
    let seen = super::comms::route(&mut comms, seen, t);
    let objs: BTreeMap<UnitId, super::fusion::Obj> = units.iter().zip(&doms)
        .map(|(u, &domain)| (u.id, super::fusion::Obj { alive: u.alive, side: u.side, lat: u.lat, lon: u.lon, alt: u.alt, domain, platform: u.platform })).collect();
    let merged = super::fusion::update(&mut pics, seen, t, &objs);
    // P, 21/12/2026 (TA-02: an aircraft in the notch came back under new numbers, and the missiles
    // fired at those were left without a target): a missile aimed at a contact merged into another
    // now aims at the contact kept.
    if !merged.is_empty() {
        for m in mun.live.values_mut() {
            if let super::weapons::Aim::Contact(c) = m.aim
                && let Some(&(_, keep, _)) = merged.iter().find(|&&(s, _, d)| s == m.side && d == c) {
                m.aim = super::weapons::Aim::Contact(keep);
            }
        }
    }
}

/// Munitions in flight seen by each side's radars (lot P5.9): munition id → last tick seen.
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Threats(pub BTreeMap<u8, BTreeMap<u32, Tick>>);

impl Threats {
    /// Seen by the side within the last 3 s.
    pub fn seen(&self, side: u8, munition: u32, t: Tick) -> bool {
        self.0.get(&side).and_then(|m| m.get(&munition)).is_some_and(|&s| t.0.saturating_sub(s.0) <= 300)
    }
}

/// Radar detection of munitions in flight, once a second (lot P5.9): each radar switched on
/// sees the munitions of other sides above the sea within its range and horizon, with the
/// munition's cross-section (a sea-skimmer appears late, under the horizon until then).
#[allow(clippy::too_many_arguments)]
pub(crate) fn detect_munitions(q: Query<&Unit, Without<super::transport::Aboard>>, clock: Res<Clock>, models: Res<SensorModels>, fits: Res<Fits>, weather: Res<super::WeatherData>,
                               jammers: Res<Jammers>, wmodels: Res<super::weapons::WeaponModels>, mun: Res<super::weapons::Munitions>, mut threats: ResMut<Threats>) {
    let t = clock.tick;
    if mun.live.is_empty() {
        if !threats.0.is_empty() { threats.0.clear(); }
        return;
    }
    let mut units: Vec<&Unit> = q.iter().collect();
    units.sort_by_key(|u| u.id);
    let jam = jam_sources(units.iter().copied(), &jammers);
    let env = Light { weather: &weather.0, tick: t };
    for s in units.iter().filter(|u| u.alive) {
        let Some(list) = fits.0.get(&s.id) else { continue };
        let dom_s = domain_of(s);
        if dom_s == 0 || dom_s == SUBSURFACE { continue; }
        for (slot, f) in list.iter().enumerate() {
            if !f.on { continue; }
            let Some(m) = models.0.get(f.model as usize) else { continue };
            let (Some(rp), SensorKind::Radar) = (m.radar, m.kind) else { continue };
            if m.domains & AIR == 0 { continue; }
            for mu in mun.live.values().filter(|x| x.side != s.side && x.alt >= 0.0) {
                if threats.seen(s.side, mu.id, t) && threats.0.get(&s.side).and_then(|v| v.get(&mu.id)) == Some(&t) { continue; }
                let mut tg = **s;
                (tg.id, tg.lat, tg.lon, tg.alt, tg.hdg, tg.spd) = (UnitId(u32::MAX), mu.lat, mu.lon, mu.alt, mu.hdg, mu.spd);
                let r = dist(s, &tg);
                if r > m.range_max || r > horizon(height(s, dom_s), mu.alt.max(1.0)) { continue; }
                let sigma = wmodels.0.get(mu.weapon as usize).map(|w| w.rcs).filter(|x| *x > 0.0).unwrap_or(0.1);
                let p = radar_pd(rp, m.emitter.as_ref(), &jam, &[sigma; 4], s, &tg, AIR, r, &env, false);
                if p > 0.0 && uniform(clock.seed, Stream::Detection, t.0 ^ 0x5EED, (u64::from(s.id.0) << 8) | slot as u64, u64::from(mu.id)) < p {
                    threats.0.entry(s.side).or_default().insert(mu.id, t);
                }
            }
        }
    }
    // Forget the munitions gone.
    for v in threats.0.values_mut() { v.retain(|id, _| mun.live.contains_key(id)); }
}
