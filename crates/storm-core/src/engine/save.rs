//! Save, resume and replay (lot P1.6–P1.7, ADR-08).
//!
//! - A save is the full world image: versioned binary (bincode), compressed with `lz4_flex`
//!   (pure Rust, fast: decision of P, 17/11/2026), behind a magic header and a format number
//!   so an unknown file or version is refused with a clear message, never a crash.
//! - Taking the image is a copy between two ticks (`Engine::snapshot`); serialising and
//!   writing can run on another thread (`Snapshot::to_bytes` does not touch the engine).
//! - Replay = initial image + journal of orders: re-applying each order at its journaled tick
//!   reproduces the run bit for bit. Key frames every 15 simulated minutes allow seeking.

use super::{AirModels, Clock, Engine, Epoch, GroundModels, Routes, JournalEntry, Orders, SeaModels, Stats, Unit, WeatherData};
use crate::time::Tick;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;
use crate::ground::Land;

const MAGIC: &[u8; 8] = b"STORMSAV";
/// Save format; bumped on every incompatible change (migrations then become explicit).
/// Format 2 (lot P3): fuel, energy and flight state in units; flight, sea and ground models, weather
/// and sea state in the image. Format 3 (lot P4): sensor models, sensors fitted and the tactical
/// picture of each side. Format 4 (lot P4.7): tracks by contact number, with velocity, bearings
/// and fix. Formats 2 and 3 are still read (format 3 tracks are carried over, format 2 has no
/// sensors). Format 5 (lot P5.2): weapon models, arsenals, munitions in flight and the
/// engagement log; format 4 is read with no weapons. Format 6 (lot P6.2): road routes being
/// driven, destroyed bridges, the combat mass of the ground models and the formations (P6.3); format 5 is read with none.
/// Format 7 (lot P6.4–P6.8): ground combat (vehicles, direct-fire models, smoke, shots) and air-defence batteries; format 6 is read with none.
/// Format 10 (lot P9.3): attack orders; format 9 is read with none. Format 11 (lot P9.3 bis):
/// vehicles kept off the roads; format 10 is read with none. Format 12 (lot P9.5): doctrine by
/// level; format 11 is read with none. Format 15 (lot P9.5): emission postures by level; format 14
/// is read with none. Format 16 (lot P10.92): out-of-action rules and outages; format 15 is read with none.
/// Format 17 (lot P10.95): air bases (stocks, rearming, shelters); format 16 is read with none.
/// Format 20 (lot 123 ter): flight decks and their aircraft; format 19 is read with none.
/// Format 21 (lot 131): end conditions of the scenario and the end reached; format 20 is read with none.
/// Format 22 (lots M11-M12): mines, minelaying, fuel cargo, replenishments, dips; format 21 is read with none.
/// Format 23 (lot M10): ship damage by compartment (eight zones, slices, bulkheads, keel); the six
/// zones of formats 22 and before are converted.
/// Format 28 (lot P11.5.c): GNSS jammers, zones and active sources; format 27 is read with none.
/// Format 32 (lot P12.1): geopolitics (escalation ladder, requests, territories); format 31 is read with none.
/// Format 33 (lot P12.4): cyber operations; format 32 is read with none.
/// Format 34 (lot P15): shapes of the weather zones (soft edges, shower cells, fronts); format 33
/// is read with plain zones.
/// Format 35 (lot ED3 bis): polygon zones and itineraries; format 34 is read with none.
/// Format 36 (point 7.1): weapon employment doctrine; format 35 is read with none.
/// Format 37 (point 3.9): ship counters and moored mines; format 36 is read with none.
/// Format 38 (point 7.4): mission links, waiting missions, link events, coordination groups;
/// formats 9 to 37 are read with missions unlinked.
/// Format 39 (series 1, points 7.14 to 7.16): strike planning (flights, launch threshold, times
/// on target, launches of the long-range launchers); format 38 and before are read with none.
/// Format 40 (point 3.9, lot M15): mines dangerous to their own side; format 39 and before are
/// read with none.
/// Format 41 (point 7.2): air tactics (options by side and unit, cranks, notches, emission control
/// by threat, attack profiles); format 40 and before are read with none.
/// Format 42 (point 7.4, IA2.4): air logistics (options, configurations, tankers, reserves,
/// reliefs, refuellings); format 41 and before are read with none.
/// Format 45 (lot M25, point 7.9): hold of the depth reflex of the submarines (last threat and
/// last surface contact by boat); format 44 and before are read with none.
/// Format 46 (lot M26, point 26.22): weapon-locating radars and the firing points they located;
/// point 7.7: what each AI commander commands (delegation, allies); format 45 and before are read
/// with none.
/// Format 47 (lot M28, point 1b.1): published places of the ships' sensors; format 46 and before
/// are read with none (the rule places them, as before).
/// Format 48 (lot M29, point 27.39): since when each "tenir" or "interdire" objective has been
/// held and when each side entered its phase; format 47 and before are read with none (the
/// objectives held at the load count from then).
/// Format 49 (registry 26.32): the journal may hold the delegation orders `Command::DelegateUnit`
/// and `Command::Delegate` (appended last); registry 26.42: the fuel of a base's stock is kept
/// among its items (`damage::FUEL_ITEM`). Same layout as format 48, which is read as it is.
/// Format 50 (lot M31d, points 26.22, 26.24 and 26.10): artillery setting up and shoot and scoot,
/// timing references of the custom flight plans, escort jamming, refuelling points in the flight
/// plans (a variant appended to the waypoint kinds); formats 49 and before are read with none.
/// Format 51 (registry 26.18, 26.35 (g)): the journal may hold `Command::DeclareChannel` and
/// `Command::RetaskMission`, the engagement log `Event::Rearmed` (appended last). Same layout as
/// format 50, which is read as it is.
/// Format 52 (lot P12.7 follow-up, registry 27.3): the engagement log may hold `Event::Aimed`, the
/// journal `Command::StayOnGround` and `Command::TakeOff` (all appended last). Same layout as format
/// 51, which is read as it is.
/// Format 53 (lot V0b): the header holds the fingerprint of the equipment base the save was
/// made with (`base_fingerprint`, u64 after the format number, 0 when not recorded), so that a
/// save made with another base is reported at loading (a warning, decision of P of 08/12/2026). Same image as format 52, which is read as it
/// is (without fingerprint). Format 53 also appends the operator links of the drones and the state of
/// those that lost their link (registry 27.7a); formats 38 to 52 are read with none.
/// Format 54 (lot V0d, F-05/F-141): the save may carry, after its image, the initial image of the
/// simulation (a complete save of its first tick) for the replay from the start: a trailer
/// `origin bytes | origin length u64 | ORIGIN_MAGIC`. Without it the file is a format 53 file
/// with another number; formats 53 and before are read as they are (no initial image).
/// Format 54 also appends the zones of engagement and the postures by contact (F-34,
/// `weapons::RoeExt`) at the end of the image; the journal may hold `Command::DefineRoeZone`,
/// `AddRoeZonePoint`, `RemoveRoeZone` and `SetPosture` (appended last). Formats 38 to 53 are read with none.
/// Format 54 also appends the declarative scenario events (F-132: their state, the units held for
/// them, the journal of the firings), read as none for formats 38 to 53.
/// Format 54 also lets the missions be of the kinds mine laying, mine clearance and convoy (F-30,
/// variants appended last) and appends their state (`navmissions::NavMissions`), read as none
/// for formats 38 to 53.
/// Format 54 also appends the missions attached to objectives and the groups formed during the
/// simulation (`groups::GroupOps`); the journal may hold their orders and the mission events
/// `ObjectiveEnded` (appended last). Read as none for formats 38 to 53.
/// Format 54 also lets the missions be electronic support missions (`MissionKind::EwSupport`,
/// appended last); they add no field to the image.
/// Format 54 also lets the missions be screens and fire supports (requirement F-31, `MissionKind::Screen`
/// and `Support`, appended last) and appends their state (contacts reported, fires served, events;
/// `land_missions`, `landmis::LandMissions`) last, after `group_ops`. Read as none for formats 38 to 53.
/// Format 54 also appends the unmanned underwater vehicles carried by ships (registry 24.29,
/// `uuvops::UuvOps`, after `land_missions`); the journal may hold `Command::LaunchUuv` and
/// `Command::RecoverUuv` (appended last). Read as none for formats 38 to 53.
/// Format 54 also appends the acoustic generation of the sea models (registry 26.5, sub-noise-v2,
/// `SubNoise`, after `uuv_ops`). Read as none for formats 38 to 53 (unspecified: intermediate).
/// Format 55 (registry 24.39): appends the objects covered by each contact (`sense::TrackCover`,
/// after `sub_noise`), put back into the tracks at loading; formats 38 to 54 are read with none
/// (empty sets: a contact whose object is destroyed passes on by the association gate only, as
/// before). The acoustic generations were never released in a format 54 save: format 54 files
/// are read without them too (completed with the default, like formats 38 to 53).
/// Format 55 also appends the damage-control quality of the ships (registry 26.79,
/// `damage::DamageControl`, after `track_cover`). Read as none (every ship at 1) for formats 38 to
/// 54 (never released in a format 54 save either).
/// Format 56 (lot P18.2b): appends the loadouts ordered by aircraft and their outcome
/// (`airlog::UnitLoadouts`, after `damage_control`); the journal may hold
/// `Command::SetUnitLoadout` (appended last). Read as none for formats 38 to 55.
/// Format 57 (lot P20): appends the units carried (`transport::Carried`) and the transport state
/// (`transport::Lift`: capacities, loads, embarkings waiting, set-down orders), after
/// `unit_loadouts`; the journal and the engagement log may hold `Command::Embark`,
/// `Command::Disembark`, `Command::Airdrop` and `Event::Carry` (appended last). Read as none for
/// formats 38 to 56.
/// Format 58 (lot P20.11): appends to `transport::Lift` the units an AI carrier set down
/// (`dismounted`, its last field, the image's last field too). Read as none for format 57.
/// Format 59 (registry 46.16): appends the escort orders (`follow::Follows`, the image's last
/// field); the journal may hold `Command::Follow` (appended last). Read as none for formats 38
/// to 58.
/// Format 60 appends optional strike release lines.
/// Format 61 (lot P26): the objectives may be "neutraliser" ones (`ObjectiveKind::Neutralize`,
/// appended last); same layout as format 60, whose files are read unchanged.
/// Format 62 (TA-07): the objectives may be "interdire" ones with a tolerance
/// (`ObjectiveKind::DenyAtMost`, appended last); same layout as format 61, read unchanged.
/// Format 63 (TA-07): appends the rounds kept from automatic fire (`weapons::FireReserve`, the
/// image's last field). Read as none for formats 38 to 62.
/// Format 64 (registry 48.4): the journal may hold `Command::SetMissionArea` (appended last).
/// Same layout as format 63, read unchanged.
/// Format 65 (lot P36): the journal may hold `Command::EditObjective`, `Command::SetFireReserve`
/// and `Command::CopyMissionShape`, and the player's objectives may be `PlayerObjective::Neutralize`
/// or `PlayerObjective::DenyAtMost` (all appended last). Same layout as format 64, read unchanged.
/// Format 66 (P37b): append explicit laser capabilities by model id.
/// Format 67 (lot P39b, registry 51.11): appends the ammunition economy by side and by unit
/// (`weapons::AmmoEconomy`, the image's last field); the journal may hold
/// `Command::SetAmmoEconomy` (appended last). Read as none for formats 38 to 66, except a
/// format 66 save written by the provisional P39b branch, which carried it as an optional trailing
/// extension after the laser capabilities, laid out as this field: read when present. Also
/// appends the game rules of the air tactics (`airtactics::AirRules`, registry 48.15 and 48.17,
/// set by `Command::SetAirTactic`), read as none before format 67.
/// Format 68 (registry 24.20): the FPV attack adds `WeaponKind::Fpv`, `Event::Fpv` and `Event::FpvGone`,
/// appended last; same image as format 67, an FPV of an older save has no charge.
pub const SAVE_FORMAT: u32 = 68;
/// End mark of the trailer holding the initial image (format 54).
const ORIGIN_MAGIC: &[u8; 8] = b"STORMORG";
/// First format that may carry the initial image.
const ORIGIN_FORMAT: u32 = 54;
/// Largest uncompressed image accepted at loading (1 GiB; a large theatre is a few tens of MB).
pub const MAX_IMAGE: usize = 1 << 30;
/// First format whose header holds the base fingerprint.
const BASE_ID_FORMAT: u32 = 53;
/// Key frame period: 15 simulated minutes.
pub const KEYFRAME_TICKS: u64 = 15 * 60 * 100;

/// The world image.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub seed: u64,
    pub tick: Tick,
    /// Units in `UnitId` order.
    pub units: Vec<Unit>,
    pub next_seq: u64,
    pub pending: Vec<((Tick, u64), super::Command)>,
    pub journal: Vec<JournalEntry>,
    pub stats: Stats,
    pub air_models: AirModels,
    pub weather: WeatherData,
    pub sea_models: SeaModels,
    pub ground_models: GroundModels,
    pub epoch: Epoch,
    pub routes: Routes,
    pub sensor_models: super::sense::SensorModels,
    pub fits: super::sense::Fits,
    pub pictures: super::sense::Pictures,
    pub signatures: super::sense::Signatures,
    pub weapon_models: super::weapons::WeaponModels,
    pub arsenals: super::weapons::Arsenals,
    pub munitions: super::weapons::Munitions,
    pub engagements: super::weapons::EngageLog,
    pub harms: super::weapons::Harms,
    pub jammers: super::sense::Jammers,
    pub hulls: super::damage::Hulls,
    pub roe: super::weapons::Roe,
    pub threats: super::sense::Threats,
    pub drives: super::Drives,
    pub broken_bridges: super::BrokenBridges,
    pub ground_masses: super::GroundMasses,
    pub formations: super::Formations,
    pub battlefield: super::combat::Battlefield,
    pub vehicles: super::combat::Vehicles,
    pub direct_models: super::combat::DirectModels,
    pub batteries: super::weapons::Batteries,
    /// Communication means, networks, detections in transit (format 8, lot P7).
    pub comms: super::comms::Comms,
    /// AI commanders: orders in transit, states, decision log (format 9, lot P8).
    pub ai: super::ai::AiData,
    /// Objectives, phases and missions (format 9, lot P8.2).
    pub plans: super::missions::Plans,
    /// Attack orders of the player (format 10, lot P9.3).
    pub attacks: super::weapons::Attacks,
    /// Ground vehicles kept off the roads (format 11, lot P9.3 bis).
    pub off_road: super::OffRoad,
    /// Rules set on missions and formations (format 12, lot P9.5).
    pub doctrine: super::weapons::Doctrine,
    /// Realism of the networks, fixed at the start (format 13, lot P9.9).
    pub realism: super::comms::Realism,
    /// Rules by domain of contact (format 14, lot P9.5).
    pub domain_roe: super::weapons::DomainRoe,
    /// Emission postures set on sides, missions and formations (format 15, lot P9.5).
    pub level_emcon: super::sense::LevelEmcon,
    /// Out-of-action rules and outages (format 16, lot P10.92).
    pub structures: super::damage::Structures,
    /// Air bases: munition stocks, rearming, shelters (format 17, lot P10.95).
    pub airbases: super::damage::Airbases,
    /// Loitering munitions: endurance by weapon type (format 18, lot P10.96).
    pub loiter: super::weapons::Loiterers,
    /// Resupply by transport aircraft (format 19, lot P10.98).
    pub logistics: super::logistics::Logistics,
    /// Flight decks and their aircraft (format 20, lot 123 ter).
    pub decks: super::decks::Decks,
    /// End conditions and the end reached (format 21, lot 131).
    pub ends: super::ends::Ends,
    /// Mines, laying, fuel cargo, replenishments, dips (format 22, lots M11-M12).
    pub naval: super::navalops::NavalOps,
    /// Space: satellites, passes over the theatre (format 24, lot P11.2; categories, format 25).
    pub space: super::space::Space,
    /// Space intelligence: requests, products (format 26, lot P11.4; option "no delay", format 27).
    pub intel: super::intel::SpaceIntel,
    /// GNSS jammers, zones and active sources (format 28, lot P11.5.c).
    pub gnss: super::gnss::GnssJam,
    /// Satellite communications jamming, drones steered by satellite (format 29, lot P11.6.e/f).
    pub satcom: super::satcom::SatcomJam,
    /// Early warning of ballistic missile launches (format 30, lot P11.7).
    pub early_warning: super::early_warning::EarlyWarning,
    /// Counter-space (format 31, lot P11.8).
    pub counter_space: super::counterspace::CounterSpace,
    /// Geopolitics (format 32, lot P12.1).
    pub geopolitics: super::geopol::Geopolitics,
    /// Cyber operations (format 33, lot P12.4).
    pub cyber: super::cyber::Cyber,
    /// Shapes of the weather zones, in zone order (format 34, lot P15).
    pub weather_shapes: Vec<crate::weather::Shape>,
    /// Polygon zones of objectives and missions, itineraries of units (format 35, lot ED3 bis).
    pub shapes: super::shapes::Shapes,
    /// Weapon employment doctrine (format 36, point 7.1).
    pub weapon_doctrine: super::weapons::WeaponDoctrine,
    /// Ship counters and moored mines (format 37, point 3.9).
    pub mine_settings: super::navalops::MineSettings,
    /// Strike planning (format 39, series 1).
    pub strike_plans: super::strikes::StrikePlans,
    /// Mines dangerous to their own side (format 40, point 3.9).
    pub mine_risk: super::navalops::MineRisk,
    /// Air tactics (format 41, point 7.2).
    pub air_tactics: super::airtactics::AirTactics,
    /// Air logistics (format 42, point 7.4).
    pub air_logistics: super::airlog::AirLogistics,
    /// Depth reflex of the submarines (format 43, point 26.14).
    pub sub_reflex: super::subreflex::SubReflex,
    /// Relief from the base: options and borrowed aircraft (format 43, point 26.11).
    pub air_logistics_ext: super::airlog::AirLogExt,
    /// Channels through minefields (format 43, point 25.3).
    pub mine_channels: super::navalops::MineChannels,
    /// Custom flight plans of the air missions (format 44, point 7.12).
    pub flight_plans: super::flightplan::FlightPlans,
    /// Hold of the depth reflex (format 45, lot M25).
    pub sub_hold: super::subreflex::SubHold,
    /// Weapon-locating radars (format 46, lot M26).
    pub weapon_locating: super::weaponloc::WeaponLocating,
    /// What each AI commander commands (format 46, point 7.7).
    pub ai_scopes: super::ai::AiScopes,
    /// Published places of the ships' sensors (format 47, lot M28).
    pub sensor_places: super::damage::SensorPlaces,
    /// Objectives held without a break and phase starts (format 48, point 27.39).
    pub objective_holds: super::missions::ObjectiveHolds,
    /// Artillery setting up and shoot and scoot (format 50, lot M31d, point 26.22).
    pub emplacement: super::emplace::Emplacement,
    /// Timing references of the flight plans and escort jamming (format 50, lot M31d, points 26.24 and 26.10).
    pub plan_ext: super::flightplan::PlanExt,
    /// Operator links of the drones: registered drones and lost links (format 53, registry 27.7a).
    pub link_loss: super::linkloss::LinkLoss,
    /// Zones of engagement and postures by contact (format 54, F-34).
    pub roe_ext: super::weapons::RoeExt,
    /// Declarative scenario events (format 54, requirement F-132).
    pub scenario_events: super::events::ScenarioEvents,
    /// Naval missions: mines laid, layers, lanes searched, convoy ships (format 54, requirement F-30).
    pub nav_missions: super::navmissions::NavMissions,
    /// Missions attached to objectives, groups formed during the simulation (format 54, lot V0d).
    pub group_ops: super::groups::GroupOps,
    /// Screen and fire-support missions: contacts reported, events (format 54, requirement F-31).
    pub land_missions: super::landmis::LandMissions,
    /// Unmanned underwater vehicles carried by ships (format 54, registry 24.29).
    pub uuv_ops: super::uuvops::UuvOps,
    /// Acoustic generation of the sea models (format 55, registry 26.5, sub-noise-v2).
    pub sub_noise: super::SubNoise,
    /// Objects covered by each contact (format 55, registry 24.39); also put in the tracks of
    /// `pictures` when the image is read.
    pub track_cover: super::sense::TrackCover,
    /// Damage-control quality of the ships (format 55, registry 26.79).
    pub damage_control: super::damage::DamageControl,
    /// Loadouts ordered by aircraft and their outcome (format 56, lot P18.2b).
    pub unit_loadouts: super::airlog::UnitLoadouts,
    /// Units carried by others (format 57, lot P20); their `Aboard` marker is set again at loading.
    pub carried: super::transport::Carried,
    /// Capacities, loads, embarkings waiting and set-down orders (format 57, lot P20).
    pub lift: super::transport::Lift,
    /// Escort orders (format 59, registry 46.16).
    pub follows: super::follow::Follows,
    pub release_lines: super::strikes::ReleaseLines,
    /// Rounds kept from automatic fire (format 63, TA-07).
    pub fire_reserve: super::weapons::FireReserve,
    pub laser: super::support::LaserFlags,
    /// Ammunition economy by side and by unit (format 67, registry 51.11).
    pub ammo_economy: super::weapons::AmmoEconomy,
    /// Game rules of the air tactics by side and by unit (format 67, registry 48.15 and 48.17).
    pub air_rules: super::airtactics::AirRules,
}

/// Formats 33 to 37 (after the trailing additions are appended): missions without links.
#[derive(Deserialize)]
struct SnapshotV37 { seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>, stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes, sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures, weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions, engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::Hulls, roe: super::weapons::Roe, threats: super::sense::Threats, drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations, battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries, comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad, doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon, structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics, decks: super::decks::Decks, ends: super::ends::Ends, naval: super::navalops::NavalOps, space: super::space::Space, intel: super::intel::SpaceIntel, gnss: super::gnss::GnssJam, satcom: super::satcom::SatcomJam, early_warning: super::early_warning::EarlyWarning, counter_space: super::counterspace::CounterSpace, geopolitics: super::geopol::Geopolitics, cyber: super::cyber::Cyber, weather_shapes: Vec<crate::weather::Shape>, shapes: super::shapes::Shapes, weapon_doctrine: super::weapons::WeaponDoctrine, mine_settings: super::navalops::MineSettings }

/// Format 32 image (lots P12.1-P12.3): no cyber.
#[derive(Deserialize)]
struct SnapshotV32 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::Hulls,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics,
    decks: super::decks::Decks, ends: super::ends::Ends, naval: super::navalops::NavalOps, space: super::space::Space, intel: super::intel::SpaceIntel,
    gnss: super::gnss::GnssJam, satcom: super::satcom::SatcomJam, early_warning: super::early_warning::EarlyWarning,
    counter_space: super::counterspace::CounterSpace, geopolitics: super::geopol::Geopolitics,
}

/// Format 31 image (lot P11.8): no geopolitics.
#[derive(Deserialize)]
struct SnapshotV31 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::Hulls,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics,
    decks: super::decks::Decks, ends: super::ends::Ends, naval: super::navalops::NavalOps, space: super::space::Space, intel: super::intel::SpaceIntel,
    gnss: super::gnss::GnssJam, satcom: super::satcom::SatcomJam, early_warning: super::early_warning::EarlyWarning,
    counter_space: super::counterspace::CounterSpace,
}

/// Format 30 image (lot P11.7): no counter-space.
#[derive(Deserialize)]
struct SnapshotV30 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::Hulls,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics,
    decks: super::decks::Decks, ends: super::ends::Ends, naval: super::navalops::NavalOps, space: super::space::Space, intel: super::intel::SpaceIntel,
    gnss: super::gnss::GnssJam, satcom: super::satcom::SatcomJam, early_warning: super::early_warning::EarlyWarning,
}

/// Format 29 image (lot P11.6): no early warning.
#[derive(Deserialize)]
struct SnapshotV29 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::Hulls,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics,
    decks: super::decks::Decks, ends: super::ends::Ends, naval: super::navalops::NavalOps, space: super::space::Space, intel: super::intel::SpaceIntel,
    gnss: super::gnss::GnssJam, satcom: super::satcom::SatcomJam,
}

/// Format 28 image (lot P11.5): no satellite communications jamming.
#[derive(Deserialize)]
struct SnapshotV28 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::Hulls,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics,
    decks: super::decks::Decks, ends: super::ends::Ends, naval: super::navalops::NavalOps, space: super::space::Space, intel: super::intel::SpaceIntel,
    gnss: super::gnss::GnssJam,
}

/// Format 27 image (lot P11.4, option "no delay"): no GNSS jamming.
#[derive(Deserialize)]
struct SnapshotV27 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::Hulls,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics,
    decks: super::decks::Decks, ends: super::ends::Ends, naval: super::navalops::NavalOps, space: super::space::Space, intel: super::intel::SpaceIntel,
}

/// Format 26 image (lot P11.4): space intelligence without the "no delay" option.
#[derive(Deserialize)]
struct SnapshotV26 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::Hulls,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics,
    decks: super::decks::Decks, ends: super::ends::Ends, naval: super::navalops::NavalOps, space: super::space::Space, intel: super::intel::SpaceIntelV26,
}

/// Format 25 image (lot P11.3): no space intelligence.
#[derive(Deserialize)]
struct SnapshotV25 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::Hulls,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics,
    decks: super::decks::Decks, ends: super::ends::Ends, naval: super::navalops::NavalOps, space: super::space::Space,
}

/// Format 24 image (lot P11.2): satellites without category.
#[derive(Deserialize)]
struct SnapshotV24 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::Hulls,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics,
    decks: super::decks::Decks, ends: super::ends::Ends, naval: super::navalops::NavalOps, space: super::space::SpaceV24,
}

/// Format 23 image: no space.
#[derive(Deserialize)]
struct SnapshotV23 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::Hulls,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics,
    decks: super::decks::Decks, ends: super::ends::Ends, naval: super::navalops::NavalOps,
}

/// Format 22 image (lots M11-M12): ship damage in six zones.
#[derive(Deserialize)]
struct SnapshotV22 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics,
    decks: super::decks::Decks, ends: super::ends::Ends, naval: super::navalops::NavalOps,
}

/// Format 21 image (lot 131): no naval operations.
#[derive(Deserialize)]
struct SnapshotV21 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics,
    decks: super::decks::Decks, ends: super::ends::Ends,
}

/// Format 20 image (lot 123 ter): no end conditions.
#[derive(Deserialize)]
struct SnapshotV20 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics,
    decks: super::decks::Decks,
}

/// Format 19 image (lot P10.98): no flight decks.
#[derive(Deserialize)]
struct SnapshotV19 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers, logistics: super::logistics::Logistics,
}

/// Format 18 image (lot P10.96): no logistics.
#[derive(Deserialize)]
struct SnapshotV18 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases, loiter: super::weapons::Loiterers,
}

/// Format 17 image (lot P10.95): no loitering munitions.
#[derive(Deserialize)]
struct SnapshotV17 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures, airbases: super::damage::Airbases,
}

/// Format 16 image (lot P10.92): no air bases.
#[derive(Deserialize)]
struct SnapshotV16 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
    structures: super::damage::Structures,
}

/// Format 15 image (lot P9.5): no out-of-action rules.
#[derive(Deserialize)]
struct SnapshotV15 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe, level_emcon: super::sense::LevelEmcon,
}

/// Format 14 image (lot P9.5): no emission postures by level.
#[derive(Deserialize)]
struct SnapshotV14 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism, domain_roe: super::weapons::DomainRoe,
}

/// Format 13 image (lot P9.9): no rules by domain.
#[derive(Deserialize)]
struct SnapshotV13 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine, realism: super::comms::Realism,
}

/// Format 12 image (lot P9.5): no realism settings.
#[derive(Deserialize)]
struct SnapshotV12 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
    doctrine: super::weapons::Doctrine,
}

/// Format 11 image (lot P9.3 bis): no doctrine by level.
#[derive(Deserialize)]
struct SnapshotV11 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks, off_road: super::OffRoad,
}

/// Format 10 image (lot P9.3): no road choice.
#[derive(Deserialize)]
struct SnapshotV10 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37, attacks: super::weapons::Attacks,
}

/// Format 9 image (lot P8): no attack orders.
#[derive(Deserialize)]
struct SnapshotV9 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms, ai: super::ai::AiData, plans: super::missions::PlansV37,
}

/// Format 8 image (lot P7): no AI.
#[derive(Deserialize)]
struct SnapshotV8 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
    comms: super::comms::Comms,
}

/// Format 7 image (lot P6): no communications.
#[derive(Deserialize)]
struct SnapshotV7 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
    battlefield: super::combat::Battlefield, vehicles: super::combat::Vehicles, direct_models: super::combat::DirectModels, batteries: super::weapons::Batteries,
}

/// Format 6 image (lot P6.2–P6.3): no ground combat.
#[derive(Deserialize)]
struct SnapshotV6 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
    drives: super::Drives, broken_bridges: super::BrokenBridges, ground_masses: super::GroundMasses, formations: super::Formations,
}

/// Format 5 image (lot P5): no road routes.
#[derive(Deserialize)]
struct SnapshotV5 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
    weapon_models: super::weapons::WeaponModels, arsenals: super::weapons::Arsenals, munitions: super::weapons::Munitions,
    engagements: super::weapons::EngageLog, harms: super::weapons::Harms, jammers: super::sense::Jammers, hulls: super::damage::HullsV22,
    roe: super::weapons::Roe, threats: super::sense::Threats,
}

/// Format 4 image (lot P4.7–P4.10): no weapons.
#[derive(Deserialize)]
struct SnapshotV4 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: super::sense::Pictures, signatures: super::sense::Signatures,
}

/// Format 2 image (lot P3), read and completed with empty sensor data.
#[derive(Deserialize)]
struct SnapshotV2 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
}

/// Format 3 image (lot P4.2–P4.6): pictures keyed by object, tracks without velocity.
#[derive(Deserialize)]
struct SnapshotV3 {
    seed: u64, tick: Tick, units: Vec<Unit>, next_seq: u64, pending: Vec<((Tick, u64), super::Command)>, journal: Vec<JournalEntry>,
    stats: Stats, air_models: AirModels, weather: WeatherData, sea_models: SeaModels, ground_models: GroundModels, epoch: Epoch, routes: Routes,
    sensor_models: super::sense::SensorModels, fits: super::sense::Fits, pictures: BTreeMap<u8, PictureV3>, signatures: super::sense::Signatures,
}
#[derive(Deserialize)]
struct PictureV3 { tracks: BTreeMap<super::UnitId, TrackV3>, next_contact: u32 }
#[derive(Deserialize)]
struct TrackV3 {
    contact: u32, first: Tick, last: Tick, lat: f64, lon: f64, alt: f64, hdg: f64, spd: f64, error: f64,
    class: super::sense::Class, domain: u8, by: u8, hits: u32,
}

#[derive(Debug, PartialEq)]
pub enum SaveError { NotASave, Format(u32), Corrupt(String) }

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveError::NotASave => write!(f, "not a STORM save file"),
            SaveError::Format(v) => write!(f, "save format {v} not supported (this version reads format {SAVE_FORMAT})"),
            SaveError::Corrupt(e) => write!(f, "corrupt save: {e}"),
        }
    }
}
impl std::error::Error for SaveError {}

/// Fingerprint of an equipment base (FNV-1a 64 bits of its compiled bytes, never 0), written in
/// the saves (format 53) to recognise the base they were made with.
pub fn base_fingerprint(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h.max(1)
}

impl Snapshot {
    /// Save bytes without a base fingerprint (0: not recorded).
    pub fn to_bytes(&self) -> Vec<u8> {
        self.to_bytes_for(0)
    }

    /// Save bytes recording the fingerprint of the equipment base in use (`base_fingerprint`).
    pub fn to_bytes_for(&self, base: u64) -> Vec<u8> {
        self.to_bytes_with(base, None)
    }

    /// Save bytes with the base fingerprint and, when given, the initial image of the simulation
    /// (format 54: the bytes of a save of its first tick, for the replay from the start).
    pub fn to_bytes_with(&self, base: u64, origin: Option<&[u8]>) -> Vec<u8> {
        let raw = bincode::serialize(self).expect("snapshot serialisation cannot fail");
        let mut out = Vec::with_capacity(raw.len() / 2 + 24 + origin.map_or(0, |o| o.len() + 16));
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&SAVE_FORMAT.to_le_bytes());
        out.extend_from_slice(&base.to_le_bytes());
        out.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
        if let Some(o) = origin {
            // Only the image of the origin is kept (never an origin of the origin).
            let o = Self::without_origin(o);
            out.extend_from_slice(o);
            out.extend_from_slice(&(o.len() as u64).to_le_bytes());
            out.extend_from_slice(ORIGIN_MAGIC);
        }
        out
    }

    /// Bounds of the initial-image trailer of a format 54 save: (start of the origin, start of
    /// the trailer's length), or None when the save has none.
    fn origin_span(b: &[u8], v: u32, at: usize) -> Result<Option<(usize, usize)>, SaveError> {
        if v < ORIGIN_FORMAT || b.len() < at + 16 || &b[b.len() - 8..] != ORIGIN_MAGIC { return Ok(None); }
        let len_at = b.len() - 16;
        let n = u64::from_le_bytes(b[len_at..len_at + 8].try_into().expect("8 bytes"));
        let n = usize::try_from(n).map_err(|_| SaveError::Corrupt("initial image too large".into()))?;
        if n > len_at - at || n < 12 { return Err(SaveError::Corrupt("initial image cut short".into())); }
        let from = len_at - n;
        if &b[from..from + 8] != MAGIC { return Err(SaveError::Corrupt("initial image not a save".into())); }
        Ok(Some((from, len_at)))
    }

    /// The save bytes without their initial-image trailer, if any.
    fn without_origin(b: &[u8]) -> &[u8] {
        match Self::header(b).and_then(|(v, at)| Self::origin_span(b, v, at)) {
            Ok(Some((from, _))) => &b[..from],
            _ => b,
        }
    }

    /// The initial image carried by a save (format 54 and later), as the bytes of a save of the
    /// simulation's first tick; None for an older save or one written without it.
    pub fn origin_of(b: &[u8]) -> Result<Option<Vec<u8>>, SaveError> {
        let (v, at) = Self::header(b)?;
        Ok(Self::origin_span(b, v, at)?.map(|(from, to)| b[from..to].to_vec()))
    }

    /// Fingerprint of the equipment base recorded in a save's header, if any (format 53 and
    /// later, not 0). Reads only the header.
    pub fn base_of(b: &[u8]) -> Result<Option<u64>, SaveError> {
        let (v, _) = Self::header(b)?;
        if v < BASE_ID_FORMAT { return Ok(None); }
        let id = u64::from_le_bytes(b[12..20].try_into().expect("8 bytes"));
        Ok((id != 0).then_some(id))
    }

    /// Format number and start of the compressed image.
    fn header(b: &[u8]) -> Result<(u32, usize), SaveError> {
        if b.len() < 12 || &b[..8] != MAGIC { return Err(SaveError::NotASave); }
        let v = u32::from_le_bytes([b[8], b[9], b[10], b[11]]);
        if !(2..=SAVE_FORMAT).contains(&v) { return Err(SaveError::Format(v)); }
        let at = if v >= BASE_ID_FORMAT { 20 } else { 12 };
        if b.len() < at { return Err(SaveError::Corrupt("header cut short".into())); }
        Ok((v, at))
    }

    pub fn from_bytes(b: &[u8]) -> Result<Snapshot, SaveError> {
        let (v, at) = Self::header(b)?;
        // Format 54: the initial image, if any, follows the image.
        let end = Self::origin_span(b, v, at)?.map_or(b.len(), |(from, _)| from);
        // Registry V0b: the image size announced by the lz4 block is checked before anything is
        // allocated, so that a damaged header cannot ask for gigabytes.
        let body = &b[at..end];
        if body.len() < 4 { return Err(SaveError::Corrupt("image size missing".into())); }
        let size = u32::from_le_bytes([body[0], body[1], body[2], body[3]]) as usize;
        if size > MAX_IMAGE { return Err(SaveError::Corrupt(format!("announced image of {size} bytes, more than the {MAX_IMAGE} accepted"))); }
        let mut raw = lz4_flex::decompress_size_prepended(body).map_err(|e| SaveError::Corrupt(e.to_string()))?;
        // Format 33 is format 34 without the trailing weather shapes: append an empty list.
        if v == 33 { raw.extend_from_slice(&bincode::serialize(&Vec::<crate::weather::Shape>::new()).expect("empty list")); }
        // Formats 33 and 34 are format 35 without the trailing shapes (lot ED3 bis).
        if v == 33 || v == 34 { raw.extend_from_slice(&bincode::serialize(&super::shapes::Shapes::default()).expect("empty shapes")); }
        // Formats 33 to 35 are format 36 without the trailing weapon doctrine (point 7.1).
        if (33..=35).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::weapons::WeaponDoctrine::default()).expect("empty doctrine")); }
        // Formats 33 to 36 are format 37 without the trailing mine settings (point 3.9).
        if (33..=36).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::navalops::MineSettings::default()).expect("empty settings")); }
        // Format 38 is format 39 without the trailing strike planning (series 1).
        if v == 38 { raw.extend_from_slice(&bincode::serialize(&super::strikes::StrikePlans::default()).expect("empty strike plans")); }
        // Formats 38 and 39 are format 40 without the trailing mine risk (point 3.9, lot M15).
        if v == 38 || v == 39 { raw.extend_from_slice(&bincode::serialize(&super::navalops::MineRisk::default()).expect("empty mine risk")); }
        // Formats 38 to 40 are format 41 without the trailing air tactics (point 7.2).
        if (38..=40).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::airtactics::AirTactics::default()).expect("empty air tactics")); }
        // Formats 38 to 41 are format 42 without the trailing air logistics (point 7.4).
        if (38..=41).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::airlog::AirLogistics::default()).expect("empty air logistics")); }
        // Formats 38 to 42 are format 43 without the trailing depth reflex (point 26.14) and
        // relief from the base (point 26.11), nor the minefield channels (point 25.3).
        if (38..=42).contains(&v) {
            raw.extend_from_slice(&bincode::serialize(&super::subreflex::SubReflex::default()).expect("empty sub reflex"));
            raw.extend_from_slice(&bincode::serialize(&super::airlog::AirLogExt::default()).expect("empty relief from the base"));
            raw.extend_from_slice(&bincode::serialize(&super::navalops::MineChannels::default()).expect("no channels"));
        }
        // Formats 38 to 43 are format 44 without the trailing flight plans (point 7.12).
        if (38..=43).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::flightplan::FlightPlans::default()).expect("no flight plans")); }
        // Formats 38 to 44 are format 45 without the trailing hold of the depth reflex (lot M25).
        if (38..=44).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::subreflex::SubHold::default()).expect("no hold")); }
        // Formats 38 to 45 are format 46 without the trailing weapon-locating radars (lot M26).
        if (38..=45).contains(&v) {
            raw.extend_from_slice(&bincode::serialize(&super::weaponloc::WeaponLocating::default()).expect("no locators"));
            raw.extend_from_slice(&bincode::serialize(&super::ai::AiScopes::default()).expect("no scopes"));
        }
        // Formats 38 to 46 are format 47 without the trailing sensor places (lot M28).
        if (38..=46).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::damage::SensorPlaces::default()).expect("no places")); }
        // Formats 38 to 47 are format 48 without the trailing objective holds (lot M29).
        if (38..=47).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::missions::ObjectiveHolds::default()).expect("no holds")); }
        // Formats 38 to 49 are format 50 without the trailing artillery emplacement and flight plan
        // extension (lot M31d; format 49, registry 26.32 and 26.42, has the layout of format 48).
        if (38..=49).contains(&v) {
            raw.extend_from_slice(&bincode::serialize(&super::emplace::Emplacement::default()).expect("no emplacement"));
            raw.extend_from_slice(&bincode::serialize(&super::flightplan::PlanExt::default()).expect("no plan ext"));
        }
        // Formats 38 to 52 are format 53 without the trailing operator links (registry 27.7a).
        if (38..=52).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::linkloss::LinkLoss::default()).expect("no link loss")); }
        // Formats 38 to 53 are format 54 without the trailing zones of engagement and postures (F-34).
        if (38..=53).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::weapons::RoeExt::default()).expect("no roe zones")); }
        // Formats 38 to 53 are format 54 without the trailing scenario events (F-132).
        if (38..=53).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::events::ScenarioEvents::default()).expect("no scenario events")); }
        // Formats 38 to 53 are format 54 without the trailing naval missions (requirement F-30).
        if (38..=53).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::navmissions::NavMissions::default()).expect("no naval missions")); }
        // Formats 38 to 53 are format 54 without the trailing state of lot V0d.
        if (38..=53).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::groups::GroupOps::default()).expect("no group ops")); }
        // Formats 38 to 53 are format 54 without the trailing screen and support missions (requirement F-31).
        if (38..=53).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::landmis::LandMissions::default()).expect("no land missions")); }
        // Formats 38 to 53 are format 54 without the trailing carried underwater vehicles (registry 24.29).
        if (38..=53).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::uuvops::UuvOps::default()).expect("no uuv ops")); }
        // Formats 38 to 54 are format 55 without the trailing acoustic generations (registry 26.5;
        // never released in a format 54 save).
        if (38..=54).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::SubNoise::default()).expect("no generations")); }
        // Formats 38 to 54 are format 55 without the trailing covered objects (registry 24.39).
        if (38..=54).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::sense::TrackCover::default()).expect("no cover")); }
        // Formats 38 to 54 are format 55 without the trailing damage-control quality (registry 26.79).
        if (38..=54).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::damage::DamageControl::default()).expect("no damage control")); }
        // Formats 38 to 55 are format 56 without the trailing loadouts ordered by aircraft (lot P18.2b).
        if (38..=55).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::airlog::UnitLoadouts::default()).expect("no unit loadouts")); }
        // Formats 38 to 56 are format 57 without the trailing transport state (lot P20).
        if (38..=56).contains(&v) {
            raw.extend_from_slice(&bincode::serialize(&super::transport::Carried::default()).expect("no carried units"));
            raw.extend_from_slice(&bincode::serialize(&super::transport::Lift::default()).expect("no transport state"));
        }
        // Format 57 is format 58 without the units set down by the AI, the last field of the image.
        if v == 57 { raw.extend_from_slice(&bincode::serialize(&BTreeMap::<super::UnitId, super::UnitId>::new()).expect("no units set down")); }
        // Formats 38 to 58 are format 59 without the trailing escort orders (registry 46.16).
        if (38..=58).contains(&v) { raw.extend_from_slice(&bincode::serialize(&super::follow::Follows::default()).expect("no escort orders")); }
        if v == 2 {
            let o: SnapshotV2 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: Default::default(), fits: Default::default(), pictures: Default::default(), signatures: Default::default(),
                weapon_models: Default::default(), arsenals: Default::default(), munitions: Default::default(), engagements: Default::default(), harms: Default::default(), jammers: Default::default(), hulls: Default::default(), roe: Default::default(), threats: Default::default(), drives: Default::default(), broken_bridges: Default::default(), ground_masses: Default::default(), formations: Default::default(), battlefield: Default::default(), vehicles: Default::default(), direct_models: Default::default(), batteries: Default::default(), comms: Default::default(), ai: Default::default(), plans: Default::default(), attacks: Default::default(), off_road: Default::default(), doctrine: Default::default(), realism: Default::default(), domain_roe: Default::default(), level_emcon: Default::default(), structures: Default::default(), airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 3 {
            let o: SnapshotV3 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            let pictures = super::sense::Pictures(o.pictures.into_iter().map(|(side, p)| {
                let tracks = p.tracks.into_iter().map(|(src, t)| (t.contact, super::sense::Track {
                    contact: t.contact, first: t.first, last: t.last, lat: t.lat, lon: t.lon, alt: t.alt, hdg: t.hdg, spd: t.spd, error: t.error,
                    class: t.class, domain: t.domain, by: t.by, hits: t.hits,
                    vn: t.spd * crate::math::cos(t.hdg), ve: t.spd * crate::math::sin(t.hdg), cpv: 0.0, cvv: 100.0, fix: t.last, solved: true, sensed: t.domain,
                    bearings: Vec::new(), src, covered: Default::default(),
                })).collect();
                (side, super::sense::Picture { tracks, next_contact: p.next_contact })
            }).collect());
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures, signatures: o.signatures,
                weapon_models: Default::default(), arsenals: Default::default(), munitions: Default::default(), engagements: Default::default(), harms: Default::default(), jammers: Default::default(), hulls: Default::default(), roe: Default::default(), threats: Default::default(), drives: Default::default(), broken_bridges: Default::default(), ground_masses: Default::default(), formations: Default::default(), battlefield: Default::default(), vehicles: Default::default(), direct_models: Default::default(), batteries: Default::default(), comms: Default::default(), ai: Default::default(), plans: Default::default(), attacks: Default::default(), off_road: Default::default(), doctrine: Default::default(), realism: Default::default(), domain_roe: Default::default(), level_emcon: Default::default(), structures: Default::default(), airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 4 {
            let o: SnapshotV4 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: Default::default(), arsenals: Default::default(), munitions: Default::default(), engagements: Default::default(), harms: Default::default(), jammers: Default::default(), hulls: Default::default(), roe: Default::default(), threats: Default::default(), drives: Default::default(), broken_bridges: Default::default(), ground_masses: Default::default(), formations: Default::default(), battlefield: Default::default(), vehicles: Default::default(), direct_models: Default::default(), batteries: Default::default(), comms: Default::default(), ai: Default::default(), plans: Default::default(), attacks: Default::default(), off_road: Default::default(), doctrine: Default::default(), realism: Default::default(), domain_roe: Default::default(), level_emcon: Default::default(), structures: Default::default(), airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 5 {
            let o: SnapshotV5 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: Default::default(), broken_bridges: Default::default(), ground_masses: Default::default(), formations: Default::default(), battlefield: Default::default(), vehicles: Default::default(), direct_models: Default::default(), batteries: Default::default(), comms: Default::default(), ai: Default::default(), plans: Default::default(), attacks: Default::default(), off_road: Default::default(), doctrine: Default::default(), realism: Default::default(), domain_roe: Default::default(), level_emcon: Default::default(), structures: Default::default(), airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 6 {
            let o: SnapshotV6 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: Default::default(), vehicles: Default::default(), direct_models: Default::default(), batteries: Default::default(), comms: Default::default(), ai: Default::default(), plans: Default::default(), attacks: Default::default(), off_road: Default::default(), doctrine: Default::default(), realism: Default::default(), domain_roe: Default::default(), level_emcon: Default::default(), structures: Default::default(), airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 7 {
            let o: SnapshotV7 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: Default::default(), ai: Default::default(), plans: Default::default(), attacks: Default::default(), off_road: Default::default(), doctrine: Default::default(), realism: Default::default(), domain_roe: Default::default(), level_emcon: Default::default(), structures: Default::default(), airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 8 {
            let o: SnapshotV8 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: Default::default(), plans: Default::default(), attacks: Default::default(), off_road: Default::default(), doctrine: Default::default(), realism: Default::default(), domain_roe: Default::default(), level_emcon: Default::default(), structures: Default::default(), airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 9 {
            let o: SnapshotV9 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: Default::default(), off_road: Default::default(), doctrine: Default::default(), realism: Default::default(), domain_roe: Default::default(), level_emcon: Default::default(), structures: Default::default(), airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 10 {
            let o: SnapshotV10 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: Default::default(), doctrine: Default::default(), realism: Default::default(), domain_roe: Default::default(), level_emcon: Default::default(), structures: Default::default(), airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 11 {
            let o: SnapshotV11 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: Default::default(), realism: Default::default(), domain_roe: Default::default(), level_emcon: Default::default(), structures: Default::default(), airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 12 {
            let o: SnapshotV12 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: Default::default(), domain_roe: Default::default(), level_emcon: Default::default(), structures: Default::default(), airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 13 {
            let o: SnapshotV13 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism, domain_roe: Default::default(), level_emcon: Default::default(), structures: Default::default(), airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 14 {
            let o: SnapshotV14 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism, domain_roe: o.domain_roe, level_emcon: Default::default(), structures: Default::default(), airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 15 {
            let o: SnapshotV15 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: Default::default(), airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 16 {
            let o: SnapshotV16 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: Default::default(), loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 17 {
            let o: SnapshotV17 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: Default::default(), logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 18 {
            let o: SnapshotV18 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: Default::default(), decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 19 {
            let o: SnapshotV19 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics,
                decks: Default::default(), ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 20 {
            let o: SnapshotV20 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics,
                decks: o.decks, ends: Default::default(), naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 21 {
            let o: SnapshotV21 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics,
                decks: o.decks, ends: o.ends, naval: Default::default(), space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 22 {
            let o: SnapshotV22 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls.into(), roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics,
                decks: o.decks, ends: o.ends, naval: o.naval, space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 32 {
            let o: SnapshotV32 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls, roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics,
                decks: o.decks, ends: o.ends, naval: o.naval, space: o.space, intel: o.intel, gnss: o.gnss, satcom: o.satcom, early_warning: o.early_warning,
                counter_space: o.counter_space, geopolitics: o.geopolitics, cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 31 {
            let o: SnapshotV31 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls, roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics,
                decks: o.decks, ends: o.ends, naval: o.naval, space: o.space, intel: o.intel, gnss: o.gnss, satcom: o.satcom, early_warning: o.early_warning,
                counter_space: o.counter_space, geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 30 {
            let o: SnapshotV30 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls, roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics,
                decks: o.decks, ends: o.ends, naval: o.naval, space: o.space, intel: o.intel, gnss: o.gnss, satcom: o.satcom, early_warning: o.early_warning, counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 29 {
            let o: SnapshotV29 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls, roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics,
                decks: o.decks, ends: o.ends, naval: o.naval, space: o.space, intel: o.intel, gnss: o.gnss, satcom: o.satcom, early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 28 {
            let o: SnapshotV28 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls, roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics,
                decks: o.decks, ends: o.ends, naval: o.naval, space: o.space, intel: o.intel, gnss: o.gnss, satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 27 {
            let o: SnapshotV27 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls, roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics,
                decks: o.decks, ends: o.ends, naval: o.naval, space: o.space, intel: o.intel, gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 26 {
            let o: SnapshotV26 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls, roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics,
                decks: o.decks, ends: o.ends, naval: o.naval, space: o.space, intel: o.intel.into(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 25 {
            let o: SnapshotV25 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls, roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics,
                decks: o.decks, ends: o.ends, naval: o.naval, space: o.space, intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 24 {
            let o: SnapshotV24 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls, roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics,
                decks: o.decks, ends: o.ends, naval: o.naval, space: o.space.into(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v == 23 {
            let o: SnapshotV23 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal,
                stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models,
                epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures,
                weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms,
                jammers: o.jammers, hulls: o.hulls, roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges,
                ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models,
                batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism,
                domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics,
                decks: o.decks, ends: o.ends, naval: o.naval, space: Default::default(), intel: Default::default(), gnss: Default::default(), satcom: Default::default(), early_warning: Default::default(), counter_space: Default::default(), geopolitics: Default::default(), cyber: Default::default(), weather_shapes: Default::default(), shapes: Default::default(), weapon_doctrine: Default::default(), mine_settings: Default::default(), strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v <= 37 {
            let o: SnapshotV37 = bincode::deserialize(&raw).map_err(|e| SaveError::Corrupt(e.to_string()))?;
            return Ok(Snapshot { seed: o.seed, tick: o.tick, units: o.units, next_seq: o.next_seq, pending: o.pending, journal: o.journal, stats: o.stats, air_models: o.air_models, weather: o.weather, sea_models: o.sea_models, ground_models: o.ground_models, epoch: o.epoch, routes: o.routes, sensor_models: o.sensor_models, fits: o.fits, pictures: o.pictures, signatures: o.signatures, weapon_models: o.weapon_models, arsenals: o.arsenals, munitions: o.munitions, engagements: o.engagements, harms: o.harms, jammers: o.jammers, hulls: o.hulls, roe: o.roe, threats: o.threats, drives: o.drives, broken_bridges: o.broken_bridges, ground_masses: o.ground_masses, formations: o.formations, battlefield: o.battlefield, vehicles: o.vehicles, direct_models: o.direct_models, batteries: o.batteries, comms: o.comms, ai: o.ai, plans: o.plans.into(), attacks: o.attacks, off_road: o.off_road, doctrine: o.doctrine, realism: o.realism, domain_roe: o.domain_roe, level_emcon: o.level_emcon, structures: o.structures, airbases: o.airbases, loiter: o.loiter, logistics: o.logistics, decks: o.decks, ends: o.ends, naval: o.naval, space: o.space, intel: o.intel, gnss: o.gnss, satcom: o.satcom, early_warning: o.early_warning, counter_space: o.counter_space, geopolitics: o.geopolitics, cyber: o.cyber, weather_shapes: o.weather_shapes, shapes: o.shapes, weapon_doctrine: o.weapon_doctrine, mine_settings: o.mine_settings, strike_plans: Default::default(), mine_risk: Default::default(), air_tactics: Default::default(), air_logistics: Default::default(), sub_reflex: Default::default(), air_logistics_ext: Default::default(), mine_channels: Default::default(), flight_plans: Default::default(), sub_hold: Default::default(), weapon_locating: Default::default(), ai_scopes: Default::default(), sensor_places: Default::default(), objective_holds: Default::default(), emplacement: Default::default(), plan_ext: Default::default(), link_loss: Default::default(), roe_ext: Default::default(), scenario_events: Default::default(), nav_missions: Default::default(), group_ops: Default::default(), land_missions: Default::default(), uuv_ops: Default::default(), sub_noise: Default::default(), track_cover: Default::default(), damage_control: Default::default(), unit_loadouts: Default::default(), carried: Default::default(), lift: Default::default(), follows: Default::default(), release_lines: Default::default(), laser: Default::default(), ammo_economy: Default::default(), air_rules: Default::default(), fire_reserve: Default::default() });
        }
        if v < 60 { raw.extend_from_slice(&bincode::serialize(&super::strikes::ReleaseLines::default()).expect("no release lines")); }
        if v < 63 { raw.extend_from_slice(&bincode::serialize(&super::weapons::FireReserve::default()).expect("no reserve")); }
        if v < 66 {
            raw.extend(bincode::serialize(&super::support::LaserFlags::default()).expect("empty laser flags"));
        }
        // Format 67: none before. A format 66 save of the provisional P39b branch may already end
        // with it (same layout): it is read first, and the default appended here stays unread.
        // The air rules are none before format 67 whatever the bytes read for them.
        if v < 67 {
            raw.extend(bincode::serialize(&super::weapons::AmmoEconomy::default()).expect("no ammo economy"));
            raw.extend(bincode::serialize(&super::airtactics::AirRules::default()).expect("no air rules"));
        }
        let mut s: Snapshot = bincode::deserialize_from(std::io::Cursor::new(&raw)).map_err(|e| SaveError::Corrupt(e.to_string()))?;
        if v < 67 { s.air_rules = Default::default(); }
        // Registry 24.39: the covered objects go back into the tracks.
        s.track_cover.apply(&mut s.pictures);
        Ok(s)
    }
}

impl Engine {
    /// Copy of the world between two ticks.
    pub fn snapshot(&self) -> Snapshot {
        let o = self.world.resource::<Orders>();
        Snapshot {
            seed: self.seed(), tick: self.tick(), units: self.units(), next_seq: o.next_seq,
            pending: o.pending.iter().map(|(k, c)| (*k, *c)).collect(), journal: o.journal.clone(), stats: self.stats(),
            air_models: self.world.resource::<AirModels>().clone(), weather: WeatherData(self.weather().clone()),
            sea_models: self.world.resource::<SeaModels>().clone(),
            ground_models: self.world.resource::<GroundModels>().clone(),
            epoch: *self.world.resource::<Epoch>(),
            routes: self.world.resource::<Routes>().clone(),
            sensor_models: self.world.resource::<super::sense::SensorModels>().clone(),
            fits: self.world.resource::<super::sense::Fits>().clone(),
            pictures: self.world.resource::<super::sense::Pictures>().clone(),
            signatures: self.world.resource::<super::sense::Signatures>().clone(),
            weapon_models: self.world.resource::<super::weapons::WeaponModels>().clone(),
            arsenals: self.world.resource::<super::weapons::Arsenals>().clone(),
            munitions: self.world.resource::<super::weapons::Munitions>().clone(),
            engagements: self.world.resource::<super::weapons::EngageLog>().clone(),
            harms: self.world.resource::<super::weapons::Harms>().clone(),
            jammers: self.world.resource::<super::sense::Jammers>().clone(),
            hulls: self.world.resource::<super::damage::Hulls>().clone(),
            roe: self.world.resource::<super::weapons::Roe>().clone(),
            threats: self.world.resource::<super::sense::Threats>().clone(),
            drives: self.world.resource::<super::Drives>().clone(),
            broken_bridges: self.world.resource::<super::BrokenBridges>().clone(),
            ground_masses: self.world.resource::<super::GroundMasses>().clone(),
            formations: self.world.resource::<super::Formations>().clone(),
            battlefield: self.world.resource::<super::combat::Battlefield>().clone(),
            vehicles: self.world.resource::<super::combat::Vehicles>().clone(),
            direct_models: self.world.resource::<super::combat::DirectModels>().clone(),
            batteries: self.world.resource::<super::weapons::Batteries>().clone(),
            comms: self.world.resource::<super::comms::Comms>().clone(),
            ai: self.ai_data(),
            plans: self.world.resource::<super::missions::Plans>().clone(),
            attacks: self.world.resource::<super::weapons::Attacks>().clone(),
            off_road: self.world.resource::<super::OffRoad>().clone(),
            doctrine: self.world.resource::<super::weapons::Doctrine>().clone(),
            realism: *self.world.resource::<super::comms::Realism>(),
            domain_roe: self.world.resource::<super::weapons::DomainRoe>().clone(),
            level_emcon: self.world.resource::<super::sense::LevelEmcon>().clone(),
            structures: self.world.resource::<super::damage::Structures>().clone(),
            airbases: self.world.resource::<super::damage::Airbases>().clone(),
            loiter: self.world.resource::<super::weapons::Loiterers>().clone(),
            logistics: self.world.resource::<super::logistics::Logistics>().clone(),
            decks: self.world.resource::<super::decks::Decks>().clone(),
            ends: self.world.resource::<super::ends::Ends>().clone(),
            naval: self.world.resource::<super::navalops::NavalOps>().clone(),
            space: self.world.resource::<super::space::Space>().clone(),
            intel: self.world.resource::<super::intel::SpaceIntel>().clone(),
            gnss: self.world.resource::<super::gnss::GnssJam>().clone(),
            satcom: self.world.resource::<super::satcom::SatcomJam>().clone(),
            early_warning: self.world.resource::<super::early_warning::EarlyWarning>().clone(),
            counter_space: self.world.resource::<super::counterspace::CounterSpace>().clone(),
            geopolitics: self.world.resource::<super::geopol::Geopolitics>().clone(),
            cyber: self.world.resource::<super::cyber::Cyber>().clone(),
            weather_shapes: self.weather().shapes(),
            shapes: self.world.resource::<super::shapes::Shapes>().clone(),
            weapon_doctrine: self.world.resource::<super::weapons::WeaponDoctrine>().clone(),
            mine_settings: self.world.resource::<super::navalops::MineSettings>().clone(),
            strike_plans: self.world.resource::<super::strikes::StrikePlans>().clone(),
            mine_risk: self.world.resource::<super::navalops::MineRisk>().clone(),
            air_tactics: self.world.resource::<super::airtactics::AirTactics>().clone(),
            air_logistics: self.world.resource::<super::airlog::AirLogistics>().clone(),
            sub_reflex: self.world.resource::<super::subreflex::SubReflex>().clone(),
            air_logistics_ext: self.world.resource::<super::airlog::AirLogistics>().ext.clone(),
            mine_channels: self.world.resource::<super::navalops::MineChannels>().clone(),
            flight_plans: self.world.resource::<super::flightplan::FlightPlans>().clone(),
            sub_hold: self.world.resource::<super::subreflex::SubHold>().clone(),
            weapon_locating: self.world.resource::<super::weaponloc::WeaponLocating>().clone(),
            ai_scopes: self.world.resource::<super::ai::AiScopes>().clone(),
            sensor_places: self.world.resource::<super::damage::SensorPlaces>().clone(),
            objective_holds: self.world.resource::<super::missions::ObjectiveHolds>().clone(),
            emplacement: self.world.resource::<super::emplace::Emplacement>().clone(),
            plan_ext: self.world.resource::<super::flightplan::PlanExt>().clone(),
            link_loss: self.world.resource::<super::linkloss::LinkLoss>().clone(),
            roe_ext: self.world.resource::<super::weapons::RoeExt>().clone(),
            scenario_events: self.world.resource::<super::events::ScenarioEvents>().clone(),
            nav_missions: self.world.resource::<super::navmissions::NavMissions>().clone(),
            group_ops: self.world.resource::<super::groups::GroupOps>().clone(),
            land_missions: self.world.resource::<super::landmis::LandMissions>().clone(),
            uuv_ops: self.world.resource::<super::uuvops::UuvOps>().clone(),
            sub_noise: self.world.resource::<super::SubNoise>().clone(),
            track_cover: super::sense::TrackCover::of(self.world.resource::<super::sense::Pictures>()),
            damage_control: self.world.resource::<super::damage::DamageControl>().clone(),
            unit_loadouts: self.world.resource::<super::airlog::UnitLoadouts>().clone(),
            carried: self.world.resource::<super::transport::Carried>().clone(),
            lift: self.world.resource::<super::transport::Lift>().clone(),
            follows: self.world.resource::<super::follow::Follows>().clone(),
            release_lines: self.world.resource::<super::strikes::ReleaseLines>().clone(),
            ammo_economy: self.ammo_economy().clone(),
            laser: self.world.resource::<super::support::LaserFlags>().clone(),
            air_rules: self.world.resource::<super::airtactics::AirRules>().clone(),
            fire_reserve: self.world.resource::<super::weapons::FireReserve>().clone(),
        }
    }

    /// Rebuild an engine from an image; resuming gives exactly the same future as never stopping,
    /// once the same land data is set again (`set_land`; flat by default).
    pub fn from_snapshot(s: &Snapshot) -> Result<Engine, String> {
        let mut e = Engine::new(s.seed);
        *e.world.resource_mut::<AirModels>() = s.air_models.clone();
        let mut w = s.weather.0.clone();
        w.set_shapes(&s.weather_shapes);
        e.set_weather(w);
        *e.world.resource_mut::<SeaModels>() = s.sea_models.clone();
        *e.world.resource_mut::<super::shapes::Shapes>() = s.shapes.clone();
        *e.world.resource_mut::<super::weapons::WeaponDoctrine>() = s.weapon_doctrine.clone();
        *e.world.resource_mut::<super::navalops::MineSettings>() = s.mine_settings.clone();
        *e.world.resource_mut::<super::strikes::StrikePlans>() = s.strike_plans.clone();
        *e.world.resource_mut::<super::navalops::MineRisk>() = s.mine_risk.clone();
        *e.world.resource_mut::<super::airtactics::AirTactics>() = s.air_tactics.clone();
        *e.world.resource_mut::<super::airlog::AirLogistics>() = s.air_logistics.clone();
        e.world.resource_mut::<super::airlog::AirLogistics>().ext = s.air_logistics_ext.clone();
        *e.world.resource_mut::<super::subreflex::SubReflex>() = s.sub_reflex.clone();
        *e.world.resource_mut::<super::navalops::MineChannels>() = s.mine_channels.clone();
        *e.world.resource_mut::<super::flightplan::FlightPlans>() = s.flight_plans.clone();
        *e.world.resource_mut::<super::subreflex::SubHold>() = s.sub_hold.clone();
        *e.world.resource_mut::<super::weaponloc::WeaponLocating>() = s.weapon_locating.clone();
        *e.world.resource_mut::<super::ai::AiScopes>() = s.ai_scopes.clone();
        *e.world.resource_mut::<super::damage::SensorPlaces>() = s.sensor_places.clone();
        *e.world.resource_mut::<super::missions::ObjectiveHolds>() = s.objective_holds.clone();
        *e.world.resource_mut::<super::emplace::Emplacement>() = s.emplacement.clone();
        *e.world.resource_mut::<super::flightplan::PlanExt>() = s.plan_ext.clone();
        *e.world.resource_mut::<super::linkloss::LinkLoss>() = s.link_loss.clone();
        *e.world.resource_mut::<super::weapons::RoeExt>() = s.roe_ext.clone();
        *e.world.resource_mut::<super::events::ScenarioEvents>() = s.scenario_events.clone();
        *e.world.resource_mut::<super::navmissions::NavMissions>() = s.nav_missions.clone();
        *e.world.resource_mut::<super::groups::GroupOps>() = s.group_ops.clone();
        *e.world.resource_mut::<super::landmis::LandMissions>() = s.land_missions.clone();
        *e.world.resource_mut::<super::uuvops::UuvOps>() = s.uuv_ops.clone();
        *e.world.resource_mut::<super::SubNoise>() = s.sub_noise.clone();
        *e.world.resource_mut::<super::damage::DamageControl>() = s.damage_control.clone();
        *e.world.resource_mut::<super::airlog::UnitLoadouts>() = s.unit_loadouts.clone();
        *e.world.resource_mut::<GroundModels>() = s.ground_models.clone();
        e.set_start(s.epoch.unix_start);
        *e.world.resource_mut::<Routes>() = s.routes.clone();
        *e.world.resource_mut::<super::sense::SensorModels>() = s.sensor_models.clone();
        *e.world.resource_mut::<super::sense::Fits>() = s.fits.clone();
        *e.world.resource_mut::<super::sense::Pictures>() = s.pictures.clone();
        s.track_cover.apply(&mut e.world.resource_mut::<super::sense::Pictures>());
        *e.world.resource_mut::<super::sense::Signatures>() = s.signatures.clone();
        *e.world.resource_mut::<super::weapons::WeaponModels>() = s.weapon_models.clone();
        *e.world.resource_mut::<super::weapons::Arsenals>() = s.arsenals.clone();
        *e.world.resource_mut::<super::weapons::Munitions>() = s.munitions.clone();
        *e.world.resource_mut::<super::weapons::EngageLog>() = s.engagements.clone();
        *e.world.resource_mut::<super::weapons::Harms>() = s.harms.clone();
        *e.world.resource_mut::<super::sense::Jammers>() = s.jammers.clone();
        *e.world.resource_mut::<super::damage::Hulls>() = s.hulls.clone();
        *e.world.resource_mut::<super::weapons::Roe>() = s.roe.clone();
        *e.world.resource_mut::<super::sense::Threats>() = s.threats.clone();
        *e.world.resource_mut::<super::Drives>() = s.drives.clone();
        *e.world.resource_mut::<super::BrokenBridges>() = s.broken_bridges.clone();
        *e.world.resource_mut::<super::GroundMasses>() = s.ground_masses.clone();
        *e.world.resource_mut::<super::Formations>() = s.formations.clone();
        *e.world.resource_mut::<super::combat::Battlefield>() = s.battlefield.clone();
        *e.world.resource_mut::<super::combat::Vehicles>() = s.vehicles.clone();
        *e.world.resource_mut::<super::combat::DirectModels>() = s.direct_models.clone();
        *e.world.resource_mut::<super::weapons::Batteries>() = s.batteries.clone();
        *e.world.resource_mut::<super::comms::Comms>() = s.comms.clone();
        *e.world.resource_mut::<super::ai::AiData>() = s.ai.clone();
        *e.world.resource_mut::<super::missions::Plans>() = s.plans.clone();
        *e.world.resource_mut::<super::weapons::Attacks>() = s.attacks.clone();
        *e.world.resource_mut::<super::OffRoad>() = s.off_road.clone();
        *e.world.resource_mut::<super::weapons::Doctrine>() = s.doctrine.clone();
        *e.world.resource_mut::<super::comms::Realism>() = s.realism;
        *e.world.resource_mut::<super::weapons::DomainRoe>() = s.domain_roe.clone();
        *e.world.resource_mut::<super::sense::LevelEmcon>() = s.level_emcon.clone();
        *e.world.resource_mut::<super::damage::Structures>() = s.structures.clone();
        *e.world.resource_mut::<super::damage::Airbases>() = s.airbases.clone();
        *e.world.resource_mut::<super::weapons::Loiterers>() = s.loiter.clone();
        *e.world.resource_mut::<super::logistics::Logistics>() = s.logistics.clone();
        *e.world.resource_mut::<super::decks::Decks>() = s.decks.clone();
        *e.world.resource_mut::<super::ends::Ends>() = s.ends.clone();
        *e.world.resource_mut::<super::navalops::NavalOps>() = s.naval.clone();
        *e.world.resource_mut::<super::space::Space>() = s.space.clone();
        *e.world.resource_mut::<super::intel::SpaceIntel>() = s.intel.clone();
        *e.world.resource_mut::<super::gnss::GnssJam>() = s.gnss.clone();
        *e.world.resource_mut::<super::satcom::SatcomJam>() = s.satcom.clone();
        *e.world.resource_mut::<super::early_warning::EarlyWarning>() = s.early_warning.clone();
        *e.world.resource_mut::<super::counterspace::CounterSpace>() = s.counter_space.clone();
        *e.world.resource_mut::<super::geopol::Geopolitics>() = s.geopolitics.clone();
        *e.world.resource_mut::<super::cyber::Cyber>() = s.cyber.clone();
        e.build_geo_grid();
        e.rebuild_space()?;
        e.restore_commanders()?;
        for u in &s.units {
            if e.index.contains_key(&u.id) { return Err(format!("save: unit {} appears twice", u.id.0)); }
            e.insert(*u);
        }
        // Lot P20 (format 57): units carried, with their `Aboard` marker again, and the transport state.
        *e.world.resource_mut::<super::transport::Carried>() = s.carried.clone();
        *e.world.resource_mut::<super::transport::Lift>() = s.lift.clone();
        *e.world.resource_mut::<super::follow::Follows>() = s.follows.clone();
        *e.world.resource_mut::<super::strikes::ReleaseLines>() = s.release_lines.clone();
        *e.world.resource_mut::<super::weapons::AmmoEconomy>() = s.ammo_economy.clone();
        *e.world.resource_mut::<super::support::LaserFlags>() = s.laser.clone();
        *e.world.resource_mut::<super::airtactics::AirRules>() = s.air_rules.clone();
        *e.world.resource_mut::<super::weapons::FireReserve>() = s.fire_reserve.clone();
        for p in s.carried.carrier_of.keys() {
            if let Some(&pe) = e.index.get(p) { e.world.entity_mut(pe).insert(super::transport::Aboard); }
        }
        // Base closures are derived every second: rebuilt now so that a resumed run is the same.
        let mut c = super::damage::closures_of(s.units.iter(), &s.structures);
        // Registry 26.46: the bases with a fuel stock too (`damage::repairs` sets them every second):
        // without them, an aircraft whose turnaround ended before the next second took off at once
        // with full tanks from a dry stock, and the resumed run drifted from the continuous one.
        c.1 = super::damage::stocked_bases(&s.airbases);
        *e.world.resource_mut::<super::damage::Closures>() = c;
        e.world.resource_mut::<Clock>().tick = s.tick;
        // Lot P11.5.a: the GNSS grid is not saved, only recomputed for the restored minute.
        e.run_gnss();
        *e.world.resource_mut::<Stats>() = s.stats;
        let mut o = e.world.resource_mut::<Orders>();
        o.next_seq = s.next_seq;
        o.pending = s.pending.iter().copied().collect();
        o.journal = s.journal.clone();
        Ok(e)
    }

    /// Whether an order (of the player or scheduled by the scenario) is due at the next tick:
    /// what `preview` shows.
    pub fn has_orders_due_next(&self) -> bool {
        let next = Tick(self.tick().0 + 1);
        self.world.resource::<Orders>().pending.first_key_value().is_some_and(|((at, _), _)| *at <= next)
    }

    /// A disposable copy of this engine that has already applied the orders due at the next tick,
    /// its clock not advanced: what the paused interface shows. `self` is not changed, so the
    /// simulation runs exactly as if no copy had been made. For display only: never step, save or
    /// swap it in. The orders are applied by `apply_orders` with the tick `step` will give it; what
    /// they write in the engagement and decision logs is cut off, so that readers that follow
    /// those logs by position see the same entries at the same places as in this engine.
    pub fn preview(&self) -> Result<Engine, String> {
        let mut e = Engine::from_snapshot(&self.snapshot())?;
        e.set_land(self.land());
        if let Some(r) = self.roads() { e.set_roads(r); }
        e.set_acoustics(self.acoustics().clone());
        let (engaged, decided) = (e.engagements().len(), e.decisions().len());
        e.apply_orders(Tick(self.tick().0 + 1));
        e.world.resource_mut::<super::weapons::EngageLog>().0.truncate(engaged);
        e.world.resource_mut::<super::ai::AiData>().log.truncate(decided);
        Ok(e)
    }

    /// Replay: start from `initial` (an image taken before any order of `journal`) and re-apply
    /// each journaled order at its tick, up to `until`, on the land data of the original run.
    /// The road network of the original run, if it had one (lot P6.2), is set again too.
    pub fn replay(initial: &Snapshot, journal: &[JournalEntry], until: Tick, land: &Arc<dyn Land>, roads: Option<&Arc<crate::roads::RoadNet>>) -> Result<Engine, String> {
        let mut e = Engine::replay_ready(initial, journal, land, roads)?;
        e.run_until(until);
        Ok(e)
    }

    /// The engine of a replay before its first step: `initial` restored on the land data and roads
    /// of the original run, the journaled orders from its tick on waiting at their ticks.
    pub fn replay_ready(initial: &Snapshot, journal: &[JournalEntry], land: &Arc<dyn Land>, roads: Option<&Arc<crate::roads::RoadNet>>) -> Result<Engine, String> {
        let mut e = Engine::from_snapshot(initial)?;
        // Held orders are in the journal at the tick they were sent (lot P7.6): not twice.
        e.world.resource_mut::<super::comms::Comms>().held.clear();
        e.set_land(land.clone());
        if let Some(r) = roads { e.set_roads(r.clone()); }
        {
            let mut o = e.world.resource_mut::<Orders>();
            for j in journal.iter().filter(|j| j.tick >= initial.tick) {
                o.pending.insert((j.tick, j.seq), j.command);
                o.next_seq = o.next_seq.max(j.seq + 1);
            }
        }
        Ok(e)
    }
}

/// Replay with key frames every 15 simulated minutes, for seeking.
pub struct Replay {
    journal: Vec<JournalEntry>,
    frames: BTreeMap<Tick, Vec<u8>>,
    land: Arc<dyn Land>,
    roads: Option<Arc<crate::roads::RoadNet>>,
}

impl Replay {
    /// Run the whole replay once up to `end`, keeping a compressed key frame every 15 minutes.
    pub fn build(initial: Snapshot, journal: Vec<JournalEntry>, end: Tick, land: Arc<dyn Land>, roads: Option<Arc<crate::roads::RoadNet>>) -> Result<(Replay, Engine), String> {
        let mut e = Engine::replay(&initial, &journal, initial.tick, &land, roads.as_ref())?;
        let mut frames = BTreeMap::new();
        frames.insert(e.tick(), e.snapshot().to_bytes());
        while e.tick() < end {
            let next = Tick(((e.tick().0 / KEYFRAME_TICKS) + 1) * KEYFRAME_TICKS).min(end);
            e.run_until(next);
            if e.tick().0 % KEYFRAME_TICKS == 0 { frames.insert(e.tick(), e.snapshot().to_bytes()); }
        }
        Ok((Replay { journal, frames, land, roads }, e))
    }

    pub fn keyframes(&self) -> Vec<Tick> { self.frames.keys().copied().collect() }

    /// Engine at tick `t`: nearest key frame at or before `t`, then simulate forward.
    pub fn seek(&self, t: Tick) -> Result<Engine, String> {
        let (_, bytes) = self.frames.range(..=t).next_back().ok_or("no key frame before this tick")?;
        let s = Snapshot::from_bytes(bytes).map_err(|e| e.to_string())?;
        // Orders already applied are in the frame's journal; later ones still have to be fed.
        let later: Vec<JournalEntry> = self.journal.iter().filter(|j| j.tick >= s.tick).copied().collect();
        Engine::replay(&s, &later, t, &self.land, self.roads.as_ref())
    }
}

/// What the shell adds to an engine rebuilt from an image that the image does not hold (the ocean
/// climatology and its sonar tables, in the application); applied to every engine of a `Rewind`.
pub type Dress = Arc<dyn Fn(&mut Engine) + Send + Sync>;

/// Replay player (lot V0d, F-05/F-141): a separate engine rebuilt from the initial image of a
/// simulation and its journal of orders, that plays forward tick by tick and seeks to any instant
/// between the start and `end`. Key frames are kept every 15 simulated minutes as the replay
/// goes, so that going back costs at most 15 minutes of simulation. The running simulation is
/// never touched: the player owns its own engine.
pub struct Rewind {
    journal: Vec<JournalEntry>,
    frames: BTreeMap<Tick, Vec<u8>>,
    land: Arc<dyn Land>,
    roads: Option<Arc<crate::roads::RoadNet>>,
    dress: Option<Dress>,
    engine: Engine,
    start: Tick,
    end: Tick,
}

impl Rewind {
    /// A player at the start of the replay of `journal` from `initial`, up to `end` at most.
    pub fn new(initial: &Snapshot, journal: Vec<JournalEntry>, end: Tick, land: Arc<dyn Land>, roads: Option<Arc<crate::roads::RoadNet>>, dress: Option<Dress>) -> Result<Rewind, String> {
        let mut engine = Engine::replay_ready(initial, &journal, &land, roads.as_ref())?;
        if let Some(d) = &dress { d(&mut engine); }
        let start = engine.tick();
        let mut frames = BTreeMap::new();
        frames.insert(start, initial.to_bytes());
        Ok(Rewind { journal, frames, land, roads, dress, engine, start, end: end.max(start) })
    }

    /// The same, from the bytes of a save (the initial image carried by a format 54 save).
    pub fn from_bytes(initial: &[u8], journal: Vec<JournalEntry>, end: Tick, land: Arc<dyn Land>, roads: Option<Arc<crate::roads::RoadNet>>, dress: Option<Dress>) -> Result<Rewind, String> {
        let s = Snapshot::from_bytes(initial).map_err(|e| e.to_string())?;
        Rewind::new(&s, journal, end, land, roads, dress)
    }

    /// First and last instants of the replay.
    pub fn start(&self) -> Tick { self.start }
    pub fn end(&self) -> Tick { self.end }
    /// Instant the replay engine is at.
    pub fn tick(&self) -> Tick { self.engine.tick() }
    /// The replay engine, for display (read only).
    pub fn engine(&self) -> &Engine { &self.engine }
    /// Instants of the key frames kept so far.
    pub fn keyframes(&self) -> Vec<Tick> { self.frames.keys().copied().collect() }

    /// Plays forward towards `target` (never past `end`), at most `budget` ticks; returns whether
    /// `target` is reached. A key frame is kept at every multiple of 15 simulated minutes.
    pub fn advance(&mut self, target: Tick, budget: u64) -> bool {
        let target = target.min(self.end);
        let mut n = 0;
        while self.engine.tick() < target && n < budget {
            self.engine.step();
            n += 1;
            let t = self.engine.tick();
            if t.0.is_multiple_of(KEYFRAME_TICKS) && !self.frames.contains_key(&t) {
                self.frames.insert(t, self.engine.snapshot().to_bytes());
            }
        }
        self.engine.tick() >= target
    }

    /// Prepares a jump to `t` (kept between the start and the end): the engine goes back to the
    /// last key frame at or before `t` when `t` is behind it, or when that frame is ahead of the
    /// engine; `advance` then plays the rest. Returns the instant to reach.
    pub fn seek(&mut self, t: Tick) -> Result<Tick, String> {
        let t = t.clamp(self.start, self.end);
        let now = self.engine.tick();
        let (&k, bytes) = self.frames.range(..=t).next_back().ok_or("no key frame before this instant")?;
        if t < now || k > now {
            let s = Snapshot::from_bytes(bytes).map_err(|e| e.to_string())?;
            let mut e = Engine::replay_ready(&s, &self.journal, &self.land, self.roads.as_ref())?;
            if let Some(d) = &self.dress { d(&mut e); }
            self.engine = e;
        }
        Ok(t)
    }

    /// Ticks to play for `wall_s` seconds of wall time at `speed` simulated seconds per wall second
    /// (the shell paces the player; the engine never sees the wall clock). `carry` keeps the
    /// fraction of a tick left between two calls, so that a slow speed still moves.
    pub fn ticks_for(speed: f64, wall_s: f64, carry: &mut f64) -> u64 {
        let want = (speed.max(0.0) * wall_s.max(0.0) / crate::time::TICK_S) + *carry;
        let n = want.floor();
        *carry = want - n;
        n as u64
    }

    /// Jumps to `t` at once (seek then play forward without a budget).
    pub fn goto(&mut self, t: Tick) -> Result<(), String> {
        let t = self.seek(t)?;
        self.advance(t, u64::MAX);
        Ok(())
    }
}

/// Registry 26.73 (tests only): bytes taken by the fields of the image from `from` to its end,
/// in the order of `Snapshot` (the trailing fields that formats 38 and later appended), so that a
/// test of an older format removes the whole end of the image, not a part of it.
#[cfg(test)]
pub(crate) fn tail_len(s: &Snapshot, from: &str) -> usize {
    fn n<T: Serialize>(v: &T) -> usize { bincode::serialized_size(v).expect("serialisable") as usize }
    let fields = [
        ("strike_plans", n(&s.strike_plans)), ("mine_risk", n(&s.mine_risk)), ("air_tactics", n(&s.air_tactics)),
        ("air_logistics", n(&s.air_logistics)), ("sub_reflex", n(&s.sub_reflex)), ("air_logistics_ext", n(&s.air_logistics_ext)),
        ("mine_channels", n(&s.mine_channels)), ("flight_plans", n(&s.flight_plans)), ("sub_hold", n(&s.sub_hold)),
        ("weapon_locating", n(&s.weapon_locating)), ("ai_scopes", n(&s.ai_scopes)), ("sensor_places", n(&s.sensor_places)),
        ("objective_holds", n(&s.objective_holds)), ("emplacement", n(&s.emplacement)), ("plan_ext", n(&s.plan_ext)),
        ("link_loss", n(&s.link_loss)), ("roe_ext", n(&s.roe_ext)), ("scenario_events", n(&s.scenario_events)),
        ("nav_missions", n(&s.nav_missions)), ("group_ops", n(&s.group_ops)), ("land_missions", n(&s.land_missions)), ("uuv_ops", n(&s.uuv_ops)), ("sub_noise", n(&s.sub_noise)),
        ("track_cover", n(&s.track_cover)), ("damage_control", n(&s.damage_control)), ("unit_loadouts", n(&s.unit_loadouts)),
        ("carried", n(&s.carried)), ("lift", n(&s.lift)), ("follows", n(&s.follows)), ("release_lines", n(&s.release_lines)), ("fire_reserve", n(&s.fire_reserve)), ("laser", n(&s.laser)),
        ("ammo_economy", n(&s.ammo_economy)), ("air_rules", n(&s.air_rules)),
    ];
    let i = fields.iter().position(|(k, _)| *k == from).expect("a trailing field of the image");
    fields[i..].iter().map(|(_, b)| b).sum()
}
