//! STORM equipment base (study E7, ADR-05).
//!
//! Every value carries its source and a confidence level (criterion R7). The base (DBS,
//! Database STORM) is the master copy: it is edited through its JSON form (`storm-tools
//! export-json` / `import-json`) and compiled to a binary file that the engine loads
//! directly. All quantities are SI (m, kg, s, m/s, m²).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub mod app6;
pub mod orbits;

/// Base format version; bumped on every incompatible change of these types. Format 25 (lot M28):
/// the structures of the imported data model are gone (detailed weapon sheets, mounts, magazines
/// and loadouts, imported protection, type codes and running gear, all empty in the reconstructed
/// base); ships carry their published draught, the published places of their sensors and their
/// helicopter deck (`PlatformPhysics`). Format 26 (lot diffusion 2): the satellite systems carry
/// their CelesTrak query instead of public elements (`SatelliteSystem::query`); the elements come
/// from an orbit file downloaded by the user (`orbits`). Format 27 (registry 26.79): damage-control
/// quality of the navies (`Base::damage_control`) and of the ship classes a source describes
/// (`PlatformPhysics::damage_control`).
pub const BASE_FORMAT: u32 = 29;

/// How much a value can be trusted (study E7 §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Confidence { Placeholder, Estimated, Manufacturer, Measured }

/// Where a value comes from.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Source {
    /// Imported source: value taken over when the base was first built, not yet replaced by a
    /// referenced one.
    Imported,
    /// Manual correction with a bibliographic reference.
    Manual { reference: String },
    /// Estimated from the average of comparable equipment of the same class.
    ClassTemplate { class: String },
    /// Class default, nothing better known.
    Default,
    /// Base reconstructed from open sources (storm-dbs, lot P10): `class` P (public source,
    /// `origin` = source id), C (STORM model, `origin` = model id) or E (analogy, `origin` = key
    /// of the comparable equipment). Added after the other variants: older bases still decode.
    Reconstructed { class: char, origin: String },
}

/// A value with its provenance. Merge priority (E7 §3): Manual > imported > class > default.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Traced<T> { pub value: T, pub source: Source, pub confidence: Confidence }

impl<T> Traced<T> {
    pub fn new(value: T, source: Source, confidence: Confidence) -> Self { Traced { value, source, confidence } }
    /// Rank of the source in the merge rule (higher wins).
    pub fn rank(&self) -> u8 {
        match self.source {
            Source::Reconstructed { .. } => 6,
            Source::Manual { .. } => 5,
            Source::Imported => 4,
            Source::ClassTemplate { .. } => 2,
            Source::Default => 1,
        }
    }
}

/// Keep the value with the higher merge rank; never let a lower rank overwrite a higher one.
pub fn merge<T>(current: Option<Traced<T>>, candidate: Option<Traced<T>>) -> Option<Traced<T>> {
    match (current, candidate) {
        (Some(a), Some(b)) => Some(if b.rank() > a.rank() { b } else { a }),
        (a, None) => a,
        (None, b) => b,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Domain { Air, Surface, Subsurface, Ground, Facility }

/// Seven armour faces of a ground vehicle (E7 §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Face { HullFront, HullSide, HullRear, TurretFront, TurretSide, TurretRear, Top }
pub const FACES: [Face; 7] = [Face::HullFront, Face::HullSide, Face::HullRear, Face::TurretFront, Face::TurretSide, Face::TurretRear, Face::Top];

/// A quantity by aspect (front, side, rear, top): radar cross-section (m²), detection range (m),
/// noise level (dB)… The unit is stated where the field is declared.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Aspects { pub front: f64, pub side: f64, pub rear: f64, pub top: f64 }

/// Signatures of a platform by aspect (format 6, lot P4.1), from the imported source. The E-M band radar
/// cross-section stays in `Platform::rcs`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Signatures {
    /// Radar cross-section in the A–D bands, 30 MHz – 2 GHz (m²).
    pub rcs_low: Option<Aspects>,
    /// Daylight visual detection and classification ranges in clear air (m). The imported source gives ranges,
    /// not contrasts (decision 3 of lot P4).
    pub visual_detection: Option<Aspects>,
    pub visual_classification: Option<Aspects>,
    /// Infrared detection and classification ranges (m).
    pub ir_detection: Option<Aspects>,
    pub ir_classification: Option<Aspects>,
    /// Radiated noise by band (dB re 1 µPa at 1 m): VLF (< 1 kHz), LF (1–5 kHz), MF (5–10 kHz),
    /// HF (10–500 kHz). Ships and submarines only.
    pub noise: Option<[Aspects; 4]>,
    /// Active sonar return, as in the imported source (unit unconfirmed: target strength in dB, or an area).
    pub sonar_active: Option<Aspects>,
}

/// Parameters of a radar mode (search or illumination). SI units except where noted.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RadarParams {
    /// Peak power (W), pulse width (s), pulse repetition frequency (Hz).
    pub peak_power: f64,
    pub pulse_width: f64,
    pub prf: f64,
    /// Beam widths (rad), horizontal and vertical.
    pub beam_h: f64,
    pub beam_v: f64,
    /// System noise figure (dB) and processing gain or loss (dB), as in the imported source.
    pub noise_db: f64,
    pub processing_db: f64,
    /// Receiver blind time after each pulse (s).
    pub blind_time: f64,
}

/// Electronic support measures (passive detection).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct EsmParams {
    /// Sensitivity (dB, imported value; dBm assumed, to be confirmed at P4.4), system loss (dB).
    pub sensitivity_db: f64,
    pub loss_db: f64,
    pub channels: u32,
    /// Identifies the emitter precisely (otherwise its type only).
    pub precise_id: bool,
}

/// Jammer (used from lot P5).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct EcmParams {
    pub gain_db: f64,
    /// Peak power (W), bandwidth (kHz, as the imported source gave it; the scenario loader's
    /// `jammer()` converts it to Hz).
    pub peak_power: f64,
    pub bandwidth: f64,
    pub targets: u32,
    /// Imported reduction of the kill probability (parametric, last resort).
    pub pok_reduction: f64,
}

/// Sonar parameters (dB values as in the imported source, distances in m, times in s).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SonarParams {
    pub source_level_db: f64,
    pub pulse_length: f64,
    pub directivity_db: f64,
    pub recognition_active_db: f64,
    pub recognition_passive_db: f64,
    /// Distance from the hydrophones to the ship's machinery (self-noise), towed cable length.
    pub machinery_distance: f64,
    pub tow_length: f64,
    /// Deployment depths (m, positive down) of towed, dipping and variable-depth sonars.
    pub depth_min: f64,
    pub depth_max: f64,
    /// Convergence zones exploited (imported count).
    pub convergence_zones: u32,
}

/// Full description of a sensor (format 6, lot P4.1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SensorDetail {
    /// Imported codes: type (sensor type code), role (sensor role code), generation (sensor generation code).
    pub type_code: u32,
    pub role: u32,
    pub generation: u32,
    /// Minimum range (m); altitude window of the targets (m, above ground and above sea level).
    pub range_min: f64,
    pub altitude_min: f64,
    pub altitude_max: f64,
    pub altitude_min_asl: f64,
    pub altitude_max_asl: f64,
    /// Time for one full scan (s).
    pub scan_interval: f64,
    /// Resolution in range (m), height (m) and angle (rad); bearing accuracy of a passive sensor (rad).
    pub resolution_range: f64,
    pub resolution_height: f64,
    pub resolution_angle: f64,
    pub bearing_accuracy: f64,
    /// Tracks handled at once: air, surface, submarine, illuminated.
    pub max_contacts: [u32; 4],
    /// Share of time the sensor works (0–1).
    pub availability: f64,
    /// Illumination band (Hz).
    pub frequency_illuminate: Option<(f64, f64)>,
    pub radar: Option<RadarParams>,
    pub radar_illuminate: Option<RadarParams>,
    pub esm: Option<EsmParams>,
    pub ecm: Option<EcmParams>,
    pub sonar: Option<SonarParams>,
    /// Zoom of the optics (visual, infrared): detection and classification.
    pub visual_zoom: Option<(f64, f64)>,
    pub ir_zoom: Option<(f64, f64)>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Armour {
    /// Equivalent RHA against kinetic penetrators (m), per face.
    pub kinetic: BTreeMap<Face, Traced<f64>>,
    /// Equivalent RHA against shaped charges (m), per face.
    pub shaped: BTreeMap<Face, Traced<f64>>,
    /// Explosive reactive armour type, if any.
    pub era: Option<Traced<String>>,
}

/// One platform (aircraft, ship, submarine, ground vehicle, facility).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Platform {
    /// Stable DBS key, e.g. `dbs:aircraft:268` (`dbs:<namespace>:<number>`).
    pub key: String,
    pub name: String,
    pub domain: Domain,
    /// Class label (source vocabulary, normalised later).
    pub class: String,
    /// ISO 3166 alpha-2 codes of the operating nations in the theatre.
    pub nations: Vec<String>,
    pub in_service: Option<Traced<(u16, u16)>>,
    pub length: Option<Traced<f64>>,
    pub width: Option<Traced<f64>>,
    pub height: Option<Traced<f64>>,
    pub mass: Option<Traced<f64>>,
    pub crew: Option<Traced<u32>>,
    pub max_speed: Option<Traced<f64>>,
    pub rcs: Option<Traced<Aspects>>,
    pub armour: Armour,
    /// Keys of the sensors fitted.
    pub sensors: Vec<String>,
    /// Keys of the weapons carried (mounts and magazines in a later increment).
    pub weapons: Vec<String>,
    /// Engines fitted, each with its performance table (format 5, lot P3.1). One source for the set.
    pub propulsion: Option<Traced<Vec<Engine>>>,
    /// Fuel and energy stores carried (format 5, lot P3.1).
    pub fuel: Option<Traced<Vec<Tank>>>,
    /// Signatures by aspect other than the E-M radar cross-section (format 6, lot P4.1).
    pub signatures: Option<Traced<Signatures>>,
    /// Ground vehicles: reactive and active protection, fire control, ammunition (format 8, lot P6.1).
    pub ground: Option<Traced<GroundKit>>,
    /// Communication means fitted, those of its mounts included (format 9, lot P7.1).
    pub comms: Vec<CommFit>,
}

/// What a communication means is for (format 9). Derived from the type code, name and grades.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CommRole {
    /// Voice radio: general position only, with delay.
    Voice,
    /// Tactical data link (Link 11, Link 16, CEC, national links): contacts with their accuracy.
    TacticalLink,
    /// Satellite communications: no distance limit.
    Satcom,
    /// Link of a guided weapon with its launcher (command datalink, wire).
    WeaponLink,
    /// Sonobuoy receiver or transmitter.
    Sonobuoy,
    /// Anything else (UAV control links, land lines).
    Other,
}

/// Imported quality grade (comm quality code): what can be passed on the link.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CommQuality { None, GeneralLocation, TacticalPicture, OffboardAaw, RemoteBmd, Video }

/// Imported refresh-rate grade (comm latency code).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CommLatency { None, Slow, Normal, Fast, Instant, Bmd }

/// Frequency band or medium (imported capabilities 3001–3203).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CommBand { Elf, Slf, Ulf, Vlf, Lf, Mf, Hf, Vhf, Uhf, Shf, Ehf, SatLeo, SatMeo, Acoustic }

/// Capabilities of a communication means (imported capability list).
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CommCaps {
    pub send_only: bool,
    pub receive_only: bool,
    /// Needs a line of sight (radio horizon and relief).
    pub line_of_sight: bool,
    pub degrades_with_range: bool,
    pub secure: bool,
    pub broadcast: bool,
    /// Low probability of interception: harder for enemy ESM to hear.
    pub lpi: bool,
    pub jam_resistant: bool,
    pub daisy_chain: bool,
    pub bands: Vec<CommBand>,
}

/// One communication means (format 9, lot P7.1). Range in metres; `None`: no distance limit (satellite).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Comm {
    /// Stable key, e.g. `dbs:comm:34`.
    pub key: String,
    pub name: String,
    /// Imported type code (comm type code and later codes).
    pub type_code: u32,
    pub role: CommRole,
    pub range: Option<Traced<f64>>,
    pub channels: u32,
    pub quality: Traced<CommQuality>,
    pub latency: Traced<CommLatency>,
    pub caps: CommCaps,
}

/// A communication means fitted to a platform.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommFit {
    pub comm: String,
    /// The platform relays the traffic of others on this means (imported relay flag).
    pub relay: bool,
    /// Where the fit comes from: imported record, a mount, or a class template (decision 4 of P7).
    pub source: Source,
    pub confidence: Confidence,
}

/// Explosive reactive armour family (format 8). `Light`: first generation (Kontakt-1 class),
/// shaped charges only; `Heavy`: Kontakt-5 class, also against long-rod penetrators;
/// `Relikt`: third generation, stronger against both.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EraKind { Light, Heavy, Relikt }

impl EraKind {
    pub fn parse(s: &str) -> Option<EraKind> {
        match s { "light" => Some(EraKind::Light), "heavy" => Some(EraKind::Heavy), "relikt" => Some(EraKind::Relikt), _ => None }
    }
}

/// Range finding of the main sight (imported classes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rangefinder { None, Simple, Optical, Laser }

/// Active protection: `Hard` intercepts the incoming missile or rocket (Arena, Trophy);
/// `Soft` blinds its guidance with a multispectral smoke screen (VIRSS class).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ApsKind { Hard, Soft }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aps { pub kind: ApsKind, pub shots: u32 }

/// Rounds carried for one weapon of one mount (imported loadout).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroundAmmo { pub mount: u32, pub weapon: String, pub he: u32, pub ap: u32, pub heat: u32, pub sabot: u32 }

/// What a ground vehicle fights with besides its armour (format 8, lot P6.1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroundKit {
    pub era_kind: Option<EraKind>,
    /// Reactive armour coverage per face, in `Face` order (imported index 0–20: relative chance and brick count).
    pub era: [u8; 7],
    pub aps: Option<Aps>,
    /// Smoke discharger salvos.
    pub smoke: u32,
    pub rangefinder: Rangefinder,
    /// Night vision grade (imported; 40 and above is thermal, higher is a later generation).
    pub vision: u32,
    /// Fire-control quality grade (imported 0–99) and stabiliser grade (0: none).
    pub fire_control: u32,
    pub stabiliser: u32,
    /// Size class (imported 0–6+), used for the signature until real dimensions are known.
    pub size: u8,
    pub amphibious: bool,
    pub ammo: Vec<GroundAmmo>,
    /// Published maximum speed in water (m/s), 0 when none is published (format 28, lot P20.1);
    /// `amphibious` is true exactly when it is positive.
    pub amphibious_speed: f64,
}

/// Direct-fire properties of a ground weapon (format 8, lot P6.1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct GroundWeapon {
    /// Range (m) at which the kinetic round's published penetration is given; 0 = muzzle.
    pub kinetic_range: f64,
    /// Tandem shaped charge (defeats reactive armour), top attack, anti-ERA long rod.
    pub tandem: bool,
    pub top_attack: bool,
    pub anti_era: bool,
    /// Weapon class and caliber or warhead size (imported, ordinal).
    pub class: String,
    pub warhead: u32,
}

/// Formation type (imported; lot P16.6 adds battery, battalion, squadron and site at the end, so
/// that the bases written before still read).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum FormationKind { Section, Platoon, Company, CombatGroup, Naval, BattalionHq, Battery, Battalion, Squadron, Site }

/// One element of a formation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Member {
    /// A vehicle in the base.
    Platform(String),
    /// A sub-formation (key).
    Formation(String),
    /// An element STORM does not simulate yet (infantry, towed gun…): imported name.
    Other(String),
}

/// A real order-of-battle formation (imported, format 8).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Formation {
    pub key: String,
    pub name: String,
    /// ISO code of the nation.
    pub nation: String,
    pub kind: FormationKind,
    /// Service window (year, month); `to` year 0 = still in service.
    pub from: (u16, u8),
    pub to: (u16, u8),
    pub members: Vec<Member>,
}

/// Engine family (imported propulsion type code).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EngineKind {
    Turbojet, Turbofan, Turboprop, Piston, Turboshaft,
    Diesel, Steam, GasTurbine, Nuclear, PumpJet, Gasoline, Personnel, Electric, AirIndependent,
    /// Any other imported code (weapons, static), kept as is.
    Other(u32),
}

impl EngineKind {
    pub fn from_code(code: u32) -> EngineKind {
        use EngineKind::*;
        match code {
            2001 => Turbojet, 2002 => Turbofan, 2003 => Turboprop, 2004 => Piston, 2005 => Turboshaft,
            3001 => Diesel, 3002 => Steam, 3003 => GasTurbine, 3004 => Nuclear, 3005 => PumpJet,
            3006 => Gasoline, 3007 => Personnel, 4001 => Electric, 4002 => AirIndependent,
            c => Other(c),
        }
    }
    /// Store an engine of this kind draws from; `None` for nuclear and muscle power.
    /// Electric motors draw from a lead-acid or a lithium-ion battery, whichever is carried.
    pub fn fuel(self) -> Option<&'static [FuelKind]> {
        use EngineKind::*;
        Some(match self {
            Turbojet | Turbofan | Turboprop | Turboshaft => &[FuelKind::Aviation],
            Piston | Gasoline => &[FuelKind::Gasoline, FuelKind::Aviation],
            Diesel => &[FuelKind::Diesel],
            Steam => &[FuelKind::Oil],
            GasTurbine | PumpJet => &[FuelKind::Gas, FuelKind::Diesel, FuelKind::Oil],
            Electric => &[FuelKind::Battery, FuelKind::LithiumIon],
            AirIndependent => &[FuelKind::AirIndependent],
            Nuclear | Personnel | Other(_) => return None,
        })
    }
}

/// Kind of store (imported fuel type code).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum FuelKind { Aviation, Diesel, Oil, Gas, Gasoline, Battery, AirIndependent, LithiumIon, Other(u32),
    /// Fuel carried as cargo by a replenishment ship for the others (lot M12): not burnt by the
    /// ship itself; appended so that bases of format 19 still read.
    Cargo }

impl FuelKind {
    pub fn from_code(code: u32) -> FuelKind {
        use FuelKind::*;
        match code {
            2001 => Aviation, 3001 => Diesel, 3002 => Oil, 3003 => Gas, 3006 => Gasoline,
            4001 => Battery, 4002 => AirIndependent, 4003 => LithiumIon, c => Other(c),
        }
    }
    /// True for stores measured in kilograms of fuel; batteries and AIP use imported energy units.
    pub fn is_mass(self) -> bool { !matches!(self, FuelKind::Battery | FuelKind::AirIndependent | FuelKind::LithiumIon | FuelKind::Cargo) }
}

/// Throttle setting of a performance row (imported 1–4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Throttle { Loiter, Cruise, Full, Flank }

impl Throttle {
    pub fn from_code(t: u32) -> Option<Throttle> {
        Some(match t { 1 => Throttle::Loiter, 2 => Throttle::Cruise, 3 => Throttle::Full, 4 => Throttle::Flank, _ => return None })
    }
}

/// One row of a performance table: speed and consumption at a throttle setting, inside an
/// altitude band (aircraft) or a depth band (submarines, negative altitudes); surface and
/// ground units have a single band at 0.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Performance {
    /// Band limits (m above sea level; negative below).
    pub alt_min: f64,
    pub alt_max: f64,
    pub throttle: Throttle,
    /// Speed reached at this setting (m/s).
    pub speed: f64,
    /// Consumption of the whole engine set at this setting: kg/s for fuels, imported energy units
    /// per second for batteries and AIP (same unit as the store capacity).
    pub consumption: f64,
}

/// A set of identical engines (one imported propulsion record).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Engine {
    /// Stable key, e.g. `dbs:propulsion:922`, or `template:<class>` for an estimate.
    pub key: String,
    pub name: String,
    pub kind: EngineKind,
    /// Number of engines in the set (at least 1).
    pub count: u32,
    /// Static thrust of the whole set at military power and with afterburner (N); jets only.
    pub thrust_military: Option<f64>,
    pub thrust_afterburner: Option<f64>,
    /// Specific fuel consumption at military power and with afterburner (kg/(N·s)).
    pub sfc_military: Option<f64>,
    pub sfc_afterburner: Option<f64>,
    /// Rows sorted by band then throttle.
    pub performance: Vec<Performance>,
}

/// A fuel or energy store.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tank {
    pub kind: FuelKind,
    /// kg for fuels; imported energy units for batteries and AIP (see `FuelKind::is_mass`).
    pub capacity: f64,
}

impl Platform {
    /// Distance (m) on the stores the engine set draws from, at the cruise setting of the most
    /// economical band, without reserve: the "ferry" range of the data.
    /// Uses the first engine set that burns a mass fuel carried by the platform.
    pub fn range_estimate(&self) -> Option<f64> {
        let engines = &self.propulsion.as_ref()?.value;
        let tanks = &self.fuel.as_ref()?.value;
        for e in engines {
            let Some(kinds) = e.kind.fuel() else { continue };
            let fuel: f64 = tanks.iter().filter(|t| t.kind.is_mass() && kinds.contains(&t.kind)).map(|t| t.capacity).sum();
            if fuel <= 0.0 { continue; }
            let per_m = e.performance.iter().filter(|r| r.throttle == Throttle::Cruise && r.consumption > 0.0)
                .map(|r| r.consumption / r.speed).min_by(f64::total_cmp);
            if let Some(k) = per_m { return Some(fuel / k); }
        }
        None
    }
}

impl Engine {
    /// Rows of the band containing `alt` (the nearest band when outside every band).
    pub fn band(&self, alt: f64) -> Vec<&Performance> {
        let inside: Vec<&Performance> = self.performance.iter().filter(|p| alt >= p.alt_min && alt <= p.alt_max).collect();
        if !inside.is_empty() { return inside; }
        let dist = |p: &Performance| if alt < p.alt_min { p.alt_min - alt } else { alt - p.alt_max };
        let best = self.performance.iter().map(dist).min_by(f64::total_cmp);
        match best { Some(d) => self.performance.iter().filter(|p| dist(p) == d).collect(), None => vec![] }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sensor {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub range_max: Option<Traced<f64>>,
    pub peak_power: Option<Traced<f64>>,
    pub frequency: Option<Traced<(f64, f64)>>,
    /// Full parameters (format 6, lot P4.1).
    pub detail: Option<Traced<SensorDetail>>,
    /// Radars: published detection range (m) at a 50 % chance per scan against 5 m² head-on
    /// (manual re-calibration, decision 8 of lot P4); `None` when unknown.
    pub reference_range: Option<Traced<f64>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Weapon {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub range_air_max: Option<Traced<f64>>,
    pub range_surface_max: Option<Traced<f64>>,
    pub range_land_max: Option<Traced<f64>>,
    pub mass: Option<Traced<f64>>,
    /// Muzzle penetration of the kinetic round (m RHA), when the weapon has one.
    pub penetration_kinetic: Option<Traced<f64>>,
    /// Penetration of the shaped-charge round (m RHA), independent of range.
    pub penetration_shaped: Option<Traced<f64>>,
    /// Published performance from open sources (format 7, key weapons of lot P5).
    pub published: Option<Traced<Published>>,
    /// Ground direct-fire properties (format 8, lot P6.1).
    pub ground: Option<Traced<GroundWeapon>>,
    /// Communication means of the weapon itself (its command datalink receiver, format 9).
    pub comms: Vec<String>,
}

/// Published performance of a weapon (SI). Absent values are not published.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Published {
    /// Target domain of `range`, index into `TARGET_DOMAINS`.
    pub domain: u8,
    /// Maximum range (m) and minimum range; range of the low-altitude profile or launch.
    pub range: f64,
    pub range_min: Option<f64>,
    pub low_range: Option<f64>,
    /// Launch altitude the range refers to, and the launch envelope (m, m/s).
    pub launch_altitude_ref: Option<f64>,
    pub launch_altitude: Option<Span>,
    pub launch_speed: Option<Span>,
    pub target_altitude: Option<Span>,
    pub cruise_altitude: Option<f64>,
    pub max_speed: Option<f64>,
    pub burn_time: Option<f64>,
    /// Launch mass and whole warhead mass (kg).
    pub mass: Option<f64>,
    pub warhead_mass: Option<f64>,
    pub torpedo: Option<TorpedoSpeeds>,
    pub note: String,
}

/// Interval of a quantity; 0 for an unknown bound.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Span { pub min: f64, pub max: f64 }

/// Target domains of the range, kill probability and launch tables, in this order.
pub const TARGET_DOMAINS: [&str; 4] = ["air", "surface", "land", "subsurface"];

/// Torpedo speeds (m/s) and ranges (m) at cruise and full speed.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TorpedoSpeeds { pub cruise_speed: f64, pub cruise_range: f64, pub full_speed: f64, pub full_range: f64 }

/// Calibrated energy model of a missile (lot P5.3, see `storm_core::missile`). SI units.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kinematics {
    /// Air-breathing (turbojet, ramjet) rather than rocket.
    pub air_breathing: bool,
    pub mass0: f64,
    pub mass_bo: f64,
    pub burn: f64,
    pub thrust: f64,
    pub area: f64,
    pub k_drag: f64,
    pub k_induced: f64,
    pub cn_max: f64,
    pub n_max: f64,
    pub v_min: f64,
    /// Sustainer impulse budget (N·s) of an air-breathing missile.
    pub budget: f64,
    /// Speed table by altitude band (alt min, alt max, m/s).
    pub table: Vec<(f64, f64, f64)>,
    /// Profile against surface and land targets: cruise altitude, terminal altitude and range.
    pub cruise_alt: f64,
    pub terminal_alt: f64,
    pub terminal_range: f64,
    /// Reference launch of the calibration: launch altitude and speed, initial path angle,
    /// target altitude and head-on closing speed.
    pub reference: (f64, f64, f64, f64, f64),
    /// Range aimed at (m), whether it is a published value, range reached, burnout speed.
    pub target_range: f64,
    pub published: bool,
    pub achieved: f64,
    pub burnout: f64,
}

/// The compiled base.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Base {
    pub format: u32,
    pub theatre: String,
    pub year: u16,
    pub platforms: Vec<Platform>,
    pub sensors: Vec<Sensor>,
    pub weapons: Vec<Weapon>,
    /// Order-of-battle formations of the theatre nations (format 8).
    pub formations: Vec<Formation>,
    /// Communication means referenced by the platforms and the weapons (format 9).
    pub comms: Vec<Comm>,
    /// Physical quantities of the reconstructed base (format 11, lot P10.3), by platform key:
    /// what replaces the imported scales.
    pub physics: BTreeMap<String, PlatformPhysics>,
    /// Same for weapons and munitions, by weapon key.
    pub weapon_physics: BTreeMap<String, WeaponPhysics>,
    /// Satellite systems of the space domain, with their public orbital elements (format 20,
    /// lot P11.2).
    pub satellites: Vec<SatelliteSystem>,
    /// Display texts (format 22, lot ML1): translated names and the provenance of every traced
    /// value; named hulls of the ship classes (format 23). Display only: the engine never reads them.
    pub texts: Texts,
    /// Stores and published configurations limited to some of the platform's nations (format 24,
    /// lot P16.8), by platform key: a British Typhoon carries ASRAAM, a German one IRIS-T.
    pub nation_limits: BTreeMap<String, NationLimits>,
    /// Damage-control quality of the navies (format 27, registry 26.79, decision of P of
    /// 10/12/2026), by ISO 3166 code: multiplier of the effectiveness of a ship's damage control,
    /// 1 for a navy not listed. From `countries/<code>.toml` of storm-dbs.
    pub damage_control: BTreeMap<String, Traced<f64>>,
    pub laser: LaserFlags,
}

/// Explicit capabilities by catalogue key. Missing entries use the legacy naming rules.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LaserFlags {
    pub guided: BTreeMap<String, bool>,
    pub designators: BTreeMap<String, bool>,
}

/// Nations allowed for some stores and configurations of a platform (format 24, lot P16.8): weapon
/// key or configuration key, then the ISO codes of the nations that use it. A store or a
/// configuration not listed is used by all the nations of the platform.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct NationLimits {
    pub stores: BTreeMap<String, Vec<String>>,
    pub loadouts: BTreeMap<String, Vec<String>>,
}

/// Display texts of the base (format 22, lot ML1.2), compiled from the `i18n/` folder of
/// storm-dbs and from the traced values of its files.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Texts {
    /// Names by full object key (`dbs:ground:t-90m`, `dbs:aircraft:rafale-m#loadout:air`), then
    /// by language (`en`, `fr`…): name and short name (empty when none).
    pub names: BTreeMap<String, BTreeMap<String, (String, String)>>,
    /// Provenance of the traced values, by full object key, in file order.
    pub fields: BTreeMap<String, Vec<FieldText>>,
    /// Registry entries cited by those values: identifier, then title, publisher and address.
    pub sources: BTreeMap<String, (String, String, String)>,
    /// Named ships and submarines of a class (format 23, lot P16.7), by full platform key, in
    /// file order: the scenario editor offers them as unit names.
    pub hulls: BTreeMap<String, Vec<Hull>>,
}

/// One ship or submarine of a class (format 23, lot P16.7): name, pennant number, year of
/// commissioning (0 when not given) and state in the base year (`active`, `refit`, `reserve`,
/// `trials`), from the `[[ship]]` tables of storm-dbs. Display only.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Hull {
    pub name: String,
    pub pennant: String,
    pub commissioned: u16,
    pub status: String,
}

/// Provenance of one traced value: its path in the file (`length`, `signature.rcs_front`,
/// `store[dbs:munition:mk-82].count`), class, value as written, and its texts by language
/// (French is the reference; other languages only when translated and up to date).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct FieldText {
    pub field: String,
    /// `P`, `C`, `E` or `I`.
    pub class: char,
    /// Value and unit as written in the file (`7.15 m`), empty for class I.
    pub value: String,
    /// Class P: source identifier and the page or section; class C: model and inputs; class E:
    /// key of the comparable object.
    pub source: String,
    pub reference: String,
    pub model: String,
    pub like: String,
    pub note: BTreeMap<String, String>,
    pub why: BTreeMap<String, String>,
}

impl Texts {
    /// Name of an object in a language: that language, then English, then `None` (the caller
    /// keeps the reference name of the data file).
    pub fn name(&self, key: &str, lang: &str) -> Option<&str> {
        let n = self.names.get(key)?;
        n.get(lang).or_else(|| n.get("en")).map(|(name, _)| name.as_str()).filter(|s| !s.is_empty())
    }
}

/// A satellite system (format 20, lot P11.2): reference orbit from the base and, since format 26
/// (lot diffusion 2), the CelesTrak query that finds the public two-line elements of its
/// satellites. The elements themselves are no longer in the base: they come from an orbit file
/// downloaded by the user (`orbits`), and a satellite without elements flies its reference orbit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct SatelliteSystem {
    pub key: String,
    pub name: String,
    /// Taxonomy category (`imint-optical-satellite`, `navigation-constellation`…) and mission.
    pub category: String,
    pub mission: String,
    pub nations: Vec<String>,
    /// Satellites in service and orbital planes.
    pub count: u32,
    pub planes: u32,
    /// Reference orbit: perigee and apogee heights (m), inclination (rad).
    pub perigee: f64,
    pub apogee: f64,
    pub inclination: f64,
    /// Ground resolution and swath (m), when known.
    pub resolution: Option<f64>,
    pub swath: Option<f64>,
    /// Optical satellites with an infrared channel: ground resolution at night (m, format 21,
    /// lot P11.4); none for a daylight-only camera.
    pub night_resolution: Option<f64>,
    /// CelesTrak query of the system's public elements (format 26), from its `[tle]` block.
    pub query: TleQuery,
}

/// CelesTrak query of a satellite system (format 26, `[tle]` block of `platforms/space/*.toml`):
/// a GP group (the whole constellation, e.g. `gps-ops`), else object names (CelesTrak `NAME=`
/// search: the name contains the text, case ignored, e.g. `CSG-`), else NORAD catalogue numbers.
/// The downloader asks for the group if any, else each name, else each number.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct TleQuery {
    pub group: Option<String>,
    pub names: Vec<String>,
    pub catnr: Vec<u32>,
}

/// A two-line element set with the name of its satellite.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Tle { pub name: String, pub line1: String, pub line2: String }

/// Physical quantities of a platform from the reconstructed base (format 11, lot P10.3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct PlatformPhysics {
    /// Empty mass (kg), wing area (m²), structural load factor limit (g).
    pub mass_empty: Option<Traced<f64>>,
    pub wing_area: Option<Traced<f64>>,
    pub load_factor: Option<Traced<f64>>,
    /// Weapons and decoys carried, with their published number (the reconstructed base has no
    /// mounts, magazines or loadout codes: one launcher per weapon type).
    pub stores: Vec<StoreFit>,
    /// Ships and submarines: TNT-equivalent explosive mass (kg) that puts the ship out of action.
    pub staying_power: Option<Traced<f64>>,
    /// Launchers or magazines shared by several store types (format 12, lot P10 lot 29): the total
    /// is published, the split is chosen by the scenario or the player.
    pub store_groups: Vec<StoreGroup>,
    /// Aircraft: largest mass of weapons and stores it can carry (kg, format 14, lot P10.76).
    pub payload_max: Option<Traced<f64>>,
    /// Installations and soft ground systems: what they are for, when they are put out of action
    /// and how long they take to repair (format 15, lot P10.92).
    pub structure: Option<Traced<Structure>>,
    /// Aircraft: configurations published by a source (format 17, lot P10.107), offered by the
    /// scenario editor; none of them is a default.
    pub loadouts: Vec<LoadoutConfig>,
    /// Aircraft carriers: flight deck and standard air wing (format 19, lot 123 ter).
    pub flight_deck: Option<Traced<FlightDeck>>,
    /// Ships and submarines: published draught (m, format 25, lot M28, point 3.10).
    pub draught: Option<Traced<f64>>,
    /// Ships: published place of a sensor on the hull (format 25, lot M28, point 1b.1), by sensor
    /// key: the slice of the damage model, `SLICE_FORE` to `SLICE_AFT`. A sensor not listed is
    /// placed by the rule of the scenario loader (`sensor-place-v1`).
    pub sensor_places: Vec<(String, u8)>,
    /// Ships: helicopter deck and hangar (format 25, lot M28, point 3.10), from the published
    /// `helicopters` text; display only.
    pub helicopters: Option<Traced<HeloDeck>>,
    /// Ships and submarines: damage-control quality of the class when a source describes it
    /// (format 27, registry 26.79); it takes precedence over the navy's (`Base::damage_control`).
    pub damage_control: Option<Traced<f64>>,
    /// Carrying capacity of a vehicle, aircraft or ship (format 28, lot P20.1): persons, payload
    /// mass and vehicles it can take aboard; `None` for a platform that carries nothing.
    pub transport: Option<Traced<TransportCapacity>>,
}

/// What a carrier can take aboard (format 28, lot P20.1). Each limit is checked on its own; a
/// limit of 0 means the carrier takes none of that kind.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct TransportCapacity {
    /// Persons (published `troops`).
    pub persons: u32,
    /// Payload mass (kg) available for carried vehicles and units.
    pub mass_kg: f64,
    /// Vehicles taken aboard at once (published deck or well capacity); 0 for a carrier of persons only.
    pub vehicles: u32,
}

/// Slices of a ship's damage model, from the bow (same numbering as `storm_core::engine::damage`).
pub const SLICE_FORE: u8 = 0;
pub const SLICE_CENTRE: u8 = 1;
pub const SLICE_MACHINERY: u8 = 2;
pub const SLICE_AFT: u8 = 3;

/// Helicopters a ship carries (format 25): how many, and whether it has a hangar (a deck alone
/// otherwise).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct HeloDeck { pub count: u32, pub hangar: bool }

/// Flight deck of an aircraft carrier (format 19, lot 123 ter): what the engine needs to launch and
/// recover its aircraft, and the published air wing offered by the scenario editor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FlightDeck {
    /// Catapults (0 for a ski-jump or a helicopter deck).
    pub catapults: u32,
    /// Shortest interval between two launches of the ship (s).
    pub launch_interval: f64,
    /// Aircraft the ship can carry (hangar and deck).
    pub aircraft_max: u32,
    /// Standard air wing: aircraft keys and numbers.
    pub air_wing: Vec<(String, u32)>,
}

/// A published configuration of an aircraft (lot P10.107): stores and numbers, with its source.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoadoutConfig { pub key: String, pub name: String, pub items: Vec<(String, u32)>, pub source: String }

/// What an installation or a soft ground system is for (format 15, lot P10.92): the function lost
/// when it is put out of action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum StructureFn {
    /// Aircraft of its side based within 3 km can neither take off nor land.
    Runway,
    AircraftShelter,
    Hangar,
    /// Aircraft of its side based within 3 km are not refuelled.
    FuelTank,
    Depot,
    Industrial,
    Barracks,
    Command,
    /// Radar, launcher, truck without a combat kit: sensors off and weapons blocked.
    GroundSystem,
}

/// Out-of-action rule of an installation or a soft ground system (format 15, lot P10.92). Game
/// hypotheses from templates.toml of storm-dbs, not vulnerability data.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Structure {
    pub function: StructureFn,
    /// Share of its damage points lost that puts it out of action (0 to 1).
    pub threshold: f64,
    /// Time to bring it back into action (s).
    pub repair: f64,
}

/// Places shared by several store types (vertical-launch cells, torpedo stowage): published
/// capacity, members, and the member that takes the whole capacity when nothing is chosen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoreGroup { pub key: String, pub name: String, pub capacity: Traced<u32>, pub members: Vec<String>, pub default: String }

/// A weapon type carried by a platform, and how many.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoreFit {
    pub weapon: String,
    pub count: Traced<u32>,
    pub group: Option<String>,
    /// Firing arcs of a mount (format 14, lot P10.76): 16 sectors of 22.5° clockwise from the bow,
    /// bit i for sector i; 0 when not given (all round).
    pub arcs: u16,
}

/// Family of a weapon of the reconstructed base (STORM taxonomy).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeaponClass { Missile, Gun, Rocket, Bomb, Torpedo, Chaff, Flare, AcousticDecoy,
    /// Indirect fire on a ballistic trajectory (format 13, lot P10.64): howitzers, artillery rockets,
    /// ballistic missiles.
    Indirect,
    /// Explosive charge of a unit that rams its target and blows up against it (lot P10.103 ter):
    /// explosive drone boats.
    Contact,
    /// Naval mine laid on the sea floor (lot M11): appended so that bases of format 19 still read.
    /// For a mine, `range_min` / `range_max` hold the published laying depths (m), `speed` the top
    /// laying speed of a surface ship and `cep` that of a submarine (m/s).
    Mine,
    /// Drop tank (registry 46.1): carried on a pylon, never fired; appended so that bases of
    /// format 28 still read. For a tank, `range_max` holds the fuel it carries (kg) and `mass` its
    /// mass full (kg: empty plus fuel), as weighed against the aircraft payload.
    DropTank }

/// Terminal guidance of a weapon of the reconstructed base.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Guidance { ActiveRadar, SemiActive, Infrared, Optical, AntiRadiation, Acoustic, Command, Unguided,
    /// Active radar seeker steering the interceptor into its target (lot M11, PAC-3): appended so
    /// that bases of format 19 still read.
    HitToKill }

/// Physical quantities of a weapon or munition from the reconstructed base (format 11).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct WeaponPhysics {
    /// Mass of the warhead and of its explosive fill (kg).
    pub warhead_mass: Option<Traced<f64>>,
    pub explosive_mass: Option<Traced<f64>>,
    pub class: Option<WeaponClass>,
    pub guidance: Option<Guidance>,
    /// Target domains it engages (air, surface, land, subsurface).
    pub targets: [bool; 4],
    pub range_max: Option<Traced<f64>>,
    pub range_min: Option<Traced<f64>>,
    /// Top (or cruise) speed, muzzle velocity for a gun (m/s).
    pub speed: Option<Traced<f64>>,
    /// Rounds per second of a gun.
    pub rate_of_fire: Option<Traced<f64>>,
    /// Missile kinematics fitted on the published range and speed.
    pub kinematics: Option<Traced<Kinematics>>,
    /// Range at which the seeker acquires its target (m).
    pub seeker_range: Option<Traced<f64>>,
    /// Circular error probable of an indirect-fire weapon at its maximum range (m, format 13):
    /// constant for a guided round, proportional to the range for an unguided one.
    pub cep: Option<Traced<f64>>,
    /// Launch (or round) mass (kg, format 14): weighed against the aircraft payload.
    pub mass: Option<Traced<f64>>,
    /// Flight endurance of a loitering munition (s, format 16, lot P10.96): it searches its zone
    /// that long before it falls.
    pub endurance: Option<Traced<f64>>,
    /// Published single-shot kill probability (0–1, format 18, lot P10.109) of a command-guided
    /// missile: the engine derives its guidance error from it (command-noise-v1).
    pub single_shot_pk: Option<Traced<f64>>,
}

#[derive(Debug)]
pub enum BaseError { Io(std::io::Error), Decode(String), Format(u32) }
impl std::fmt::Display for BaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BaseError::Io(e) => write!(f, "cannot read base: {e}"),
            BaseError::Decode(e) => write!(f, "corrupt base: {e}"),
            BaseError::Format(v) => write!(f, "base format {v} not supported (expected {BASE_FORMAT})"),
        }
    }
}
impl std::error::Error for BaseError {}

impl Base {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = bincode::serialize(self).expect("base serialisation cannot fail");
        if self.format == 28 {
            if self.laser == LaserFlags::default() {
                // Preserve the equipment identifier of an unmodified legacy base.
                let len = bincode::serialize(&self.laser).expect("empty laser flags").len();
                bytes.truncate(bytes.len() - len);
            } else {
                bytes[..4].copy_from_slice(&BASE_FORMAT.to_le_bytes());
            }
        }
        bytes
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Base, BaseError> {
        // The format is the first field (u32, little-endian): an older base is named as such
        // rather than reported as corrupt. Format 25 (lot M28, point 1b.2) dropped the structures of
        // the imported data model, so the bases of formats 24 and before are no longer read: they
        // are recompiled from storm-dbs (`storm-tools dbs-compile`).
        if bytes.len() >= 4 {
            let v = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            if v == 28 {
                // Format 29 appends the two maps to the format 28 payload.
                let mut raw = bytes.to_vec();
                raw.extend(bincode::serialize(&LaserFlags::default()).expect("empty laser flags"));
                return bincode::deserialize(&raw).map_err(|e| BaseError::Decode(e.to_string()));
            }
            if v != BASE_FORMAT { return Err(BaseError::Format(v)); }
        }
        let b: Base = bincode::deserialize(bytes).map_err(|e| BaseError::Decode(e.to_string()))?;
        if b.format != BASE_FORMAT { return Err(BaseError::Format(b.format)); }
        Ok(b)
    }
    pub fn load(path: &std::path::Path) -> Result<Base, BaseError> {
        Base::from_bytes(&std::fs::read(path).map_err(BaseError::Io)?)
    }
    pub fn platform(&self, key: &str) -> Option<&Platform> { self.platforms.iter().find(|p| p.key == key) }
    pub fn comm(&self, key: &str) -> Option<&Comm> { self.comms.iter().find(|c| c.key == key) }
    /// Whether a unit of this nation carries this store of the platform (lot P16.8): always when
    /// the nation is not known or the store is not limited.
    pub fn store_allowed(&self, platform: &str, weapon: &str, nation: Option<&str>) -> bool {
        allowed(self.nation_limits.get(platform).and_then(|l| l.stores.get(weapon)), nation)
    }
    /// Damage-control quality of a ship of this platform and nation (registry 26.79): the class's
    /// if a source describes it, else the navy's, else 1.
    pub fn damage_control(&self, platform: &str, nation: Option<&str>) -> f64 {
        self.physics.get(platform).and_then(|p| p.damage_control.as_ref())
            .or_else(|| nation.and_then(|n| self.damage_control.get(n)))
            .map_or(1.0, |t| t.value)
    }
    /// Same for a published configuration of the platform.
    pub fn loadout_allowed(&self, platform: &str, loadout: &str, nation: Option<&str>) -> bool {
        allowed(self.nation_limits.get(platform).and_then(|l| l.loadouts.get(loadout)), nation)
    }
    /// Registry 26.11: a published configuration a unit of `nation` may take: the configuration
    /// itself allowed to that nation and every store in it as well (a configuration without a
    /// list of nations may still hold a store that only some nations use).
    pub fn loadout_usable(&self, platform: &str, l: &LoadoutConfig, nation: Option<&str>) -> bool {
        self.loadout_allowed(platform, &l.key, nation) && l.items.iter().all(|(w, _)| self.store_allowed(platform, w, nation))
    }
}

fn allowed(list: Option<&Vec<String>>, nation: Option<&str>) -> bool {
    match (list, nation) { (Some(l), Some(n)) => l.iter().any(|x| x == n), _ => true }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_band_and_codes() {
        let row = |lo: f64, hi: f64, t, v| Performance { alt_min: lo, alt_max: hi, throttle: t, speed: v, consumption: 1.0 };
        let e = Engine { key: "k".into(), name: "n".into(), kind: EngineKind::from_code(2002), count: 1,
            thrust_military: None, thrust_afterburner: None, sfc_military: None, sfc_afterburner: None,
            performance: vec![row(0.0, 3657.6, Throttle::Cruise, 240.0), row(3657.6, 7315.2, Throttle::Cruise, 250.0)] };
        assert_eq!(e.kind, EngineKind::Turbofan);
        assert_eq!(e.band(5000.0)[0].speed, 250.0);
        assert_eq!(e.band(12000.0)[0].speed, 250.0);
        assert_eq!(e.band(-50.0)[0].speed, 240.0);
        assert_eq!(FuelKind::from_code(4001), FuelKind::Battery);
        assert!(!FuelKind::Battery.is_mass() && FuelKind::Diesel.is_mass());
        assert_eq!(EngineKind::Diesel.fuel(), Some(&[FuelKind::Diesel][..]));
        assert_eq!(Throttle::from_code(4), Some(Throttle::Flank));
    }

    fn t(v: f64, s: Source) -> Option<Traced<f64>> { Some(Traced::new(v, s, Confidence::Estimated)) }

    #[test]
    fn merge_keeps_highest_rank() {
        let class = t(65.0, Source::ClassTemplate { class: "tank".into() });
        let imported = t(74.0, Source::Imported);
        assert_eq!(merge(class.clone(), imported.clone()).unwrap().value, 74.0);
        assert_eq!(merge(imported, class).unwrap().value, 74.0);
        let manual = t(67.0, Source::Manual { reference: "manufacturer sheet".into() });
        assert_eq!(merge(t(74.0, Source::Imported), manual).unwrap().value, 67.0);
    }

    #[test]
    fn round_trip_and_format_check() {
        let b = Base { format: BASE_FORMAT, theatre: "test".into(), year: 2026, platforms: vec![], sensors: vec![], weapons: vec![], formations: vec![], comms: vec![], physics: BTreeMap::new(), weapon_physics: BTreeMap::new(), satellites: vec![], texts: Texts::default(), nation_limits: BTreeMap::new(), damage_control: BTreeMap::new(), laser: Default::default() };
        assert_eq!(Base::from_bytes(&b.to_bytes()).unwrap(), b);
        let mut legacy = b.to_bytes();
        legacy.truncate(legacy.len() - bincode::serialize(&LaserFlags::default()).unwrap().len());
        legacy[..4].copy_from_slice(&28_u32.to_le_bytes());
        let decoded = Base::from_bytes(&legacy).unwrap();
        assert_eq!(decoded.format, 28);
        assert_eq!(decoded.laser, LaserFlags::default());
        assert_eq!(decoded.to_bytes(), legacy);
        let mut explicit = b.clone();
        explicit.laser.guided.insert("test".into(), false);
        explicit.laser.designators.insert("optic".into(), true);
        assert_eq!(Base::from_bytes(&explicit.to_bytes()).unwrap(), explicit);
        let mut old = b.clone();
        old.format = 0;
        assert!(matches!(Base::from_bytes(&old.to_bytes()), Err(BaseError::Format(0))));
    }
}
