//! Doctrines, profiles and difficulty (lot P8.7, E10 §5 and §6).
//!
//! A doctrine is data (`data/doctrines/*.toml`, compiled in): how the side carries out a task.
//! The profile and the difficulty adjust it into the `Tuning` the planner reads. Difficulty only
//! changes the quality of decisions: how many plans are compared, how often the commander
//! replans, how well it estimates the enemy, how fast it reacts and how well it coordinates —
//! never what it has or what it sees.
//!
//! Point 7.8 (hypotheses H, to be validated by P), by level recruit / veteran / expert:
//! - reaction delay: a new contact of the side's picture enters the commander's situation only
//!   `react_s` = 90 / 30 / 5 s after the commander first sees it, each delay drawn between half
//!   and one and a half times that value (`rng::Stream::Ai`, per side and contact), the time for
//!   the report to be read, believed and weighed; added to the operational cycle (180 / 60 / 30 s)
//!   it gives a mean reaction of about 3 min / 1 min / 20 s;
//! - surprise: a sharp growth of the enemy in a sector reopens the theatre plan at most every
//!   `surprise_s` = 900 / 300 / 120 s;
//! - coordination: a recruit sends its missions as they come (`coordinated` false): no
//!   coordination group nor common time on target (point 7.3), no launch threshold (aircraft leave
//!   as they are ready), no strike chained after its suppression nor escort waiting with its lead;
//!   the veteran and the expert apply the doctrine in full.

use crate::{Config, Difficulty, Doctrine, Profile};
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DoctrineParams {
    // Point 27.25: no `name` key any more (never read: the doctrine is named by the scenario's
    // `doctrine = "otan" | "russie"` and the dictionary).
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
    /// options at its first call (`Command::SetAirTactic`). Point 27.25: the names of the
    /// scenario's `[[air_tactics]]` (`emcon`, `profile`) are accepted too.
    #[serde(default = "yes")]
    pub crank: bool,
    #[serde(default = "yes")]
    pub notch: bool,
    #[serde(default = "yes", alias = "emcon")]
    pub emcon_threat: bool,
    #[serde(default = "yes", alias = "profile")]
    pub attack_profile: bool,
    /// Point 7.4 (IA2.4): air logistics of the side, set at the commander's first call
    /// (`Command::SetAirLogistics`) unless the scenario sets them for the side (point 27.24):
    /// choice of the loadout at rearming, continuous missions (half the aircraft on station, the
    /// others relieving them: combat air patrols, early warning and tanker racetracks alike, as the
    /// engine's `relief` option), refuelling from tankers. Point 27.25: the scenario's names
    /// (`loadout`; `relief`, `continuous`; `aar`, `refuel`) are accepted too.
    #[serde(default = "yes", alias = "loadout")]
    pub auto_loadout: bool,
    #[serde(default = "yes", alias = "relief", alias = "continuous")]
    pub continuous_cap: bool,
    #[serde(default = "yes", alias = "aar", alias = "refuel")]
    pub air_refuel: bool,
    /// Point 26.11: relief of a continuous patrol by an aircraft of the base with no mission,
    /// off unless the doctrine asks for it (as in the engine).
    #[serde(default)]
    pub relief_pool: bool,
    /// An airborne early warning racetrack behind the main effort, `aew_standoff_km` from its
    /// zone towards the bases, at `aew_alt` (m).
    #[serde(default = "yes")]
    pub aew: bool,
    #[serde(default = "aew_standoff")]
    pub aew_standoff_km: f64,
    #[serde(default = "aew_alt")]
    pub aew_alt: f64,
    /// A tanker racetrack for each combat air patrol farther than `aar_far_km` from the bases,
    /// at `tanker_alt` (m). Point 27.25: `aar_far_km` is read only with `tanker_planning` off
    /// (the planning sizes the racetracks from the fuel each mission lacks).
    #[serde(default = "aar_far")]
    pub aar_far_km: f64,
    #[serde(default = "tanker_alt")]
    pub tanker_alt: f64,
    /// Point 7.13 (`crate::tanker`): the racetracks follow the refuelling need of the patrols and
    /// strikes (off: one for each patrol farther than `aar_far_km`); a racetrack threatened from
    /// the air is covered by a patrol, or gets one of `tanker_escort_size` fighters.
    #[serde(default = "yes")]
    pub tanker_planning: bool,
    #[serde(default = "yes")]
    pub tanker_protect: bool,
    #[serde(default = "two")]
    pub tanker_escort_size: usize,
    /// Lot M22 (points 7.5 and 3.9): naval missions of the AI (`crate::naval`), each switchable.
    /// Defensive mine laying in the sea zones to deny (with a channel along the side's routes),
    /// offensive laying in the enemy's waters (only at the escalation level that allows it).
    #[serde(default = "yes")]
    pub defensive_mining: bool,
    #[serde(default = "yes")]
    pub offensive_mining: bool,
    /// Mine countermeasure vessels sent to the mines known (or suspected after a mine hit) where
    /// the side's ships go.
    #[serde(default = "yes")]
    pub mine_hunting: bool,
    /// Ships short of fuel replenish at sea from a friendly tanker, which keeps station behind the
    /// surface groups.
    #[serde(default = "yes")]
    pub replenish_at_sea: bool,
    /// Helicopters with a dipping sonar dip around the ships of the anti-submarine patrols.
    #[serde(default = "yes")]
    pub dipping_sonar: bool,
    /// Transports and supply ships under way get this many escorts (0: none).
    #[serde(default = "one")]
    pub convoy_escorts: usize,
    /// Requirement F-30 (lot V0d): the mine countermeasures of known mines and the escort of the
    /// transports under way are given as missions (mine clearance, convoy) rather than as orders
    /// to each ship (`crate::naval`). Off when the doctrine leaves it out.
    #[serde(default)]
    pub naval_missions: bool,
    /// Lot M23 (point 7.5, artillery part, `crate::artillery`): support of the units in contact,
    /// on an enemy land contact within `artillery_support_km` of a friendly ground unit.
    #[serde(default = "yes")]
    pub artillery_support: bool,
    #[serde(default = "support_km")]
    pub artillery_support_km: f64,
    /// Preparatory fires on the enemies of a ground attack's zone, for `artillery_prep_min` after
    /// the attack becomes active.
    #[serde(default = "yes")]
    pub artillery_preparation: bool,
    #[serde(default = "prep_min")]
    pub artillery_prep_min: f64,
    /// Counter-battery on the enemy artillery the side has identified.
    #[serde(default = "yes")]
    pub artillery_counter_battery: bool,
    /// Lot M31d (point 26.22): shoot and scoot of the side's field and rocket artillery (the
    /// engine's `emplace`): after each fire mission a battery leaves its position for another.
    #[serde(default)]
    pub artillery_shoot_scoot: bool,
    /// Lot M25 (point 7.9): an offensive under way is kept while its force ratio stays above
    /// this share of `attack_ratio` (H); below it the attack is called off.
    #[serde(default = "hold_share")]
    pub attack_hold_share: f64,
    /// Lot M25: a main effort is kept at least this long after it was chosen (min, H), whatever
    /// the scores, within the same phase.
    #[serde(default = "dwell_min")]
    pub effort_dwell_min: f64,
    /// Lot M27 (point 7.6, `crate::maneuver`): operational manoeuvre of the ground forces, each
    /// behaviour off when the doctrine leaves it out. Fix and outflank: the main effort of a ground
    /// offensive goes by a flank waypoint `maneuver_flank_km` beyond the edge of the objective.
    #[serde(default)]
    pub maneuver_outflank: bool,
    #[serde(default = "flank_km")]
    pub maneuver_flank_km: f64,
    /// Reserve (share: `reserve`) held `maneuver_reserve_km` behind the objective's edge, committed
    /// to a breach or to exploit success (enemy fallen to `maneuver_exploit_share` of its peak).
    #[serde(default)]
    pub maneuver_reserve: bool,
    #[serde(default = "reserve_km")]
    pub maneuver_reserve_km: f64,
    #[serde(default = "exploit_share")]
    pub maneuver_exploit_share: f64,
    /// Phases of an operation: exploitation once the objective is taken, pause after
    /// `maneuver_phase_min` or the loss of `maneuver_phase_losses` of the attack's power.
    #[serde(default)]
    pub maneuver_phases: bool,
    #[serde(default = "phase_min")]
    pub maneuver_phase_min: f64,
    #[serde(default = "phase_losses")]
    pub maneuver_phase_losses: f64,
    /// Withdrawal of a formation whose local force ratio falls below this (0: never), by
    /// `maneuver_withdraw_km`.
    #[serde(default)]
    pub maneuver_withdraw_ratio: f64,
    #[serde(default = "withdraw_km")]
    pub maneuver_withdraw_km: f64,
    /// Registry 26.35 (b): once the reserve is committed, a new one is formed from the formations
    /// new to the operation, else from the fixing group's rearmost (at least two kept fixing).
    #[serde(default)]
    pub maneuver_reserve_rebuild: bool,
    /// Registry 26.35 (c), 26.44: without a ground operation (main effort not ground, attack
    /// deferred or called off) a reserve is still held among the free formations and committed to
    /// plug a breach of a defended zone.
    #[serde(default)]
    pub maneuver_reserve_standby: bool,
    /// Registry 26.35 (d): the withdrawal threshold is modulated by the profile
    /// (`WITHDRAW_PROFILE`), and multiplied by `maneuver_withdraw_defender` (1: no bonus) for a
    /// formation in a defended land zone (the defender holds at a worse ratio).
    #[serde(default)]
    pub maneuver_withdraw_profile: bool,
    #[serde(default = "unit")]
    pub maneuver_withdraw_defender: f64,
    /// Registry 26.35 (e): when the picture shows both flanks alike, the flank of the better going
    /// (land cover along the way) is taken; right when alike too (logged).
    #[serde(default)]
    pub maneuver_flank_terrain: bool,
    /// Registry 26.35 (a): formations already converging from directions more than 90° apart
    /// (pincer) still outflank on their main axis of approach (the most formations within
    /// `maneuver::AXIS_SPREAD`), the others fixing from where they come.
    #[serde(default)]
    pub maneuver_flank_axis: bool,
    /// Registry 26.35: the flank waypoint is moved onto the nearest road of the map within
    /// `maneuver::ROAD_SNAP`, and the going of a flank counts the roads along its way.
    #[serde(default)]
    pub maneuver_flank_roads: bool,
    /// Registry 26.35 (f): an attack that has paused this many times on its objective without
    /// taking it has culminated: its formations hold where they stand until the operation ends
    /// (main effort or scenario phase changed, attack called off). 0: no limit (lot M27).
    #[serde(default)]
    pub maneuver_pauses_max: u32,
    /// Registry 7.3: mutual support between the side's air patrols. A patrol outnumbered by the
    /// enemy aircraft seen over its zone (`plan::SUPPORT_THREAT` around it) gets, at each
    /// operational cycle, one aircraft from the nearest patrol within `mutual_support_km` that is
    /// not threatened and keeps at least one. Off unless a doctrine file asks for it.
    #[serde(default)]
    pub mutual_support: bool,
    #[serde(default = "mutual_km")]
    pub mutual_support_km: f64,
}

fn flank_km() -> f64 { 5.0 }
fn mutual_km() -> f64 { 150.0 }
fn reserve_km() -> f64 { 5.0 }
fn exploit_share() -> f64 { 0.5 }
fn phase_min() -> f64 { 120.0 }
fn phase_losses() -> f64 { 0.3 }
fn withdraw_km() -> f64 { 5.0 }
fn unit() -> f64 { 1.0 }

fn yes() -> bool { true }
fn one() -> usize { 1 }
fn two() -> usize { 2 }
fn support_km() -> f64 { 4.0 }
fn prep_min() -> f64 { 15.0 }
fn hold_share() -> f64 { 0.5 }
fn dwell_min() -> f64 { 30.0 }
fn aew_standoff() -> f64 { 150.0 }
fn aew_alt() -> f64 { 9_000.0 }
fn aar_far() -> f64 { 300.0 }
fn tanker_alt() -> f64 { 8_000.0 }

impl DoctrineParams {
    /// Air tactics of the doctrine, in the order of `storm_core::engine::airtactics::NAMES`.
    pub fn air_tactics(&self) -> [bool; storm_core::engine::airtactics::TACTICS] { [self.crank, self.notch, self.emcon_threat, self.attack_profile] }
    /// Air logistics of the doctrine, in the order of `storm_core::engine::airlog::NAMES`.
    pub fn air_logistics(&self) -> [bool; storm_core::engine::airlog::OPTIONS] { [self.auto_loadout, self.continuous_cap, self.air_refuel, self.relief_pool] }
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
    /// Point 7.8: mean delay (s) between the first sight of a contact and its use in decisions.
    pub react_s: f64,
    /// Point 7.8: shortest time (s) between two reconsiderations of the plan on a surprise.
    pub surprise_s: f64,
    /// Point 7.8: packages coordinated (groups, time on target, chains, launch thresholds).
    pub coordinated: bool,
    /// Registry 26.35 (d): factor of the profile on the withdrawal threshold (1 unless the doctrine
    /// asks for it, `maneuver_withdraw_profile`).
    pub withdraw_profile: f64,
}

/// Registry 26.35 (d): factors of the profiles on the withdrawal threshold (H, to be validated by
/// P): aggressive, cautious, methodical, opportunist. A cautious commander falls back sooner.
pub const WITHDRAW_PROFILE: [f64; 4] = [0.6, 1.4, 1.0, 0.8];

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
    let (react_s, surprise_s, coordinated) = match cfg.difficulty {
        Difficulty::Recruit => (REACT_S[0], 900.0, false),
        Difficulty::Veteran => (REACT_S[1], 300.0, true),
        Difficulty::Expert => (REACT_S[2], 120.0, true),
    };
    let withdraw_profile = if d.maneuver_withdraw_profile {
        WITHDRAW_PROFILE[match cfg.profile { Profile::Aggressive => 0, Profile::Cautious => 1, Profile::Methodical => 2, Profile::Opportunist => 3 }]
    } else { 1.0 };
    Tuning { d, reserve: reserve.min(0.6), attack_ratio, inertia, offence, complete_plans, opportunities, options, theatre_s, ops_s, memory_s, react_s, surprise_s, coordinated, withdraw_profile }
}

/// Point 7.8: mean reaction delays (s) of the recruit, veteran and expert (hypotheses H).
pub const REACT_S: [f64; 3] = [90.0, 30.0, 5.0];

/// Point 7.8: delay (s) before a new contact enters the situation of side `side`'s commander,
/// drawn between half and one and a half times the level's mean (counter-based, stream `Ai`).
pub fn reaction_delay(tu: &Tuning, seed: u64, side: u8, contact: u32) -> f64 {
    tu.react_s * (0.5 + storm_core::rng::uniform(seed, storm_core::rng::Stream::Ai, 1, u64::from(side), u64::from(contact)))
}
