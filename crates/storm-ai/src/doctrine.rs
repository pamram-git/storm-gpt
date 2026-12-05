//! Doctrines, profiles and difficulty (lot P8.7, E10 §5 and §6).
//!
//! A doctrine is data (`data/doctrines/*.toml`, compiled in): how the side carries out a task.
//! The profile and the difficulty adjust it into the `Tuning` the planner reads. Difficulty only
//! changes the quality of decisions: how many plans are compared, how often the commander
//! replans, how well it estimates the enemy — never what it has or what it sees.

use crate::{Config, Difficulty, Doctrine, Profile};
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DoctrineParams {
    pub name: String,
    pub reserve: f64,
    pub attack_ratio: f64,
    pub sead_first: bool,
    pub escort_strikes: bool,
    pub delay_ahead_km: f64,
    pub cap_defended: bool,
    pub cap_size: usize,
    pub strike_size: usize,
    pub escort_size: usize,
    pub sead_size: usize,
    pub cap_alt: f64,
    pub strike_alt: f64,
    /// Point 7.4: minutes between the end of a suppression (SEAD) and the start of the strike
    /// chained after it.
    #[serde(default)]
    pub strike_after_sead_min: f64,
    /// Series 1 (point 7.16): aircraft per flight of the strike and SEAD missions (0: no flights),
    /// and aircraft available before any of them takes off (0: no threshold).
    #[serde(default)]
    pub strike_flight_size: u8,
    #[serde(default)]
    pub strike_min_launch: u8,
    /// Series 1 (point 7.15): the side's ships, submarines and ground launchers with long-range
    /// weapons join its strikes, firing from where they are (same coordination group).
    #[serde(default)]
    pub launcher_strikes: bool,
    /// Series 1 (point 7.14): a package of aircraft and launchers gets a time on target this many
    /// minutes after the farthest aircraft could be there (0: no time on target chosen).
    #[serde(default)]
    pub package_tot_margin_min: f64,
    /// Point 7.2: air tactics of the side's crews (crank, notch, emission control by threat,
    /// attack profile), all on unless the doctrine switches one off; the commander sets the side's
    /// options at its first call (`Command::SetAirTactic`).
    #[serde(default = "yes")]
    pub crank: bool,
    #[serde(default = "yes")]
    pub notch: bool,
    #[serde(default = "yes")]
    pub emcon_threat: bool,
    #[serde(default = "yes")]
    pub attack_profile: bool,
    /// Point 7.4 (IA2.4): air logistics of the side, set at the commander's first call
    /// (`Command::SetAirLogistics`): choice of the loadout at rearming, continuous patrols
    /// (half the aircraft on station, the others relieving them), refuelling from tankers.
    #[serde(default = "yes")]
    pub auto_loadout: bool,
    #[serde(default = "yes")]
    pub continuous_cap: bool,
    #[serde(default = "yes")]
    pub air_refuel: bool,
    /// An airborne early warning racetrack behind the main effort, `aew_standoff_km` from its
    /// zone towards the bases, at `aew_alt` (m).
    #[serde(default = "yes")]
    pub aew: bool,
    #[serde(default = "aew_standoff")]
    pub aew_standoff_km: f64,
    #[serde(default = "aew_alt")]
    pub aew_alt: f64,
    /// A tanker racetrack for each combat air patrol farther than `aar_far_km` from the bases,
    /// at `tanker_alt` (m).
    #[serde(default = "aar_far")]
    pub aar_far_km: f64,
    #[serde(default = "tanker_alt")]
    pub tanker_alt: f64,
}

fn yes() -> bool { true }
fn aew_standoff() -> f64 { 150.0 }
fn aew_alt() -> f64 { 9_000.0 }
fn aar_far() -> f64 { 300.0 }
fn tanker_alt() -> f64 { 8_000.0 }

impl DoctrineParams {
    /// Air tactics of the doctrine, in the order of `storm_core::engine::airtactics::NAMES`.
    pub fn air_tactics(&self) -> [bool; storm_core::engine::airtactics::TACTICS] { [self.crank, self.notch, self.emcon_threat, self.attack_profile] }
    /// Air logistics of the doctrine, in the order of `storm_core::engine::airlog::NAMES`.
    pub fn air_logistics(&self) -> [bool; storm_core::engine::airlog::OPTIONS] { [self.auto_loadout, self.continuous_cap, self.air_refuel] }
}

const NATO: &str = include_str!("../../../data/doctrines/otan.toml");
const RUSSIA: &str = include_str!("../../../data/doctrines/russie.toml");

pub fn params(d: Doctrine) -> DoctrineParams {
    toml::from_str(match d { Doctrine::Nato => NATO, Doctrine::Russia => RUSSIA }).expect("doctrine files are checked by the tests")
}

/// What the planner reads: the doctrine adjusted by profile and difficulty.
#[derive(Clone, Debug, PartialEq)]
pub struct Tuning {
    pub d: DoctrineParams,
    /// Share of the ground formations in reserve.
    pub reserve: f64,
    /// Smallest force ratio for a ground attack.
    pub attack_ratio: f64,
    /// A new main effort must score this much better to replace the present one.
    pub inertia: f64,
    /// Weight of offensive objectives against defensive ones.
    pub offence: f64,
    /// Strikes wait for their suppression and escort to be possible (complete plans).
    pub complete_plans: bool,
    /// Strike a high-value enemy ship seen within reach, outside the plan.
    pub opportunities: bool,
    /// Plans compared at the theatre level (the first objectives of the phase).
    pub options: usize,
    /// Theatre and operational cycles (s).
    pub theatre_s: f64,
    pub ops_s: f64,
    /// Remembered enemies older than this are ignored (s); estimate quality.
    pub memory_s: f64,
}

pub fn tuning(cfg: &Config) -> Tuning {
    let d = params(cfg.doctrine);
    let (mut reserve, mut attack_ratio) = (d.reserve, d.attack_ratio);
    let (inertia, offence, complete_plans, opportunities) = match cfg.profile {
        Profile::Aggressive => { reserve *= 0.4; attack_ratio *= 0.7; (0.25, 1.4, false, true) }
        Profile::Cautious => { reserve *= 1.5; attack_ratio *= 1.3; (0.5, 0.7, true, false) }
        Profile::Methodical => (0.1, 1.0, true, false),
        Profile::Opportunist => (0.15, 1.1, false, true),
    };
    let (options, theatre_s, ops_s, memory_s) = match cfg.difficulty {
        Difficulty::Recruit => (2, 3600.0, 180.0, 1800.0),
        Difficulty::Veteran => (4, 1800.0, 60.0, 6.0 * 3600.0),
        Difficulty::Expert => (usize::MAX, 900.0, 30.0, 6.0 * 3600.0),
    };
    Tuning { d, reserve: reserve.min(0.6), attack_ratio, inertia, offence, complete_plans, opportunities, options, theatre_s, ops_s, memory_s }
}
