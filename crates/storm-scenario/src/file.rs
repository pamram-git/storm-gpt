//! Hand-written TOML scenarios (lot P3.10, ADR-06).
//!
//! Units in the file are those of an operations order: degrees, knots, metres, kilometres,
//! minutes, °C; the loader converts them to SI. A scenario holds:
//!
//! ```toml
//! [scenario]
//! name = "…"
//! start = "2027-02-15T15:30:00Z"     # UTC
//! seed = 1
//!
//! [weather]                           # theatre default (all fields optional)
//! wind_from = 240                     # degrees, direction the wind blows from
//! wind_kt = 12
//! cloud_cover = 0.6                   # 0 clear … 1 overcast
//! cloud_base_m = 900
//! cloud_top_m = 2500
//! precip = "none"                     # none | rain | snow
//! precip_mm_h = 0
//! visibility_km = 15
//! temperature_c = -2
//!
//! [[weather.zone]]                    # a front: polygon, optional drift, timeline
//! name = "front"
//! polygon = [[54.0, 14.0], [58.0, 14.0], [58.0, 16.0], [54.0, 16.0]]   # [lat, lon]
//! drift_to = 90                       # degrees
//! drift_kt = 20
//! edge_km = 40                       # soft edge (lot P15), optional
//! showers = 0.5                       # shower cells 0…1 (lot P15), optional; cell_km = 25
//! [[weather.zone.step]]
//! at_min = 0
//! wind_from = 250
//! wind_kt = 35
//!
//! [[weather.front]]                   # a front (lot P15): line moving with its band of weather
//! name = "cold front"
//! kind = "cold"                       # cold | warm | occluded | stationary
//! line = [[53.0, 14.0], [57.0, 15.0], [60.5, 15.5]]   # [lat, lon]
//! drift_to = 90
//! drift_kt = 20
//! behind_km = 150                     # optional, by kind; ahead_km, edge_km (40), showers (0.6)
//! [[weather.front.step]]
//! at_min = 0
//! precip = "rain"
//! precip_mm_h = 5
//!
//! [[base]]
//! name = "Chkalovsk"
//! lat = 54.766
//! lon = 20.397
//! elevation_m = 20
//!
//! [[route]]
//! name = "CAP north"
//! points = [[55.3, 19.6], [55.6, 20.4]]
//!
//! [[unit]]
//! name = "Sokol 1"
//! platform = "dbs:aircraft:403"     # base key (or exact platform name)
//! side = "red"                        # red | blue | neutral (point 26.33: passive, no AI, never engaged on anyone's own)
//! count = 2                           # optional: several identical units in a group
//! base = "Chkalovsk"                  # aircraft: home base; starts there unless lat/lon given
//! ship = "Charles de Gaulle"          # aircraft: embarked on that carrier (unit named earlier), launched from its deck;
//!                                     # underwater vehicle (registry 24.29): carried by that ship, put in the water by order
//! patrol = "CAP north"                # route flown in a loop (any unit since lot ED3 bis)
//! route = "CAP north"                 # or: route followed once, a transit corridor (lot ED3 bis)
//! alt_m = 7000
//! speed_kt = 450
//! lat = 54.65                         # optional start position (otherwise the base)
//! lon = 19.9
//! goto = [55.5, 18.0]                 # optional destination [lat, lon]
//! depth_m = 80                        # submarines
//! delay_min = 0                       # optional: order given after this delay
//! nation = "GB"                       # optional (lot P16.8): one of the platform's nations; chooses
//!                                     # the stores used by some nations only (default: the
//!                                     # formation's nation, else the one most present on the side)
//!                                     # registry 55.6: an aircraft at its base with a route and a delay
//!                                     # takes off for the route's first point once the delay is over
//!
//! [[mission]]                          # (excerpt) resupply by transport aircraft (lot P10.98)
//! side = "blue"
//! name = "Airlift"
//! kind = "ravitaillement"
//! from = "Powidz"                      # bases of departure and arrival ([[base]] names)
//! to = "Amari"
//! load = [{ weapon = "dbs:munition:aim-120c", count = 16 }]
//! fuel_kg = 20000                      # registry 55.6: fuel per rotation (kg), from the departure
//!                                     # base's fuel stock, as the line "Fuel (kg)" of the player's form
//! repeat = true
//! ```

use crate::models;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use storm_core::astro;
use storm_core::engine::{Command, Engine, Motion, UnitId, UnitSpec};
use storm_core::math::DEG;
use storm_core::time::{Tick, TICK_S};
use storm_core::weather::{Conditions, Front, FrontKind, Precip, Shape, Timeline, Weather, Zone};
use storm_data::{Base, Domain};

const KT: f64 = 1852.0 / 3600.0;

#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct ScenarioFile {
    pub scenario: Header,
    #[serde(default)]
    pub weather: Option<WeatherSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub base: Vec<BaseSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub route: Vec<RouteSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unit: Vec<UnitFileSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formation: Vec<FormationFileSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub battery: Vec<BatteryFileSpec>,
    /// Command posts and order delays (lot P7.6).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub command: Vec<CommandFileSpec>,    /// Sides commanded by the AI (lot P8.1).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ai: Vec<AiFileSpec>,
    /// Objectives of the sides by phase (lot P8.2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub objective: Vec<ObjectiveFileSpec>,
    /// Missions set by the scenario (lot P8.2): standing orders for named units.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mission: Vec<MissionFileSpec>,
    /// Coordination groups with a chosen time on target (series 1, point 7.14).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub coord_group: Vec<CoordGroupFileSpec>,
    /// Planned targets (lot P10.105): fixed installations a side knows from the start.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub planned_target: Vec<PlannedFileSpec>,
    /// End of the scenario (lot 131): end time and optional conditions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<EndFileSpec>,
    /// Minefields laid before the start (lot M11).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub minefield: Vec<MinefieldFileSpec>,
    /// Channels through the minefields of a side (point 25.3, lot M22).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mine_channel: Vec<MineChannelFileSpec>,
    /// Space (lot P11.2): switch, reference point, satellites added to or removed from a side.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space: Option<SpaceFileSpec>,
    /// Geopolitics (lot P12.1): escalation ladder, political delay, territories.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geopolitics: Option<GeopoliticsFileSpec>,
    /// Weapon employment doctrine (point 7.1): rounds per target and firing distance by domain.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weapon_doctrine: Vec<WeaponDoctrineFileSpec>,
    /// Air tactics (point 7.2): crank, notch, emission control by threat, attack profile.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub air_tactics: Vec<AirTacticsFileSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ammo_economy: Vec<AmmoEconomyFileSpec>,
    /// TA-07 (P 24/12/2026): share of their load (%) units keep from their own automatic fire.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fire_reserve: Vec<FireReserveFileSpec>,
    /// Air logistics (point 7.4, IA2.4): choice of the loadout, continuous patrols, refuelling.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub air_logistics: Vec<AirLogisticsFileSpec>,
    /// Depth reflex of the submarines (point 26.14), by side or unit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_reflex: Vec<SubReflexFileSpec>,
    /// Zones of engagement (F-34): rules of a side for the contacts inside a zone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roe_zone: Vec<RoeZoneFileSpec>,
    /// Declarative scenario events (requirement F-132): trigger, conditions, actions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub event: Vec<EventFileSpec>,
    /// Registry 37.2 (decision of P of 14/12/2026): briefing of each side, in French and in
    /// English (`[briefing.blue]`, `[briefing.red]`, keys `fr` and `en`); STORM shows the
    /// player's side's in the language of the interface (else the other), else the description.
    #[serde(default, skip_serializing_if = "Briefings::is_empty")]
    pub briefing: Briefings,
}

/// Registry 37.2: the briefings of the two sides.
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Briefings {
    #[serde(default, skip_serializing_if = "SideBriefing::is_empty", alias = "bleu")]
    pub blue: SideBriefing,
    #[serde(default, skip_serializing_if = "SideBriefing::is_empty", alias = "rouge")]
    pub red: SideBriefing,
}

impl Briefings {
    pub fn is_empty(&self) -> bool { self.blue.is_empty() && self.red.is_empty() }
    /// The briefing of a side (0 blue, 1 red) in `lang` ("fr" or "en"), else in the other
    /// language; None when the side has none.
    pub fn of(&self, side: u8, lang: &str) -> Option<&str> {
        let b = if side == 0 { &self.blue } else { &self.red };
        let (a, o) = if lang == "fr" { (&b.fr, &b.en) } else { (&b.en, &b.fr) };
        [a, o].into_iter().map(|x| x.trim()).find(|x| !x.is_empty())
    }
}

/// Registry 37.2: the briefing of a side, in French and in English.
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SideBriefing {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub fr: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub en: String,
}

impl SideBriefing {
    pub fn is_empty(&self) -> bool { self.fr.trim().is_empty() && self.en.trim().is_empty() }
}

/// A zone of engagement (F-34): for `side`, the rules `roe` ("free", "tight", "hold"; "libres",
/// "restreintes", "tenues") apply to the contacts inside `zone` (a circle or a polygon, as the
/// other zones); they come before the side's, formation's and mission's rules, not before a
/// unit's own. `name` is shown on the map.
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct RoeZoneFileSpec {
    pub side: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    pub roe: String,
    pub zone: ZoneFileSpec,
}

/// A declarative scenario event (requirement F-132): it fires once, the first second at which
/// its `trigger` and every `condition` hold, and does its actions in this order: `message` to the
/// player, missions of `cancel` cancelled, missions of `activate` started (held waiting from the
/// start until then), units of `reinforce` (names of unit lines, formations or units) brought into
/// the world (held out of it from the start, with their orders), rules of engagement `roe` of a
/// side, `end` of the scenario (`blue`, `red` or `draw`).
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct EventFileSpec {
    pub name: String,
    pub trigger: EventCondFileSpec,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub condition: Vec<EventCondFileSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<EventMessageFileSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cancel: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activate: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reinforce: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roe: Option<EventRoeFileSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
}

/// Message of an event in English and French; one alone serves for both languages.
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct EventMessageFileSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr: Option<String>,
}

/// Rules of engagement given to a side by an event: `level` = "libres", "restreintes" or
/// "tenues" ("free", "tight", "hold").
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct EventRoeFileSpec { pub side: String, pub level: String }

/// A trigger or condition of an event, by `type`:
/// - "time" ("heure"): `at` (UTC time) or `after_min` (minutes after the start), and
///   `jitter_min`: a random offset of up to that many minutes either way, drawn once from the
///   scenario's seed (the same seed gives the same time);
/// - "units_lost" ("unites_perdues"): `units` (names of unit lines, formations or units), `count`
///   lost among them (all by default);
/// - "side_losses" ("pertes"): `side`, `count` units lost, `domains` (all by default);
/// - "zone_entered" ("zone"): `side`, `zone` (circle or polygon, as everywhere), `count` living
///   units inside (1 by default), `domains` (all by default);
/// - "objective" ("objectif"): `objective` (its name; `side` when two sides use the name),
///   `outcome` = "achieved", "failed" or "decided" (default; French "atteint", "echoue", "tranche").
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct EventCondFileSpec {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jitter_min: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub units: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<ZoneFileSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub objective: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
}

/// One line of the submarines' depth reflex (point 26.14): for a side, or a unit of it when
/// `unit` names one, `depth` on (`true`) or off (`false`); without a line the reflex is on.
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct SubReflexFileSpec {
    pub side: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    pub depth: bool,
}

/// One line of air logistics (point 7.4, IA2.4) for a side, each behaviour on (`true`) or off
/// (`false`); a missing one keeps the default (`loadout` on, `relief` off, `aar` on). `loadout`:
/// an aircraft rearming for a mission takes the published configuration that suits it;
/// `relief`: continuous patrols (half the aircraft on station, the others relieve them before
/// their bingo); `aar`: aircraft short of fuel refuel from a tanker on station. Point 27.25: the
/// names of the doctrines and missions are accepted too (`auto_loadout`; `continuous`,
/// `continuous_cap`; `refuel`, `air_refuel`).
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct AirLogisticsFileSpec {
    pub side: String,
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "auto_loadout")]
    pub loadout: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "continuous", alias = "continuous_cap")]
    pub relief: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "refuel", alias = "air_refuel")]
    pub aar: Option<bool>,
    /// Point 26.11: a continuous patrol with no reserve left borrows an aircraft of the base.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relief_pool: Option<bool>,
}

/// One line of air tactics (point 7.2): for a side, or a unit of it when `unit` names one, each
/// behaviour on (`true`) or off (`false`); a missing one keeps what the side (or the default: all
/// on) says. `crank`: turn after firing to keep the target at the edge of the radar while the
/// missile needs it; `notch`: beam the radar that guides a missile on the aircraft; `emcon`:
/// radars off within a known threat when not needed, on to fire; `profile`: low-level ingress,
/// detour around known air defences and pop-up of the strikes. Point 27.25: the doctrines' names
/// `emcon_threat` and `attack_profile` are accepted too.
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct AirTacticsFileSpec {
    pub side: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crank: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notch: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "emcon_threat")]
    pub emcon: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "attack_profile")]
    pub profile: Option<bool>,
    /// Registry 48.15: game rule `radar_battery` (a battery known by its radar alone is a known
    /// air defence for the emission control and the attack profile too), off by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radar_battery: Option<bool>,
    /// Registry 48.17: game rule `plan_first` (a custom flight plan is flown up to a strict release
    /// line, then the strict release applies), off by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_first: Option<bool>,
}

/// A side setting or a unit override for ammunition economy (registry 51.11).
#[derive(Debug, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct AmmoEconomyFileSpec {
    pub side: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    pub on: bool,
}

/// One line of weapon employment doctrine (point 7.1, 03/12/2026): for a side, or a unit of it
/// when `unit` names one; `domain` = "air", "surface", "land" or "subsurface"; `rounds` fired at
/// one target (1 to 8) and `range_pct` the firing distance as a share of the weapon's reach (30 to
/// 100); a missing value keeps the default (2 / 4 / 1 / 1 rounds, 85 % against aircraft, 90 % else).
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct WeaponDoctrineFileSpec {
    pub side: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    pub domain: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rounds: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range_pct: Option<u8>,
}

/// Rounds a group of units keeps back (TA-07): `pct` % of each weapon carried at the start
/// (rounded up), fired only on an attack order of the player.
#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct FireReserveFileSpec {
    pub units: Vec<String>,
    pub pct: u8,
}

/// Geopolitics of a scenario (lot P12.1). The section turns the module on (with Geopolitics on
/// in Options); every field is optional. `delay_h`: political delay of an escalation request
/// (default 2 h); `legitimacy_min`: legitimacy (0 to 100) below which a request is refused
/// (default 40); `area` = [west, south, east, north] in degrees, the box the territories are
/// clipped to (default: the units' box widened by 8° of latitude and 15° of longitude). Point
/// 27.30: `bounds = { south, west, north, east }` says the same box with named sides (preferred;
/// `area` keeps its order, never reinterpreted); give one or the other.
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct GeopoliticsFileSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delay_h: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legitimacy_min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<[f64; 4]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<GeoBounds>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub side: Vec<GeoSideSpec>,
    /// Scenario events (lot P12.3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub event: Vec<GeoEventSpec>,
    /// Cyber teams by side (lot P12.4; 2 each by default, 0: none, at most `CYBER_TEAMS_MAX`),
    /// e.g. `{ blue = 2, red = 3 }`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cyber: BTreeMap<String, u8>,
}

/// The box of the territories with named sides, in degrees (point 27.30).
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone, Copy, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GeoBounds { pub south: f64, pub west: f64, pub north: f64, pub east: f64 }

/// Most cyber teams of a side (point 27.44, H): the default is 2.
pub const CYBER_TEAMS_MAX: u8 = 10;

/// A scenario event (lot P12.3). Triggers (every one given must hold): `at_h` (hours after the
/// start), `gauge` (`legitimite`, `opinion` or `cohesion`) with `below` or `above`, `level_at_least`,
/// for `side`. Effects: `message` (journal, for everyone), `change` of the gauges of `side`
/// (e.g. `{ opinion = -10 }`), `set_level` of `side`, `reinforce` (names of units or formations held
/// out of the world until then), `join` (ISO code of a neutral country that joins `side`), `end`
/// (`blue`, `red` or `draw`).
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct GeoEventSpec {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_h: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gauge: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub below: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub above: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level_at_least: Option<GeoLevelSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub change: BTreeMap<String, f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_level: Option<GeoLevelSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reinforce: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub join: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
}

/// A side in the geopolitics (lot P12.1): starting level (`crise`, `conflit limité`, `conflit
/// ouvert`, `frappes en profondeur`, or 1 to 4; default `crise`); countries added to or removed
/// from its territory (ISO 3166-1 alpha-2 codes; by default the countries of its units, in its
/// alliance); polygons added to it, e.g. occupied areas: `territory` in [latitude, longitude]
/// like the rest of the file (point 27.30, preferred), or `polygon` in [longitude, latitude]
/// (the first form, kept as it is: never reinterpreted).
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct GeoSideSpec {
    pub side: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<GeoLevelSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remove: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub polygon: Vec<Vec<[f64; 2]>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub territory: Vec<Vec<[f64; 2]>>,
    /// Gauges at the start (lot P12.3; default 60, 60, 70).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legitimacy: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opinion: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cohesion: Option<f64>,
}

/// Space settings of a scenario (lot P11.2), every field optional. By default, with space on in
/// Options, each side gets the satellites of its nations and of its alliance (NATO and the EU;
/// Russia and Belarus); `side` blocks add or remove whole systems (base keys). `area` = [lat, lon]
/// of the reference point for the passes (default: centre of the units).
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct SpaceFileSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub side: Vec<SpaceSideSpec>,
    /// Background GNSS jamming of Kaliningrad (lot P11.5.c), off by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gnss_kaliningrad: Option<bool>,
    /// Starlink (lot P11.6.d), off by default: only the blue side's Starlink terminals work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starlink: Option<bool>,
    /// GNSS jamming zones drawn in the scenario (lot P11.5.c).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gnss_zone: Vec<GnssZoneSpec>,
    /// Satellite communications jamming zones drawn in the scenario (lot P11.6.e).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub satcom_zone: Vec<SatcomZoneSpec>,
    /// Rule of engagement "space weapons" per side (lot P11.8): `interdites` (default),
    /// `reversibles`, `tout`; e.g. `roe = { red = "tout" }`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub roe: BTreeMap<String, String>,
}

/// A satellite communications jamming zone of the scenario (lot P11.6.e): centre [lat, lon]
/// (degrees) and radius on the terminals (km).
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct SatcomZoneSpec {
    pub name: String,
    pub center: [f64; 2],
    pub radius_km: f64,
}

/// A GNSS jamming zone of the scenario (lot P11.5.c): centre [lat, lon] (degrees), maximum radius
/// against ground receivers (km), against airborne ones (km, default the ground radius), and the
/// position offset of its spoofing (km, default none).
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct GnssZoneSpec {
    pub name: String,
    pub center: [f64; 2],
    pub radius_ground_km: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius_air_km: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spoof_km: Option<f64>,
}

/// Background GNSS jamming of Kaliningrad (lot P11.5.c, playful values, class E from public
/// reports): centre of the oblast; 150 km against ground receivers (disturbances reported in
/// Klaipeda, 50 km beyond the border, Reuters May 2026); 400 km against aircraft (Lithuanian
/// regulator, LRT March 2026: "can affect aircraft at distances exceeding 400 kilometres").
/// Jamming only: the spoofing reported since 2025 (Defense News, July 2025) targets civil
/// receivers; military weapons and drones are left to the jammers that spoof (Pole-21).
pub fn kaliningrad_zone() -> storm_core::engine::gnss::GnssZone {
    use storm_core::math::DEG;
    storm_core::engine::gnss::GnssZone { name: "Kaliningrad".into(), lat: 54.71 * DEG, lon: 20.51 * DEG,
        range_ground: 150_000.0, range_air: 400_000.0, spoof_offset: 0.0 }
}

/// Satellite systems added to or removed from a side (lot P11.2).
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct SpaceSideSpec {
    pub side: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub remove: Vec<String>,
}

/// Options of the application that change how a scenario loads.
#[derive(Debug, Default, Clone, Copy)]
pub struct LoadOptions {
    /// Space domain (Options, lot P11.2).
    pub space: bool,
    /// Geopolitics (Options, lot P12.1): used by the scenarios that have a `[geopolitics]` section.
    pub geopolitics: bool,
}

/// NATO members and the EU (bloc 0), Russia and Belarus (bloc 1), for the satellites (lot P11.2).
fn bloc(nation: &str) -> Option<u8> {
    const WEST: [&str; 34] = ["AL", "BE", "BG", "CA", "HR", "CZ", "DK", "EE", "FI", "FR", "DE", "GR", "HU", "IS", "IT", "LV", "LT", "LU",
        "ME", "NL", "MK", "NO", "PL", "PT", "RO", "SK", "SI", "ES", "SE", "TR", "GB", "US", "EU", "UK"];
    if WEST.contains(&nation) { Some(0) } else if ["RU", "BY"].contains(&nation) { Some(1) } else { None }
}

/// Satellites of a scenario (lot P11.2): public elements of the orbit file (lot diffusion 2,
/// `crate::orbits`; none: every satellite on its reference orbit), reference orbits for the rest
/// of each system, sides by nation and alliance, then the scenario's additions and removals.
/// Satellites, reference point (rad), date of the elements, notes.
type SpaceSetup = (Vec<storm_core::engine::space::SpaceSat>, f64, f64, String, Vec<String>);

fn space_satellites(f: &ScenarioFile, base: &Base, e: &Engine, orbits: Option<&storm_data::orbits::OrbitFile>, mut notes: Vec<String>) -> Result<SpaceSetup, String> {
    use storm_core::engine::space::{reference_orbit, Orbit, SpaceSat, DRAG_MAX_AGE_S};
    let start = e.start();
    let spec = f.space.clone().unwrap_or_default();
    // Nations of each side and its bloc, from its units: each unit votes for the blocs of its
    // platform's nations (shares of one vote), the side takes the bloc with the most votes (a
    // MiG-29 also flown by Poland does not make the red side Western).
    let mut nations: [BTreeMap<String, f64>; 2] = [BTreeMap::new(), BTreeMap::new()];
    let mut votes = [[0.0f64; 2]; 2];
    let (mut x, mut y, mut z, mut n) = (0.0, 0.0, 0.0, 0usize);
    for u in e.units() {
        if let Some(p) = base.platforms.get(u.platform as usize) && u.side < 2 && !p.nations.is_empty() {
            let w = 1.0 / p.nations.len() as f64;
            for na in &p.nations {
                *nations[u.side as usize].entry(na.clone()).or_default() += w;
                if let Some(b) = bloc(na) { votes[u.side as usize][b as usize] += w; }
            }
        }
        x += storm_core::math::cos(u.lat) * storm_core::math::cos(u.lon);
        y += storm_core::math::cos(u.lat) * storm_core::math::sin(u.lon);
        z += storm_core::math::sin(u.lat);
        n += 1;
    }
    let (lat, lon) = match spec.area {
        Some([la, lo]) => (la * DEG, lo * DEG),
        None if n > 0 => (storm_core::math::atan2(z, storm_core::math::sqrt(x * x + y * y)), storm_core::math::atan2(y, x)),
        None => return Err("space: no unit and no [space] area".into()),
    };
    let side_bloc = |s: usize| -> Option<u8> {
        let v = votes[s];
        if v[0] == 0.0 && v[1] == 0.0 { None } else if v[0] >= v[1] { Some(0) } else { Some(1) }
    };
    let blocs = [side_bloc(0), side_bloc(1)];
    let side_of = |sys: &storm_data::SatelliteSystem| -> Option<u8> {
        // By alliance when the two sides are in different blocs, else by nation (the side whose
        // units count most of the system's nations).
        let sb: BTreeSet<u8> = sys.nations.iter().filter_map(|n| bloc(n)).collect();
        if blocs[0] != blocs[1] {
            let hits: Vec<u8> = (0..2u8).filter(|s| blocs[*s as usize].is_some_and(|b| sb.contains(&b))).collect();
            if hits.len() == 1 { return Some(hits[0]); }
        }
        let w = |s: usize| sys.nations.iter().map(|na| nations[s].get(na).copied().unwrap_or(0.0)).sum::<f64>();
        let (w0, w1) = (w(0), w(1));
        if w0 > w1 { Some(0) } else if w1 > w0 { Some(1) } else { None }
    };
    let mut side_by_system: BTreeMap<String, Option<u8>> = base.satellites.iter().map(|s| (s.key.clone(), side_of(s))).collect();
    for sd in &spec.side {
        let side = self::side_of(&sd.side, "space: side")?;
        for k in &sd.add {
            let slot = side_by_system.get_mut(k).ok_or_else(|| format!("space: no satellite system {k:?} in the base"))?;
            *slot = Some(side);
        }
        for k in &sd.remove {
            let slot = side_by_system.get_mut(k).ok_or_else(|| format!("space: no satellite system {k:?} in the base"))?;
            if *slot == Some(side) { *slot = None; }
        }
    }
    let mut sats = Vec::new();
    let date = orbits.map(|o| o.date.clone()).unwrap_or_default();
    let assigned = orbits.map(|o| o.assign(&base.satellites)).unwrap_or_else(|| vec![Vec::new(); base.satellites.len()]);
    let mut old = 0usize;
    for (i, sys) in base.satellites.iter().enumerate() {
        let side = side_by_system[&sys.key];
        let elements = &assigned[i];
        for t in elements {
            let rec = storm_core::sgp4::Satrec::from_tle(&t.line1, &t.line2).map_err(|e| format!("{}: {}", t.name, e.0))?;
            let epoch_unix = (rec.epoch_jd - 2_440_587.5 + rec.epoch_fr) * 86_400.0;
            let no_drag = (start - epoch_unix).abs() > DRAG_MAX_AGE_S;
            if no_drag { old += 1; }
            sats.push(SpaceSat { system: sys.key.clone(), name: t.name.clone(), side, orbit: Orbit::Tle { line1: t.line1.clone(), line2: t.line2.clone(), no_drag }, category: sys.category.clone(), public: true });
        }
        let missing = sys.count.saturating_sub(elements.len() as u32);
        if missing > 0 {
            // Pattern turned by a draw of the scenario's seed, one stream per system.
            let phase = storm_core::rng::uniform(f.scenario.seed, storm_core::rng::Stream::Space, i as u64, 0, 0);
            for k in 0..missing {
                let r = reference_orbit(start, sys.perigee, sys.apogee, sys.inclination, sys.planes, missing, k, phase);
                sats.push(SpaceSat { system: sys.key.clone(), name: format!("{} ({}/{})", sys.name, k + 1, missing), side, orbit: Orbit::Reference(r), category: sys.category.clone(), public: false });
            }
            notes.push(format!("{} : {missing} satellite(s) sans élément public, sur l'orbite de référence de la base", sys.name));
        }
    }
    if old > 0 { notes.push(format!("{old} élément(s) orbitaux à plus de 30 jours de la date du scénario : vol sans traînée, passages approximatifs")); }
    Ok((sats, lat, lon, date, notes))
}

/// A minefield laid before the start (lot M11): side, mine (base key or name), centre in degrees,
/// radius in km, number of mines; laid where the sea floor suits the mine. Point 3.9: `ship_count`
/// (the mines fire at the n-th ship, 1 to 10) and `moored_depth_m` (moored mines, case that deep
/// under the surface, 2 to 50 m); `own_risk` (lot M15: the mines are dangerous to their own side
/// too, no channel being modelled; off by default, the laying side knowing its channels).
#[derive(Debug, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct MinefieldFileSpec {
    pub side: String, pub weapon: String, pub lat: f64, pub lon: f64, pub radius_km: f64, pub count: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship_count: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moored_depth_m: Option<f64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own_risk: bool,
}

/// A channel through the minefields of a side (point 25.3, lot M22): polyline of `points`
/// ([lat, lon] in degrees, at least two), full width `width_m` (50 to 5 000 m); `known_by`: other
/// sides that know it ("blue", "red"; the laying side always does). No mine of the side is laid
/// inside it, and its mines spare the units inside it whose side knows it.
#[derive(Debug, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct MineChannelFileSpec {
    pub side: String,
    pub points: Vec<[f64; 2]>,
    pub width_m: f64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub known_by: Vec<String>,
}

/// End of the scenario (lot 131), every field optional, the first condition reached ending it:
/// `at` (UTC end time) or `hours` (after the start); `objectives` = "blue", "red", "any" or
/// "both" (every objective of that side decided); `score_margin` (a side leads by that many
/// points); `attrition_pct` (a side has lost that share of its units, of `attrition_domains`
/// only if given); `quiet_hours` (no shot fired for that long). With none of them, the
/// application sets a safety end (96 h by default, Options).
#[derive(Debug, Default, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct EndFileSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hours: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub objectives: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score_margin: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attrition_pct: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attrition_domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quiet_hours: Option<f64>,
}

/// The end conditions of the file, against the start of the scenario (Unix seconds).
pub fn end_spec(f: &EndFileSpec, start: f64) -> Result<storm_core::engine::ends::EndSpec, String> {
    use storm_core::engine::ends::{EndSpec, Sides};
    let ticks = |h: f64| storm_core::time::Tick((h * 3600.0 / storm_core::time::TICK_S).round().max(0.0) as u64);
    let at = match (&f.at, f.hours) {
        (Some(_), Some(_)) => return Err("end: give at or hours, not both".into()),
        (Some(a), None) => {
            let h = (parse_utc(a)? - start) / 3600.0;
            if h <= 0.0 { return Err(format!("end: {a} is not after the start")); }
            Some(ticks(h))
        }
        (None, Some(h)) if h > 0.0 => Some(ticks(h)),
        (None, Some(_)) => return Err("end: hours must be positive".into()),
        (None, None) => None,
    };
    let decided = match f.objectives.as_deref() {
        None => None,
        Some("blue" | "bleu") => Some(Sides::Blue),
        Some("red" | "rouge") => Some(Sides::Red),
        Some("any" | "un" | "either") => Some(Sides::Either),
        Some("both" | "les-deux") => Some(Sides::Both),
        Some(x) => return Err(format!("end: objectives {x:?} (blue, red, any, both)")),
    };
    if f.score_margin.is_some_and(|m| m <= 0.0) { return Err("end: score_margin must be positive".into()); }
    let attrition = match f.attrition_pct {
        None => None,
        Some(p) if p > 0.0 && p <= 100.0 => Some((p / 100.0, domain_bits(&f.attrition_domains, "end attrition_domains")?)),
        Some(p) => return Err(format!("end: attrition_pct {p} (0 to 100)")),
    };
    let quiet = match f.quiet_hours { None => None, Some(h) if h > 0.0 => Some(ticks(h)), Some(_) => return Err("end: quiet_hours must be positive".into()) };
    Ok(EndSpec { at, safety: false, decided, margin: f.score_margin, attrition, quiet })
}

/// Planned targets of a side (lot P10.105): named units of the scenario, fixed installations
/// located by intelligence before the start, known to every unit of the side as identified
/// contacts until destroyed.
#[derive(Debug, Deserialize, serde::Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct PlannedFileSpec { pub side: String, pub units: Vec<String> }

/// A zone: a circle (centre in degrees, radius in km) or, lot ED3 bis, a polygon of at least three
/// [lat, lon] points (degrees), whose enclosing circle then stands for the centre and radius.
#[derive(Debug, Deserialize, serde::Serialize, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct ZoneFileSpec {
    #[serde(default)]
    pub lat: f64,
    #[serde(default)]
    pub lon: f64,
    #[serde(default)]
    pub radius_km: f64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub polygon: Vec<[f64; 2]>,
}

impl ZoneFileSpec {
    /// Point 27.37: a zone is a polygon of three points or more, or a circle of positive radius
    /// (a point when `point`, as a fallback position); on the globe. A polygon of one or two
    /// points was ignored, leaving a circle of radius 0 at 0°, 0°.
    pub fn check(&self, what: &str, point: bool) -> Result<(), String> {
        let on_globe = |la: f64, lo: f64| (-90.0..=90.0).contains(&la) && (-180.0..=180.0).contains(&lo);
        if !self.polygon.is_empty() {
            if self.polygon.len() < 3 { return Err(format!("{what}: a polygon zone needs at least 3 points [lat, lon] ({} given)", self.polygon.len())); }
            if let Some(p) = self.polygon.iter().find(|p| !on_globe(p[0], p[1])) { return Err(format!("{what}: polygon point {p:?} outside the globe ([lat, lon] in degrees)")); }
            return Ok(());
        }
        if !on_globe(self.lat, self.lon) { return Err(format!("{what}: zone centre ({}, {}) outside the globe (lat, lon in degrees)", self.lat, self.lon)); }
        if !point && (self.radius_km.is_nan() || self.radius_km <= 0.0) { return Err(format!("{what}: zone radius_km {} (more than 0; or a polygon of 3 points or more)", self.radius_km)); }
        Ok(())
    }

    fn zone(&self) -> storm_core::engine::missions::Zone {
        use storm_core::math::DEG;
        if let Some(p) = self.poly() {
            let (lat, lon, r) = storm_core::engine::shapes::enclosing(&p);
            return storm_core::engine::missions::Zone { lat, lon, radius: r.max(500.0) };
        }
        storm_core::engine::missions::Zone { lat: self.lat * DEG, lon: self.lon * DEG, radius: self.radius_km * 1000.0 }
    }
    /// Registry 15.7: a position given as a zone (the fallback of a delaying action or of a
    /// screen): the centre of a circle, or a point inside a polygon (`shapes::interior_point`:
    /// its middle, or the inside point nearest to it when the polygon is concave). Radians.
    fn point(&self) -> (f64, f64) {
        match self.poly() {
            Some(p) => storm_core::engine::shapes::interior_point(&p),
            None => (self.lat * storm_core::math::DEG, self.lon * storm_core::math::DEG),
        }
    }
    /// The polygon in radians, when there is one (three points or more).
    fn poly(&self) -> Option<Vec<(f64, f64)>> {
        (self.polygon.len() >= 3).then(|| self.polygon.iter().map(|p| (p[0] * storm_core::math::DEG, p[1] * storm_core::math::DEG)).collect())
    }
}

/// An objective (decision 4 of lot P8): kind "tenir", "prendre", "interdire" (with `domains`:
/// "air", "surface", "sous-marin", "terre"; every domain when absent, point 27.38), "detruire"
/// (with `platforms`, keys or names; any if absent), "neutraliser" (lot P26, like "detruire": the
/// targets destroyed or out of action), "proteger" (with `units`) or "durer" (with `until_min`,
/// minutes from the start). `value` 0 or more (1 by default), `phase` from 1.
#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectiveFileSpec {
    pub side: String,
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub zone: Option<ZoneFileSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub platforms: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub units: Vec<String>,
    #[serde(default)]
    pub until_min: Option<f64>,
    /// "interdire" only: how many enemy units may stand in the zone (0 by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed: Option<u32>,
    #[serde(default = "unit_value")]
    pub value: f64,
    #[serde(default = "one")]
    pub phase: u32,
}
fn unit_value() -> f64 { 1.0 }

/// A mission set by the scenario: kind "patrouille-aerienne", "balayage", "frappe" (with
/// `domains`), "escorte" (with `lead`, the name of another mission), "suppression",
/// "patrouille-navale", "anti-sous-marine", "attaque", "defense", "freinage" (with `fallback`),
/// "reconnaissance", "couverture" (with `line` and `fallback`), "soutien" (with `supported`); `alt` in metres for aircraft (point 27.29: `alt_m` accepted, as everywhere
/// else; the editor writes `alt`); `delay_min` before the units get it.
#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct MissionFileSpec {
    pub side: String,
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub zone: Option<ZoneFileSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub units: Vec<String>,
    #[serde(default, alias = "alt_m")]
    pub alt: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub domains: Vec<String>,
    #[serde(default)]
    pub lead: Option<String>,
    #[serde(default)]
    pub fallback: Option<ZoneFileSpec>,
    /// Resupply (lot P10.98): base of departure and of arrival (names), manifest per rotation,
    /// rotations until cancelled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub load: Vec<StockSpec>,
    /// Registry 55.6 (TA-10): fuel carried per rotation (kg), taken from the fuel stock of the base
    /// of departure (`fuel_kg` of its `[[base]]`) and delivered to that of the base of arrival, as
    /// the line « Carburant (kg) » of the player's form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fuel_kg: Option<f64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub repeat: bool,
    /// Minutes before the units are given the mission (lot P10.104): an aircraft waits at its
    /// base until then.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub delay_min: f64,
    /// Point 7.4, chain: the mission waits for another of its side (its name) to reach
    /// `after_on` ("done" by default, "failed", "ended"; French "reussie", "echouee",
    /// "terminee"), then `after_delay_min` more minutes; its own units are held meanwhile
    /// (aircraft on the ground at their base). With `take_units`, the units the other mission
    /// had at its end join it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_on: Option<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub after_delay_min: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub take_units: bool,
    /// Linked cancellation: cancelled when that mission (its name) fails or is cancelled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancel_with: Option<String>,
    /// Coordination group (a name, per side): strikes and SEAD of one group share a time on target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coord: Option<String>,
    /// Lot V0d (F-41): objective of the mission's side it works towards (its name), and what it
    /// does once that objective is decided: "continue" (default) or "stop" (French "continuer",
    /// "arreter"): done when the objective is achieved, cancelled when it failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub objective: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_objective: Option<String>,
    /// Series 1 (point 7.16): aircraft per flight (0: no flights) and aircraft available before
    /// any takes off (0: no threshold).
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub flight_size: u8,
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub min_launch: u8,
    /// Series 1 (point 7.14): chosen time on target, in minutes from the start (strike and SEAD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standoff: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_distance_km: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_policy: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub munition_transit_min: Option<f64>,
    /// Point 7.4 (IA2.4): air logistics of the mission, over its side's: choice of the loadout at
    /// rearming (`auto_loadout`), continuous patrol (`continuous`), refuelling from tankers
    /// (`refuel`); `loadout` imposes a published configuration (its key or part of its name) on
    /// the aircraft of the mission whose platform has one. Point 27.25: `relief`/`continuous_cap`
    /// and `aar`/`air_refuel` (names of the side's line and of the doctrines) are accepted too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_loadout: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "relief", alias = "continuous_cap")]
    pub continuous: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "aar", alias = "air_refuel")]
    pub refuel: Option<bool>,
    /// Point 26.20: relief of the continuous patrol by an aircraft of the base with no mission
    /// (`relief_pool` of `[[air_logistics]]`, for this mission only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relief_pool: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loadout: Option<String>,
    /// Registry 37.2 (decision of P of 14/12/2026): aircraft the designer wants on station at a
    /// time for a standing mission (patrol, early warning, tanker; `en_station` accepted), kept
    /// by the editors and shown by STORM's missions panel; the engine keeps its own rule
    /// (`airlog::station_size`: half of the aircraft with relief, all of them without).
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "en_station")]
    pub on_station: Option<u8>,
    /// Point 7.12: waypoints of the flight plan of an air mission (patrol, sweep, strike,
    /// suppression, reconnaissance, early warning, tanker), in the order flown; the departure, the
    /// target (centre of the zone) and the return are the engine's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waypoints: Vec<WaypointFileSpec>,
    /// Lot M31d (point 26.10): an escort's aircraft jam for their package inside the known air
    /// defences (`brouillage` accepted).
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "brouillage")]
    pub escort_jam: Option<bool>,
    /// Requirement F-30, mine laying ("minage"): mines of the field (`count`, `mines` accepted) and
    /// distance between two mines laid (`spacing_m`, 150 m by default).
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "mines")]
    pub count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spacing_m: Option<f64>,
    /// Requirement F-30, mine clearance ("deminage"): sweeping (`dragage` accepted) rather than
    /// hunting; a channel to search instead of a zone (polyline of [lat, lon] points, width in m).
    #[serde(default, skip_serializing_if = "std::ops::Not::not", alias = "dragage")]
    pub sweep: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty", alias = "chenal")]
    pub channel: Vec<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_width_m: Option<f64>,
    /// Requirement F-30, convoy ("convoi"): gathering point (`start`, `depart` accepted) and
    /// destination (`destination`, `arrivee` accepted), points of the itinerary between them
    /// ([lat, lon] in degrees), common speed (`speed_kt`, also the racetrack speed of an electronic
    /// support; kt, 10 by default), share of the convoy's ships whose
    /// loss fails it (%, 50 by default) and escorts (names; also units of the mission).
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "depart")]
    pub start: Option<ZoneFileSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "arrivee")]
    pub destination: Option<ZoneFileSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty", alias = "itineraire")]
    pub route: Vec<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_kt: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "pertes_pct")]
    pub loss_pct: Option<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty", alias = "escorteurs")]
    pub escorts: Vec<String>,
    /// Lot V0d, electronic support ("soutien-electronique"): racetrack along an axis of two
    /// [lat, lon] points (degrees) instead of a zone, speed on the racetrack (`speed_kt` above,
    /// shared with the convoy; kt, patrol speed by default), time the jammers go on (`start_min`, minutes from the start; without it, when
    /// a linked mission is under way, or on station when there is none) and end of the mission
    /// (`end_min`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub axis: Vec<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_min: Option<f64>,
    /// Requirement F-31, screen ("couverture"): the line held, two points [lat, lon] in degrees
    /// (`ligne` accepted), the depth watched on either side of it (m, 2000 by default;
    /// `profondeur_m`), the ratio of enemy land contacts per unit of the screen that makes it fall
    /// back to `fallback` (3 by default; `rapport`).
    #[serde(default, skip_serializing_if = "Vec::is_empty", alias = "ligne")]
    pub line: Vec<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "profondeur_m")]
    pub depth_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "rapport")]
    pub ratio: Option<f64>,
    /// Requirement F-31, fire support ("soutien"): the mission supported (its name, an earlier
    /// mission of the side; `mission_soutenue` accepted).
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "mission_soutenue")]
    pub supported: Option<String>,
}

/// Requirement F-30: a channel (polyline in radians, width in m) as a polygon zone: its left edge
/// forward, then its right edge back.
pub fn channel_polygon(points: &[(f64, f64)], width: f64) -> Vec<(f64, f64)> {
    use storm_core::engine::motion::{distance_bearing, move_by};
    let half = 0.5 * width;
    let n = points.len();
    let brg = |i: usize| { let (a, b) = if i + 1 < n { (points[i], points[i + 1]) } else { (points[i - 1], points[i]) }; distance_bearing(a.0, a.1, b.0, b.1).1 };
    let half_pi = 0.5 * storm_core::math::PI;
    let left: Vec<(f64, f64)> = (0..n).map(|i| move_by(points[i].0, points[i].1, brg(i) - half_pi, half)).collect();
    let right: Vec<(f64, f64)> = (0..n).rev().map(|i| move_by(points[i].0, points[i].1, brg(i) + half_pi, half)).collect();
    left.into_iter().chain(right).collect()
}

/// A waypoint of a flight plan (point 7.12): position (degrees), kind ("transit" by default,
/// "ip", "station", "egress"; French "pi", "hippodrome", "degagement"), altitude (m) and speed (kt)
/// of the leg that starts from it (by default the mission's altitude, transit speed, patrol
/// speed on a station point). Station points replace the generated racetrack.
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct WaypointFileSpec {
    pub lat: f64,
    pub lon: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt_m: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_kt: Option<f64>,
}

/// Lot V0d: an electronic support mission from its file entry: a zone or an axis of two points,
/// speed (kt), jammers on at `start_min`, end at `end_min` (minutes from the start).
fn ew_support_kind(m: &MissionFileSpec, what: &str, alt: f64) -> Result<storm_core::engine::missions::MissionKind, String> {
    use storm_core::math::DEG;
    let (zone, axis) = match (&m.zone, m.axis.as_slice()) {
        (Some(_), [_, ..]) => return Err(format!("{what}: a zone or an axis, not both")),
        (Some(z), []) => { z.check(what, false)?; (z.zone(), None) }
        (None, [a, b]) => {
            for p in [a, b] {
                if !(-90.0..=90.0).contains(&p[0]) || !(-180.0..=180.0).contains(&p[1]) { return Err(format!("{what}: axis point {p:?} outside the globe ([lat, lon] in degrees)")); }
            }
            let (a, b) = ((a[0] * DEG, a[1] * DEG), (b[0] * DEG, b[1] * DEG));
            if storm_core::engine::motion::distance(a.0, a.1, b.0, b.1) < storm_core::engine::missions::EW_AXIS_MIN {
                return Err(format!("{what}: the axis must be at least {} km long", storm_core::engine::missions::EW_AXIS_MIN / 1000.0));
            }
            (storm_core::engine::missions::axis_zone(a, b), Some([a, b]))
        }
        (None, []) => return Err(format!("{what}: zone or axis needed")),
        (None, _) => return Err(format!("{what}: axis takes two [lat, lon] points ({} given)", m.axis.len())),
    };
    let speed = match m.speed_kt {
        Some(v) if !v.is_finite() || v <= 0.0 => return Err(format!("{what}: speed_kt {v} (more than 0)")),
        Some(v) => v * 1852.0 / 3600.0,
        None => 0.0,
    };
    let min = |x: Option<f64>, k: &str| -> Result<Option<Tick>, String> {
        match x { Some(v) if !v.is_finite() || v < 0.0 => Err(format!("{what}: {k} {v} (0 or more)")), Some(v) => Ok(Some(tick_of_min(v))), None => Ok(None) }
    };
    let (start, stop) = (min(m.start_min, "start_min")?, min(m.end_min, "end_min")?);
    if let (Some(a), Some(b)) = (start, stop) && b <= a { return Err(format!("{what}: end_min must come after start_min")); }
    Ok(storm_core::engine::missions::MissionKind::EwSupport { zone, alt, speed, axis, start, stop })
}

/// Point 7.12: the flight plan of a mission from its scenario waypoints, over the generated one.
fn scenario_flight_plan(kind: &storm_core::engine::missions::MissionKind, list: &[WaypointFileSpec], what: &str) -> Result<storm_core::engine::flightplan::FlightPlan, String> {
    use storm_core::engine::flightplan::{self as fp, FlightWp, WpKind};
    if !fp::editable(kind) { return Err(format!("{what}: waypoints are for air missions (not escorts)")); }
    let mut p = fp::generate(kind, None, None).ok_or_else(|| format!("{what}: no flight plan for this mission"))?;
    let standing = fp::standing(kind);
    let goal_alt = p.dep_alt;
    let mut before = Vec::new();
    let mut stations = Vec::new();
    let mut after = Vec::new();
    for w in list {
        let k = match &w.kind { Some(x) => WpKind::parse(x).ok_or_else(|| format!("{what}: unknown waypoint kind {x:?} (transit, ip, station, egress)"))?, None => WpKind::Transit };
        if !(-90.0..=90.0).contains(&w.lat) || !(-180.0..=180.0).contains(&w.lon) { return Err(format!("{what}: waypoint outside the globe")); }
        if k == WpKind::Station && !standing { return Err(format!("{what}: station points are for patrols, sweeps, early warning and tankers")); }
        let speed = w.speed_kt.map(|v| v * KT).unwrap_or(if k == WpKind::Station { p.wps[0].speed } else { storm_core::engine::missions::AIR_TRANSIT });
        if w.speed_kt.is_some_and(|v| v <= 0.0) || w.alt_m.is_some_and(|a| a < 0.0) { return Err(format!("{what}: waypoint speed and altitude must be positive")); }
        let wp = FlightWp { lat: w.lat * DEG, lon: w.lon * DEG, alt: w.alt_m.or(goal_alt), speed, kind: k };
        match k {
            WpKind::Station => stations.push(wp),
            WpKind::Egress => after.push(wp),
            _ if !stations.is_empty() || !after.is_empty() => return Err(format!("{what}: transit points come before the station and egress points")),
            _ => before.push(wp),
        }
    }
    let goal: Vec<FlightWp> = if standing && !stations.is_empty() { stations } else { p.wps.drain(..).filter(|w| matches!(w.kind, WpKind::Target | WpKind::Station)).collect() };
    p.wps = before.into_iter().chain(goal).chain(after).collect();
    if p.wps.len() > fp::MAX_WPS { return Err(format!("{what}: at most {} waypoints", fp::MAX_WPS)); }
    Ok(p)
}

/// A coordination group of a side with a chosen time on target (series 1, point 7.14): the
/// missions naming it in `coord` share that time on target (minutes from the start).
#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct CoordGroupFileSpec {
    pub side: String,
    pub name: String,
    pub tot_min: f64,
}
fn is_zero_u8(x: &u8) -> bool { *x == 0 }

/// Condition of a chain link (point 7.4), English or French.
pub fn link_on(s: &str) -> Option<storm_core::engine::missions::LinkOn> {
    use storm_core::engine::missions::LinkOn;
    match s {
        "done" | "reussie" | "réussie" => Some(LinkOn::Done),
        "failed" | "echouee" | "échouée" => Some(LinkOn::Failed),
        "ended" | "terminee" | "terminée" => Some(LinkOn::Ended),
        _ => None,
    }
}
fn is_zero(x: &f64) -> bool { *x == 0.0 }

/// Point 27.27: every `side` of the file reads "blue" or "red" (preferred) and the French "bleu"
/// or "rouge".
fn side_of(s: &str, what: &str) -> Result<u8, String> {
    match s {
        "blue" | "bleu" => Ok(0), "red" | "rouge" => Ok(1),
        "neutral" | "neutre" => Err(format!("{what}: side {s:?}: the neutral side is only for units and formations (blue or red here)")),
        x => Err(format!("{what}: unknown side {x:?} (blue or red; bleu, rouge)")),
    }
}

/// Point 26.33: the side of a unit or a formation may also be neutral: "neutral" (preferred) or
/// the French "neutre" (a passive third side, never engaged on anyone's own, without AI).
fn unit_side_of(s: &str, what: &str) -> Result<u8, String> {
    match s {
        "neutral" | "neutre" => Ok(storm_core::engine::NEUTRAL_SIDE),
        "blue" | "bleu" | "red" | "rouge" => side_of(s, what),
        x => Err(format!("{what}: unknown side {x:?} (blue, red or neutral; bleu, rouge, neutre)")),
    }
}

/// Point 27.35: an error of the engine about an element, prefixed with that element once (the
/// engine's messages often name it already, as in "mission X: ...").
fn ctx(what: &str, msg: String) -> String {
    if msg.starts_with(what) { msg } else { format!("{what}: {msg}") }
}

/// Every domain (point 27.38: "interdire" without `domains`).
const ALL_DOMAINS: u8 = storm_core::engine::sense::AIR | storm_core::engine::sense::SURFACE | storm_core::engine::sense::SUBSURFACE | storm_core::engine::sense::LAND;

/// Kinds of mission the file accepts, French first (point 27.36, listed in the error message).
const MISSION_KINDS: [&str; 38] = ["patrouille-aerienne", "balayage", "frappe", "escorte", "suppression", "patrouille-navale", "anti-sous-marine", "attaque", "defense",
    "freinage", "reconnaissance", "guet-aerien", "ravitailleur", "ravitaillement", "minage", "deminage", "convoi", "soutien-electronique", "couverture", "soutien", "cap", "sweep", "strike", "escort", "sead", "asw", "attack", "defend", "delay", "recon", "aew", "tanker",
    "mine-laying", "mine-clearance", "convoy", "ew-support", "screen", "support"];

fn domain_bits(list: &[String], what: &str) -> Result<u8, String> {
    use storm_core::engine::sense::{AIR, LAND, SUBSURFACE, SURFACE};
    list.iter().try_fold(0u8, |acc, d| Ok(acc | match d.as_str() {
        "air" => AIR, "surface" => SURFACE, "sous-marin" | "subsurface" => SUBSURFACE, "terre" | "land" | "sol" => LAND,
        x => return Err(format!("{what}: unknown domain {x:?} (air, surface, subsurface, land; sous-marin, terre)")),
    }))
}

/// A side given to the AI (lot P8.1): doctrine ("otan", "russie"), profile ("agressif",
/// "prudent" by default, "methodique", "opportuniste") and difficulty ("recrue", "veteran" by
/// default, "expert").
#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct AiFileSpec {
    pub side: String,
    pub doctrine: String,
    #[serde(default)]
    pub profile: Option<String>,
    #[serde(default)]
    pub difficulty: Option<String>,
    /// Initial intelligence on the enemy (lot P8.3): estimated groups.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub intel: Vec<IntelFileSpec>,
    /// Point 7.7: delegation of components ("air", "mer", "terre"; all when empty) and allies
    /// commanded by the AI (nations of the side, e.g. "GB"; all when empty). The rest of the side
    /// stays with the player.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nations: Vec<String>,
}

/// An estimated enemy group: centre (degrees), domain ("air", "surface", "sous-marin", "terre"),
/// number of units, uncertainty (km).
#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct IntelFileSpec { pub lat: f64, pub lon: f64, pub domain: String, #[serde(default)] pub count: Option<u32>, #[serde(default)] pub error_km: Option<f64> }

/// Command post of a side (lot P7.6) and, once per scenario, the order delays: "none" (the
/// default), "simplified" (transmission delay of the path to the unit) or "realistic" (plus the
/// echelon's time to act).
#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct CommandFileSpec {
    pub side: String,
    #[serde(default)]
    pub post: Option<String>,
    #[serde(default)]
    pub delays: Option<String>,
    /// Tactical reflexes of the side's units (lot P8.4): on by default.
    #[serde(default)]
    pub reflexes: Option<bool>,
}

/// An air-defence battery (lot P6.8): its members and its command post, by unit name.
#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct BatteryFileSpec {
    pub name: String,
    #[serde(default)]
    pub cp: Option<String>,
    pub members: Vec<String>,
}

/// A real order-of-battle formation (lot P6.3): its vehicles are created from the
/// formation of the base, sub-formations included, and take orders together.
#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct FormationFileSpec {
    pub name: String,
    /// Base formation key ("dbs:formation:123") or its exact name (with `nation`).
    pub formation: String,
    pub nation: Option<String>,
    pub side: String,
    pub lat: f64,
    pub lon: f64,
    /// Direction the formation faces (degrees); its vehicles are laid out behind the head.
    #[serde(default)]
    pub heading: f64,
    pub goto: Option<[f64; 2]>,
    pub speed_kt: Option<f64>,
    #[serde(default)]
    pub delay_min: f64,
    pub roe: Option<String>,
    pub emcon: Option<String>,
    /// Vehicles to swap: [[base vehicle name, replacement name]] (e.g. another tank model).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replace: Vec<[String; 2]>,
    /// Lot P16.6: the base where a squadron starts parked (its aircraft take off on its first
    /// order), or the carrier named before it in the file; without either, the squadron starts in
    /// flight at `alt_m` (6,000 m by default) over `lat`/`lon`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt_m: Option<f64>,
}

#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Header { pub name: String, pub start: String, #[serde(default)] pub seed: u64, #[serde(default)] pub description: String,
    /// Registry 15.10: a scenario template of the editor (folder `modeles` of the scenarios): a
    /// starting point for new scenarios, not listed among the scenarios to play; its start time is
    /// only a suggestion, set again in the new scenario.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")] pub template: bool }

#[derive(Debug, Default, Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct CondSpec {
    pub wind_from: Option<f64>,
    pub wind_kt: Option<f64>,
    pub cloud_cover: Option<f64>,
    pub cloud_base_m: Option<f64>,
    pub cloud_top_m: Option<f64>,
    pub precip: Option<String>,
    pub precip_mm_h: Option<f64>,
    pub visibility_km: Option<f64>,
    pub temperature_c: Option<f64>,
}

#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct WeatherSpec {
    #[serde(flatten)]
    pub default: CondSpec,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zone: Vec<ZoneSpec>,
    /// Fronts (lot P15): a line moving with its band of weather.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub front: Vec<FrontSpec>,
}

#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneSpec {
    pub name: String,
    pub polygon: Vec<[f64; 2]>,
    pub drift_to: Option<f64>,
    pub drift_kt: Option<f64>,
    /// Soft edge (lot P15): width (km) over which the zone fades out across its outline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge_km: Option<f64>,
    /// Shower cells (lot P15): 0 uniform … 1 strongly cellular; size of the cells (km, 25 by default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub showers: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cell_km: Option<f64>,
    /// Point 27.46: optional (the theatre default all along when absent).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub step: Vec<StepSpec>,
}

/// A front (lot P15): line, kind, band of weather behind and ahead of it.
#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct FrontSpec {
    pub name: String,
    /// cold | warm | occluded | stationary
    pub kind: String,
    /// [lat, lon] points, at the start of the scenario.
    pub line: Vec<[f64; 2]>,
    pub drift_to: Option<f64>,
    pub drift_kt: Option<f64>,
    /// Width of the band behind and ahead of the line (km); by kind when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub behind_km: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ahead_km: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge_km: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub showers: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cell_km: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub step: Vec<StepSpec>,
}

#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct StepSpec {
    pub at_min: f64,
    #[serde(flatten)]
    pub cond: CondSpec,
}

#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct BaseSpec { pub name: String, pub lat: f64, pub lon: f64, #[serde(default)] pub elevation_m: f64,
    /// Munition stock of the base (lot P10.95): aircraft based there rearm from it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")] pub stock: Vec<StockSpec>,
    /// Registry 26.42: fuel stock of the base (kg); none: `DEFAULT_FUEL_LOADS` loads of its aircraft
    /// when the base has a munition stock, free refuelling otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")] pub fuel_kg: Option<f64> }

/// Rounds of one weapon in a base stock (lot P10.95).
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct StockSpec { pub weapon: String, pub count: u32 }

#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct RouteSpec { pub name: String, pub points: Vec<[f64; 2]> }

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct UnitFileSpec {
    pub name: String,
    pub platform: String,
    pub side: String,
    #[serde(default = "one")]
    pub count: u32,
    pub base: Option<String>,
    /// Route flown in a loop by an aircraft; lot ED3 bis: by any unit (ship, submarine, vehicle).
    pub patrol: Option<String>,
    /// Lot ED3 bis: route followed once, point after point, by any unit (a transit corridor);
    /// the unit stops at its last point.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<String>,
    pub alt_m: Option<f64>,
    pub depth_m: Option<f64>,
    pub speed_kt: Option<f64>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub goto: Option<[f64; 2]>,
    #[serde(default)]
    pub delay_min: f64,
    /// Emission state: "silence", "navigation", "radars" or "actif" (default by unit type).
    pub emcon: Option<String>,
    /// Aircraft loadout: a published configuration, by its key or part of its name (default: the
    /// base's stores); not with `stores` (point 27.41).
    pub loadout: Option<String>,
    /// Rules of engagement: "libres", "restreintes" (default) or "tenues" (lot P5.9).
    pub roe: Option<String>,
    /// Stores chosen for this unit (reconstructed base): weapon key and number, among the stores
    /// the base lists as compatible with the platform. Replaces the base's default numbers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stores: Option<Vec<StoreSpec>>,
    /// Aircraft (lot 123 ter): carrier it is embarked on (name of a unit given earlier in the file);
    /// it starts on the deck and is launched by the catapults. Registry 24.29: an unmanned
    /// underwater vehicle carried by a surface ship starts on board, put in the water by order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship: Option<String>,
    /// Carrier (lot 123 ter): munitions of its magazine, from which its aircraft rearm.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stock: Vec<StockSpec>,
    /// Registry 26.18: munitions a supply ship carries for the others, handed over by
    /// replenishment at sea to the ships with launchers of the same weapons.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supply: Vec<StockSpec>,
    /// Lot P20: name of a unit given in the file that carries this one at the start (a section in
    /// its vehicle, vehicles in a landing ship); same side, room aboard; its position is that of
    /// its carrier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embarked_in: Option<String>,
    /// Lot P20: the carrier sets the units it carries down at this point of its way ([lat, lon]):
    /// it halts there, waits its delay, then goes on (a vehicle, a ship, a helicopter).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disembark_at: Option<[f64; 2]>,
    /// Lot P20: an aircraft drops the units it carries when it passes over this point ([lat, lon]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub airdrop_at: Option<[f64; 2]>,
    /// Direction the unit faces at the start (degrees; lot B5): a member of a formation faces the
    /// formation's heading; else toward its first destination, else north.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<f64>,
    /// Nation of the unit (ISO code, lot P16.8), among the platform's nations: it chooses the
    /// stores used by some nations only (a British Typhoon carries ASRAAM). By default the nation
    /// of its formation, else the platform's nation most present on its side.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nation: Option<String>,
    /// Lot P19 (tutorial T01): an aircraft of a base on ground alert (`alerte` accepted): it waits
    /// on the ground at its base for an order of the player (Go to, take off, mission), as the
    /// squadrons parked on a base (lot P16.6); not with `lat`/`lon`, `patrol`, `route` or `goto`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not", alias = "alerte")]
    pub alert: bool,
}
fn one() -> u32 { 1 }

/// One store of a unit's loadout (lot P10.3).
#[derive(Debug, Clone, PartialEq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct StoreSpec { pub weapon: String, pub count: u32 }

/// A loaded scenario: the engine and the display names of its units (by id).
pub struct Loaded {
    pub engine: Engine,
    pub name: String,
    pub description: String,
    pub names: BTreeMap<u32, String>,
    /// Point 25.6: what the load corrected rather than refused, as engine messages
    /// (`@key|arg…`, put into words by the interface).
    pub warnings: Vec<String>,
    /// Point 26.16: nation of each unit line of the file (its name), given or chosen at load
    /// (lot P16.8), for the editor; lines of platforms without nations are left out.
    pub nations: BTreeMap<String, String>,
    /// Point 7.7: nation of each unit (by id), given or chosen at load, for the allies commanded
    /// by the AI.
    pub unit_nations: BTreeMap<u32, String>,
    /// Models added to the engine by key (`wpn:<weapon key>`, sensors…), for what the
    /// application adds after loading (lot P18.2b: the loadout templates).
    pub models: BTreeMap<String, Option<u32>>,
}

/// Parses "YYYY-MM-DDTHH:MM:SSZ" (UTC).
pub fn parse_utc(s: &str) -> Result<f64, String> {
    let bad = || format!("bad UTC time {s:?} (expected YYYY-MM-DDTHH:MM:SSZ)");
    let s = s.trim().trim_end_matches('Z');
    let (d, t) = s.split_once('T').ok_or_else(bad)?;
    let d: Vec<&str> = d.split('-').collect();
    let t: Vec<&str> = t.split(':').collect();
    if d.len() != 3 || t.len() < 2 { return Err(bad()); }
    let n = |v: &str| v.parse::<u32>().map_err(|_| bad());
    let sec = t.get(2).map(|v| v.parse::<f64>().map_err(|_| bad())).transpose()?.unwrap_or(0.0);
    Ok(astro::unix_time(d[0].parse::<i32>().map_err(|_| bad())?, n(d[1])?, n(d[2])?, n(t[0])?, n(t[1])?, sec))
}

fn conditions(base: &Conditions, c: &CondSpec) -> Result<Conditions, String> {
    let precip = match c.precip.as_deref() {
        None => base.precip,
        Some("none") => Precip::None,
        Some("rain") => Precip::Rain,
        Some("snow") => Precip::Snow,
        Some(o) => return Err(format!("precip {o:?}: none, rain or snow")),
    };
    Ok(Conditions {
        wind_from: c.wind_from.map(|v| v * DEG).unwrap_or(base.wind_from),
        wind_speed: c.wind_kt.map(|v| v * KT).unwrap_or(base.wind_speed),
        cloud_cover: c.cloud_cover.unwrap_or(base.cloud_cover).clamp(0.0, 1.0),
        cloud_base: c.cloud_base_m.unwrap_or(base.cloud_base),
        cloud_top: c.cloud_top_m.unwrap_or(base.cloud_top),
        precip,
        precip_rate: c.precip_mm_h.unwrap_or(base.precip_rate),
        visibility: c.visibility_km.map(|v| v * 1000.0).unwrap_or(base.visibility),
        temperature: c.temperature_c.unwrap_or(base.temperature),
    })
}

fn tick_of_min(m: f64) -> Tick { Tick((m.max(0.0) * 60.0 / TICK_S).round() as u64) }

/// Weather from the file: theatre default, then zones whose steps inherit from the default and
/// from their previous step.
pub fn weather(w: &WeatherSpec) -> Result<Weather, String> {
    let default = conditions(&Conditions::default(), &w.default)?;
    let timeline = |steps_in: &[StepSpec]| -> Result<Timeline, String> {
        let mut prev = default;
        let mut steps = Vec::new();
        for s in steps_in {
            prev = conditions(&prev, &s.cond)?;
            steps.push((tick_of_min(s.at_min), prev));
        }
        // Point 27.46: no step, the theatre default (an empty timeline would read the engine's).
        if steps.is_empty() { steps.push((Tick(0), default)); }
        steps.sort_by_key(|(t, _)| *t);
        Ok(Timeline(steps))
    };
    // Point 27.46: a direction without a speed (or the reverse) was ignored.
    let drift = |to: Option<f64>, kt: Option<f64>, what: &str| match (to, kt) {
        (Some(d), Some(v)) => Ok(Some((d * DEG, v * KT))),
        (None, None) => Ok(None),
        _ => Err(format!("{what}: drift_to and drift_kt go together")),
    };
    let km = |v: Option<f64>| v.unwrap_or(0.0).max(0.0) * 1000.0;
    let mut zones = Vec::new();
    for z in &w.zone {
        if z.polygon.len() < 3 { return Err(format!("weather zone {}: at least 3 points", z.name)); }
        zones.push(Zone {
            name: z.name.clone(),
            polygon: z.polygon.iter().map(|p| (p[0] * DEG, p[1] * DEG)).collect(),
            timeline: timeline(&z.step)?,
            drift: drift(z.drift_to, z.drift_kt, &format!("weather zone {}", z.name))?,
            shape: Shape { edge: km(z.edge_km), showers: z.showers.unwrap_or(0.0).clamp(0.0, 1.0), cell: km(z.cell_km), front: None },
        });
    }
    for f in &w.front {
        if f.line.len() < 2 { return Err(format!("weather front {}: at least 2 points", f.name)); }
        // Band by kind (km behind, ahead): rain behind a cold front, ahead of a warm one.
        let (kind, behind, ahead) = match f.kind.as_str() {
            "cold" => (FrontKind::Cold, 150.0, 30.0),
            "warm" => (FrontKind::Warm, 50.0, 250.0),
            "occluded" => (FrontKind::Occluded, 150.0, 150.0),
            "stationary" => (FrontKind::Stationary, 100.0, 100.0),
            o => return Err(format!("weather front {}: kind {o:?} (cold, warm, occluded or stationary)", f.name)),
        };
        zones.push(Zone {
            name: f.name.clone(),
            polygon: Vec::new(),
            timeline: timeline(&f.step)?,
            drift: drift(f.drift_to, f.drift_kt, &format!("weather front {}", f.name))?,
            shape: Shape {
                edge: f.edge_km.map(|v| v.max(0.0) * 1000.0).unwrap_or(40_000.0),
                showers: f.showers.unwrap_or(0.6).clamp(0.0, 1.0),
                cell: km(f.cell_km),
                front: Some(Front { kind, line: f.line.iter().map(|p| (p[0] * DEG, p[1] * DEG)).collect(),
                                    behind: f.behind_km.unwrap_or(behind).max(0.0) * 1000.0, ahead: f.ahead_km.unwrap_or(ahead).max(0.0) * 1000.0 }),
            },
        });
    }
    Ok(Weather { default: Timeline(vec![(Tick(0), default)]), zones })
}

/// Load a scenario text against the compiled base.
/// The scenario file as data (lot P9.10, editor): read, then written back as TOML (comments of
/// the original are not kept).
pub fn parse(text: &str) -> Result<ScenarioFile, String> { toml::from_str(text).map_err(|e| format!("scenario: {e}")) }

pub fn to_toml(f: &ScenarioFile) -> Result<String, String> { toml::to_string(f).map_err(|e| format!("scenario: {e}")) }

/// What the scenario chooser and the briefing show (lot P9.8), read without building the world.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Summary {
    pub name: String,
    pub description: String,
    /// Start of the simulated clock (Unix seconds, UTC).
    pub start: f64,
    /// Units (a `count` counts each) and formations for blue, red.
    pub units: [u32; 2],
    pub formations: [u32; 2],
    /// Sides commanded by the AI: (side, doctrine, profile, difficulty).
    pub ai: Vec<(u8, String, String, String)>,
    /// Objectives: (side, name, kind, value, phase).
    pub objectives: Vec<(u8, String, String, f64, u32)>,
    /// Weather: wind from (deg), wind (kt), cloud cover (0–1), visibility (km), temperature (°C).
    pub weather: Option<[Option<f64>; 5]>,
    /// End time (Unix seconds) if the scenario sets one (lot 131).
    pub end_at: Option<f64>,
    /// Other end conditions, as keys for the dictionary with their value (lot 131).
    pub end_rules: Vec<(String, String)>,
    /// Seed of the random draws given by the scenario (lot V0d, F-172).
    pub seed: u64,
    /// Registry 37.2: briefings of the two sides, French and English.
    pub briefing: Briefings,
}

/// Reads the scenario's header, forces and objectives (lot P9.8).
pub fn summary(text: &str) -> Result<Summary, String> {
    let f: ScenarioFile = toml::from_str(text).map_err(|e| format!("scenario: {e}"))?;
    let side = |s: &str| side_of(s, "side").unwrap_or(0) as usize;
    // Point 26.33: the neutrals count on neither side.
    let belligerent = |s: &str| unit_side_of(s, "side").map_or(Some(0), |x| (x < 2).then_some(usize::from(x)));
    let mut units = [0u32; 2];
    for u in &f.unit { if let Some(i) = belligerent(&u.side) { units[i] += u.count.max(1); } }
    let mut formations = [0u32; 2];
    for fm in &f.formation { if let Some(i) = belligerent(&fm.side) { formations[i] += 1; } }
    Ok(Summary {
        name: f.scenario.name.clone(),
        description: f.scenario.description.clone(),
        seed: f.scenario.seed,
        briefing: f.briefing.clone(),
        start: parse_utc(&f.scenario.start)?,
        units,
        formations,
        ai: f.ai.iter().map(|a| (side(&a.side) as u8, a.doctrine.clone(), a.profile.clone().unwrap_or_default(), a.difficulty.clone().unwrap_or_default())).collect(),
        objectives: f.objective.iter().map(|o| (side(&o.side) as u8, o.name.clone(), o.kind.clone(), o.value, o.phase)).collect(),
        weather: f.weather.as_ref().map(|w| { let c = &w.default; [c.wind_from, c.wind_kt, c.cloud_cover, c.visibility_km, c.temperature_c] }),
        end_at: match &f.end {
            Some(EndFileSpec { at: Some(a), .. }) => Some(parse_utc(a)?),
            Some(EndFileSpec { hours: Some(h), .. }) => Some(parse_utc(&f.scenario.start)? + h * 3600.0),
            _ => None,
        },
        end_rules: f.end.as_ref().map(|e| {
            let mut r = Vec::new();
            if let Some(o) = &e.objectives { r.push(("end.rule.objectives".to_string(), o.clone())); }
            if let Some(m) = e.score_margin { r.push(("end.rule.margin".to_string(), format!("{m}"))); }
            if let Some(p) = e.attrition_pct { r.push(("end.rule.attrition".to_string(), format!("{p}"))); }
            if let Some(q) = e.quiet_hours { r.push(("end.rule.quiet".to_string(), format!("{q}"))); }
            r
        }).unwrap_or_default(),
    })
}

pub fn load(text: &str, base: &Base) -> Result<Loaded, String> { load_with(text, base, LoadOptions::default()) }

/// Loads a scenario with the application's options (space on or off, lot P11.2).
pub fn load_with(text: &str, base: &Base, opts: LoadOptions) -> Result<Loaded, String> {
    load_seeded(text, base, opts, None)
}

/// Loads a scenario with another seed for its random draws than the one it gives (lot V0d,
/// F-172: replaying a simulation with the seed it showed, or trying another); `None` keeps the
/// scenario's seed, exactly as `load_with`.
pub fn load_seeded(text: &str, base: &Base, opts: LoadOptions, seed: Option<u64>) -> Result<Loaded, String> {
    load_inner(text, base, opts, seed, None)
}

/// Loads a scenario with the given orbit file instead of the one of `crate::orbits` (lot
/// diffusion 2): `None` flies every satellite on its reference orbit.
pub fn load_with_orbits(text: &str, base: &Base, opts: LoadOptions, seed: Option<u64>, orbits: Option<&storm_data::orbits::OrbitFile>) -> Result<Loaded, String> {
    load_inner(text, base, opts, seed, Some(orbits))
}

/// `given`: `None` reads the orbit file of `crate::orbits` (only when space is on), `Some(o)` uses `o`.
fn load_inner(text: &str, base: &Base, opts: LoadOptions, seed: Option<u64>, given: Option<Option<&storm_data::orbits::OrbitFile>>) -> Result<Loaded, String> {
    let mut f: ScenarioFile = toml::from_str(text).map_err(|e| format!("scenario: {e}"))?;
    if let Some(s) = seed { f.scenario.seed = s; }
    let mut e = Engine::new(f.scenario.seed);
    for (platform, data) in base.platforms.iter().enumerate() {
        if data.class == "decoy-drone" { e.set_decoy_platform(platform as u32); }
    }
    let mut sensor_cache = BTreeMap::new();
    // Point 7.4 (IA2.4): platforms whose published configurations are given to the engine.
    let mut catalogs: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
    // Starlink option (lot P11.6.d, decisions of P, 28/11/2026): with space on, only the blue
    // side's Starlink terminals work (covered everywhere: 53°, 70° and polar shells); without
    // the option every Starlink terminal keeps its link, as before. Read by models::fit_comms.
    let space_on = opts.space && f.space.as_ref().and_then(|s| s.enabled) != Some(false) && !base.satellites.is_empty();
    if space_on && f.space.as_ref().and_then(|s| s.starlink) == Some(true) { sensor_cache.insert(crate::models::STARLINK_OPTION.to_string(), Some(0)); }
    e.set_start(parse_utc(&f.scenario.start)?);
    if let Some(end) = &f.end { e.set_end(end_spec(end, e.start())?); }
    if let Some(w) = &f.weather { e.set_weather(weather(w)?); }
    let bases: BTreeMap<&str, &BaseSpec> = f.base.iter().map(|b| (b.name.as_str(), b)).collect();
    let mut routes = BTreeMap::new();
    for r in &f.route {
        if r.points.is_empty() { return Err(format!("route {}: no point", r.name)); }
        routes.insert(r.name.as_str(), e.add_route(r.points.iter().map(|p| (p[0] * DEG, p[1] * DEG)).collect()));
    }
    let (mut air, mut sea, mut ground) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    let mut names: BTreeMap<u32, String> = BTreeMap::new();
    let mut next_id = 1u32;
    // Formations become single units laid out behind their head; their ranges of specs are kept.
    let mut specs: Vec<UnitFileSpec> = f.unit.clone();
    let mut groups: Vec<(usize, usize, &FormationFileSpec)> = Vec::new();
    // Specs of squadrons parked on a base (lot P16.6): they wait on the ground for an order.
    let mut hold: Vec<usize> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    // Point 27.41: unit lines and formations are named once (missions, batteries and events find
    // them by name; the last one won).
    {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for u in &f.unit { if !seen.insert(u.name.as_str()) { return Err(format!("unit {}: name given to another unit line", u.name)); } }
        for fs in &f.formation { if !seen.insert(fs.name.as_str()) { return Err(format!("formation {}: name given to another unit line or formation", fs.name)); } }
    }
    for fs in &f.formation {
        // Point 26.33: a formation takes the same sides as a unit (neutral included), its error
        // naming the formation rather than its first vehicle.
        unit_side_of(&fs.side, &format!("formation {}", fs.name))?;
        let vehicles = formation_vehicles(base, fs)?;
        if vehicles.is_empty() { return Err(format!("formation {}: no vehicle of the base in it", fs.name)); }
        let first = specs.len();
        // A site of fixed installations (lot P10.91) is spread wider: 300 m apart both ways; a
        // naval group (lot P16.6) 1 km abreast and 2 km between rows; a squadron in flight 500 m and 1 km.
        let site = vehicles.iter().any(|(k, _)| k.starts_with("dbs:facility:"));
        let dom = |k: &str| base.platform(k).map(|p| p.domain);
        let air = vehicles.iter().any(|(k, _)| dom(k) == Some(Domain::Air));
        let sea = vehicles.iter().any(|(k, _)| matches!(dom(k), Some(Domain::Surface | Domain::Subsurface)));
        if air && vehicles.iter().any(|(k, _)| dom(k) != Some(Domain::Air)) { return Err(format!("formation {}: aircraft and other vehicles mixed", fs.name)); }
        if !air && (fs.base.is_some() || fs.ship.is_some() || fs.alt_m.is_some()) { return Err(format!("formation {}: base, ship and alt_m are for a squadron", fs.name)); }
        if fs.base.is_some() && fs.ship.is_some() { return Err(format!("formation {}: give a base or a ship, not both", fs.name)); }
        let parked = fs.base.is_some() || fs.ship.is_some();
        let (abreast, rows) = if site { (300.0, 300.0) } else if sea { (1000.0, 2000.0) } else if air { (500.0, 1000.0) } else { (100.0, 200.0) };
        for (k, (key, pname)) in vehicles.iter().enumerate() {
            // Rows of four, 100 m apart abreast, 200 m between rows, behind the head.
            let (row, col) = ((k / 4) as f64, (k % 4) as f64 - 1.5);
            let h = fs.heading * DEG;
            let (dn, de) = (-row * rows * storm_core::math::cos(h) + col * abreast * storm_core::math::cos(h + 0.5 * storm_core::math::PI),
                            -row * rows * storm_core::math::sin(h) + col * abreast * storm_core::math::sin(h + 0.5 * storm_core::math::PI));
            let (lat, lon) = if parked { (None, None) } else { (Some(fs.lat + dn / 111_320.0), Some(fs.lon + de / (111_320.0 * storm_core::math::cos(fs.lat * DEG)))) };
            specs.push(UnitFileSpec { name: format!("{} {:02} {}", fs.name, k + 1, pname), platform: key.clone(), side: fs.side.clone(), count: 1,
                base: fs.base.clone(), patrol: None, route: None, alt_m: if air { fs.alt_m.or(if parked { None } else { Some(6000.0) }) } else { None },
                depth_m: None, speed_kt: fs.speed_kt, lat, lon,
                goto: None, delay_min: 0.0, emcon: fs.emcon.clone(), loadout: None, roe: fs.roe.clone(), stores: None, ship: fs.ship.clone(), stock: Vec::new(), supply: Vec::new(), embarked_in: None, disembark_at: None, airdrop_at: None,
                heading: Some(fs.heading), nation: vehicle_nation(base, fs, key, &mut warnings), alert: false });
        }
        if fs.base.is_some() { hold.extend(first..specs.len()); }
        groups.push((first, specs.len(), fs));
    }
    let mut spec_ids: Vec<Vec<UnitId>> = vec![Vec::new(); specs.len()];
    let side_weights = nation_weights(base, &specs);
    let mut nations: BTreeMap<String, String> = BTreeMap::new();
    let mut unit_nations: BTreeMap<u32, String> = BTreeMap::new();
    for (si, u) in specs.iter().enumerate() {
        let idx = base.platforms.iter().position(|p| p.key == u.platform)
            .or_else(|| base.platforms.iter().position(|p| p.name == u.platform))
            .ok_or_else(|| format!("unit {}: no platform {:?} in the base", u.name, u.platform))?;
        let p = &base.platforms[idx];
        let side = unit_side_of(&u.side, &format!("unit {}", u.name))?;
        // Points 27.41 and 27.42: keys that silently cancelled one another.
        if u.loadout.is_some() && u.stores.is_some() { return Err(format!("unit {}: give loadout or stores, not both", u.name)); }
        if u.patrol.is_some() && u.goto.is_some() { return Err(format!("unit {}: give patrol or goto, not both", u.name)); }
        if u.delay_min > 0.0 && u.patrol.is_none() && u.route.is_none() && u.goto.is_none() {
            warnings.push(format!("@load.warn_unit_delay|{}|{}", u.name, u.delay_min));
        }
        let home = match &u.base {
            Some(b) => { let b = bases.get(b.as_str()).ok_or_else(|| format!("unit {}: no base {b:?}", u.name))?; Some(*b) }
            None => None,
        };
        // Lot 123 ter: an aircraft embarked on a carrier named earlier in the file starts on its deck.
        let ship = match &u.ship {
            Some(n) if p.domain == Domain::Air => {
                if home.is_some() { return Err(format!("unit {}: give a base or a ship, not both", u.name)); }
                let id = names.iter().find(|(_, l)| l.as_str() == n.as_str()).map(|(id, _)| UnitId(*id))
                    .ok_or_else(|| format!("unit {}: no ship named {n:?} before it in the file", u.name))?;
                if !e.decks().decks.contains_key(&id) { return Err(format!("unit {}: {n} has no flight deck", u.name)); }
                Some(id)
            }
            // Registry 24.29: an unmanned underwater vehicle carried by a ship named earlier in the
            // file starts on board (put in the water by `Command::LaunchUuv` or by its first order).
            Some(n) if p.domain == Domain::Subsurface => {
                if home.is_some() { return Err(format!("unit {}: give a base or a ship, not both", u.name)); }
                let id = names.iter().find(|(_, l)| l.as_str() == n.as_str()).map(|(id, _)| UnitId(*id))
                    .ok_or_else(|| format!("unit {}: no ship named {n:?} before it in the file", u.name))?;
                Some(id)
            }
            Some(_) => return Err(format!("unit {}: only an aircraft or an underwater vehicle can be embarked on a ship", u.name)),
            None => None,
        };
        let ship_at = ship.and_then(|id| e.unit(id)).map(|s| (s.lat / DEG, s.lon / DEG));
        let (lat0, lon0) = match (u.lat, u.lon, home, ship_at) {
            (_, _, _, Some(at)) => at,
            (Some(a), Some(o), _, _) => (a, o),
            (_, _, Some(b), _) => (b.lat, b.lon),
            _ => return Err(format!("unit {}: give lat/lon or a base", u.name)),
        };
        // An installation (lot P10.92) does not move: no speed, so that it stands on land.
        let installation = base.physics.get(&p.key).and_then(|x| x.structure.as_ref()).is_some_and(|s| s.value.function != storm_data::StructureFn::GroundSystem);
        // Lot P20.5: infantry walks (team or section on foot).
        // ("infantry-fighting-vehicle" is a vehicle: the classes are named in full).
        let foot = p.domain == Domain::Ground && matches!(p.class.as_str(), "infantry-team" | "infantry-section");
        let vmax = if installation { 0.0 } else if foot { storm_core::ground::FOOT_SPEED } else { p.max_speed.as_ref().map(|t| t.value).unwrap_or(10.0) };
        // Lot B5: the unit faces its formation's heading, else its first destination, else north
        // (all units faced north before: a tank company laid out facing south showed its rear).
        let hdg = match (u.heading, u.goto) {
            (Some(h), _) => storm_core::math::wrap_tau(h * DEG),
            (None, Some([la, lo])) => storm_core::engine::motion::distance_bearing(lat0 * DEG, lon0 * DEG, la * DEG, lo * DEG).1,
            _ => 0.0,
        };
        for k in 0..u.count {
            // Members of a group start 600 m apart, east-west.
            let lon = lon0 + f64::from(k) * 600.0 / (111_320.0 * storm_core::math::cos(lat0 * DEG));
            let id = UnitId(next_id);
            next_id += 1;
            spec_ids[si].push(id);
            let label = if u.count > 1 { format!("{} {}", u.name, k + 1) } else { u.name.clone() };
            let (motion, alt, spd, fuel, speed) = match p.domain {
                Domain::Air => {
                    let k = *air.entry(idx).or_insert_with(|| models::air_model_with(p, base.physics.get(&p.key)).map(|m| e.add_air_model(m)));
                    let k = k.ok_or_else(|| format!("unit {}: {} has no flight model", u.name, p.name))?;
                    let m = e.air_model(k).expect("just added").clone();
                    let alt = u.alt_m.unwrap_or(6000.0);
                    let speed = u.speed_kt.map(|v| v * KT).unwrap_or_else(|| m.v_cruise(alt));
                    // Starting at its base: on the runway, airborne at 300 m once the order is given.
                    let start_alt = if u.lat.is_some() { alt } else { home.map(|b| b.elevation_m).unwrap_or(0.0) + 300.0 };
                    (Motion::Air(k), start_alt, m.v_loiter(start_alt).max(speed.min(m.v_cruise(start_alt))), m.fuel_max, speed)
                }
                Domain::Surface | Domain::Subsurface => {
                    let k = *sea.entry(idx).or_insert_with(|| models::add_sea_model(&mut e, p));
                    let k = k.ok_or_else(|| format!("unit {}: {} has no sea model", u.name, p.name))?;
                    let m = e.sea_model(k).expect("just added");
                    let depth = if p.domain == Domain::Subsurface { -u.depth_m.unwrap_or(50.0).abs() } else { 0.0 };
                    (Motion::Sea(k), depth, 0.0, m.fuel_max, u.speed_kt.map(|v| v * KT).unwrap_or(vmax * 0.6))
                }
                Domain::Ground => {
                    // Lot P10.92: a ground unit of the reconstructed base with no engine model (installation,
                    // towed launcher, radar) stands on the ground like a vehicle (land domain, relief) and
                    // moves at its road speed (none for an installation), with no fuel modelled, as the
                    // imported groups do; it was a kinematic object taken for a ship.
                    let fixed = || base.physics.contains_key(&p.key).then(|| storm_core::ground::GroundModel { tracked: false, road_speed: vmax, rows: vec![], fuel_max: 0.0 });
                    let k = *ground.entry(idx).or_insert_with(|| (if foot { Some(storm_core::ground::GroundModel::on_foot()) } else { models::ground_model(p).or_else(fixed) }).map(|m| {
                        let k = e.add_ground_model(m);
                        if let Some(t) = &p.mass { e.set_ground_mass(k, t.value); }
                        k
                    }));
                    match k {
                        Some(k) => (Motion::Ground(k), 0.0, 0.0, e.ground_model(k).expect("just added").fuel_max, u.speed_kt.map(|v| v * KT).unwrap_or(vmax)),
                        None => (Motion::Kinematic, 0.0, 0.0, 0.0, u.speed_kt.map(|v| v * KT).unwrap_or(vmax)),
                    }
                }
                Domain::Facility => (Motion::Kinematic, 0.0, 0.0, 0.0, 0.0),
            };
            let home_spec = if p.domain == Domain::Air { home.map(|b| (b.lat * DEG, b.lon * DEG, b.elevation_m)) } else { None };
            e.spawn(UnitSpec { id, side, platform: idx as u32, lat: lat0 * DEG, lon: lon * DEG, alt, hdg, max_speed: vmax.max(speed),
                               motion, spd, fuel, home: home_spec })?;
            // Lot P20, micro-lot 3: what the unit can carry (base, lot P20.1), and what a ground unit
            // takes up aboard another one (persons of an infantry team or section, else one vehicle).
            {
                use storm_core::engine::transport::{load_of, Cap};
                let cap = base.physics.get(&p.key).and_then(|x| x.transport.as_ref())
                    .map(|t| Cap { persons: t.value.persons, mass_kg: t.value.mass_kg, vehicles: t.value.vehicles });
                let infantry = matches!(p.class.as_str(), "infantry-team" | "infantry-section");
                let load = (p.domain == Domain::Ground)
                    .then(|| load_of(infantry, p.class == "infantry-section", p.crew.as_ref().map(|c| c.value), p.mass.as_ref().map(|m| m.value)));
                e.set_lift(id, cap, load);
            }
            let emcon = match &u.emcon {
                Some(k) => Some(storm_core::engine::sense::Emcon::parse(k).ok_or_else(|| format!("unit {}: unknown emcon {k:?}", u.name))?),
                None => None,
            };
            // Lot 123 ter: a carrier gets its flight deck; an embarked aircraft goes onto it.
            if let Some(fd) = base.physics.get(&p.key).and_then(|x| x.flight_deck.as_ref()) {
                let spec = storm_core::engine::decks::DeckSpec { catapults: fd.value.catapults, launch_interval: fd.value.launch_interval, aircraft_max: fd.value.aircraft_max };
                e.add_deck(id, &label, spec)?;
            }
            if let Some(sid) = ship {
                if p.domain == Domain::Subsurface { e.embark_uuv(id, sid).map_err(|m| format!("unit {}: {m}", u.name))?; }
                else { e.embark(id, sid).map_err(|m| format!("unit {}: {m}", u.name))?; }
            }
            models::fit_sensors(&mut e, base, &mut sensor_cache, id, p, emcon)?;
            let nation = unit_nation(p, u, side, &side_weights).map_err(|m| format!("unit {}: {m}", u.name))?;
            if let Some(n) = &nation { nations.entry(u.name.clone()).or_insert_with(|| n.clone()); unit_nations.insert(id.0, n.clone()); }
            crate::arms::fit_weapons(&mut e, base, &mut sensor_cache, id, p, u.loadout.as_deref(), u.stores.as_deref(), nation.as_deref())?;
            if p.domain == Domain::Surface { models::place_sensors(&mut e, base, &sensor_cache, id, p)?; }
            // Registry 26.79: damage-control quality of the ship, her class's or her navy's.
            if matches!(p.domain, Domain::Surface | Domain::Subsurface) {
                let dc = base.damage_control(&p.key, nation.as_deref());
                if dc != 1.0 { e.set_damage_control(id, dc)?; }
            }
            // Point 7.4 (IA2.4): the published configurations of an aircraft, for its rearming;
            // those of other nations barred to it. A tanker gives fuel in the air.
            if p.domain == Domain::Air {
                let configs = base.physics.get(&p.key).map(|ph| ph.loadouts.clone()).unwrap_or_default();
                if !configs.is_empty() {
                    if !catalogs.contains(&idx) {
                        let defs = crate::arms::loadout_catalog(&mut e, base, &mut sensor_cache, p);
                        e.set_loadout_catalog(idx as u32, defs);
                        catalogs.insert(idx);
                    }
                    let barred: Vec<u16> = configs.iter().enumerate().filter(|(_, l)| !base.loadout_usable(&p.key, l, nation.as_deref())).map(|(i, _)| i as u16).collect();
                    e.bar_loadouts(id, barred);
                }
                if p.class == "tanker" { e.set_tanker(id, 0.0); }
            }
            // Lot M12: a replenishment ship carries fuel for the others.
            if let Some(cargo) = p.fuel.as_ref().map(|f| f.value.iter().filter(|t| t.kind == storm_data::FuelKind::Cargo).map(|t| t.capacity).sum::<f64>()).filter(|c| *c > 0.0) {
                e.set_cargo(id, cargo)?;
            }
            if let Some(r) = &u.roe {
                let level = storm_core::engine::weapons::RoeLevel::parse(r).ok_or_else(|| format!("unit {}: unknown roe {r:?}", u.name))?;
                e.schedule(Tick(0), Command::SetRoe { unit: id, level });
            }
            names.insert(id.0, label);
            let at = tick_of_min(u.delay_min);
            let mut orders = Vec::new();
            // An aircraft starting at its base with a delay waits on the ground, its mission set.
            // Lot P10.109: so does one sent to a point (`goto`); it circled over its base, burning
            // fuel for the whole delay (P: the MiG-31BM of reseaux-baltique, 1.4 t in 10 min).
            let parked = p.domain == Domain::Air && home.is_some() && (u.patrol.is_some() || u.goto.is_some() || u.route.is_some()) && u.delay_min > 0.0;
            if parked { e.schedule(Tick(0), Command::HoldOnGround { unit: id, until: at }); }
            else if u.alert {
                if p.domain != Domain::Air || home.is_none() || u.lat.is_some() || u.patrol.is_some() || u.route.is_some() || u.goto.is_some() {
                    return Err(format!("unit {}: alert is for an aircraft at its base, with no position, patrol, route or goto", u.name));
                }
                e.schedule(Tick(0), Command::HoldOnGround { unit: id, until: storm_core::engine::decks::AWAITING });
            }
            else if hold.contains(&si) { e.schedule(Tick(0), Command::HoldOnGround { unit: id, until: storm_core::engine::decks::AWAITING }); }
            // Lot 123 ter: an embarked aircraft waits on the deck for its order (its mission is set
            // at once and flown once it is launched); without one, until the player gives one.
            if ship.is_some() && p.domain == Domain::Subsurface {
                // Registry 24.29: a carried underwater vehicle given a route, a patrol or a point is
                // put in the water after its delay; its orders follow once it is afloat.
                if u.patrol.is_some() || u.goto.is_some() || u.route.is_some() { e.schedule(at, Command::LaunchUuv { unit: id }); }
            } else if ship.is_some() {
                let until = if u.patrol.is_some() || u.goto.is_some() || u.route.is_some() { at } else { storm_core::engine::decks::AWAITING };
                e.schedule(Tick(0), Command::HoldOnGround { unit: id, until });
            }
            // A patrol is set at once and starts at take-off; a transit is ordered one second after
            // the take-off, once the aircraft is in the air (a `Goto` would replace the wait on the ground).
            let transit_at = Tick(at.0 + 100);
            if let Some(r) = &u.patrol {
                let route = *routes.get(r.as_str()).ok_or_else(|| format!("unit {}: no route {r:?}", u.name))?;
                // Lot ED3 bis: a ship, a submarine or a vehicle patrols its route as an itinerary.
                if p.domain == Domain::Air { orders.push(Command::Patrol { unit: id, route, speed, alt: u.alt_m.unwrap_or(6000.0) }); }
                else { e.set_itinerary(id, route, true, speed, at); }
            }
            if let Some(r) = &u.route {
                if u.patrol.is_some() || u.goto.is_some() { return Err(format!("unit {}: route with patrol or goto", u.name)); }
                let route = *routes.get(r.as_str()).ok_or_else(|| format!("unit {}: no route {r:?}", u.name))?;
                // An aircraft parked at its base takes the route once in the air. Registry 55.6
                // (TA-10): it is ordered to take off when its delay ends (an itinerary waits while
                // its unit is on the ground, and an aircraft without a mission stays there: it never
                // left); a `Goto` would end the itinerary.
                e.set_itinerary(id, route, false, speed, if parked { transit_at } else { at });
                if parked && ship.is_none() && p.domain == Domain::Air { orders.push(Command::TakeOff { unit: id }); }
            }
            if let Some([la, lo]) = u.goto { orders.push(Command::Goto { unit: id, lat: la * DEG, lon: lo * DEG, speed }); }
            if p.domain == Domain::Subsurface { orders.push(Command::SetAltitude { unit: id, alt }); }
            // The ordered height also holds for a transit (lot P10.44: an aircraft sent from its base
            // to a point stayed at 300 m and burnt its fuel there).
            if p.domain == Domain::Air && u.patrol.is_none() { orders.push(Command::SetAltitude { unit: id, alt: u.alt_m.unwrap_or(6000.0) }); }
            for o in orders {
                if ship.is_some() { e.schedule(Tick(0), o); continue; }
                let when = match o { Command::Patrol { .. } if parked => Tick(0), _ if parked && u.patrol.is_none() => transit_at, _ if parked => Tick(0), _ => at };
                e.schedule(when, o);
            }
        }
    }
    for &(a, b, fs) in &groups {
        let ids: Vec<UnitId> = spec_ids[a..b].iter().flatten().copied().collect();
        let k = e.add_formation(&fs.name, ids);
        if let Some([la, lo]) = fs.goto {
            let speed = fs.speed_kt.map(|v| v * KT).unwrap_or(15.0);
            e.schedule(tick_of_min(fs.delay_min), Command::FormationGoto { formation: k, lat: la * DEG, lon: lo * DEG, speed });
        }
    }
    // Air-defence batteries (lot P6.8), members named as in the scenario.
    let by_name: BTreeMap<&str, u32> = names.iter().map(|(id, n)| (n.as_str(), *id)).collect();
    // Point 27.41: a unit of a group ("X 1", "X 2"…) or of a formation may not take the name of another.
    if by_name.len() < names.len() {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        if let Some(n) = names.values().find(|n| !seen.insert(n.as_str())) {
            return Err(format!("unit name {n:?} given twice (the units of a group of count N are named \"<name> 1\" to \"<name> N\", those of a formation \"<formation> 01 <vehicle>\"…)"));
        }
    }
    let find = |n: &str, b: &str| by_name.get(n).map(|&id| UnitId(id)).ok_or_else(|| format!("battery {b}: no unit named {n:?}"));
    for b in &f.battery {
        let members = b.members.iter().map(|n| find(n, &b.name)).collect::<Result<Vec<_>, _>>()?;
        let cp = b.cp.as_deref().map(|n| find(n, &b.name)).transpose()?;
        e.add_battery(storm_core::engine::weapons::Battery { name: b.name.clone(), cp, members })?;
    }
    // Air bases (lot P10.98): known by name for resupply, whether they hold a stock or not.
    for b in &f.base { e.add_air_base(&b.name, b.lat * DEG, b.lon * DEG); }
    // Transport aircraft carry up to their published payload.
    for id in names.keys() {
        let uid = UnitId(*id);
        let Some(u) = e.unit(uid) else { continue };
        let Some(p) = base.platforms.get(u.platform as usize) else { continue };
        if p.class != "transport" { continue; }
        if let Some(m) = base.physics.get(&p.key).and_then(|ph| ph.payload_max.as_ref()) { e.set_cargo_capacity(uid, m.value); }
    }
    // Munition stocks of the bases (lot P10.95).
    for b in f.base.iter().filter(|b| !b.stock.is_empty() || b.fuel_kg.is_some()) {
        let mut items = BTreeMap::new();
        if let Some(kg) = b.fuel_kg { items.insert(storm_core::engine::damage::FUEL_ITEM, kg.max(0.0).round().min(f64::from(u32::MAX - 1)) as u32); }
        for st in &b.stock {
            let w = crate::arms::weapon_index(&mut e, base, &mut sensor_cache, &st.weapon).ok_or_else(|| format!("base {}: unknown weapon {:?}", b.name, st.weapon))?;
            *items.entry(w).or_insert(0) += st.count;
        }
        e.set_base_stock(&b.name, b.lat * DEG, b.lon * DEG, items);
    }
    // Minefields laid before the start (lot M11).
    for (i, m) in f.minefield.iter().enumerate() {
        // Point 27.35: the minefield named by its rank and its mine in every message.
        let what = format!("minefield {} ({})", i + 1, m.weapon);
        let side = side_of(&m.side, &what)?;
        let w = crate::arms::weapon_index(&mut e, base, &mut sensor_cache, &m.weapon).ok_or_else(|| format!("{what}: unknown weapon {:?}", m.weapon))?;
        e.add_minefield(side, w, m.lat * DEG, m.lon * DEG, m.radius_km * 1000.0, m.count).map_err(|x| ctx(&what, x))?;
        if let Some(n) = m.ship_count && !(1..=10).contains(&n) { return Err(format!("{what}: ship_count {n} (1 to 10)")); }
        if let Some(d) = m.moored_depth_m && !(2.0..=50.0).contains(&d) { return Err(format!("{what}: moored_depth_m {d} (2 to 50)")); }
        if m.ship_count.is_some() || m.moored_depth_m.is_some() { e.set_minefield_options(m.ship_count.unwrap_or(0), m.moored_depth_m.unwrap_or(0.0)); }
        if m.own_risk { e.set_minefield_own_risk(true); }
    }
    // Channels through the minefields (point 25.3), before the fields are laid at the first second.
    for (i, c) in f.mine_channel.iter().enumerate() {
        let what = format!("mine_channel {} ({})", i + 1, c.side);
        let side = side_of(&c.side, &what)?;
        let mut known = 0u32;
        for k in &c.known_by { known |= 1 << side_of(k, &format!("{what}: known_by"))?; }
        e.add_mine_channel(side, c.points.iter().map(|p| (p[0] * DEG, p[1] * DEG)).collect(), c.width_m, known)
            .map_err(|x| ctx(&what, x.strip_prefix("channel: ").map(str::to_string).unwrap_or(x)))?;
    }
    // Magazines of the carriers (lot 123 ter).
    for u in f.unit.iter().filter(|u| !u.stock.is_empty()) {
        let id = by_name.get(u.name.as_str()).map(|&id| UnitId(id)).ok_or_else(|| format!("unit {}: a stock needs a single unit", u.name))?;
        let mut items = BTreeMap::new();
        for st in &u.stock {
            let w = crate::arms::weapon_index(&mut e, base, &mut sensor_cache, &st.weapon).ok_or_else(|| format!("unit {}: unknown weapon {:?}", u.name, st.weapon))?;
            *items.entry(w).or_insert(0) += st.count;
        }
        e.set_deck_stock(id, items).map_err(|m| format!("unit {}: {m}", u.name))?;
    }
    // Lot P20, micro-lot 6: units aboard their carrier at the start, in file order.
    for u in f.unit.iter().filter(|u| u.embarked_in.is_some()) {
        let c = u.embarked_in.as_deref().unwrap_or_default();
        let id = by_name.get(u.name.as_str()).map(|&id| UnitId(id)).ok_or_else(|| format!("unit {}: embarked_in needs a single unit", u.name))?;
        let k = by_name.get(c).map(|&id| UnitId(id)).ok_or_else(|| format!("unit {}: embarked_in: no unit named {c:?}", u.name))?;
        e.embark_at_start(id, k).map_err(|m| format!("unit {}: embarked_in {c}: {m}", u.name))?;
    }
    // Lot P20: set-down orders of the carriers, given at the start (they wait for the point).
    for u in f.unit.iter().filter(|u| u.disembark_at.is_some() || u.airdrop_at.is_some()) {
        let id = by_name.get(u.name.as_str()).map(|&id| UnitId(id)).ok_or_else(|| format!("unit {}: disembark_at and airdrop_at need a single unit", u.name))?;
        if u.disembark_at.is_some() && u.airdrop_at.is_some() { return Err(format!("unit {}: give disembark_at or airdrop_at, not both", u.name)); }
        let wing = match e.unit(id).map(|x| x.motion) {
            Some(storm_core::engine::Motion::Air(i)) => e.air_model(i).map(|m| m.wing),
            _ => None,
        };
        if u.airdrop_at.is_some() && wing.is_none() { return Err(format!("unit {}: airdrop_at is for an aircraft (disembark_at for a vehicle or a ship)", u.name)); }
        if u.disembark_at.is_some() && wing == Some(storm_core::flight::Wing::Fixed) {
            return Err(format!("unit {}: disembark_at is not for a fixed-wing aircraft (airdrop_at)", u.name));
        }
        if let Some([la, lo]) = u.disembark_at { e.schedule(Tick(0), Command::DisembarkAt { carrier: id, lat: la * DEG, lon: lo * DEG }); }
        if let Some([la, lo]) = u.airdrop_at { e.schedule(Tick(0), Command::Airdrop { carrier: id, lat: la * DEG, lon: lo * DEG }); }
    }
    // Registry 26.18: munitions of the supply ships, for replenishment at sea.
    for u in f.unit.iter().filter(|u| !u.supply.is_empty()) {
        let id = by_name.get(u.name.as_str()).map(|&id| UnitId(id)).ok_or_else(|| format!("unit {}: a supply needs a single unit", u.name))?;
        let mut items = BTreeMap::new();
        for st in &u.supply {
            let w = crate::arms::weapon_index(&mut e, base, &mut sensor_cache, &st.weapon).ok_or_else(|| format!("unit {}: unknown weapon {:?}", u.name, st.weapon))?;
            *items.entry(w).or_insert(0) += st.count;
        }
        e.set_supply(id, items).map_err(|m| format!("unit {}: {m}", u.name))?;
    }
    // Command posts and order delays (lot P7.6).
    // Point 27.41: one command post per side and one choice of order delays per scenario.
    let mut posts_seen: BTreeSet<u8> = BTreeSet::new();
    let mut delays_seen = false;
    for c in &f.command {
        let side = side_of(&c.side, "command")?;
        if c.post.is_some() && !posts_seen.insert(side) { return Err(format!("command: two command posts for side {}", c.side)); }
        if c.delays.is_some() {
            if delays_seen { return Err("command: delays given twice (once per scenario: none, simplified, realistic)".into()); }
            delays_seen = true;
        }
        if let Some(p) = &c.post {
            let id = by_name.get(p.as_str()).map(|&id| UnitId(id)).ok_or_else(|| format!("command: no unit named {p:?}"))?;
            // A command post without means of its own (lot P10.95: a command bunker) holds every means
            // fitted in its side, as the headquarters it stands for; it relays.
            if e.structure(id).is_some_and(|r| r.function == storm_core::engine::damage::Function::Command) && e.comms().fits.get(&id).is_none_or(|v| v.is_empty()) {
                let mut models: Vec<u32> = e.units().iter().filter(|u| u.side == side).filter_map(|u| e.comms().fits.get(&u.id))
                    .flat_map(|v| v.iter().map(|f| f.model)).collect();
                models.sort_unstable();
                models.dedup();
                let fits = models.into_iter().map(|model| storm_core::engine::comms::CommFit { model, relay: true }).collect();
                e.fit_comms(id, fits)?;
            }
            e.set_command_post(side, id);
        }
        if let Some(r) = c.reflexes { e.set_reflexes(side, r); }
        if let Some(d) = &c.delays {
            use storm_core::engine::comms::OrderDelays;
            e.set_order_delays(match d.as_str() { "none" => OrderDelays::None, "simplified" => OrderDelays::Simplified, "realistic" => OrderDelays::Realistic,
                                                  x => return Err(format!("command: unknown delays {x:?} (none, simplified, realistic)")) });
        }
    }
    // Objectives and missions (lot P8.2).
    {
        use storm_core::engine::missions::{MissionKind, Objective, ObjectiveKind};
        for (i, o) in f.objective.iter().enumerate() {
            let what = format!("objective {}", o.name);
            let side = side_of(&o.side, &what)?;
            // Point 27.38: a negative value (a penalty) and a phase 0 (never reached) are refused.
            if !o.value.is_finite() || o.value < 0.0 { return Err(format!("{what}: value {} (0 or more)", o.value)); }
            if o.phase == 0 { return Err(format!("{what}: phase 0 (phases count from 1)")); }
            let zone = || match o.zone.as_ref() { Some(z) => { z.check(&what, false)?; Ok(z.zone()) } None => Err(format!("{what}: zone needed")) };
            let platforms = || o.platforms.iter().map(|k| {
                base.platforms.iter().position(|p| p.key == *k || p.name == *k).map(|i| i as u32).ok_or_else(|| format!("{what}: no platform {k:?} in the base"))
            }).collect::<Result<Vec<_>, _>>();
            if o.allowed.is_some() && !matches!(o.kind.as_str(), "interdire" | "deny") { return Err(format!("{what}: allowed is for interdire only")); }
            let kind = match o.kind.as_str() {
                "tenir" | "hold" => ObjectiveKind::Hold { zone: zone()? },
                "prendre" | "take" => ObjectiveKind::Take { zone: zone()? },
                // Point 27.38: "interdire" without domains denies every domain (it was always achieved).
                "interdire" | "deny" => {
                    let (zone, domains) = (zone()?, if o.domains.is_empty() { ALL_DOMAINS } else { domain_bits(&o.domains, &what)? });
                    // TA-07 (P 24/12/2026): `allowed`, how many enemy units may stand in the zone.
                    match o.allowed { None | Some(0) => ObjectiveKind::Deny { zone, domains }, Some(allowed) => ObjectiveKind::DenyAtMost { zone, domains, allowed } }
                }
                "detruire" | "détruire" | "destroy" => ObjectiveKind::Destroy { zone: zone()?, platforms: platforms()? },
                // Lot P26: the targets destroyed or out of action.
                "neutraliser" | "neutralise" | "neutralize" => ObjectiveKind::Neutralize { zone: zone()?, platforms: platforms()? },
                "proteger" | "protéger" | "protect" => ObjectiveKind::Protect { units: o.units.iter().map(|n| by_name.get(n.as_str()).map(|&id| UnitId(id)).ok_or_else(|| format!("{what}: no unit named {n:?}"))).collect::<Result<Vec<_>, _>>()? },
                "durer" | "endure" => ObjectiveKind::Endure { until: storm_core::time::Tick((o.until_min.ok_or_else(|| format!("{what}: until_min needed"))? * 6000.0).round() as u64) },
                x => return Err(format!("{what}: unknown kind {x:?} (tenir, prendre, interdire, detruire, neutraliser, proteger, durer; hold, take, deny, destroy, neutralise, protect, endure)")),
            };
            e.add_objective(Objective { id: i as u32 + 1, side, name: o.name.clone(), kind, value: o.value, phase: o.phase }).map_err(|x| ctx(&what, x))?;
            if let Some(p) = o.zone.as_ref().and_then(|z| z.poly()) { e.set_objective_polygon(i as u32 + 1, p); }
        }
        let mut ids: BTreeMap<&str, u32> = BTreeMap::new();
        // Point 7.4: the links name missions of the whole file, set once all are defined (before
        // any unit joins: a chained mission then starts waiting).
        let mut linked: Vec<(u32, &MissionFileSpec)> = Vec::new();
        for m in &f.mission {
            let what = format!("mission {}", m.name);
            let side = side_of(&m.side, &what)?;
            // Point 27.41: missions are found by name (links, escorts): one name, one mission.
            if ids.contains_key(m.name.as_str()) { return Err(format!("{what}: name given to another mission")); }
            let zone = || match m.zone.as_ref() { Some(z) => { z.check(&what, false)?; Ok(z.zone()) } None => Err(format!("{what}: zone needed")) };
            let alt = m.alt.unwrap_or(6000.0);
            // Point 27.47: air logistics keys, for the aircraft of an air mission only.
            let air_keys = m.auto_loadout.is_some() || m.continuous.is_some() || m.refuel.is_some() || m.relief_pool.is_some() || m.loadout.is_some();
            // Lot P10.98: resupply by transport aircraft between two bases of the scenario.
            if matches!(m.kind.as_str(), "ravitaillement" | "resupply") {
                // Point 27.47: the route of a resupply is the engine's, its loadout the manifest.
                if !m.waypoints.is_empty() { return Err(format!("{what}: no waypoints for a resupply (the route goes from base to base)")); }
                if air_keys { return Err(format!("{what}: auto_loadout, continuous, refuel, relief_pool and loadout are not for a resupply")); }
                let from = m.from.as_deref().ok_or_else(|| format!("{what}: from needed"))?;
                let to = m.to.as_deref().ok_or_else(|| format!("{what}: to needed"))?;
                let mut items = Vec::new();
                for st in &m.load {
                    let w = crate::arms::weapon_index(&mut e, base, &mut sensor_cache, &st.weapon).ok_or_else(|| format!("{what}: unknown weapon {:?}", st.weapon))?;
                    items.push((w, st.count));
                }
                if let Some(kg) = m.fuel_kg {
                    if !kg.is_finite() || kg < 0.0 { return Err(format!("{what}: fuel_kg must be a positive number of kilograms")); }
                    items.push((storm_core::engine::damage::FUEL_ITEM, kg.round().min(f64::from(u32::MAX - 1)) as u32));
                }
                let id = e.define_resupply(side, &m.name, from, to, items, m.repeat).map_err(|x| ctx(&what, x))?;
                ids.insert(m.name.as_str(), id);
                linked.push((id, m));
                for n in &m.units {
                    let uid = by_name.get(n.as_str()).map(|&id| UnitId(id)).ok_or_else(|| format!("{what}: no unit named {n:?}"))?;
                if e.unit(uid).is_some_and(|u| u.side != side) { return Err(format!("{what}: unit {n:?} is not of side {}", m.side)); }
                    e.submit(storm_core::engine::Command::AssignMission { unit: uid, mission: id });
                }
                continue;
            }
            let mut channel_poly: Option<Vec<(f64, f64)>> = None;
            let kind = match m.kind.as_str() {
                "patrouille-aerienne" | "cap" => MissionKind::AirPatrol { zone: zone()?, alt },
                "balayage" | "sweep" => MissionKind::Sweep { zone: zone()?, alt },
                "frappe" | "strike" => MissionKind::Strike { zone: zone()?, domains: if m.domains.is_empty() { storm_core::engine::sense::SURFACE | storm_core::engine::sense::LAND } else { domain_bits(&m.domains, &what)? }, alt },
                "escorte" | "escort" => MissionKind::Escort { lead: *m.lead.as_deref().and_then(|l| ids.get(l)).ok_or_else(|| format!("{what}: lead must name an earlier mission"))? },
                "suppression" | "sead" => MissionKind::Sead { zone: zone()?, alt },
                "patrouille-navale" => MissionKind::SeaPatrol { zone: zone()?, asw: false },
                "anti-sous-marine" | "asw" => MissionKind::SeaPatrol { zone: zone()?, asw: true },
                "attaque" | "attack" => MissionKind::GroundAttack { zone: zone()? },
                "defense" | "défense" | "defend" => MissionKind::GroundDefend { zone: zone()? },
                "freinage" | "delay" => {
                    let fb = m.fallback.as_ref().ok_or_else(|| format!("{what}: fallback needed"))?;
                    fb.check(&format!("{what}: fallback"), true)?;
                    // Registry 15.7: a circle or a polygon (its inside point).
                    MissionKind::GroundDelay { zone: zone()?, fallback: fb.point() }
                }
                "reconnaissance" | "recon" => MissionKind::Recon { zone: zone()? },
                // Point 7.4 (IA2.4): airborne early warning and air-to-air refuelling racetracks.
                "guet-aerien" | "guet-aérien" | "aew" => MissionKind::Aew { zone: zone()?, alt },
                "ravitailleur" | "ravitaillement-en-vol" | "tanker" | "aar" => MissionKind::Tanker { zone: zone()?, alt },
                // Requirement F-30: mine laying, mine clearance, convoy.
                "minage" | "mine-laying" | "minelaying" => {
                    let count = m.count.ok_or_else(|| format!("{what}: count needed (mines of the field)"))?;
                    if count == 0 || count > 10_000 { return Err(format!("{what}: count {count} (1 to 10000)")); }
                    let spacing = m.spacing_m.unwrap_or(storm_core::engine::navalops::MINE_SPACING);
                    if !(storm_core::engine::navmissions::SPACING_MIN..=storm_core::engine::navmissions::SPACING_MAX).contains(&spacing) {
                        return Err(format!("{what}: spacing_m {spacing} ({} to {})", storm_core::engine::navmissions::SPACING_MIN, storm_core::engine::navmissions::SPACING_MAX));
                    }
                    MissionKind::MineLay { zone: zone()?, count, spacing }
                }
                "deminage" | "déminage" | "mine-clearance" | "mcm" => {
                    if !m.channel.is_empty() {
                        if m.zone.is_some() { return Err(format!("{what}: a zone or a channel, not both")); }
                        if m.channel.len() < 2 { return Err(format!("{what}: a channel needs at least 2 points [lat, lon]")); }
                        let w = m.channel_width_m.ok_or_else(|| format!("{what}: channel_width_m needed"))?;
                        if !(100.0..=20_000.0).contains(&w) { return Err(format!("{what}: channel_width_m {w} (100 to 20000)")); }
                        let pts: Vec<(f64, f64)> = m.channel.iter().map(|p| (p[0] * storm_core::math::DEG, p[1] * storm_core::math::DEG)).collect();
                        let poly = channel_polygon(&pts, w);
                        let (lat, lon, r) = storm_core::engine::shapes::enclosing(&poly);
                        channel_poly = Some(poly);
                        MissionKind::MineClear { zone: storm_core::engine::missions::Zone { lat, lon, radius: r.max(500.0) }, sweep: m.sweep }
                    } else { MissionKind::MineClear { zone: zone()?, sweep: m.sweep } }
                }
                "convoi" | "convoyage" | "convoy" => {
                    let point = |p: &Option<ZoneFileSpec>, key: &str| -> Result<(f64, f64), String> {
                        let p = p.as_ref().ok_or_else(|| format!("{what}: {key} needed"))?;
                        p.check(&format!("{what}: {key}"), true)?;
                        let z = p.zone();
                        Ok((z.lat, z.lon))
                    };
                    let from = point(&m.start, "start")?;
                    let to = point(&m.destination, "destination")?;
                    let kt = m.speed_kt.unwrap_or(10.0);
                    if !(1.0..=40.0).contains(&kt) { return Err(format!("{what}: speed_kt {kt} (1 to 40)")); }
                    let loss = m.loss_pct.unwrap_or(50);
                    if loss > 100 { return Err(format!("{what}: loss_pct {loss} (0 to 100)")); }
                    if let Some(p) = m.route.iter().find(|p| !(-90.0..=90.0).contains(&p[0]) || !(-180.0..=180.0).contains(&p[1])) { return Err(format!("{what}: route point {p:?} outside the globe")); }
                    MissionKind::Convoy { from, to, speed: kt * 1852.0 / 3600.0, loss_pct: loss }
                }
                // Lot V0d: electronic support (stand-off jamming) over a zone or along an axis.
                "soutien-electronique" | "soutien-électronique" | "ew-support" | "ews" => ew_support_kind(m, &what, alt)?,
                // Requirement F-31: screen on a line, fire support of another mission.
                "couverture" | "screen" => {
                    use storm_core::engine::landmis as lm;
                    if m.zone.is_some() { return Err(format!("{what}: a screen holds a line (line = [[lat, lon], [lat, lon]]), not a zone")); }
                    if m.line.len() != 2 { return Err(format!("{what}: line needs 2 points [lat, lon] ({} given)", m.line.len())); }
                    if let Some(p) = m.line.iter().find(|p| !(-90.0..=90.0).contains(&p[0]) || !(-180.0..=180.0).contains(&p[1])) { return Err(format!("{what}: line point {p:?} outside the globe ([lat, lon] in degrees)")); }
                    let fb = m.fallback.as_ref().ok_or_else(|| format!("{what}: fallback needed"))?;
                    fb.check(&format!("{what}: fallback"), true)?;
                    let fb = fb.point();
                    let depth = m.depth_m.unwrap_or(lm::DEPTH_DEFAULT);
                    if !(0.0..=lm::DEPTH_MAX).contains(&depth) { return Err(format!("{what}: depth_m {depth} (0 to {})", lm::DEPTH_MAX)); }
                    let ratio = m.ratio.unwrap_or(lm::RATIO_DEFAULT);
                    if !(lm::RATIO_MIN..=lm::RATIO_MAX).contains(&ratio) { return Err(format!("{what}: ratio {ratio} ({} to {})", lm::RATIO_MIN, lm::RATIO_MAX)); }
                    let p = |i: usize| (m.line[i][0] * storm_core::math::DEG, m.line[i][1] * storm_core::math::DEG);
                    MissionKind::Screen { a: p(0), b: p(1), fallback: fb, depth, ratio }
                }
                "soutien" | "appui" | "support" => {
                    if m.zone.is_some() { return Err(format!("{what}: a fire support has no zone (it follows the mission it supports)")); }
                    let n = m.supported.as_deref().ok_or_else(|| format!("{what}: supported needed (name of an earlier mission of the side)"))?;
                    MissionKind::Support { mission: *ids.get(n).ok_or_else(|| format!("{what}: supported must name an earlier mission ({n:?})"))? }
                }
                x => return Err(format!("{what}: unknown kind {x:?} ({})", MISSION_KINDS.join(", "))),
            };
            // `speed_kt` is shared by the convoy and the electronic support: checked below.
            let naval_keys = m.count.is_some() || m.spacing_m.is_some() || m.sweep || !m.channel.is_empty() || m.channel_width_m.is_some() || m.start.is_some() || m.destination.is_some()
                || !m.route.is_empty() || m.loss_pct.is_some() || !m.escorts.is_empty();
            let foreign = match kind {
                MissionKind::MineLay { .. } => m.sweep || !m.channel.is_empty() || m.channel_width_m.is_some() || m.start.is_some() || m.destination.is_some() || !m.route.is_empty() || m.speed_kt.is_some() || m.loss_pct.is_some() || !m.escorts.is_empty(),
                MissionKind::MineClear { .. } => m.count.is_some() || m.spacing_m.is_some() || m.start.is_some() || m.destination.is_some() || !m.route.is_empty() || m.speed_kt.is_some() || m.loss_pct.is_some() || !m.escorts.is_empty(),
                MissionKind::Convoy { .. } => m.count.is_some() || m.spacing_m.is_some() || m.sweep || !m.channel.is_empty() || m.channel_width_m.is_some() || m.zone.is_some(),
                _ => naval_keys,
            };
            if foreign { return Err(format!("{what}: keys of another kind of mission (count, spacing_m: minage; sweep, channel: deminage; start, destination, route, speed_kt, loss_pct, escorts: convoi)")); }
            if (air_keys || !m.waypoints.is_empty()) && kind.naval() { return Err(format!("{what}: air keys and waypoints are not for a naval mission")); }
            if !matches!(kind, MissionKind::EwSupport { .. }) && (!m.axis.is_empty() || m.start_min.is_some() || m.end_min.is_some()) {
                return Err(format!("{what}: axis, start_min and end_min are for electronic support missions (soutien-electronique)"));
            }
            if m.speed_kt.is_some() && !matches!(kind, MissionKind::EwSupport { .. } | MissionKind::Convoy { .. }) {
                return Err(format!("{what}: speed_kt is for convoy (convoi) and electronic support missions (soutien-electronique)"));
            }
            if air_keys && matches!(kind, MissionKind::SeaPatrol { .. } | MissionKind::GroundAttack { .. } | MissionKind::GroundDefend { .. } | MissionKind::GroundDelay { .. }) {
                return Err(format!("{what}: auto_loadout, continuous, refuel, relief_pool and loadout are for air missions"));
            }
            // Requirement F-31: the keys of the screen and the support, for those only.
            if !matches!(kind, MissionKind::Screen { .. }) && (!m.line.is_empty() || m.depth_m.is_some() || m.ratio.is_some()) {
                return Err(format!("{what}: line, depth_m and ratio are for a screen (couverture)"));
            }
            if !matches!(kind, MissionKind::Support { .. }) && m.supported.is_some() { return Err(format!("{what}: supported is for a fire support (soutien)")); }
            // `fallback` is shared by the delaying action and the screen.
            if m.fallback.is_some() && !matches!(kind, MissionKind::GroundDelay { .. } | MissionKind::Screen { .. }) {
                return Err(format!("{what}: fallback is for a delaying action (freinage) and a screen (couverture)"));
            }
            if kind.land() {
                if air_keys || !m.waypoints.is_empty() { return Err(format!("{what}: air keys and waypoints are not for a ground mission")); }
                for n in &m.units {
                    let Some(&uid) = by_name.get(n.as_str()) else { continue };
                    let ground = e.unit(UnitId(uid)).is_some_and(|u| matches!(u.motion, storm_core::engine::Motion::Ground(_)));
                    if matches!(kind, MissionKind::Screen { .. }) && !ground { return Err(format!("{what}: unit {n:?} is not a ground unit")); }
                    if matches!(kind, MissionKind::Support { .. }) && !e.is_artillery(UnitId(uid)) { return Err(format!("{what}: unit {n:?} carries no field or rocket artillery")); }
                }
            }
            let id = e.next_mission_id(side);
            e.define_mission(id, side, &m.name, kind).map_err(|x| ctx(&what, x))?;
            if let Some(p) = m.zone.as_ref().and_then(|z| z.poly()) { e.set_mission_polygon(id, p); }
            // Requirement F-30: the channel of a mine clearance, the itinerary of a convoy.
            if let Some(p) = channel_poly.take() { e.set_mission_polygon(id, p); }
            if matches!(kind, MissionKind::Convoy { .. }) && !m.route.is_empty() {
                e.set_mission_polygon(id, m.route.iter().map(|p| (p[0] * storm_core::math::DEG, p[1] * storm_core::math::DEG)).collect());
            }
            if !m.waypoints.is_empty() { let p = scenario_flight_plan(&kind, &m.waypoints, &what)?; e.set_flight_plan(id, p).map_err(|x| ctx(&what, x))?; }
            if let Some(on) = m.escort_jam {
                if !matches!(kind, MissionKind::Escort { .. }) { return Err(format!("{what}: escort_jam is for escort missions")); }
                if on { e.set_escort_jam(id, true); }
            }
            ids.insert(m.name.as_str(), id);
            linked.push((id, m));
            // Point 7.4 (IA2.4): air logistics of the mission.
            {
                use storm_core::engine::airlog as a;
                for (k, v) in [(a::LOADOUT, m.auto_loadout), (a::RELIEF, m.continuous), (a::AAR, m.refuel), (a::POOL, m.relief_pool)] {
                    if let Some(on) = v { e.schedule(Tick(0), storm_core::engine::Command::SetAirLogistics { side, mission: Some(id), option: k as u8, on: Some(on) }); }
                }
                if let Some(n) = &m.loadout {
                    let low = n.to_lowercase();
                    let mut platforms: Vec<u32> = m.units.iter().filter_map(|u| by_name.get(u.as_str())).filter_map(|&x| e.unit(UnitId(x))).map(|u| u.platform).collect();
                    platforms.sort_unstable();
                    platforms.dedup();
                    let mut found = false;
                    for pf in platforms {
                        let hit = e.air_logistics().catalog.get(&pf).and_then(|c| c.iter().position(|l| l.key == *n).or_else(|| c.iter().position(|l| l.name.to_lowercase().contains(&low))));
                        if let Some(i) = hit { e.schedule(Tick(0), storm_core::engine::Command::SetMissionLoadout { id, platform: pf, loadout: Some(i as u16) }); found = true; }
                    }
                    if !found { return Err(format!("{what}: no aircraft of the mission has a published configuration matching {n:?}")); }
                }
            }
            for n in &m.units {
                let uid = by_name.get(n.as_str()).map(|&id| UnitId(id)).ok_or_else(|| format!("{what}: no unit named {n:?}"))?;
                if e.unit(uid).is_some_and(|u| u.side != side) { return Err(format!("{what}: unit {n:?} is not of side {}", m.side)); }
                let order = storm_core::engine::Command::AssignMission { unit: uid, mission: id };
                if m.delay_min > 0.0 {
                    // An aircraft at its base waits there for its mission.
                    let until = tick_of_min(m.delay_min);
                    if e.unit(uid).is_some_and(|u| u.home.is_some() && matches!(u.motion, storm_core::engine::Motion::Air(_))) {
                        e.schedule(Tick(0), storm_core::engine::Command::HoldOnGround { unit: uid, until });
                    }
                    e.schedule(until, order);
                } else { e.submit(order); }
            }
            // Requirement F-30: the escorts named for a convoy, units of the mission as well.
            if !m.escorts.is_empty() {
                let mut list = Vec::new();
                for n in &m.escorts {
                    if !m.units.contains(n) { return Err(format!("{what}: escort {n:?} is not a unit of the mission")); }
                    list.push(by_name.get(n.as_str()).map(|&x| UnitId(x)).ok_or_else(|| format!("{what}: no unit named {n:?}"))?);
                }
                e.set_convoy_escorts(id, list).map_err(|x| ctx(&what, x))?;
            }
        }
        for (id, m) in linked {
            let what = format!("mission {}", m.name);
            let side = e.missions()[&id].side;
            let named = |n: &str| -> Result<u32, String> {
                let x = *ids.get(n).ok_or_else(|| format!("{what}: no mission named {n:?}"))?;
                if e.missions()[&x].side != side { return Err(format!("{what}: mission {n:?} is of the other side")); }
                Ok(x)
            };
            if m.after.is_none() && (m.after_on.is_some() || m.after_delay_min != 0.0 || m.take_units) {
                return Err(format!("{what}: after_on, after_delay_min and take_units need after"));
            }
            let after = match &m.after {
                Some(n) => {
                    let on = match &m.after_on { Some(o) => link_on(o).ok_or_else(|| format!("{what}: unknown after_on {o:?} (done, failed, ended)"))?, None => Default::default() };
                    if m.after_delay_min < 0.0 { return Err(format!("{what}: after_delay_min must not be negative")); }
                    Some(storm_core::engine::missions::ChainLink { mission: named(n)?, on, delay: tick_of_min(m.after_delay_min), take_units: m.take_units })
                }
                None => None,
            };
            let cancel_with = m.cancel_with.as_deref().map(named).transpose()?;
            let coord = m.coord.as_deref().map(|g| e.coord_group(side, g));
            let links = storm_core::engine::missions::MissionLinks { after, cancel_with, coord };
            if !links.is_empty() { e.set_mission_links(id, links).map_err(|x| ctx(&what, x))?; }
            // Lot V0d (F-41): the objective the mission works towards.
            if m.on_objective.is_some() && m.objective.is_none() { return Err(format!("{what}: on_objective needs objective")); }
            if let Some(n) = &m.objective {
                let stop = match m.on_objective.as_deref() {
                    None | Some("continue" | "continuer") => false,
                    Some("stop" | "arreter" | "arrêter") => true,
                    Some(x) => return Err(format!("{what}: unknown on_objective {x:?} (continue, stop; continuer, arreter)")),
                };
                let o = e.objectives().iter().find(|o| o.side == side && o.name == *n).map(|o| o.id)
                    .ok_or_else(|| format!("{what}: no objective named {n:?} of its side"))?;
                e.set_mission_objective(id, Some(o), stop).map_err(|x| ctx(&what, x))?;
            }
            if m.standoff == Some(true) {
                let km = m.release_distance_km.ok_or_else(|| format!("{what}: missing release_distance_km"))?;
                let transit = m.munition_transit_min.unwrap_or(0.0);
                if m.release_policy.as_deref().unwrap_or("strict") != "strict" {
                    return Err(format!("{what}: only strict release_policy is supported"));
                }
                if !transit.is_finite() || transit < 0.0 || transit * 6000.0 >= u64::MAX as f64 {
                    return Err(format!("{what}: invalid munition_transit_min"));
                }
                e.set_release_line(id, km * 1000.0, tick_of_min(transit)).map_err(|x| ctx(&what, x))?;
            } else if m.release_distance_km.is_some() || m.release_policy.is_some() || m.munition_transit_min.is_some() {
                return Err(format!("{what}: release settings require standoff = true"));
            }
            // Series 1: flights, launch threshold, time on target.
            if let Some(x) = m.tot_min && x < 0.0 { return Err(format!("{what}: tot_min must not be negative")); }
            let plan = storm_core::engine::strikes::StrikePlanning { flight_size: m.flight_size, min_launch: m.min_launch, tot: m.tot_min.map(tick_of_min) };
            if !plan.is_empty() { e.set_strike_plan(id, plan).map_err(|x| ctx(&what, x))?; }
            // Point 27.42: a launch threshold above the aircraft the mission is given never launches
            // it unless the player adds some.
            let listed: u32 = m.units.iter().filter_map(|n| by_name.get(n.as_str())).filter(|&&x| e.unit(UnitId(x)).is_some_and(|u| matches!(u.motion, storm_core::engine::Motion::Air(_)))).count() as u32;
            if m.min_launch > 0 && !m.units.is_empty() && u32::from(m.min_launch) > listed {
                warnings.push(format!("@load.warn_min_launch|{}|{}|{listed}", m.name, m.min_launch));
            }
        }
        for g in &f.coord_group {
            let what = format!("coord_group {}", g.name);
            let side = side_of(&g.side, &what)?;
            if g.name.trim().is_empty() { return Err(format!("{what}: name needed")); }
            if g.tot_min < 0.0 { return Err(format!("{what}: tot_min must not be negative")); }
            let id = e.coord_group(side, &g.name);
            e.set_group_tot(id, Some(tick_of_min(g.tot_min))).map_err(|x| ctx(&what, x))?;
        }
    }
    // Planned targets (lot P10.105).
    // Point 27.41: lines of the same key are refused rather than the last one winning.
    let mut doctrine_seen: BTreeSet<(u8, Option<String>, u8)> = BTreeSet::new();
    let mut tactics_seen: BTreeSet<(u8, Option<String>)> = BTreeSet::new();
    let mut reflex_seen: BTreeSet<(u8, Option<String>)> = BTreeSet::new();
    let mut logistics_seen: BTreeSet<u8> = BTreeSet::new();
    // Point 7.1: weapon employment doctrine, applied at the start.
    for wd in &f.weapon_doctrine {
        let side = side_of(&wd.side, "weapon_doctrine")?;
        // Point 27.28: the domains read as everywhere else ("terre" was refused here).
        let domain = match wd.domain.as_str() { "air" => 0u8, "surface" => 1, "land" | "terre" | "sol" => 2, "subsurface" | "sous-marin" => 3,
            d => return Err(format!("weapon_doctrine: unknown domain {d:?} (air, surface, land, subsurface; terre, sous-marin)")) };
        let unit = match &wd.unit {
            Some(n) => Some(by_name.get(n.as_str()).map(|&id| UnitId(id)).ok_or_else(|| format!("weapon_doctrine: no unit named {n:?}"))?),
            None => None,
        };
        let rounds = wd.rounds.unwrap_or(0);
        let range_pct = wd.range_pct.unwrap_or(0);
        if rounds > storm_core::engine::weapons::MAX_ROUNDS { return Err(format!("weapon_doctrine: rounds {rounds} (1 to {})", storm_core::engine::weapons::MAX_ROUNDS)); }
        let (lo, hi) = storm_core::engine::weapons::RANGE_PCT_BOUNDS;
        if range_pct != 0 && !(lo..=hi).contains(&range_pct) { return Err(format!("weapon_doctrine: range_pct {range_pct} ({lo} to {hi})")); }
        if let (Some(id), Some(n)) = (unit, &wd.unit) && e.unit(id).is_some_and(|u| u.side != side) { return Err(format!("weapon_doctrine: unit {n:?} is not of side {}", wd.side)); }
        // Point 27.41: a second line for the same side, unit and domain was silently overriding the first.
        if !doctrine_seen.insert((side, wd.unit.clone(), domain)) {
            return Err(format!("weapon_doctrine: two lines for side {}{}, domain {}", wd.side, wd.unit.as_ref().map(|n| format!(", unit {n:?}")).unwrap_or_default(), wd.domain));
        }
        e.schedule(Tick(0), Command::SetWeaponDoctrine { side, unit, domain, rounds, range_pct });
    }
    // TA-07: rounds kept from automatic fire.
    for fr in &f.fire_reserve {
        if fr.pct == 0 || fr.pct > 100 { return Err(format!("fire_reserve: pct {} (1 to 100)", fr.pct)); }
        for n in &fr.units {
            let id = by_name.get(n.as_str()).map(|&id| UnitId(id)).ok_or_else(|| format!("fire_reserve: no unit named {n:?}"))?;
            e.set_fire_reserve(id, fr.pct);
        }
    }
    // F-34: zones of engagement, numbered in the file's order from 1.
    for (i, rz) in f.roe_zone.iter().enumerate() {
        let what = format!("roe_zone {}", if rz.name.is_empty() { (i + 1).to_string() } else { format!("{:?}", rz.name) });
        let side = side_of(&rz.side, "roe_zone")?;
        let level = storm_core::engine::weapons::RoeLevel::parse(&rz.roe).ok_or_else(|| format!("{what}: unknown roe {:?} (free, tight, hold)", rz.roe))?;
        rz.zone.check(&what, false)?;
        let z = rz.zone.zone();
        e.set_roe_zone(i as u32 + 1, storm_core::engine::weapons::RoeZone { side, level, name: rz.name.clone(), lat: z.lat, lon: z.lon, radius: z.radius, polygon: rz.zone.poly().unwrap_or_default() });
    }
    let mut economy_seen = std::collections::BTreeSet::new();
    for spec in &f.ammo_economy {
        let side = side_of(&spec.side, "ammo_economy")?;
        let unit = spec.unit.as_ref().map(|name| {
            by_name.get(name.as_str()).copied().map(UnitId)
                .filter(|&id| e.unit(id).is_some_and(|u| u.side == side))
                .ok_or_else(|| format!("ammo_economy: no unit {name:?} of side {}", spec.side))
        }).transpose()?;
        if !economy_seen.insert((side, unit)) {
            return Err(format!("ammo_economy: duplicate scope for side {} and unit {:?}", spec.side, spec.unit));
        }
        e.schedule(Tick(0), Command::SetAmmoEconomy { side, unit, on: Some(spec.on) });
    }
    // Point 7.2: air tactics, applied at the start.
    for at in &f.air_tactics {
        let side = side_of(&at.side, "air_tactics")?;
        let unit = match &at.unit {
            Some(n) => Some(by_name.get(n.as_str()).map(|&id| UnitId(id)).ok_or_else(|| format!("air_tactics: no unit named {n:?}"))?),
            None => None,
        };
        if let (Some(id), Some(n)) = (unit, &at.unit) && e.unit(id).is_some_and(|u| u.side != side) { return Err(format!("air_tactics: unit {n:?} is not of side {}", at.side)); }
        if !tactics_seen.insert((side, at.unit.clone())) {
            return Err(format!("air_tactics: two lines for side {}{}", at.side, at.unit.as_ref().map(|n| format!(", unit {n:?}")).unwrap_or_default()));
        }
        use storm_core::engine::airtactics as a;
        for (k, v) in [(a::CRANK, at.crank), (a::NOTCH, at.notch), (a::EMCON, at.emcon), (a::PROFILE, at.profile), (a::RADAR_BATTERY, at.radar_battery), (a::PLAN_FIRST, at.plan_first)] {
            if let Some(on) = v { e.schedule(Tick(0), Command::SetAirTactic { side, unit, tactic: k as u8, on: Some(on) }); }
        }
    }
    // Point 26.14: depth reflex of the submarines, applied at the start.
    for sr in &f.sub_reflex {
        let side = side_of(&sr.side, "sub_reflex")?;
        let unit = match &sr.unit {
            Some(n) => Some(by_name.get(n.as_str()).map(|&id| UnitId(id)).ok_or_else(|| format!("sub_reflex: no unit named {n:?}"))?),
            None => None,
        };
        if let (Some(id), Some(n)) = (unit, &sr.unit) && e.unit(id).is_some_and(|u| u.side != side) { return Err(format!("sub_reflex: unit {n:?} is not of side {}", sr.side)); }
        if !reflex_seen.insert((side, sr.unit.clone())) {
            return Err(format!("sub_reflex: two lines for side {}{}", sr.side, sr.unit.as_ref().map(|n| format!(", unit {n:?}")).unwrap_or_default()));
        }
        e.schedule(Tick(0), Command::SetSubReflex { side, unit, on: Some(sr.depth) });
    }
    // Point 7.4 (IA2.4): air logistics of the sides, applied at the start.
    for al in &f.air_logistics {
        let side = side_of(&al.side, "air_logistics")?;
        if !logistics_seen.insert(side) { return Err(format!("air_logistics: two lines for side {}", al.side)); }
        use storm_core::engine::airlog as a;
        for (k, v) in [(a::LOADOUT, al.loadout), (a::RELIEF, al.relief), (a::AAR, al.aar), (a::POOL, al.relief_pool)] {
            if let Some(on) = v { e.schedule(Tick(0), Command::SetAirLogistics { side, mission: None, option: k as u8, on: Some(on) }); }
        }
    }
    for pt in &f.planned_target {
        let side = side_of(&pt.side, "planned_target")?;
        for n in &pt.units {
            let uid = by_name.get(n.as_str()).map(|&id| UnitId(id)).ok_or_else(|| format!("planned_target: no unit named {n:?}"))?;
            if e.unit(uid).is_some_and(|u| u.side == side) { return Err(format!("planned_target: {n:?} is of side {}", pt.side)); }
            e.add_planned_target(side, uid);
        }
    }
    // Sides commanded by the AI (lot P8.1).
    let mut ai_seen: BTreeSet<u8> = BTreeSet::new();
    for a in &f.ai {
        let side = side_of(&a.side, "ai")?;
        if !ai_seen.insert(side) { return Err(format!("ai: two [[ai]] for side {} (one commander per side)", a.side)); }
        let cfg = storm_ai::Config::parse(&a.doctrine, a.profile.as_deref().unwrap_or("prudent"), a.difficulty.as_deref().unwrap_or("veteran"))?;
        let intel = a.intel.iter().map(|i| Ok(storm_ai::Intel { lat: i.lat * storm_core::math::DEG, lon: i.lon * storm_core::math::DEG,
            domain: domain_bits(std::slice::from_ref(&i.domain), "ai intel")?, count: i.count.unwrap_or(1), error: i.error_km.unwrap_or(10.0) * 1000.0 }))
            .collect::<Result<Vec<_>, String>>()?;
        storm_ai::attach_with(&mut e, side, cfg, &intel);
        if !a.domains.is_empty() || !a.nations.is_empty() {
            let scope = ai_scope(&e, side, &a.domains, &a.nations, &unit_nations)?;
            e.set_ai_scope(side, Some(scope));
        }
    }
    // Space (lot P11.2): on in Options and not switched off by the scenario.
    // Registry 26.41: a scenario without units nor a reference point (a new one in the editor) has
    // no place for the satellite passes: it loads without space instead of being refused.
    let space_place = f.space.as_ref().is_some_and(|s| s.area.is_some()) || !e.units().is_empty();
    if opts.space && space_place && f.space.as_ref().and_then(|s| s.enabled) != Some(false) && !base.satellites.is_empty() {
        // Orbit file (lot diffusion 2): none, or unreadable, and every satellite flies its
        // reference orbit.
        let mut notes = Vec::new();
        let read;
        let orbits = match given {
            Some(o) => o,
            None => match crate::orbits::current() {
                Ok(Some((o, _))) => { read = o; Some(&read) }
                Ok(None) => None,
                Err(err) => { notes.push(format!("Fichier d'orbites illisible ({err}) : tous les satellites sur l'orbite de référence de la base")); None }
            },
        };
        // The space domain is in the state fingerprint (notes included): with an orbit file the
        // notes stay those of before (its date is `Space::elements_date`, its source is
        // `crate::orbits::current`); without one they say so.
        if orbits.is_none() && notes.is_empty() {
            notes.push("Pas de fichier d'orbites (éléments CelesTrak à télécharger) : tous les satellites sur l'orbite de référence de la base".into());
        }
        let (sats, lat, lon, date, notes) = space_satellites(&f, base, &e, orbits, notes)?;
        // Sensors of the imaging and listening satellites (lot P11.4), from their system.
        let sensors = sats.iter().map(|s| {
            let sys = base.satellites.iter().find(|b| b.key == s.system);
            storm_core::engine::intel::SatSensor { sensor: storm_core::engine::intel::sensor_of(&s.category),
                resolution: sys.and_then(|b| b.resolution), night_resolution: sys.and_then(|b| b.night_resolution), swath: sys.and_then(|b| b.swath) }
        }).collect();
        e.init_space(sats, lat, lon, &date, notes)?;
        e.init_space_intel(sensors);
        // GNSS jamming zones (lot P11.5.c).
        if let Some(sp) = &f.space {
            if sp.gnss_kaliningrad == Some(true) { e.add_gnss_zone(kaliningrad_zone()); }
            // Lot P11.6.d/e: Starlink option (its terminals can be jammed), satellite communications zones.
            if sp.starlink == Some(true) { e.set_starlink(true); }
            // Lot P11.8: rule of engagement "space weapons".
            for (k, v) in &sp.roe {
                let side = side_of(k, "space: roe")?;
                let r = storm_core::engine::counterspace::SpaceRoe::parse(v).ok_or_else(|| format!("space: roe {k}: {v:?} (interdites, reversibles or tout)"))?;
                e.set_space_roe(side, r);
            }
            for z in &sp.satcom_zone {
                use storm_core::math::DEG;
                if z.radius_km <= 0.0 { return Err(format!("space: satcom zone {}: radius_km must be positive", z.name)); }
                e.add_satcom_zone(storm_core::engine::satcom::SatcomZone { name: z.name.clone(), lat: z.center[0] * DEG, lon: z.center[1] * DEG, range: z.radius_km * 1000.0 });
            }
            for z in &sp.gnss_zone {
                use storm_core::math::DEG;
                if z.radius_ground_km <= 0.0 { return Err(format!("space: gnss zone {}: radius_ground_km must be positive", z.name)); }
                e.add_gnss_zone(storm_core::engine::gnss::GnssZone { name: z.name.clone(), lat: z.center[0] * DEG, lon: z.center[1] * DEG,
                    range_ground: z.radius_ground_km * 1000.0, range_air: z.radius_air_km.unwrap_or(z.radius_ground_km) * 1000.0,
                    spoof_offset: z.spoof_km.unwrap_or(0.0) * 1000.0 });
            }
        }
    }
    // Geopolitics (lot P12.1): on in Options and present in the scenario.
    if opts.geopolitics && let Some(g) = f.geopolitics.as_ref().filter(|g| g.enabled != Some(false)) {
        // Units by the name of their line or formation (lot P12.3: reinforcements).
        let mut named: BTreeMap<String, Vec<UnitId>> = BTreeMap::new();
        for (si, s) in specs.iter().enumerate() { named.entry(s.name.clone()).or_default().extend(spec_ids[si].iter().copied()); }
        for (a, b, fs) in &groups { named.entry(fs.name.clone()).or_default().extend(spec_ids[*a..*b].iter().flatten().copied()); }
        setup_geopolitics(g, base, &mut e, &named)?;
    }
    // Point 27.45: with Geopolitics off in Options, no event fires: the reinforcements are in the
    // world from the start, which the player is told.
    if !opts.geopolitics && let Some(g) = f.geopolitics.as_ref().filter(|g| g.enabled != Some(false)) {
        let held: Vec<&str> = g.event.iter().flat_map(|ev| ev.reinforce.iter()).map(String::as_str).collect();
        if !held.is_empty() { warnings.push(format!("@load.warn_reinforce_no_geo|{}", held.join(", "))); }
    }
    // Requirement F-132: declarative scenario events, once every unit, mission and order is set.
    if !f.event.is_empty() {
        let mut named: BTreeMap<String, Vec<UnitId>> = BTreeMap::new();
        for (si, s) in specs.iter().enumerate() { named.entry(s.name.clone()).or_default().extend(spec_ids[si].iter().copied()); }
        for (a, b, fs) in &groups { named.entry(fs.name.clone()).or_default().extend(spec_ids[*a..*b].iter().flatten().copied()); }
        for (id, n) in &names { named.entry(n.clone()).or_insert_with(|| vec![UnitId(*id)]); }
        setup_events(&f.event, &mut e, &named)?;
    }
    Ok(Loaded { engine: e, name: f.scenario.name, description: f.scenario.description, names, warnings, nations, unit_nations, models: sensor_cache })
}

/// Requirement F-132: the events of the file given to the engine, in file order; the missions
/// they activate are held waiting and the units they bring in are held out of the world.
fn setup_events(list: &[EventFileSpec], e: &mut Engine, named: &BTreeMap<String, Vec<UnitId>>) -> Result<(), String> {
    use storm_core::engine::events::{Actions, Cond, Decided, Event, EventEnd};
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut held: BTreeSet<UnitId> = BTreeSet::new();
    let mut waiting: BTreeSet<u32> = BTreeSet::new();
    let units_of = |what: &str, n: &str| -> Result<Vec<UnitId>, String> {
        named.get(n).cloned().ok_or_else(|| format!("{what}: no unit line, formation or unit named {n:?}"))
    };
    let mission_of = |e: &Engine, what: &str, n: &str| -> Result<u32, String> {
        e.missions().values().find(|m| m.name == n).map(|m| m.id).ok_or_else(|| format!("{what}: no mission named {n:?}"))
    };
    let cond = |e: &Engine, c: &EventCondFileSpec, what: &str, draw: u64| -> Result<Cond, String> {
        let count = |d: u32| -> Result<u32, String> { match c.count { Some(0) => Err(format!("{what}: count must be 1 or more")), Some(n) => Ok(n), None => Ok(d) } };
        let side = || -> Result<u8, String> { side_of(c.side.as_deref().ok_or_else(|| format!("{what}: side needed"))?, what) };
        let domains = || if c.domains.is_empty() { Ok(0) } else { domain_bits(&c.domains, what) };
        Ok(match c.kind.as_str() {
            "time" | "heure" => {
                let at = match (&c.at, c.after_min) {
                    (Some(_), Some(_)) => return Err(format!("{what}: give at or after_min, not both")),
                    (Some(a), None) => {
                        let s = parse_utc(a)? - e.start();
                        if s < 0.0 { return Err(format!("{what}: {a} is before the start")); }
                        Tick((s / TICK_S).round() as u64)
                    }
                    (None, Some(m)) if m >= 0.0 && m.is_finite() => tick_of_min(m),
                    (None, Some(m)) => return Err(format!("{what}: after_min {m} (0 or more)")),
                    (None, None) => return Err(format!("{what}: a time needs at or after_min")),
                };
                let at = match c.jitter_min {
                    None => at,
                    Some(j) if j >= 0.0 && j.is_finite() => {
                        let u = storm_core::rng::uniform(e.seed(), storm_core::rng::Stream::Events, draw, 0, 0);
                        let off = ((2.0 * u - 1.0) * j * 60.0 / TICK_S).round() as i64;
                        Tick((at.0 as i64 + off).max(0) as u64)
                    }
                    Some(j) => return Err(format!("{what}: jitter_min {j} (0 or more)")),
                };
                Cond::Time { at }
            }
            "units_lost" | "unit_lost" | "unites_perdues" | "unités_perdues" | "unite_perdue" => {
                if c.units.is_empty() { return Err(format!("{what}: units needed")); }
                let mut units = Vec::new();
                for n in &c.units { for id in units_of(what, n)? { if !units.contains(&id) { units.push(id); } } }
                let count = count(units.len() as u32)?;
                if count as usize > units.len() { return Err(format!("{what}: count {count} above the {} units listed", units.len())); }
                Cond::UnitsLost { units, count }
            }
            "side_losses" | "pertes" => Cond::SideLosses { side: side()?, count: count(1)?, domains: domains()? },
            "zone_entered" | "zone" => {
                let z = c.zone.as_ref().ok_or_else(|| format!("{what}: zone needed"))?;
                z.check(what, false)?;
                Cond::InZone { side: side()?, zone: z.zone(), polygon: z.poly(), domains: domains()?, count: count(1)? }
            }
            "objective" | "objectif" => {
                let n = c.objective.as_deref().ok_or_else(|| format!("{what}: objective needed"))?;
                let s = c.side.as_deref().map(|x| side_of(x, what)).transpose()?;
                let found: Vec<u32> = e.objectives().iter().filter(|o| o.name == n && s.is_none_or(|s| o.side == s)).map(|o| o.id).collect();
                let id = match found.as_slice() {
                    [id] => *id,
                    [] => return Err(format!("{what}: no objective named {n:?}")),
                    _ => return Err(format!("{what}: objective {n:?} names several objectives: give the side")),
                };
                let on = match c.outcome.as_deref() {
                    None | Some("decided" | "tranche" | "tranché" | "any") => Decided::Either,
                    Some("achieved" | "atteint" | "reussi" | "réussi") => Decided::Achieved,
                    Some("failed" | "echoue" | "échoué") => Decided::Failed,
                    Some(x) => return Err(format!("{what}: unknown outcome {x:?} (achieved, failed, decided; atteint, echoue, tranche)")),
                };
                Cond::Objective { id, on }
            }
            x => return Err(format!("{what}: unknown type {x:?} (time, units_lost, side_losses, zone_entered, objective; heure, unites_perdues, pertes, zone, objectif)")),
        })
    };
    for (n, ev) in list.iter().enumerate() {
        let what = format!("event {}", ev.name);
        if !seen.insert(ev.name.as_str()) { return Err(format!("{what}: name given to another event")); }
        let trigger = cond(e, &ev.trigger, &format!("{what}: trigger"), 1000 * n as u64)?;
        let conditions = ev.condition.iter().enumerate().map(|(k, c)| cond(e, c, &format!("{what}: condition"), 1000 * n as u64 + 1 + k as u64)).collect::<Result<Vec<_>, _>>()?;
        let (message_en, message_fr) = match &ev.message {
            None => (String::new(), String::new()),
            Some(m) => match (&m.en, &m.fr) {
                (None, None) => return Err(format!("{what}: message needs en or fr")),
                (en, fr) => (en.clone().or_else(|| fr.clone()).unwrap_or_default(), fr.clone().or_else(|| en.clone()).unwrap_or_default()),
            },
        };
        let cancel = ev.cancel.iter().map(|n| mission_of(e, &what, n)).collect::<Result<Vec<_>, _>>()?;
        let activate = ev.activate.iter().map(|n| mission_of(e, &what, n)).collect::<Result<Vec<_>, _>>()?;
        for id in &activate {
            if !waiting.insert(*id) { return Err(format!("{what}: mission {:?} is activated by another event", e.missions()[id].name)); }
        }
        let mut reinforce = Vec::new();
        for n in &ev.reinforce {
            for id in units_of(&what, n)? {
                if e.unit(id).is_none() { return Err(format!("{what}: unit {n:?} is already held out of the world (geopolitics)")); }
                if !held.insert(id) { return Err(format!("{what}: unit {n:?} is brought in by another event")); }
                reinforce.push(id);
            }
        }
        let roe = match &ev.roe {
            None => None,
            Some(r) => Some((side_of(&r.side, &what)?, storm_core::engine::weapons::RoeLevel::parse(&r.level)
                .ok_or_else(|| format!("{what}: unknown roe {:?} (libres, restreintes, tenues; free, tight, hold)", r.level))?)),
        };
        let end = match ev.end.as_deref() {
            None => None,
            Some("blue" | "bleu") => Some(EventEnd::Winner(0)),
            Some("red" | "rouge") => Some(EventEnd::Winner(1)),
            Some("draw" | "nul") => Some(EventEnd::Draw),
            Some(o) => return Err(format!("{what}: end {o:?} (blue, red or draw; bleu, rouge, nul)")),
        };
        let actions = Actions { message_en, message_fr, cancel, activate, reinforce, roe, end };
        if actions == Actions::default() { return Err(format!("{what}: no action (message, cancel, activate, reinforce, roe or end)")); }
        e.add_event(Event { name: ev.name.clone(), trigger, conditions, actions, fired: None });
    }
    for id in waiting { e.hold_mission(id)?; }
    for id in held { e.hold_for_event(id)?; }
    Ok(())
}

/// Point 7.7: scope of an AI commander from the components ("air", "mer" or "sea", "terre" or
/// "land"; "surface", "sous-marin" accepted) and the nations of the side it commands.
pub fn ai_scope(e: &Engine, side: u8, domains: &[String], nations: &[String], unit_nations: &BTreeMap<u32, String>) -> Result<storm_core::engine::ai::Scope, String> {
    use storm_core::engine::sense::{AIR, LAND, SUBSURFACE, SURFACE};
    let bits = domains.iter().try_fold(0u8, |acc, d| Ok(acc | match d.as_str() {
        "air" => AIR, "mer" | "sea" => SURFACE | SUBSURFACE, "surface" => SURFACE, "sous-marin" | "subsurface" => SUBSURFACE, "terre" | "land" => LAND,
        x => return Err(format!("ai: unknown component {x:?} (air, mer, terre)")),
    }))?;
    let mut units = std::collections::BTreeSet::new();
    if !nations.is_empty() {
        for u in e.units().iter().filter(|u| u.side == side) {
            if unit_nations.get(&u.id.0).is_some_and(|n| nations.contains(n)) { units.insert(u.id); }
        }
        if units.is_empty() { return Err(format!("ai: no unit of the side of nation {}", nations.join(", "))); }
    }
    Ok(storm_core::engine::ai::Scope { domains: bits, units, missions: Default::default() })
}

/// Nation of a base formation named in the file (lot P16.8), given to its vehicles.
fn formation_nation(base: &Base, fs: &FormationFileSpec) -> Option<String> {
    base.formations.iter().find(|f| f.key == fs.formation)
        .or_else(|| base.formations.iter().find(|f| f.name == fs.formation && fs.nation.as_deref().is_none_or(|n| f.nation == n)))
        .map(|f| f.nation.clone()).filter(|n| !n.is_empty())
}

/// Nation given to a vehicle of a formation (point 25.6): the formation's, when its platform is
/// in service there; otherwise none, so that the vehicle takes its platform's nation most present
/// on its side (as a unit without a nation), with a warning rather than a failed load.
fn vehicle_nation(base: &Base, fs: &FormationFileSpec, key: &str, warnings: &mut Vec<String>) -> Option<String> {
    let n = formation_nation(base, fs)?;
    let Some(p) = base.platform(key) else { return Some(n) };
    if p.nations.is_empty() || p.nations.contains(&n) { return Some(n); }
    let w = format!("@load.warn_formation_nation|{}|{n}|{}|{}", fs.name, p.name, p.nations.join(", "));
    if !warnings.contains(&w) { warnings.push(w); }
    None
}

/// Weight of each nation on each side (lot P16.8): every unit counts its platform's nations, one
/// share each, the unit's own nation when the file gives it.
fn nation_weights(base: &Base, specs: &[UnitFileSpec]) -> [BTreeMap<String, f64>; 2] {
    let mut w: [BTreeMap<String, f64>; 2] = [BTreeMap::new(), BTreeMap::new()];
    for u in specs {
        let Ok(side) = side_of(&u.side, "unit") else { continue };
        let side = usize::from(side);
        let Some(p) = base.platform(&u.platform) else { continue };
        let n = f64::from(u.count.max(1));
        match &u.nation {
            Some(na) => *w[side].entry(na.clone()).or_default() += n,
            None if !p.nations.is_empty() => {
                let share = n / p.nations.len() as f64;
                for na in &p.nations { *w[side].entry(na.clone()).or_default() += share; }
            }
            None => {}
        }
    }
    w
}

/// Nation of a unit (lot P16.8): the one the file gives, which must be one of the platform's;
/// else, among the platform's nations, the one weighing most on its side (the first listed on a
/// tie); none for a platform without nations.
fn unit_nation(p: &storm_data::Platform, u: &UnitFileSpec, side: u8, weights: &[BTreeMap<String, f64>; 2]) -> Result<Option<String>, String> {
    if let Some(n) = &u.nation {
        if !p.nations.is_empty() && !p.nations.contains(n) { return Err(format!("nation {n:?} does not use {} ({})", p.name, p.nations.join(", "))); }
        return Ok(Some(n.clone()));
    }
    // Point 26.33: a neutral unit takes the first nation of its platform.
    let Some(w) = weights.get(usize::from(side)) else { return Ok(p.nations.first().cloned()) };
    let mut best: Option<(&String, f64)> = None;
    for na in &p.nations {
        let v = w.get(na).copied().unwrap_or(0.0);
        if best.is_none_or(|(_, b)| v > b) { best = Some((na, v)); }
    }
    Ok(best.map(|(n, _)| n.clone()))
}

/// Countries of each side by default (lot P12.1): the nations of its units that are in its
/// alliance, or with no alliance, flown mostly by this side. "UK" is read as "GB".
pub fn side_countries(base: &Base, e: &Engine) -> [BTreeSet<String>; 2] {
    let norm = |n: &str| if n == "UK" { "GB".to_string() } else { n.to_string() };
    let mut weight: [BTreeMap<String, f64>; 2] = [BTreeMap::new(), BTreeMap::new()];
    let mut votes = [[0.0f64; 2]; 2];
    for u in e.units() {
        if let Some(p) = base.platforms.get(u.platform as usize) && u.side < 2 && !p.nations.is_empty() {
            let w = 1.0 / p.nations.len() as f64;
            for na in &p.nations {
                *weight[u.side as usize].entry(norm(na)).or_default() += w;
                if let Some(b) = bloc(na) { votes[u.side as usize][b as usize] += w; }
            }
        }
    }
    let side_bloc = |s: usize| { let v = votes[s]; if v[0] == 0.0 && v[1] == 0.0 { None } else if v[0] >= v[1] { Some(0u8) } else { Some(1) } };
    let blocs = [side_bloc(0), side_bloc(1)];
    let mut out = [BTreeSet::new(), BTreeSet::new()];
    for s in 0..2 {
        for (na, w) in &weight[s] {
            if na == "EU" { continue; }
            let keep = match (bloc(na), blocs[s]) {
                (Some(b), Some(sb)) => b == sb && blocs[1 - s] != Some(b),
                _ => *w > weight[1 - s].get(na).copied().unwrap_or(0.0),
            };
            if keep { out[s].insert(na.clone()); }
        }
    }
    out
}

/// A level of the ladder in the file: its number or its name.
#[derive(Debug, Deserialize, serde::Serialize, Clone)]
#[serde(untagged)]
pub enum GeoLevelSpec { Number(u8), Name(String) }

fn side_index(s: &str, what: &str) -> Result<u8, String> {
    side_of(s, &format!("geopolitics: {what}"))
}

fn level_of(l: &GeoLevelSpec, what: &str) -> Result<u8, String> {
    let v = match l { GeoLevelSpec::Number(n) => (1..=4).contains(n).then_some(*n), GeoLevelSpec::Name(s) => storm_core::engine::geopol::parse_level(s) };
    // Point 27.34: the level as written in the file (it read `Number(5)`).
    let shown = match l { GeoLevelSpec::Number(n) => n.to_string(), GeoLevelSpec::Name(s) => format!("{s:?}") };
    v.ok_or_else(|| format!("geopolitics: {what}: level {shown} (1 to 4, crise, conflit limité, conflit ouvert, frappes en profondeur)"))
}

fn gauge_of(k: &str, what: &str) -> Result<usize, String> {
    use storm_core::engine::geopol::{COHESION, LEGITIMACY, OPINION};
    match k { "legitimite" | "légitimité" | "legitimacy" => Ok(LEGITIMACY), "opinion" => Ok(OPINION), "cohesion" | "cohésion" => Ok(COHESION),
        o => Err(format!("geopolitics: {what}: unknown gauge {o:?} (legitimite, opinion, cohesion)")) }
}

/// Units of each side from other nations than its main one (lot P12.3).
fn side_allies(base: &Base, e: &Engine) -> [Vec<UnitId>; 2] {
    let norm = |n: &str| if n == "UK" { "GB".to_string() } else { n.to_string() };
    let mut weight: [BTreeMap<String, f64>; 2] = [BTreeMap::new(), BTreeMap::new()];
    for u in e.units() {
        if let Some(p) = base.platforms.get(u.platform as usize) && u.side < 2 && !p.nations.is_empty() {
            for na in &p.nations { if na != "EU" { *weight[u.side as usize].entry(norm(na)).or_default() += 1.0 / p.nations.len() as f64; } }
        }
    }
    let main: [Option<String>; 2] = [0, 1].map(|s| weight[s].iter().max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0))).map(|(k, _)| k.clone()));
    let mut out = [Vec::new(), Vec::new()];
    for u in e.units() {
        let Some(p) = base.platforms.get(u.platform as usize) else { continue };
        if u.side > 1 || p.nations.is_empty() { continue; }
        if let Some(m) = &main[u.side as usize] && !p.nations.iter().any(|n| &norm(n) == m) { out[u.side as usize].push(u.id); }
    }
    out
}

fn setup_geopolitics(g: &GeopoliticsFileSpec, base: &Base, e: &mut Engine, named: &BTreeMap<String, Vec<UnitId>>) -> Result<(), String> {
    use storm_core::engine::geopol::{GeoConfig, Ring, Territory, DELAY_S, GAUGES_START, LEGITIMACY_MIN};
    let config = GeoConfig {
        delay_s: g.delay_h.map_or(DELAY_S, |h| h.max(0.0) * 3600.0),
        legitimacy_min: g.legitimacy_min.unwrap_or(LEGITIMACY_MIN).clamp(0.0, 100.0),
    };
    // Box the territories are clipped to (degrees).
    let area = match (g.area, g.bounds) {
        (Some(_), Some(_)) => return Err("geopolitics: give area or bounds, not both".into()),
        (Some(a), None) => a,
        (None, Some(b)) => [b.west, b.south, b.east, b.north],
        (None, None) => {
            let mut b = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
            for u in e.units() {
                let (la, lo) = (u.lat / DEG, u.lon / DEG);
                b = [b[0].min(lo), b[1].min(la), b[2].max(lo), b[3].max(la)];
            }
            if !b[0].is_finite() { return Err("geopolitics: no unit and no area".into()); }
            [(b[0] - 15.0).max(-180.0), (b[1] - 8.0).max(-90.0), (b[2] + 15.0).min(180.0), (b[3] + 8.0).min(90.0)]
        }
    };
    if !(area[0] < area[2] && area[1] < area[3]) {
        return Err(match g.bounds {
            Some(b) => format!("geopolitics: bounds south {} west {} north {} east {}: south below north, west before east", b.south, b.west, b.north, b.east),
            None => format!("geopolitics: area {area:?}: [west, south, east, north], west before east and south below north"),
        });
    }
    let mut countries = side_countries(base, e);
    let mut levels = [1u8; 2];
    let mut extra: [Vec<Vec<[f64; 2]>>; 2] = [Vec::new(), Vec::new()];
    for sd in &g.side {
        let s = side_index(&sd.side, "side")? as usize;
        if let Some(l) = &sd.level { levels[s] = level_of(l, &format!("side {}", sd.side))?; }
        for c in &sd.add {
            if !crate::borders::countries().contains_key(c) { return Err(format!("geopolitics: {}: no country {c:?} (ISO code, e.g. PL)", sd.side)); }
            countries[1 - s].remove(c);
            countries[s].insert(c.clone());
        }
        // Point 27.44: removed countries are checked as the added ones.
        for c in &sd.remove {
            if !crate::borders::countries().contains_key(c) { return Err(format!("geopolitics: {}: remove: no country {c:?} (ISO code, e.g. PL)", sd.side)); }
            countries[s].remove(c);
        }
        // Point 27.30: `polygon` is [lon, lat] (kept as it was), `territory` [lat, lon]; both
        // stored [lon, lat].
        for p in &sd.polygon {
            if p.len() < 3 { return Err(format!("geopolitics: {}: a polygon needs at least three points", sd.side)); }
            if let Some(x) = p.iter().find(|x| !(-180.0..=180.0).contains(&x[0]) || !(-90.0..=90.0).contains(&x[1])) {
                return Err(format!("geopolitics: {}: polygon point {x:?} outside the globe (polygon is [lon, lat]; territory takes [lat, lon])", sd.side));
            }
            extra[s].push(p.clone());
        }
        for p in &sd.territory {
            if p.len() < 3 { return Err(format!("geopolitics: {}: a territory polygon needs at least three points", sd.side)); }
            if let Some(x) = p.iter().find(|x| !(-90.0..=90.0).contains(&x[0]) || !(-180.0..=180.0).contains(&x[1])) {
                return Err(format!("geopolitics: {}: territory point {x:?} outside the globe ([lat, lon] in degrees)", sd.side));
            }
            extra[s].push(p.iter().map(|&[la, lo]| [lo, la]).collect());
        }
    }
    let to_ring = |pts: Vec<[f64; 2]>| Ring::new(pts.into_iter().map(|[lo, la]| [lo * DEG, la * DEG]).collect());
    let mut territory = [Territory::default(), Territory::default()];
    for s in 0..2 {
        for c in &countries[s] {
            let Some(rings) = crate::borders::countries().get(c) else { continue };
            let parts: Vec<Ring> = rings.iter().map(|r| crate::borders::clip(r, area)).filter(|r| !r.is_empty()).map(to_ring).collect();
            if parts.is_empty() { continue; }
            territory[s].countries.push(c.clone());
            territory[s].parts.push(parts);
        }
        for p in &extra[s] { territory[s].parts.push(vec![to_ring(p.clone())]); }
    }
    // Countries of neither side (lot P12.2: a strike there is an overstep at every level).
    let mut neutral = Territory::default();
    for (c, rings) in crate::borders::countries() {
        if countries[0].contains(c) || countries[1].contains(c) { continue; }
        let parts: Vec<Ring> = rings.iter().map(|r| crate::borders::clip(r, area)).filter(|r| !r.is_empty()).map(to_ring).collect();
        if parts.is_empty() { continue; }
        neutral.countries.push(c.clone());
        neutral.parts.push(parts);
    }
    e.set_geopolitics(config, levels, territory, neutral, [area[0] * DEG, area[1] * DEG, area[2] * DEG, area[3] * DEG]);
    // Lot P12.7: the sides of the AI never overstep.
    let ai = [e.has_commander(0), e.has_commander(1)];
    e.set_geo_ai(ai);
    // Lot P12.3: gauges at the start, allies, scenario events and their reinforcements.
    for sd in &g.side {
        let s = side_index(&sd.side, "side")?;
        let start = [sd.legitimacy.unwrap_or(GAUGES_START[0]), sd.opinion.unwrap_or(GAUGES_START[1]), sd.cohesion.unwrap_or(GAUGES_START[2])];
        e.set_geo_gauges(s, start);
    }
    let [ab, ar] = side_allies(base, e);
    e.set_geo_allies(0, ab);
    e.set_geo_allies(1, ar);
    let mut held: BTreeSet<UnitId> = BTreeSet::new();
    for ev in &g.event {
        use storm_core::engine::geopol::{Effect, EventEnd, ScenarioEvent, Trigger};
        let what = format!("event {}", ev.name);
        let side = ev.side.as_deref().map(|s| side_index(s, &what)).transpose()?;
        let gauge = match (&ev.gauge, ev.below, ev.above) {
            (Some(k), Some(v), None) => Some((gauge_of(k, &what)?, true, v)),
            (Some(k), None, Some(v)) => Some((gauge_of(k, &what)?, false, v)),
            (None, None, None) => None,
            _ => return Err(format!("geopolitics: {what}: a gauge needs exactly one of below or above")),
        };
        let level = ev.level_at_least.as_ref().map(|l| level_of(l, &what)).transpose()?;
        if (gauge.is_some() || level.is_some() || !ev.change.is_empty() || ev.set_level.is_some() || ev.join.is_some()) && side.is_none() {
            return Err(format!("geopolitics: {what}: give the side"));
        }
        let at = ev.at_h.map(|h| Tick((h.max(0.0) * 3600.0 / TICK_S).round() as u64));
        if at.is_none() && gauge.is_none() && level.is_none() { return Err(format!("geopolitics: {what}: needs at_h, a gauge or level_at_least")); }
        let mut gauges = [0.0; 3];
        for (k, v) in &ev.change { gauges[gauge_of(k, &what)?] += v; }
        let mut reinforce = Vec::new();
        for n in &ev.reinforce {
            let ids = named.get(n).ok_or_else(|| format!("geopolitics: {what}: no unit or formation named {n:?}"))?;
            for id in ids { if held.insert(*id) { reinforce.push(*id); } }
        }
        let join = match &ev.join {
            Some(c) if crate::borders::countries().contains_key(c) => Some((c.clone(), side.expect("checked"))),
            Some(c) => return Err(format!("geopolitics: {what}: no country {c:?}")),
            None => None,
        };
        let end = match ev.end.as_deref() {
            None => None,
            Some("blue" | "bleu") => Some(EventEnd::Winner(0)),
            Some("red" | "rouge") => Some(EventEnd::Winner(1)),
            Some("draw" | "nul") => Some(EventEnd::Draw),
            Some(o) => return Err(format!("geopolitics: {what}: end {o:?} (blue, red or draw)")),
        };
        e.add_geo_event(ScenarioEvent { name: ev.name.clone(), trigger: Trigger { at, side, gauge, level },
            effect: Effect { message: ev.message.clone().unwrap_or_default(), side, gauges, set_level: ev.set_level.as_ref().map(|l| level_of(l, &what)).transpose()?, reinforce, join, end },
            fired: None });
    }
    for id in held { e.hold_in_reserve(id)?; }
    // Lot P12.4: cyber teams.
    let mut teams = [storm_core::engine::cyber::TEAMS; 2];
    for (k, v) in &g.cyber {
        if *v > CYBER_TEAMS_MAX { return Err(format!("geopolitics: cyber {k}: {v} teams (0 to {CYBER_TEAMS_MAX})")); }
        teams[side_index(k, "cyber")? as usize] = *v;
    }
    e.set_cyber_teams(teams);
    Ok(())
}

/// Vehicles of a base formation, sub-formations expanded in order: (platform key, name).
/// Members STORM does not simulate (infantry, towed guns) are left out.
pub fn formation_vehicles(base: &Base, fs: &FormationFileSpec) -> Result<Vec<(String, String)>, String> {
    let find = |k: &str| base.formations.iter().find(|f| f.key == k);
    let root = find(&fs.formation)
        .or_else(|| base.formations.iter().find(|f| f.name == fs.formation && fs.nation.as_deref().is_none_or(|n| f.nation == n)))
        .ok_or_else(|| format!("formation {}: no formation {:?} in the base", fs.name, fs.formation))?;
    let mut out = Vec::new();
    let mut stack = vec![(root, 0usize)];
    while let Some((f, depth)) = stack.pop() {
        if depth > 6 { continue; }
        // Members in order: push sub-formations in reverse so that they come out in order.
        let mut subs = Vec::new();
        for m in &f.members {
            match m {
                storm_data::Member::Platform(k) => if let Some(p) = base.platform(k) {
                    match fs.replace.iter().find(|r| r[0] == p.name) {
                        Some(r) => {
                            let q = base.platforms.iter().find(|q| q.name == r[1]).ok_or_else(|| format!("formation {}: no vehicle {:?} in the base", fs.name, r[1]))?;
                            out.push((q.key.clone(), q.name.clone()));
                        }
                        None => out.push((k.clone(), p.name.clone())),
                    }
                },
                storm_data::Member::Formation(k) => if let Some(sf) = find(k) { subs.push(sf); },
                storm_data::Member::Other(_) => {}
            }
        }
        for sf in subs.into_iter().rev() { stack.push((sf, depth + 1)); }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use storm_data::*;

    fn base() -> storm_data::Base {
        let s = Source::Default;
        let kt = 1852.0 / 3600.0;
        let rows: Vec<Performance> = (0..4).map(|i| Performance { alt_min: 0.0, alt_max: 12000.0,
            throttle: [Throttle::Loiter, Throttle::Cruise, Throttle::Full, Throttle::Flank][i],
            speed: [340.0, 470.0, 570.0, 700.0][i] * kt, consumption: [30.0, 38.0, 50.0, 160.0][i] / 60.0 }).collect();
        let p = Platform { key: "dbs:aircraft:1".into(), name: "Test fighter".into(), domain: Domain::Air, class: "dbs-category-2001".into(),
            nations: vec!["RU".into()], in_service: None, length: None, width: None, height: None,
            mass: Some(Traced::new(19_000.0, s.clone(), Confidence::Estimated)), crew: None,
            max_speed: Some(Traced::new(360.0, s.clone(), Confidence::Estimated)), rcs: None, armour: Armour::default(),
            sensors: vec![], weapons: vec![], signatures: None, ground: None, comms: vec![],
            propulsion: Some(Traced::new(vec![storm_data::Engine { key: "e".into(), name: "e".into(), kind: EngineKind::Turbofan, count: 1,
                thrust_military: Some(75_000.0), thrust_afterburner: None, sfc_military: None, sfc_afterburner: None, performance: rows }], s.clone(), Confidence::Estimated)),
            fuel: Some(Traced::new(vec![Tank { kind: FuelKind::Aviation, capacity: 3200.0 }], s, Confidence::Estimated)) };
        storm_data::Base { format: BASE_FORMAT, theatre: "t".into(), year: 2026, platforms: vec![p], sensors: vec![], weapons: vec![], formations: vec![], comms: vec![], physics: Default::default(), weapon_physics: Default::default(), satellites: vec![], texts: Default::default(), nation_limits: Default::default(), damage_control: Default::default(), laser: Default::default() }
    }

    /// Point 3.9 (rest, lot M15): `own_risk` of a minefield, off unless given, kept by a round trip.
    #[test]
    fn minefield_own_risk_round_trips() {
        let head = "[scenario]\nname = \"m\"\nstart = \"2027-02-15T15:30:00Z\"\n\n";
        let field = |extra: &str| format!("{head}[[minefield]]\nside = \"red\"\nweapon = \"dbs:munition:mdm-1\"\nlat = 54.9\nlon = 19.9\nradius_km = 3\ncount = 30\n{extra}");
        let on = parse(&field("own_risk = true\n")).unwrap();
        assert!(on.minefield[0].own_risk);
        assert!(to_toml(&on).unwrap().contains("own_risk = true"));
        let off = parse(&field("")).unwrap();
        assert!(!off.minefield[0].own_risk);
        assert!(!to_toml(&off).unwrap().contains("own_risk"));
    }

    const TEXT: &str = r#"
[scenario]
name = "test"
start = "2027-02-15T15:30:00Z"
[weather]
wind_from = 270
wind_kt = 10
[[weather.zone]]
name = "front"
polygon = [[54.0, 14.0], [58.0, 14.0], [58.0, 16.0], [54.0, 16.0]]
drift_to = 90
drift_kt = 20
[[weather.zone.step]]
at_min = 0
wind_kt = 35
precip = "rain"
[[base]]
name = "Home"
lat = 54.7
lon = 20.4
elevation_m = 20
[[route]]
name = "CAP"
points = [[55.0, 19.8], [55.3, 20.4]]
[[unit]]
name = "Sokol"
platform = "dbs:aircraft:1"
side = "red"
count = 2
base = "Home"
patrol = "CAP"
alt_m = 7000
[[unit]]
name = "Late"
platform = "dbs:aircraft:1"
side = "red"
base = "Home"
patrol = "CAP"
delay_min = 20
"#;

    /// F-34: zones of engagement read from `[[roe_zone]]`: a circle and a polygon, numbered in
    /// the file's order; an unknown level or a zone of two points is refused.
    #[test]
    fn roe_zones_are_read_from_the_file() {
        use storm_core::engine::weapons::RoeLevel;
        let text = format!("{TEXT}[[roe_zone]]\nside = \"blue\"\nname = \"Coast\"\nroe = \"hold\"\nzone = {{ lat = 55.0, lon = 19.0, radius_km = 20 }}\n[[roe_zone]]\nside = \"red\"\nroe = \"libres\"\nzone = {{ polygon = [[54.0, 18.0], [54.0, 19.0], [54.5, 18.5]] }}\n");
        let l = load(&text, &base()).unwrap();
        let z = &l.engine.roe_ext().zones;
        assert_eq!(z.len(), 2);
        assert_eq!((z[&1].side, z[&1].level, z[&1].name.as_str()), (0, RoeLevel::Hold, "Coast"));
        assert!((z[&1].radius - 20_000.0).abs() < 1e-6 && z[&1].polygon.is_empty());
        assert_eq!((z[&2].side, z[&2].level, z[&2].polygon.len()), (1, RoeLevel::Free, 3));
        assert_eq!(l.engine.next_roe_zone_id(), 3);
        let bad = format!("{TEXT}[[roe_zone]]\nside = \"blue\"\nroe = \"partielles\"\nzone = {{ lat = 55.0, lon = 19.0, radius_km = 20 }}\n");
        assert!(load(&bad, &base()).err().unwrap().contains("unknown roe"));
        let bad = format!("{TEXT}[[roe_zone]]\nside = \"blue\"\nroe = \"hold\"\nzone = {{ polygon = [[54.0, 18.0], [54.0, 19.0]] }}\n");
        assert!(load(&bad, &base()).err().unwrap().contains("at least 3 points"));
        // Without zones, nothing is set.
        assert!(load(TEXT, &base()).unwrap().engine.roe_ext().is_empty());
    }

    /// Point 14.26: a unit without a nation takes its formation's, before the platform's nation
    /// most present on its side; a formation without a nation leaves the side rule.
    #[test]
    fn unit_nation_of_a_formation_comes_before_the_side_rule() {
        let mut b = base();
        b.platforms[0].nations = vec!["DE".into(), "GB".into()];
        let sq = |key: &str, nation: &str| storm_data::Formation { key: key.into(), name: format!("sq {key}"), nation: nation.into(), kind: FormationKind::Squadron,
            from: (2000, 1), to: (0, 0), members: vec![] };
        b.formations = vec![sq("dbs:formation:1", "GB"), sq("dbs:formation:2", "")];
        let fs = |key: &str| -> FormationFileSpec { toml::from_str(&format!("name = \"f\"\nformation = \"{key}\"\nside = \"blue\"\nlat = 55.0\nlon = 18.0\n")).unwrap() };
        assert_eq!(formation_nation(&b, &fs("dbs:formation:1")).as_deref(), Some("GB"));
        assert_eq!(formation_nation(&b, &fs("dbs:formation:2")), None);
        let spec = |nation: Option<String>, count: u32| UnitFileSpec { name: "u".into(), platform: "dbs:aircraft:1".into(), side: "blue".into(), count,
            base: None, patrol: None, route: None, alt_m: None, depth_m: None, speed_kt: None, lat: Some(55.0), lon: Some(18.0), goto: None, delay_min: 0.0,
            emcon: None, loadout: None, roe: None, stores: None, ship: None, stock: Vec::new(), supply: Vec::new(), embarked_in: None, disembark_at: None, airdrop_at: None, heading: None, nation, alert: false };
        // Five German units make DE the side's most present nation.
        let specs = vec![spec(Some("DE".into()), 5), spec(formation_nation(&b, &fs("dbs:formation:1")), 1), spec(formation_nation(&b, &fs("dbs:formation:2")), 1)];
        let w = nation_weights(&b, &specs);
        let p = &b.platforms[0];
        assert_eq!(unit_nation(p, &specs[1], 0, &w).unwrap().as_deref(), Some("GB"), "the formation's nation");
        assert_eq!(unit_nation(p, &specs[2], 0, &w).unwrap().as_deref(), Some("DE"), "the side's most present nation");
    }

    #[test]
    fn unit_nation_by_file_formation_or_side() {
        // Lot P16.8: the file's nation, else the platform's nation weighing most on the side.
        let mut b = base();
        b.platforms[0].nations = vec!["DE".into(), "GB".into()];
        let spec = |side: &str, nation: Option<&str>, count: u32| UnitFileSpec { name: "u".into(), platform: "dbs:aircraft:1".into(), side: side.into(), count,
            base: None, patrol: None, route: None, alt_m: None, depth_m: None, speed_kt: None, lat: Some(55.0), lon: Some(18.0), goto: None, delay_min: 0.0,
            emcon: None, loadout: None, roe: None, stores: None, ship: None, stock: Vec::new(), supply: Vec::new(), embarked_in: None, disembark_at: None, airdrop_at: None, heading: None, nation: nation.map(String::from), alert: false };
        let specs = vec![spec("blue", Some("GB"), 3), spec("blue", None, 1), spec("red", None, 1)];
        let w = nation_weights(&b, &specs);
        let p = &b.platforms[0];
        assert_eq!(unit_nation(p, &specs[1], 0, &w).unwrap().as_deref(), Some("GB"));
        // Red: one unit, both nations at one half: the first listed.
        assert_eq!(unit_nation(p, &specs[2], 1, &w).unwrap().as_deref(), Some("DE"));
        assert!(unit_nation(p, &spec("blue", Some("FR"), 1), 0, &w).is_err());
        // Stores limited to a nation.
        b.nation_limits.insert("dbs:aircraft:1".into(), storm_data::NationLimits { stores: [("dbs:munition:asraam".to_string(), vec!["GB".to_string()])].into(), loadouts: Default::default() });
        assert!(b.store_allowed("dbs:aircraft:1", "dbs:munition:asraam", Some("GB")));
        assert!(!b.store_allowed("dbs:aircraft:1", "dbs:munition:asraam", Some("DE")));
        assert!(b.store_allowed("dbs:aircraft:1", "dbs:munition:asraam", None));
        assert!(b.store_allowed("dbs:aircraft:1", "dbs:munition:meteor", Some("DE")));
        // Registry 26.11: a configuration open to every nation but holding a store of one nation
        // only is barred to the others.
        let cfg = storm_data::LoadoutConfig { key: "a2a".into(), name: "Air".into(), items: vec![("dbs:munition:meteor".into(), 4), ("dbs:munition:asraam".into(), 2)], source: "x".into() };
        assert!(b.loadout_usable("dbs:aircraft:1", &cfg, Some("GB")));
        assert!(!b.loadout_usable("dbs:aircraft:1", &cfg, Some("DE")));
        assert!(b.loadout_usable("dbs:aircraft:1", &cfg, None));
    }

    #[test]
    fn soft_zones_and_fronts_are_read() {
        let w: WeatherSpec = toml::from_str(r#"
wind_kt = 5
[[zone]]
name = "averses"
polygon = [[54.0, 14.0], [58.0, 14.0], [58.0, 16.0], [54.0, 16.0]]
edge_km = 40
showers = 0.5
[[zone.step]]
at_min = 0
precip = "rain"
precip_mm_h = 3
[[front]]
name = "froid"
kind = "cold"
line = [[53.0, 18.0], [57.0, 19.0], [60.0, 19.5]]
drift_to = 90
drift_kt = 20
[[front.step]]
at_min = 0
precip = "rain"
precip_mm_h = 6
"#).unwrap();
        let w = weather(&w).unwrap();
        assert_eq!(w.zones.len(), 2);
        assert_eq!(w.zones[0].shape.edge, 40_000.0);
        let f = w.zones[1].shape.front.as_ref().unwrap();
        assert_eq!((f.kind, f.behind, f.ahead), (FrontKind::Cold, 150_000.0, 30_000.0));
        // Rain just behind the cold front, none well ahead of it.
        assert_eq!(w.at(Tick(0), 55.0 * DEG, 18.3 * DEG).precip, Precip::Rain);
        assert_eq!(w.at(Tick(0), 55.0 * DEG, 21.0 * DEG).precip, Precip::None);
        let bad: WeatherSpec = toml::from_str("[[front]]\nname = \"x\"\nkind = \"hot\"\nline = [[1.0, 1.0], [2.0, 2.0]]\nstep = []\n").unwrap();
        assert!(weather(&bad).unwrap_err().contains("kind"));
    }

    /// Point 26.33: a unit or a formation may be neutral ("neutral", or the French "neutre");
    /// anything else neutral (an AI, a mission...) and unknown spellings are explicit errors.
    #[test]
    fn neutral_units_load_and_other_neutral_sides_are_refused() {
        let unit = |side: &str| format!("{TEXT}[[unit]]\nname = \"Cargo\"\nplatform = \"dbs:aircraft:1\"\nside = \"{side}\"\nlat = 55.5\nlon = 18.0\n");
        for side in ["neutral", "neutre"] {
            let l = load(&unit(side), &base()).unwrap();
            let id = l.names.iter().find(|(_, n)| n.as_str() == "Cargo").map(|(id, _)| *id).unwrap();
            assert_eq!(l.engine.unit(UnitId(id)).unwrap().side, storm_core::engine::NEUTRAL_SIDE);
            let s = summary(&unit(side)).unwrap();
            assert_eq!(s.units, [0, 3], "the neutral counts on neither side");
        }
        let err = load(&unit("neutrals"), &base()).err().unwrap();
        assert!(err.contains("unknown side") && err.contains("neutral"), "{err}");
        let ai = format!("{TEXT}[[ai]]\nside = \"neutral\"\ndoctrine = \"russie\"\n");
        let err = load(&ai, &base()).err().unwrap();
        assert!(err.contains("only for units and formations"), "{err}");
    }

    #[test]
    fn loads_and_flies() {
        let l = load(TEXT, &base()).unwrap();
        let mut e = l.engine;
        assert_eq!(l.names.get(&2).map(String::as_str), Some("Sokol 2"));
        assert_eq!(e.start(), astro::unix_time(2027, 2, 15, 15, 30, 0.0));
        assert_eq!(e.weather().zones.len(), 1);
        let w = e.weather().at(Tick(0), 55.0 * DEG, 15.0 * DEG);
        assert!((w.wind_speed - 35.0 * KT).abs() < 1e-9 && w.precip == Precip::Rain);
        e.run_until(Tick(100 * 600));
        let u = e.unit(UnitId(1)).unwrap();
        assert!(matches!(u.task, storm_core::engine::Task::Patrol { .. }) && u.home.is_some() && u.alt > 1000.0, "{u:?}");
        // A delayed take-off waits on the ground at the base, then flies its patrol.
        let late = e.unit(UnitId(3)).unwrap();
        assert!(matches!(late.task, storm_core::engine::Task::Grounded { .. }) && late.spd == 0.0 && late.alt == 20.0, "{late:?}");
        e.run_until(Tick(100 * 1800));
        let late = e.unit(UnitId(3)).unwrap();
        assert!(matches!(late.task, storm_core::engine::Task::Patrol { .. }) && late.alt > 300.0, "{late:?}");
    }

    /// Lot P16.6: a squadron (a formation of formations) parked on a base waits on the ground,
    /// then takes off on its formation order and flies in line abreast; another starts in flight.
    #[test]
    fn squadrons_wait_on_their_base_then_fly_together() {
        let mut b = base();
        b.formations = vec![
            Formation { key: "dbs:formation:pair".into(), name: "Pair".into(), nation: "RU".into(), kind: FormationKind::Squadron, from: (2026, 1), to: (0, 0),
                members: vec![Member::Platform("dbs:aircraft:1".into()); 2] },
            Formation { key: "dbs:formation:sq".into(), name: "Squadron".into(), nation: "RU".into(), kind: FormationKind::Squadron, from: (2026, 1), to: (0, 0),
                members: vec![Member::Formation("dbs:formation:pair".into()); 2] },
        ];
        let text = format!("{TEXT}[[formation]]\nname = \"Sq\"\nformation = \"dbs:formation:sq\"\nside = \"red\"\nlat = 0\nlon = 0\nbase = \"Home\"\n\
            goto = [55.5, 20.4]\nspeed_kt = 450\ndelay_min = 5\n\
            [[formation]]\nname = \"Up\"\nformation = \"dbs:formation:pair\"\nside = \"red\"\nlat = 55.0\nlon = 19.0\n");
        let l = load(&text, &b).unwrap();
        let ids = |p: &str| -> Vec<UnitId> { l.names.iter().filter(|(_, n)| n.starts_with(p)).map(|(i, _)| UnitId(*i)).collect() };
        let (sq, up) = (ids("Sq "), ids("Up "));
        assert_eq!((sq.len(), up.len()), (4, 2));
        let mut e = l.engine;
        e.run_until(Tick(100 * 120));
        for &id in &sq {
            let u = e.unit(id).unwrap();
            assert!(matches!(u.task, storm_core::engine::Task::Grounded { .. }) && u.spd == 0.0 && u.alt == 20.0, "{u:?}");
        }
        for &id in &up { assert!(e.unit(id).unwrap().alt > 5000.0); }
        e.run_until(Tick(100 * 900));
        let pos: Vec<(f64, f64)> = sq.iter().map(|&id| { let u = e.unit(id).unwrap(); assert!(u.alt > 300.0, "{u:?}"); (u.lat, u.lon) }).collect();
        // Line abreast: each aircraft flies to its own point, 500 m from the next.
        let mut lons: Vec<f64> = pos.iter().map(|p| p.1).collect();
        lons.sort_by(f64::total_cmp);
        assert!(lons[3] - lons[0] > 1e-5, "{pos:?}");
        // Mixed or misplaced fields are refused.
        let bad = format!("{TEXT}[[formation]]\nname = \"X\"\nformation = \"dbs:formation:pair\"\nside = \"red\"\nlat = 0\nlon = 0\nbase = \"Home\"\nship = \"Y\"\n");
        assert!(load(&bad, &b).err().is_some_and(|e| e.contains("not both")));
    }

    /// Point 25.6: a formation whose nation does not use its platform no longer fails the load:
    /// its vehicles take the platform's nation most present on the side, with a warning.
    #[test]
    fn a_formation_of_another_nation_loads_with_a_warning() {
        let mut b = base();
        b.platforms[0].nations = vec!["DE".into(), "GB".into()];
        b.formations = vec![Formation { key: "dbs:formation:pair".into(), name: "Pair".into(), nation: "RU".into(), kind: FormationKind::Squadron,
            from: (2026, 1), to: (0, 0), members: vec![Member::Platform("dbs:aircraft:1".into()); 2] }];
        let text = format!("{TEXT}[[formation]]\nname = \"Up\"\nformation = \"dbs:formation:pair\"\nside = \"red\"\nlat = 55.0\nlon = 19.0\n");
        let l = load(&text, &b).unwrap();
        assert_eq!(l.warnings.len(), 1, "{:?}", l.warnings);
        assert!(l.warnings[0].starts_with("@load.warn_formation_nation|Up|RU|"), "{}", l.warnings[0]);
        // The vehicles take no nation from the formation: the side rule decides.
        let fs: FormationFileSpec = toml::from_str("name = \"Up\"\nformation = \"dbs:formation:pair\"\nside = \"red\"\nlat = 55.0\nlon = 19.0\n").unwrap();
        let mut w = Vec::new();
        assert_eq!(vehicle_nation(&b, &fs, "dbs:aircraft:1", &mut w), None);
        b.formations[0].nation = "GB".into();
        assert_eq!(vehicle_nation(&b, &fs, "dbs:aircraft:1", &mut w).as_deref(), Some("GB"));
        assert_eq!(w.len(), 1);
        // A scenario without such a formation loads without warning.
        assert!(load(TEXT, &base()).unwrap().warnings.is_empty());
    }

    #[test]
    fn units_face_their_heading_then_their_destination() {
        // Lot B5: every unit used to start facing north, so a company laid out facing south
        // showed its rear to an enemy coming from the south.
        let text = format!("{TEXT}[[unit]]\nname = \"South\"\nplatform = \"dbs:aircraft:1\"\nside = \"blue\"\nlat = 55.0\nlon = 18.0\nheading = 180\n\
            [[unit]]\nname = \"East\"\nplatform = \"dbs:aircraft:1\"\nside = \"blue\"\nlat = 55.0\nlon = 18.0\ngoto = [55.0, 19.0]\n");
        let l = load(&text, &base()).unwrap();
        let hdg = |name: &str| { let id = l.names.iter().find(|(_, n)| n.as_str() == name).map(|(i, _)| UnitId(*i)).unwrap(); l.engine.unit(id).unwrap().hdg };
        assert!((hdg("South") - storm_core::math::PI).abs() < 1e-9);
        assert!((hdg("East") - 0.5 * storm_core::math::PI).abs() < 0.02, "{}", hdg("East"));
        assert_eq!(hdg("Late"), 0.0);
    }

    #[test]
    fn command_posts_and_order_delays() {
        use storm_core::engine::comms::OrderDelays;
        let text = format!("{TEXT}[[command]]\nside = \"red\"\npost = \"Late\"\ndelays = \"realistic\"\n");
        let e = load(&text, &base()).unwrap().engine;
        assert_eq!(e.comms().delays, OrderDelays::Realistic);
        assert_eq!(e.comms().posts.get(&1), Some(&UnitId(3)));
        let bad = format!("{TEXT}[[command]]\nside = \"red\"\ndelays = \"slow\"\n");
        assert!(load(&bad, &base()).err().unwrap().contains("unknown delays"));
    }

    #[test]
    fn end_conditions() {
        use storm_core::engine::ends::{EndSpec, Sides};
        use storm_core::time::Tick;
        let text = format!("{TEXT}[end]\nat = \"2027-02-16T03:30:00Z\"\nobjectives = \"any\"\nscore_margin = 15\nattrition_pct = 60\nattrition_domains = [\"terre\"]\nquiet_hours = 3\n");
        let e = load(&text, &base()).unwrap().engine;
        assert_eq!(*e.end_spec(), EndSpec { at: Some(Tick(100 * 12 * 3600)), safety: false, decided: Some(Sides::Either), margin: Some(15.0),
            attrition: Some((0.6, storm_core::engine::sense::LAND)), quiet: Some(Tick(100 * 3 * 3600)) });
        let s = summary(&text).unwrap();
        assert_eq!(s.end_at, Some(e.start() + 12.0 * 3600.0));
        assert_eq!(s.end_rules.len(), 4);
        // Written back by the editor unchanged.
        let again = to_toml(&parse(&text).unwrap()).unwrap();
        assert_eq!(*load(&again, &base()).unwrap().engine.end_spec(), *e.end_spec());
        let hours = format!("{TEXT}[end]\nhours = 6\n");
        assert_eq!(load(&hours, &base()).unwrap().engine.end_spec().at, Some(Tick(100 * 6 * 3600)));
        for bad in ["at = \"2027-02-15T10:00:00Z\"", "hours = 6\nat = \"2027-02-16T03:30:00Z\"", "objectives = \"vert\"", "attrition_pct = 120", "quiet_hours = 0"] {
            assert!(load(&format!("{TEXT}[end]\n{bad}\n"), &base()).is_err(), "{bad}");
        }
        // No [end]: nothing set (the application adds its safety end).
        assert!(load(TEXT, &base()).unwrap().engine.end_spec().is_empty());
    }

    #[test]
    fn ai_sides() {
        let text = format!("{TEXT}[[ai]]\nside = \"red\"\ndoctrine = \"russie\"\nprofile = \"agressif\"\n");
        let e = load(&text, &base()).unwrap().engine;
        assert_eq!(e.ai_sides(), vec![1]);
        let bad = format!("{TEXT}[[ai]]\nside = \"red\"\ndoctrine = \"martienne\"\n");
        assert!(load(&bad, &base()).err().unwrap().contains("unknown doctrine"));
    }

    /// Point 26.12: the air logistics kinds and keys the editor writes come back unchanged.
    #[test]
    fn air_logistics_keys_round_trip_through_the_editor_form() {
        let text = format!("{TEXT}[[mission]]\nside = \"blue\"\nname = \"AEW\"\nkind = \"guet-aerien\"\nzone = {{ lat = 55.0, lon = 18.0, radius_km = 30 }}\nalt = 9000\ncontinuous = true\n\n\
            [[mission]]\nside = \"blue\"\nname = \"AAR\"\nkind = \"ravitailleur\"\nzone = {{ lat = 55.5, lon = 18.0, radius_km = 20 }}\nalt = 8000\nrefuel = false\nauto_loadout = false\nloadout = \"cap\"\n\n\
            [[air_logistics]]\nside = \"red\"\nrelief = true\naar = false\n");
        let f = parse(&text).unwrap();
        let once = to_toml(&f).unwrap();
        assert_eq!(once, to_toml(&parse(&once).unwrap()).unwrap());
        let back = parse(&once).unwrap();
        let m: Vec<_> = back.mission.iter().map(|m| (m.kind.as_str(), m.auto_loadout, m.continuous, m.refuel, m.loadout.as_deref())).collect();
        assert_eq!(m, [("guet-aerien", None, Some(true), None, None), ("ravitailleur", Some(false), None, Some(false), Some("cap"))]);
        let al: Vec<_> = back.air_logistics.iter().map(|a| (a.side.as_str(), a.loadout, a.relief, a.aar)).collect();
        assert_eq!(al, [("red", None, Some(true), Some(false))]);
    }

    #[test]
    fn p39_ammo_economy_loads_and_round_trips() {
        let text = format!("{TEXT}[[ammo_economy]]\nside = \"red\"\non = true\n\n[[ammo_economy]]\nside = \"red\"\nunit = \"Sokol 2\"\non = false\n");
        let text = to_toml(&parse(&text).unwrap()).unwrap();
        let mut loaded = load(&text, &base()).unwrap();
        let ids = ["Sokol 1", "Sokol 2"].map(|name| UnitId(*loaded.names.iter().find(|(_, n)| *n == name).unwrap().0));
        loaded.engine.run_until(Tick(10));
        assert!(loaded.engine.ammo_economy().on(1, ids[0]));
        assert!(!loaded.engine.ammo_economy().on(1, ids[1]));
        assert!(load(&text.replace("Sokol 2", "Unknown"), &base()).is_err());
    }

    /// Point 27.25: the names of the doctrines are accepted for the side's and the mission's keys
    /// (written back under the scenario's own names).
    #[test]
    fn doctrine_names_are_accepted_for_air_logistics_and_tactics() {
        let text = format!("{TEXT}[[mission]]\nside = \"blue\"\nname = \"AEW\"\nkind = \"guet-aerien\"\nzone = {{ lat = 55.0, lon = 18.0, radius_km = 30 }}\nalt = 9000\nrelief = true\naar = false\n\n\
            [[air_logistics]]\nside = \"red\"\nauto_loadout = false\ncontinuous_cap = true\nair_refuel = false\n\n\
            [[air_tactics]]\nside = \"red\"\nemcon_threat = false\nattack_profile = true\n");
        let f = parse(&text).unwrap();
        assert_eq!((f.mission[0].continuous, f.mission[0].refuel), (Some(true), Some(false)));
        let a = &f.air_logistics[0];
        assert_eq!((a.loadout, a.relief, a.aar), (Some(false), Some(true), Some(false)));
        assert_eq!((f.air_tactics[0].emcon, f.air_tactics[0].profile), (Some(false), Some(true)));
        let once = to_toml(&f).unwrap();
        assert!(once.contains("relief = true") && once.contains("emcon = false") && !once.contains("emcon_threat"), "{once}");
        assert!(load(&text, &base()).is_ok());
    }

    #[test]
    fn scenario_files_round_trip_through_the_editor_form() {
        for text in [include_str!("../../../data/scenarios/ia-kaliningrad.toml"), include_str!("../../../data/scenarios/raid-baltique.toml"),
                     include_str!("../../../data/scenarios/crepuscule-baltique.toml"), include_str!("../../../data/scenarios/reseaux-baltique.toml"),
                     include_str!("../../../data/scenarios/suwalki-bataillon.toml"), include_str!("../../../data/scenarios/frappe-mixte.toml"),
                     include_str!("../../../data/scenarios/frappe-antinavire.toml"), include_str!("../../../data/scenarios/groupe-aeronaval.toml")] {
            let once = to_toml(&parse(text).unwrap()).unwrap();
            let twice = to_toml(&parse(&once).unwrap()).unwrap();
            assert_eq!(once, twice);
            let (a, b) = (summary(text).unwrap(), summary(&once).unwrap());
            assert_eq!((a.name, a.units, a.formations, a.objectives.len(), a.ai.len()), (b.name, b.units, b.formations, b.objectives.len(), b.ai.len()));
        }
    }

    #[test]
    fn summary_of_the_ai_scenario() {
        let s = summary(include_str!("../../../data/scenarios/ia-kaliningrad.toml")).unwrap();
        assert_eq!(s.name, "L'IA à Kaliningrad");
        assert_eq!(s.ai.len(), 1);
        assert_eq!(s.ai[0].0, 1);
        assert!(s.objectives.iter().filter(|o| o.0 == 1).count() >= 3);
        assert!(s.start > 1.8e9 && s.weather.is_some() && s.units[1] > 0);
        assert!(summary("[scenario]\nname = \"x\"\n").is_err());
    }

    #[test]
    fn objectives_and_missions() {
        let text = format!("{TEXT}[[objective]]\nside = \"red\"\nname = \"Tenir Kaliningrad\"\nkind = \"tenir\"\nzone = {{ lat = 54.7, lon = 20.5, radius_km = 20 }}\nvalue = 10\n\n[[objective]]\nside = \"red\"\nname = \"Durer\"\nkind = \"durer\"\nuntil_min = 120\nphase = 2\n\n[[mission]]\nside = \"red\"\nname = \"CAP\"\nkind = \"patrouille-aerienne\"\nzone = {{ lat = 54.9, lon = 20.0, radius_km = 40 }}\nunits = [\"Sokol 1\"]\n\n[[mission]]\nside = \"red\"\nname = \"Escorte\"\nkind = \"escorte\"\nlead = \"CAP\"\nunits = [\"Sokol 2\"]\n");
        let mut e = load(&text, &base()).unwrap().engine;
        assert_eq!(e.objectives().len(), 2);
        assert_eq!(e.objectives()[1].kind, storm_core::engine::missions::ObjectiveKind::Endure { until: Tick(100 * 7200) });
        assert_eq!(e.missions().len(), 2);
        e.step(); e.step();
        assert_eq!(e.mission_of(UnitId(1)), Some(1 << 24 | 1));
        assert_eq!(e.mission_of(UnitId(2)), Some(1 << 24 | 2));
        let bad = text.replace("lead = \"CAP\"", "lead = \"Nope\"");
        assert!(load(&bad, &base()).err().unwrap().contains("lead must name"));
    }

    /// TA-07 (P 24/12/2026): "interdire" with `allowed` holds while at most that many enemy units
    /// stand in the zone; `allowed` is refused on another kind.
    #[test]
    fn deny_objectives_take_a_tolerance() {
        use storm_core::engine::missions::{ObjectiveKind, Status};
        let obj = |allowed: &str| format!("{TEXT}[[objective]]\nside = \"blue\"\nname = \"Home\"\nkind = \"interdire\"\nzone = {{ lat = 54.7, lon = 20.4, radius_km = 5 }}\n{allowed}");
        let e = load(&obj(""), &base()).unwrap().engine;
        assert!(matches!(e.objectives()[0].kind, ObjectiveKind::Deny { .. }));
        assert_eq!(e.objective_status(&e.objectives()[0]), Status::Pending);
        let e = load(&obj("allowed = 1\n"), &base()).unwrap().engine;
        assert!(matches!(e.objectives()[0].kind, ObjectiveKind::DenyAtMost { allowed: 1, .. }));
        assert_eq!(e.objective_status(&e.objectives()[0]), Status::Pending, "two Sokol at home");
        let e = load(&obj("allowed = 5\n"), &base()).unwrap().engine;
        assert_eq!(e.objective_status(&e.objectives()[0]), Status::Achieved);
        let bad = obj("allowed = 2\n").replace("kind = \"interdire\"", "kind = \"tenir\"");
        assert!(load(&bad, &base()).err().is_some_and(|m| m.contains("allowed")));
    }

    #[test]
    fn neutralise_objectives_are_read() {
        use storm_core::engine::missions::ObjectiveKind;
        let obj = |name: &str, kind: &str, platforms: &str| format!("[[objective]]\nside = \"blue\"\nname = \"{name}\"\nkind = \"{kind}\"\nzone = {{ lat = 54.7, lon = 20.5, radius_km = 20 }}\n{platforms}value = 5\n\n");
        let text = format!("{TEXT}{}{}{}", obj("Sites", "neutraliser", "platforms = [\"dbs:aircraft:1\"]\n"), obj("Any", "neutralize", ""), obj("Also", "neutralise", ""));
        let e = load(&text, &base()).unwrap().engine;
        assert_eq!(e.objectives().len(), 3);
        let ObjectiveKind::Neutralize { zone, platforms } = &e.objectives()[0].kind else { panic!("{:?}", e.objectives()[0].kind) };
        assert_eq!(platforms.len(), 1);
        assert!((zone.radius - 20_000.0).abs() < 1e-6);
        assert_eq!(e.objectives()[1].kind, ObjectiveKind::Neutralize { zone: *zone, platforms: vec![] });
        assert!(matches!(e.objectives()[2].kind, ObjectiveKind::Neutralize { .. }));
        let bad = text.replace("platforms = [\"dbs:aircraft:1\"]", "platforms = [\"nope\"]");
        assert!(load(&bad, &base()).err().unwrap().contains("no platform \"nope\""));
        let nozone = format!("{TEXT}[[objective]]\nside = \"blue\"\nname = \"X\"\nkind = \"neutraliser\"\n");
        assert!(load(&nozone, &base()).err().unwrap().contains("zone needed"));
    }

    #[test]
    fn errors_are_explicit() {
        let bad = TEXT.replace("dbs:aircraft:1", "nope");
        assert!(load(&bad, &base()).err().unwrap().contains("no platform"));
        assert!(parse_utc("2027-02-15 15:30").is_err());
        let bat = format!("{TEXT}[[battery]]\nname = \"1st\"\ncp = \"Late\"\nmembers = [\"Sokol 1\", \"Sokol 2\"]\n");
        let l = load(&bat, &base()).unwrap();
        assert_eq!(l.engine.batteries()[0].members, vec![UnitId(1), UnitId(2)]);
        assert_eq!(l.engine.batteries()[0].cp, Some(UnitId(3)));
        assert!(load(&bat.replace("Sokol 2\"]", "Sokol 9\"]"), &base()).err().unwrap().contains("no unit named"));
    }

    /// Requirement F-132: a minimal scenario with one event of each trigger and action.
    const EVENTS: &str = r#"
[[unit]]
name = "Reserve"
platform = "dbs:aircraft:1"
side = "blue"
lat = 54.0
lon = 15.0
alt_m = 6000
goto = [54.5, 15.0]

[[objective]]
side = "red"
name = "Endure"
kind = "durer"
until_min = 1

[[mission]]
side = "red"
name = "CAP"
kind = "patrouille-aerienne"
zone = { lat = 54.9, lon = 20.0, radius_km = 40 }
units = ["Sokol 1"]

[[mission]]
side = "red"
name = "CAP2"
kind = "patrouille-aerienne"
zone = { lat = 54.9, lon = 20.0, radius_km = 40 }
units = ["Sokol 2"]

[[event]]
name = "Start"
trigger = { type = "time", after_min = 1 }
message = { en = "Reinforcements", fr = "Renforts" }
reinforce = ["Reserve"]
activate = ["CAP"]
cancel = ["CAP2"]
roe = { side = "red", level = "libres" }

[[event]]
name = "At home"
trigger = { type = "zone_entered", side = "red", zone = { lat = 54.7, lon = 20.4, radius_km = 20 } }
message = { fr = "Au nid" }

[[event]]
name = "Held"
trigger = { type = "objective", objective = "Endure", outcome = "atteint" }
message = { en = "Endured" }

[[event]]
name = "Losses"
trigger = { type = "side_losses", side = "blue", count = 1, domains = ["air"] }
end = "red"

[[event]]
name = "Lost"
trigger = { type = "units_lost", units = ["Sokol"], count = 1 }
end = "blue"

[[event]]
name = "Late end"
trigger = { type = "time", at = "2027-02-15T15:40:00Z" }
end = "draw"

[[event.condition]]
type = "heure"
after_min = 5
"#;

    #[test]
    fn a_time_trigger_with_jitter_moves_within_its_range_and_follows_the_seed() {
        use storm_core::engine::events::Cond;
        let ev = "\n[[event]]\nname = \"Wave\"\ntrigger = { type = \"time\", after_min = 60, jitter_min = 15 }\nmessage = { en = \"Wave\" }\n";
        let at = |seed: u64| {
            let l = load_seeded(&format!("{TEXT}{ev}"), &base(), LoadOptions::default(), Some(seed)).unwrap();
            match l.engine.scenario_events().events[0].trigger { Cond::Time { at } => at.0, ref c => panic!("{c:?}") }
        };
        let ticks: Vec<u64> = (1..=8).map(at).collect();
        assert!(ticks.iter().all(|&t| (45 * 6000..=75 * 6000).contains(&t)), "{ticks:?}");
        assert!(ticks.iter().any(|&t| t != ticks[0]), "the offset changes with the seed: {ticks:?}");
        assert_eq!(at(3), at(3), "the same seed gives the same time");
        let bad = format!("{TEXT}\n[[event]]\nname = \"W\"\ntrigger = {{ type = \"time\", after_min = 60, jitter_min = -1 }}\nend = \"red\"\n");
        assert!(load(&bad, &base()).err().is_some_and(|m| m.contains("jitter_min")));
    }

    #[test]
    fn scenario_events_load_and_fire() {
        use storm_core::engine::events::{Cond, Decided, EventEnd};
        use storm_core::engine::missions::MissionState;
        let text = format!("{TEXT}{EVENTS}");
        let l = load(&text, &base()).unwrap();
        let mut e = l.engine;
        let reserve = l.names.iter().find(|(_, n)| n.as_str() == "Reserve").map(|(id, _)| UnitId(*id)).unwrap();
        let s = e.scenario_events();
        assert_eq!(s.events.len(), 6);
        assert_eq!(s.events[0].trigger, Cond::Time { at: Tick(100 * 60) });
        assert!(matches!(s.events[1].trigger, Cond::InZone { side: 1, count: 1, domains: 0, polygon: None, .. }));
        assert_eq!(s.events[2].trigger, Cond::Objective { id: 1, on: Decided::Achieved });
        assert_eq!(s.events[3].trigger, Cond::SideLosses { side: 0, count: 1, domains: storm_core::engine::sense::AIR });
        assert!(matches!(&s.events[4].trigger, Cond::UnitsLost { units, count: 1 } if units.len() == 2));
        assert_eq!(s.events[5].trigger, Cond::Time { at: Tick(100 * 600) });
        assert_eq!(s.events[5].conditions, vec![Cond::Time { at: Tick(100 * 300) }]);
        assert_eq!(s.events[5].actions.end, Some(EventEnd::Draw));
        // A message in one language serves for both.
        assert_eq!((s.events[1].actions.message_en.as_str(), s.events[1].actions.message_fr.as_str()), ("Au nid", "Au nid"));
        // The reinforcement is held out of the world, the activated mission waits.
        assert!(e.unit(reserve).is_none());
        let cap = e.missions().values().find(|m| m.name == "CAP").unwrap().id;
        let cap2 = e.missions().values().find(|m| m.name == "CAP2").unwrap().id;
        e.run_until(Tick(100 * 30));
        assert_eq!(e.missions()[&cap].state, MissionState::Waiting);
        assert_eq!(e.missions()[&cap2].state, MissionState::Active);
        assert!(e.unit(reserve).is_none());
        // Red aircraft wait at their base inside the zone: that event fired at the first second.
        assert!(e.scenario_events().events[1].fired.is_some());
        e.run_until(Tick(100 * 70));
        let s = e.scenario_events();
        assert!(s.events[0].fired.is_some() && s.events[2].fired.is_some());
        assert!(s.events[3].fired.is_none() && s.events[4].fired.is_none() && s.events[5].fired.is_none());
        assert_eq!(e.missions()[&cap].state, MissionState::Active);
        assert_eq!(e.missions()[&cap2].state, MissionState::Cancelled);
        let u = e.unit(reserve).expect("brought in");
        assert!(matches!(u.task, storm_core::engine::Task::Goto { .. }), "{:?}", u.task);
        assert!(e.ended().is_none());
        // The journal says it in both languages, in the order of the firings.
        let fr: Vec<String> = crate::log::event_lines(&e, crate::i18n::Lang::Fr).into_iter().map(|l| l.text).collect();
        assert_eq!(fr, ["Événement « At home » : Au nid", "Événement « Start » : Renforts", "Événement « Held » : Endured"]);
        let en = crate::log::event_lines(&e, crate::i18n::Lang::En);
        assert_eq!(en[1].text, "Event “Start”: Reinforcements");
        assert_eq!(crate::log::activated_by(&e, cap).as_deref(), Some("Start"));
        // Ten minutes: the time and its condition hold, the scenario ends on a draw.
        e.run_until(Tick(100 * 605));
        assert_eq!(e.ended().map(|r| r.reason), Some(storm_core::engine::ends::EndReason::Event { winner: None }));
    }

    #[test]
    fn scenario_events_round_trip_through_the_editor() {
        let text = format!("{TEXT}{EVENTS}");
        let once = to_toml(&parse(&text).unwrap()).unwrap();
        assert_eq!(once, to_toml(&parse(&once).unwrap()).unwrap());
        let a = load(&text, &base()).unwrap().engine;
        let b = load(&once, &base()).unwrap().engine;
        assert_eq!(a.scenario_events(), b.scenario_events());
        assert_eq!(a.fingerprint(), b.fingerprint());
        // Without events, nothing is set and the scenario is the one of before.
        let plain = load(TEXT, &base()).unwrap().engine;
        assert!(plain.scenario_events().is_empty());
    }

    #[test]
    fn scenario_event_errors_are_explicit() {
        let ev = |body: &str| format!("{TEXT}{EVENTS}[[event]]\nname = \"Bad\"\n{body}\n");
        for (body, want) in [
            ("trigger = { type = \"time\", after_min = 1 }", "no action"),
            ("trigger = { type = \"jamais\" }\nend = \"red\"", "unknown type"),
            ("trigger = { type = \"time\" }\nend = \"red\"", "needs at or after_min"),
            ("trigger = { type = \"time\", after_min = 1, at = \"2027-02-15T16:00:00Z\" }\nend = \"red\"", "not both"),
            ("trigger = { type = \"time\", at = \"2027-02-15T10:00:00Z\" }\nend = \"red\"", "before the start"),
            ("trigger = { type = \"units_lost\", units = [\"Nobody\"] }\nend = \"red\"", "no unit line"),
            ("trigger = { type = \"units_lost\", units = [\"Late\"], count = 3 }\nend = \"red\"", "above the 1 units"),
            ("trigger = { type = \"side_losses\" }\nend = \"red\"", "side needed"),
            ("trigger = { type = \"zone_entered\", side = \"red\" }\nend = \"red\"", "zone needed"),
            ("trigger = { type = \"objective\", objective = \"Nope\" }\nend = \"red\"", "no objective named"),
            ("trigger = { type = \"objective\", objective = \"Endure\", outcome = \"bof\" }\nend = \"red\"", "unknown outcome"),
            ("trigger = { type = \"time\", after_min = 1 }\nactivate = [\"Nope\"]", "no mission named"),
            ("trigger = { type = \"time\", after_min = 1 }\nactivate = [\"CAP\"]", "activated by another event"),
            ("trigger = { type = \"time\", after_min = 1 }\nreinforce = [\"Reserve\"]", "brought in by another event"),
            ("trigger = { type = \"time\", after_min = 1 }\nroe = { side = \"red\", level = \"molles\" }", "unknown roe"),
            ("trigger = { type = \"time\", after_min = 1 }\nend = \"vert\"", "end \"vert\""),
            ("trigger = { type = \"time\", after_min = 1 }\nmessage = {}", "needs en or fr"),
            ("trigger = { type = \"time\", after_min = 1 }\nend = \"red\"\n[[event.condition]]\ntype = \"pertes\"", "condition: side needed"),
        ] {
            let err = load(&ev(body), &base()).err().unwrap_or_default();
            assert!(err.contains(want), "{body}: {err}");
        }
        let twice = format!("{TEXT}{EVENTS}[[event]]\nname = \"Start\"\ntrigger = {{ type = \"time\", after_min = 2 }}\nend = \"red\"\n");
        assert!(load(&twice, &base()).err().unwrap().contains("name given to another event"));
    }
}
