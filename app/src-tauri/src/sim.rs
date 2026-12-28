//! Engine ↔ interface bridge (lot P2.7, ADR-09).
//!
//! The engine runs in the application process, on its own thread. The shell (this file) is the
//! only place that reads the wall clock: it paces the engine through `TimeControl`, which turns
//! elapsed wall time into a number of ticks; the simulation itself only sees ticks.
//!
//! * Engine → UI: a binary frame on a Tauri channel, 20 times per second (format below).
//! * UI → engine: typed commands (`sim_control`, `sim_order`), queued to the engine thread and
//!   submitted to the engine, which applies them at its next tick and journals them.
//! * Reads (`sim_env`, `sim_unit`): a closure run by the engine thread between two ticks.
//!
//! Scenario (lot P3.10): `STORM_SCENARIO` = path of a TOML scenario, or `reference` for the
//! 2000-unit benchmark scenario, `crepuscule` for the lot P3 scenario, `raid` for the naval raid of
//! lot P5, `reseaux` for lot P7, `ia` for the AI of lot P8; by default the battalion engagement of
//! lot P6, built into the executable.
//!
//! Frame (little-endian): magic "STRM" | version u32 | frame u32 | tick u64 | paused u8 |
//! level u8 | downgraded u8 | reserved u8 | achieved f32 (simulated s per wall s) |
//! last order seq u32 | step time f32 (ms per frame) | units u32, then per unit (24 bytes):
//! id u32 | side u8 | alive u8 | heading u16 (0.01°) | lat f32 (°) | lon f32 (°) | alt f32 (m) | speed f32 (m/s).
//! Version 2 (lot P4.10): the units are those of the player's side only, or every unit in
//! "God eyes" (`reserved` byte of the header = 1); then contacts u32, and per contact (36 bytes):
//! contact u32 | platform u32 (index in the base once identified, else u32::MAX) | domain u8 |
//! class u8 (0 detected, 1 classified, 2 identified) | sensors u8 (bits) | 0 u8 | lat f32 | lon f32 |
//! alt f32 | speed f32 | heading u16 (0.01°) | age u16 (s) | error f32 (m).
//! Version 3 (lot P4.10): the fourth flag byte is 1 for a contact without a position (bearings
//! only; bit 1 since lot P10.109: hostile by IFF), and each contact carries 16 more bytes (52 in all): the last bearing's observer lat f32
//! and lon f32 (°), the bearing f32 (°) and the length f32 (m) of the line to draw; zeros when
//! the contact has no bearing.
//! Version 4 (lot P5.10): then munitions u32, and per munition (24 bytes): id u32 | side u8 |
//! kind u8 (0 missile, 1 gun, 2 rocket, 3 bomb, 4 torpedo, 5 decoy, 6 other) | 0 u8 | 0 u8 |
//! lat f32 | lon f32 | alt f32 | heading u16 (0.01°) | 0 u16. The player sees his own munitions
//! and those his radars hold; God eyes shows them all.
//! Version 5 (lot P10.108 bis, hover over a munition): 32 bytes per munition. Bytes 6–7 hold the
//! weapon model (index in the base + 1; 0 when the player has not identified it: someone else's
//! munition outside God eyes), bytes 22–23 the speed (m/s), then shooter u32 (unit id,
//! u32::MAX if not shown) and target u32 (contact number of the player's picture, `AIM_POINT`
//! for a point or a search zone, 0 otherwise or not shown).
//! Version 6 (bearing sector, 22/12/2026): then bearings u32, and per bearing (28 bytes) of a
//! contact without a position, its last one and up to three older ones at least a minute apart:
//! contact u32 | observer lat f32 | lon f32 (°) | bearing f32 (°) | standard deviation f32 (°) |
//! length f32 (m) of the sector to draw | age u16 (s) | 0 u16.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use storm_core::engine::clock::{Level, TimeControl, LEVELS};
use storm_core::engine::{Command, Engine, Motion, Task, UnitId};
use storm_core::math::DEG;
use storm_core::time::TICK_S;
use storm_data::Base;

use crate::ui::{lang, t};
use tauri::ipc::{Channel, InvokeResponseBody};

pub const UNITS: usize = 2000;
const SEED: u64 = 0x5702_2026;
const FRAME: Duration = Duration::from_millis(16);
const PUBLISH: Duration = Duration::from_millis(50);
/// Work budget per frame: beyond it the frame counts as "behind" (TimeControl lowers the level).
const BUDGET: Duration = Duration::from_millis(12);
pub const FRAME_VERSION: u32 = 6;
/// Bytes per bearing of frame version 6.
pub const BEARING_BYTES: usize = 28;
pub const MUNITION_BYTES: usize = 32;
/// Target of a munition aimed at a point or a search zone (frame version 5).
pub const AIM_POINT: u32 = u32::MAX - 1;
pub const CONTACT_BYTES: usize = 52;
/// Side of the player (blue).
pub const PLAYER_SIDE: u8 = 0;
pub const UNIT_BYTES: usize = 24;
pub const HEADER_BYTES: usize = 40;

/// Wall clock of the shell (pacing only; the engine never sees it).
#[allow(clippy::disallowed_methods)]
pub(crate) fn wall() -> Instant {
    Instant::now()
}

enum Ctl {
    Subscribe(Channel<InvokeResponseBody>),
    Pause(bool),
    Level(usize),
    Order(u32, Command),
    /// Snapshot of the current state (always taken between two ticks).
    Save(Sender<(Vec<u8>, u64)>),
    /// Replace the running engine (loaded save); the simulation is paused. With the initial image
    /// of the simulation when the save carries one (format 54), else the new engine is its own start.
    Replace(Box<Engine>, Option<Vec<u8>>),
    /// Lot V0d (F-05, F-141): what the replay needs, taken between two ticks (the initial image,
    /// the journal of orders, the present tick, the land and roads of the run).
    ReplaySource(Sender<crate::replay::Source>),
    /// God eyes: show the truth (every unit) instead of the player's picture only.
    GodEyes(bool),
    /// Read the engine state between two ticks (unit card, environment); while paused, with the
    /// orders just given already applied (`shown`).
    Inspect(Box<dyn FnOnce(&Engine) + Send>),
    /// Point 7.7: change the engine between two ticks outside the order journal; the state is
    /// published at once. Registry 26.32: the delegation is a journaled order now; kept unused.
    #[allow(dead_code)]
    Mutate(Box<dyn FnOnce(&mut Engine) + Send>),
}

/// Scenarios built into the application (lot P9.8) and equipment base built into the executable
/// (lot P10.8): shared with STORM Editor (lot P18.1). The default scenario is the battalion
/// engagement of lot P6; the others stay available with `STORM_SCENARIO=<id>`.
pub(crate) use storm_app_common::{BASE_OSINT, BUILTIN};

#[derive(Clone, serde::Serialize)]
pub struct UnitMeta {
    id: u32,
    side: u8,
    /// Call sign from the scenario, else the platform name.
    name: String,
    platform: String,
    /// Engine key of the platform, for its picture (lot P10.107).
    platform_key: String,
    domain: String,
    sidc: String,
}

#[derive(Clone, serde::Serialize)]
pub struct SimInfo {
    ok: bool,
    /// Point 25.6: what the scenario's load corrected rather than refused (engine messages
    /// `@key|arg…`, shown when the game starts).
    warnings: Vec<String>,
    message: String,
    base: String,
    /// Platforms, sensors and weapons of the equipment base (About box, lot P10.10).
    base_counts: [usize; 3],
    seed: u64,
    levels: Vec<String>,
    units: Vec<UnitMeta>,
    /// Scenario title and start (Unix seconds, UTC) of the simulated clock.
    scenario: String,
    start: f64,
    /// Platforms of the scenario by base index: name, domain, hostile and friendly symbol codes
    /// (to draw an identified contact).
    platforms: BTreeMap<u32, PlatformMeta>,
    /// Formations (lot P6.10): drawn as one symbol of the higher unit when zoomed out.
    formations: Vec<FormationMeta>,
    /// Names of the weapon models by base index (lot P10.108 bis: hover over a munition).
    weapons: Vec<String>,
}

#[derive(Clone, serde::Serialize)]
pub struct FormationMeta { id: u32, name: String, side: u8, units: Vec<u32>, sidc: String, echelon: String,
    /// Lot V0d (F-24): medium of the group (0 air, 1 sea, 2 land), shape on the way of a group of
    /// ships or aircraft (0 abreast, 1 column, 2 wedge), formed during the simulation.
    medium: u8, style: u8, formed: bool }

/// Symbol of a formation (APP-6 unit, MIL-STD-2525C letters): armour when tanks make most of it,
/// mechanised infantry when carriers do, air defence for SAM vehicles, else a ground unit; the
/// echelon from its size (up to 5 vehicles a platoon, 20 a company, beyond a battalion).
fn formation_metas(base: &Base, engine: &Engine) -> Vec<FormationMeta> {
    use storm_core::engine::combat::VClass;
    // Lot V0d: a dissolved group (empty list) is not shown; its number stays.
    engine.formations().iter().enumerate().filter(|(_, f)| !f.units.is_empty()).map(|(i, f)| {
        let units: Vec<u32> = f.units.iter().map(|u| u.0).collect();
        let side = f.units.first().and_then(|id| engine.unit(*id)).map_or(0, |u| u.side);
        let (mut tank, mut carrier, mut sam) = (0, 0, 0);
        for id in &f.units {
            let Some(u) = engine.unit(*id) else { continue };
            let p = &base.platforms[u.platform as usize];
            if p.class.contains("SAM") || p.class.contains("AA") { sam += 1; continue; }
            match storm_scenario::ground::vclass(p) { VClass::Tank { .. } => tank += 1, VClass::Carrier => carrier += 1, VClass::Light => {} }
        }
        let n = f.units.len();
        let function = if 2 * tank > n { "UCA---" } else if 2 * carrier > n { "UCIZ--" } else if 2 * sam > n { "UCD---" } else { "UC----" };
        let (ech, echelon) = if n <= 5 { ('D', "echelon.platoon") } else if n <= 20 { ('E', "echelon.company") } else { ('F', "echelon.battalion") };
        let medium = f.units.first().and_then(|id| engine.unit(*id)).and_then(|u| storm_core::engine::groups::medium(u.motion)).unwrap_or(2);
        // Lot V0d: a group of aircraft or ships is drawn as an air or surface track.
        let sidc = match medium { 0 => format!("S{}AP------", affiliation(side)), 1 => format!("S{}SP------", affiliation(side)), _ => format!("S{}GP{function}-{ech}---", affiliation(side)) };
        FormationMeta { id: i as u32, name: f.name.clone(), side, units, sidc, echelon: echelon.into(), medium, style: engine.group_style(i as u32),
            formed: engine.group_ops().formed.contains_key(&(i as u32)) }
    }).collect()
}

#[derive(Clone, serde::Serialize)]
pub struct PlatformMeta { name: String, domain: String, sidc_hostile: String, sidc_friend: String, key: String }

/// Names of the weapon models loaded by the engine, by index.
fn weapon_names(engine: &Engine) -> Vec<String> {
    (0u32..).map_while(|i| engine.weapon_model(i).map(|w| w.name.clone())).collect()
}

fn platform_metas(base: &Base, engine: &Engine) -> BTreeMap<u32, PlatformMeta> {
    // The units held in reserve by the scenario's events too (registry 46.8: the tutorial's MiG-31,
    // brought in by an event, had no platform on the map: no name, no card once identified).
    let reserve = engine.scenario_events().reserve.iter().map(|h| &h.unit);
    engine.units().iter().chain(reserve).map(|u| {
        let p = &base.platforms[u.platform as usize];
        (u.platform, PlatformMeta { name: p.name.clone(), domain: format!("{:?}", p.domain), sidc_hostile: storm_data::app6::sidc(p, true), sidc_friend: storm_data::app6::sidc(p, false), key: p.key.clone() })
    }).collect()
}

pub struct Sim {
    tx: Mutex<Option<Sender<Ctl>>>,
    info: Mutex<SimInfo>,
    base: Option<Arc<Base>>,
    land: Option<Arc<storm_geo::land::GeoLand>>,
    /// Road network of the theatre (lot P6.2), when the geographic folder holds it.
    roads: Option<Arc<storm_core::roads::RoadNet>>,
    /// Call signs of the scenario's units (kept for saves of the same scenario).
    names: Mutex<BTreeMap<u32, String>>,
    /// Point 7.7: nation of each unit of the scenario (allies commanded by the AI).
    nations: Mutex<BTreeMap<u32, String>>,
    /// Running scenario (lot P9.8): id and TOML text, for the briefing and the debriefing.
    current: Mutex<(String, String)>,
    /// Ocean climatology (sound speed, temperature), opened on first use.
    ocean: Mutex<Option<storm_geo::ocean::Oceans>>,
}

fn metas(base: &Base, engine: &Engine, names: &BTreeMap<u32, String>) -> Vec<UnitMeta> {
    engine.units().iter().map(|u| {
        let p = &base.platforms[u.platform as usize];
        let name = names.get(&u.id.0).cloned().unwrap_or_else(|| p.name.clone());
        UnitMeta { id: u.id.0, side: u.side, name, platform: p.name.clone(), platform_key: p.key.clone(), domain: format!("{:?}", p.domain), sidc: unit_sidc(p, u.side) }
    }).collect()
}


/// English texts of the built-in scenarios (lot ML1.5), by id: `data/scenarios/i18n/<file>`.
pub(crate) const BUILTIN_TEXTS: [(&str, &str); 14] = [
    ("suwalki", include_str!("../../../data/scenarios/i18n/suwalki-bataillon.toml")),
    ("ia", include_str!("../../../data/scenarios/i18n/ia-kaliningrad.toml")),
    ("raid", include_str!("../../../data/scenarios/i18n/raid-baltique.toml")),
    ("crepuscule", include_str!("../../../data/scenarios/i18n/crepuscule-baltique.toml")),
    ("reseaux", include_str!("../../../data/scenarios/i18n/reseaux-baltique.toml")),
    ("frappe-mixte", include_str!("../../../data/scenarios/i18n/frappe-mixte.toml")),
    ("frappe-antinavire", include_str!("../../../data/scenarios/i18n/frappe-antinavire.toml")),
    ("groupe-aeronaval", include_str!("../../../data/scenarios/i18n/groupe-aeronaval.toml")),
    ("test-ia-contre-ia", include_str!("../../../data/scenarios/i18n/test-ia-contre-ia.toml")),
    ("tempete-baltique", include_str!("../../../data/scenarios/i18n/tempete-baltique.toml")),
    ("espace-baltique", include_str!("../../../data/scenarios/i18n/espace-baltique.toml")),
    ("crise-baltique", include_str!("../../../data/scenarios/i18n/crise-baltique.toml")),
    ("raid-sebastopol", include_str!("../../../data/scenarios/i18n/raid-sebastopol.toml")),
    ("tuto-ta-01-police-du-ciel", include_str!("../../../data/scenarios/i18n/tuto-ta-01-police-du-ciel.toml")),
];

/// Translations of a scenario's texts (lot ML1.5): built in, or `i18n/<file>` beside a scenario
/// file of the player's folder. None when there is no such file or it cannot be read.
fn scenario_texts(id: &str) -> Option<BTreeMap<String, BTreeMap<String, String>>> {
    let text = match BUILTIN_TEXTS.iter().find(|(k, _)| *k == id) {
        Some((_, t)) => (*t).to_string(),
        None => {
            let p = PathBuf::from(id);
            std::fs::read_to_string(p.parent()?.join("i18n").join(p.file_name()?)).ok()?
        }
    };
    crate::names::parse_scenario_texts(&text).inspect_err(|e| crate::diag::log("error", &format!("scenario texts {id}: {e}"))).ok()
}

/// A scenario's summary in the language of the interface (scenario list, briefing).
fn localized_summary(mut s: storm_scenario::file::Summary, texts: Option<&BTreeMap<String, BTreeMap<String, String>>>) -> storm_scenario::file::Summary {
    let lang = crate::ui::lang().code();
    let tr = |x: &str| texts.and_then(|t| t.get(x)).and_then(|m| m.get(lang)).cloned().unwrap_or_else(|| x.to_string());
    s.name = tr(&s.name);
    s.description = tr(&s.description);
    for o in &mut s.objectives { o.1 = tr(&o.1); }
    s
}

/// A scenario ready to run: engine, title, call signs, id and TOML text (for the briefing).
struct Built { engine: Engine, title: String, names: BTreeMap<u32, String>, id: String, text: String, warnings: Vec<String>, nations: BTreeMap<u32, String> }

/// Builds a scenario: a built-in id, "reference", or the path of a TOML file.
fn build_scenario(base: &Base, id: &str, space: bool, geopolitics: bool, seed: Option<u64>) -> Result<Built, String> {
    if id == "reference" {
        let engine = storm_scenario::build(base, UNITS, seed.unwrap_or(SEED))?;
        return Ok(Built { engine, title: format!("{UNITS} units, reference scenario"), names: BTreeMap::new(), id: id.into(), text: String::new(), warnings: Vec::new(), nations: BTreeMap::new() });
    }
    let text = match BUILTIN.iter().find(|(k, _)| *k == id) {
        Some((_, t)) => (*t).to_string(),
        None => std::fs::read_to_string(id).map_err(|e| format!("{id}: {e}"))?,
    };
    // Lot V0d (F-172): a seed given at the launch replaces the scenario's (none: the scenario's).
    let mut l = storm_scenario::file::load_seeded(&text, base, storm_scenario::file::LoadOptions { space, geopolitics }, seed)?;
    // Point 25.6: what the load corrected rather than refused goes to the diagnostics log.
    for w in &l.warnings { crate::diag::log("warn", &format!("scenario {id}: {w}")); }
    add_loadout_templates(&mut l, base);
    crate::names::install_scenario(scenario_texts(id));
    Ok(Built { engine: l.engine, title: l.name, names: l.names, id: id.into(), text, warnings: l.warnings, nations: l.unit_nations })
}

/// Lot P18.2b: the loadout templates of the shared file (`Documents\STORM\gabarits-emports.toml`)
/// join the catalogs of the aircraft, for the player to order at a rearming; those that do not fit
/// (stores, payload) are left out and written to the diagnostics log.
fn add_loadout_templates(l: &mut storm_scenario::file::Loaded, base: &Base) {
    let p = storm_app_common::loadouts::path();
    let list = match storm_app_common::loadouts::read_at(&p) {
        Ok(v) => v,
        Err(e) => { crate::diag::log("warn", &format!("loadout templates: {e}")); return; }
    };
    if list.is_empty() { return; }
    let specs: Vec<(String, String, Vec<storm_scenario::file::StoreSpec>)> = list.into_iter().map(|t| (t.name, t.platform, t.stores)).collect();
    for n in storm_scenario::arms::add_loadout_templates(l, base, &specs) { crate::diag::log("warn", &format!("loadout {n}")); }
}

/// Lot P18.6: the scenario file given at launch (`storm-app --scenario <file>`, how STORM Editor's
/// « Play in STORM » starts STORM), played at start as a new simulation.
fn launched() -> Option<PathBuf> { storm_app_common::launch::scenario_arg(std::env::args()) }

/// Lot P18.6: the scenario file STORM was started on, if any (the page then skips the home screen
/// and opens the briefing).
#[tauri::command]
pub fn sim_launched() -> Option<String> { launched().map(|p| p.display().to_string()) }

/// Scenario at start-up: a file given at launch (`--scenario`, with space and geopolitics on, as a
/// new simulation by default), else `STORM_SCENARIO` (a built-in id, "reference" or a path), else
/// the default.
fn scenario(base: &Base) -> Result<Built, String> {
    if let Some(p) = launched() { return build_scenario(base, &p.display().to_string(), true, true, None); }
    let id = std::env::var("STORM_SCENARIO").unwrap_or_else(|_| BUILTIN[0].0.into());
    build_scenario(base, &id, false, true, None)
}

/// Folders of the player's scenarios and saves (`Documents\STORM\…`), shared with STORM Editor.
pub(crate) use storm_app_common::paths::{saves_dir, scenarios_dir};

/// Name of a road class (lot P6.2), or "off road".
fn road_fr(c: Option<storm_core::roads::RoadClass>) -> String {
    c.map_or_else(|| t("road.none", &[]), |c| t(road_name(c), &[]))
}

/// Equipment base (lot P10.8): shared with STORM Editor (`storm_app_common::paths::base_file`).
fn base_path() -> Option<PathBuf> { crate::paths::base_file() }

// ---- Loading screen (26/11/2026): what the engine is loading, for the map window ---------------
/// Step being loaded (dictionary key), its share of the whole (0–1), and the scenario's name.
#[derive(serde::Serialize, Clone, Default)]
pub struct LoadView { step: String, done: f32, ready: bool, scenario: String, error: String }

static LOAD: Mutex<Option<LoadView>> = Mutex::new(None);

/// A loading step begins: `done` is the share of the work done when it starts.
pub(crate) fn load_step(step: &str, done: f32) {
    if let Ok(mut l) = LOAD.lock() {
        let v = l.get_or_insert_with(LoadView::default);
        v.step = step.into();
        v.done = done;
        v.ready = done >= 1.0;
    }
    crate::diag::log("load", &format!("{step} ({:.0} %)", done * 100.0));
}
pub(crate) fn load_scenario(name: &str) { if let Ok(mut l) = LOAD.lock() { l.get_or_insert_with(LoadView::default).scenario = name.into(); } }
/// A new world starts loading (registry 48.19): the previous scenario's name and error are cleared,
/// so the loading screen never shows the name of the simulation being replaced.
pub(crate) fn load_reset() { if let Ok(mut l) = LOAD.lock() { let v = l.get_or_insert_with(LoadView::default); v.scenario.clear(); v.error.clear(); } }
pub(crate) fn load_error(e: &str) { if let Ok(mut l) = LOAD.lock() { let v = l.get_or_insert_with(LoadView::default); v.error = e.into(); v.ready = true; } }

/// Loading progress (the map window polls it while the engine starts or builds a new world).
#[tauri::command]
pub fn load_progress() -> LoadView { LOAD.lock().ok().and_then(|l| l.clone()).unwrap_or_default() }

impl Sim {
    pub fn start() -> Sim {
        storm_ai::install();
        let fail = |message: String, base: String| Sim {
            tx: Mutex::new(None),
            info: Mutex::new(SimInfo { ok: false, message, base, base_counts: [0; 3], seed: SEED, levels: vec![], units: vec![], scenario: String::new(), start: 0.0, platforms: BTreeMap::new(), formations: vec![], weapons: vec![], warnings: vec![] }),
            base: None,
            land: None,
            roads: None,
            names: Mutex::new(BTreeMap::new()),
            nations: Mutex::new(BTreeMap::new()),
            current: Mutex::new((String::new(), String::new())),
            ocean: Mutex::new(None),
        };
        load_step("load.base", 0.02);
        let path = base_path();
        let shown = path.as_ref().map_or_else(|| "built-in reconstructed base".to_string(), |p| p.display().to_string());
        crate::diag::log("start", &format!("equipment base {shown}"));
        let base = match path.as_ref().map_or_else(|| Base::from_bytes(BASE_OSINT), |p| Base::load(p)) {
            Ok(b) => b,
            Err(e) => { crate::diag::log("error", &format!("equipment base: {e}")); load_error(&format!("equipment base: {e}")); return fail(format!("equipment base: {e}"), shown) }
        };
        crate::names::install_base(&base);
        BASE_ID.store(storm_core::engine::save::base_fingerprint(&base.to_bytes()), std::sync::atomic::Ordering::Relaxed);
        load_step("load.scenario", 0.08);
        let Built { mut engine, title, names, id, text, warnings, nations } = match scenario(&base) {
            Ok(x) => x,
            Err(e) => { crate::diag::log("error", &format!("scenario: {e}")); load_error(&format!("scenario: {e}")); return fail(format!("scenario: {e}"), shown) }
        };
        load_scenario(&crate::names::tx(&title));
        // Lot 131: safety end when the scenario sets none (STORM_MAX_HOURS, else 96 h; the
        // options' value applies from the next new simulation).
        engine.default_end(std::env::var("STORM_MAX_HOURS").ok().and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_MAX_HOURS));
        load_step("load.land", 0.15);
        let land = land();
        if let Some(l) = &land { engine.set_land(l.clone() as Arc<dyn storm_core::ground::Land>); engine.settle_ground(); }
        load_step("load.roads", 0.25);
        let roads = roads();
        if let Some(r) = &roads { engine.set_roads(r.clone()); }
        load_step("load.ocean", 0.35);
        let ocean = shared_ocean();
        if let Some((o, _)) = &ocean { attach_ocean(&mut engine, o); }
        load_step("load.units", 0.95);
        let units = metas(&base, &engine, &names);
        let platforms = platform_metas(&base, &engine);
        let formations = formation_metas(&base, &engine);
        let weapons = weapon_names(&engine);
        let (start, seed) = (engine.start(), engine.seed());
        crate::diag::log("start", &format!("scenario {id:?} « {title} »: {} units, seed {seed}, land {}, roads {}, ocean {}",
            units.len(), land.is_some(), roads.is_some(), ocean.is_some()));
        let levels = LEVELS.iter().map(|l| match l { Level::X(x) => format!("×{x}"), Level::Max => "max".into() }).collect();
        let (tx, rx) = channel();
        std::thread::Builder::new().name("storm-engine".into()).spawn(move || run(engine, rx)).expect("engine thread");
        Sim {
            tx: Mutex::new(Some(tx)),
            info: Mutex::new(SimInfo { ok: true, message: format!("{} units", units.len()), base: shown, base_counts: [base.platforms.len(), base.sensors.len(), base.weapons.len()], seed, levels, units, scenario: title, start, platforms, formations, weapons, warnings }),
            base: Some(Arc::new(base)),
            land,
            roads,
            names: Mutex::new(names),
            nations: Mutex::new(nations),
            current: Mutex::new((id, text)),
            ocean: Mutex::new(None),
        }
    }

    /// Equipment base (lot P9.10: the editor searches it).
    pub(crate) fn base(&self) -> Option<Arc<Base>> { self.base.clone() }
    /// Lot ED3: the theatre (land, roads, ocean) given to an engine built outside the running
    /// simulation, as for a new game (the editor's ten-minute trial).
    pub(crate) fn dress(&self, engine: &mut Engine) {
        if let Some(l) = &self.land { engine.set_land(l.clone() as Arc<dyn storm_core::ground::Land>); engine.settle_ground(); }
        if let Some(r) = &self.roads { engine.set_roads(r.clone()); }
        if let Some((o, _)) = shared_ocean() { attach_ocean(engine, &o); }
    }

    /// Call signs of the running scenario's units.
    /// Call signs in the language of the interface (lot ML1.5): every view that shows them reads them here.
    fn names(&self) -> BTreeMap<u32, String> { self.names.lock().map(|n| n.iter().map(|(k, v)| (*k, crate::names::tx(v))).collect()).unwrap_or_default() }

    fn send(&self, c: Ctl) -> Result<(), String> {
        let g = self.tx.lock().map_err(|_| "engine lock poisoned")?;
        g.as_ref().ok_or("engine not running")?.send(c).map_err(|_| "engine thread stopped".into())
    }

    /// Runs `f` on the engine thread between two ticks and returns its result (kept unused,
    /// registry 26.32).
    #[allow(dead_code)]
    fn mutate<T: Send + 'static>(&self, f: impl FnOnce(&mut Engine) -> T + Send + 'static) -> Result<T, String> {
        let (tx, rx) = channel();
        self.send(Ctl::Mutate(Box::new(move |e| { let _ = tx.send(f(e)); })))?;
        rx.recv_timeout(Duration::from_secs(5)).map_err(|_| "engine did not answer".into())
    }

    /// Lot V0d: initial image, journal and present tick of the running simulation, for the replay.
    pub(crate) fn replay_source(&self) -> Result<crate::replay::Source, String> {
        let (tx, rx) = channel();
        self.send(Ctl::ReplaySource(tx))?;
        rx.recv_timeout(Duration::from_secs(10)).map_err(|_| "engine did not answer".into())
    }

    /// Pauses the running simulation (the replay takes the map).
    pub(crate) fn pause(&self) -> Result<(), String> { self.send(Ctl::Pause(true)) }

    fn inspect<T: Send + 'static>(&self, f: impl FnOnce(&Engine) -> T + Send + 'static) -> Result<T, String> {
        let (tx, rx) = channel();
        self.send(Ctl::Inspect(Box::new(move |e| { let _ = tx.send(f(e)); })))?;
        rx.recv_timeout(Duration::from_secs(5)).map_err(|_| "engine did not answer".into())
    }
}

/// Lot M15 (point 24.36): an electric aircraft (a battery for store in its flight model), whose
/// `fuel` is the battery's energy in joules, not a mass of fuel.
fn electric(e: &Engine, u: &storm_core::engine::Unit) -> bool {
    matches!(u.motion, Motion::Air(i) if e.air_model(i).is_some_and(|m| m.store_mass == 0.0))
}

/// Lot M15 (point 3.10): ships with a ski-jump bow, drawn on their compartment view. The base has
/// no field for it; the list follows the ships' published descriptions (Cavour, Queen Elizabeth
/// class, Juan Carlos I, Anadolu, Trieste).
const SKI_JUMP_SHIPS: [&str; 5] = ["cavour", "queen-elizabeth", "juan-carlos-i", "anadolu", "trieste"];

/// Whether the platform of engine key `key` ("dbs:surface:cavour") has a ski-jump bow.
pub(crate) fn ski_jump(key: &str) -> bool { SKI_JUMP_SHIPS.contains(&key.rsplit(':').next().unwrap_or(key)) }

/// The engine the interface reads. While paused, orders due at the next tick are shown at once on
/// a copy (`Engine::preview`); the running engine is not touched. `cache`: `None` when out of
/// date, `Some(None)` when there is nothing to preview (or the copy failed).
fn shown<'a>(engine: &'a Engine, cache: &'a mut Option<Option<Engine>>, paused: bool) -> &'a Engine {
    if !paused { return engine; }
    cache.get_or_insert_with(|| {
        if !engine.has_orders_due_next() { return None; }
        let t0 = wall();
        let copy = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| engine.preview())) {
            Ok(Ok(e)) => Some(e),
            Ok(Err(e)) => { crate::diag::log("error", &format!("preview of paused orders: {e}")); None }
            Err(_) => { crate::diag::log("error", "preview of paused orders failed"); None }
        };
        let ms = t0.elapsed().as_millis();
        if ms >= 50 { crate::diag::log("time", &format!("preview of paused orders built in {ms} ms")); }
        copy
    }).as_ref().unwrap_or(engine)
}

/// Engine thread: pacing, commands, publication.
fn run(mut engine: Engine, rx: Receiver<Ctl>) {
    let mut tc = TimeControl::default();
    tc.paused = true;
    let mut subscribers: Vec<Channel<InvokeResponseBody>> = Vec::new();
    let mut last_seq = 0u32;
    let (mut frame_no, mut last_publish, mut last) = (0u32, wall(), wall());
    // Achieved compression over a sliding second.
    let (mut window_start, mut window_ticks, mut achieved) = (wall(), 0u64, 0.0f32);
    let mut step_ms = 0.0f32;
    let mut published_seq = 0u32;
    let mut god = false;
    // Diagnostic log (P, 21/11/2026): AI decisions and losses as they come, a status a minute.
    let (mut seen_ai, mut seen_events, mut seen_fired) = (engine.decisions().len(), engine.engagements().len(), engine.scenario_events().log.len());
    let (mut last_diag, mut last_status) = (wall(), wall());
    // Registry V0b: automatic save every AUTOSAVE_TICKS simulated, counted from this tick; the
    // engine stopped on an error (no more steps until a save is loaded or a new game started).
    let mut autosave_from = engine.tick().0;
    let mut halted = false;
    // Copy of the engine with the orders given while paused applied (see `shown`).
    let mut preview: Option<Option<Engine>> = None;
    // Lot V0d (F-05, F-141): initial image of the simulation, for the replay and in every save.
    let mut origin: Arc<Vec<u8>> = Arc::new(engine.snapshot().to_bytes_for(base_id()));
    loop {
        for c in rx.try_iter() {
            match c {
                Ctl::Subscribe(ch) => subscribers.push(ch),
                Ctl::Pause(p) => {
                    // Registry 46.19: the new state is published at once (play button, time bar).
                    if tc.paused != p { crate::diag::log("time", &format!("{} at tick {}", if p { "pause" } else { "run" }, engine.tick().0)); published_seq = u32::MAX; }
                    tc.paused = p
                }
                Ctl::Level(i) => { crate::diag::log("time", &format!("level {i} at tick {}", engine.tick().0)); tc.set_level(i) }
                Ctl::Order(seq, cmd) => {
                    // Point 3.20: an order without a speed of its own keeps the unit's ordered speed (`inf` in the engine).
                    crate::diag::log("order", &format!("tick {} seq {seq} {cmd:?}", engine.tick().0).replace("speed: inf", "speed: ordered"));
                    engine.submit(cmd);
                    preview = None;
                    last_seq = last_seq.max(seq);
                }
                Ctl::Save(reply) => {
                    let _ = reply.send((engine.snapshot().to_bytes_with(base_id(), Some(origin.as_slice())), engine.tick().0));
                }
                Ctl::ReplaySource(reply) => {
                    let _ = reply.send(crate::replay::Source { origin: origin.clone(), journal: engine.journal().to_vec(), tick: engine.tick(), seed: engine.seed(), land: engine.land(), roads: engine.roads() });
                }
                // Registry V0b: a failing view must not take the engine thread down with it (the
                // caller then gets "engine did not answer").
                Ctl::Inspect(f) => {
                    let view = shown(&engine, &mut preview, tc.paused && !halted);
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(view)));
                }
                Ctl::Mutate(f) => { if !halted { f(&mut engine); } preview = None; published_seq = u32::MAX; }
                Ctl::GodEyes(g) => { crate::diag::log("view", &format!("Ares {}", if g { "on" } else { "off" })); god = g; published_seq = u32::MAX; }
                Ctl::Replace(e, from) => {
                    // Lot V0e: the world left is freed on a thread of its own (freeing its units,
                    // memos and tables here held the engine thread for seconds after a load).
                    let old = std::mem::replace(&mut engine, *e);
                    let _ = std::thread::Builder::new().name("storm-drop".into()).spawn(move || { let _gone = old; });
                    origin = Arc::new(from.unwrap_or_else(|| engine.snapshot().to_bytes_for(base_id())));
                    tc.paused = true;
                    halted = false;
                    preview = None;
                    autosave_from = engine.tick().0;
                    published_seq = u32::MAX;      // publish the loaded state at once
                    (seen_ai, seen_events, seen_fired) = (engine.decisions().len(), engine.engagements().len(), engine.scenario_events().log.len());
                    crate::diag::log("world", &format!("new world: {} units, tick {}, fingerprint {:016x}", engine.unit_count(), engine.tick().0, engine.fingerprint()));
                }
            }
        }
        let now = wall();
        let dt = now.duration_since(last).as_secs_f64();
        last = now;
        let n = tc.ticks_for_frame(dt, u64::MAX);
        let t0 = wall();
        let mut done = 0u64;
        // Lot 131: the clock stops by itself on the tick the scenario ends (the map then says why
        // and opens the debriefing); once ended, "continue anyway" runs on without stopping again.
        let was_ended = engine.ended().is_some();
        let stepped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            while !halted && done < n && t0.elapsed() < BUDGET {
                engine.step();
                done += 1;
                if !was_ended && engine.ended().is_some() {
                    tc.paused = true;
                    crate::diag::log("time", &format!("end of the simulation at tick {}: {:?}", engine.tick().0, engine.ended().map(|r| r.reason)));
                    published_seq = u32::MAX;
                    break;
                }
            }
        }));
        if done > 0 || stepped.is_err() { preview = None; }
        if let Err(p) = stepped {
            // Registry V0b: the engine failed inside a step. The thread stays alive (saves can
            // still be loaded); a rescue save of the state as it was left is attempted.
            halted = true;
            tc.paused = true;
            let why = p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_else(|| "?".into());
            let tick = engine.tick().0;
            let rescue = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| engine.snapshot()))
                .map_err(|_| "snapshot failed".to_string())
                .and_then(|snap| write_save(&snap, Some(origin.as_slice()), &format!("storm-secours-{}", clock_stem(tick))));
            let rescue = match rescue { Ok(name) => t("alert.rescue_saved", &[&name]), Err(e) => t("alert.rescue_failed", &[&e]) };
            alert("engine", t("alert.engine_stopped", &[&tick.to_string(), &why, &rescue]));
        }
        // Registry V0b: automatic save, serialised and written on another thread (the copy of the
        // world is taken here, between two ticks; the simulation itself is not touched).
        let every = AUTOSAVE_TICKS.load(std::sync::atomic::Ordering::Relaxed);
        // Lot V0e: none while a load is under way (the game being left is not saved over a rotation file).
        if !halted && every > 0 && engine.tick().0 >= autosave_from + every && LOADING.load(std::sync::atomic::Ordering::Acquire) == 0 && !AUTOSAVE_BUSY.swap(true, std::sync::atomic::Ordering::AcqRel) {
            autosave_from = engine.tick().0;
            let snap = engine.snapshot();
            let tick = engine.tick().0;
            let from = origin.clone();
            let spawned = std::thread::Builder::new().name("storm-autosave".into()).spawn(move || {
                match autosave(&snap, &from) {
                    Ok(name) => alert("autosave", t("alert.autosaved", &[&name, &clock_stem(tick)])),
                    Err(e) => alert("save", t("alert.autosave_failed", &[&e])),
                }
                AUTOSAVE_BUSY.store(false, std::sync::atomic::Ordering::Release);
            });
            if spawned.is_err() { AUTOSAVE_BUSY.store(false, std::sync::atomic::Ordering::Release); }
        }
        step_ms = 0.9 * step_ms + 0.1 * (t0.elapsed().as_secs_f32() * 1000.0);
        if !tc.paused && tc.level() != Level::Max {
            tc.report_frame(done < n, 30);
        }
        window_ticks += done;
        if last_diag.elapsed() >= Duration::from_secs(1) {
            last_diag = wall();
            diag_events(&engine, &mut seen_ai, &mut seen_events, &mut seen_fired);
            // Registry V0b: a corrupt terrain file is ignored (coarser level), and the player told.
            for f in storm_geo::terrain::take_faults() { alert("terrain", t("alert.terrain", &[&f])); }
            if last_status.elapsed() >= Duration::from_secs(60) {
                last_status = wall();
                let alive = engine.units().iter().filter(|u| u.alive).count();
                crate::diag::log("status", &format!("tick {} (T+{} s), {}, level {:?}, achieved ×{achieved:.1}, engine {step_ms:.2} ms/frame, {alive}/{} units alive, {} subscribers",
                    engine.tick().0, engine.tick().0 / 100, if tc.paused { "paused" } else { "running" }, tc.level(), engine.unit_count(), subscribers.len()));
            }
        }
        if window_start.elapsed() >= Duration::from_secs(1) {
            achieved = (window_ticks as f64 * TICK_S / window_start.elapsed().as_secs_f64()) as f32;
            window_start = wall();
            window_ticks = 0;
        }
        // Regular publication, or at once when a new order reached the engine (click → effect delay).
        if !halted && (last_publish.elapsed() >= PUBLISH || last_seq != published_seq) && !subscribers.is_empty() {
            published_seq = last_seq;
            last_publish = wall();
            frame_no = frame_no.wrapping_add(1);
            let level = LEVELS.iter().position(|l| *l == tc.level()).unwrap_or(0) as u8;
            let bytes = encode(shown(&engine, &mut preview, tc.paused), frame_no, tc.paused, level, tc.downgraded, achieved, last_seq, step_ms, god);
            tc.downgraded = false;
            subscribers.retain(|ch| ch.send(InvokeResponseBody::Raw(bytes.clone())).is_ok());
        }
        if let Ok(mut c) = CLOCK.lock() { *c = (tc.paused, engine.tick().0); }
        let spent = now.elapsed();
        if spent < FRAME {
            std::thread::sleep(FRAME - spent);
        }
    }
}

/// New AI decisions and new losses since the last call, into the diagnostic log.
fn diag_events(e: &Engine, seen_ai: &mut usize, seen_events: &mut usize, seen_fired: &mut usize) {
    // Scenario events fired since the last call (name, and the rules of engagement they set).
    let se = e.scenario_events();
    for f in se.log.iter().skip(*seen_fired) {
        if let Some(ev) = se.events.get(f.event as usize) {
            let roe = ev.actions.roe.map(|(side, level)| format!(", rules of engagement of side {side}: {level:?}")).unwrap_or_default();
            crate::diag::log("event", &format!("tick {} « {} »{roe}", f.tick.0, ev.name));
        }
    }
    *seen_fired = se.log.len();
    let ds = e.decisions();
    if ds.len() > *seen_ai {
        for d in &ds[*seen_ai..] {
            crate::diag::log("ai", &format!("tick {} side {} {:?}: {}", d.tick.0, d.side, d.level, storm_scenario::i18n::msg(storm_scenario::i18n::Lang::Fr, &d.text)));
        }
    }
    *seen_ai = ds.len();
    use storm_core::engine::weapons::{Event, Outcome};
    let ev = e.engagements();
    if ev.len() > *seen_events {
        let (mut launches, mut kills) = (0usize, Vec::new());
        for x in &ev[*seen_events..] {
            match x {
                Event::Launch { .. } | Event::DirectShot { .. } => launches += 1,
                Event::Effect { target, outcome: Outcome::Killed, t, .. } => kills.push((t.0, *target)),
                Event::Sunk { unit, t } => kills.push((t.0, *unit)),
                _ => {}
            }
            // Each missile's story (launch, lock, loss, effect), to check engagements after a session.
            let side = |u: &storm_core::engine::UnitId| e.unit(*u).map_or(9, |x| x.side);
            let line = match x {
                Event::Launch { t, munition, shooter, weapon, aim } => {
                    // P, 20/12/2026: what stands behind the contact fired at (the truth, for the log
                    // only): the unit, its altitude, how far off and how old the track is.
                    let behind = match aim {
                        storm_core::engine::weapons::Aim::Contact(c) => e.unit(*shooter).and_then(|s| {
                            let pic = e.picture(s.side);
                            pic.tracks.get(c).map(|tr| {
                                let age = t.0.saturating_sub(tr.last.0) / 100;
                                // Registry 50.3: the geometry at the launch when the engine noted it;
                                // the positions below are those of now (the log is read later).
                                let at = e.launch_note(*munition).map(|n| format!("; at launch: range {:.1} km, shooter alt {:.0} m at {:.0} m/s, target alt {:.0} m closing at {:.0} m/s",
                                    n.range / 1000.0, n.shooter_alt, n.shooter_spd, n.target_alt, n.closing)).unwrap_or_default();
                                match e.unit(tr.src) {
                                    Some(u) if u.alive => format!(" [unit {} alt {:.0} m, track alt {:.0} m, off {:.0} m, error {:.0} m, age {age} s; now: shooter alt {:.0} m, range {:.1} km{at}]",
                                        u.id.0, u.alt, tr.alt, storm_core::engine::motion::distance(tr.lat, tr.lon, u.lat, u.lon), tr.error,
                                        s.alt, storm_core::engine::motion::distance(s.lat, s.lon, u.lat, u.lon) / 1000.0),
                                    _ => format!(" [unit {} gone, track age {age} s{at}]", tr.src.0),
                                }
                            })
                        }).unwrap_or_else(|| " [contact unknown]".into()),
                        _ => String::new(),
                    };
                    Some(format!("tick {} m{munition} launch {} by unit {} (side {}) at {aim:?}{behind}", t.0,
                        e.weapon_model(*weapon).map_or("?", |w| w.name.as_str()), shooter.0, side(shooter)))
                }
                Event::Lock { t, munition, target } => Some(format!("tick {} m{munition} lock unit {} (side {})", t.0, target.0, side(target))),
                Event::LockLost { t, munition } => Some(format!("tick {} m{munition} lock lost", t.0)),
                Event::Seduced { t, munition, decoy } => Some(format!("tick {} m{munition} seduced by decoy {decoy}", t.0)),
                Event::Lost { .. } | Event::Effect { .. } | Event::Intercept { .. } =>
                    storm_scenario::log::shot_end(x).map(|(_, line)| line),
                Event::Arrival { t, munition, target, miss } => Some(format!("tick {} m{munition} arrival on unit {} miss {miss:.1} m", t.0, target.0)),
                Event::OutOfAction { t, unit, until } => Some(format!("tick {} unit {} out of action until tick {}", t.0, unit.0, until.0)),
                Event::BackInAction { t, unit } => Some(format!("tick {} unit {} back in action", t.0, unit.0)),
                _ => None,
            };
            if let Some(l) = line { crate::diag::log("shot", &l); }
        }
        for (t, u) in kills {
            let side = e.unit(u).map_or(9, |x| x.side);
            crate::diag::log("loss", &format!("tick {t} unit {} (side {side}) destroyed", u.0));
        }
        if launches > 0 { crate::diag::log("fire", &format!("{launches} launches or shots")); }
    }
    *seen_events = ev.len();
}

/// APP-6 identity letter of a side: friend, hostile, neutral (point 26.33).
fn affiliation(side: u8) -> char { match side { 0 => 'F', 1 => 'H', _ => 'N' } }

/// Symbol code of a unit of `side` (point 26.33: neutral frame for the neutral side).
fn unit_sidc(p: &storm_data::Platform, side: u8) -> String {
    let mut s = storm_data::app6::sidc(p, side == 1);
    if storm_core::engine::is_neutral(side) { s.replace_range(1..2, "N"); }
    s
}

#[allow(clippy::too_many_arguments)]
pub fn encode(engine: &Engine, frame: u32, paused: bool, level: u8, downgraded: bool, achieved: f32, last_seq: u32, step_ms: f32, god: bool) -> Vec<u8> {
    encode_view(engine, frame, paused, level, downgraded, achieved, last_seq, step_ms, god, PLAYER_SIDE)
}

/// The frame as side `viewer` sees it (its units, its picture, its munitions and those it holds);
/// every unit and munition with `god`. Lot V0d: the replay shows the view of either side.
#[allow(clippy::too_many_arguments)]
pub fn encode_view(engine: &Engine, frame: u32, paused: bool, level: u8, downgraded: bool, achieved: f32, last_seq: u32, step_ms: f32, god: bool, viewer: u8) -> Vec<u8> {
    let units: Vec<_> = engine.units().into_iter().filter(|u| god || u.side == viewer).collect();
    let mut b = Vec::with_capacity(HEADER_BYTES + units.len() * UNIT_BYTES);
    b.extend_from_slice(b"STRM");
    b.extend_from_slice(&FRAME_VERSION.to_le_bytes());
    b.extend_from_slice(&frame.to_le_bytes());
    b.extend_from_slice(&engine.tick().0.to_le_bytes());
    b.extend_from_slice(&[paused as u8, level, downgraded as u8, god as u8]);
    b.extend_from_slice(&achieved.to_le_bytes());
    b.extend_from_slice(&last_seq.to_le_bytes());
    b.extend_from_slice(&step_ms.to_le_bytes());
    b.extend_from_slice(&(units.len() as u32).to_le_bytes());
    for u in &units {
        b.extend_from_slice(&u.id.0.to_le_bytes());
        let hdg = (u.hdg / DEG).rem_euclid(360.0);
        // Lot P20: bit 0 alive, bit 1 carried by another unit (not drawn), bit 2 carrying units.
        let flags = u8::from(u.alive) | (u8::from(engine.is_carried(u.id)) << 1) | (u8::from(engine.carried().passengers_of(u.id).is_some()) << 2);
        b.extend_from_slice(&[u.side, flags]);
        b.extend_from_slice(&((hdg * 100.0) as u16).to_le_bytes());
        for v in [u.lat / DEG, u.lon / DEG, u.alt, u.spd] {
            b.extend_from_slice(&(v as f32).to_le_bytes());
        }
    }
    // The player's picture: what the side knows, never the identity of an object it has not
    // identified (the platform goes out only for identified tracks).
    let pic = engine.picture(viewer);
    let shown: Vec<_> = pic.confirmed().collect();
    b.reserve(4 + shown.len() * CONTACT_BYTES);
    b.extend_from_slice(&(shown.len() as u32).to_le_bytes());
    let now = engine.tick().0;
    let mut brgs: Vec<u8> = Vec::with_capacity(4 * BEARING_BYTES);
    let mut nb = 0u32;
    for t in shown {
        use storm_core::engine::sense::Class;
        let platform = if t.class == Class::Identified { engine.unit(t.src).map(|u| u.platform).unwrap_or(u32::MAX) } else { u32::MAX };
        b.extend_from_slice(&t.contact.to_le_bytes());
        b.extend_from_slice(&platform.to_le_bytes());
        // Fourth flag byte: bit 0 no position (bearings only), bit 1 hostile by IFF (lot P10.109,
        // iff-v1), bit 2 neutral (point 26.33: once identified; a neutral answers the IFF).
        let neutral = engine.neutral_track(t);
        let iff = !neutral && storm_core::engine::sense::iff_hostile(t, engine.tick());
        // F-34: bits 3 to 5, the player's posture on the contact (0 none, 1 hostile, 2 neutral,
        // 3 assumed friend, 4 ignored).
        let posture = engine.posture(PLAYER_SIDE, t.contact).map_or(0u8, posture_code);
        // Registry 46.6: bits 6 and 7, the aircraft in the contact less one (a raid; 3: four or more).
        let raid = (engine.raid_count(t).clamp(1, 4) - 1) as u8;
        let flags = u8::from(t.estimated(storm_core::time::Tick(now))) | (u8::from(iff) << 1) | (u8::from(neutral && t.class == Class::Identified) << 2) | (posture << 3) | (raid << 6);
        b.extend_from_slice(&[t.domain, t.class as u8, t.by, flags]);
        for v in [t.lat / DEG, t.lon / DEG, t.alt, t.spd] { b.extend_from_slice(&(v as f32).to_le_bytes()); }
        b.extend_from_slice(&(((t.hdg / DEG).rem_euclid(360.0) * 100.0) as u16).to_le_bytes());
        let age = (now.saturating_sub(t.last.0) as f64 * TICK_S).min(65_535.0) as u16;
        b.extend_from_slice(&age.to_le_bytes());
        b.extend_from_slice(&(t.error as f32).to_le_bytes());
        // Last bearing (for the bearing line of a passive contact).
        // Drawn out to 1.5 times the guessed range of the contact (20 to 200 km).
        let (olat, olon, brg, reach) = t.bearings.last().map(|x| {
            let r = storm_core::engine::motion::distance_bearing(x.lat, x.lon, t.lat, t.lon).0;
            (x.lat / DEG, x.lon / DEG, (x.brg / DEG).rem_euclid(360.0), (1.5 * r).clamp(20_000.0, 200_000.0))
        }).unwrap_or((0.0, 0.0, 0.0, 0.0));
        for v in [olat, olon, brg, reach] { b.extend_from_slice(&(v as f32).to_le_bytes()); }
        // Version 6: the bearings drawn as sectors, newest first, older ones a minute apart.
        if t.estimated(storm_core::time::Tick(now)) {
            let (mut last_t, mut k): (Option<u64>, u8) = (None, 0);
            for x in t.bearings.iter().rev() {
                if last_t.is_some_and(|l| (l.saturating_sub(x.t.0) as f64) * TICK_S < 60.0) { continue; }
                last_t = Some(x.t.0);
                let age = (now.saturating_sub(x.t.0) as f64 * TICK_S).min(65_535.0) as u16;
                let reach = (1.5 * storm_core::engine::motion::distance_bearing(x.lat, x.lon, t.lat, t.lon).0).clamp(20_000.0, 200_000.0);
                brgs.extend_from_slice(&t.contact.to_le_bytes());
                for v in [x.lat / DEG, x.lon / DEG, (x.brg / DEG).rem_euclid(360.0), x.sigma / DEG, reach] { brgs.extend_from_slice(&(v as f32).to_le_bytes()); }
                brgs.extend_from_slice(&age.to_le_bytes());
                brgs.extend_from_slice(&0u16.to_le_bytes());
                nb += 1;
                k += 1;
                if k == 4 { break; }
            }
        }
    }
    // Munitions in flight (version 4).
    let mun: Vec<_> = engine.munitions().into_iter().filter(|m| god || m.side == viewer || engine.threat_seen(viewer, m.id)).collect();
    b.reserve(4 + mun.len() * MUNITION_BYTES);
    b.extend_from_slice(&(mun.len() as u32).to_le_bytes());
    for m in &mun {
        use storm_core::engine::weapons::WeaponKind as K;
        let kind = match engine.weapon_model(m.weapon).map(|w| w.kind) {
            Some(K::Missile) => 0u8, Some(K::Gun) => 1, Some(K::Rocket) => 2, Some(K::Bomb) => 3, Some(K::Torpedo) => 4, Some(K::Decoy) => 5, _ => 6,
        };
        // What the player knows of it (version 5): his own munitions in full, others only by kind.
        let known = god || m.side == viewer;
        let weapon = if known { u16::try_from(m.weapon + 1).unwrap_or(0) } else { 0 };
        let shooter = if known { m.shooter.0 } else { u32::MAX };
        use storm_core::engine::weapons::Aim;
        let target = match m.aim {
            _ if !known => 0,
            Aim::Contact(c) if m.side == viewer => c,
            Aim::Point { .. } | Aim::Area { .. } => AIM_POINT,
            _ => 0,
        };
        b.extend_from_slice(&m.id.to_le_bytes());
        b.extend_from_slice(&[m.side, kind]);
        b.extend_from_slice(&weapon.to_le_bytes());
        for v in [m.lat / DEG, m.lon / DEG, m.alt] { b.extend_from_slice(&(v as f32).to_le_bytes()); }
        b.extend_from_slice(&(((m.hdg / DEG).rem_euclid(360.0) * 100.0) as u16).to_le_bytes());
        b.extend_from_slice(&(m.spd.clamp(0.0, 65_535.0) as u16).to_le_bytes());
        b.extend_from_slice(&shooter.to_le_bytes());
        b.extend_from_slice(&target.to_le_bytes());
    }
    // Bearings of the contacts without a position (version 6).
    b.extend_from_slice(&nb.to_le_bytes());
    b.extend_from_slice(&brgs);
    b
}

/// God eyes (lot P4.10): show every unit, or only the player's side and its contacts.
#[tauri::command(async)]
pub fn sim_god_eyes(sim: tauri::State<'_, Sim>, on: bool) -> Result<(), String> { sim.send(Ctl::GodEyes(on)) }

#[tauri::command]
pub fn sim_info(sim: tauri::State<'_, Sim>) -> SimInfo {
    localized(sim.info.lock().map(|i| i.clone()).unwrap_or_else(|p| p.into_inner().clone()))
}

/// Names in the language of the interface (lot ML1.3), translated when served so that a change of
/// language applies at once; the stored information keeps the reference names.
fn localized(mut i: SimInfo) -> SimInfo {
    use crate::names::tx;
    i.scenario = tx(&i.scenario);
    for u in &mut i.units { u.name = tx(&u.name); u.platform = tx(&u.platform); }
    for p in i.platforms.values_mut() { p.name = tx(&p.name); }
    for f in &mut i.formations { f.name = tx(&f.name); }
    for w in &mut i.weapons { *w = tx(w); }
    i
}

#[derive(serde::Serialize)]
pub struct SaveEntry {
    name: String,
    bytes: u64,
    /// Seconds since 1970 (file modification time), for sorting and display.
    modified: u64,
}

/// Saves the running simulation (format STORMSAV, lot P1.6) in the save folder. File names come
/// from the simulated clock (`storm-J<day>-<hhmmss>.stormsav`), with a counter if taken.
#[tauri::command(async)]
pub fn sim_save(sim: tauri::State<'_, Sim>) -> Result<SaveEntry, String> {
    let (tx, rx) = channel();
    sim.send(Ctl::Save(tx))?;
    let (bytes, tick) = rx.recv_timeout(Duration::from_secs(10)).map_err(|_| "engine did not answer")?;
    let dir = saves_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let stem = format!("storm-{}", clock_stem(tick));
    let mut name = format!("{stem}.stormsav");
    let mut k = 2;
    while dir.join(&name).exists() {
        name = format!("{stem}-{k}.stormsav");
        k += 1;
    }
    std::fs::write(dir.join(&name), &bytes).map_err(|e| { crate::diag::log("error", &format!("save {name}: {e}")); e.to_string() })?;
    crate::diag::log("save", &format!("{name} ({} KB)", bytes.len() / 1024));
    Ok(SaveEntry { name, bytes: bytes.len() as u64, modified: 0 })
}

/// Fingerprint of the equipment base in use (registry V0b), written in every save (format 53).
static BASE_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub(crate) fn base_id() -> u64 { BASE_ID.load(std::sync::atomic::Ordering::Relaxed) }

/// Simulated clock of a tick for file names: `J<day>-<hhmmss>`.
fn clock_stem(tick: u64) -> String {
    let s = tick / 100;
    format!("J{}-{:02}{:02}{:02}", s / 86400, s / 3600 % 24, s / 60 % 60, s % 60)
}

/// Automatic save period in ticks (registry V0b, decision of P): 15 simulated minutes by default,
/// set from the options (`sim_autosave`); 0: no automatic save.
static AUTOSAVE_TICKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(15 * 60 * 100);
/// An automatic save is being written (the next one waits for it).
static AUTOSAVE_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Automatic saves kept in rotation.
const AUTOSAVE_FILES: usize = 3;

/// Sets the automatic save period in simulated minutes (0: off), from the options.
#[tauri::command]
pub fn sim_autosave(minutes: u32) {
    let ticks = u64::from(minutes.min(24 * 60)) * 60 * 100;
    if AUTOSAVE_TICKS.swap(ticks, std::sync::atomic::Ordering::Relaxed) != ticks {
        crate::diag::log("save", &format!("automatic save every {minutes} simulated minutes (0: off)"));
    }
}

/// Writes a save under `<stem>.stormsav` in the save folder (through a temporary file, so that a
/// save cut short never replaces a good one); returns the file name.
fn write_save(snap: &storm_core::engine::save::Snapshot, origin: Option<&[u8]>, stem: &str) -> Result<String, String> {
    let dir = saves_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let name = format!("{stem}.stormsav");
    let tmp = dir.join(format!("{stem}.stormsav.tmp"));
    let bytes = snap.to_bytes_with(base_id(), origin);
    std::fs::write(&tmp, &bytes).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, dir.join(&name)).map_err(|e| format!("{name}: {e}"))?;
    crate::diag::log("save", &format!("{name} ({} KB)", bytes.len() / 1024));
    Ok(name)
}

/// Automatic save in rotation: `storm-auto-1.stormsav` to `storm-auto-3.stormsav`, the missing or
/// oldest file replaced.
fn autosave(snap: &storm_core::engine::save::Snapshot, origin: &[u8]) -> Result<String, String> {
    let dir = saves_dir();
    let slot = (1..=AUTOSAVE_FILES).min_by_key(|k| {
        std::fs::metadata(dir.join(format!("storm-auto-{k}.stormsav"))).and_then(|m| m.modified()).ok()
    }).unwrap_or(1);
    write_save(snap, Some(origin), &format!("storm-auto-{slot}"))
}

/// Saves in the save folder, most recent first.
#[tauri::command]
pub fn sim_saves() -> Vec<SaveEntry> {
    let mut v: Vec<SaveEntry> = std::fs::read_dir(saves_dir()).into_iter().flatten().filter_map(|e| {
        let e = e.ok()?;
        let name = e.file_name().into_string().ok()?;
        if !name.ends_with(".stormsav") {
            return None;
        }
        let m = e.metadata().ok()?;
        let modified = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
        Some(SaveEntry { name, bytes: m.len(), modified })
    }).collect();
    v.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.name.cmp(&b.name)));
    v
}

/// Land data of the theatre (relief, bare earth, land cover) for ground vehicles, when the
/// geographic folder holds the engine grids (lot P3.5).
fn land() -> Option<Arc<storm_geo::land::GeoLand>> {
    let root = crate::geo::root();
    if !root.join("terrain").is_dir() { return None; }
    storm_geo::land::GeoLand::open(&root, 2048).ok().map(Arc::new)
}

/// Road network of the theatre (lot P6.2): `roads/roads.bin` in the geographic folder.
fn roads() -> Option<Arc<storm_core::roads::RoadNet>> {
    storm_geo::roads::load_dir(crate::geo::root()).ok().flatten().map(|d| Arc::new(storm_core::roads::RoadNet::new(d)))
}

/// Ocean climatologies for the sonars (lot P4.6; several seas since lot P10.99) and their
/// precomputed transmission-loss tables (`ocean/*-sound.stl`, made by `storm tl-build`; decision
/// of P, 21/11/2026). Lot V0e: read once and kept between two loads while the geographic folder
/// and its files stay the same (16.6 million tables took about 14 s to read at every load).
static OCEAN: storm_geo::ocean::OceanCache = storm_geo::ocean::OceanCache::new();

/// The shared ocean data of the geographic folder, when it holds some, and whether it was read
/// just now (`false`: kept from an earlier load).
pub(crate) fn shared_ocean() -> Option<(Arc<storm_geo::ocean::SharedOcean>, bool)> {
    let (o, fresh) = OCEAN.get(crate::geo::root())?;
    if fresh {
        for (name, r) in &o.tables {
            match r {
                Ok(n) => crate::diag::log("ocean", &format!("{name}: {n} precomputed sonar tables")),
                Err(e) => crate::diag::log("ocean", &format!("{name}: sonar tables not used: {e}")),
            }
        }
    }
    Some((o, fresh))
}

/// Attaches the ocean climatology and its precomputed tables to an engine (shared memo: the
/// tables are pure functions of the ocean data, the results do not change).
pub(crate) fn attach_ocean(engine: &mut Engine, ocean: &storm_geo::ocean::SharedOcean) {
    engine.set_acoustics(ocean.acoustics.clone());
}

/// Ocean data of a load: attached to the engine, and the log says whether it was kept.
fn load_ocean(engine: &mut Engine) {
    if let Some((o, fresh)) = shared_ocean() {
        attach_ocean(engine, &o);
        if !fresh { crate::diag::log("ocean", "climatology and sonar tables kept from the previous load"); }
    }
}

/// Lot V0e: loads under way (new game, scenario, save); no automatic save starts meanwhile.
static LOADING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Lot V0e: the running simulation is paused from the start of a load (it kept running, and
/// even wrote automatic saves of the game being left, while the next world was built). A load
/// that fails leaves it as it was: running again if it ran.
struct LoadGuard<'a> { sim: &'a Sim, was_paused: bool, done: bool }

impl<'a> LoadGuard<'a> {
    fn begin(sim: &'a Sim) -> LoadGuard<'a> {
        LOADING.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        let was_paused = CLOCK.lock().map(|c| c.0).unwrap_or(true);
        if sim.send(Ctl::Pause(true)).is_ok() && !was_paused { crate::diag::log("load", "running simulation paused for the load"); }
        LoadGuard { sim, was_paused, done: false }
    }
    /// The new world has been handed to the engine thread (it starts paused).
    fn done(mut self) { self.done = true; }
}

impl Drop for LoadGuard<'_> {
    fn drop(&mut self) {
        LOADING.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        if !self.done && !self.was_paused { let _ = self.sim.send(Ctl::Pause(false)); }
    }
}

/// Loads a save by name: the engine is replaced and paused; returns the new unit list.
#[tauri::command(async)]
pub fn sim_load(sim: tauri::State<'_, Sim>, name: String) -> Result<SimInfo, String> {
    if name.contains(['/', '\\']) || !name.ends_with(".stormsav") {
        return Err("invalid save name".into());
    }
    let base = sim.base.as_ref().ok_or("engine not running")?;
    crate::diag::log("save", &format!("loading {name}"));
    let guard = LoadGuard::begin(&sim);
    net_watch_reset();
    let bytes = std::fs::read(saves_dir().join(&name)).map_err(|e| { crate::diag::log("error", &format!("load {name}: {e}")); e.to_string() })?;
    // Registry V0b (decision of P, 08/12/2026): a save made with another equipment base is loaded
    // with a warning (the base changes with every data lot); it is refused only when its indices
    // fall outside the current base. An older save (format 52 and before) has no fingerprint:
    // loaded with a warning too.
    let saved_base = storm_core::engine::save::Snapshot::base_of(&bytes).map_err(|e| { crate::diag::log("error", &format!("load {name}: {e}")); e.to_string() })?;
    let base_warning = match saved_base {
        Some(id) if id != base_id() => Some(t("save.other_base", &[&name, &format!("{id:016x}"), &format!("{:016x}", base_id())])),
        Some(_) => None,
        None => Some(t("save.no_base_id", &[&name])),
    };
    let snap = storm_core::engine::save::Snapshot::from_bytes(&bytes).map_err(|e| { crate::diag::log("error", &format!("load {name}: {e}")); e.to_string() })?;
    // Lot V0d: the initial image of the simulation, when the save carries it (format 54), for the
    // replay from the start; an older save is replayed from the instant it was made.
    let origin = storm_core::engine::save::Snapshot::origin_of(&bytes).map_err(|e| { crate::diag::log("error", &format!("load {name}: {e}")); e.to_string() })?;
    let mut engine = Engine::from_snapshot(&snap).map_err(|e| format!("{name}: {e}"))?;
    if let Some(l) = &sim.land { engine.set_land(l.clone() as Arc<dyn storm_core::ground::Land>); }
    if let Some(r) = &sim.roads { engine.set_roads(r.clone()); }
    if engine.units().iter().any(|u| u.platform as usize >= base.platforms.len()) {
        return Err(t("save.other_base_indices", &[&name]));
    }
    let units = metas(base, &engine, &sim.names());
    let start = engine.start();
    let platforms = platform_metas(base, &engine);
    let formations = formation_metas(base, &engine);
    let weapons = weapon_names(&engine);
    let seed = engine.seed();
    // Lot V0e: ocean data attached once the save is known to fit the base (kept between loads).
    load_ocean(&mut engine);
    // Lot V0e: the image of an older save without one is taken here, not on the engine thread.
    let origin = origin.unwrap_or_else(|| engine.snapshot().to_bytes_for(base_id()));
    crate::replay::close();
    sim.send(Ctl::Replace(Box::new(engine), Some(origin)))?;
    guard.done();
    reset_caches();
    let mut info = sim.info.lock().map_err(|_| "info lock")?;
    info.units = units;
    info.formations = formations;
    info.start = start;
    info.seed = seed;
    info.platforms = platforms;
    info.weapons = weapons;
    info.message = format!("loaded {name}");
    info.warnings.clear();
    if let Some(w) = base_warning {
        crate::diag::log("warn", &w);
        info.warnings.push(w);
    }
    Ok(localized(info.clone()))
}

#[derive(serde::Serialize)]
pub struct ScenarioEntry {
    /// Built-in id, or the file's full path.
    id: String,
    builtin: bool,
    /// File name for a player's file.
    file: String,
    summary: Option<storm_scenario::file::Summary>,
    /// Why a file cannot be read.
    error: String,
}

#[derive(serde::Serialize)]
pub struct ScenarioList {
    entries: Vec<ScenarioEntry>,
    /// Folder where the player puts scenario files.
    folder: String,
    /// Id of the running scenario.
    current: String,
}

/// Built-in scenarios and the player's TOML files (lot P9.8, screen S-02).
#[tauri::command(async)]
pub fn sim_scenarios(sim: tauri::State<'_, Sim>) -> Result<ScenarioList, String> {
    let mut entries: Vec<ScenarioEntry> = BUILTIN.iter().map(|(id, text)| {
        let (summary, error) = match storm_scenario::file::summary(text) { Ok(s) => (Some(localized_summary(s, scenario_texts(id).as_ref())), String::new()), Err(e) => (None, e) };
        ScenarioEntry { id: (*id).into(), builtin: true, file: String::new(), summary, error }
    }).collect();
    let dir = scenarios_dir();
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir).map(|r| r.filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("toml"))).collect()).unwrap_or_default();
    files.sort();
    for p in files {
        let (summary, error) = match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| storm_scenario::file::summary(&t)) {
            Ok(s) => (Some(localized_summary(s, scenario_texts(&p.display().to_string()).as_ref())), String::new()),
            Err(e) => (None, e),
        };
        entries.push(ScenarioEntry { id: p.display().to_string(), builtin: false, file: p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default(), summary, error });
    }
    let current = sim.current.lock().map(|c| c.0.clone()).unwrap_or_default();
    Ok(ScenarioList { entries, folder: dir.display().to_string(), current })
}

/// Starts a new game of a scenario (built-in id or a file of the scenarios folder), paused for
/// planning (lot P9.8, S-02 → S-03).
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn sim_new_game(sim: tauri::State<'_, Sim>, id: String, nets: Option<String>, delays: Option<String>, reflexes: Option<bool>, max_hours: Option<f64>, space: Option<bool>, intel_delay: Option<String>, geopolitics: Option<bool>, seed: Option<String>) -> Result<SimInfo, String> {
    let base = sim.base.as_ref().ok_or("engine not running")?;
    // Lot V0d (F-172): seed typed in the launch window (decimal, or hexadecimal after 0x); empty: the scenario's.
    let seed = match seed.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        None => None,
        Some(v) => Some(crate::replay::parse_seed(v).ok_or_else(|| t("home.seed_bad", &[v]))?),
    };
    if !BUILTIN.iter().any(|(k, _)| *k == id) && id != "reference" {
        let p = PathBuf::from(&id);
        if p.parent() != Some(scenarios_dir().as_path()) { return Err("scenario outside the scenarios folder".into()); }
    }
    let guard = LoadGuard::begin(&sim);
    load_reset();
    load_step("load.scenario", 0.05);
    net_watch_reset();
    let Built { mut engine, title, names, id, text, warnings, nations } = build_scenario(base, &id, space.unwrap_or(true), geopolitics.unwrap_or(true), seed)
        .inspect_err(|e| { crate::diag::log("error", &format!("new simulation {id}: {e}")); load_error(e); })?;
    load_scenario(&crate::names::tx(&title));
    crate::diag::log("world", &format!("new simulation {id:?} « {title} », seed {}, networks {nets:?}, delays {delays:?}, reflexes {reflexes:?}, space {space:?}, intel delay {intel_delay:?}", engine.seed()));
    // Realism chosen in the options (lot P9.9), fixed for the whole simulation.
    use storm_core::engine::comms::{NetMode, OrderDelays};
    match nets.as_deref() { Some("simplified") => engine.set_net_mode(NetMode::Simplified), Some("off") => engine.set_net_mode(NetMode::Off), _ => {} }
    match delays.as_deref() {
        Some("none") => engine.set_order_delays(OrderDelays::None),
        Some("simplified") => engine.set_order_delays(OrderDelays::Simplified),
        Some("realistic") => engine.set_order_delays(OrderDelays::Realistic),
        _ => {}
    }
    if let Some(r) = reflexes { engine.set_reflexes(PLAYER_SIDE, r); }
    // Lot P11.4: space products at the shot ("none") or after the delay of their priority.
    if intel_delay.as_deref() == Some("none") { engine.set_intel_no_delay(true); }
    // Lot 131: safety end (Options, 96 h by default; 0: none) when the scenario sets no end.
    engine.default_end(max_hours.unwrap_or(DEFAULT_MAX_HOURS));
    load_step("load.land", 0.15);
    if let Some(l) = &sim.land { engine.set_land(l.clone() as Arc<dyn storm_core::ground::Land>); engine.settle_ground(); }
    load_step("load.roads", 0.25);
    if let Some(r) = &sim.roads { engine.set_roads(r.clone()); }
    load_step("load.ocean", 0.35);
    load_ocean(&mut engine);
    load_step("load.units", 0.95);
    let units = metas(base, &engine, &names);
    let (start, seed) = (engine.start(), engine.seed());
    let platforms = platform_metas(base, &engine);
    let formations = formation_metas(base, &engine);
    let weapons = weapon_names(&engine);
    // Lot V0e: the initial image of the new simulation is taken here, not on the engine thread.
    let origin = engine.snapshot().to_bytes_for(base_id());
    crate::replay::close();
    sim.send(Ctl::Replace(Box::new(engine), Some(origin)))?;
    guard.done();
    reset_caches();
    *sim.names.lock().map_err(|_| "names lock")? = names;
    *sim.nations.lock().map_err(|_| "nations lock")? = nations;
    *sim.current.lock().map_err(|_| "scenario lock")? = (id, text);
    let mut info = sim.info.lock().map_err(|_| "info lock")?;
    info.units = units;
    info.formations = formations;
    info.start = start;
    info.seed = seed;
    info.platforms = platforms;
    info.weapons = weapons;
    info.message = format!("{} units", info.units.len());
    info.scenario = title;
    info.warnings = warnings;
    load_step("load.ready", 1.0);
    Ok(localized(info.clone()))
}

#[derive(serde::Serialize)]
pub struct RealismView { nets: &'static str, delays: &'static str, reflexes: bool, space: bool, intel_delay: &'static str, geopolitics: bool,
    /// Lot M30a (point 27.22): the player's command post (name, alive, degrees), for the menu
    /// "Command posts and delays"; whether its side is networked.
    post: Option<(String, bool, f64, f64)>, networked: bool }

/// Realism of the running simulation (lot P9.9).
#[tauri::command(async)]
pub fn sim_realism(sim: tauri::State<'_, Sim>) -> Result<RealismView, String> {
    use storm_core::engine::comms::{NetMode, OrderDelays};
    let names = sim.names();
    let base = sim.base.clone();
    sim.inspect(move |e| RealismView {
        post: e.comms().posts.get(&PLAYER_SIDE).and_then(|id| e.unit(*id)).map(|u| (names.get(&u.id.0).cloned()
            .or_else(|| base.as_ref().and_then(|b| b.platforms.get(u.platform as usize)).map(|p| crate::names::tx(&p.name))).unwrap_or_default(), u.alive, u.lat / DEG, u.lon / DEG)),
        networked: e.comms().networked.contains(&PLAYER_SIDE),
        nets: match e.net_mode() { NetMode::Full => "full", NetMode::Simplified => "simplified", NetMode::Off => "off" },
        delays: match e.comms().delays { OrderDelays::None => "none", OrderDelays::Simplified => "simplified", OrderDelays::Realistic => "realistic" },
        reflexes: e.reflexes_on(PLAYER_SIDE),
        space: e.space_enabled(),
        intel_delay: if e.space_intel().no_delay { "none" } else { "priority" },
        geopolitics: e.geopolitics_enabled(),
    })
}

#[derive(serde::Serialize)]
pub struct Briefing {
    id: String,
    summary: Option<storm_scenario::file::Summary>,
    /// Own forces now by nature of platform: air, sea (surface), subsurface, land, facilities.
    own: [u32; 5],
    /// Registry 37.2: the briefings to show, by side, in the language of the interface (else the
    /// other): the player's side's; also the red side's when the blue side is commanded by the AI
    /// (the player watches).
    orders: Vec<(u8, String)>,
    /// Lot P22c: an illustrated guide (`<scenario>.html`) beside a scenario file of the player's
    /// folder; the briefing offers a button that opens it in the browser.
    guide: bool,
}

/// Briefing of the running scenario (lot P9.8, S-03).
#[tauri::command(async)]
pub fn sim_briefing(sim: tauri::State<'_, Sim>) -> Result<Briefing, String> {
    let (id, text) = sim.current.lock().map(|c| c.clone()).map_err(|_| "scenario lock")?;
    let summary = if text.is_empty() { None } else { storm_scenario::file::summary(&text).ok().map(|s| localized_summary(s, scenario_texts(&id).as_ref())) };
    // Registry 48.18: counted by the nature of the platform (its domain in the base), not by its
    // current state: an aircraft parked or on alert at its base is air, not land; facilities
    // (buildings, runways, fuel tanks) are counted apart. Current domain only for a unit whose
    // platform is missing from the base.
    let base = sim.base.clone();
    let own = sim.inspect(move |e| {
        use storm_data::Domain;
        let mut n = [0u32; 5];
        for u in e.units().iter().filter(|u| u.alive && u.side == PLAYER_SIDE) {
            let i = match base.as_ref().and_then(|b| b.platforms.get(u.platform as usize)) {
                Some(p) if storm_data::app6::category_key(p) == "cat.facility" => 4,
                Some(p) => match p.domain { Domain::Air => 0, Domain::Surface => 1, Domain::Subsurface => 2, Domain::Ground => 3, Domain::Facility => 4 },
                None => {
                    let d = storm_core::engine::sense::domain_of(u);
                    use storm_core::engine::sense::{AIR, SURFACE, SUBSURFACE};
                    if d & AIR != 0 { 0 } else if d & SURFACE != 0 { 1 } else if d & SUBSURFACE != 0 { 2 } else { 3 }
                }
            };
            n[i] += 1;
        }
        n
    })?;
    let lang = crate::ui::lang().code();
    let orders = summary.as_ref().map(|s| {
        let watching = s.ai.iter().any(|a| a.0 == PLAYER_SIDE);
        [PLAYER_SIDE, 1 - PLAYER_SIDE].into_iter().filter(|&sd| sd == PLAYER_SIDE || watching)
            .filter_map(|sd| s.briefing.of(sd, lang).map(|t| (sd, t.to_string()))).collect()
    }).unwrap_or_default();
    let guide = guide_path(&id).is_some();
    Ok(Briefing { id, summary, own, orders, guide })
}

/// Lot P22c: the illustrated guide of a scenario of the player's folder: the `.html` file of the
/// same name beside its `.toml` file, in the scenarios folder only.
fn guide_path(id: &str) -> Option<PathBuf> {
    let p = PathBuf::from(id);
    if p.extension().is_none_or(|e| e != "toml") || p.parent() != Some(scenarios_dir().as_path()) { return None; }
    let g = p.with_extension("html");
    g.is_file().then_some(g)
}

/// Lot P22c: opens the illustrated guide of the running scenario in the default browser.
#[tauri::command]
pub fn sim_open_guide(sim: tauri::State<'_, Sim>) -> Result<(), String> {
    let id = sim.current.lock().map(|c| c.0.clone()).map_err(|_| "scenario lock")?;
    let g = guide_path(&id).ok_or("no illustrated guide beside this scenario")?;
    storm_app_common::images::launch(&g.to_string_lossy())
}

#[derive(serde::Serialize)]
pub struct DebriefObjective { side: u8, name: String, kind: String, status: String, value: f64, phase: u32 }

#[derive(serde::Serialize)]
pub struct DebriefDecision { tick: u64, side: u8, level: String, text: String }

#[derive(serde::Serialize)]
pub struct Debrief {
    title: String,
    /// Simulated time elapsed (ticks) and the start (Unix seconds).
    tick: u64,
    start: f64,
    objectives: Vec<DebriefObjective>,
    /// Score of each side: value of the objectives achieved minus those failed.
    score: [f64; 2],
    /// Units at the start and alive now, blue then red (the truth).
    units: [[u32; 2]; 2],
    /// Losses and damage: the truth, both sides (tick, text, side of the unit hit).
    chronology: Vec<storm_scenario::log::Line>,
    /// Decisions of the AI commanders, oldest first.
    ai: Vec<DebriefDecision>,
    /// End of the simulation and verdict (lot 131).
    end: EndView,
    /// Point 27.26: the game runs on and Ares mode is off: only what the player's side knows is
    /// given (its objectives, units, journal); the AI's decisions and the enemy's truth wait for
    /// the end.
    hidden: bool,
}

/// Debriefing (lot P9.8, S-05): objectives judged by the referee, losses on both sides, the
/// chronology of losses and the AI's decisions. Losses, munitions and damage details come from
/// `sim_losses`.
#[tauri::command(async)]
pub fn sim_debrief(sim: tauri::State<'_, Sim>, god: Option<bool>) -> Result<Debrief, String> {
    let god = god.unwrap_or(false);
    use storm_core::engine::missions::{ObjectiveKind as O};
    let base = sim.base.clone().ok_or("engine not running")?;
    let names = sim.names();
    let title = sim.info.lock().map(|i| crate::names::tx(&i.scenario)).unwrap_or_default();
    sim.inspect(move |e| {
        // Point 27.26: before the end and outside Ares mode, the player's side only.
        let hidden = !god && e.ended().is_none();
        let shown = |side: u8| !hidden || side == PLAYER_SIDE;
        let objectives: Vec<DebriefObjective> = e.objectives().iter().filter(|o| shown(o.side)).map(|o| DebriefObjective {
            side: o.side, name: crate::names::tx(&o.name),
            kind: match o.kind { O::Hold { .. } => "obj.hold", O::Take { .. } => "obj.take", O::Deny { .. } | O::DenyAtMost { .. } => "obj.deny", O::Destroy { .. } => "obj.destroy", O::Protect { .. } => "obj.protect", O::Endure { .. } => "obj.endure", O::Neutralize { .. } => "obj.neutralize" }.into(),
            status: status_key(e, o).into(),
            value: o.value, phase: o.phase,
        }).collect();
        let mut score = e.scores();
        if hidden { score[usize::from(PLAYER_SIDE == 0)] = 0.0; }
        let mut units = [[0u32; 2]; 2];
        // Point 26.33: the neutrals count on neither side.
        for u in e.units().into_iter().filter(|u| !u.neutral() && shown(u.side)) {
            let s = usize::from(u.side);
            units[s][0] += 1;
            if u.alive { units[s][1] += 1; }
        }
        let pname = |p: u32| base.platforms.get(p as usize).map(|p| crate::names::tx(&p.name)).unwrap_or_default();
        let mut chronology: Vec<storm_scenario::log::Line> = storm_scenario::log::lines(e, &names, &pname, if hidden { Some(PLAYER_SIDE) } else { None }, 100_000, lang())
            .into_iter().filter(|l| matches!(l.kind, "perte" | "avarie" | "touche")).collect();
        let n = chronology.len();
        if n > 400 { chronology.drain(..n - 400); }
        // Units lost without a combat event (an aircraft out of fuel, a crash): at the end, no time.
        use storm_core::engine::combat::{Effect as VE, HitResult};
        use storm_core::engine::weapons::{Event, Outcome};
        let mut killed = std::collections::BTreeSet::new();
        for ev in e.engagements() {
            match ev {
                Event::Effect { target, outcome: Outcome::Killed, .. } => { killed.insert(*target); }
                Event::DirectResult { target, result: HitResult::Hit { effect: VE::Killed | VE::Exploded, .. }, .. } => { killed.insert(*target); }
                Event::Sunk { unit, .. } => { killed.insert(*unit); }
                _ => {}
            }
        }
        for u in e.units().into_iter().filter(|u| !u.alive && !killed.contains(&u.id) && shown(u.side)) {
            let name = names.get(&u.id.0).map(|n| crate::names::tx(n)).unwrap_or_else(|| pname(u.platform));
            chronology.push(storm_scenario::log::Line { burst: None, unit: None, tick: u64::MAX, text: t("deb.lost_other", &[&name]), own: u.side == PLAYER_SIDE, kind: "perte" });
        }
        let ai = e.decisions().iter().filter(|_| !hidden).map(|d| DebriefDecision {
            tick: d.tick.0, side: d.side,
            level: match d.level { storm_core::engine::ai::Level::Theatre => "theatre", storm_core::engine::ai::Level::Operational => "operational", storm_core::engine::ai::Level::Tactical => "tactical" }.into(),
            text: auto_text(&d.text, &names).unwrap_or_else(|| storm_scenario::i18n::msg(lang(), &d.text)),
        }).collect();
        let mut end = end_view(e);
        // The verdict now and the political scores come from the truth of both sides.
        if hidden { end.winner = None; end.decisive = false; end.political = None; }
        Debrief { title, tick: e.tick().0, start: e.start(), objectives, score, units, chronology, ai, end, hidden }
    })
}

/// Safety end (lot 131, decision of P): when a scenario sets no end, 96 simulated hours.
pub const DEFAULT_MAX_HOURS: f64 = 96.0;

/// An objective as the referee counts it (lot 131): its final judgement once the simulation has
/// ended; before, only what is decided for good ("tenir", "interdire", "protéger" stay pending).
fn status_key(e: &Engine, o: &storm_core::engine::missions::Objective) -> &'static str {
    use storm_core::engine::missions::Status;
    let s = match e.ended() {
        Some(r) => r.status.iter().find(|(id, _)| *id == o.id).map(|(_, s)| *s).unwrap_or_else(|| e.objective_verdict(o, false)),
        None => e.objective_verdict(o, false),
    };
    match s { Status::Pending => "pending", Status::Achieved => "achieved", Status::Failed => "failed" }
}

#[derive(serde::Serialize, Clone)]
pub struct EndView {
    /// End planned (tick) and whether it is the safety limit.
    at: Option<u64>,
    safety: bool,
    /// Conditions set by the scenario: (dictionary key, value).
    rules: Vec<(String, String)>,
    /// Once reached: tick, reason (dictionary key), side concerned.
    ended: Option<u64>,
    reason: String,
    side: Option<u8>,
    /// Verdict, now or at the end: winner (none: draw) and decisive.
    winner: Option<u8>,
    decisive: bool,
    /// Political scores of blue and red, with the geopolitics on (lot P12.6).
    political: Option<[f64; 2]>,
}

fn end_view(e: &Engine) -> EndView {
    use storm_core::engine::ends::{EndReason as R, Sides};
    let s = e.end_spec();
    let mut rules = Vec::new();
    if let Some(d) = s.decided { rules.push(("end.rule.objectives".into(), match d { Sides::Blue => "blue", Sides::Red => "red", Sides::Either => "any", Sides::Both => "both" }.into())); }
    if let Some(m) = s.margin { rules.push(("end.rule.margin".into(), format!("{m}"))); }
    if let Some((p, d)) = s.attrition { rules.push((if d == 0 { "end.rule.attrition" } else { "end.rule.attrition_dom" }.into(), format!("{}", (p * 100.0).round()))); }
    if let Some(q) = s.quiet { rules.push(("end.rule.quiet".into(), format!("{}", q.0 as f64 * storm_core::time::TICK_S / 3600.0))); }
    let (ended, reason, side) = match e.ended() {
        Some(r) => {
            let (k, side) = match r.reason { R::Time => ("end.why.time", None), R::Safety => ("end.why.safety", None), R::Decided { side } => ("end.why.decided", Some(side)),
                R::Margin { side } => ("end.why.margin", Some(side)), R::Attrition { side } => ("end.why.attrition", Some(side)), R::Quiet => ("end.why.quiet", None),
                R::Political { side } => ("end.why.political", Some(side)), R::Event { winner } => ("end.why.event", winner) };
            (Some(r.tick.0), k.to_string(), side)
        }
        None => (None, String::new(), None),
    };
    let v = e.verdict();
    EndView { at: s.at.map(|t| t.0), safety: s.safety, rules, ended, reason, side, winner: v.winner, decisive: v.decisive, political: e.political_scores() }
}

/// End of the simulation (lot 131): what is planned, and whether it is reached (polled by the map).
#[tauri::command(async)]
pub fn sim_end(sim: tauri::State<'_, Sim>) -> Result<EndView, String> { sim.inspect(end_view) }

#[tauri::command(async)]
pub fn sim_subscribe(sim: tauri::State<'_, Sim>, channel: Channel<InvokeResponseBody>) -> Result<(), String> {
    sim.send(Ctl::Subscribe(channel))
}

/// Messages for the player that do not come from a command (registry V0b): terrain faults,
/// automatic saves, engine stop. Taken by the main window (`sim_alerts`).
static ALERTS: Mutex<Vec<Alert>> = Mutex::new(Vec::new());

#[derive(Clone, serde::Serialize)]
pub struct Alert {
    /// "terrain", "autosave" (done), "save" (failed), "engine" (stopped on an error).
    kind: &'static str,
    text: String,
}

/// Queues a message for the player (and writes it to the diagnostic log).
fn alert(kind: &'static str, text: String) {
    crate::diag::log(if kind == "autosave" { "save" } else { "error" }, &text);
    if let Ok(mut a) = ALERTS.lock()
        && a.len() < 50
    {
        a.push(Alert { kind, text });
    }
}

/// Messages for the player since the last call (registry V0b).
#[tauri::command]
pub fn sim_alerts() -> Vec<Alert> {
    ALERTS.lock().map(|mut a| std::mem::take(&mut *a)).unwrap_or_default()
}

/// Clock as the engine thread last left it: paused, tick (for windows without the frame stream).
static CLOCK: Mutex<(bool, u64)> = Mutex::new((true, 0));

#[derive(serde::Serialize)]
pub struct ClockView { paused: bool, tick: u64 }

/// Whether the time runs, and the simulated tick (lot P9.8: briefing window).
#[tauri::command(async)]
pub fn sim_clock() -> Result<ClockView, String> {
    let c = CLOCK.lock().map_err(|_| "clock lock")?;
    Ok(ClockView { paused: c.0, tick: c.1 })
}

/// `paused`: pause or run; `level`: index in the compression levels (×1 … max).
#[tauri::command(async)]
pub fn sim_control(sim: tauri::State<'_, Sim>, paused: Option<bool>, level: Option<usize>) -> Result<(), String> {
    // Lot V0d: the simulation stays paused while the replay is on the map.
    if paused == Some(false) && crate::replay::is_open() { return Err(t("replay.no_orders", &[])); }
    if let Some(p) = paused {
        sim.send(Ctl::Pause(p))?;
    }
    if let Some(l) = level {
        sim.send(Ctl::Level(l))?;
    }
    Ok(())
}

/// Orders from the interface. `kind`: "goto" (lat, lon in degrees, speed in m/s or the unit's
/// maximum) or "stop". `seq` is echoed in the frames once the order has reached the engine.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn sim_order(sim: tauri::State<'_, Sim>, seq: u32, unit: u32, kind: String, lat: Option<f64>, lon: Option<f64>, speed: Option<f64>,
                 level: Option<String>, launcher: Option<u16>, contact: Option<u32>, salvo: Option<u32>, alt: Option<f64>, mission: Option<u32>,
                 radius: Option<f64>, target: Option<u32>) -> Result<(), String> {
    // Lot V0d: while the replay is on the map, no order goes to the running simulation.
    if crate::replay::is_open() { return Err(t("replay.no_orders", &[])); }
    use storm_core::engine::weapons::{Aim, RoeLevel};
    let id = UnitId(unit);
    // Lot P6.10: orders to a formation (`unit` is then the formation number).
    if let Some(rest) = kind.strip_prefix("formation_") {
        let cmd = match rest {
            "goto" => Command::FormationGoto { formation: unit, lat: lat.ok_or("lat")? * DEG, lon: lon.ok_or("lon")? * DEG, speed: speed.unwrap_or(f64::INFINITY) },
            "stop" => Command::FormationStop { formation: unit },
            // Lot P9.3: every vehicle of the formation attacks the contact.
            "attack" => {
                let c = contact.ok_or("contact")?;
                let members = sim.inspect(move |e| e.formations().get(unit as usize).map(|f| f.units.clone()))?.ok_or("unknown formation")?;
                for m in members { sim.send(Ctl::Order(seq, Command::Attack { unit: m, contact: c }))?; }
                return Ok(());
            }
            // Lot P9.3 bis: the whole formation on the roads or across country.
            "roads" => {
                let on = level.as_deref() != Some("off");
                let members = sim.inspect(move |e| e.formations().get(unit as usize).map(|f| f.units.clone()))?.ok_or("unknown formation")?;
                for m in members { sim.send(Ctl::Order(seq, Command::SetRoads { unit: m, roads: on }))?; }
                return Ok(());
            }
            // Lot V0d (F-24): a group commanded as a unit: speed, mission, leaving its mission.
            "speed" | "assign" | "leave" => {
                let members = sim.inspect(move |e| e.formations().get(unit as usize).map(|f| f.units.clone()))?.ok_or("unknown formation")?;
                for m in members {
                    let c = match rest {
                        "speed" => Command::SetSpeed { unit: m, speed: speed.ok_or("speed")? },
                        "assign" => { let mid = mission.ok_or("mission")?; note_reassign(&sim, m, mid)?; Command::AssignMission { unit: m, mission: mid } }
                        _ => Command::LeaveMission { unit: m },
                    };
                    sim.send(Ctl::Order(seq, c))?;
                }
                return Ok(());
            }
            "roe" | "smoke" => {
                // Given to every vehicle of the formation.
                let k = level.clone().unwrap_or_default();
                let roe = if rest == "roe" { Some(RoeLevel::parse(&k).ok_or_else(|| format!("unknown rules of engagement {k}"))?) } else { None };
                let members = sim.inspect(move |e| e.formations().get(unit as usize).map(|f| f.units.clone()))?.ok_or("unknown formation")?;
                for m in members {
                    sim.send(Ctl::Order(seq, match roe { Some(level) => Command::SetRoe { unit: m, level }, None => Command::PopSmoke { unit: m } }))?;
                }
                return Ok(());
            }
            k => return Err(format!("unknown formation order {k}")),
        };
        return sim.send(Ctl::Order(seq, cmd));
    }
    let cmd = match kind.as_str() {
        "smoke" => Command::PopSmoke { unit: id },
        // Lot P9.3: attack a contact with whatever reaches it, closing in if needed; cancel it.
        "attack" => Command::Attack { unit: id, contact: contact.ok_or("contact")? },
        // Registry 46.16 (P, 19/12/2026): escort a contact (`contact`) or a unit of the side (`target`).
        "follow" => {
            use storm_core::engine::follow::FollowTarget;
            let target = match (contact, target) { (Some(c), _) => FollowTarget::Contact(c), (None, Some(u)) => FollowTarget::Unit(UnitId(u)), _ => return Err("target".into()) };
            Command::Follow { unit: id, target }
        }
        "cancel_attack" => Command::CancelAttack { unit: id },
        // Lot P9.5: the unit drops its own rules and inherits them again.
        "clear_roe" => Command::ClearRoe { unit: id },
        "roads" => Command::SetRoads { unit: id, roads: level.as_deref() != Some("off") },
        // Lot P9.4: join a mission of its side, or leave its mission.
        "assign" => {
            let mid = mission.ok_or("mission")?;
            // P, 20/12/2026 (TA-02): say why the simulation would refuse it (it was silent).
            let why = sim.inspect(move |e| {
                use storm_core::engine::{missions::MissionKind, Motion};
                let air = e.unit(id).is_some_and(|u| matches!(u.motion, Motion::Air(_)));
                match e.missions().get(&mid).map(|m| &m.kind) {
                    Some(MissionKind::GroundDefend { .. } | MissionKind::GroundDelay { .. } | MissionKind::Screen { .. }) if air => Some("order.air_ground_mission"),
                    Some(MissionKind::Tanker { .. }) if !e.is_tanker(id) => Some("order.not_tanker"),
                    _ => None,
                }
            })?;
            if let Some(k) = why { return Err(t(k, &[])); }
            note_reassign(&sim, id, mid)?;
            Command::AssignMission { unit: id, mission: mid }
        }
        "leave" => Command::LeaveMission { unit: id },
        // Lot P9.3 bis: ordered speed (m/s), or a share of the unit's top speed; altitude (m,
        // negative: depth of a submarine).
        "speed" => Command::SetSpeed { unit: id, speed: speed.ok_or("speed")?.max(0.0) },
        "speed_share" => {
            let share = speed.ok_or("speed")?.clamp(0.0, 1.0);
            let top = sim.inspect(move |e| e.unit(id).map(|u| u.max_speed))?.ok_or("unknown unit")?;
            Command::SetSpeed { unit: id, speed: share * top }
        }
        "altitude" => Command::SetAltitude { unit: id, alt: alt.ok_or("alt")? },
        // Lot P5.10: fire a salvo at a contact, rules of engagement, jamming.
        "fire" => Command::Fire { unit: id, launcher: launcher.ok_or("launcher")?, aim: Aim::Contact(contact.ok_or("contact")?), salvo: salvo.unwrap_or(1).max(1) },
        // Lot P10.96: send a loitering munition to search a zone (centre in degrees, radius in m).
        "loiter" => Command::Fire { unit: id, launcher: launcher.ok_or("launcher")?,
            aim: Aim::Area { lat: lat.ok_or("lat")? * DEG, lon: lon.ok_or("lon")? * DEG, radius: radius.ok_or("radius")?.clamp(300.0, 10_000.0) }, salvo: salvo.unwrap_or(1).max(1) },
        "roe" => {
            let k = level.ok_or("level")?;
            Command::SetRoe { unit: id, level: RoeLevel::parse(&k).ok_or_else(|| format!("unknown rules of engagement {k}"))? }
        }
        "jam" => Command::SetJamming { unit: id, on: level.as_deref() == Some("on") },
        // Lot M30a (point 27.22): one kind of jammer (`launcher` = its kind).
        "jam_one" => Command::SetJammer { unit: id, kind: launcher.ok_or("kind")?.min(255) as u8, on: level.as_deref() == Some("on") },
        // Lot P7.8: radio silence ("on") or transmit again ("off").
        "radio" => Command::SetRadioSilence { unit: id, on: level.as_deref() == Some("on") },
        "goto" => {
            // Registry 46.9 (P, 18/12/2026): a Go to with no speed kept nothing of the speed the
            // player had set, and an aircraft took it as its top speed (full afterburner, so wide
            // turns and an empty tank). An aircraft now keeps its ordered speed, or flies at
            // cruise speed without one; other units still go at their top speed.
            let speed = match speed {
                Some(v) => v,
                None => sim.inspect(move |e| e.unit(id).and_then(|u| match u.motion {
                    Motion::Air(i) => e.air_model(i).map(|m| if u.cmd_spd.is_finite() && u.cmd_spd > 0.0 && u.alt > 0.0 { u.cmd_spd } else { m.v_cruise(u.alt.max(u.cmd_alt)) }),
                    _ => None,
                }))?.unwrap_or(f64::INFINITY),
            };
            Command::Goto { unit: id, lat: lat.ok_or("lat")? * DEG, lon: lon.ok_or("lon")? * DEG, speed }
        }
        "stop" => Command::Stop { unit: id },
        // Registry 27.3: an aircraft stays on the ground at its base, or takes off (after its turnaround).
        "stay_ground" => Command::StayOnGround { unit: id },
        // Registry 29.1: an aircraft in flight returns to its base or lands on its ship, then
        // resumes its mission after its turnaround (unlike "stay_ground", which keeps it there).
        "rtb" => Command::ReturnToBase { unit: id },
        "take_off" => Command::TakeOff { unit: id },
        // Registry 24.29: an underwater drone carried by a ship is put in the water, or recovered.
        "launch_uuv" => Command::LaunchUuv { unit: id },
        "recover_uuv" => Command::RecoverUuv { unit: id },
        // Lot P20.10: board the carrier `target`; a carrier sets its passengers down once stopped,
        // or an aircraft drops them over (lat, lon) in degrees.
        "embark" => Command::Embark { unit: id, carrier: UnitId(target.ok_or("target")?) },
        "disembark" => Command::Disembark { carrier: id },
        "airdrop" => Command::Airdrop { carrier: id, lat: lat.ok_or("lat")? * DEG, lon: lon.ok_or("lon")? * DEG },
        "disembark_at" => Command::DisembarkAt { carrier: id, lat: lat.ok_or("lat")? * DEG, lon: lon.ok_or("lon")? * DEG },
        // Lot M11: lay mines of a launcher in a zone (centre in degrees, radius m, number `salvo`).
        "lay_mines" => Command::LayMines { unit: id, launcher: launcher.ok_or("launcher")?, lat: lat.ok_or("lat")? * DEG, lon: lon.ok_or("lon")? * DEG,
            radius: radius.ok_or("radius")?, count: salvo.unwrap_or(u32::MAX).max(1) },
        // Lot M12: replenish from a friendly ship carrying fuel; dip the sonar at a point.
        "replenish" => Command::Replenish { unit: id, tanker: UnitId(target.ok_or("target")?) },
        "dip" => Command::Dip { unit: id, lat: lat.ok_or("lat")? * DEG, lon: lon.ok_or("lon")? * DEG },
        // Point 27.19: blow the bridge nearest to the point (the engine checks the unit stands by it).
        "demolish_bridge" => {
            let (la, lo) = (lat.ok_or("lat")? * DEG, lon.ok_or("lon")? * DEG);
            let net = sim.roads.as_deref().ok_or("no road network")?;
            let (section, _) = *net.bridges_near(la, lo, storm_core::engine::DEMOLITION_RANGE).first().ok_or("no bridge here")?;
            Command::DemolishBridge { unit: id, section }
        }
        "emcon" => {
            let k = level.ok_or("level")?;
            Command::SetEmcon { unit: id, level: storm_core::engine::sense::Emcon::parse(&k).ok_or_else(|| format!("unknown emission state {k}"))? }
        }
        k => return Err(format!("unknown order {k}")),
    };
    sim.send(Ctl::Order(seq, cmd))
}

// ---- Environment, unit card, ocean (lot P3.10) ------------------------------------------------

/// Month (1–12) of a Unix time (UTC), proleptic Gregorian calendar.
pub fn month_of(unix_s: f64) -> u32 {
    let z = (unix_s / 86_400.0).floor() as i64 + 719_468;
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    (if mp < 10 { mp + 3 } else { mp - 9 }) as u32
}

#[derive(serde::Serialize)]
pub struct EnvView {
    tick: u64,
    utc: f64,
    /// Sub-solar point (degrees): drives the night shading.
    sun_lat: f64,
    sun_lon: f64,
    /// At the queried point: Sun and Moon altitudes (degrees), Moon illuminated fraction.
    sun_alt: f64,
    moon_alt: f64,
    moon_illum: f64,
    /// Weather at the queried point (wind from, degrees; m/s; m; °C; mm/h).
    wind_from: f64,
    wind_speed: f64,
    visibility: f64,
    cloud_cover: f64,
    precip: String,
    precip_rate: f64,
    temperature: f64,
    /// Weather zones and fronts over the point (lot P15).
    here: Vec<String>,
}

fn precip_name(p: storm_core::weather::Precip) -> String {
    match p { storm_core::weather::Precip::None => String::new(), storm_core::weather::Precip::Rain => t("precip.rain", &[]), storm_core::weather::Precip::Snow => t("precip.snow", &[]) }
}

/// Simulated date, Sun and Moon, weather at a point (degrees) and the zones over it.
#[tauri::command(async)]
pub fn sim_env(sim: tauri::State<'_, Sim>, lat: f64, lon: f64) -> Result<EnvView, String> {
    sim.inspect(move |e| {
        let (t, utc) = (e.tick(), e.utc());
        let (la, lo) = (lat * DEG, lon * DEG);
        let (sun_alt, moon_alt, _) = storm_core::astro::sun_moon_altitudes(la, lo, utc);
        let (slat, slon) = storm_core::astro::subsolar(utc);
        let w = e.weather();
        let c = w.at(t, la, lo);
        let here = w.zones.iter().filter(|z| z.weight(t, la, lo).0 >= 0.2).map(|z| crate::names::tx(&z.name)).collect();
        EnvView { tick: t.0, utc, sun_lat: slat / DEG, sun_lon: slon / DEG, sun_alt: sun_alt / DEG, moon_alt: moon_alt / DEG,
                  moon_illum: storm_core::astro::moon_illumination(utc), wind_from: c.wind_from / DEG, wind_speed: c.wind_speed,
                  visibility: c.visibility, cloud_cover: c.cloud_cover, precip: precip_name(c.precip), precip_rate: c.precip_rate,
                  temperature: c.temperature, here }
    })
}

/// Weather field over a box (degrees), `nx` × `ny` cells, and a grid of `bx` × `by` wind barbs (lot P15).
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn sim_weather(sim: tauri::State<'_, Sim>, lon0: f64, lat0: f64, lon1: f64, lat1: f64, nx: usize, ny: usize, bx: usize, by: usize) -> Result<storm_scenario::weather_view::WeatherField, String> {
    // The weather is copied out of the engine thread and sampled here, not to slow the run.
    let (tick, w) = sim.inspect(|e| (e.tick(), e.weather().clone()))?;
    Ok(storm_scenario::weather_view::field(&w, tick, [lon0, lat0, lon1, lat1], (nx, ny), (bx, by)))
}

#[derive(serde::Serialize)]
pub struct SensorRow {
    name: String,
    /// Key of the sensor in the base, for its sheet (lot D1); empty when not found.
    key: String,
    /// Dictionary key of the kind: "sensor.radar", "sensor.esm", "sensor.visual"…
    kind: String,
    on: bool,
    /// Radiates when on.
    emits: bool,
    range_km: f64,
    /// Radar: range (km) at one chance in two per scan against 5 m² head-on; 0 otherwise.
    r50_km: f64,
}

/// Point 3.10 (lot M28): the ship as drawn in its compartment view, from the base (published
/// dimensions, draught, helicopters, stores and the places of its guns) and the engine (where its
/// radars and sonars stand in the damage model).
#[derive(serde::Serialize, Default, Debug, PartialEq)]
pub struct HullProfile {
    /// Published length, beam and draught (m; 0 when unknown).
    length: f64,
    beam: f64,
    draught: f64,
    /// Slices of the damage model (0 fore, 1 centre, 2 machinery, 3 aft) holding a radar: its masts.
    radar_slices: Vec<u8>,
    /// Medium or large guns (range 8 km or more) at the bow, at the stern.
    gun_bow: bool,
    gun_stern: bool,
    /// Missile cells (surface-to-air and land-attack missiles) and anti-ship missiles (canisters).
    cells: u32,
    canisters: u32,
    /// Helicopters carried and whether it has a hangar (a deck alone otherwise).
    helicopters: u32,
    hangar: bool,
    /// A bow or hull sonar; a towed array.
    bow_sonar: bool,
    towed_array: bool,
}

/// Point 3.10 (lot M28): the drawing profile of a ship.
pub(crate) fn hull_profile(e: &Engine, base: &Base, id: UnitId) -> Option<HullProfile> {
    use storm_core::engine::sense::SensorKind;
    let u = e.unit(id)?;
    if !matches!(u.motion, Motion::Sea(_)) { return None; }
    let p = base.platforms.get(u.platform as usize)?;
    let ph = base.physics.get(&p.key);
    let v = |t: &Option<storm_data::Traced<f64>>| t.as_ref().map_or(0.0, |x| x.value);
    let mut h = HullProfile { length: v(&p.length), beam: v(&p.width), draught: ph.map_or(0.0, |x| v(&x.draught)), ..Default::default() };
    if let Some(d) = ph.and_then(|x| x.helicopters.as_ref()) { h.helicopters = d.value.count; h.hangar = d.value.hangar; }
    let fits = e.fits(id);
    for &(i, slice) in e.sensor_places(id) {
        let Some(m) = fits.get(usize::from(i)).and_then(|f| e.sensor_model(f.model)) else { continue };
        if m.kind == SensorKind::Radar && !h.radar_slices.contains(&slice) { h.radar_slices.push(slice); }
    }
    h.radar_slices.sort_unstable();
    for f in fits {
        let Some(m) = e.sensor_model(f.model) else { continue };
        if matches!(m.kind, SensorKind::SonarActive | SensorKind::SonarPassive) {
            if m.sonar.is_some_and(|s| s.depth > 0.0) { h.towed_array = true; } else { h.bow_sonar = true; }
        }
    }
    let kind = |k: &str| base.weapons.iter().find(|w| w.key == k).map(|w| w.kind.as_str()).unwrap_or("");
    let mut groups: Vec<&str> = Vec::new();
    for s in ph.map(|x| x.stores.as_slice()).unwrap_or_default() {
        let wp = base.weapon_physics.get(&s.weapon);
        if wp.is_some_and(|w| w.class == Some(storm_data::WeaponClass::Gun) && w.range_max.as_ref().is_some_and(|r| r.value >= 8000.0)) {
            // Its place from its firing arcs (mount-arc-v1); all round: the bow (main-gun-bow-v1).
            let (fwd, aft) = ((s.arcs & 0xF00F).count_ones(), (s.arcs & 0x0FF0).count_ones());
            if s.arcs != 0 && s.arcs != u16::MAX && aft > fwd { h.gun_stern = true; } else { h.gun_bow = true; }
            continue;
        }
        let k = kind(&s.weapon);
        let n = match &s.group {
            // Shared cells: the group's capacity, once.
            Some(g) => { if groups.contains(&g.as_str()) { 0 } else { groups.push(g); ph.and_then(|x| x.store_groups.iter().find(|x| x.key == *g)).map_or(0, |x| x.capacity.value) } }
            None => s.count.value,
        };
        if k.starts_with("surface-to-air-missile") || k.starts_with("land-attack-cruise-missile") { h.cells += n; }
        else if k.starts_with("anti-ship-missile") { h.canisters += n; }
    }
    Some(h)
}

#[derive(serde::Serialize)]
pub struct UnitCard {
    /// Engine key of the platform ("dbs:aircraft:ka-29"), for its picture (lot P10.107).
    platform_key: String,
    /// Kind of platform in the interface language ("char de bataille", "frigate"…) and its nations.
    category: String,
    nations: String,
    /// Lot M14: family of hull drawn in the compartment view ("frigate", "carrier"…; empty off the sea).
    hull_kind: String,
    /// Lot M15 (point 3.10): ship with a ski-jump bow, drawn on its compartment view.
    ski_jump: bool,
    /// Point 3.10 (lot M28): what the base and the engine say of the ship, for its own drawing in
    /// the compartment view; none off the sea.
    hull_profile: Option<HullProfile>,
    /// Emission state as a dictionary key ("emcon.silent"…) and sensors (lot P4.8).
    emcon: String,
    sensors: Vec<SensorRow>,
    id: u32,
    alive: bool,
    lat: f64,
    lon: f64,
    alt: f64,
    hdg: f64,
    spd: f64,
    vs: f64,
    /// Kind of model: "air", "sea", "ground" or "kinematic".
    kind: String,
    fuel: f64,
    fuel_max: f64,
    /// Fuel at which an aircraft turns home (0 without a base).
    bingo: f64,
    /// Lot M15 (point 24.36): electric aircraft, whose `fuel`, `fuel_max` and `bingo` are the
    /// battery's energy (J), not a mass of fuel (kg).
    electric: bool,
    battery: f64,
    battery_max: f64,
    /// Registry 27.9: air-independent store of a conventional submarine (J, 0 without AIP), and
    /// what it still lasts (s) at the plant's top speed `aip_speed` (m/s).
    aip: f64,
    aip_max: f64,
    aip_left: f64,
    aip_speed: f64,
    task: String,
    /// Lot P5.10: rules of engagement, weapons, jammers, damage.
    roe: String,
    weapons: Vec<WeaponRow>,
    jamming: Option<bool>,
    /// Lot M30a (point 27.22): each kind of jammer the unit carries (`JAM_RADAR`…) and whether it
    /// is on, each with its own switch.
    jammers: Vec<(u8, bool)>,
    damage: Option<DamageView>,
    /// Lot P6.10: protection, fire control, direct-fire weapons and damage of a combat vehicle.
    vehicle: Option<VehicleView>,
    /// Formation the unit belongs to (number, name).
    formation: Option<(u32, String)>,
    /// Lot P7.8: communication means and place in its side's network.
    comms: Option<CommsView>,
    /// Lot P9.3: contact it is ordered to attack.
    attack: Option<u32>,
    /// Lot P11.5.g: GNSS state as a dictionary key, for drones, ships and units under jamming.
    gnss: Option<String>,
    /// Satellite link (lot P11.6.g).
    satlink: Option<String>,
    /// Lot P9.3 bis: ordered speed and altitude, top speed, ceiling (aircraft), deepest and
    /// snorkel depths (submarines), all SI.
    cmd_spd: f64,
    cmd_alt: f64,
    max_spd: f64,
    /// Registry 46.11: typical speeds of the unit (key, m/s), slowest first, for the speed buttons.
    speed_marks: Vec<(&'static str, f64)>,
    /// Registry 46.23: what the unit escorts (C22, a unit's name), if it has an escort order.
    escort: Option<String>,
    ceiling: f64,
    max_depth: f64,
    snorkel: f64,
    /// Point 25.11: deepest depth the sea floor allows where the submarine is (m, negative) and
    /// depth of the floor (m, positive); 0 without ocean data or for another unit.
    seabed_limit: f64,
    seabed_floor: f64,
    /// Ground vehicle told to keep off the roads.
    off_road: bool,
    /// Lot P9.5: where its rules of engagement come from, in words ("mission CAP-1").
    roe_from: String,
    /// Whether the unit has rules of its own (it can drop them and inherit again).
    roe_own: bool,
    /// Lot P9.5: rules in force against air, surface, subsurface and land contacts, and the
    /// unit's own domain settings (0 inherit, 1 free, 2 tight, 3 hold).
    roe_dom: [String; 4],
    roe_dom_own: [u8; 4],
    /// Point 26.2: air tactics of an aircraft (crank, notch, emission control by threat, attack
    /// profile): whether each is on for it, and its own settings (0 inherit, 1 on, 2 off).
    air_tactics: Option<[bool; 4]>,
    air_tactics_own: [u8; 4],
    /// Registry 53.2: game rules of the air tactics (radar_battery 48.15, plan_first 48.17) of an
    /// aircraft: whether each is on for it, and its own settings (0 inherit, 1 on, 2 off).
    air_rules: Option<[bool; 2]>,
    air_rules_own: [u8; 2],
    /// Point 26.14: depth reflex of a manned submarine: on for it, and its own setting (0
    /// inherit, 1 on, 2 off).
    sub_reflex: Option<bool>,
    sub_reflex_own: u8,
    /// Lot M31d (point 26.22): field or rocket artillery: its state ("ready", "moving", "setup",
    /// "scooting"), set up at (tick), shoot and scoot in force and its own setting (0 inherit, 1 on, 2 off).
    arty: Option<String>,
    arty_until: Option<u64>,
    scoot: Option<bool>,
    scoot_own: u8,
    /// Lot P9.6 bis: damage of a combat vehicle.
    vdamage: Option<VehDamageView>,
    /// Point 7.7: the unit is commanded by the AI (delegation, allies).
    ai_cmd: bool,
    /// Lot P9.3: effective doctrine: mission (number, name), emission posture asked by its levels
    /// and where it comes from ("mission CAP-1"), reflexes of its side, automatic return at bingo.
    mission: Option<(u32, String)>,
    emcon_want: Option<String>,
    emcon_from: Option<String>,
    reflexes: bool,
    auto_rtb: bool,
    /// Lot P10.92: overall state ("ok", "damaged", "out", "destroyed") and, out of action, the
    /// minutes left before it is back (`None`: not repaired, a vehicle immobilised or disarmed).
    status: &'static str,
    out_min: Option<f64>,
    /// Lot M12: fuel cargo left for the other ships (t), when the unit carries some; whether it
    /// has a dipping sonar and, if so, whether it is lowered (hovering low).
    cargo_t: Option<f64>,
    /// Registry 26.18 (rest): rounds a supply ship carries for the others (`supply`), when any.
    stores: Option<u32>,
    dipping: Option<bool>,
    /// Lot M11: mines laid so far and left to lay by its laying order.
    laying: Option<u32>,
    /// Point 26.12: air logistics of an aircraft (refuelling, relief, reserve), and for a tanker
    /// the fuel it can still give (kg).
    airlog: Option<UnitAirLogView>,
    /// Lot P18.2b: loadout at rearming of one of the player's aircraft whose platform has a
    /// catalog (published configurations, loadout templates).
    rearm: Option<RearmView>,
    /// Lot P20.10: transport of units (carrier aboard, passengers, room used and left).
    transport: Option<TransportView>,
}

/// Lot P20.10: what the unit card says of transport: the carrier the unit is aboard; for a
/// carrier, its passengers, the room used and its capacity (persons, payload t, vehicles), and
/// the set-down order waiting ("disembark" or "airdrop").
#[derive(serde::Serialize)]
pub struct TransportView {
    aboard: Option<String>,
    passengers: Vec<String>,
    persons: [u32; 2],
    mass_t: [f64; 2],
    vehicles: [u32; 2],
    capacity: bool,
    order: Option<&'static str>,
}

fn unit_transport(e: &storm_core::engine::Engine, id: UnitId, names: &BTreeMap<u32, String>) -> Option<TransportView> {
    use storm_core::engine::transport::SetDown;
    let name = |i: UnitId| names.get(&i.0).map(|n| crate::names::tx(n)).unwrap_or_else(|| format!("#{}", i.0));
    let lift = e.lift();
    let cap = lift.cap.get(&id).copied();
    let aboard = e.carrier_of(id);
    let ps: Vec<UnitId> = e.carried().passengers_of(id).map(|s| s.iter().copied().collect()).unwrap_or_default();
    if cap.is_none() && aboard.is_none() && ps.is_empty() { return None; }
    let (mut persons, mut mass, mut vehicles) = (0u32, 0.0, 0u32);
    for p in &ps {
        let l = lift.load.get(p).copied().unwrap_or_default();
        persons += l.persons;
        mass += l.mass_kg;
        if l.vehicle { vehicles += 1; }
    }
    let c = cap.unwrap_or_default();
    Some(TransportView {
        aboard: aboard.map(name),
        passengers: ps.into_iter().map(name).collect(),
        persons: [persons, c.persons], mass_t: [mass / 1000.0, c.mass_kg / 1000.0], vehicles: [vehicles, c.vehicles],
        capacity: cap.is_some(),
        order: lift.set_down.get(&id).map(|s| match s { SetDown::Disembark { .. } => "disembark", SetDown::Drop { .. } => "airdrop", SetDown::DisembarkAt { .. } => "disembark_at" }),
    })
}

/// Lot P18.2b: the configurations an aircraft may be ordered to take at its rearming, the one
/// ordered (None: automatic choice), and what became of the order at its last turnaround: `ok`
/// and the reason in words (refused: why; taken), None while it waits for a landing.
#[derive(serde::Serialize)]
pub struct RearmView { choices: Vec<RearmChoice>, order: Option<u16>, ok: Option<bool>, outcome: Option<String>, grounded: bool }

/// One configuration of the catalog: index, name, from a template, barred to the aircraft's
/// nation, stores in words ("4 × MICA EM").
#[derive(serde::Serialize)]
pub struct RearmChoice { i: u16, name: String, template: bool, barred: bool, stores: String }

/// Point 26.12: what the air logistics does with an aircraft. `state`: "aar_go" (flying to a
/// tanker), "aar_contact" (refuelling), "relieved" (relieved on station, by `other`),
/// "no_relief" (due to leave with no relief), "relief" (relieving `other`), "reserve" (held on
/// the ground in reserve of a continuous patrol), or None; `received` (kg) while refuelling.
#[derive(serde::Serialize)]
pub struct UnitAirLogView { state: Option<&'static str>, other: Option<(u32, String)>, received: f64, tanker: bool, offload: Option<f64> }

#[derive(serde::Serialize)]
pub struct CommsView {
    /// Dictionary key: "net.linked", "net.isolated", "net.silent", or "net.perfect" (side without means).
    state: String,
    /// Path to the root: quality in words, delay (s), hops, next unit, root.
    quality: String,
    delay_s: f64,
    hops: u32,
    via: Option<String>,
    root: Option<String>,
    is_root: bool,
    silent: bool,
    means: Vec<CommRow>,
    /// Order delay setting of the scenario (key "delays.none", "delays.simplified", "delays.realistic").
    delays: String,
}

#[derive(serde::Serialize)]
pub struct CommRow {
    name: String,
    /// Key of the means in the base, for its sheet (lot D1); empty when not found.
    key: String,
    /// Dictionary key: "means.voice", "means.datalink", "means.satcom", "means.weapon_link"…
    role: String,
    /// km; 0: no distance limit.
    range_km: f64,
    quality: String,
    delay_s: f64,
    jam_resistant: bool,
    relay: bool,
}

/// Quality grade in words (imported comm quality code).
fn quality_fr(q: u8) -> &'static str {
    match q { 0 => "netq.none", 1 => "netq.position", 2 => "netq.picture", 3 => "netq.remote_ad", 4 => "netq.bmd", _ => "netq.video" }
}

fn comms_view(e: &Engine, u: &storm_core::engine::Unit, names: &BTreeMap<u32, String>, base: &Base) -> Option<CommsView> {
    use storm_core::engine::comms::{hop_delay, CommRole as R, OrderDelays};
    let c = e.comms();
    let fits = c.fits.get(&u.id)?;
    let name = |id: UnitId| names.get(&id.0).cloned().unwrap_or_else(|| t("unit.n", &[&id.0.to_string()]));
    let means = fits.iter().filter_map(|f| {
        let m = c.models.get(f.model as usize)?;
        let role = match m.role { R::Voice => "means.voice", R::TacticalLink => "means.datalink", R::Satcom => "means.satcom", R::WeaponLink => "means.weapon_link", R::Sonobuoy => "means.sonobuoy", R::Other => "means.other" }.to_string();
        Some(CommRow { name: crate::names::tx(&m.name), key: crate::dbsheet::key_by_name(base, "comm", &m.name), role, range_km: m.range / 1000.0, quality: t(quality_fr(m.quality), &[]), delay_s: hop_delay(m.latency),
                       jam_resistant: m.jam_resistant, relay: f.relay })
    }).collect();
    let silent = c.silent.contains(&u.id);
    let net = c.nets.get(&u.side);
    let root = net.and_then(|n| n.root);
    let reach = c.reach(u.side, u.id);
    let state = if !c.networked.contains(&u.side) { "net.perfect" } else if silent { "net.silent" } else if reach.is_some() { "net.linked" } else { "net.isolated" }.to_string();
    let delays = match c.delays { OrderDelays::None => "delays.none", OrderDelays::Simplified => "delays.simplified", OrderDelays::Realistic => "delays.realistic" }.to_string();
    Some(CommsView {
        state, quality: reach.map_or_else(|| "—".to_string(), |r| t(quality_fr(r.quality), &[])), delay_s: reach.map(|r| r.delay).unwrap_or(0.0),
        hops: reach.map(|r| u32::from(r.hops)).unwrap_or(0), via: reach.and_then(|r| r.via).map(name), root: root.map(name), is_root: root == Some(u.id),
        silent, means, delays,
    })
}

/// One link of a side's network as drawn on the map (lot P7.8): from a unit to the next unit
/// towards the root, with the quality of the unit's path.
#[derive(serde::Serialize)]
pub struct NetLink { a: [f64; 2], b: [f64; 2], q: u8, side: u8 }

#[derive(serde::Serialize)]
pub struct NetView { links: Vec<NetLink>, roots: Vec<[f64; 2]>, isolated: Vec<[f64; 2]>, jammers: Vec<[f64; 2]> }

/// Space (lot P11.3): satellites known to the player (or all in Ares), their positions, the
/// tracks of the chosen families, the footprints of the selected one, the passes over the theatre.
#[tauri::command(async)]
pub fn sim_space(sim: tauri::State<'_, Sim>, god: bool, families: Vec<String>, tracks: bool, selected: Option<u32>, region: Option<String>) -> Result<storm_scenario::space_view::SpaceView, String> {
    let base = sim.base.clone().ok_or("engine not running")?;
    // Registry 26.44: `region`, passes over a region of the theatre (Space window), by the name of
    // the objective; registry 54.5: kept for the log, the automatic stop and the sounds.
    sim_space_region(region.clone());
    sim.inspect(move |e| storm_scenario::space_view::view_named(e, &base, if god { None } else { Some(PLAYER_SIDE) }, &families, tracks, selected, region.as_deref()))
}

/// Registry 54.5: region of the passes chosen in the Space window (« Passages sur »), by the name
/// of the objective: a view option of the player, not simulated state. The interface keeps it in
/// its options (it survives loads and restarts) and passes it on; an objective that no longer
/// exists brings the alerts back to the theatre's reference point.
static SPACE_REGION: Mutex<Option<String>> = Mutex::new(None);
fn space_region() -> Option<String> { SPACE_REGION.lock().ok().and_then(|r| r.clone()) }

/// Sets the region of the passes followed by the alerts (registry 54.5); none or empty: the
/// theatre's reference point.
#[tauri::command]
pub fn sim_space_region(name: Option<String>) {
    let name = name.filter(|n| !n.is_empty());
    if let Ok(mut r) = SPACE_REGION.lock() && *r != name {
        crate::diag::log("space", &format!("passes followed over {}", name.as_deref().unwrap_or("the reference point")));
        *r = name;
    }
}

/// Early warnings given to the player's side (lot P11.7), the last 200: munition, contact of the
/// launch point, estimated point (degrees), error radius (km). For the automatic stop.
type WarningRow = (u32, u32, f64, f64, f64);
#[tauri::command(async)]
pub fn sim_warnings(sim: tauri::State<'_, Sim>) -> Result<Vec<WarningRow>, String> {
    sim.inspect(|e| e.early_warning().warnings.iter().filter(|w| w.side == PLAYER_SIDE)
        .map(|w| (w.munition, w.contact, w.lat / DEG, w.lon / DEG, w.error / 1000.0)).collect())
}

/// Lot P21 bis: the sound events of the player's side (all sides in Ares mode) after the tick
/// `since`, read from the engine's logs; the interface plays the matching recorded sounds.
#[tauri::command(async)]
pub fn sim_sounds(sim: tauri::State<'_, Sim>, god: bool, since: u64) -> Result<Vec<storm_scenario::sound::SoundEvent>, String> {
    let base = sim.base.clone().ok_or("engine not running")?;
    let region = space_region();
    sim.inspect(move |e| {
        let domain_of = |id: UnitId| e.unit(id).and_then(|u| base.platforms.get(u.platform as usize)).map(|p| p.domain);
        // Registry 54.5: the enemy passes over the region chosen in the Space window.
        storm_scenario::sound::events_over(e, &domain_of, if god { None } else { Some(PLAYER_SIDE) }, region.as_deref(), since)
    })
}

/// GNSS on the map (lot P11.5.g): jamming zones known to the player (all in Ares), cells of
/// degraded background quality, the player's drones and ships without a satellite fix.
#[tauri::command(async)]
pub fn sim_gnss(sim: tauri::State<'_, Sim>, god: bool) -> Result<storm_scenario::gnss_view::GnssView, String> {
    let names = sim.names();
    sim.inspect(move |e| storm_scenario::gnss_view::view(e, if god { None } else { Some(PLAYER_SIDE) }, &names))
}

/// Information card of a satellite (lot P11.3 bis), none if the player does not know it.
#[tauri::command(async)]
pub fn sim_sat_card(sim: tauri::State<'_, Sim>, god: bool, sat: u32) -> Result<Option<storm_scenario::space_view::SatCard>, String> {
    let base = sim.base.clone().ok_or("engine not running")?;
    sim.inspect(move |e| storm_scenario::space_view::card(e, &base, if god { None } else { Some(PLAYER_SIDE) }, sat))
}

/// Space intelligence of the player's side (lot P11.4): requests and products received.
#[tauri::command(async)]
pub fn sim_intel(sim: tauri::State<'_, Sim>, god: bool) -> Result<storm_scenario::intel_view::IntelView, String> {
    let base = sim.base.clone().ok_or("engine not running")?;
    sim.inspect(move |e| storm_scenario::intel_view::view(e, &base, if god { None } else { Some(PLAYER_SIDE) }, 60, lang()))
}

/// A request of the player's side for a picture of a circle (centre in degrees, radius km),
/// priority 0 urgent, 1 priority, 2 routine (lot P11.4); returns its number.
#[tauri::command(async)]
pub fn sim_space_request(sim: tauri::State<'_, Sim>, seq: u32, lat: f64, lon: f64, radius_km: f64, priority: u8) -> Result<u32, String> {
    let (free, ok) = sim.inspect(|e| (e.next_space_request_id(PLAYER_SIDE), e.side_can_image(PLAYER_SIDE)))?;
    if !ok { return Err("no imaging satellite".into()); }
    let id = free.max(LAST_SPACE_REQUEST.load(std::sync::atomic::Ordering::Relaxed) + 1);
    LAST_SPACE_REQUEST.store(id, std::sync::atomic::Ordering::Relaxed);
    sim.send(Ctl::Order(seq, Command::SpaceRequest { id, side: PLAYER_SIDE, lat: lat * DEG, lon: lon * DEG, radius: radius_km * 1000.0, priority }))?;
    Ok(id & 0x00ff_ffff)
}
static LAST_SPACE_REQUEST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Cancel a request still waiting (lot P11.4); `id` as returned by `sim_intel` (full id).
#[tauri::command(async)]
pub fn sim_space_cancel(sim: tauri::State<'_, Sim>, seq: u32, id: u32) -> Result<(), String> {
    sim.send(Ctl::Order(seq, Command::SpaceCancel { id }))
}

/// Rule of engagement "space weapons" of the player's side (lot P11.8): 0 forbidden,
/// 1 reversible only, 2 everything.
#[tauri::command(async)]
pub fn sim_space_roe(sim: tauri::State<'_, Sim>, seq: u32, level: u8) -> Result<(), String> {
    sim.send(Ctl::Order(seq, Command::SetSpaceRoe { side: PLAYER_SIDE, level }))
}

/// Registry 26.18: the player's side declares a channel through its own minefields, from
/// (`lat1`, `lon1`) to (`lat2`, `lon2`) (degrees), `width` metres wide (50 to 5 000).
#[tauri::command(async)]
pub fn sim_mine_channel(sim: tauri::State<'_, Sim>, seq: u32, lat1: f64, lon1: f64, lat2: f64, lon2: f64, width: f64) -> Result<(), String> {
    if !(50.0..=5000.0).contains(&width) { return Err(format!("channel width {width} m (50 to 5000)")); }
    sim.send(Ctl::Order(seq, Command::DeclareChannel { side: PLAYER_SIDE, a: (lat1 * DEG, lon1 * DEG), b: (lat2 * DEG, lon2 * DEG), width }))
}

/// Geopolitics and cyber of the player's side (lot P12.6), or of blue in God eyes.
#[tauri::command(async)]
pub fn sim_geo(sim: tauri::State<'_, Sim>, god: bool) -> Result<storm_scenario::geo_view::GeoView, String> {
    let base = sim.base.clone().ok_or("engine not running")?;
    let names = sim.names();
    sim.inspect(move |e| {
        let pname = |i: u32| base.platforms.get(i as usize).map(|p| crate::names::tx(&p.name)).unwrap_or_default();
        let mut v = storm_scenario::geo_view::view(e, &names, &pname, if god { None } else { Some(PLAYER_SIDE) }, lang());
        // Event messages of the scenario in the language of the interface (lot ML1.5).
        for a in &mut v.alerts { a.text = crate::names::tx(&a.text); }
        v
    })
}

/// Territories of the sides and of the neutral countries, for the map layer (lot P12.6).
#[tauri::command(async)]
pub fn sim_geo_territories(sim: tauri::State<'_, Sim>) -> Result<Vec<storm_scenario::geo_view::TerritoryPart>, String> {
    sim.inspect(storm_scenario::geo_view::territories)
}

/// Escalation request of the player's side (`up`), or de-escalation (lot P12.6).
#[tauri::command(async)]
pub fn sim_geo_escalate(sim: tauri::State<'_, Sim>, seq: u32, up: bool) -> Result<(), String> {
    sim.send(Ctl::Order(seq, if up { Command::RequestEscalation { side: PLAYER_SIDE } } else { Command::RequestDeescalation { side: PLAYER_SIDE } }))
}

/// A decision of the menu: 0 statement, 1 diplomatic step, 2 civil measure (lot P12.6).
#[tauri::command(async)]
pub fn sim_geo_decision(sim: tauri::State<'_, Sim>, seq: u32, kind: u8) -> Result<(), String> {
    sim.send(Ctl::Order(seq, Command::GeoDecision { side: PLAYER_SIDE, kind }))
}

/// A cyber operation of the player against a contact (lot P12.6).
#[tauri::command(async)]
pub fn sim_cyber_start(sim: tauri::State<'_, Sim>, seq: u32, kind: u8, contact: u32) -> Result<(), String> {
    sim.send(Ctl::Order(seq, Command::CyberStart { side: PLAYER_SIDE, kind, contact }))
}

/// Cancel a cyber operation still in preparation (lot P12.6).
#[tauri::command(async)]
pub fn sim_cyber_cancel(sim: tauri::State<'_, Sim>, seq: u32, id: u32) -> Result<(), String> {
    sim.send(Ctl::Order(seq, Command::CyberCancel { id }))
}

/// Defensive cyber posture of the player's side: 0 normal, 1 reinforced, 2 maximum (lot P12.6).
#[tauri::command(async)]
pub fn sim_cyber_posture(sim: tauri::State<'_, Sim>, seq: u32, level: u8) -> Result<(), String> {
    sim.send(Ctl::Order(seq, Command::SetCyberPosture { side: PLAYER_SIDE, level }))
}

/// Aim an anti-satellite launcher of the player at a satellite (lot P11.8).
#[tauri::command(async)]
pub fn sim_asat_target(sim: tauri::State<'_, Sim>, seq: u32, unit: u32, sat: u32) -> Result<(), String> {
    sim.send(Ctl::Order(seq, Command::AsatTarget { unit: UnitId(unit), sat }))
}

/// Cancel an anti-satellite order still waiting (lot P11.8).
#[tauri::command(async)]
pub fn sim_asat_cancel(sim: tauri::State<'_, Sim>, seq: u32, id: u32) -> Result<(), String> {
    sim.send(Ctl::Order(seq, Command::AsatCancel { id }))
}

/// Networks of the player's side (or of both sides in God eyes), recomputed every 5 s by the engine.
#[tauri::command(async)]
pub fn sim_networks(sim: tauri::State<'_, Sim>, god: bool) -> Result<NetView, String> {
    sim.inspect(move |e| {
        let c = e.comms();
        let pos = |id: UnitId| e.unit(id).filter(|u| u.alive).map(|u| [u.lon / DEG, u.lat / DEG]);
        let mut v = NetView { links: vec![], roots: vec![], isolated: vec![], jammers: vec![] };
        for (side, net) in &c.nets {
            if !god && *side != PLAYER_SIDE { continue; }
            for (id, r) in &net.reach {
                if let (Some(a), Some(b)) = (pos(*id), r.via.and_then(pos)) { v.links.push(NetLink { a, b, q: r.quality, side: *side }); }
            }
            if let Some(p) = net.root.and_then(pos) { v.roots.push(p); }
            v.isolated.extend(net.isolated.iter().filter_map(|id| pos(*id)));
        }
        for (id, js) in &c.jammers {
            if js.iter().any(|j| j.on) && let Some(u) = e.unit(*id) && u.alive && (god || u.side == PLAYER_SIDE) { v.jammers.push([u.lon / DEG, u.lat / DEG]); }
        }
        v
    })
}

#[derive(serde::Serialize)]
pub struct VehicleView {
    /// Armour (mm RHA) by face — hull front, side, rear; turret front, side, rear; top — against
    /// long rods and against shaped charges.
    ke: [u32; 7],
    ce: [u32; 7],
    /// Reactive armour ("Kontakt-1"…), bricks left, counted in the face values.
    era: Option<String>,
    bricks: u32,
    era_in_armour: bool,
    /// Active protection ("destructive", "brouillage") and charges left; smoke salvos left.
    aps: Option<String>,
    aps_shots: u32,
    smoke: u32,
    /// Fire control in words: range finder, stabiliser, thermal sight, quality (0–100).
    sights: String,
    fire_control: u32,
    class: String,
    crew: u32,
    crew_lost: u32,
    /// Damage in words ("immobilisé", "armement hors service", "optique hors service").
    damage: Vec<String>,
    hits: u32,
    guns: Vec<GunRow>,
}

#[derive(serde::Serialize)]
pub struct GunRow { name: String, kind: String, range_km: f64, practical_km: f64, he: u32, ap: u32, heat: u32, sabot: u32, ready: bool }

fn vehicle_view(e: &Engine, id: UnitId) -> Option<VehicleView> {
    use storm_core::engine::combat::{DKind, Era, VClass};
    let v = e.vehicle(id)?;
    let mm = |a: [f64; 7]| a.map(|x| (x * 1000.0).round() as u32);
    let d = v.damage;
    let mut damage = vec![];
    if d.immobilised { damage.push(t("dmg.immobilised", &[])); }
    if d.weapons_out { damage.push(t("dmg.weapons_out", &[])); }
    if d.optics_out { damage.push(t("dmg.optics_out", &[])); }
    let rf = t(match v.rangefinder { 3 => "rf.laser", 2 => "rf.optical", 1 => "rf.simple", _ => "rf.none" }, &[]);
    let guns = v.guns.iter().filter_map(|g| {
        let m = e.direct_model(g.model)?;
        let kind = match m.kind { DKind::Gun => "dw.gun", DKind::Autocannon => "dw.autocannon", DKind::Atgm { .. } => "dw.atgm", DKind::MachineGun => "dw.mg", DKind::Rocket => "dw.rocket" };
        Some(GunRow { name: crate::names::tx(&m.name), kind: kind.into(), range_km: m.range / 1000.0,
            practical_km: storm_core::engine::combat::practical_range(v, g, m) / 1000.0, he: g.he, ap: g.ap, heat: g.heat, sabot: g.sabot, ready: g.next <= e.tick() })
    }).collect();
    Some(VehicleView {
        ke: mm(v.ke), ce: mm(v.ce),
        era: v.era.map(|x| t(match x { Era::Light => "era.light", Era::Heavy => "era.heavy", Era::Relikt => "era.relikt" }, &[])),
        bricks: v.era_left.iter().map(|&b| u32::from(b)).sum(), era_in_armour: v.era_in_armour.iter().any(|&b| b),
        aps: (v.aps_shots > 0 || v.aps_hard).then(|| t(if v.aps_hard { "aps.hard" } else { "aps.soft" }, &[])), aps_shots: v.aps_shots, smoke: v.smoke,
        sights: format!("{rf} · {}{}", t(if v.stabilised { "sights.stabilised" } else { "sights.unstabilised" }, &[]), if v.thermal { format!(" · {}", t("sights.thermal", &[])) } else { String::new() }),
        fire_control: (v.fire_control * 100.0).round() as u32,
        class: t(match v.class { VClass::Tank { carousel: true } => "vclass.tank_carousel", VClass::Tank { .. } => "vclass.tank", VClass::Carrier => "vclass.carrier", VClass::Light => "vclass.light" }, &[]),
        crew: u32::from(v.crew), crew_lost: u32::from(d.crew_lost), damage, hits: d.hits, guns,
    })
}

#[derive(serde::Serialize)]
pub struct WeaponRow {
    /// Launcher index (for the fire order).
    launcher: u16,
    name: String,
    /// Dictionary key of the kind: "wk.missile", "wk.gun", "wk.rocket"…
    kind: String,
    ready: u32,
    /// Rounds in the mount's reserve and in the magazines.
    reserve: u32,
    /// Maximum range by domain (km): air, surface, land, subsurface.
    range_km: [f64; 4],
    /// Minimum range by target domain (km), point 3.19: the fire menu greys a weapon under it.
    min_km: [f64; 4],
    /// Out of action (damage) or busy with a salvo.
    out: bool,
    busy: bool,
    /// A loitering munition (lot P10.96): it is sent to search a zone.
    loiter: bool,
    /// A naval mine (lot M11): it is laid in a zone.
    mine: bool,
    /// Key of the weapon in the base, for its sheet (lot D1); empty when not found.
    key: String,
    /// Registry 50.7: rounds of this weapon kept from automatic fire (fire reserve), on the
    /// first launcher of the weapon only.
    kept: u32,
}

#[derive(serde::Serialize)]
pub struct DamageView {
    /// Share of the damage points lost, flooding and zones on fire.
    lost: f64,
    flooding: f64,
    fires: u32,
    /// Systems out of action or destroyed, in words.
    systems: Vec<String>,
    /// Lot P9.6 bis: every system with its state ("ok", "down", "destroyed"), grouped
    /// ("sensor", "weapon", "propulsion", "command").
    parts: Vec<PartView>,
    /// Lot M10: the eight zones of a ship (2 × slice + level; slices fore, centre, machinery,
    /// aft; level 0 above the waterline), each 0 intact, 1 hit, 2 wrecked; fire and water in each;
    /// breached bulkheads, broken keel, out of combat. Empty for a vehicle or an installation.
    sections: Vec<u8>,
    fire: Vec<bool>,
    flood: Vec<f32>,
    bulkheads: Vec<bool>,
    keel: bool,
    out_of_combat: bool,
}

#[derive(serde::Serialize)]
pub struct PartView { group: &'static str, name: String, state: &'static str }

/// Damage of a combat vehicle (lot P9.6 bis).
#[derive(serde::Serialize)]
pub struct VehDamageView { immobilised: bool, weapons_out: bool, optics_out: bool, crew_lost: u8, crew: u8, hits: u32,
    /// Lot M26 (point 26.25): silhouette of the top view, and armour per face (mm RHA, base order:
    /// hull front, side, rear, turret front, side, rear, top), kinetic and shaped charge.
    shape: Option<VehShape>, ke: [u32; 7], ce: [u32; 7] }

/// Family of a combat vehicle's top view (lot M26, point 26.25): "tank", "ifv" (tracked or
/// wheeled), "spg", "mrl" or "truck" (trucks, air defence, other light vehicles); its proportions.
/// Lot P20: "infantry" for a team or section on foot (drawn as its persons, `crew` of them).
#[derive(serde::Serialize, Clone, Copy)]
pub struct VehShape { family: &'static str, tracked: bool, turret: bool, length: f64, width: f64, crew: u8 }

/// Silhouette of a ground vehicle with a combat record: its class (a tank tracked, the others
/// wheeled: the reconstructed base has no running gear), and for a
/// light vehicle its indirect weapons (rockets beyond 40 km: a launcher; else a gun).
fn veh_shape(e: &Engine, id: UnitId) -> Option<VehShape> {
    use storm_core::engine::combat::VClass;
    use storm_core::engine::weapons::WeaponKind;
    let v = e.vehicle(id)?;
    let tracked = matches!(v.class, VClass::Tank { .. });
    let indirect = e.arsenal(id).map(|a| a.launchers.iter().filter_map(|l| e.weapon_model(l.weapon)).filter(|w| w.kind == WeaponKind::Indirect)
        .map(|w| w.range_max[2]).fold(0.0_f64, f64::max)).unwrap_or(0.0);
    // Lot P20: a unit carried as persons (an infantry team or section) is no vehicle.
    let infantry = e.lift().load.get(&id).is_some_and(|l| !l.vehicle);
    let family = match v.class {
        _ if infantry => "infantry",
        VClass::Tank { .. } => "tank",
        VClass::Carrier => "ifv",
        VClass::Light if indirect > 40_000.0 => "mrl",
        VClass::Light if indirect > 0.0 => "spg",
        VClass::Light => "truck",
    };
    Some(VehShape { family, tracked, turret: v.turret_h > 0.0, length: v.length, width: v.width, crew: v.crew })
}

/// Name of a sensor in the interface language: the sights of combat vehicles are named by the
/// scenario loader (lot P6) in French ("œil nu", "viseur de jour (laser)", "caméra thermique
/// gén. 2 (laser)"); base sensors keep their own names.
fn sensor_name(name: &str) -> String {
    let (base, laser) = match name.strip_suffix(" (laser)") { Some(b) => (b, true), None => (name, false) };
    let tail = if laser { t("sens.laser", &[]) } else { String::new() };
    if base == "œil nu" { return t("sens.eye", &[]); }
    if base == "viseur de jour" { return t("sens.day", &[]) + &tail; }
    if let Some(g) = base.strip_prefix("caméra thermique gén. ") { return t("sens.thermal", &[g]) + &tail; }
    crate::names::tx(name)
}

/// Unit card: state, stores and task of one unit.
#[tauri::command(async)]
pub fn sim_unit(sim: tauri::State<'_, Sim>, id: u32) -> Result<Option<UnitCard>, String> {
    let base = sim.base.clone().ok_or("engine not running")?;
    let names = sim.names();
    sim.inspect(move |e| {
        let u = e.unit(UnitId(id))?;
        let (kind, fuel_max, battery_max, bingo) = match u.motion {
            // Registry 46.1: the gauge counts the drop tanks fitted.
            Motion::Air(i) => e.air_model(i).map(|m| ("air", m.fuel_max + e.drop_tank_fuel(u.id), 0.0, storm_core::engine::motion::bingo_fuel(m, &u))).unwrap_or(("air", 0.0, 0.0, 0.0)),
            Motion::Sea(i) => e.sea_model(i).map(|m| ("sea", m.fuel_max, m.battery_max, 0.0)).unwrap_or(("sea", 0.0, 0.0, 0.0)),
            Motion::Ground(i) => e.ground_model(i).map(|m| ("ground", m.fuel_max, 0.0, 0.0)).unwrap_or(("ground", 0.0, 0.0, 0.0)),
            Motion::Kinematic => ("kinematic", 0.0, 0.0, 0.0),
        };
        let electric = electric(e, &u);
        let (aip_max, aip_left, aip_speed) = match u.motion {
            Motion::Sea(i) => e.sea_model(i).and_then(|m| {
                let p = m.plants.iter().find(|p| p.store == storm_core::naval::Store::Aip).filter(|_| m.aip_max > 0.0)?;
                let v = p.v_max(u.alt.min(-50.0));
                let flow = p.flow(u.alt.min(-50.0), v);
                Some((m.aip_max, if flow > 0.0 { u.aip.max(0.0) / flow } else { 0.0 }, v))
            }).unwrap_or((0.0, 0.0, 0.0)),
            _ => (0.0, 0.0, 0.0),
        };
        let task = match u.task {
            _ if !u.alive => t("task.destroyed", &[]),
            Task::Idle => t("task.idle", &[]),
            // Registry 46.16: an escort order shows what it escorts.
            Task::Goto { .. } if e.follow_of(u.id).is_some() => {
                use storm_core::engine::follow::FollowTarget;
                let what = match e.follow_of(u.id) {
                    Some(FollowTarget::Contact(c)) => format!("C{c}"),
                    Some(FollowTarget::Unit(x)) => names.get(&x.0).cloned().unwrap_or_else(|| format!("#{}", x.0)),
                    None => String::new(),
                };
                t("task.escort", &[&what])
            }
            Task::Goto { .. } => t("task.goto", &[]),
            Task::Drive { leg, .. } => match e.drive(u.id).and_then(|w| w.get(leg as usize)) {
                Some(p) if p.road.is_some() => t("task.on_road", &[&road_fr(p.road)]),
                _ => t("task.off_road", &[]),
            },
            Task::Patrol { route, leg, .. } => t("task.patrol", &[&(route + 1).to_string(), &(leg + 1).to_string()]),
            Task::ReturnToBase => t("task.rtb", &[]),
            Task::Evade { .. } => t("task.evade", &[]),
            // Lot P19: an aircraft kept on the ground for an order (ground alert, flight deck, parked squadron).
            Task::Grounded { until } if until == storm_core::engine::decks::AWAITING => t("task.awaiting", &[]),
            Task::Grounded { until } => t("task.grounded", &[&format!("{}", (until.0.saturating_sub(e.tick().0) as f64 * TICK_S / 60.0).ceil())]),
        };
        // Mission of the unit (lot P8.2), when it has one.
        let task = match e.mission_of(u.id).and_then(|m| e.missions().get(&m)) { Some(m) => t("task.with_mission", &[&task, &m.name, &t(m.kind.label(), &[])]), None => task };
        let sensors = e.fits(u.id).iter().filter_map(|f| {
            let m = e.sensor_model(f.model)?;
            use storm_core::engine::sense::SensorKind as K;
            let kind = match m.kind { K::Radar => "sensor.radar", K::Esm => "sensor.esm", K::Visual => "sensor.visual", K::Infrared => "sensor.ir", K::SonarActive => "sensor.sonar_active", K::SonarPassive => "sensor.sonar_passive", K::MineHunting => "sensor.mine_hunting", K::SideScan => "sensor.side_scan" };
            Some(SensorRow { name: sensor_name(&m.name), key: crate::dbsheet::key_by_name(&base, "sensor", &m.name), kind: kind.into(), on: f.on, emits: m.kind.emits(), range_km: m.range_max / 1000.0, r50_km: m.radar.map(|r| r.r50_5m2 / 1000.0).unwrap_or(0.0) })
        }).collect();
        use storm_core::engine::damage::{SysKind, SysState};
        use storm_core::engine::weapons::WeaponKind as K;
        let hull = e.hull(u.id);
        let out_launchers: Vec<u16> = hull.map(|h| h.systems.iter().filter_map(|s| match (s.kind, s.state) {
            (storm_core::engine::damage::SysKind::Launcher(j), SysState::Damaged { .. } | SysState::Destroyed) => Some(j), _ => None }).collect()).unwrap_or_default();
        let weapons = e.arsenal(u.id).map(|a| a.launchers.iter().enumerate().filter_map(|(j, l)| {
            let m = e.weapon_model(l.weapon)?;
            let kind = match m.kind { K::Missile => "wk.missile", K::Gun => "wk.gun", K::Rocket => "wk.rocket", K::Bomb => "wk.bomb", K::Torpedo => "wk.torpedo", K::Decoy => "wk.decoy", K::Other => "wk.other", K::Indirect => "wk.indirect", K::Contact => "wk.contact", K::Mine => "wk.mine", K::DropTank => "wk.droptank", K::Fpv => "wk.fpv" };
            let stores: u32 = a.stores.iter().filter(|s| s.weapon == l.weapon).map(|s| s.count).sum();
            Some(WeaponRow { launcher: j as u16, name: crate::names::tx(&m.name), kind: kind.into(), ready: l.ready, reserve: l.reserve + stores,
                             range_km: m.range_max.map(|r| r / 1000.0), min_km: m.range_min.map(|r| r / 1000.0), out: out_launchers.contains(&(j as u16)), busy: l.salvo.is_some(),
                             loiter: e.loiter_endurance(l.weapon).is_some(), mine: m.kind == K::Mine, key: crate::dbsheet::key_by_name(&base, "weapon", &m.name),
                             kept: if a.launchers.iter().position(|x| x.weapon == l.weapon) == Some(j) { e.fire_reserve().0.get(&(u.id, l.weapon)).copied().unwrap_or(0) } else { 0 } })
        }).collect()).unwrap_or_default();
        let naval = matches!(u.motion, Motion::Sea(_));
        let damage = hull.map(|h| DamageView {
            sections: if naval { h.zone_states().to_vec() } else { Vec::new() },
            fire: if naval { h.zones.iter().map(|z| z.fire > 0.0).collect() } else { Vec::new() },
            flood: if naval { h.zones.iter().map(|z| z.flood as f32).collect() } else { Vec::new() },
            bulkheads: if naval { h.bulkheads.to_vec() } else { Vec::new() },
            keel: h.keel, out_of_combat: naval && h.out_of_combat(),
            lost: (h.dp_lost / h.dp_max).min(1.0), flooding: h.flooding(), fires: h.zones.iter().filter(|z| z.fire > 0.0).count() as u32,
            systems: h.systems.iter().filter(|s| s.state != SysState::Ok).map(|s| t(if s.state == SysState::Destroyed { "sys.destroyed" } else { "sys.down" },
                &[&storm_scenario::log::system_name(e, u.id, s.kind, lang())])).collect(),
            parts: h.systems.iter().map(|s| PartView {
                group: match s.kind { SysKind::Sensor(_) => "sensor", SysKind::Launcher(_) => "weapon", SysKind::Propulsion | SysKind::Power => "propulsion", SysKind::Command => "command" },
                name: storm_scenario::log::system_name(e, u.id, s.kind, lang()),
                state: match s.state { SysState::Ok => "ok", SysState::Damaged { .. } => "down", SysState::Destroyed => "destroyed" },
            }).collect(),
        });
        let vdamage = e.vehicle(u.id).map(|v| VehDamageView { immobilised: v.damage.immobilised, weapons_out: v.damage.weapons_out, optics_out: v.damage.optics_out,
            crew_lost: v.damage.crew_lost, crew: v.crew, hits: v.damage.hits, shape: veh_shape(e, u.id),
            ke: v.ke.map(|x| (x * 1000.0).round() as u32), ce: v.ce.map(|x| (x * 1000.0).round() as u32) });
        // Radar or communications jammers (lot P7.5).
        let jamming = match (e.jammers(u.id).map(|v| v.iter().any(|j| j.on)), e.comms().jammers.get(&u.id).map(|v| v.iter().any(|j| j.on))) {
            (Some(a), Some(b)) => Some(a || b), (a, b) => a.or(b),
        };
        // Lot P11.5.g: GNSS jammers switched by the same button.
        let jamming = match (jamming, e.gnss_jammers(u.id).map(|v| v.iter().any(|j| j.on))) {
            (Some(a), Some(b)) => Some(a || b), (a, b) => a.or(b),
        };
        // Lot P11.6.g: satellite communications jammers too.
        let jamming = match (jamming, e.satcom_jammers(u.id).map(|v| v.iter().any(|j| j.on))) {
            (Some(a), Some(b)) => Some(a || b), (a, b) => a.or(b),
        };
        // Lot P11.8: a dazzling laser, switched by the same button.
        let jamming = match (jamming, e.counter_space().lasers.get(&u.id).map(|l| l.on)) {
            (Some(a), Some(b)) => Some(a || b), (a, b) => a.or(b),
        };
        let jammers: Vec<(u8, bool)> = {
            use storm_core::engine::{JAM_COMMS, JAM_GNSS, JAM_LASER, JAM_RADAR, JAM_SATCOM};
            [(JAM_RADAR, e.jammers(u.id).map(|v| v.iter().any(|j| j.on))), (JAM_COMMS, e.comms().jammers.get(&u.id).map(|v| v.iter().any(|j| j.on))),
             (JAM_GNSS, e.gnss_jammers(u.id).map(|v| v.iter().any(|j| j.on))), (JAM_SATCOM, e.satcom_jammers(u.id).map(|v| v.iter().any(|j| j.on))),
             (JAM_LASER, e.counter_space().lasers.get(&u.id).map(|l| l.on))].into_iter().filter_map(|(k, on)| on.map(|o| (k, o))).collect()
        };
        let (category, nations) = base.platforms.get(u.platform as usize).map(|p| (t(storm_data::app6::category_key(p), &[]), p.nations.join(", "))).unwrap_or_default();
        let platform_key = base.platforms.get(u.platform as usize).map(|p| p.key.clone()).unwrap_or_default();
        let hull_kind = base.platforms.get(u.platform as usize).map(|p| {
            let deck = base.physics.get(&p.key).and_then(|x| x.flight_deck.as_ref()).map(|d| &d.value);
            storm_data::app6::hull_kind(p, deck).to_string()
        }).unwrap_or_default();
        let ski_jump = ski_jump(&platform_key);
        let hull_profile = hull_profile(e, &base, u.id);
        Some(UnitCard { platform_key, category, nations, hull_kind, ski_jump, hull_profile, emcon: e.emcon(u.id).label().into(), sensors, id, alive: u.alive, lat: u.lat / DEG, lon: u.lon / DEG, alt: u.alt, hdg: (u.hdg / DEG).rem_euclid(360.0), spd: u.spd, vs: u.vs,
                        kind: kind.into(), fuel: u.fuel, fuel_max, bingo, electric, battery: u.battery, battery_max, aip: u.aip, aip_max, aip_left, aip_speed, task,
                        roe: e.roe(u.id).map(|r| r.label()).unwrap_or_default().into(), weapons, jamming, jammers, damage,
                        vehicle: vehicle_view(e, u.id),
                        formation: e.formations().iter().enumerate().find(|(_, f)| f.units.contains(&u.id)).map(|(i, f)| (i as u32, crate::names::tx(&f.name))),
                        comms: comms_view(e, &u, &names, &base), attack: e.attack_of(u.id),
                        gnss: storm_scenario::gnss_view::unit_state(e, u.id, u.side == PLAYER_SIDE).map(|k| t(k, &[])),
                        satlink: storm_scenario::gnss_view::sat_state(e, u.id).map(|k| t(k, &[])),
                        cmd_spd: if u.cmd_spd.is_finite() { u.cmd_spd } else { u.max_speed }, cmd_alt: u.cmd_alt, max_spd: u.max_speed, speed_marks: e.speed_marks(&u),
                        escort: e.follow_of(u.id).map(|f| match f {
                            storm_core::engine::follow::FollowTarget::Contact(c) => format!("C{c}"),
                            storm_core::engine::follow::FollowTarget::Unit(x) => names.get(&x.0).cloned().unwrap_or_else(|| format!("#{}", x.0)),
                        }),
                        ceiling: match u.motion { Motion::Air(i) => e.air_model(i).map_or(0.0, |m| m.ceiling), _ => 0.0 },
                        max_depth: match u.motion { Motion::Sea(i) => e.sea_model(i).filter(|m| m.submarine).map_or(0.0, |m| m.max_depth), _ => 0.0 },
                        snorkel: match u.motion { Motion::Sea(i) => e.sea_model(i).filter(|m| m.submarine).map_or(0.0, |m| m.snorkel), _ => 0.0 },
                        seabed_limit: e.seabed_limit(u.id).map_or(0.0, |l| l.0), seabed_floor: e.seabed_limit(u.id).map_or(0.0, |l| l.1),
                        off_road: e.off_road(u.id), roe_from: roe_from(e, u.id), roe_own: matches!(e.roe_origin(u.id), Some(storm_core::engine::weapons::Level::Unit)), vdamage, ai_cmd: e.ai_commands(u.id),
                        roe_dom: [storm_core::engine::sense::AIR, storm_core::engine::sense::SURFACE, storm_core::engine::sense::SUBSURFACE, storm_core::engine::sense::LAND]
                            .map(|d| e.roe_against(u.id, d).map(|r| r.label()).unwrap_or_default().to_string()),
                        roe_dom_own: e.domain_roe().units.get(&u.id).copied().unwrap_or_default(),
                        air_tactics: matches!(u.motion, Motion::Air(_)).then(|| std::array::from_fn(|k| e.air_tactic_on(u.id, k))),
                        air_tactics_own: e.air_tactics().units.get(&u.id).copied().unwrap_or_default(),
                        air_rules: matches!(u.motion, Motion::Air(_)).then(|| std::array::from_fn(|r| e.air_tactic_on(u.id, storm_core::engine::airtactics::TACTICS + r))),
                        air_rules_own: e.air_rules().units.get(&u.id).copied().unwrap_or_default(),
                        sub_reflex: e.manned_sub(u.id).then(|| e.sub_reflex_on(u.id)),
                        sub_reflex_own: e.sub_reflex().units.get(&u.id).copied().unwrap_or_default(),
                        arty: e.setup_time(u.id).map(|_| { use storm_core::engine::emplace::Emp; match e.emplacement_of(u.id) { None => "ready", Some(Emp::Moving) => "moving", Some(Emp::SettingUp(_)) => "setup", Some(Emp::Scooting { .. }) => "scooting" }.to_string() }),
                        arty_until: match e.emplacement_of(u.id) { Some(storm_core::engine::emplace::Emp::SettingUp(t)) => Some(t.0), _ => None },
                        scoot: e.setup_time(u.id).map(|_| e.shoot_scoot_on(u.id)),
                        scoot_own: e.emplacement().units.get(&u.id).copied().unwrap_or_default(),
                        mission: e.mission_of(u.id).and_then(|m| e.missions().get(&m).map(|x| (m, crate::names::tx(&x.name)))),
                        emcon_want: e.emcon_want_label(u.id), emcon_from: e.emcon_wanted(u.id).map(|(l, _)| level_words(e, l)),
                        reflexes: e.reflexes_on(u.side), auto_rtb: matches!(u.motion, Motion::Air(_)) && u.home.is_some(),
                        status: status_word(e.status(u.id)), out_min: out_minutes(e, u.id),
                        cargo_t: e.naval_ops().cargo.get(&u.id).map(|c| c / 1000.0),
                        stores: if matches!(u.motion, Motion::Sea(_)) { e.logistics().freight.get(&u.id).map(|f| f.values().sum::<u32>()).filter(|n| *n > 0) } else { None },
                        dipping: e.fits(u.id).iter().any(|f| matches!(u.motion, Motion::Air(_)) && e.sensor_model(f.model).is_some_and(|m| m.sonar.is_some_and(|s| s.depth > 0.0)))
                            .then(|| storm_core::engine::navalops::dipping(&u)),
                        laying: e.naval_ops().lays.get(&u.id).map(|l| l.left),
                        airlog: matches!(u.motion, Motion::Air(_)).then(|| unit_airlog(e, u.id, &names)),
                        rearm: unit_rearm(e, &u, &names),
                        transport: unit_transport(e, u.id, &names) })
    })
}

/// Lot P18.2b: the loadout at rearming of one of the player's aircraft, for its card.
fn unit_rearm(e: &storm_core::engine::Engine, u: &storm_core::engine::Unit, names: &BTreeMap<u32, String>) -> Option<RearmView> {
    use storm_core::engine::airlog::RearmResult as R;
    if u.side != PLAYER_SIDE || !u.alive || !matches!(u.motion, Motion::Air(_)) { return None; }
    let cat = e.loadout_catalog(u.platform);
    if cat.is_empty() { return None; }
    let barred = e.air_logistics().barred.get(&u.id).cloned().unwrap_or_default();
    let wname = |w: u32| e.weapon_model(w).map(|m| crate::names::tx(&m.name)).unwrap_or_else(|| "?".into());
    let choices = cat.iter().enumerate().map(|(i, d)| {
        let mut n: Vec<(u32, u32)> = Vec::new();
        for l in &d.launchers { match n.iter_mut().find(|x| x.0 == l.weapon) { Some(x) => x.1 += l.capacity, None => n.push((l.weapon, l.capacity)) } }
        RearmChoice { i: i as u16, name: crate::names::tx(&d.name), template: d.is_template(), barred: barred.contains(&(i as u16)),
            stores: n.iter().map(|(w, c)| format!("{c} × {}", wname(*w))).collect::<Vec<_>>().join(", ") }
    }).collect();
    let ul = e.unit_loadouts();
    let order = ul.orders.get(&u.id).copied();
    let o = ul.outcomes.get(&u.id).filter(|o| Some(o.loadout) == order);
    let name = |i: u16| cat.get(usize::from(i)).map(|d| d.name.clone()).unwrap_or_default();
    let (ok, outcome) = match o {
        None => (None, None),
        Some(o) => {
            let text = match &o.result {
                R::Fitted => format!("@air.rearm_fitted|{}|{}", u.id.0, name(o.loadout)),
                R::NoStock => format!("@air.rearm_no_stock|{}|{}", u.id.0, name(o.loadout)),
                R::DepotOut => format!("@air.rearm_depot|{}|{}", u.id.0, name(o.loadout)),
                R::Barred => format!("@air.rearm_barred|{}|{}", u.id.0, name(o.loadout)),
                R::Short(list) => format!("@air.rearm_short|{}|{}|{}", u.id.0, name(o.loadout), list.iter().map(|(w, n, h)| format!("{n} × {} ({h})", wname(*w))).collect::<Vec<_>>().join(", ")),
            };
            (Some(o.result == R::Fitted), auto_text(&text, names))
        }
    };
    Some(RearmView { choices, order, ok, outcome, grounded: matches!(u.task, storm_core::engine::Task::Grounded { .. }) })
}

/// Point 26.12: air logistics state of an aircraft, for its card.
fn unit_airlog(e: &storm_core::engine::Engine, id: UnitId, names: &std::collections::BTreeMap<u32, String>) -> UnitAirLogView {
    let al = e.air_logistics();
    let who = |u: UnitId| (u.0, names.get(&u.0).cloned().unwrap_or_else(|| format!("#{}", u.0)));
    let mut v = UnitAirLogView { state: None, other: None, received: 0.0, tanker: e.is_tanker(id), offload: e.tanker_offload(id) };
    if let Some(r) = al.refuel.get(&id) {
        v.state = Some(if r.contact { "aar_contact" } else { "aar_go" });
        v.other = Some(who(r.tanker));
        v.received = r.received;
    } else if let Some(r) = al.reliefs.get(&id) {
        v.state = Some(if r.by.is_some() { "relieved" } else { "no_relief" });
        v.other = r.by.map(who);
    } else if let Some((&u, _)) = al.reliefs.iter().find(|(_, r)| r.by == Some(id)) {
        v.state = Some("relief");
        v.other = Some(who(u));
    } else if al.reserve.contains_key(&id) {
        v.state = Some("reserve");
    }
    v
}

/// Engagement log in words (lot P5.10): what the player's side knows, or everything in God
/// eyes; the latest `max` lines, oldest first.
#[tauri::command(async)]
pub fn sim_log(sim: tauri::State<'_, Sim>, god: bool, max: Option<usize>) -> Result<Vec<storm_scenario::log::Line>, String> {
    let base = sim.base.clone().ok_or("engine not running")?;
    let names = sim.names();
    let region = space_region();
    sim.inspect(move |e| {
        let pname = |i: u32| base.platforms.get(i as usize).map(|p| crate::names::tx(&p.name)).unwrap_or_default();
        let max = max.unwrap_or(80);
        // Registry 54.5: the enemy passes announced over the region chosen in the Space window.
        let mut out = storm_scenario::log::lines_over(e, &names, &pname, if god { None } else { Some(PLAYER_SIDE) }, region.as_deref(), max, lang());
        // Point 7.4: starts and linked cancellations of the missions, merged by time.
        let mut links = mission_link_lines(e, if god { None } else { Some(PLAYER_SIDE) });
        // Requirement F-31: screens and fire supports.
        links.extend(land_mission_lines(e, &names, if god { None } else { Some(PLAYER_SIDE) }));
        // Series 1: waits for aircraft, flights off, lateness, launches of the launchers.
        links.extend(strike_lines(e, &names, if god { None } else { Some(PLAYER_SIDE) }));
        // Point 27.8: the automatic decisions of the player's own units (air tactics, air
        // logistics, submarine depth), every side's in Ares mode.
        links.extend(auto_lines(e, &names, if god { None } else { Some(PLAYER_SIDE) }));
        // Requirement F-132: the scenario events fired and their messages.
        links.extend(storm_scenario::log::event_lines_named(e, lang(), &crate::names::tx));
        // Point 27.59: units cut off from the network, orders held for them.
        net_watch(e, &names);
        if let Ok(w) = NET_WATCH.lock() { links.extend(w.lines.iter().map(|l| storm_scenario::log::Line { burst: None, unit: None, tick: l.tick, text: l.text.clone(), own: l.own, kind: l.kind })); }
        if !links.is_empty() {
            out.extend(links);
            out.sort_by_key(|l| l.tick);
            let n = out.len();
            if n > max { out.drain(..n - max); }
        }
        out
    })
}

/// Point 27.8: whether a line of the decision log is an automatic decision of a unit (air tactics
/// and logistics, submarine depth reflex, resupply of a base), and the places of its arguments that
/// are unit numbers. The AI commanders' own lines (intentions, plans) are never among them.
fn auto_units(key: &str) -> Option<&'static [usize]> {
    match key {
        "air.relief_swap" => Some(&[0, 2]),
        "air.relief_pool" | "air.relief" => Some(&[0, 1]),
        "air.aar_go" | "air.aar_home" | "air.aar_abort" => Some(&[0, 1]),
        "ai.resupply" => Some(&[]),
        k if k.starts_with("air.") || k.starts_with("ai.sub_") => Some(&[0]),
        _ => None,
    }
}

/// An automatic line in words, with unit names in place of their numbers (point 27.8).
fn auto_text(text: &str, names: &BTreeMap<u32, String>) -> Option<String> {
    let body = text.strip_prefix('@')?;
    let mut parts: Vec<String> = body.split('|').map(str::to_string).collect();
    let units = auto_units(parts.first()?)?;
    for &i in units {
        if let Some(a) = parts.get_mut(i + 1) && let Ok(id) = a.parse::<u32>() && let Some(n) = names.get(&id) { *a = n.replace('|', "/"); }
    }
    Some(storm_scenario::i18n::msg(lang(), &format!("@{}", parts.join("|"))))
}

/// Registry 26.42: the first unit named by an automatic decision (its journal line selects it).
fn auto_unit(text: &str) -> Option<u32> {
    let parts: Vec<&str> = text.strip_prefix('@')?.split('|').collect();
    auto_units(parts.first()?)?.first().and_then(|&i| parts.get(i + 1)?.parse().ok())
}

/// The automatic decisions of the units of `viewer` (every side when `None`) as journal lines,
/// the latest 300 (point 27.8).
fn auto_lines(e: &Engine, names: &BTreeMap<u32, String>, viewer: Option<u8>) -> Vec<storm_scenario::log::Line> {
    let mut v: Vec<storm_scenario::log::Line> = e.decisions().iter().filter(|d| viewer.is_none_or(|s| d.side == s))
        .filter_map(|d| auto_text(&d.text, names).map(|text| storm_scenario::log::Line { burst: None, unit: auto_unit(&d.text), tick: d.tick.0, text, own: d.side == PLAYER_SIDE, kind: "auto" })).collect();
    let n = v.len();
    if n > 300 { v.drain(..n - 300); }
    v
}

/// Point 27.59: the player's units cut off from their side's network and the orders held for
/// them, followed from one look to the next (the engine keeps only the present state): each change
/// is a journal line, and the latest are given to the map window for its banner. Read only.
struct NetWatch { tick: u64, isolated: std::collections::BTreeSet<u32>, held: std::collections::BTreeSet<u64>, lines: Vec<storm_scenario::log::Line>, fresh: Vec<String>, subs_seen: Option<usize> }
static NET_WATCH: Mutex<NetWatch> = Mutex::new(NetWatch { tick: 0, isolated: std::collections::BTreeSet::new(), held: std::collections::BTreeSet::new(), lines: Vec::new(), fresh: Vec::new(), subs_seen: None });

/// Forgets what was followed (a new simulation, a save loaded).
fn net_watch_reset() { if let Ok(mut w) = NET_WATCH.lock() { *w = NetWatch { tick: 0, isolated: Default::default(), held: Default::default(), lines: Vec::new(), fresh: Vec::new(), subs_seen: None }; } }

/// Compares the player's network with the last look; new lines go to the journal and the banner.
fn net_watch(e: &Engine, names: &BTreeMap<u32, String>) {
    let Ok(mut w) = NET_WATCH.lock() else { return };
    let now = e.tick().0;
    if now < w.tick { *w = NetWatch { tick: 0, isolated: Default::default(), held: Default::default(), lines: Vec::new(), fresh: Vec::new(), subs_seen: None }; }
    w.tick = now;
    // Point 27.8: a depth order that switched a submarine's depth reflex off, on the banner.
    let log = e.decisions();
    if let Some(seen) = w.subs_seen {
        for d in log.iter().skip(seen).filter(|d| d.side == PLAYER_SIDE && d.text.starts_with("@ai.sub_reflex_off|")) {
            let id = d.text.split('|').nth(1).and_then(|x| x.parse::<u32>().ok()).unwrap_or_default();
            w.fresh.push(t("sub.reflex_off_notice", &[&names.get(&id).cloned().unwrap_or_else(|| format!("#{id}"))]));
        }
    }
    w.subs_seen = Some(log.len());
    let c = e.comms();
    if !c.networked.contains(&PLAYER_SIDE) { return; }
    let name = |id: u32| names.get(&id).cloned().unwrap_or_else(|| format!("#{id}"));
    let mine = |id: UnitId| e.unit(id).is_some_and(|u| u.alive && u.side == PLAYER_SIDE);
    let iso: std::collections::BTreeSet<u32> = c.nets.get(&PLAYER_SIDE).map(|n| n.isolated.iter().filter(|id| mine(**id)).map(|id| id.0).collect()).unwrap_or_default();
    let held: BTreeMap<u64, u32> = c.held.iter().filter(|(_, cmd)| mine(cmd.unit())).map(|(seq, cmd)| (*seq, cmd.unit().0)).collect();
    let list = |ids: &[u32]| { let mut v: Vec<String> = ids.iter().take(4).map(|i| name(*i)).collect(); if ids.len() > 4 { v.push("…".into()); } v.join(", ") };
    let mut texts = Vec::new();
    let cut: Vec<u32> = iso.difference(&w.isolated).copied().collect();
    let back: Vec<u32> = w.isolated.difference(&iso).copied().filter(|id| mine(UnitId(*id))).collect();
    let new_held: Vec<u32> = held.iter().filter(|(seq, _)| !w.held.contains(seq)).map(|(_, u)| *u).collect();
    match cut.len() { 0 => {}, 1 => texts.push(t("net.log_isolated", &[&name(cut[0])])), n => texts.push(t("net.log_isolated_n", &[&n.to_string(), &list(&cut)])) }
    match back.len() { 0 => {}, 1 => texts.push(t("net.log_rejoined", &[&name(back[0])])), n => texts.push(t("net.log_rejoined_n", &[&n.to_string(), &list(&back)])) }
    if !new_held.is_empty() {
        let mut who = new_held.clone();
        who.dedup();
        texts.push(t("net.log_held", &[&new_held.len().to_string(), &list(&who)]));
    }
    w.isolated = iso;
    w.held = held.into_keys().collect();
    for text in texts {
        w.lines.push(storm_scenario::log::Line { burst: None, unit: None, tick: now, text: text.clone(), own: true, kind: "net" });
        w.fresh.push(text);
    }
    let n = w.lines.len();
    if n > 200 { w.lines.drain(..n - 200); }
}

/// Lot P32 (P, TA-09, 25/12/2026): a unit has one mission, so assigning it to another takes it out
/// of the one it had; that was silent (CAP-1 left empty). The change goes to the journal and to the
/// banner (`sim_net_watch`). The rule itself is the engine's and is unchanged.
fn note_reassign(sim: &Sim, unit: UnitId, mid: u32) -> Result<(), String> {
    use storm_core::engine::missions::MissionState as S;
    let names = sim.names();
    let text = sim.inspect(move |e| {
        let old = e.mission_of(unit).filter(|o| *o != mid)?;
        let ms = e.missions();
        let was = ms.get(&old).filter(|m| matches!(m.state, S::Active | S::Waiting))?;
        let to = ms.get(&mid).map_or_else(|| format!("#{mid}"), |m| m.name.clone());
        let who = names.get(&unit.0).cloned().unwrap_or_else(|| format!("#{}", unit.0));
        Some((e.tick().0, t("mission.reassigned", &[&who, &was.name, &to])))
    })?;
    if let Some((tick, text)) = text {
        crate::diag::log("order", &format!("unit {} reassigned to mission {mid}: {text}", unit.0));
        if let Ok(mut w) = NET_WATCH.lock() {
            w.lines.push(storm_scenario::log::Line { burst: None, unit: Some(unit.0), tick, text: text.clone(), own: true, kind: "mission" });
            w.fresh.push(text);
        }
    }
    Ok(())
}

/// Point 27.59: what changed in the player's network since the last call, for the banner.
#[tauri::command(async)]
pub fn sim_net_watch(sim: tauri::State<'_, Sim>) -> Result<Vec<String>, String> {
    let names = sim.names();
    sim.inspect(move |e| {
        net_watch(e, &names);
        NET_WATCH.lock().map(|mut w| std::mem::take(&mut w.fresh)).unwrap_or_default()
    })
}

/// Requirement F-132: the scenario events fired so far, as journal lines (oldest first), for the
/// automatic stop on a scenario event.
#[tauri::command(async)]
pub fn sim_scenario_events(sim: tauri::State<'_, Sim>) -> Result<Vec<storm_scenario::log::Line>, String> {
    sim.inspect(move |e| storm_scenario::log::event_lines_named(e, lang(), &crate::names::tx))
}

/// Journal lines of the mission links (point 7.4): « Mission X started (A accomplished) »,
/// « Mission X cancelled (A failed) », for the missions of `viewer` (all in God eyes).
fn mission_link_lines(e: &Engine, viewer: Option<u8>) -> Vec<storm_scenario::log::Line> {
    use storm_core::engine::missions::{MissionEventKind as K, MissionState as S};
    let ms = e.missions();
    let name = |id: u32| ms.get(&id).map(|m| crate::names::tx(&m.name)).unwrap_or_else(|| format!("#{id}"));
    let how = |id: u32| t(match ms.get(&id).map(|m| m.state) { Some(S::Done) => "mission.done", Some(S::Failed) => "mission.failed", Some(S::Cancelled) => "mission.cancelled", _ => "mission.ended" }, &[]);
    e.mission_events().iter().filter(|ev| ms.get(&ev.mission).is_some_and(|m| viewer.is_none_or(|v| m.side == v))).map(|ev| {
        let text = match ev.kind {
            K::Started { by: Some(a) } => t("log.mission_started", &[&name(ev.mission), &name(a), &how(a)]),
            K::Started { by: None } => match storm_scenario::log::activated_by(e, ev.mission) {
                // Requirement F-132: started by a scenario event.
                Some(n) => t("log.mission_started_event", &[&name(ev.mission), &crate::names::tx(&n)]),
                None => t("log.mission_started_free", &[&name(ev.mission)]),
            },
            K::LinkedCancel { by } => t("log.mission_linked_cancel", &[&name(ev.mission), &name(by), &how(by)]),
            // Requirement F-30: outcomes of the naval missions.
            K::FieldLaid { mines, count } => t(if mines >= count { "log.mission_field_laid" } else { "log.mission_field_short" }, &[&name(ev.mission), &mines.to_string(), &count.to_string()]),
            K::AreaSearched { lanes, total, known } => t(if lanes >= total { "log.mission_area_searched" } else { "log.mission_area_short" }, &[&name(ev.mission), &lanes.to_string(), &total.to_string(), &known.to_string()]),
            K::ConvoyEnded { arrived, lost, ships } => t(if arrived > 0 { "log.mission_convoy_arrived" } else { "log.mission_convoy_lost" }, &[&name(ev.mission), &arrived.to_string(), &lost.to_string(), &ships.to_string()]),
            // Lot V0d (F-41): ended on its objective.
            K::ObjectiveEnded { objective, achieved } => {
                let o = e.objectives().iter().find(|o| o.id == objective).map(|o| crate::names::tx(&o.name)).unwrap_or_else(|| format!("#{objective}"));
                t(if achieved { "log.mission_objective_done" } else { "log.mission_objective_failed" }, &[&name(ev.mission), &o])
            }
        };
        storm_scenario::log::Line { burst: None, unit: None, tick: ev.tick.0, text, own: true, kind: "mission" }
    }).collect()
}

/// Requirement F-31: journal lines of the screens (contacts reported, fallback) and fire supports
/// (fire given), for the missions of `viewer` (all in God eyes).
fn land_mission_lines(e: &Engine, names: &BTreeMap<u32, String>, viewer: Option<u8>) -> Vec<storm_scenario::log::Line> {
    use storm_core::engine::landmis::LandEventKind as K;
    let ms = e.missions();
    let unit = |id: UnitId| names.get(&id.0).map(|n| crate::names::tx(n)).unwrap_or_else(|| format!("#{}", id.0));
    let name = |id: u32| ms.get(&id).map(|m| crate::names::tx(&m.name)).unwrap_or_else(|| format!("#{id}"));
    e.land_events().iter().filter(|ev| ms.get(&ev.mission).is_some_and(|m| viewer.is_none_or(|v| m.side == v))).map(|ev| {
        let (unit, text) = match ev.kind {
            K::Contact { contact, lat, lon } => (None, t("log.screen_contact", &[&name(ev.mission), &contact.to_string(), &format!("{:.3}", lat / DEG), &format!("{:.3}", lon / DEG)])),
            K::FellBack { enemy, own } => (None, t("log.screen_fell_back", &[&name(ev.mission), &enemy.to_string(), &own.to_string()])),
            K::Fire { gun, contact, friend, priority } => (Some(gun.0), t(if priority { "log.support_fire" } else { "log.support_fire_other" }, &[&name(ev.mission), &unit(gun), &contact.to_string(), &unit(friend)])),
            // Decision of P (08/12/2026): a unit serving another unit than the mission supported
            // (once per change), an attack order of the player replaced.
            K::ServesOther { gun, friend, contact } => (Some(gun.0), t("log.support_serves_other", &[&name(ev.mission), &unit(gun), &unit(friend), &contact.to_string()])),
            K::OrderReplaced { gun, old, contact, friend } => (Some(gun.0), t("log.support_order_replaced", &[&name(ev.mission), &unit(gun), &old.to_string(), &contact.to_string(), &unit(friend)])),
        };
        storm_scenario::log::Line { burst: None, unit, tick: ev.tick.0, text, own: true, kind: "mission" }
    }).collect()
}

#[derive(serde::Serialize)]
pub struct Brief { id: u32, alive: bool, spd: f64,
    /// Point 27.52: for a unit of the other side (not in Ares mode), the damage the player's side
    /// saw ("hit", "damaged", "destroyed"); `alive` is then what it believes, `spd` zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    seen: Option<&'static str> }

/// State of some of the player's units (lot P9.1: the card of a formation or a group).
#[tauri::command(async)]
pub fn sim_brief(sim: tauri::State<'_, Sim>, ids: Vec<u32>, god: Option<bool>) -> Result<Vec<Brief>, String> {
    let god = god.unwrap_or(false);
    sim.inspect(move |e| {
        let mut cache = BDA_CACHE.lock().ok();
        if let Some(c) = cache.as_deref_mut() { bda_read(e, c); }
        ids.iter().filter_map(|&i| e.unit(UnitId(i))).map(|u| {
            if god || u.side == PLAYER_SIDE { return Brief { id: u.id.0, alive: u.alive, spd: u.spd, seen: None }; }
            let level = cache.as_deref().and_then(|c| c.seen.get(&u.id).copied());
            Brief { id: u.id.0, alive: level != Some(3), spd: 0.0, seen: Some(seen_level(level)) }
        }).collect()
    })
}

/// Words of an assessed damage level (point 27.52, as the contact card says it).
fn seen_level(level: Option<u8>) -> &'static str { match level { Some(3) => "destroyed", Some(2) => "damaged", Some(_) => "hit", None => "none" } }

/// One of the player's units in the order of battle, the table view and "To do" (lot P9.3).
#[derive(serde::Serialize)]
pub struct RosterRow {
    id: u32,
    name: String,
    platform: String,
    /// Platform domain as in the unit metadata ("Air", "Surface"…).
    domain: String,
    alive: bool,
    formation: Option<u32>,
    /// Name of its mission, when it has one.
    mission: Option<String>,
    /// Dictionary key of what it is doing ("task.idle", "task.goto"…).
    task: String,
    lat: f64,
    lon: f64,
    spd: f64,
    alt: f64,
    /// Share of fuel left (None: no fuel to track).
    fuel: Option<f64>,
    /// Lot M15 (point 24.36): the reserve is a battery (electric aircraft), not fuel.
    electric: bool,
    /// Fuel at or below the return threshold (aircraft) or below a fifth (ships, vehicles).
    fuel_low: bool,
    /// Rounds left in its weapons (None: unarmed).
    ammo: Option<u32>,
    /// Share of damage taken, and whether a system or weapon is out of action.
    damage: f64,
    damaged: bool,
    /// Dictionary keys of its rules of engagement and emission state.
    roe: String,
    emcon: String,
    /// Contact it is ordered to attack.
    attack: Option<u32>,
    /// Ground vehicle told to keep off the roads.
    off_road: bool,
    /// Lot P9.6 bis: cannot move, or a radar out of action.
    immobile: bool,
    radar_out: bool,
    /// Lot P9.3 bis (groups): top speed (m/s), heading (degrees), ordered altitude (m; negative:
    /// depth), ceiling of an aircraft and deepest depth of a submarine (m, negative; 0: none).
    max_spd: f64,
    hdg: f64,
    cmd_alt: f64,
    ceiling: f64,
    max_depth: f64,
    /// Lot M17 (point 25.11 for groups): deepest depth the sea floor allows where a submarine is
    /// (m, negative) and depth of the floor (m, positive); 0 without ocean data or for another unit.
    seabed_limit: f64,
    seabed_floor: f64,
    /// Lot M30a (point 27.10): deepest depth where the diesels still run (m, negative; 0: none,
    /// nuclear or another unit), so the "periscope" order of a group matches the unit card.
    snorkel: f64,
    /// Registry 24.29: ship carrying this underwater drone (unit id), and whether the drone is on
    /// board (or being put in the water or taken back) rather than in the water.
    uuv_carrier: Option<u32>,
    uuv_aboard: bool,
    /// Lot P20.10: carrier of the unit when it is aboard another one; units it carries; whether it
    /// can carry units, and be carried.
    carried_by: Option<u32>,
    passengers: u32,
    can_carry: bool,
    can_board: bool,
    /// Lot P20: a fixed-wing aircraft (it drops its units, it does not set them down).
    fixed_wing: bool,
    /// Registry 46.21: the unit's typical speeds (m/s), as on its card (group conduct).
    speed_marks: Vec<(&'static str, f64)>,
}

/// The player's units, or those of `ids` (lot P9.3: order of battle, table view, "To do").
#[tauri::command(async)]
pub fn sim_roster(sim: tauri::State<'_, Sim>, ids: Option<Vec<u32>>) -> Result<Vec<RosterRow>, String> {
    let base = sim.base.clone().ok_or("engine not running")?;
    let names = sim.names();
    sim.inspect(move |e| {
        use storm_core::engine::damage::SysState;
        use storm_core::engine::weapons::WeaponKind as K;
        let wanted: Option<std::collections::BTreeSet<u32>> = ids.map(|v| v.into_iter().collect());
        let mut member: BTreeMap<UnitId, u32> = BTreeMap::new();
        for (i, f) in e.formations().iter().enumerate() { for &u in &f.units { member.insert(u, i as u32); } }
        e.units().iter().filter(|u| u.side == PLAYER_SIDE && wanted.as_ref().is_none_or(|w| w.contains(&u.id.0))).map(|u| {
            let p = base.platforms.get(u.platform as usize);
            let (fuel_max, bingo) = match u.motion {
                Motion::Air(i) => e.air_model(i).map(|m| (m.fuel_max + e.drop_tank_fuel(u.id), storm_core::engine::motion::bingo_fuel(m, u))).unwrap_or((0.0, 0.0)),
                Motion::Sea(i) => e.sea_model(i).map(|m| (m.fuel_max, 0.2 * m.fuel_max)).unwrap_or((0.0, 0.0)),
                Motion::Ground(i) => e.ground_model(i).map(|m| (m.fuel_max, 0.2 * m.fuel_max)).unwrap_or((0.0, 0.0)),
                Motion::Kinematic => (0.0, 0.0),
            };
            let task = match u.task {
                _ if !u.alive => "task.destroyed",
                Task::Idle => "task.idle",
                Task::Goto { .. } => "task.goto",
                Task::Drive { .. } => "task.goto",
                Task::Patrol { .. } => "task.patrol_short",
                Task::ReturnToBase => "task.rtb",
                Task::Evade { .. } => "task.evade",
                Task::Grounded { until } if until == storm_core::engine::decks::AWAITING => "task.awaiting_short",
                Task::Grounded { .. } => "task.grounded_short",
            };
            // Rounds of offensive weapons: launchers with their reserves and stores, and the
            // direct-fire guns of combat vehicles.
            let mut armed = false;
            let mut rounds = 0u32;
            if let Some(a) = e.arsenal(u.id) {
                for l in &a.launchers {
                    let Some(m) = e.weapon_model(l.weapon) else { continue };
                    if !matches!(m.kind, K::Missile | K::Gun | K::Rocket | K::Bomb | K::Torpedo) { continue; }
                    armed = true;
                    rounds += l.ready + l.reserve + a.stores.iter().filter(|s| s.weapon == l.weapon).map(|s| s.count).sum::<u32>();
                }
            }
            let veh = e.vehicle(u.id);
            if let Some(v) = veh {
                for g in &v.guns { armed = true; rounds += g.he + g.ap + g.heat + g.sabot; }
            }
            let hull = e.hull(u.id);
            let seabed = e.seabed_limit(u.id);
            let damage = hull.map(|h| if h.dp_max > 0.0 { (h.dp_lost / h.dp_max).min(1.0) } else { 0.0 }).unwrap_or(0.0);
            let damaged = hull.is_some_and(|h| h.systems.iter().any(|s| s.state != SysState::Ok))
                || veh.is_some_and(|v| v.damage.immobilised || v.damage.weapons_out || v.damage.optics_out);
            RosterRow {
                id: u.id.0,
                name: names.get(&u.id.0).map(|n| crate::names::tx(n)).unwrap_or_else(|| p.map(|p| crate::names::tx(&p.name)).unwrap_or_default()),
                platform: p.map(|p| crate::names::tx(&p.name)).unwrap_or_default(),
                domain: p.map(|p| format!("{:?}", p.domain)).unwrap_or_default(),
                alive: u.alive,
                formation: member.get(&u.id).copied(),
                mission: e.mission_of(u.id).and_then(|m| e.missions().get(&m)).map(|m| crate::names::tx(&m.name)),
                task: task.into(),
                lat: u.lat / DEG, lon: u.lon / DEG, spd: u.spd, alt: u.alt,
                max_spd: u.max_speed, hdg: (u.hdg / DEG).rem_euclid(360.0), cmd_alt: u.cmd_alt,
                ceiling: match u.motion { Motion::Air(i) => e.air_model(i).map_or(0.0, |m| m.ceiling), _ => 0.0 },
                max_depth: match u.motion { Motion::Sea(i) => e.sea_model(i).filter(|m| m.submarine).map_or(0.0, |m| m.max_depth), _ => 0.0 },
                seabed_limit: seabed.map_or(0.0, |l| l.0), seabed_floor: seabed.map_or(0.0, |l| l.1),
                snorkel: match u.motion { Motion::Sea(i) => e.sea_model(i).filter(|m| m.submarine).map_or(0.0, |m| m.snorkel), _ => 0.0 },
                uuv_carrier: e.uuv_ops().carried.get(&u.id).map(|c| c.carrier.0),
                uuv_aboard: e.uuv_ops().aboard(u.id),
                carried_by: e.carrier_of(u.id).map(|c| c.0),
                passengers: e.carried().passengers_of(u.id).map_or(0, |s| s.len() as u32),
                can_carry: e.lift().cap.contains_key(&u.id),
                can_board: e.lift().load.contains_key(&u.id),
                fixed_wing: matches!(u.motion, Motion::Air(i) if e.air_model(i).is_some_and(|m| m.wing == storm_core::flight::Wing::Fixed)),
                speed_marks: e.speed_marks(u),
                fuel: (fuel_max > 0.0).then(|| (u.fuel / fuel_max).clamp(0.0, 1.0)),
                fuel_low: u.alive && fuel_max > 0.0 && u.fuel <= bingo,
                electric: electric(e, u),
                ammo: armed.then_some(rounds),
                damage, damaged,
                roe: e.roe(u.id).map(|r| r.label()).unwrap_or_default().into(),
                emcon: e.emcon(u.id).label().into(),
                attack: e.attack_of(u.id),
                off_road: e.off_road(u.id),
                immobile: veh.is_some_and(|v| v.damage.immobilised) || hull.is_some_and(|h| h.systems.iter().any(|s| s.kind == storm_core::engine::damage::SysKind::Propulsion && s.state == SysState::Destroyed)),
                radar_out: hull.is_some_and(|h| h.systems.iter().any(|s| s.state != SysState::Ok && matches!(s.kind, storm_core::engine::damage::SysKind::Sensor(i)
                    if e.fits(u.id).get(i as usize).and_then(|f| e.sensor_model(f.model)).is_some_and(|m| m.kind == storm_core::engine::sense::SensorKind::Radar)))),
            }
        }).collect()
    })
}

/// F-34: code of a posture in the map frame (1 hostile, 2 neutral, 3 assumed friend, 4 ignored).
fn posture_code(p: storm_core::engine::weapons::Posture) -> u8 {
    use storm_core::engine::weapons::Posture as P;
    match p { P::Hostile => 1, P::Neutral => 2, P::Friend => 3, P::Ignore => 4 }
}

/// F-34: the player's posture on one of his contacts (`posture` "hostile", "neutral", "friend",
/// "ignore", or None / "none" back to the classification).
#[tauri::command(async)]
pub fn sim_posture(sim: tauri::State<'_, Sim>, seq: u32, contact: u32, posture: Option<String>) -> Result<(), String> {
    use storm_core::engine::weapons::Posture;
    let posture = match posture.as_deref() { None | Some("none") | Some("") => None, Some(x) => Some(Posture::parse(x).ok_or_else(|| format!("unknown posture {x}"))?) };
    sim.send(Ctl::Order(seq, Command::SetPosture { side: PLAYER_SIDE, contact, posture }))
}

/// F-34: a zone of engagement of the player's side, as the doctrine window and the map show it.
#[derive(serde::Serialize)]
pub struct RoeZoneRow { id: u32, name: String, roe: &'static str, lat: f64, lon: f64, radius_km: f64, polygon: Vec<[f64; 2]> }

/// F-34: the zones of engagement of the player's side (degrees, km).
#[tauri::command(async)]
pub fn sim_roe_zones(sim: tauri::State<'_, Sim>) -> Result<Vec<RoeZoneRow>, String> {
    sim.inspect(|e| e.roe_ext().zones.iter().filter(|(_, z)| z.side == PLAYER_SIDE).map(|(id, z)| RoeZoneRow {
        id: *id, name: z.name.clone(), roe: z.level.label(), lat: z.lat / DEG, lon: z.lon / DEG, radius_km: z.radius / 1000.0,
        polygon: z.polygon.iter().map(|p| [p.0 / DEG, p.1 / DEG]).collect(),
    }).collect())
}

/// F-34: define (`id` None: a new one) or redefine a zone of engagement of the player's side:
/// `level` free, tight or hold; a circle (`lat`, `lon` in degrees, `radius_km`) or a polygon of
/// three points or more ([lat, lon] in degrees). Returns the zone's number.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn sim_roe_zone_set(sim: tauri::State<'_, Sim>, seq: u32, id: Option<u32>, level: String, lat: f64, lon: f64, radius_km: f64, polygon: Vec<[f64; 2]>) -> Result<u32, String> {
    use storm_core::engine::weapons::{RoeLevel, ROE_ZONE_POINTS};
    let level = RoeLevel::parse(&level).ok_or("unknown level")?;
    if polygon.len() > ROE_ZONE_POINTS { return Err(format!("at most {ROE_ZONE_POINTS} points")); }
    if polygon.len() < 3 && radius_km <= 0.0 { return Err("a circle of positive radius or a polygon of three points or more".into()); }
    let id = match id { Some(i) => i, None => sim.inspect(|e| e.next_roe_zone_id())? };
    let radius = if polygon.len() >= 3 { 0.0 } else { radius_km * 1000.0 };
    sim.send(Ctl::Order(seq, Command::DefineRoeZone { id, side: PLAYER_SIDE, level, lat: lat * DEG, lon: lon * DEG, radius }))?;
    if polygon.len() >= 3 {
        for p in &polygon { sim.send(Ctl::Order(seq, Command::AddRoeZonePoint { id, lat: p[0] * DEG, lon: p[1] * DEG }))?; }
    }
    Ok(id)
}

/// F-34: remove a zone of engagement of the player's side.
#[tauri::command(async)]
pub fn sim_roe_zone_remove(sim: tauri::State<'_, Sim>, seq: u32, id: u32) -> Result<(), String> {
    let mine = sim.inspect(move |e| e.roe_ext().zones.get(&id).is_some_and(|z| z.side == PLAYER_SIDE))?;
    if !mine { return Err(format!("no zone {id}")); }
    sim.send(Ctl::Order(seq, Command::RemoveRoeZone { id }))
}

/// Outcome of an attack order to several units (lot P9.3): how many took it, how many have
/// nothing that reaches the contact.
#[derive(serde::Serialize)]
pub struct AttackReport { accepted: Vec<u32>, refused: Vec<u32> }

/// Attack order to the units `ids`: given to those with a weapon that reaches the contact, the
/// others are reported (lot P9.3).
#[tauri::command(async)]
pub fn sim_attack(sim: tauri::State<'_, Sim>, seq: u32, ids: Vec<u32>, contact: u32) -> Result<AttackReport, String> {
    let (accepted, refused): (Vec<u32>, Vec<u32>) = sim.inspect(move |e| ids.iter().copied().partition(|&i| e.can_attack(UnitId(i), contact)))?;
    for &u in &accepted { sim.send(Ctl::Order(seq, Command::Attack { unit: UnitId(u), contact }))?; }
    Ok(AttackReport { accepted, refused })
}

#[derive(serde::Serialize)]
pub struct ContactRow { contact: u32, platform: Option<String>, domain: u8, cls: u8, by: u8, passive: bool, lat: f64, lon: f64, alt: f64, spd: f64, hdg: f64, age: f64, error: f64,
    /// Point 26.33: an identified neutral.
    neutral: bool,
    /// F-34: the player's posture on the contact ("hostile", "neutral", "friend", "ignore").
    posture: Option<&'static str>,
    /// Registry 46.6: aircraft in the contact (a raid), 1 otherwise.
    count: u32 }

/// The player's confirmed contacts (lot P9.1: the contacts window), as in the map frame.
#[tauri::command(async)]
pub fn sim_contacts(sim: tauri::State<'_, Sim>) -> Result<Vec<ContactRow>, String> {
    let base = sim.base.clone().ok_or("engine not running")?;
    sim.inspect(move |e| {
        use storm_core::engine::sense::Class;
        let now = e.tick().0;
        e.picture(PLAYER_SIDE).confirmed().map(|t| ContactRow {
            contact: t.contact,
            platform: if t.class == Class::Identified { e.unit(t.src).and_then(|u| base.platforms.get(u.platform as usize)).map(|p| crate::names::tx(&p.name)) } else { None },
            domain: t.domain, cls: t.class as u8, by: t.by, passive: t.estimated(storm_core::time::Tick(now)), lat: t.lat / DEG, lon: t.lon / DEG, alt: t.alt, spd: t.spd,
            hdg: (t.hdg / DEG).rem_euclid(360.0), age: now.saturating_sub(t.last.0) as f64 * TICK_S, error: t.error,
            neutral: t.class == Class::Identified && e.neutral_track(t),
            posture: e.posture(PLAYER_SIDE, t.contact).map(|p| p.key()),
            count: e.raid_count(t),
        }).collect()
    })
}

/// What the player knows of a contact (request of P, 02/12/2026): for an identified one, the unit
/// behind it (its platform, fit and state are shown by the card); for any confirmed one (request of
/// P, 18/12/2026: a click on a contact not yet identified showed nothing), its state (`cls`: 0
/// detected, 1 classified, 2 identified), its domain once classified, and the track's estimated
/// position, speed, heading, age and error. `None` when the contact is gone.
#[derive(serde::Serialize)]
pub struct ContactCard {
    contact: u32, unit: Option<u32>, cls: u8, domain: Option<&'static str>, lat: f64, lon: f64, alt: f64, spd: f64, hdg: f64, age: f64, error: f64, by: u8, passive: bool,
    /// Damage seen by the player's side (request of P, 02/12/2026): "none", "hit", "damaged",
    /// "destroyed", and the systems its fire was seen to hit (name, group, destroyed).
    seen: &'static str,
    seen_systems: Vec<SeenSystem>,
    /// Lot M26 (point 26.25): silhouette of an identified combat vehicle (its type is known), drawn
    /// with the damage level seen only (point 14.30).
    veh: Option<VehShape>,
    /// F-34: the player's posture on the contact.
    posture: Option<&'static str>,
    /// Registry 46.6: aircraft in the contact (a raid), 1 otherwise.
    count: u32,
}

#[derive(serde::Serialize)]
pub struct SeenSystem { name: String, group: &'static str, destroyed: bool }

#[tauri::command(async)]
pub fn sim_contact_card(sim: tauri::State<'_, Sim>, contact: u32) -> Result<Option<ContactCard>, String> {
    let base = sim.base.clone();
    sim.inspect(move |e| {
        use storm_core::engine::sense::Class;
        let now = e.tick().0;
        use storm_core::engine::damage::SysKind;
        let pic = e.picture(PLAYER_SIDE);
        let t = pic.confirmed().find(|t| t.contact == contact)?;
        let identified = t.class == Class::Identified;
        let cls = match t.class { Class::Detected => 0, Class::Classified => 1, Class::Identified => 2 };
        use storm_core::engine::sense::{AIR, SURFACE, SUBSURFACE, LAND};
        let domain = (t.class != Class::Detected).then_some(match t.domain { AIR => "dom.air", SURFACE => "dom.surface", SUBSURFACE => "dom.subsurface", LAND => "dom.ground", _ => "dom.facility" });
        // Nothing of the unit behind a contact not identified (its type is not known).
        if !identified {
            return Some(ContactCard { contact, unit: None, cls, domain, lat: t.lat / DEG, lon: t.lon / DEG, alt: t.alt, spd: t.spd, hdg: (t.hdg / DEG).rem_euclid(360.0),
                age: now.saturating_sub(t.last.0) as f64 * TICK_S, error: t.error, by: t.by, passive: t.estimated(storm_core::time::Tick(now)), seen: "none", seen_systems: Vec::new(), veh: None,
                posture: e.posture(PLAYER_SIDE, contact).map(|p| p.key()), count: e.raid_count(t) });
        }
        let (seen, seen_systems) = match BDA_CACHE.lock() {
            Ok(mut c) => {
                bda_read(e, &mut c);
                let level = seen_level(c.seen.get(&t.src).copied());
                let systems = c.systems.get(&t.src).map(|v| v.iter().map(|(k, d)| SeenSystem {
                    name: storm_scenario::log::system_name(e, t.src, *k, lang()),
                    group: match k { SysKind::Sensor(_) => "sensor", SysKind::Launcher(_) => "weapon", SysKind::Propulsion | SysKind::Power => "propulsion", SysKind::Command => "command" },
                    destroyed: *d,
                }).collect()).unwrap_or_default();
                (level, systems)
            }
            Err(_) => ("none", Vec::new()),
        };
        Some(ContactCard {
            contact, unit: Some(t.src.0), cls, domain, lat: t.lat / DEG, lon: t.lon / DEG, alt: t.alt, spd: t.spd, hdg: (t.hdg / DEG).rem_euclid(360.0),
            age: now.saturating_sub(t.last.0) as f64 * TICK_S, error: t.error, by: t.by, passive: t.estimated(storm_core::time::Tick(now)), seen, seen_systems,
            veh: base.as_deref().and_then(|_| veh_shape(e, t.src)),
            posture: e.posture(PLAYER_SIDE, contact).map(|p| p.key()),
            count: e.raid_count(t),
        })
    })
}

/// Point 7.7: delegation of the player's side to the AI, as the menu shows it: on or not, the
/// components and nations given, the player's nations (with their unit count).
#[derive(serde::Serialize)]
pub struct DelegationView { on: bool, domains: Vec<&'static str>, nations: Vec<String>, available: Vec<(String, usize)>, cfg: [u8; 3] }

/// Nation of each unit of the player's side: the scenario's, else the platform's first (a save).
fn player_nations(e: &Engine, base: &Base, known: &BTreeMap<u32, String>) -> BTreeMap<u32, String> {
    e.units().iter().filter(|u| u.side == PLAYER_SIDE).filter_map(|u| known.get(&u.id.0).cloned()
        .or_else(|| base.platforms.get(u.platform as usize).and_then(|p| p.nations.first().cloned())).map(|n| (u.id.0, n))).collect()
}

#[tauri::command(async)]
pub fn sim_delegation(sim: tauri::State<'_, Sim>) -> Result<DelegationView, String> {
    use storm_core::engine::sense::{AIR, LAND, SURFACE};
    let base = sim.base.clone().ok_or("engine not running")?;
    let known = sim.nations.lock().map_err(|_| "nations lock")?.clone();
    sim.inspect(move |e| {
        let nations = player_nations(e, &base, &known);
        let mut count: BTreeMap<String, usize> = BTreeMap::new();
        for u in e.units().iter().filter(|u| u.side == PLAYER_SIDE && u.alive) { if let Some(n) = nations.get(&u.id.0) { *count.entry(n.clone()).or_default() += 1; } }
        let on = e.ai_sides().contains(&PLAYER_SIDE);
        let scope = e.ai_scope(PLAYER_SIDE);
        let d = scope.map_or(0, |s| s.domains);
        let domains = [(AIR, "air"), (SURFACE, "mer"), (LAND, "terre")].iter().filter(|(b, _)| d & b != 0).map(|(_, k)| *k).collect();
        let given: std::collections::BTreeSet<String> = scope.map(|s| s.units.iter().filter_map(|id| nations.get(&id.0).cloned()).collect()).unwrap_or_default();
        let cfg = DELEGATE_CFG.lock().map(|c| *c).unwrap_or(storm_ai::DELEGATE_DEFAULT.code());
        DelegationView { on, domains, nations: given.into_iter().collect(), available: count.into_iter().collect(), cfg }
    })
}

/// Registry 26.32: the settings last chosen for the delegated commander (menu), NATO,
/// methodical, veteran at first.
static DELEGATE_CFG: Mutex<[u8; 3]> = Mutex::new([0, 2, 1]);

/// Point 7.7: give the components `domains` ("air", "mer", "terre"; all when empty) of the
/// units of `nations` (all when empty) of the player's side to an AI commander of settings `cfg`
/// (doctrine, profile, difficulty as `storm_ai::Config::code`; registry 26.32: chosen in the
/// menu, NATO, methodical, veteran by default); `off`: take them back. Registry 26.32: sent as
/// journaled orders (`Command::DelegateUnit`, `Command::Delegate`), so that a replay reproduces
/// the delegation; a commander already in place keeps its settings (take back first to change).
#[tauri::command(async)]
pub fn sim_delegate(sim: tauri::State<'_, Sim>, seq: u32, domains: Vec<String>, nations: Vec<String>, off: bool, cfg: Option<[u8; 3]>) -> Result<(), String> {
    let base = sim.base.clone().ok_or("engine not running")?;
    let known = sim.nations.lock().map_err(|_| "nations lock")?.clone();
    let cfg = storm_ai::Config::from_code(cfg.unwrap_or(storm_ai::DELEGATE_DEFAULT.code())).code();
    crate::diag::log("order", &format!("delegation off {off} domains {domains:?} nations {nations:?} cfg {cfg:?}"));
    if off { return sim.send(Ctl::Order(seq, Command::Delegate { side: PLAYER_SIDE, on: false, cfg, domains: 0 })); }
    if let Ok(mut c) = DELEGATE_CFG.lock() { *c = cfg; }
    storm_ai::install();
    let scope = sim.inspect(move |e| {
        let all = player_nations(e, &base, &known);
        storm_scenario::file::ai_scope(e, PLAYER_SIDE, &domains, &nations, &all)
    })??;
    let whole = scope.domains == 0 && scope.units.is_empty();
    for u in &scope.units { sim.send(Ctl::Order(seq, Command::DelegateUnit { side: PLAYER_SIDE, unit: *u }))?; }
    // A delegation of the whole side has no scope: domains 0 and no unit.
    sim.send(Ctl::Order(seq, Command::Delegate { side: PLAYER_SIDE, on: true, cfg, domains: if whole { 0 } else { scope.domains } }))
}

/// Point 3.21 (Test 1 Naval, 02/12/2026): one of the player's units attacked in the last minute
/// that its rules of engagement keep from answering (hold, or tight against an attacker its side
/// has not identified as hostile).
#[derive(serde::Serialize)]
pub struct RoeBlocked { unit: u32, name: String, level: String, lat: f64, lon: f64 }

#[tauri::command(async)]
pub fn sim_roe_blocked(sim: tauri::State<'_, Sim>) -> Result<Vec<RoeBlocked>, String> {
    use storm_core::engine::sense::{domain_of, Class};
    use storm_core::engine::weapons::{Event, RoeLevel};
    let names = sim.names();
    sim.inspect(move |e| {
        let now = e.tick().0;
        let recent = |t: u64| now.saturating_sub(t) <= 6_000;
        let mut shooter: BTreeMap<u32, UnitId> = BTreeMap::new();
        let mut attacked: BTreeMap<UnitId, UnitId> = BTreeMap::new();
        for ev in e.engagements() {
            match ev {
                Event::Launch { munition, shooter: s, .. } => { shooter.insert(*munition, *s); }
                Event::Effect { t, munition, target, .. } if recent(t.0) => { if let Some(s) = shooter.get(munition) { attacked.insert(*target, *s); } }
                Event::DirectShot { t, shooter: s, target, .. } if recent(t.0) => { attacked.insert(*target, *s); }
                _ => {}
            }
        }
        let pic = e.picture(PLAYER_SIDE);
        attacked.into_iter().filter_map(|(id, by)| {
            let u = e.unit(id).filter(|u| u.alive && u.side == PLAYER_SIDE)?;
            let a = e.unit(by).filter(|a| a.side != PLAYER_SIDE)?;
            let level = e.roe_against(id, domain_of(&a))?;
            let identified = pic.track_of(by).is_some_and(|tr| tr.class == Class::Identified);
            let blocked = match level { RoeLevel::Hold => true, RoeLevel::Tight => !identified, _ => false };
            blocked.then(|| RoeBlocked { unit: id.0, name: names.get(&id.0).cloned().unwrap_or_default(), level: level.label().to_string(), lat: u.lat / DEG, lon: u.lon / DEG })
        }).collect()
    })
}

#[derive(serde::Serialize)]
pub struct MissionView { side: u8, name: String, label: String, state: String, lon: f64, lat: f64, radius: f64, units: usize, poly: Option<Vec<[f64; 2]>> }

#[derive(serde::Serialize)]
pub struct DecisionView { tick: u64, side: u8, level: String, text: String }

#[derive(serde::Serialize)]
pub struct AiView { sides: Vec<u8>, missions: Vec<MissionView>, decisions: Vec<DecisionView> }

/// Missions on the map and the AI's decision log (lot P8.8): the player's own missions always;
/// those of the AI sides and their decisions only in God eyes (decision 7 of lot P8).
#[tauri::command(async)]
pub fn sim_ai(sim: tauri::State<'_, Sim>, god: bool) -> Result<AiView, String> {
    use storm_core::engine::missions::MissionState;
    let names = sim.names();
    sim.inspect(move |e| {
        let sides = e.ai_sides();
        let shown = |side: u8| god || side == PLAYER_SIDE;
        let missions = e.missions().values().filter(|m| matches!(m.state, MissionState::Active | MissionState::Waiting) && shown(m.side)).filter_map(|m| {
            let z = m.kind.zone().or_else(|| m.legs.keys().filter_map(|id| e.unit(*id)).next().map(|u| storm_core::engine::missions::Zone { lat: u.lat, lon: u.lon, radius: 5_000.0 }))?;
            Some(MissionView { side: m.side, name: crate::names::tx(&m.name), label: t(m.kind.label(), &[]), state: "active".into(), lon: z.lon / DEG, lat: z.lat / DEG, radius: z.radius, units: m.legs.len(), poly: mission_poly(e, m.id) }).map(|mut v| { if m.state == MissionState::Waiting { v.state = "waiting".into(); v.label = format!("{} ({})", v.label, t("mission.waiting", &[])); } v })
        }).collect();
        let decisions = if god {
            e.decisions().iter().rev().take(300).rev().map(|d| DecisionView { tick: d.tick.0, side: d.side, level: format!("{:?}", d.level),
                text: auto_text(&d.text, &names).unwrap_or_else(|| storm_scenario::i18n::msg(lang(), &d.text)) }).collect()
        } else { Vec::new() };
        AiView { sides, missions, decisions }
    })
}

// ---- Damage on the map (lot P9.6 bis) ---------------------------------------------------------

#[derive(serde::Serialize)]
pub struct HurtUnit {
    id: u32,
    /// Share of damage (0 intact, 1 wrecked), and the capabilities lost.
    dmg: f64,
    radar: bool,
    weapons: bool,
    mobility: bool,
    fire: bool,
    /// Out of action (lot P10.92): an installation or a system that lost its function.
    out: bool,
}

/// Overall state of a unit in a word (lot P10.92).
fn status_word(s: Option<storm_core::engine::damage::Status>) -> &'static str {
    use storm_core::engine::damage::Status as S;
    match s { Some(S::Damaged) => "damaged", Some(S::OutOfAction { .. }) => "out", Some(S::Destroyed) => "destroyed", _ => "ok" }
}

/// Minutes before a unit out of action is back (lot P10.92).
fn out_minutes(e: &Engine, id: UnitId) -> Option<f64> {
    match e.status(id) {
        Some(storm_core::engine::damage::Status::OutOfAction { until: Some(t) }) => Some(t.0.saturating_sub(e.tick().0) as f64 * storm_core::time::TICK_S / 60.0),
        _ => None,
    }
}

#[derive(serde::Serialize)]
pub struct Wreck {
    lat: f64,
    lon: f64,
    /// Tick it was destroyed; whose it was (0: the player's, 1: a contact of the player).
    tick: u64,
    own: bool,
}

#[derive(serde::Serialize)]
pub struct Bda {
    contact: u32,
    /// "hit" (struck, effect unknown), "damaged", "destroyed".
    level: &'static str,
}

#[derive(serde::Serialize)]
pub struct StatusView { hurt: Vec<HurtUnit>, wrecks: Vec<Wreck>, bda: Vec<Bda> }

/// What the engagement log has said so far about the player's fire (read once per event).
#[derive(Default)]
struct BdaCache {
    read: usize, shooter: BTreeMap<u32, UnitId>, seen: BTreeMap<UnitId, u8>, deaths: BTreeMap<UnitId, u64>,
    /// Systems of a unit the player's fire was seen to hit (request of P, 02/12/2026: the card of
    /// an enemy shows only the damage its side saw): kind, and whether it was destroyed.
    systems: BTreeMap<UnitId, Vec<(storm_core::engine::damage::SysKind, bool)>>,
}
static BDA_CACHE: std::sync::Mutex<BdaCache> = std::sync::Mutex::new(BdaCache { read: 0, shooter: BTreeMap::new(), seen: BTreeMap::new(), deaths: BTreeMap::new(), systems: BTreeMap::new() });

/// Reads the new events of the engagement log into the assessment cache (once per event; started
/// again when the log is shorter, after a load).
fn bda_read(e: &Engine, c: &mut BdaCache) {
    use storm_core::engine::combat::{Effect as VE, HitResult};
    use storm_core::engine::weapons::{Event, Outcome};
    let log = e.engagements();
    if log.len() < c.read { *c = BdaCache::default(); }
    let side_of = |id: UnitId| e.unit(id).map(|u| u.side);
    let BdaCache { read, shooter, seen, deaths, systems } = c;
    let bump = |m: &mut BTreeMap<UnitId, u8>, u: UnitId, l: u8| { let x = m.entry(u).or_insert(0); *x = (*x).max(l); };
    for ev in &log[*read..] {
        match ev {
            Event::Launch { munition, shooter: s, .. } => { shooter.insert(*munition, *s); }
            Event::Effect { t, munition, target, outcome, .. } => {
                if *outcome == Outcome::Killed { deaths.insert(*target, t.0); }
                let mine = shooter.get(munition).and_then(|s| side_of(*s)) == Some(PLAYER_SIDE);
                if mine { match outcome { Outcome::Killed => bump(seen, *target, 3), Outcome::Damaged => bump(seen, *target, 2), Outcome::Impact => bump(seen, *target, 1), Outcome::Unharmed => {} } }
            }
            Event::DirectResult { t, shooter: s, target, result: HitResult::Hit { effect, .. }, .. } => {
                if matches!(effect, VE::Killed | VE::Exploded) { deaths.insert(*target, t.0); }
                if side_of(*s) == Some(PLAYER_SIDE) { bump(seen, *target, match effect { VE::Killed | VE::Exploded => 3, VE::Damaged => 2, VE::None => 1 }); }
            }
            Event::SystemHit { unit, system, destroyed, .. } => {
                if seen.contains_key(unit) {
                    bump(seen, *unit, 2);
                    let l = systems.entry(*unit).or_default();
                    match l.iter_mut().find(|(k, _)| k == system) { Some(x) => x.1 |= *destroyed, None => l.push((*system, *destroyed)) }
                }
            }
            // Registry 26.67: an indirect-fire burst, or a bomb or missile on a vehicle, reads as
            // the other hits (a burst without effect is a miss, as the engagement log says it).
            Event::Blast { t, munition, target, effect, .. } => {
                if matches!(effect, VE::Killed | VE::Exploded) { deaths.insert(*target, t.0); }
                let mine = shooter.get(munition).and_then(|s| side_of(*s)) == Some(PLAYER_SIDE);
                if mine { match effect { VE::Killed | VE::Exploded => bump(seen, *target, 3), VE::Damaged => bump(seen, *target, 2), VE::None => {} } }
            }
            Event::Sunk { t, unit } => { deaths.insert(*unit, t.0); if seen.contains_key(unit) { bump(seen, *unit, 3); } }
            // Lot M30a (point 27.13): a mine of the player's side that burst under a ship counts
            // as its fire (a hit; the damage seen follows as for a munition).
            Event::MineBurst { side, target, .. } if *side == PLAYER_SIDE => bump(seen, *target, 1),
            _ => {}
        }
    }
    *read = log.len();
}

/// What the map shows of damage (lot P9.6 bis): the player's damaged units and the capabilities
/// they lost, the units destroyed in the last two minutes (the player's, and the contacts it was
/// tracking or had hit), and the battle damage assessment of its contacts, from what its own
/// fire did (a hit, a damage seen, a kill) — never from what it could not have seen.
#[tauri::command(async)]
pub fn sim_status(sim: tauri::State<'_, Sim>) -> Result<StatusView, String> {
    use storm_core::engine::damage::{SysKind, SysState};
    use storm_core::engine::sense::SensorKind;
    sim.inspect(|e| {
        let now = e.tick().0;
        let mut hurt = Vec::new();
        for u in e.units().into_iter().filter(|u| u.side == PLAYER_SIDE && u.alive) {
            let (mut dmg, mut radar, mut weapons, mut mobility, mut fire) = (0.0, false, false, false, false);
            if let Some(h) = e.hull(u.id) {
                dmg = (h.dp_lost / h.dp_max).min(1.0);
                fire = h.burning();
                for sy in h.systems.iter().filter(|s| s.state != SysState::Ok) {
                    match sy.kind {
                        SysKind::Sensor(i) => { if e.fits(u.id).get(i as usize).and_then(|f| e.sensor_model(f.model)).is_some_and(|m| m.kind == SensorKind::Radar) { radar = true; } }
                        SysKind::Launcher(_) => weapons = true,
                        SysKind::Propulsion => mobility = true,
                        SysKind::Command => {}
                        SysKind::Power => radar = true,
                    }
                }
            }
            if let Some(v) = e.vehicle(u.id) {
                let crew = f64::from(v.crew.max(1));
                dmg = dmg.max(f64::from(v.damage.crew_lost) / crew).max(if v.damage.immobilised || v.damage.weapons_out { 0.5 } else if v.damage.hits > 0 { 0.1 } else { 0.0 });
                weapons |= v.damage.weapons_out;
                mobility |= v.damage.immobilised;
                radar |= v.damage.optics_out;
            }
            let out = matches!(e.status(u.id), Some(storm_core::engine::damage::Status::OutOfAction { .. }));
            if dmg > 0.0 || radar || weapons || mobility || fire || out { hurt.push(HurtUnit { id: u.id.0, dmg, radar, weapons, mobility, fire, out }); }
        }
        // Battle damage assessment, from the player's own fire.
        let pic = e.picture(PLAYER_SIDE);
        let mut cache = BDA_CACHE.lock().map_err(|_| ()).ok();
        let Some(c) = cache.as_deref_mut() else { return StatusView { hurt, wrecks: vec![], bda: vec![] } };
        bda_read(e, c);
        let BdaCache { seen, deaths, .. } = c;
        let bda = seen.iter().filter_map(|(u, l)| pic.track_of(*u).map(|tr| Bda { contact: tr.contact, level: match l { 3 => "destroyed", 2 => "damaged", _ => "hit" } })).collect();
        let wrecks = deaths.iter().filter(|(_, t)| now.saturating_sub(**t) < 12_000).filter_map(|(id, t)| {
            let u = e.unit(*id)?;
            let own = u.side == PLAYER_SIDE;
            // Someone else's wreck only if the player saw it go (tracked, or hit by its fire).
            if !own && !(seen.contains_key(id) || pic.track_of(*id).is_some()) { return None; }
            Some(Wreck { lat: u.lat / DEG, lon: u.lon / DEG, tick: *t, own })
        }).collect();
        StatusView { hurt, wrecks, bda }
    })
}

// ---- Losses summary (lot P9.6 bis, step 2) -----------------------------------------------------

#[derive(serde::Serialize)]
pub struct LossRow { id: Option<u32>, name: String, what: String, level: &'static str, tick: u64, lat: f64, lon: f64 }

#[derive(serde::Serialize)]
pub struct SpentRow { name: String, rounds: u32 }

#[derive(serde::Serialize)]
pub struct LossesView {
    /// The player's units destroyed and damaged; the contacts its fire struck (as it saw them).
    received: Vec<LossRow>,
    inflicted: Vec<LossRow>,
    /// Totals: own destroyed, own damaged; foes destroyed, damaged, hit.
    own_lost: usize, own_damaged: usize, foe_destroyed: usize, foe_damaged: usize, foe_hit: usize,
    /// Rounds the player fired, by weapon (missiles, bombs, torpedoes; gun bursts as rounds).
    spent: Vec<SpentRow>,
}

/// Names under which the player knew the contacts it struck (kept once a track is gone).
static FOE_LABELS: std::sync::Mutex<BTreeMap<u32, String>> = std::sync::Mutex::new(BTreeMap::new());

/// Forgets what was read from the previous world's log (new game or loaded save).
fn reset_caches() {
    if let Ok(mut b) = BDA_CACHE.lock() { *b = BdaCache::default(); }
    if let Ok(mut f) = FOE_LABELS.lock() { f.clear(); }
    LAST_SPACE_REQUEST.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// Losses received and inflicted, and rounds spent, for the player's side (lot P9.6 bis).
#[tauri::command(async)]
pub fn sim_losses(sim: tauri::State<'_, Sim>) -> Result<LossesView, String> {
    use storm_core::engine::combat::{Effect as VE, HitResult};
    use storm_core::engine::sense::Class;
    use storm_core::engine::weapons::{Event, Outcome};
    let base = sim.base.clone().ok_or("engine not running")?;
    let names = sim.names();
    sim.inspect(move |e| {
        let side_of = |id: UnitId| e.unit(id).map(|u| u.side);
        let pname = |u: &storm_core::engine::Unit| base.platforms.get(u.platform as usize).map(|p| crate::names::tx(&p.name)).unwrap_or_default();
        let pic = e.picture(PLAYER_SIDE);
        let mut shooter: BTreeMap<u32, UnitId> = BTreeMap::new();
        let mut struck: BTreeMap<UnitId, (u8, u64)> = BTreeMap::new();
        let mut dead: BTreeMap<UnitId, u64> = BTreeMap::new();
        let mut spent: BTreeMap<String, u32> = BTreeMap::new();
        let up = |m: &mut BTreeMap<UnitId, (u8, u64)>, u: UnitId, l: u8, t: u64| { let x = m.entry(u).or_insert((0, t)); if l > x.0 { *x = (l, t); } };
        for ev in e.engagements() {
            match ev {
                Event::Launch { munition, shooter: s, weapon, .. } => {
                    shooter.insert(*munition, *s);
                    if side_of(*s) == Some(PLAYER_SIDE) { *spent.entry(e.weapon_model(*weapon).map(|m| crate::names::tx(&m.name)).unwrap_or_default()).or_default() += 1; }
                }
                Event::DirectShot { shooter: s, model, .. } => {
                    if side_of(*s) == Some(PLAYER_SIDE) { *spent.entry(e.direct_model(*model).map(|m| crate::names::tx(&m.name)).unwrap_or_default()).or_default() += 1; }
                }
                Event::Effect { t, munition, target, outcome, .. } => {
                    if *outcome == Outcome::Killed { dead.insert(*target, t.0); }
                    if shooter.get(munition).and_then(|s| side_of(*s)) == Some(PLAYER_SIDE) {
                        match outcome { Outcome::Killed => up(&mut struck, *target, 3, t.0), Outcome::Damaged => up(&mut struck, *target, 2, t.0), Outcome::Impact => up(&mut struck, *target, 1, t.0), Outcome::Unharmed => {} }
                    }
                }
                Event::DirectResult { t, shooter: s, target, result: HitResult::Hit { effect, .. }, .. } => {
                    if matches!(effect, VE::Killed | VE::Exploded) { dead.insert(*target, t.0); }
                    if side_of(*s) == Some(PLAYER_SIDE) { up(&mut struck, *target, match effect { VE::Killed | VE::Exploded => 3, VE::Damaged => 2, VE::None => 1 }, t.0); }
                }
                // Registry 26.67: indirect-fire bursts and bombs on vehicles, as the other hits.
                Event::Blast { t, munition, target, effect, .. } => {
                    if matches!(effect, VE::Killed | VE::Exploded) { dead.insert(*target, t.0); }
                    if shooter.get(munition).and_then(|s| side_of(*s)) == Some(PLAYER_SIDE) {
                        match effect { VE::Killed | VE::Exploded => up(&mut struck, *target, 3, t.0), VE::Damaged => up(&mut struck, *target, 2, t.0), VE::None => {} }
                    }
                }
                Event::Sunk { t, unit } => { dead.insert(*unit, t.0); if struck.contains_key(unit) { up(&mut struck, *unit, 3, t.0); } }
                _ => {}
            }
        }
        let mut received = Vec::new();
        for u in e.units().into_iter().filter(|u| u.side == PLAYER_SIDE) {
            let name = names.get(&u.id.0).map(|n| crate::names::tx(n)).unwrap_or_else(|| pname(&u));
            if !u.alive {
                received.push(LossRow { id: Some(u.id.0), name, what: pname(&u), level: "destroyed", tick: dead.get(&u.id).copied().unwrap_or(0), lat: u.lat / DEG, lon: u.lon / DEG });
                continue;
            }
            let dmg = e.hull(u.id).map_or(0.0, |h| h.dp_lost / h.dp_max) + e.vehicle(u.id).map_or(0.0, |v| f64::from(v.damage.hits.min(1)) * 0.1);
            if dmg > 0.0 { received.push(LossRow { id: Some(u.id.0), name, what: pname(&u), level: "damaged", tick: 0, lat: u.lat / DEG, lon: u.lon / DEG }); }
        }
        received.sort_by(|a, b| (a.level != "destroyed").cmp(&(b.level != "destroyed")).then(b.tick.cmp(&a.tick)));
        let mut labels = FOE_LABELS.lock().unwrap_or_else(|p| p.into_inner());
        let mut inflicted = Vec::new();
        for (uid, (lvl, t)) in &struck {
            let Some(u) = e.unit(*uid) else { continue };
            if u.side == PLAYER_SIDE { continue; }
            if let Some(tr) = pic.track_of(*uid) {
                let lab = if tr.class == Class::Identified { format!("C{} · {}", tr.contact, pname(&u)) } else { format!("C{}", tr.contact) };
                labels.insert(uid.0, lab);
            }
            let name = labels.get(&uid.0).cloned().unwrap_or_else(|| t_("loss.unknown"));
            inflicted.push(LossRow { id: None, name, what: String::new(), level: match lvl { 3 => "destroyed", 2 => "damaged", _ => "hit" }, tick: *t, lat: u.lat / DEG, lon: u.lon / DEG });
        }
        inflicted.sort_by_key(|r| std::cmp::Reverse(r.tick));
        let count = |v: &[LossRow], l: &str| v.iter().filter(|r| r.level == l).count();
        LossesView {
            own_lost: count(&received, "destroyed"), own_damaged: count(&received, "damaged"),
            foe_destroyed: count(&inflicted, "destroyed"), foe_damaged: count(&inflicted, "damaged"), foe_hit: count(&inflicted, "hit"),
            spent: spent.into_iter().filter(|(n, _)| !n.is_empty()).map(|(name, rounds)| SpentRow { name, rounds }).collect(),
            received, inflicted,
        }
    })
}
fn t_(k: &str) -> String { t(k, &[]) }

// ---- Doctrine by level (lot P9.5) ---------------------------------------------------------------

/// Where a unit's rules come from, in words.
/// A doctrine level in words ("mission CAP-1", "formation Feinte ouest", "camp").
fn level_words(e: &Engine, l: storm_core::engine::weapons::Level) -> String {
    use storm_core::engine::weapons::Level as L;
    match l {
        L::Unit => t("doc.from_unit", &[]),
        L::Mission(m) => t("doc.from_mission", &[&e.missions().get(&m).map(|m| crate::names::tx(&m.name)).unwrap_or_default()]),
        L::Formation(f) => t("doc.from_formation", &[&e.formations().get(f as usize).map(|f| crate::names::tx(&f.name)).unwrap_or_default()]),
        L::Side(_) => t("doc.from_side", &[]),
    }
}

fn roe_from(e: &Engine, unit: UnitId) -> String {
    use storm_core::engine::weapons::Level as L;
    match e.roe_origin(unit) {
        Some(L::Unit) => t("doc.from_unit", &[]),
        Some(L::Mission(m)) => t("doc.from_mission", &[&e.missions().get(&m).map(|m| crate::names::tx(&m.name)).unwrap_or_default()]),
        Some(L::Formation(f)) => t("doc.from_formation", &[&e.formations().get(f as usize).map(|f| crate::names::tx(&f.name)).unwrap_or_default()]),
        Some(L::Side(_)) | None => t("doc.from_side", &[]),
    }
}

#[derive(serde::Serialize)]
pub struct DoctrineRow { id: u32, name: String, roe: Option<String>, units: usize, dom: [u8; 4], ids: Vec<u32>, emcon: Option<String> }

#[derive(serde::Serialize)]
pub struct DoctrineView { side: String, side_dom: [u8; 4], side_emcon: Option<String>, missions: Vec<DoctrineRow>, formations: Vec<DoctrineRow>, own: usize,
    /// Point 7.1: the side's weapon doctrine by target domain (air, surface, land, subsurface): rounds and % of reach, 0 = default.
    weapons: [[u8; 2]; 4],
    /// Point 26.2: the side's air tactics (crank, notch, emission control by threat, attack
    /// profile): 0 default (on), 1 on, 2 off.
    air_tactics: [u8; 4],
    /// Registry 53.2: the side's game rules of the air tactics (radar_battery, plan_first): 0
    /// default (off), 1 on, 2 off.
    air_rules: [u8; 2],
    /// Registry 53.6: engine tick of this view, so that the window can tell an order still waiting
    /// for its tick from one the engine did not follow.
    tick: u64,
    /// Point 26.12: the side's air logistics (loadout, relief, aar, relief_pool): 0 default, 1 on, 2 off.
    air_logistics: [u8; 4],
    /// Point 26.14: the side's depth reflex of the submarines: 0 default (on), 1 on, 2 off.
    sub_reflex: u8,
    /// Lot M31d (point 26.22): the side's shoot and scoot: 0 default (off), 1 on, 2 off.
    shoot_scoot: u8,
    ammo_economy: bool,
    ammo_economy_units: Vec<(u32, String, Option<bool>)>,
}

/// Rules of the player's side, of its active missions and of its formations (lot P9.5).
#[tauri::command(async)]
pub fn sim_doctrine(sim: tauri::State<'_, Sim>) -> Result<DoctrineView, String> {
    use storm_core::engine::missions::MissionState;
    let names = sim.names();
    sim.inspect(move |e| {
        let d = e.doctrine();
        let dr = e.domain_roe();
        let le = e.level_emcon();
        let missions = e.missions().values().filter(|m| m.side == PLAYER_SIDE && matches!(m.state, MissionState::Active | MissionState::Waiting))
            .map(|m| DoctrineRow { id: m.id, name: crate::names::tx(&m.name), roe: d.missions.get(&m.id).map(|r| r.label().into()), units: m.legs.len(), dom: dr.missions.get(&m.id).copied().unwrap_or_default(), ids: m.legs.keys().map(|u| u.0).collect(), emcon: le.missions.get(&m.id).map(|x| x.label().into()) }).collect();
        let formations = e.formations().iter().enumerate()
            .filter(|(_, f)| f.units.first().and_then(|u| e.unit(*u)).is_some_and(|u| u.side == PLAYER_SIDE))
            .map(|(i, f)| DoctrineRow { id: i as u32, name: crate::names::tx(&f.name), roe: d.formations.get(&(i as u32)).map(|r| r.label().into()), units: f.units.len(), dom: dr.formations.get(&(i as u32)).copied().unwrap_or_default(), ids: f.units.iter().map(|u| u.0).collect(), emcon: le.formations.get(&(i as u32)).map(|x| x.label().into()) }).collect();
        let own = e.units().into_iter().filter(|u| u.side == PLAYER_SIDE && u.alive && matches!(e.roe_origin(u.id), Some(storm_core::engine::weapons::Level::Unit))).count();
        {
            let w = e.weapon_doctrine().of(Some(PLAYER_SIDE), UnitId(u32::MAX));
            let weapons = std::array::from_fn(|d| [w.rounds[d], w.range_pct[d]]);
            let air_tactics = e.air_tactics().sides.get(&PLAYER_SIDE).copied().unwrap_or_default();
            let air_rules = e.air_rules().sides.get(&PLAYER_SIDE).copied().unwrap_or_default();
            let air_logistics = e.air_logistics().codes(PLAYER_SIDE, None);
            let sub_reflex = e.sub_reflex().sides.get(&PLAYER_SIDE).copied().unwrap_or_default();
            let shoot_scoot = e.emplacement().sides.get(&PLAYER_SIDE).copied().unwrap_or_default();
            let economy = e.ammo_economy();
            let ammo_economy = economy.sides.contains(&PLAYER_SIDE);
            let ammo_economy_units = e.units().iter().filter(|u| u.alive && u.side == PLAYER_SIDE
                && e.arsenal(u.id).is_some_and(|a| !a.launchers.is_empty()))
                .map(|u| (u.id.0, names.get(&u.id.0).cloned().unwrap_or_else(|| u.id.0.to_string()),
                    economy.units.get(&u.id).copied())).collect();
            DoctrineView { side: e.side_roe(PLAYER_SIDE).label().into(), side_dom: dr.sides.get(&PLAYER_SIDE).copied().unwrap_or_default(), side_emcon: le.sides.get(&PLAYER_SIDE).map(|x| x.label().into()), missions, formations, own, weapons, air_tactics, air_rules, tick: e.tick().0, air_logistics, sub_reflex, shoot_scoot, ammo_economy, ammo_economy_units }
        }
    })
}

/// Set the rules of the side, a mission or a formation (`level` None: inherit), overwriting or
/// not the units' own settings (lot P9.5).
#[tauri::command(async)]
pub fn sim_doctrine_set(sim: tauri::State<'_, Sim>, seq: u32, scope: String, id: u32, level: Option<String>, overwrite: bool) -> Result<(), String> {
    use storm_core::engine::weapons::{Level as L, RoeLevel};
    let lv = match scope.as_str() { "side" => L::Side(PLAYER_SIDE), "mission" => L::Mission(id), "formation" => L::Formation(id), x => return Err(format!("unknown scope {x}")) };
    let roe = match level.as_deref() { None | Some("inherit") => None, Some(x) => Some(RoeLevel::parse(x).ok_or("unknown level")?) };
    sim.send(Ctl::Order(seq, Command::SetLevelRoe { level: lv, roe, overwrite }))
}

/// Rules against one domain of contact (lot P9.5): `scope` side, mission, formation or unit;
/// `domain` air, surface, subsurface or land; `level` None or "inherit" to inherit.
#[tauri::command(async)]
pub fn sim_doctrine_domain(sim: tauri::State<'_, Sim>, seq: u32, scope: String, id: u32, domain: String, level: Option<String>) -> Result<(), String> {
    use storm_core::engine::sense::{AIR, LAND, SUBSURFACE, SURFACE};
    use storm_core::engine::weapons::{Level as L, RoeLevel};
    let lv = match scope.as_str() { "side" => L::Side(PLAYER_SIDE), "mission" => L::Mission(id), "formation" => L::Formation(id), "unit" => L::Unit, x => return Err(format!("unknown scope {x}")) };
    let dom = match domain.as_str() { "air" => AIR, "surface" => SURFACE, "subsurface" => SUBSURFACE, "land" => LAND, x => return Err(format!("unknown domain {x}")) };
    let roe = match level.as_deref() { None | Some("inherit") => None, Some(x) => Some(RoeLevel::parse(x).ok_or("unknown level")?) };
    sim.send(Ctl::Order(seq, Command::SetDomainRoe { level: lv, unit: UnitId(id), domain: dom, roe }))
}

/// Weapon doctrine of the player's side against one domain (point 7.1): `domain` air, surface,
/// land or subsurface; `rounds` per target (0 default, 1 to 8) and `range_pct` the firing distance
/// as a share of the reach (0 default, 30 to 100).
#[tauri::command(async)]
pub fn sim_doctrine_weapons(sim: tauri::State<'_, Sim>, seq: u32, domain: String, rounds: u8, range_pct: u8) -> Result<(), String> {
    let d = match domain.as_str() { "air" => 0u8, "surface" => 1, "land" => 2, "subsurface" => 3, x => return Err(format!("unknown domain {x}")) };
    sim.send(Ctl::Order(seq, Command::SetWeaponDoctrine { side: PLAYER_SIDE, unit: None, domain: d, rounds, range_pct }))
}

/// Depth reflex of the player's side or of one of its submarines (point 26.14): `scope` side or
/// unit (`id` the unit), `on` "on", "off", or None/"inherit".
#[tauri::command(async)]
pub fn sim_sub_reflex(sim: tauri::State<'_, Sim>, seq: u32, scope: String, id: u32, on: Option<String>) -> Result<(), String> {
    let unit = match scope.as_str() { "side" => None, "unit" => Some(UnitId(id)), x => return Err(format!("unknown scope {x}")) };
    let on = match on.as_deref() { None | Some("inherit") => None, Some("on") => Some(true), Some("off") => Some(false), Some(x) => return Err(format!("unknown setting {x}")) };
    sim.send(Ctl::Order(seq, Command::SetSubReflex { side: PLAYER_SIDE, unit, on }))
}

/// Lot M31d (point 26.22): shoot and scoot of the player's side or of one of its artillery units:
/// `scope` side or unit (`id` the unit), `on` "on", "off", or None/"inherit".
#[tauri::command(async)]
pub fn sim_shoot_scoot(sim: tauri::State<'_, Sim>, seq: u32, scope: String, id: u32, on: Option<String>) -> Result<(), String> {
    let unit = match scope.as_str() { "side" => None, "unit" => Some(UnitId(id)), x => return Err(format!("unknown scope {x}")) };
    let on = match on.as_deref() { None | Some("inherit") => None, Some("on") => Some(true), Some("off") => Some(false), Some(x) => return Err(format!("unknown setting {x}")) };
    sim.send(Ctl::Order(seq, Command::SetShootScoot { side: PLAYER_SIDE, unit, on }))
}

/// Registry 50.7: fire reserve of one of the player's units: it keeps `pct` % (0 to 100, 0 clears
/// it) of each weapon it carries now from its own automatic fire (`Command::SetFireReserve`).
#[tauri::command(async)]
pub fn sim_fire_reserve(sim: tauri::State<'_, Sim>, seq: u32, unit: u32, pct: u8) -> Result<(), String> {
    if pct > 100 { return Err("fire reserve: 0 to 100 %".into()); }
    let own = sim.inspect(move |e| e.unit(UnitId(unit)).is_some_and(|u| u.side == PLAYER_SIDE && u.alive))?;
    if !own { return Err(format!("unit {unit} is not one of the player's")); }
    sim.send(Ctl::Order(seq, Command::SetFireReserve { side: PLAYER_SIDE, unit: UnitId(unit), pct }))
}

/// Lot M31d (point 26.10): the jamming option of one of the player's escort missions.
#[tauri::command(async)]
pub fn sim_escort_jam(sim: tauri::State<'_, Sim>, seq: u32, id: u32, on: bool) -> Result<(), String> {
    let ok = sim.inspect(move |e| e.missions().get(&id).is_some_and(|m| m.side == PLAYER_SIDE && matches!(m.kind, storm_core::engine::missions::MissionKind::Escort { .. })))?;
    if !ok { return Err(t("link.err_none", &[])); }
    sim.send(Ctl::Order(seq, Command::SetEscortJam { id, on }))
}

/// Ammunition economy of the player's side or of a single unit.
#[tauri::command(async)]
pub fn sim_ammo_economy(sim: tauri::State<'_, Sim>, seq: u32, unit: Option<u32>, on: Option<bool>) -> Result<(), String> {
    sim.send(Ctl::Order(seq, Command::SetAmmoEconomy { side: PLAYER_SIDE, unit: unit.map(UnitId), on }))
}

/// Air tactic of the player's side or of one of its aircraft (point 26.2): `scope` side or unit
/// (`id` the unit), `tactic` crank, notch, emcon or profile, `on` "on", "off", or None/"inherit"
/// (back to the side's setting, or to the default for the side). Registry 48.15 / 48.17: `tactic`
/// may also name a game rule, `radar_battery` or `plan_first` (off by default).
#[tauri::command(async)]
pub fn sim_air_tactic(sim: tauri::State<'_, Sim>, seq: u32, scope: String, id: u32, tactic: String, on: Option<String>) -> Result<(), String> {
    use storm_core::engine::airtactics::{NAMES, RULE_NAMES, TACTICS};
    let unit = match scope.as_str() { "side" => None, "unit" => Some(UnitId(id)), x => return Err(format!("unknown scope {x}")) };
    let k = NAMES.iter().position(|n| *n == tactic).or_else(|| RULE_NAMES.iter().position(|n| *n == tactic).map(|r| TACTICS + r))
        .ok_or_else(|| format!("unknown tactic {tactic}"))?;
    let on = match on.as_deref() { None | Some("inherit") => None, Some("on") => Some(true), Some("off") => Some(false), Some(x) => return Err(format!("unknown setting {x}")) };
    sim.send(Ctl::Order(seq, Command::SetAirTactic { side: PLAYER_SIDE, unit, tactic: k as u8, on }))
}

/// Air logistics of the player's side or of one of its missions (point 26.12): `scope` side or
/// mission (`id` the mission), `option` loadout, relief, aar or relief_pool, `on` "on", "off", or
/// None/"inherit" (back to the side's setting, or to the default for the side).
#[tauri::command(async)]
pub fn sim_air_logistics(sim: tauri::State<'_, Sim>, seq: u32, scope: String, id: u32, option: String, on: Option<String>) -> Result<(), String> {
    use storm_core::engine::airlog::NAMES;
    let mission = match scope.as_str() { "side" => None, "mission" => Some(id), x => return Err(format!("unknown scope {x}")) };
    let k = NAMES.iter().position(|n| *n == option).ok_or_else(|| format!("unknown option {option}"))?;
    let on = match on.as_deref() { None | Some("inherit") => None, Some("on") => Some(true), Some("off") => Some(false), Some(x) => return Err(format!("unknown setting {x}")) };
    sim.send(Ctl::Order(seq, Command::SetAirLogistics { side: PLAYER_SIDE, mission, option: k as u8, on }))
}

/// Published configuration imposed on the aircraft of `platform` (engine index) in one of the
/// player's missions (point 26.12): `loadout` its index in the platform's catalog, None to leave
/// the choice free.
#[tauri::command(async)]
pub fn sim_mission_loadout(sim: tauri::State<'_, Sim>, seq: u32, id: u32, platform: u32, loadout: Option<u16>) -> Result<(), String> {
    let ok = sim.inspect(move |e| e.missions().get(&id).is_some_and(|m| m.side == PLAYER_SIDE)
        && loadout.is_none_or(|i| usize::from(i) < e.loadout_catalog(platform).len()))?;
    if !ok { return Err("no such mission or configuration".into()); }
    sim.send(Ctl::Order(seq, Command::SetMissionLoadout { id, platform, loadout }))
}

/// Lot P18.2b: configuration taken by one of the player's aircraft at its rearmings: `loadout` its
/// index in the platform's catalog (a published configuration or a loadout template), None back to
/// the automatic choice.
#[tauri::command(async)]
pub fn sim_unit_loadout(sim: tauri::State<'_, Sim>, seq: u32, unit: u32, loadout: Option<u16>) -> Result<(), String> {
    let ok = sim.inspect(move |e| e.unit(UnitId(unit)).is_some_and(|u| u.side == PLAYER_SIDE && u.alive && matches!(u.motion, Motion::Air(_))
        && loadout.is_none_or(|i| usize::from(i) < e.loadout_catalog(u.platform).len())))?;
    if !ok { return Err("no such aircraft or configuration".into()); }
    sim.send(Ctl::Order(seq, Command::SetUnitLoadout { unit: UnitId(unit), loadout }))
}

/// Emission posture of the side, a mission or a formation (lot P9.5): `emcon` silent,
/// navigation, radars or active; None or "inherit" removes a mission's or formation's posture.
#[tauri::command(async)]
pub fn sim_doctrine_emcon(sim: tauri::State<'_, Sim>, seq: u32, scope: String, id: u32, emcon: Option<String>) -> Result<(), String> {
    use storm_core::engine::sense::Emcon;
    use storm_core::engine::weapons::Level as L;
    let lv = match scope.as_str() { "side" => L::Side(PLAYER_SIDE), "mission" => L::Mission(id), "formation" => L::Formation(id), x => return Err(format!("unknown scope {x}")) };
    let em = match emcon.as_deref() { None | Some("inherit") => None, Some(x) => Some(Emcon::parse(x).ok_or("unknown emission state")?) };
    sim.send(Ctl::Order(seq, Command::SetLevelEmcon { level: lv, emcon: em }))
}

// ---- "Why?" (lot P9.6): what the unit is doing and why it does not fire ------------------------

#[derive(serde::Serialize)]
pub struct WhyLine {
    /// "info", "ok" (it fires or will), "warn" (something holds it back).
    level: &'static str,
    text: String,
}

/// The reasons behind a unit's current behaviour, in words: order waiting for a link, attack in
/// progress and its range, return on fuel, evasion, rules of engagement against the contacts
/// within reach, rounds spent, radars off, mission leg (lot P9.6, E9 "Why?").
#[tauri::command(async)]
pub fn sim_why(sim: tauri::State<'_, Sim>, id: u32) -> Result<Vec<WhyLine>, String> {
    use storm_core::engine::sense::{Class, Emcon};
    use storm_core::engine::weapons::{domain_index, RoeLevel};
    sim.inspect(move |e| {
        let mut out = Vec::new();
        let mut say = |level: &'static str, key: &str, args: &[&str]| out.push(WhyLine { level, text: t(key, args) });
        let Some(u) = e.unit(UnitId(id)) else { return out };
        if !u.alive { say("warn", "why.destroyed", &[]); return out; }
        let km = |m: f64| format!("{:.0}", m / 1000.0);
        let held = e.held_orders(u.id);
        if held > 0 { say("warn", "why.held", &[&held.to_string()]); }
        // Registry 27.7a: a drone without its operator link holds, returns, or waits once home.
        if let Some(l) = e.link_loss().lost.get(&u.id) {
            use storm_core::engine::linkloss::{LinkPhase, HOLD_S};
            match l.phase {
                LinkPhase::Holding => {
                    let left = (HOLD_S - e.tick().0.saturating_sub(l.since.0) as f64 * TICK_S).max(0.0);
                    say("warn", "why.link_hold", &[&format!("{:.0}", (left / 60.0).ceil())]);
                }
                LinkPhase::Returning => say("warn", "why.link_return", &[&format!("{:.0}", HOLD_S / 60.0)]),
                LinkPhase::Home => say("warn", "why.link_home", &[]),
            }
        }
        // Registry 27.7b: a fibre drone at the end of its fibre goes no further.
        if let Some((r, len)) = e.fiber_reach(u.id) && r >= len - (0.01 * len).max(100.0) {
            say("info", "why.fiber_limit", &[&format!("{:.1}", len / 1000.0), &format!("{:.1}", r / 1000.0)]);
        }
        match u.task {
            Task::ReturnToBase => {
                let low = match u.motion { Motion::Air(i) => e.air_model(i).is_some_and(|m| u.fuel <= storm_core::engine::motion::bingo_fuel(m, &u) * 1.05), _ => false };
                // Lot M15 (point 24.36): an electric aircraft comes home on its battery.
                say("info", if low && electric(e, &u) { "why.rtb_battery" } else if low { "why.rtb_fuel" } else { "why.rtb" }, &[]);
            }
            Task::Evade { .. } => say("warn", "why.evade", &[]),
            Task::Grounded { until } if until == storm_core::engine::decks::AWAITING => say("info", "why.awaiting", &[]),
            Task::Grounded { until } => say("info", "why.grounded", &[&format!("{:.0}", (until.0.saturating_sub(e.tick().0) as f64 * TICK_S / 60.0).ceil())]),
            _ => {}
        }
        if let Some(mid) = e.mission_of(u.id) && let Some(m) = e.missions().get(&mid) {
            let stage = m.legs.get(&u.id).map_or(0, |l| l.stage);
            say("info", match stage { 0 => "why.mission_transit", 1 => "why.mission_station", _ => "why.mission_home" }, &[&m.name, &t(m.kind.label(), &[])]);
        }
        // Point 27.8: the depth reflex of a submarine, its reason now, or that it is off.
        if e.manned_sub(u.id) {
            use storm_core::engine::subreflex::Reason as R;
            if e.sub_reflex_on(u.id) {
                if let Some(st) = e.sub_reflex().subs.get(&u.id) {
                    let key = match st.reason { R::Launch => "why.sub_launch", R::Asw => "why.sub_asw", R::Snorkel => "why.sub_snorkel", R::Layer | R::LayerAssumed => "why.sub_layer",
                        R::Hide => "why.sub_hide", R::Comms => "why.sub_comms", R::Patrol => "why.sub_patrol" };
                    say("info", key, &[&format!("{:.0}", -st.depth.min(0.0))]);
                }
            } else if e.sub_reflex().units.get(&u.id) == Some(&2) { say("warn", "why.sub_reflex_unit_off", &[]); }
            else { say("info", "why.sub_reflex_off", &[]); }
        }
        let pic = e.picture(u.side);
        // Attack order (lot P9.3).
        if let Some(c) = e.attack_of(u.id) && let Some(tr) = pic.tracks.get(&c) && let Some(d) = domain_index(if tr.domain != 0 { tr.domain } else { tr.sensed }) {
            let dist = storm_core::engine::motion::distance_bearing(u.lat, u.lon, tr.lat, tr.lon).0;
            let reach = e.weapon_reach(u.id, d);
            if dist <= reach { say("ok", "why.attack_in", &[&c.to_string(), &km(dist)]); } else { say("info", "why.attack_out", &[&c.to_string(), &km(dist), &km(reach)]); }
        }
        // Weapons against the side's contacts.
        let reaches: Vec<f64> = (0..4).map(|d| e.weapon_reach(u.id, d)).collect();
        let armed = e.arsenal(u.id).is_some_and(|a| !a.launchers.is_empty()) || e.vehicle(u.id).is_some_and(|v| !v.guns.is_empty());
        if armed {
            if reaches.iter().all(|&r| r <= 0.0) { say("warn", "why.no_rounds", &[]); }
            else {
                // Lot P9.5: each contact judged by the rules for its domain.
                let mut near: Option<(f64, u32)> = None;
                let (mut free, mut tight, mut tight_id, mut hold) = (0usize, 0usize, 0usize, 0usize);
                // P, 21/12/2026: an aircraft against an air contact is judged by the rules of its
                // automatic fire: within `AIR_SHARE_CLOSING` of its reach, and a contact precise
                // enough (`AIR_SHOT_MAX_ERROR`); the window said « engages 4 contacts » of F-35As
                // that could not fire.
                let flying = storm_core::engine::sense::domain_of(&u) == storm_core::engine::sense::AIR;
                let share = storm_core::engine::weapons::AIR_SHARE_CLOSING;
                let max_err = storm_core::engine::weapons::AIR_SHOT_MAX_ERROR;
                let mut vague = 0usize;
                for tr in pic.confirmed() {
                    let dom = if tr.domain != 0 { tr.domain } else { tr.sensed };
                    let Some(d) = domain_index(dom) else { continue };
                    let dist = storm_core::engine::motion::distance_bearing(u.lat, u.lon, tr.lat, tr.lon).0;
                    let reach = if flying && d == 0 { reaches[d] * share } else { reaches[d] };
                    if reaches[d] > 0.0 && near.is_none_or(|(x, _)| dist < x) { near = Some((dist, tr.contact)); }
                    if dist > reach { continue; }
                    if flying && d == 0 && tr.error > max_err { vague += 1; continue; }
                    match e.roe_against(u.id, tr.domain).unwrap_or_default() {
                        RoeLevel::Free => free += 1,
                        RoeLevel::Tight => { tight += 1; if tr.class == Class::Identified { tight_id += 1; } }
                        RoeLevel::Hold => hold += 1,
                    }
                }
                if vague > 0 { say("warn", "why.air_vague", &[&vague.to_string(), &km(max_err)]); }
                if free + tight + hold == 0 && vague == 0 && flying && reaches[0] > 0.0 && let Some((dist, c)) = near {
                    say("info", "why.air_nearest", &[&c.to_string(), &km(dist), &km(reaches[0] * share), &format!("{:.0}", share * 100.0)]);
                } else if free + tight + hold == 0 && vague == 0 {
                    match near {
                        Some((dist, c)) => say("info", "why.none_in_reach_nearest", &[&c.to_string(), &km(dist)]),
                        None => say("info", "why.none_in_reach", &[]),
                    }
                }
                if free > 0 { say("ok", "why.free_engages", &[&free.to_string()]); }
                // Lot P9.6: the tactical side of the automatic engagement. Every fire-control
                // channel busy guiding earlier rounds: the next shot waits for one.
                if free + tight + hold > 0 && let Some((held, cap)) = e.channels_in_use(u.id) && held >= cap {
                    say("warn", if cap == 0 { "why.no_channel" } else { "why.channels_busy" }, &[&held.to_string(), &cap.to_string()]);
                }
                if tight > 0 { if tight_id == 0 { say("warn", "why.tight_unidentified", &[&tight.to_string()]) } else { say("warn", "why.tight", &[&tight.to_string()]) } }
                if hold > 0 { say("warn", "why.hold", &[&hold.to_string()]); }
            }
        }
        // Lot P9.6: its last shot in the past two minutes, and at what (the target it chose).
        {
            use storm_core::engine::weapons::{Aim, Event as Ev};
            let now = e.tick().0;
            let last = e.engagements().iter().rev().take_while(|x| now.saturating_sub(ev_tick(x)) <= 12_000).find_map(|x| match *x {
                Ev::Launch { t, shooter, weapon, aim, .. } if shooter == u.id => Some((t, e.weapon_model(weapon).map(|m| crate::names::tx(&m.name)).unwrap_or_default(), match aim { Aim::Contact(c) => Some(c), _ => None })),
                _ => None,
            });
            if let Some((tt, w, c)) = last {
                let ago = format!("{:.0}", (now.saturating_sub(tt.0)) as f64 * TICK_S);
                match c { Some(c) => say("ok", "why.last_shot_at", &[&w, &c.to_string(), &ago]), None => say("ok", "why.last_shot", &[&w, &ago]) }
            }
        }
        // Radars off.
        let has_radar = e.fits(u.id).iter().any(|f| e.sensor_model(f.model).is_some_and(|m| m.kind == storm_core::engine::sense::SensorKind::Radar));
        if has_radar && matches!(e.emcon(u.id), Emcon::Silent | Emcon::Navigation) { say("info", "why.radars_off", &[]); }
        if out.is_empty() { out.push(WhyLine { level: "info", text: t("why.nothing", &[]) }); }
        out
    })
}

/// Instant of an engagement event (lot P9.6).
fn ev_tick(x: &storm_core::engine::weapons::Event) -> u64 {
    use storm_core::engine::weapons::Event as Ev;
    match *x {
        Ev::Launch { t, .. } | Ev::Arrival { t, .. } | Ev::Lost { t, .. } | Ev::Lock { t, .. } | Ev::LockLost { t, .. } | Ev::Effect { t, .. } | Ev::Decoy { t, .. }
        | Ev::Seduced { t, .. } | Ev::SystemHit { t, .. } | Ev::Sunk { t, .. } | Ev::Intercept { t, .. } | Ev::Refused { t, .. } | Ev::DirectShot { t, .. } => t.0,
        #[allow(unreachable_patterns)]
        _ => u64::MAX,
    }
}

// ---- Missions and objectives of the player (lot P9.4) -----------------------------------------

/// Last mission number given out, so that two missions created between two ticks do not get the
/// same one (the engine's next free number only moves once an order is applied).
static LAST_MISSION: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// New mission of the player's side over a circular zone (degrees, km). `kind`: air_patrol,
/// sweep, strike, sead, aew, tanker, ew_support, sea_patrol, asw_patrol, ground_attack,
/// ground_defend, recon, escort, ground_delay, mine_lay, mine_hunt, mine_sweep, convoy, screen, support; `alt` (m)
/// for the air missions, `domains` "surface" and/or "land" for a strike. Requirement F-30: `count`
/// and `spacing_m` for mine laying, `speed_kt` (kt) and `loss_pct` for a convoy. Lot V0d,
/// electronic support: `axis` (two [lat, lon] points, degrees) in place of the zone, `speed_kt`
/// (the same parameter) on the racetrack, jammers on in `start_in_min` minutes and end of the
/// mission in `end_in_min` minutes (from now). Requirement F-31: screen (`screen`) from (`lat`,
/// `lon`) to (`line_lat`, `line_lon`), falling back to `fallback_*`, `depth_m` and `ratio`; fire
/// support (`support`) of the mission `lead`. Registry 48.5: `shape_from`, a mission of the side
/// whose polygon zone the new one takes (re-attack), ignored when it has none. Returns the new
/// mission's number.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn sim_mission_new(sim: tauri::State<'_, Sim>, seq: u32, kind: String, lat: f64, lon: f64, radius_km: f64, alt: Option<f64>, domains: Option<Vec<String>>,
                       lead: Option<u32>, fallback_lat: Option<f64>, fallback_lon: Option<f64>, count: Option<u32>, spacing_m: Option<f64>, speed_kt: Option<f64>,
                       loss_pct: Option<u8>, axis: Option<Vec<[f64; 2]>>, start_in_min: Option<f64>, end_in_min: Option<f64>,
                       line_lat: Option<f64>, line_lon: Option<f64>, depth_m: Option<f64>, ratio: Option<f64>, shape_from: Option<u32>) -> Result<u32, String> {
    use storm_core::engine::missions::{MissionKind as K, Zone};
    use storm_core::engine::sense::{LAND, SURFACE};
    use std::sync::atomic::Ordering;
    let zone = Zone { lat: lat * DEG, lon: lon * DEG, radius: (radius_km.clamp(1.0, 500.0)) * 1000.0 };
    let a = alt.unwrap_or(6000.0).clamp(30.0, 20_000.0);
    let k = match kind.as_str() {
        "air_patrol" => K::AirPatrol { zone, alt: a },
        "sweep" => K::Sweep { zone, alt: a },
        "strike" => {
            let d = domains.unwrap_or_default();
            let bits = d.iter().fold(0u8, |b, x| b | match x.as_str() { "surface" => SURFACE, "land" => LAND, _ => 0 });
            K::Strike { zone, domains: if bits == 0 { SURFACE | LAND } else { bits }, alt: alt.unwrap_or(3000.0).clamp(30.0, 20_000.0) }
        }
        "sead" => K::Sead { zone, alt: a },
        // Point 26.12: airborne early warning and air-to-air refuelling racetracks.
        "aew" => K::Aew { zone, alt: alt.unwrap_or(9000.0).clamp(30.0, 20_000.0) },
        "tanker" => K::Tanker { zone, alt: alt.unwrap_or(8000.0).clamp(30.0, 20_000.0) },
        // Lot V0d: electronic support over the zone or along a drawn axis.
        "ew_support" => {
            let axis = match axis.as_deref() {
                Some([a, .., b]) => {
                    let (a, b) = ((a[0] * DEG, a[1] * DEG), (b[0] * DEG, b[1] * DEG));
                    if storm_core::engine::motion::distance(a.0, a.1, b.0, b.1) < storm_core::engine::missions::EW_AXIS_MIN { return Err("axis too short".into()); }
                    Some([a, b])
                }
                Some(_) => return Err("an axis takes two points".into()),
                None => None,
            };
            let zone = match axis { Some([a, b]) => storm_core::engine::missions::axis_zone(a, b), None => zone };
            let now = sim.inspect(|e| e.tick())?;
            let at = |m: Option<f64>| m.filter(|x| x.is_finite()).map(|x| storm_core::time::Tick(now.0 + (x.clamp(0.0, 7.0 * 24.0 * 60.0) * 60.0 / TICK_S) as u64));
            let (start, stop) = (at(start_in_min), at(end_in_min));
            if let (Some(a), Some(b)) = (start, stop) && b <= a { return Err("the end comes before the jammers go on".into()); }
            let speed = speed_kt.filter(|v| v.is_finite() && *v > 0.0).map_or(0.0, |v| (v * 1852.0 / 3600.0).clamp(30.0, 400.0));
            K::EwSupport { zone, alt: alt.unwrap_or(8000.0).clamp(30.0, 20_000.0), speed, axis, start, stop }
        }
        "sea_patrol" => K::SeaPatrol { zone, asw: false },
        "asw_patrol" => K::SeaPatrol { zone, asw: true },
        "ground_attack" => K::GroundAttack { zone },
        "ground_defend" => K::GroundDefend { zone },
        "recon" => K::Recon { zone },
        // Lot P9.4: escort of another mission's aircraft; delaying action with its fallback point.
        "escort" => K::Escort { lead: lead.ok_or("escort without a mission to escort")? },
        "ground_delay" => K::GroundDelay { zone, fallback: (fallback_lat.ok_or("no fallback point")? * DEG, fallback_lon.ok_or("no fallback point")? * DEG) },
        // Requirement F-30: mine laying (mines, spacing), mine clearance (hunting or sweeping),
        // convoy from the zone's centre to the point clicked after it (`fallback_*`).
        "mine_lay" => K::MineLay { zone, count: count.unwrap_or(20).clamp(1, 10_000),
            spacing: spacing_m.unwrap_or(storm_core::engine::navalops::MINE_SPACING).clamp(storm_core::engine::navmissions::SPACING_MIN, storm_core::engine::navmissions::SPACING_MAX) },
        "mine_hunt" => K::MineClear { zone, sweep: false },
        "mine_sweep" => K::MineClear { zone, sweep: true },
        "convoy" => K::Convoy { from: (zone.lat, zone.lon), to: (fallback_lat.ok_or("no destination")? * DEG, fallback_lon.ok_or("no destination")? * DEG),
            speed: speed_kt.unwrap_or(10.0).clamp(1.0, 40.0) * 1852.0 / 3600.0, loss_pct: loss_pct.unwrap_or(50).min(100) },
        // Requirement F-31: screen from the point pressed (`lat`, `lon`) to the point released
        // (`line_*`), fallback point clicked after; fire support of the mission `lead`.
        "screen" => {
            use storm_core::engine::landmis as lm;
            K::Screen { a: (zone.lat, zone.lon), b: (line_lat.ok_or("no end to the line")? * DEG, line_lon.ok_or("no end to the line")? * DEG),
                fallback: (fallback_lat.ok_or("no fallback point")? * DEG, fallback_lon.ok_or("no fallback point")? * DEG),
                depth: depth_m.unwrap_or(lm::DEPTH_DEFAULT).clamp(0.0, lm::DEPTH_MAX), ratio: ratio.unwrap_or(lm::RATIO_DEFAULT).clamp(lm::RATIO_MIN, lm::RATIO_MAX) }
        }
        "support" => K::Support { mission: lead.ok_or("fire support without a mission to support")? },
        x => return Err(format!("unknown mission kind {x}")),
    };
    let free = sim.inspect(|e| e.next_mission_id(PLAYER_SIDE))?;
    let id = free.max(LAST_MISSION.load(Ordering::Relaxed) + 1);
    LAST_MISSION.store(id, Ordering::Relaxed);
    sim.send(Ctl::Order(seq, Command::DefineMission { id, side: PLAYER_SIDE, kind: k }))?;
    // Registry 48.5: a re-attack keeps the polygon zone of the mission it repeats.
    if let Some(from) = shape_from && sim.inspect(move |e| e.shapes().missions.contains_key(&from))? {
        sim.send(Ctl::Order(seq, Command::CopyMissionShape { id, side: PLAYER_SIDE, from }))?;
    }
    Ok(id)
}

/// New resupply mission of the player's side (lot P10.98): from base `from` to base `to`
/// (indexes of `PlansView::bases`), up to four (weapon, rounds) per rotation, in rotations if
/// `repeat`. Returns the mission number (the selection is then assigned to it).
#[tauri::command(async)]
pub fn sim_resupply_new(sim: tauri::State<'_, Sim>, seq: u32, from: u16, to: u16, items: Vec<(u32, u32)>, repeat: bool) -> Result<u32, String> {
    use std::sync::atomic::Ordering;
    if from == to { return Err("the two bases are the same".into()); }
    let mut list = [(0u32, 0u32); 4];
    for (i, it) in items.into_iter().filter(|x| x.1 > 0).take(4).enumerate() { list[i] = it; }
    if list.iter().all(|x| x.1 == 0) { return Err("empty manifest".into()); }
    let free = sim.inspect(|e| e.next_mission_id(PLAYER_SIDE))?;
    let id = free.max(LAST_MISSION.load(Ordering::Relaxed) + 1);
    LAST_MISSION.store(id, Ordering::Relaxed);
    sim.send(Ctl::Order(seq, Command::DefineResupply { id, side: PLAYER_SIDE, from, to, items: list, repeat }))?;
    Ok(id)
}

/// New objective of the player's side (lot P9.4): `kind` hold, take, deny, destroy, neutralize
/// (zone in degrees and km), protect (`unit`), endure (`minutes` from now); `domains` air,
/// surface, subsurface, land for « deny », and `allowed` its tolerance (registry 50.1).
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn sim_objective_new(sim: tauri::State<'_, Sim>, seq: u32, kind: String, lat: Option<f64>, lon: Option<f64>, radius_km: Option<f64>, domains: Option<Vec<String>>,
                         unit: Option<u32>, minutes: Option<f64>, value: f64, phase: u32, allowed: Option<u32>) -> Result<u32, String> {
    use storm_core::engine::missions::{PlayerObjective as P, Zone};
    use storm_core::engine::sense::{AIR, LAND, SUBSURFACE, SURFACE};
    use std::sync::atomic::Ordering;
    let zone = || -> Result<Zone, String> { Ok(Zone { lat: lat.ok_or("no zone")? * DEG, lon: lon.ok_or("no zone")? * DEG, radius: radius_km.ok_or("no zone")?.clamp(0.5, 500.0) * 1000.0 }) };
    let now = sim.inspect(|e| e.tick())?;
    let k = match kind.as_str() {
        "hold" => P::Hold { zone: zone()? },
        "take" => P::Take { zone: zone()? },
        "deny" => {
            let bits = domains.unwrap_or_default().iter().fold(0u8, |b, x| b | match x.as_str() { "air" => AIR, "surface" => SURFACE, "subsurface" => SUBSURFACE, "land" => LAND, _ => 0 });
            let domains = if bits == 0 { AIR | SURFACE | SUBSURFACE | LAND } else { bits };
            // Registry 50.1: a tolerance above zero makes it the tolerant "interdire".
            match allowed.filter(|n| *n > 0) { Some(n) => P::DenyAtMost { zone: zone()?, domains, allowed: n.min(1000) }, None => P::Deny { zone: zone()?, domains } }
        }
        "destroy" => P::Destroy { zone: zone()? },
        // Registry 48.13: "neutraliser" any enemy unit in the zone.
        "neutralize" => P::Neutralize { zone: zone()? },
        "protect" => P::Protect { unit: UnitId(unit.ok_or("no unit to protect")?) },
        "endure" => P::Endure { until: storm_core::time::Tick(now.0 + (minutes.unwrap_or(60.0).clamp(1.0, 7.0 * 24.0 * 60.0) * 60.0 / TICK_S) as u64) },
        x => return Err(format!("unknown objective kind {x}")),
    };
    let free = sim.inspect(|e| e.next_objective_id(PLAYER_SIDE))?;
    let id = free.max(LAST_OBJECTIVE.load(Ordering::Relaxed) + 1);
    LAST_OBJECTIVE.store(id, Ordering::Relaxed);
    sim.send(Ctl::Order(seq, Command::DefineObjective { id, side: PLAYER_SIDE, kind: k, value, phase }))?;
    Ok(id)
}
static LAST_OBJECTIVE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Registry 48.2: edit an objective of the player's side, which keeps its kind: `value`,
/// `phase`, and as its kind allows a new zone (degrees and km, all three or none), the unit to
/// protect, the tolerance of « interdire » or the minutes left for « durer ». Sent as
/// `Command::EditObjective`, journaled; the engine refuses another side's objective and values
/// out of range.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn sim_objective_edit(sim: tauri::State<'_, Sim>, seq: u32, id: u32, value: f64, phase: u32, lat: Option<f64>, lon: Option<f64>, radius_km: Option<f64>,
                          unit: Option<u32>, allowed: Option<u32>, minutes: Option<f64>) -> Result<(), String> {
    use storm_core::engine::missions::{ObjectiveEdit, Zone, PLAYER_OBJECTIVE};
    // Decision of the integrator (26/12/2026): only the player's own objectives are editable,
    // so that the score of the scenario's objectives cannot be changed during play.
    if id & PLAYER_OBJECTIVE == 0 { return Err("only your own objectives can be edited".into()); }
    if !value.is_finite() || !(0.0..=1000.0).contains(&value) { return Err("value out of range (0 to 1000)".into()); }
    let zone = match (lat, lon, radius_km) {
        (Some(a), Some(b), Some(r)) => {
            if !(a.is_finite() && b.is_finite() && r.is_finite()) || a.abs() > 90.0 || b.abs() > 180.0 || !(0.5..=500.0).contains(&r) { return Err("zone out of range (radius 0.5 to 500 km)".into()); }
            Some(Zone { lat: a * DEG, lon: b * DEG, radius: r * 1000.0 })
        }
        (None, None, None) => None,
        _ => return Err("incomplete zone".into()),
    };
    let until = match minutes {
        Some(m) if m.is_finite() && (1.0..=7.0 * 24.0 * 60.0).contains(&m) => Some(storm_core::time::Tick(sim.inspect(|e| e.tick())?.0 + (m * 60.0 / TICK_S) as u64)),
        Some(_) => return Err("duration out of range".into()),
        None => None,
    };
    let edit = ObjectiveEdit { value, phase, zone, allowed: allowed.map(|n| n.min(1000)), unit: unit.map(UnitId), until };
    sim.send(Ctl::Order(seq, Command::EditObjective { id, side: PLAYER_SIDE, edit }))
}

/// Remove an objective the player defined (lot P9.4).
#[tauri::command(async)]
pub fn sim_objective_remove(sim: tauri::State<'_, Sim>, seq: u32, id: u32) -> Result<(), String> {
    sim.send(Ctl::Order(seq, Command::RemoveObjective { id }))
}

/// Lot V0d (F-41): attach one of the player's missions to an objective of his side (`objective`
/// None takes the attachment off); `stop`: the mission ends once the objective is decided.
#[tauri::command(async)]
pub fn sim_mission_objective(sim: tauri::State<'_, Sim>, seq: u32, id: u32, objective: Option<u32>, stop: bool) -> Result<(), String> {
    sim.send(Ctl::Order(seq, Command::SetMissionObjective { id, objective, stop }))
}

/// Next group number to give out (as `LAST_MISSION`): two groups formed between two ticks do not
/// get the same one.
static LAST_GROUP: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Lot V0d (F-24): groups of the player's side. `action`: "form" (`units`, leader first, `name`,
/// `style`; returns the group number), "add" and "remove" (`units` of `group`), "leader"
/// (`units[0]`), "style", "dissolve".
#[tauri::command(async)]
pub fn sim_group(sim: tauri::State<'_, Sim>, seq: u32, action: String, group: Option<u32>, units: Vec<u32>, name: Option<String>, style: Option<u8>) -> Result<Option<u32>, String> {
    use std::sync::atomic::Ordering;
    use storm_core::engine::groups::{group_name_bytes, medium};
    let style = style.unwrap_or(0);
    if action == "form" {
        let leader = *units.first().ok_or("no unit")?;
        let name = name.map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).ok_or("no name")?;
        let ids: Vec<UnitId> = units.iter().map(|u| UnitId(*u)).collect();
        let (free, ok) = sim.inspect(move |e| {
            let kind = |id: &UnitId| e.unit(*id).filter(|u| u.alive).map(|u| (u.side, medium(u.motion)));
            let first = ids.first().and_then(kind);
            (e.formations().len() as u32, first.is_some_and(|k| k.0 == PLAYER_SIDE && k.1.is_some() && ids.iter().all(|i| kind(i) == Some(k))))
        })?;
        if !ok { return Err(t("grp.mixed_side", &[])); }
        // The next number not yet applied, unless it is stale (another simulation loaded since).
        let next = LAST_GROUP.load(Ordering::Relaxed);
        let id = if next > free && next - free <= 8 { next } else { free };
        LAST_GROUP.store(id + 1, Ordering::Relaxed);
        sim.send(Ctl::Order(seq, Command::FormGroup { id, side: PLAYER_SIDE, leader: UnitId(leader), name: group_name_bytes(&name), style }))?;
        for u in &units[1..] { sim.send(Ctl::Order(seq, Command::GroupAdd { group: id, unit: UnitId(*u) }))?; }
        return Ok(Some(id));
    }
    let group = group.ok_or("no group")?;
    match action.as_str() {
        "add" => for u in &units { sim.send(Ctl::Order(seq, Command::GroupAdd { group, unit: UnitId(*u) }))?; },
        "remove" => for u in &units { sim.send(Ctl::Order(seq, Command::GroupRemove { group, unit: UnitId(*u) }))?; },
        "leader" => sim.send(Ctl::Order(seq, Command::SetGroupLeader { group, unit: UnitId(*units.first().ok_or("no unit")?) }))?,
        "style" => sim.send(Ctl::Order(seq, Command::SetGroupStyle { group, style }))?,
        "dissolve" => sim.send(Ctl::Order(seq, Command::DissolveGroup { group }))?,
        a => return Err(format!("unknown group action {a}")),
    }
    Ok(None)
}

/// Lot V0d (F-24): the formations and groups as they are now (groups change during the
/// simulation); the shared information is refreshed too.
#[tauri::command(async)]
pub fn sim_formations(sim: tauri::State<'_, Sim>) -> Result<Vec<FormationMeta>, String> {
    let base = sim.base.clone().ok_or("engine not running")?;
    let list = sim.inspect(move |e| formation_metas(&base, e))?;
    if let Ok(mut i) = sim.info.lock() { i.formations = list.clone(); }
    Ok(list.into_iter().map(|mut f| { f.name = crate::names::tx(&f.name); f }).collect())
}

#[tauri::command(async)]
pub fn sim_mission_cancel(sim: tauri::State<'_, Sim>, seq: u32, id: u32) -> Result<(), String> {
    sim.send(Ctl::Order(seq, Command::CancelMission { id }))
}

/// Links of a mission of the player (point 7.4): chain (`after` mission, condition `on` "done",
/// "failed" or "ended", `delay_min` after the trigger, `take_units`), linked cancellation
/// (`cancel_with`) and coordination group (`coord`, a name; empty or absent: none). All absent
/// clears the links. Sent as `Command::SetMissionLinks`, journaled; checked here first so that
/// the player reads why a link is refused.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn sim_mission_links(sim: tauri::State<'_, Sim>, seq: u32, id: u32, after: Option<u32>, on: Option<String>, delay_min: Option<f64>, take_units: Option<bool>,
                         cancel_with: Option<u32>, coord: Option<String>) -> Result<(), String> {
    use storm_core::engine::missions::{ChainLink, MissionLinks, MissionState as S};
    let on = match on.as_deref() { None | Some("") => Default::default(), Some(o) => storm_scenario::file::link_on(o).ok_or_else(|| format!("unknown condition {o}"))? };
    let delay = storm_core::time::Tick((delay_min.unwrap_or(0.0).clamp(0.0, 7.0 * 24.0 * 60.0) * 60.0 / TICK_S).round() as u64);
    let coord = coord.map(|c| c.trim().to_string()).filter(|c| !c.is_empty());
    // Checks of `Engine::set_mission_links`, with the reason in the player's language.
    let check = sim.inspect(move |e| -> Result<(), String> {
        let ms = e.missions();
        let m = ms.get(&id).filter(|m| m.side == PLAYER_SIDE).ok_or_else(|| t("link.err_none", &[]))?;
        let nm = crate::names::tx(&m.name);
        if !matches!(m.state, S::Active | S::Waiting) { return Err(t("link.err_ended", &[&nm])); }
        for r in after.into_iter().chain(cancel_with) {
            if r == id { return Err(t("link.err_self", &[&nm])); }
            if !ms.get(&r).is_some_and(|o| o.side == PLAYER_SIDE) { return Err(t("link.err_none", &[])); }
        }
        let loops = |first: Option<u32>, next: &dyn Fn(&storm_core::engine::missions::MissionRec) -> Option<u32>| {
            let mut cur = first;
            for _ in 0..=ms.len() { match cur { Some(c) if c == id => return true, Some(c) => cur = ms.get(&c).and_then(next), None => return false } }
            true
        };
        if loops(after, &|x| x.links.after.map(|a| a.mission)) { return Err(t("link.err_loop", &[&nm])); }
        if loops(cancel_with, &|x| x.links.cancel_with) { return Err(t("link.err_loop_cancel", &[&nm])); }
        let same = m.links.after.map(|a| (a.mission, a.on, a.delay, a.take_units)) == after.map(|a| (a, on, delay, take_units.unwrap_or(false)));
        if m.state == S::Active && after.is_some() && !same && (m.had > 0 || !m.legs.is_empty()) { return Err(t("link.err_active", &[&nm])); }
        Ok(())
    })?;
    check?;
    // A coordination group named by the player: its name goes through a journaled order (a replay
    // rebuilds it), sent before the links; the number is the one the engine will give it.
    let coord = match coord {
        Some(name) => {
            let bytes = storm_core::engine::missions::coord_name_bytes(&name);
            let name = storm_core::engine::missions::coord_name_str(&bytes);
            let base = u32::from(PLAYER_SIDE) << 24;
            let (found, next) = sim.inspect(move |e| {
                let gs = e.coord_groups();
                let found = gs.range(base..base + (1 << 24)).find(|(_, c)| c.name == name).map(|(&g, _)| g);
                (found, gs.range(base..base + (1 << 24)).next_back().map_or(base + 1, |(g, _)| g + 1))
            })?;
            if found.is_none() { sim.send(Ctl::Order(seq, Command::DefineCoordGroup { side: PLAYER_SIDE, name: bytes }))?; }
            Some(found.unwrap_or(next))
        }
        None => None,
    };
    let links = MissionLinks { after: after.map(|mission| ChainLink { mission, on, delay, take_units: take_units.unwrap_or(false) }), cancel_with, coord };
    sim.send(Ctl::Order(seq, Command::SetMissionLinks { id, links }))
}

// ---- Strike planning (series 1: points 7.14, 7.15, 7.16, 7.17) ------------------------------------

/// Ticks of a chosen time on target sent by the interface, checked against the clock.
fn tot_tick(e: &Engine, tot: Option<u64>) -> Result<Option<storm_core::time::Tick>, String> {
    match tot {
        Some(x) if x < e.tick().0 => Err(t("plan.err_past", &[])),
        Some(x) => Ok(Some(storm_core::time::Tick(x))),
        None => Ok(None),
    }
}

/// Whether a mission kind takes a chosen time on target and launchers (strike and SEAD).
fn is_strike(k: &storm_core::engine::missions::MissionKind) -> bool {
    matches!(k, storm_core::engine::missions::MissionKind::Strike { .. } | storm_core::engine::missions::MissionKind::Sead { .. })
}

/// Target domains (bits) of a strike or SEAD mission, for its launchers (point 7.15).
fn strike_domains(k: &storm_core::engine::missions::MissionKind) -> u8 {
    use storm_core::engine::sense::{LAND, SURFACE};
    match k { storm_core::engine::missions::MissionKind::Strike { domains, .. } => *domains, _ => SURFACE | LAND }
}

/// Planning of a mission of the player (series 1): aircraft per flight (`flight_size`, 0: no
/// flights), aircraft ready before any takes off (`min_launch`, 0: no threshold), chosen time on
/// target (`tot`, a tick; strike and SEAD only). All empty takes the planning off. Sent as
/// `Command::SetStrikePlan`, journaled; checked here first so that the player reads why it is refused.
#[tauri::command(async)]
pub fn sim_strike_plan(sim: tauri::State<'_, Sim>, seq: u32, id: u32, flight_size: Option<u32>, min_launch: Option<u32>, tot: Option<u64>) -> Result<(), String> {
    use storm_core::engine::missions::MissionState as S;
    let plan = sim.inspect(move |e| -> Result<storm_core::engine::strikes::StrikePlanning, String> {
        let m = e.missions().get(&id).filter(|m| m.side == PLAYER_SIDE).ok_or_else(|| t("link.err_none", &[]))?;
        let nm = crate::names::tx(&m.name);
        if !matches!(m.state, S::Active | S::Waiting) { return Err(t("link.err_ended", &[&nm])); }
        if tot.is_some() && !is_strike(&m.kind) { return Err(t("plan.err_tot_kind", &[&nm])); }
        Ok(storm_core::engine::strikes::StrikePlanning { flight_size: flight_size.unwrap_or(0).min(48) as u8, min_launch: min_launch.unwrap_or(0).min(96) as u8, tot: tot_tick(e, tot)? })
    })??;
    sim.send(Ctl::Order(seq, Command::SetStrikePlan { id, plan }))
}

/// Lot P26: stand-off release of one of the player's strike missions: `on` with the release
/// distance (km, positive) and the declared munition flight time (minutes, optional, schedule
/// only); `policy` "strict" (the only one). Off takes the line away. Sent as
/// `Command::SetReleaseLine`, journaled; checked here first so that the player reads why it is refused.
#[tauri::command(async)]
pub fn sim_standoff(sim: tauri::State<'_, Sim>, seq: u32, id: u32, on: bool, distance_km: Option<f64>, transit_min: Option<f64>, policy: Option<String>) -> Result<(), String> {
    use storm_core::engine::missions::{MissionKind as K, MissionState as S};
    if policy.as_deref().is_some_and(|p| p != "strict") { return Err(t("so.err_policy", &[])); }
    let line = if on {
        let km = distance_km.filter(|x| x.is_finite() && *x > 0.0 && *x <= 2_000.0).ok_or_else(|| t("so.err_distance", &[]))?;
        let min = transit_min.unwrap_or(0.0);
        if !min.is_finite() || !(0.0..=600.0).contains(&min) { return Err(t("so.err_transit", &[])); }
        Some(storm_core::engine::strikes::ReleaseLine { radius_m: km * 1000.0, transit: storm_core::time::Tick((min * 60.0 / TICK_S).round() as u64) })
    } else { None };
    sim.inspect(move |e| -> Result<(), String> {
        let m = e.missions().get(&id).filter(|m| m.side == PLAYER_SIDE).ok_or_else(|| t("link.err_none", &[]))?;
        let nm = crate::names::tx(&m.name);
        if !matches!(m.state, S::Active | S::Waiting) { return Err(t("link.err_ended", &[&nm])); }
        if !matches!(m.kind, K::Strike { .. }) { return Err(t("so.err_kind", &[&nm])); }
        Ok(())
    })??;
    sim.send(Ctl::Order(seq, Command::SetReleaseLine { id, line }))
}

/// Registry 48.4: move the zone (centre `lat`, `lon` in degrees, both or neither; `radius_km`)
/// and/or change the altitude (`alt`, m) of one of the player's missions under way; a field left
/// out keeps its value. Bounds as at creation (radius 1 to 500 km, altitude 30 to 20 000 m,
/// clamped as there). Sent as `Command::SetMissionArea`, journaled; checked here first so that
/// the player reads why it is refused.
#[tauri::command(async)]
pub fn sim_mission_area(sim: tauri::State<'_, Sim>, seq: u32, id: u32, lat: Option<f64>, lon: Option<f64>, radius_km: Option<f64>, alt: Option<f64>) -> Result<(), String> {
    use storm_core::engine::missions::{MissionKind as K, MissionState as S, AREA_ALT, AREA_RADIUS};
    let finite = |x: Option<f64>| x.is_none_or(f64::is_finite);
    if !(finite(lat) && finite(lon) && finite(radius_km) && finite(alt)) || lat.is_some() != lon.is_some() { return Err(t("area.err_value", &[])); }
    let radius = radius_km.map(|r| (r * 1000.0).clamp(AREA_RADIUS.0, AREA_RADIUS.1));
    let alt = alt.map(|a| a.clamp(AREA_ALT.0, AREA_ALT.1));
    let zone = lat.is_some() || radius.is_some();
    sim.inspect(move |e| -> Result<(), String> {
        let m = e.missions().get(&id).filter(|m| m.side == PLAYER_SIDE).ok_or_else(|| t("link.err_none", &[]))?;
        let nm = crate::names::tx(&m.name);
        if !matches!(m.state, S::Active | S::Waiting) { return Err(t("area.err_ended", &[&nm])); }
        if zone && !m.kind.zone_movable() { return Err(t("area.err_zone", &[&nm])); }
        let has_alt = matches!(m.kind, K::AirPatrol { .. } | K::Sweep { .. } | K::Strike { .. } | K::Sead { .. } | K::Aew { .. } | K::Tanker { .. } | K::EwSupport { .. });
        if alt.is_some() && !has_alt { return Err(t("area.err_alt", &[&nm])); }
        Ok(())
    })??;
    sim.send(Ctl::Order(seq, Command::SetMissionArea { id, side: PLAYER_SIDE, lat: lat.map(|x| x * DEG), lon: lon.map(|x| x * DEG), radius, alt }))
}

/// Lot P26: stand-off release of a strike mission as the window and the map show it: on or off,
/// the release distance (km) and the declared munition flight time (minutes).
#[derive(serde::Serialize)]
pub struct StandoffView { on: bool, distance_km: Option<f64>, transit_min: Option<f64> }

fn standoff_view(e: &Engine, m: &storm_core::engine::missions::MissionRec) -> Option<StandoffView> {
    if !matches!(m.kind, storm_core::engine::missions::MissionKind::Strike { .. }) { return None; }
    let l = e.release_line(m.id);
    Some(StandoffView { on: l.is_some(), distance_km: l.map(|l| l.radius_m / 1000.0), transit_min: l.map(|l| l.transit.0 as f64 * TICK_S / 60.0) })
}

/// Chosen time on target of one of the player's coordination groups, by name (`tot` a tick, None
/// to take it off). Sent as `Command::SetGroupTot`, journaled, checked here first.
#[tauri::command(async)]
pub fn sim_group_tot(sim: tauri::State<'_, Sim>, seq: u32, group: String, tot: Option<u64>) -> Result<(), String> {
    let name = group.trim().to_string();
    let (g, tot) = sim.inspect(move |e| -> Result<(u32, Option<storm_core::time::Tick>), String> {
        let g = e.coord_groups().iter().find(|(_, c)| c.side == PLAYER_SIDE && c.name == name).map(|(&g, _)| g).ok_or_else(|| t("plan.err_group", &[&name]))?;
        Ok((g, tot_tick(e, tot)?))
    })??;
    sim.send(Ctl::Order(seq, Command::SetGroupTot { group: g, tot }))
}

/// Planning of a mission as the Missions window shows it (series 1).
#[derive(serde::Serialize)]
pub struct StrikeView {
    flight_size: u8,
    min_launch: u8,
    /// Chosen time on target of the mission itself and of its group (ticks).
    tot: Option<u64>,
    group_tot: Option<u64>,
    /// Time on target in force (chosen, or computed by the departures) and whether it was chosen.
    tot_force: Option<u64>,
    tot_chosen: bool,
    /// Expected lateness on the chosen time on target (ticks), when beyond the tolerance.
    late: Option<u64>,
    /// Aircraft still missing for the launch threshold.
    missing: u8,
    /// Registry 48.10: earliest time on target its aircraft can hold (strike and SEAD, ticks).
    earliest: Option<u64>,
}

/// A planned launch of a launcher of a strike (point 7.15): times in ticks.
#[derive(serde::Serialize)]
pub struct LaunchView { unit: u32, name: String, contact: u32, weapon: String, rounds: u32, fire_at: Option<u64>, arrive: Option<u64>, fired: bool, refused: bool }

fn launch_views(e: &Engine, names: &BTreeMap<u32, String>, s: &storm_core::engine::strikes::MissionSchedule) -> Vec<LaunchView> {
    s.launches.iter().map(|l| LaunchView { unit: l.unit.0, name: names.get(&l.unit.0).cloned().unwrap_or_else(|| format!("#{}", l.unit.0)), contact: l.contact,
        weapon: e.weapon_model(l.weapon).map(|m| crate::names::tx(&m.name)).unwrap_or_default(), rounds: l.rounds,
        fire_at: l.fire_at.map(|x| x.0), arrive: l.arrive.map(|x| x.0), fired: l.fired, refused: l.refused }).collect()
}

fn strike_view(e: &Engine, m: &storm_core::engine::missions::MissionRec, sched: Option<&storm_core::engine::strikes::MissionSchedule>) -> StrikeView {
    let p = e.strike_plan(m.id);
    let force = e.mission_tot(m.id);
    StrikeView { flight_size: p.flight_size, min_launch: p.min_launch, tot: p.tot.map(|x| x.0), group_tot: m.links.coord.and_then(|g| e.group_tot(g)).map(|x| x.0),
        tot_force: force.map(|x| x.0 .0), tot_chosen: force.is_some_and(|x| x.1), late: e.tot_late(m.id).map(|x| x.0), missing: sched.map_or(0, |s| s.missing),
        earliest: if is_strike(&m.kind) { e.earliest_tot(m.id).map(|x| x.0) } else { None } }
}

/// Journal lines of the strike planning (series 1), for the missions of `viewer` (all in Ares):
/// waits for aircraft, launch, flights off, lateness, launches of the launchers.
fn strike_lines(e: &Engine, names: &BTreeMap<u32, String>, viewer: Option<u8>) -> Vec<storm_scenario::log::Line> {
    use storm_core::engine::strikes::StrikeEventKind as K;
    let ms = e.missions();
    let name = |id: u32| ms.get(&id).map(|m| crate::names::tx(&m.name)).unwrap_or_else(|| format!("#{id}"));
    let start = e.start();
    let clock = |tk: u64| {
        let s = (start + tk as f64 * TICK_S).floor() as i64;
        let d = s.rem_euclid(86_400);
        if start > 0.0 { format!("{:02}:{:02}:{:02}Z", d / 3600, d / 60 % 60, d % 60) } else { format!("{:02}:{:02}:{:02}", d / 3600, d / 60 % 60, d % 60) }
    };
    let span = |tk: u64| { let s = (tk as f64 * TICK_S).round() as u64; if s >= 60 { format!("{} min {:02} s", s / 60, s % 60) } else { format!("{s} s") } };
    e.strike_events().iter().filter(|ev| ms.get(&ev.mission).is_some_and(|m| viewer.is_none_or(|v| m.side == v))).map(|ev| {
        let nm = name(ev.mission);
        let text = match ev.kind {
            K::WaitingAircraft { have, need } => t("log.strike_waiting", &[&nm, &need.saturating_sub(have).to_string(), &have.to_string(), &need.to_string()]),
            K::Launched { have } => t("log.strike_launched", &[&nm, &have.to_string()]),
            K::FlightOff { flight, units } => t("log.strike_flight", &[&nm, &(flight + 1).to_string(), &units.to_string()]),
            K::Late { by } => t("log.strike_late", &[&nm, &span(by.0)]),
            K::Fired { unit, contact, rounds, arrive } => t("log.strike_fired", &[&nm, &names.get(&unit.0).cloned().unwrap_or_else(|| format!("#{}", unit.0)), &rounds.to_string(), &contact.to_string(), &clock(arrive.0)]),
        };
        let unit = if let K::Fired { unit, .. } = ev.kind { Some(unit.0) } else { None };
        storm_scenario::log::Line { burst: None, unit, tick: ev.tick.0, text, own: true, kind: if matches!(ev.kind, K::Fired { .. }) { "tir" } else { "mission" } }
    }).collect()
}

/// One mission of the chronological view (point 7.17): times in ticks.
#[derive(serde::Serialize)]
pub struct SchedMission {
    id: u32,
    side: u8,
    name: String,
    kind: String,
    state: String,
    strike: bool,
    coord: Option<String>,
    /// Chain: the mission it waits for, the condition, the delay (ticks) and whether it takes A's units.
    after: Option<u32>,
    after_on: Option<String>,
    after_delay: u64,
    take_units: bool,
    started: Option<u64>,
    ended: Option<u64>,
    tot: Option<u64>,
    tot_chosen: bool,
    late: Option<u64>,
    missing: u8,
    flights: Vec<SchedFlight>,
    launches: Vec<LaunchView>,
    /// Units assigned that are neither aircraft nor launchers (shown as a count).
    others: usize,
    /// Point 7.17: a tanker mission's tankers (time on their racetrack, fuel to give), the
    /// rendezvous of their receivers, and its racetrack (length km between its station points, altitude m).
    tankers: Vec<SchedTanker>,
    rendezvous: Vec<SchedRdv>,
    /// Lot M31d (point 26.24): refuellings planned in this mission's flight plan, and (tanker
    /// mission) those planned with it by the side's other missions.
    planned_rdv: Vec<SchedPlanned>,
    planned_in: Vec<SchedPlanned>,
    track_km: Option<f64>,
    track_alt: Option<f64>,
}

#[derive(serde::Serialize)]
pub struct SchedTanker { unit: u32, name: String, on_station: bool, from: Option<u64>, until: Option<u64>, offload_kg: f64 }

#[derive(serde::Serialize)]
pub struct SchedRdv { receiver: u32, name: String, tanker: u32, tanker_name: String, mission: Option<String>, contact: bool, since: u64, meet: u64 }

/// A refuelling planned in a flight plan: the receiving mission, the tanker mission, expected time.
#[derive(serde::Serialize)]
pub struct SchedPlanned { mission: u32, name: String, tanker: u32, tanker_name: String, at: Option<u64> }

#[derive(serde::Serialize)]
pub struct SchedFlight { flight: u16, units: Vec<u32>, names: Vec<String>, depart: Option<u64>, departed: bool, arrive: Option<u64>, back: Option<u64>, waiting: bool }

/// The same aircraft planned in two missions whose slots overlap (point 7.17).
#[derive(serde::Serialize)]
pub struct SchedConflict { unit: u32, name: String, a: u32, b: u32, from: u64, to: u64 }

#[derive(serde::Serialize)]
pub struct ScheduleView { tick: u64, start: f64, missions: Vec<SchedMission>, conflicts: Vec<SchedConflict> }

/// Chronological view of the missions (point 7.17, read only): flights (departure, transit, time
/// on target, return), launches of the launchers, waits, chains and coordination groups, and the
/// aircraft planned twice. The player's side; every side in Ares mode (`god`).
#[tauri::command(async)]
pub fn sim_schedule(sim: tauri::State<'_, Sim>, god: bool) -> Result<ScheduleView, String> {
    let names = sim.names();
    sim.inspect(move |e| schedule_view(e, &names, god))
}

fn schedule_view(e: &Engine, names: &BTreeMap<u32, String>, god: bool) -> ScheduleView {
    use storm_core::engine::missions::MissionState as S;
    {
        let nm = |u: u32| names.get(&u).cloned().unwrap_or_else(|| format!("#{u}"));
        let missions: Vec<SchedMission> = e.missions().values().filter(|m| (god || m.side == PLAYER_SIDE) && matches!(m.state, S::Active | S::Waiting)).map(|m| {
            let s = e.strike_schedule(m.id);
            let tk = e.tanker_schedule(m.id);
            let flights: Vec<SchedFlight> = s.as_ref().map(|s| s.flights.iter().map(|f| SchedFlight { flight: f.flight, units: f.units.iter().map(|u| u.0).collect(),
                names: f.units.iter().map(|u| nm(u.0)).collect(), depart: f.depart.map(|x| x.0), departed: f.departed, arrive: f.arrive.map(|x| x.0), back: f.back.map(|x| x.0), waiting: f.waiting }).collect()).unwrap_or_default();
            let launches = s.as_ref().map(|s| launch_views(e, names, s)).unwrap_or_default();
            let air: usize = flights.iter().map(|f| f.units.len()).sum();
            let dom = strike_domains(&m.kind);
            let launchers = if is_strike(&m.kind) { m.legs.keys().filter(|u| e.is_strike_launcher(**u, dom)).count() } else { 0 };
            SchedMission {
                id: m.id, side: m.side, name: crate::names::tx(&m.name), kind: m.kind.label().into(), state: if m.state == S::Waiting { "waiting" } else { "active" }.into(), strike: is_strike(&m.kind),
                coord: m.links.coord.map(|g| e.coord_group_name(g).map_or_else(|| format!("#{}", g & 0x00ff_ffff), str::to_string)),
                after: m.links.after.map(|a| a.mission), after_on: m.links.after.map(|a| a.on.code().into()), after_delay: m.links.after.map_or(0, |a| a.delay.0), take_units: m.links.after.is_some_and(|a| a.take_units),
                started: m.started.map(|x| x.0), ended: m.ended.map(|x| x.0),
                tot: s.as_ref().and_then(|s| s.tot).map(|x| x.0), tot_chosen: s.as_ref().is_some_and(|s| s.tot_chosen), late: s.as_ref().and_then(|s| s.late).map(|x| x.0), missing: s.as_ref().map_or(0, |s| s.missing),
                others: m.legs.len().saturating_sub(air + launchers), flights, launches,
                tankers: tk.as_ref().map(|k| k.tankers.iter().map(|x| SchedTanker { unit: x.unit.0, name: nm(x.unit.0), on_station: x.on_station, from: x.from.map(|y| y.0), until: x.until.map(|y| y.0), offload_kg: x.offload }).collect()).unwrap_or_default(),
                rendezvous: tk.as_ref().map(|k| k.rendezvous.iter().map(|r| SchedRdv { receiver: r.receiver.0, name: nm(r.receiver.0), tanker: r.tanker.0, tanker_name: nm(r.tanker.0),
                    mission: e.missions().get(&r.mission).map(|x| crate::names::tx(&x.name)), contact: r.contact, since: r.since.0, meet: r.meet.0 }).collect()).unwrap_or_default(),
                planned_rdv: e.planned_refuels(m.id).into_iter().map(|r| planned_view(e, r)).collect(),
                planned_in: if tk.is_some() { e.planned_receivers(m.id).into_iter().map(|r| planned_view(e, r)).collect() } else { Vec::new() },
                track_km: tk.as_ref().and_then(|_| e.flight_plan(m.id)).and_then(|(p, _, _)| {
                    let s = p.stations();
                    (s.len() >= 2).then(|| s.windows(2).map(|w| storm_core::engine::motion::distance(p.wps[w[0]].lat, p.wps[w[0]].lon, p.wps[w[1]].lat, p.wps[w[1]].lon)).sum::<f64>() / 1000.0)
                }),
                track_alt: match m.kind { storm_core::engine::missions::MissionKind::Tanker { alt, .. } => Some(alt), _ => None },
            }
        }).collect();
        // The same aircraft in two missions whose slots (departure to return) overlap.
        let mut slots: BTreeMap<u32, Vec<(u32, u64, u64)>> = BTreeMap::new();
        for m in &missions { for f in &m.flights { if let (Some(a), Some(b)) = (f.depart, f.back) { for u in &f.units { slots.entry(*u).or_default().push((m.id, a, b)); } } } }
        let mut conflicts = Vec::new();
        for (u, l) in &slots {
            for (i, x) in l.iter().enumerate() {
                for y in &l[i + 1..] {
                    if x.0 != y.0 && x.1 < y.2 && y.1 < x.2 { conflicts.push(SchedConflict { unit: *u, name: nm(*u), a: x.0, b: y.0, from: x.1.max(y.1), to: x.2.min(y.2) }); }
                }
            }
        }
        ScheduleView { tick: e.tick().0, start: e.start(), missions, conflicts }
    }
}

fn planned_view(e: &Engine, r: storm_core::engine::flightplan::PlannedRefuel) -> SchedPlanned {
    let nm = |id: u32| e.missions().get(&id).map(|x| crate::names::tx(&x.name)).unwrap_or_else(|| format!("#{id}"));
    SchedPlanned { mission: r.mission, name: nm(r.mission), tanker: r.tanker, tanker_name: nm(r.tanker), at: r.eta.map(|x| x.0) }
}

/// A mission's polygon in degrees (lat, lon), if the scenario drew one (lot ED3 bis).
fn mission_poly(e: &storm_core::engine::Engine, id: u32) -> Option<Vec<[f64; 2]>> {
    e.shapes().missions.get(&id).map(|p| p.iter().map(|&(la, lo)| [la / DEG, lo / DEG]).collect())
}

#[derive(serde::Serialize)]
pub struct PlanMission {
    id: u32,
    name: String,
    /// Dictionary key of its kind ("mk.air_patrol"…) and its state ("active", "done"…).
    kind: String,
    state: String,
    lat: f64,
    lon: f64,
    radius_km: f64,
    /// Outline (degrees, lat lon) when the scenario gave the zone as a polygon (lot ED3 bis).
    poly: Option<Vec<[f64; 2]>>,
    /// Registry 48.5: target domains of a strike ("surface", "land"), empty for the other kinds
    /// (a re-attack takes them back).
    domains: Vec<&'static str>,
    alt: Option<f64>,
    /// Escort: the mission it escorts.
    lead: Option<u32>,
    /// Units assigned, and how many it has had.
    units: Vec<u32>,
    had: u32,
    /// Registry 50.6: units on their way to it (scenario `delay_min`): the first one's tick, how many.
    arriving: Option<(u64, u32)>,
    /// Point 7.4: links to the other missions of the side, and when it started and ended (ticks).
    after: Option<LinkView>,
    cancel_with: Option<u32>,
    coord: Option<String>,
    started: Option<u64>,
    ended: Option<u64>,
    /// A waiting mission whose trigger can still fire (false: it will never start by itself).
    can_fire: bool,
    /// Series 1: strike or SEAD (chosen time on target, launchers), its planning, the launchers
    /// among its units (fire from where they are) and their planned launches.
    strike: bool,
    plan: StrikeView,
    launcher_units: Vec<u32>,
    launches: Vec<LaunchView>,
    /// Point 26.12: air logistics of an air mission (None for the others).
    airlog: Option<MissionAirLogView>,
    /// Point 26.15: for a tanker mission, the fuel its tankers can still give (kg), drawn with
    /// its racetrack on the map.
    offload_kg: Option<f64>,
    /// Point 7.12: flight plan of an air mission (None for the others).
    fplan: Option<FlightPlanView>,
    /// Lot M31d (point 26.10): an escort's jamming option (None for the others).
    escort_jam: Option<bool>,
    /// Requirement F-30: progress of a naval mission (None for the others) and a convoy's
    /// itinerary (degrees, lat lon).
    naval: Option<storm_core::engine::navmissions::NavProgress>,
    route: Option<Vec<[f64; 2]>>,
    /// Lot V0d (F-41): objective it works towards, and whether it stops once that is decided.
    objective: Option<u32>,
    objective_stop: bool,
    /// Lot V0d: an electronic support's racetrack, times and jammers (None for the others).
    ew: Option<EwView>,
    /// Requirement F-31: a screen's line (two [lat, lon] points, degrees) and fallback point, the
    /// contacts it reported (None for the other kinds).
    screen: Option<ScreenView>,
    /// Lot P26: stand-off release of a strike mission (None for the other kinds).
    standoff: Option<StandoffView>,
    /// Registry 48.4: whether its zone can be redrawn under way (`sim_mission_area`).
    zone_movable: bool,
}

/// Lot V0d: an electronic support mission as the map and the window show it: the ends of its
/// racetrack (degrees), whether it is flown along an axis, its speed (m/s, None: patrol speed),
/// when its jammers go on and when it ends (ticks), the missions it is linked to (names) and how
/// many of its aircraft jam now.
#[derive(serde::Serialize)]
pub struct EwView { track: [[f64; 2]; 2], axis: bool, speed: Option<f64>, start: Option<u64>, stop: Option<u64>, linked: Vec<String>, jamming: u32 }

fn ew_view(e: &Engine, m: &storm_core::engine::missions::MissionRec) -> Option<EwView> {
    let storm_core::engine::missions::MissionKind::EwSupport { zone, speed, axis, start, stop, .. } = m.kind else { return None };
    // Registry 15.7: the racetrack the engine flies (inside the mission's polygon when it has one).
    let (a, b) = e.mission_track(m).unwrap_or_else(|| storm_core::engine::missions::ew_track(&zone, &axis));
    let jamming = m.legs.keys().filter(|u| e.jammers(**u).is_some_and(|v| v.iter().any(|j| j.on)) || e.comms().jammers.get(u).is_some_and(|v| v.iter().any(|j| j.on))).count() as u32;
    Some(EwView { track: [[a.0 / DEG, a.1 / DEG], [b.0 / DEG, b.1 / DEG]], axis: axis.is_some(), speed: (speed > 0.0).then_some(speed),
        start: start.map(|x| x.0), stop: stop.map(|x| x.0),
        linked: e.ew_linked(m.id).iter().filter_map(|x| e.missions().get(x)).map(|x| crate::names::tx(&x.name)).collect(), jamming })
}

/// Requirement F-31: a screen as the interface draws it (degrees).
#[derive(serde::Serialize)]
pub struct ScreenView { line: [[f64; 2]; 2], fallback: [f64; 2], depth_m: f64, ratio: f64, reported: u32 }

/// Point 7.12: a waypoint of a flight plan as the interface shows it: kind ("departure", "ip",
/// "transit", "target", "station", "egress", "return"), position (degrees; none for the departure
/// and return of a mission without aircraft), altitude (m, None: kept) and speed (m/s) of the leg
/// that starts from it, the throttle that speed takes for the mission's first aircraft ("loiter",
/// "cruise", "mil", "ab") with its four speeds at that altitude, the leg's length (km) and time (s).
#[derive(serde::Serialize)]
pub struct FpWp { kind: String, lat: Option<f64>, lon: Option<f64>, alt: Option<f64>, speed: Option<f64>, throttle: Option<String>, bands: Option<[f64; 4]>, movable: bool, leg_km: Option<f64>, leg_s: Option<f64>,
    /// Lot M31d: the tanker mission of a refuelling point (id, name).
    tanker: Option<(u32, String)> }

/// Lot M31d (point 26.24): `timing` is the time (s) the custom plan takes from the departure to
/// its target and the time it must keep; `refuel_at` the index (full list) a refuelling point is
/// inserted at (before the initial point, else before the target or the first station point).
#[derive(serde::Serialize)]
pub struct FlightPlanView { custom: bool, editable: bool, wps: Vec<FpWp>, timing: Option<(f64, f64)>, refuel_at: Option<u32> }

fn flight_plan_view(e: &Engine, m: &storm_core::engine::missions::MissionRec) -> Option<FlightPlanView> {
    use storm_core::engine::flightplan::{self as fp, WpKind};
    if !fp::has_plan(&m.kind) { return None; }
    let (p, custom, origin) = e.flight_plan(m.id)?;
    let first = m.legs.keys().filter_map(|u| e.unit(*u)).find(|u| u.alive && matches!(u.motion, Motion::Air(_)));
    let model = first.and_then(|u| match u.motion { Motion::Air(i) => e.air_model(i), _ => None });
    let cur_alt = first.map_or(6000.0, |u| u.alt.max(100.0));
    let throttle = |alt: Option<f64>, v: f64| -> (Option<String>, Option<[f64; 4]>) {
        let Some(am) = model else { return (None, None) };
        let h = alt.unwrap_or(cur_alt);
        let b = [am.v_loiter(h), am.v_cruise(h), am.v_mil(h), am.v_max(h)];
        // Registry 48.21: an aircraft without an afterburner/emergency row (no band with a row
        // above its military row, e.g. EA-37B) never shows "ab": a faster leg stays "mil".
        let boost = am.bands.iter().any(|x| x.mil + 1 < x.rows.len());
        let k = if v <= b[0] * 1.05 { "loiter" } else if v <= (b[1] + b[2]) / 2.0 { "cruise" } else if v <= b[2] * 1.02 || !boost { "mil" } else { "ab" };
        (Some(k.into()), Some(b))
    };
    type Pt = (WpKind, Option<(f64, f64)>, Option<f64>, Option<f64>);
    let tanker_of = |k: WpKind| match k { WpKind::Refuel { tanker } => Some((tanker, e.missions().get(&tanker).map(|x| crate::names::tx(&x.name)).unwrap_or_else(|| format!("#{tanker}")))), _ => None };
    let mut pts: Vec<Pt> = vec![(WpKind::Departure, origin, p.dep_alt, Some(p.dep_speed))];
    pts.extend(p.wps.iter().map(|w| (w.kind, Some((w.lat, w.lon)), w.alt, Some(w.speed))));
    pts.push((WpKind::Return, origin, None, None));
    let n = pts.len();
    let wps = (0..n).map(|i| {
        let (k, pos, alt, spd) = pts[i];
        let next = if k == WpKind::Station {
            // The last station point of the loop leads back to the first.
            let s: Vec<usize> = (0..n).filter(|j| pts[*j].0 == WpKind::Station).collect();
            let at = s.iter().position(|j| *j == i).unwrap_or(0);
            if at + 1 < s.len() { s.get(at + 1).copied() } else if p.egress().is_empty() { s.first().copied().filter(|j| *j != i) } else { Some(i + 1) }
        } else if i + 1 < n { Some(i + 1) } else { None };
        let leg_km = match (pos, next.and_then(|j| pts[j].1)) { (Some(a), Some(b)) => Some(storm_core::engine::motion::distance(a.0, a.1, b.0, b.1) / 1000.0), _ => None };
        let (th, bands) = spd.map_or((None, None), |v| throttle(alt, v));
        FpWp { kind: k.code().into(), lat: pos.map(|x| x.0 / DEG), lon: pos.map(|x| x.1 / DEG), alt: if k == WpKind::Return { None } else { alt }, speed: spd, throttle: th, bands,
            movable: k.movable() && fp::editable(&m.kind), leg_km, leg_s: leg_km.zip(spd).map(|(d, v)| d * 1000.0 / v.max(1.0)), tanker: tanker_of(k) }
    }).collect();
    let timing = e.plan_timing(m.id).map(|x| (x.planned, x.reference));
    let refuel_at = p.wps.iter().position(|w| w.kind == WpKind::Initial).or_else(|| p.goal()).map(|i| i as u32 + 1);
    Some(FlightPlanView { custom, editable: fp::editable(&m.kind), wps, timing, refuel_at })
}

/// Point 7.12: edit the flight plan of one of the player's air missions: `op` "insert" (before
/// point `at`, at `lat`/`lon` in degrees), "move", "leg" (altitude m, None to keep it, and speed
/// m/s of the leg from point `at`), "delete" or "reset". Sent as `Command::EditFlightPlan`,
/// journaled; checked here first so that the player reads why it is refused.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn sim_flight_plan(sim: tauri::State<'_, Sim>, seq: u32, id: u32, op: String, at: Option<u32>, lat: Option<f64>, lon: Option<f64>, alt: Option<f64>, speed: Option<f64>, tanker: Option<u32>) -> Result<(), String> {
    use storm_core::engine::flightplan::{self as fp, WpEdit};
    use storm_core::engine::missions::MissionState as S;
    let edit = sim.inspect(move |e| -> Result<WpEdit, String> {
        let m = e.missions().get(&id).filter(|m| m.side == PLAYER_SIDE).ok_or_else(|| t("link.err_none", &[]))?;
        let nm = crate::names::tx(&m.name);
        if !matches!(m.state, S::Active | S::Waiting) { return Err(t("link.err_ended", &[&nm])); }
        if !fp::editable(&m.kind) { return Err(t("fp.err_kind", &[&nm])); }
        let at = at.unwrap_or(0).min(255) as u8;
        let pos = || -> Result<(f64, f64), String> { Ok((lat.ok_or("lat")? * DEG, lon.ok_or("lon")? * DEG)) };
        let edit = match op.as_str() {
            "insert" => { let (lat, lon) = pos()?; WpEdit::Insert { at, lat, lon } }
            "move" => { let (lat, lon) = pos()?; WpEdit::Move { at, lat, lon } }
            "leg" => WpEdit::Leg { at, alt, speed: speed.ok_or("speed")? },
            "delete" => WpEdit::Delete { at },
            "reset" => { if e.custom_flight_plan(id).is_none() { return Err(t("fp.err_generated", &[&nm])); } WpEdit::Reset }
            // Lot M31d (point 26.24): a refuelling point on the tanker mission's racetrack (centre of its zone).
            "refuel" => {
                let k = tanker.and_then(|k| e.missions().get(&k)).filter(|k| k.side == PLAYER_SIDE && matches!(k.kind, storm_core::engine::missions::MissionKind::Tanker { .. })
                    && matches!(k.state, S::Active | S::Waiting)).ok_or_else(|| t("fp.refuel_none", &[]))?;
                let z = k.kind.zone().ok_or("zone")?;
                WpEdit::InsertRefuel { at, lat: z.lat, lon: z.lon, tanker: k.id }
            }
            x => return Err(format!("unknown edit {x:?}")),
        };
        if edit != WpEdit::Reset {
            let mut p = e.custom_flight_plan(id).cloned().or_else(|| e.generated_flight_plan(id)).ok_or_else(|| t("fp.err_kind", &[&nm]))?;
            if !fp::apply_edit(&mut p, fp::standing(&m.kind), edit) { return Err(t("fp.err_edit", &[&nm])); }
        }
        Ok(edit)
    })??;
    sim.send(Ctl::Order(seq, Command::EditFlightPlan { id, edit }))
}

/// Point 26.12: air logistics of a mission: its own options (loadout, relief, aar: 0 inherited,
/// 1 on, 2 off), whether each is in force, whether the relief applies to its kind, and per
/// platform of its aircraft the published configurations and the one imposed.
#[derive(serde::Serialize)]
pub struct MissionAirLogView { own: [u8; 4], on: [bool; 4], standing: bool, platforms: Vec<PlatformLoadouts>,
    /// Registry 37.2: aircraft the scenario wants on station at a time (`on_station`), and the
    /// number the engine keeps there (half of them with relief, all of them without).
    planned: Option<u8>, on_station: u32 }
#[derive(serde::Serialize)]
pub struct PlatformLoadouts { platform: u32, name: String, loadouts: Vec<String>, imposed: Option<u16>,
    /// Point 26.15: per configuration, barred by nation (as at rearming) to none of the mission's
    /// aircraft of this platform (0), to some of them (1), or to all of them (2).
    barred: Vec<u8> }

fn mission_airlog(e: &Engine, base: &Base, m: &storm_core::engine::missions::MissionRec, planned: &BTreeMap<String, u8>) -> Option<MissionAirLogView> {
    use storm_core::engine::missions::MissionKind as K;
    let air = matches!(m.kind, K::AirPatrol { .. } | K::Sweep { .. } | K::Strike { .. } | K::Sead { .. } | K::Escort { .. } | K::Recon { .. } | K::Aew { .. } | K::Tanker { .. } | K::EwSupport { .. });
    if !air { return None; }
    let al = e.air_logistics();
    let mut pfs: Vec<u32> = m.legs.keys().filter_map(|u| e.unit(*u)).filter(|u| matches!(u.motion, Motion::Air(_))).map(|u| u.platform).collect();
    pfs.extend(al.imposed.keys().filter(|(id, _)| *id == m.id).map(|(_, p)| *p));
    pfs.sort_unstable();
    pfs.dedup();
    let aircraft: Vec<(u32, UnitId)> = m.legs.keys().filter_map(|u| e.unit(*u)).filter(|u| matches!(u.motion, Motion::Air(_))).map(|u| (u.platform, u.id)).collect();
    let platforms = pfs.into_iter().filter(|p| !e.loadout_catalog(*p).is_empty()).map(|p| {
        let crews: Vec<UnitId> = aircraft.iter().filter(|(q, _)| *q == p).map(|(_, u)| *u).collect();
        let barred = (0..e.loadout_catalog(p).len()).map(|i| {
            let n = crews.iter().filter(|u| al.barred.get(u).is_some_and(|l| l.contains(&(i as u16)))).count();
            if n == 0 { 0 } else if n == crews.len() { 2 } else { 1 }
        }).collect();
        PlatformLoadouts {
            platform: p, name: base.platforms.get(p as usize).map(|x| crate::names::tx(&x.name)).unwrap_or_else(|| format!("#{p}")),
            loadouts: e.loadout_catalog(p).iter().map(|l| crate::names::tx(&l.name)).collect(), imposed: al.imposed.get(&(m.id, p)).copied(), barred,
        }
    }).collect();
    let standing_kind = storm_core::engine::flightplan::standing(&m.kind);
    let relief = standing_kind && al.enabled(m.side, m.id, storm_core::engine::airlog::RELIEF);
    let on_station = if relief { storm_core::engine::airlog::station_size(aircraft.len()) as u32 } else { aircraft.len() as u32 };
    Some(MissionAirLogView { planned: planned.get(&m.name).copied(), on_station, own: al.codes(m.side, Some(m.id)), on: std::array::from_fn(|k| al.enabled(m.side, m.id, k)),
        standing: matches!(m.kind, K::AirPatrol { .. } | K::Aew { .. } | K::Tanker { .. } | K::EwSupport { .. }), platforms })
}

/// Chain link of a mission (point 7.4): the mission it waits for, the condition ("done",
/// "failed", "ended"), the delay after the trigger (minutes) and whether it takes A's units.
#[derive(serde::Serialize)]
pub struct LinkView { mission: u32, on: String, delay_min: f64, take_units: bool }

#[derive(serde::Serialize)]
pub struct PlanObjective {
    /// Number, and whether the player defined it (he may remove it); zone (degrees, km) if any.
    id: u32,
    own: bool,
    zone: Option<(f64, f64, f64)>,
    name: String,
    /// Dictionary key of its kind ("obj.hold"…) and the referee's judgement ("pending"…).
    kind: String,
    status: String,
    value: f64,
    phase: u32,
    /// Lot V0d (F-41): the missions of the side attached to it.
    missions: Vec<u32>,
    /// Registry 48.22: whether an open mission serves it (`Engine::objective_served`): an attached
    /// one, or for « protéger » missions holding each of the units to protect.
    served: bool,
    /// Registry 48.3: progress in figures (`Engine::objective_progress`).
    progress: storm_core::engine::missions::ObjectiveProgress,
    /// Registry 48.2 (edit form): domains of « interdire » (air, surface, subsurface, land), its
    /// tolerance, the unit protected when there is one, minutes left for « durer ».
    domains: Vec<&'static str>,
    allowed: Option<u32>,
    unit: Option<u32>,
    minutes: Option<f64>,
    /// Minutes a « tenir » or « interdire » must hold to count (point 27.39).
    hold_min: f64,
}

#[derive(serde::Serialize)]
pub struct PlansView { phase: u32, missions: Vec<PlanMission>,
    /// Point 7.4: names of the player's side's coordination groups (suggestions).
    groups: Vec<String>,
    /// Series 1: clock (tick), chosen time on target of each group (by name), and the player's
    /// units that fire from where they are when assigned to a strike (point 7.15).
    tick: u64, group_tots: Vec<GroupTotView>, launchers: Vec<u32>, objectives: Vec<PlanObjective>, loiter: Vec<LoiterZone>, bases: Vec<BaseView>, mines: Vec<MineMark>, lays: Vec<LoiterZone>,
    /// Registry 26.18: channels through minefields the player's side knows (its own and those
    /// the scenario tells it).
    channels: Vec<ChannelView>,
    /// Point 26.15: refuelling links of the player's aircraft (receiver, tanker, in contact).
    aar: Vec<AarLink> }

/// Point 26.15: an aircraft of the player's side flying to its tanker (`contact` false) or
/// refuelling from it (true); the map draws a thin line between their positions.
#[derive(serde::Serialize)]
pub struct AarLink { receiver: u32, tanker: u32, contact: bool }

/// A coordination group of the player's side and its chosen time on target (tick), if any.
#[derive(serde::Serialize)]
pub struct GroupTotView { name: String, tot: Option<u64> }

/// Registry 26.18: a channel: polyline (degrees), width (m), whether it is the side's own.
#[derive(serde::Serialize)]
pub struct ChannelView { points: Vec<[f64; 2]>, width_m: f64, own: bool }

/// A mine the player's side knows (lot M11): position (degrees), whether it is its own.
#[derive(serde::Serialize)]
pub struct MineMark { lat: f64, lon: f64, own: bool }

/// An air base for resupply (lot P10.98): its index (orders), name, position (degrees), stock.
#[derive(serde::Serialize)]
pub struct BaseView { index: u16, name: String, lat: f64, lon: f64, stock: Vec<StockRow> }
#[derive(serde::Serialize)]
pub struct StockRow { weapon: u32, name: String, count: u32 }

/// A zone one of the player's loitering munitions is searching (lot P10.96): centre (degrees),
/// radius (km), the munition and its weapon's name.
#[derive(serde::Serialize)]
pub struct LoiterZone { lat: f64, lon: f64, radius_km: f64, munition: u32, name: String }

/// Registry 37.2: aircraft wanted on station by the player's missions of the scenario (`on_station`),
/// by mission name; read from the scenario text once per scenario.
fn planned_on_station(sim: &Sim) -> BTreeMap<String, u8> {
    static CACHE: Mutex<Option<(u64, BTreeMap<String, u8>)>> = Mutex::new(None);
    let Ok(cur) = sim.current.lock().map(|c| c.1.clone()) else { return BTreeMap::new() };
    let key = { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); cur.hash(&mut h); h.finish() };
    if let Ok(c) = CACHE.lock() && let Some((k, m)) = c.as_ref() && *k == key { return m.clone(); }
    let blue = ["blue", "bleu"];
    let m: BTreeMap<String, u8> = storm_scenario::file::parse(&cur).map(|f| f.mission.iter().filter(|x| blue.contains(&x.side.as_str()))
        .filter_map(|x| x.on_station.map(|n| (x.name.clone(), n))).collect()).unwrap_or_default();
    if let Ok(mut c) = CACHE.lock() { *c = Some((key, m.clone())); }
    m
}

/// The player's missions (newest first) and objectives with their status (lot P9.4).
#[tauri::command(async)]
pub fn sim_plans(sim: tauri::State<'_, Sim>) -> Result<PlansView, String> {
    use storm_core::engine::missions::{MissionKind as K, MissionState as S, ObjectiveKind as O};
    use storm_core::engine::sense::{LAND as LAND_D, SURFACE as SURFACE_D};
    let names = sim.names();
    let base = sim.base.clone().ok_or("engine not running")?;
    let planned = planned_on_station(&sim);
    sim.inspect(move |e| {
        let missions = e.missions().values().rev().filter(|m| m.side == PLAYER_SIDE).map(|m| {
            // Requirement F-30: a convoy is placed at its gathering point (no zone drawn).
            let z = m.kind.zone().or(match m.kind { K::Convoy { from, .. } => Some(storm_core::engine::missions::Zone { lat: from.0, lon: from.1, radius: 0.0 }), _ => None });
            let sched = if matches!(m.state, S::Active | S::Waiting) { e.strike_schedule(m.id) } else { None };
            let alt = match m.kind { K::AirPatrol { alt, .. } | K::Sweep { alt, .. } | K::Strike { alt, .. } | K::Sead { alt, .. } | K::Aew { alt, .. } | K::Tanker { alt, .. } | K::EwSupport { alt, .. } => Some(alt), _ => None };
            PlanMission {
                id: m.id, name: crate::names::tx(&m.name), kind: m.kind.label().into(),
                state: match m.state { S::Active => "active", S::Done => "done", S::Failed => "failed", S::Cancelled => "cancelled", S::Waiting => "waiting" }.into(),
                lat: z.map_or(0.0, |z| z.lat / DEG), lon: z.map_or(0.0, |z| z.lon / DEG), radius_km: z.map_or(0.0, |z| z.radius / 1000.0), poly: mission_poly(e, m.id),
                domains: match m.kind { K::Strike { domains, .. } => [(SURFACE_D, "surface"), (LAND_D, "land")].into_iter().filter(|(b, _)| domains & b != 0).map(|(_, n)| n).collect(), _ => Vec::new() },
                alt, lead: match m.kind { K::Escort { lead } | K::Support { mission: lead } => Some(lead), _ => None },
                units: m.legs.keys().map(|u| u.0).collect(), had: m.had, arriving: e.mission_arrivals(m.id).map(|(t, n)| (t.0, n)),
                after: m.links.after.map(|a| LinkView { mission: a.mission, on: a.on.code().into(), delay_min: a.delay.0 as f64 * TICK_S / 60.0, take_units: a.take_units }),
                cancel_with: m.links.cancel_with, coord: m.links.coord.map(|g| e.coord_group_name(g).map_or_else(|| format!("#{}", g & 0x00ff_ffff), str::to_string)),
                started: m.started.map(|x| x.0), ended: m.ended.map(|x| x.0), can_fire: e.link_can_fire(m.id),
                strike: is_strike(&m.kind), plan: strike_view(e, m, sched.as_ref()),
                launcher_units: if is_strike(&m.kind) { m.legs.keys().filter(|u| e.is_strike_launcher(**u, strike_domains(&m.kind))).map(|u| u.0).collect() } else { Vec::new() },
                launches: sched.as_ref().map(|s| launch_views(e, &names, s)).unwrap_or_default(),
                airlog: mission_airlog(e, &base, m, &planned),
                offload_kg: matches!(m.kind, K::Tanker { .. }).then(|| m.legs.keys().filter_map(|u| e.tanker_offload(*u)).sum()),
                fplan: if matches!(m.state, S::Active | S::Waiting) { flight_plan_view(e, m) } else { None },
                escort_jam: matches!(m.kind, K::Escort { .. }).then(|| e.escort_jam(m.id)),
                naval: m.kind.naval().then(|| e.nav_progress(m.id)),
                route: matches!(m.kind, K::Convoy { .. }).then(|| e.convoy_route(m.id).iter().map(|&(la, lo)| [la / DEG, lo / DEG]).collect()),
                objective: e.mission_objective(m.id).map(|l| l.objective),
                objective_stop: e.mission_objective(m.id).is_some_and(|l| l.stop),
                ew: ew_view(e, m),
                screen: match m.kind { K::Screen { a, b, fallback, depth, ratio } => Some(ScreenView { line: [[a.0 / DEG, a.1 / DEG], [b.0 / DEG, b.1 / DEG]],
                    fallback: [fallback.0 / DEG, fallback.1 / DEG], depth_m: depth, ratio, reported: e.screen_reports(m.id).len() as u32 }), _ => None },
                standoff: standoff_view(e, m),
                zone_movable: m.kind.zone_movable(),
            }
        }).collect();
        let objectives = e.objectives().iter().filter(|o| o.side == PLAYER_SIDE).map(|o| PlanObjective {
            id: o.id, own: o.id & storm_core::engine::missions::PLAYER_OBJECTIVE != 0,
            zone: match &o.kind { O::Hold { zone } | O::Take { zone } | O::Deny { zone, .. } | O::DenyAtMost { zone, .. } | O::Destroy { zone, .. } | O::Neutralize { zone, .. } => Some((zone.lat / DEG, zone.lon / DEG, zone.radius / 1000.0)), _ => None },
            name: crate::names::tx(&o.name),
            kind: match o.kind { O::Hold { .. } => "obj.hold", O::Take { .. } => "obj.take", O::Deny { .. } | O::DenyAtMost { .. } => "obj.deny", O::Destroy { .. } => "obj.destroy", O::Protect { .. } => "obj.protect", O::Endure { .. } => "obj.endure", O::Neutralize { .. } => "obj.neutralize" }.into(),
            status: status_key(e, o).into(),
            value: o.value, phase: o.phase, missions: e.objective_missions(o.id),
            served: e.objective_served(o.id),
            progress: e.objective_progress(o),
            domains: match o.kind { O::Deny { domains, .. } | O::DenyAtMost { domains, .. } => {
                use storm_core::engine::sense::{AIR, LAND, SUBSURFACE, SURFACE};
                [(AIR, "air"), (SURFACE, "surface"), (SUBSURFACE, "subsurface"), (LAND, "land")].into_iter().filter(|(b, _)| domains & b != 0).map(|(_, n)| n).collect()
            } _ => Vec::new() },
            allowed: match o.kind { O::Deny { .. } => Some(0), O::DenyAtMost { allowed, .. } => Some(allowed), _ => None },
            unit: match &o.kind { O::Protect { units } if units.len() == 1 => Some(units[0].0), _ => None },
            minutes: match o.kind { O::Endure { until } => Some(until.0.saturating_sub(e.tick().0) as f64 * TICK_S / 60.0), _ => None },
            hold_min: storm_core::engine::missions::HOLD_S / 60.0,
        }).collect();
        let loiter = e.munitions().into_iter().filter(|m| m.side == PLAYER_SIDE).filter_map(|m| match m.aim {
            storm_core::engine::weapons::Aim::Area { lat, lon, radius } => Some(LoiterZone { lat: lat / DEG, lon: lon / DEG, radius_km: radius / 1000.0, munition: m.id,
                name: e.weapon_model(m.weapon).map(|w| crate::names::tx(&w.name)).unwrap_or_default() }),
            _ => None,
        }).collect();
        // Lot P10.98: the bases not held by the other side alone (no aircraft of the player's
        // side there while the other side has some), with their stocks.
        let units = e.units();
        let near = |a: (f64, f64), b: (f64, f64)| storm_core::engine::motion::distance(a.0, a.1, b.0, b.1) <= storm_core::engine::damage::BASE_RADIUS;
        let bases = e.logistics().bases.iter().enumerate().filter(|(_, b)| {
            let based = |side_is_player: bool| units.iter().any(|u| u.alive && (u.side == PLAYER_SIDE) == side_is_player && u.home.is_some_and(|h| near((h.0, h.1), (b.1, b.2))));
            based(true) || !based(false)
        }).map(|(i, b)| {
            let stock = e.airbases().stocks.iter().find(|s| near((s.lat, s.lon), (b.1, b.2))).map(|s| s.items.iter().filter(|(_, n)| **n > 0)
                .map(|(w, n)| StockRow { weapon: *w, name: stock_item_name(e, *w), count: *n }).collect()).unwrap_or_default();
            BaseView { index: i as u16, name: b.0.clone(), lat: b.1 / DEG, lon: b.2 / DEG, stock }
        }).collect();
        // Lot M11: mines known to the player's side, and the zones its units are mining.
        let ops = e.naval_ops();
        let mines = ops.known_to(PLAYER_SIDE).map(|m| MineMark { lat: m.lat / DEG, lon: m.lon / DEG, own: m.side == PLAYER_SIDE }).collect();
        let lays = ops.lays.iter().filter(|(u, _)| e.unit(**u).is_some_and(|x| x.side == PLAYER_SIDE)).map(|(u, l)| LoiterZone { lat: l.lat / DEG, lon: l.lon / DEG,
            radius_km: l.radius / 1000.0, munition: u.0, name: names.get(&u.0).cloned().unwrap_or_default() }).collect();
        let channels = e.mine_channels().0.iter().filter(|c| c.side == PLAYER_SIDE || c.known & (1 << PLAYER_SIDE) != 0)
            .map(|c| ChannelView { points: c.points.iter().map(|p| [p.0 / DEG, p.1 / DEG]).collect(), width_m: c.width, own: c.side == PLAYER_SIDE }).collect();
        let groups = e.coord_groups().values().filter(|g| g.side == PLAYER_SIDE).map(|g| g.name.clone()).collect();
        let group_tots = e.coord_groups().iter().filter(|(_, g)| g.side == PLAYER_SIDE).map(|(&id, g)| GroupTotView { name: g.name.clone(), tot: e.group_tot(id).map(|x| x.0) }).collect();
        use storm_core::engine::sense::{LAND, SURFACE};
        let launchers = units.iter().filter(|u| u.alive && u.side == PLAYER_SIDE && e.is_strike_launcher(u.id, SURFACE | LAND)).map(|u| u.id.0).collect();
        // Point 26.15: the player's aircraft flying to a tanker or refuelling, linked on the map.
        let aar = e.air_logistics().refuel.iter().filter(|(u, _)| e.unit(**u).is_some_and(|x| x.side == PLAYER_SIDE))
            .map(|(u, r)| AarLink { receiver: u.0, tanker: r.tanker.0, contact: r.contact }).collect();
        PlansView { phase: e.phase(PLAYER_SIDE), missions, groups, tick: e.tick().0, group_tots, launchers, objectives, loiter, bases, mines, lays, channels, aar }
    })
}

/// Point 27.62: an air base of the scenario as its card and the map show it during the
/// simulation: its installations in action, its munition stock, the aircraft based there.
#[derive(serde::Serialize)]
pub struct BaseCard {
    index: u16, name: String, lat: f64, lon: f64,
    /// Side holding it (installations, else aircraft based there); none: unknown or empty.
    side: Option<u8>,
    /// Installations within the base's radius, [in action, total]: runways, fuel tanks, ammunition
    /// depots, shelters and hangars (absent: the base has none modelled).
    runways: [u32; 2], fuel: [u32; 2], depots: [u32; 2], shelters: [u32; 2],
    stock: Vec<StockRow>,
    aircraft: Vec<BaseAircraft>,
    /// Registry 26.42: fuel stock (kg) and how many full loads of the aircraft based there it
    /// makes; none: the base keeps no fuel stock (free refuelling, or ten loads at the first).
    fuel_kg: Option<u32>, fuel_loads: Option<f64>,
    /// Registry 26.42: the ship carrying this base (flight deck), shown from its unit card.
    ship: Option<u32>,
}

#[derive(serde::Serialize)]
pub struct BaseAircraft { id: u32, name: String, platform: String, side: u8,
    /// "ground", "shelter" (on the ground in a shelter or hangar), "air" or "lost".
    state: &'static str }

/// The bases of the scenario seen by the player (`god`: all): those held by its side or by
/// nobody known; an enemy base (enemy installations or aircraft only) is left out.
fn bases_view(e: &Engine, base: &Base, names: &BTreeMap<u32, String>, god: bool) -> Vec<BaseCard> {
    use storm_core::engine::damage::{Function as F, Status, BASE_RADIUS};
    let units = e.units();
    let near = |a: (f64, f64), b: (f64, f64)| storm_core::engine::motion::distance(a.0, a.1, b.0, b.1) <= BASE_RADIUS;
    let mut cards: Vec<BaseCard> = e.logistics().bases.iter().enumerate().filter_map(|(i, b)| {
        let at = (b.1, b.2);
        let count = |f: &dyn Fn(F) -> bool, side: &mut [u32; 2]| {
            let mut n = [0u32; 2];
            for u in units.iter().filter(|u| near((u.lat, u.lon), at)) {
                let Some(r) = e.structure(u.id) else { continue };
                if !f(r.function) { continue; }
                n[1] += 1;
                if !u.neutral() { side[u.side as usize] += 1; }
                if matches!(e.status(u.id), Some(Status::Operational | Status::Damaged)) { n[0] += 1; }
            }
            n
        };
        let mut held = [0u32; 2];
        let runways = count(&|f| f == F::Runway, &mut held);
        let fuel = count(&|f| f == F::FuelTank, &mut held);
        let depots = count(&|f| f == F::Depot, &mut held);
        let shelters = count(&|f| matches!(f, F::AircraftShelter | F::Hangar), &mut held);
        let based: Vec<&storm_core::engine::Unit> = units.iter().filter(|u| matches!(u.motion, Motion::Air(_)) && u.home.is_some_and(|h| near((h.0, h.1), at))).collect();
        let mut flying = [0u32; 2];
        for u in based.iter().filter(|u| u.alive && !u.neutral()) { flying[u.side as usize] += 1; }
        let side = if held[0] + held[1] > 0 { Some(u8::from(held[1] > held[0])) } else if flying[0] + flying[1] > 0 { Some(u8::from(flying[1] > flying[0])) } else { None };
        let own = held[PLAYER_SIDE as usize] + flying[PLAYER_SIDE as usize] > 0;
        let foe = held[1 - PLAYER_SIDE as usize] + flying[1 - PLAYER_SIDE as usize] > 0;
        if !god && !own && foe { return None; }
        let (stock, fuel_kg, fuel_loads) = stock_rows(e, at, &based);
        let shelter = &e.airbases().shelter;
        let aircraft = based.iter().filter(|u| god || u.side == PLAYER_SIDE).map(|u| BaseAircraft {
            id: u.id.0, side: u.side,
            name: names.get(&u.id.0).cloned().unwrap_or_else(|| format!("#{}", u.id.0)),
            platform: base.platforms.get(u.platform as usize).map(|p| crate::names::tx(&p.name)).unwrap_or_default(),
            state: if !u.alive { "lost" } else if matches!(u.task, Task::Grounded { .. }) { if shelter.contains_key(&u.id) { "shelter" } else { "ground" } } else { "air" },
        }).collect();
        Some(BaseCard { index: i as u16, name: crate::names::tx(&b.0), lat: b.1 / DEG, lon: b.2 / DEG, side, runways, fuel, depots, shelters, stock, aircraft, fuel_kg, fuel_loads, ship: None })
    }).collect();
    // Registry 26.42: the flight decks, after the bases of the scenario, as bases of their own.
    let n = cards.len().max(e.logistics().bases.len());
    for (k, (ship, d)) in e.decks().decks.iter().enumerate() {
        if d.sunk || (!god && d.side != PLAYER_SIDE) { continue; }
        let at = (d.lat, d.lon);
        let based: Vec<&storm_core::engine::Unit> = units.iter().filter(|u| matches!(u.motion, Motion::Air(_)) && u.home.is_some_and(|h| near((h.0, h.1), at))).collect();
        let (stock, fuel_kg, fuel_loads) = stock_rows(e, at, &based);
        let shelter = &e.airbases().shelter;
        let aircraft = based.iter().map(|u| BaseAircraft {
            id: u.id.0, side: u.side,
            name: names.get(&u.id.0).cloned().unwrap_or_else(|| format!("#{}", u.id.0)),
            platform: base.platforms.get(u.platform as usize).map(|p| crate::names::tx(&p.name)).unwrap_or_default(),
            state: if !u.alive { "lost" } else if matches!(u.task, Task::Grounded { .. }) { if shelter.contains_key(&u.id) { "shelter" } else { "ground" } } else { "air" },
        }).collect();
        cards.push(BaseCard { index: (n + k) as u16, name: crate::names::tx(&d.name), lat: d.lat / DEG, lon: d.lon / DEG, side: Some(d.side),
            runways: [u32::from(d.open), 1], fuel: [0, 0], depots: [0, 0], shelters: [0, 0], stock, aircraft, fuel_kg, fuel_loads, ship: Some(ship.0) });
    }
    cards
}

/// Name of an item of a base's stock: its munition's, or for the fuel (registry 26.42, carried by
/// the kg in the resupply missions) "Fuel stock (kg)", not a nameless row.
fn stock_item_name(e: &Engine, w: u32) -> String {
    if w == storm_core::engine::damage::FUEL_ITEM { return format!("{} (kg)", crate::ui::t("base.fuel_stock", &[])); }
    e.weapon_model(w).map(|m| crate::names::tx(&m.name)).unwrap_or_default()
}

/// Munition rows, fuel stock (kg) and full loads of the aircraft `based` it makes, of the stock at
/// `at` (registry 26.42: the fuel kept apart from the munitions).
fn stock_rows(e: &Engine, at: (f64, f64), based: &[&storm_core::engine::Unit]) -> (Vec<StockRow>, Option<u32>, Option<f64>) {
    use storm_core::engine::damage::{BASE_RADIUS, FUEL_ITEM};
    let near = |a: (f64, f64), b: (f64, f64)| storm_core::engine::motion::distance(a.0, a.1, b.0, b.1) <= BASE_RADIUS;
    let Some(s) = e.airbases().stocks.iter().find(|s| near((s.lat, s.lon), at)) else { return (Vec::new(), None, None) };
    let rows = s.items.iter().filter(|(w, n)| **n > 0 && **w != FUEL_ITEM)
        .map(|(w, n)| StockRow { weapon: *w, name: e.weapon_model(*w).map(|m| crate::names::tx(&m.name)).unwrap_or_default(), count: *n }).collect();
    let kg = s.items.get(&FUEL_ITEM).copied();
    let load: f64 = based.iter().filter(|u| u.alive).filter_map(|u| match u.motion { Motion::Air(i) => e.air_model(i).map(|m| m.fuel_max), _ => None }).sum();
    (rows, kg, kg.filter(|_| load > 0.0).map(|k| f64::from(k) / load))
}

/// Point 27.62: the air bases for the map and their cards.
#[tauri::command(async)]
pub fn sim_bases(sim: tauri::State<'_, Sim>, god: bool) -> Result<Vec<BaseCard>, String> {
    let base = sim.base.clone().ok_or("engine not running")?;
    let names = sim.names();
    sim.inspect(move |e| bases_view(e, &base, &names, god))
}

#[derive(serde::Serialize)]
pub struct OceanProfile {
    month: u32,
    /// Lot M30a (point 27.14): month of the season's climatology the sonars and the depth reflex
    /// use, and the sonic layer depth there (m; the near-surface maximum of the sound speed).
    season_month: u32,
    layer: Option<f64>,
    /// (depth m, sound speed m/s, temperature °C), surface first; empty on land or off the grid.
    points: Vec<[f64; 3]>,
}

/// Sound-speed and temperature profile at a point (degrees) for the simulated month.
#[tauri::command(async)]
pub fn ocean_profile(sim: tauri::State<'_, Sim>, lat: f64, lon: f64) -> Result<OceanProfile, String> {
    let month = month_of(sim.inspect(|e| e.utc())?);
    let mut g = sim.ocean.lock().map_err(|_| "ocean lock")?;
    if g.is_none() {
        *g = Some(storm_geo::ocean::Oceans::open_dir(crate::geo::root()).map_err(|e| format!("{}: {e}", crate::geo::root().display()))?);
    }
    let o = g.as_ref().ok_or("ocean")?;
    use storm_geo::ocean::Field;
    let c = o.profile(Field::SoundSpeed, month, lat, lon);
    let t = o.profile(Field::Temperature, month, lat, lon);
    let points = c.iter().zip(t.iter().map(Some).chain(std::iter::repeat(None))).map(|(&(d, v), t)| [d, v, t.map_or(f64::NAN, |x| x.1)]).collect();
    let season_month = storm_core::acoustic::propagation_month(month);
    let layer = storm_core::acoustic::sonic_layer_depth(&o.profile(Field::SoundSpeed, season_month, lat, lon));
    Ok(OceanProfile { month, season_month, layer, points })
}

#[derive(serde::Serialize)]
pub struct TerrainInfo {
    /// False when the geographic folder has no land grids.
    ok: bool,
    /// Ground elevation (m): bare earth where FABDEM covers the point, else the surface relief.
    elevation: f64,
    /// Whether `elevation` is bare earth (FABDEM) rather than the surface relief (Copernicus).
    bare: bool,
    /// Surface relief (m): tree tops and roofs (Copernicus DSM).
    surface: f64,
    /// WorldCover class key and its French name.
    cover: String,
    cover_name: String,
    /// Typical obstacle height (m) of the cover, used by ground-level lines of sight.
    obstacle: f64,
    /// Steepest grade (%) and the direction it faces downhill (degrees from north).
    slope: f64,
    aspect: f64,
    /// Share (%) of road speed kept across country, tracked and wheeled (cover and slope, uphill
    /// on the steepest grade); 0 = impassable.
    going_tracked: f64,
    going_wheeled: f64,
    /// Nearest road within 500 m, when the network is loaded.
    road: Option<RoadInfo>,
}

#[derive(serde::Serialize)]
pub struct RoadInfo {
    class: String,
    distance: f64,
    bridge: bool,
    /// Bridge load limit (t), none for main roads.
    limit_t: Option<f64>,
    destroyed: bool,
}

fn cover_key(c: storm_core::ground::Cover) -> (&'static str, &'static str) {
    use storm_core::ground::Cover::*;
    match c {
        Unknown => ("unknown", "cover.unknown"), Tree => ("tree", "cover.tree"), Shrub => ("shrub", "cover.shrub"),
        Grass => ("grass", "cover.grass"), Crop => ("crop", "cover.crop"), Built => ("built", "cover.built"),
        Bare => ("bare", "cover.bare"), Snow => ("snow", "cover.snow"), Water => ("water", "cover.water"),
        Wetland => ("wetland", "cover.wetland"), Mangrove => ("mangrove", "cover.mangrove"), Moss => ("moss", "cover.moss"),
    }
}

fn road_name(c: storm_core::roads::RoadClass) -> &'static str {
    use storm_core::roads::RoadClass::*;
    match c {
        Motorway => "road.motorway", Trunk => "road.trunk", Primary => "road.primary", Secondary => "road.secondary",
        Tertiary => "road.tertiary", Minor => "road.minor", Track => "road.track",
    }
}

/// Ground at a point (degrees): elevation, cover, slope, going and nearest road (right click on land).
#[tauri::command(async)]
pub fn terrain_info(sim: tauri::State<'_, Sim>, lat: f64, lon: f64) -> Result<TerrainInfo, String> {
    let broken = if sim.roads.is_some() { sim.inspect(|e| e.broken_bridges().clone()).unwrap_or_default() } else { Default::default() };
    Ok(terrain_at(sim.land.as_deref(), sim.roads.as_deref(), &broken, lat, lon))
}

/// Profile point of the line-of-sight tool: distance, ground, ground plus cover, Earth's bulge
/// and straight line (m).
#[derive(serde::Serialize)]
pub struct SightSample { d: f64, ground: f64, top: f64, bulge: f64, line: f64 }

#[derive(serde::Serialize)]
pub struct SightLineView {
    /// False when the geographic folder holds no engine grids: flat sea-level earth, curvature only.
    land: bool,
    visible: bool,
    distance: f64,
    eye_alt: f64,
    target_alt: f64,
    /// First point that stops the view: [lon, lat], distance (m), height (m), ground or cover.
    block: Option<SightBlock>,
    samples: Vec<SightSample>,
}

#[derive(serde::Serialize)]
pub struct SightBlock { lon: f64, lat: f64, d: f64, height: f64, terrain: bool }

#[derive(serde::Serialize)]
pub struct ViewshedView {
    land: bool,
    eye_alt: f64,
    radius: f64,
    /// Seen areas as quadrilaterals of [lon, lat] corners.
    cells: Vec<[[f64; 2]; 4]>,
    seen_share: f64,
}

/// Heights of the tool: eye above its ground (2 m by default), or at `eye_msl` metres above sea
/// level (an aircraft); target point above its ground (2 m by default).
fn sight_params(land: &dyn storm_core::ground::Land, lat: f64, lon: f64, eye: Option<f64>, eye_msl: Option<f64>, target: Option<f64>) -> storm_geo::sight::SightParams {
    let h = |v: Option<f64>, d: f64| v.filter(|x| x.is_finite()).unwrap_or(d).clamp(0.0, 30_000.0);
    let eye = match eye_msl.filter(|x| x.is_finite()) {
        Some(msl) => (msl - land.elevation(lat * DEG, lon * DEG).max(0.0)).clamp(0.0, 30_000.0),
        None => h(eye, 2.0),
    };
    storm_geo::sight::SightParams { eye, target: h(target, 2.0), ..Default::default() }
}

/// Line-of-sight tool (F-13): line between two points (degrees) over the relief and the land
/// cover, with its profile. Reads the land data only, off the engine thread: the simulation
/// state is untouched.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn sight_line(sim: tauri::State<'_, Sim>, lat1: f64, lon1: f64, lat2: f64, lon2: f64, eye: Option<f64>, eye_msl: Option<f64>, target: Option<f64>) -> Result<SightLineView, String> {
    let flat = storm_core::ground::Flat;
    let land: &dyn storm_core::ground::Land = match sim.land.as_deref() { Some(l) => l, None => &flat };
    let r = storm_geo::sight::sight_line(land, lat1, lon1, lat2, lon2, sight_params(land, lat1, lon1, eye, eye_msl, target));
    Ok(SightLineView {
        land: sim.land.is_some(), visible: r.visible, distance: r.distance, eye_alt: r.eye_alt, target_alt: r.target_alt,
        block: r.obstruction.map(|o| SightBlock { lon: o.lon, lat: o.lat, d: o.d, height: o.height, terrain: o.terrain }),
        samples: r.samples.into_iter().map(|s| SightSample { d: s.d, ground: s.ground, top: s.top, bulge: s.bulge, line: s.line }).collect(),
    })
}

/// Line-of-sight tool (F-13): area seen from a point (degrees) out to `radius` metres (10 km by
/// default, 50 km at most), over `rays` rays (360 by default). Off the engine thread.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn sight_fan(sim: tauri::State<'_, Sim>, lat: f64, lon: f64, radius: Option<f64>, rays: Option<usize>, eye: Option<f64>, eye_msl: Option<f64>, target: Option<f64>) -> Result<ViewshedView, String> {
    let flat = storm_core::ground::Flat;
    let land: &dyn storm_core::ground::Land = match sim.land.as_deref() { Some(l) => l, None => &flat };
    let radius = radius.filter(|r| r.is_finite()).unwrap_or(10_000.0).clamp(500.0, 50_000.0);
    let v = storm_geo::sight::viewshed(land, lat, lon, radius, rays.unwrap_or(360), sight_params(land, lat, lon, eye, eye_msl, target));
    Ok(ViewshedView { land: sim.land.is_some(), eye_alt: v.eye_alt, radius: v.radius, cells: v.cells, seen_share: v.seen_share })
}

fn terrain_at(land: Option<&storm_geo::land::GeoLand>, roads: Option<&storm_core::roads::RoadNet>,
              broken: &std::collections::BTreeSet<u32>, lat: f64, lon: f64) -> TerrainInfo {
    use storm_core::ground::{slope_factor, Cover};
    let Some(land) = land else {
        return TerrainInfo { ok: false, elevation: 0.0, bare: false, surface: 0.0, cover: "unknown".into(), cover_name: t("cover.unknown", &[]),
            obstacle: 0.0, slope: 0.0, aspect: 0.0, going_tracked: 0.0, going_wheeled: 0.0, road: None };
    };
    let bare = land.bare_only(lat, lon);
    let elevation = land.bare_height(lat, lon);
    let surface = land.surface().height(lat, lon);
    let cover = land.cover_at(lat, lon);
    let (key, name) = cover_key(cover);
    // Grade by central differences over about 30 m each way (1″ of latitude).
    let (dlat, dlon) = (1.0 / 3600.0, 1.0 / (3600.0 * storm_core::math::cos(lat * DEG)));
    let dy = 2.0 * dlat * DEG * storm_core::math::R_EARTH;
    let dx = 2.0 * dlon * DEG * storm_core::math::R_EARTH * storm_core::math::cos(lat * DEG);
    let gn = (land.bare_height(lat + dlat, lon) - land.bare_height(lat - dlat, lon)) / dy;
    let ge = (land.bare_height(lat, lon + dlon) - land.bare_height(lat, lon - dlon)) / dx;
    let grade = storm_core::math::sqrt(gn * gn + ge * ge);
    let aspect = if grade > 1e-6 { (storm_core::math::atan2(-ge, -gn) / DEG).rem_euclid(360.0) } else { 0.0 };
    let going = |tracked: bool| if cover == Cover::Unknown { 0.0 } else { 100.0 * cover.factor(tracked) * slope_factor(grade, tracked) };
    let road = match roads {
        Some(net) => {
            let (la, lo) = (lat * DEG, lon * DEG);
            net.nearest_section(la, lo, 500.0).map(|(s, d)| {
                let sec = net.data.sections[s as usize];
                RoadInfo { class: t(road_name(sec.class), &[]), distance: d, bridge: sec.bridge,
                           limit_t: if sec.bridge { sec.class.bridge_limit().map(|kg| kg / 1000.0) } else { None },
                           destroyed: broken.contains(&s) }
            })
        }
        None => None,
    };
    TerrainInfo { ok: true, elevation, bare: bare.is_some(), surface, cover: key.into(), cover_name: t(name, &[]),
        obstacle: cover.obstacle_height(), slope: 100.0 * grade, aspect, going_tracked: going(true), going_wheeled: going(false), road }
}

#[cfg(test)]
mod tests {
    use super::*;
    use storm_core::engine::UnitSpec;

    #[test]
    fn terrain_at_a_point() {
        // Only with the theatre's land grids (STORM_GEO); skipped otherwise.
        let Some(root) = std::env::var_os("STORM_GEO") else { return };
        let Ok(land) = storm_geo::land::GeoLand::open(&root, 64) else { return };
        let roads = storm_geo::roads::load(std::path::Path::new(&root).join("roads").join("roads.bin")).ok().map(storm_core::roads::RoadNet::new);
        for (la, lo) in [(54.71, 20.51), (54.62, 20.15), (54.47, 20.95), (54.93, 20.25), (54.25, 20.75)] {
            let t = terrain_at(Some(&land), roads.as_ref(), &Default::default(), la, lo);
            eprintln!("{la} {lo}: {} m ({}), surface {} m, {}, pente {:.1} %, chenillés {:.0} %, roues {:.0} %, route {:?}", t.elevation, t.bare, t.surface, t.cover_name, t.slope, t.going_tracked, t.going_wheeled, t.road.as_ref().map(|r| (&r.class, r.distance.round(), r.bridge, r.limit_t)));
        }
        let t = terrain_at(Some(&land), roads.as_ref(), &Default::default(), 54.35, 20.6);
        eprintln!("{} m ({}), surface {} m, {} ({} m), pente {:.1} % vers {:.0}°, chenillés {:.0} %, roues {:.0} %, route {:?}", t.elevation, t.bare, t.surface, t.cover_name, t.obstacle, t.slope, t.aspect, t.going_tracked, t.going_wheeled, t.road.as_ref().map(|r| (&r.class, r.distance, r.bridge)));
        assert!(t.ok && t.elevation > -10.0 && t.elevation < 400.0);
        assert!(t.going_tracked >= t.going_wheeled || t.cover == "built");
        let none = terrain_at(None, None, &Default::default(), 54.35, 20.6);
        assert!(!none.ok);
    }

    /// Point 27.62: the bases of a scenario for the map and their cards: stock and aircraft in
    /// Ares mode; the player does not see a base held by the other side alone, nor its aircraft.
    #[test]
    fn bases_for_the_map() {
        let base = Base::from_bytes(BASE_OSINT).expect("built-in base");
        let l = storm_scenario::file::load(include_str!("../../../data/scenarios/tempete-baltique.toml"), &base).expect("scenario");
        let all = bases_view(&l.engine, &base, &l.names, true);
        let ch = all.iter().find(|b| b.name == "Chkalovsk").expect("Chkalovsk");
        assert!(ch.stock.iter().any(|s| s.count == 120), "{:?}", ch.stock.iter().map(|s| (&s.name, s.count)).collect::<Vec<_>>());
        assert!((ch.lat - 54.766).abs() < 1e-6);
        let seen = bases_view(&l.engine, &base, &l.names, false);
        assert!(seen.len() <= all.len());
        for b in &seen { assert!(b.aircraft.iter().all(|a| a.side == PLAYER_SIDE), "{}", b.name); }
        if ch.side == Some(1 - PLAYER_SIDE) { assert!(!seen.iter().any(|b| b.name == "Chkalovsk")); }
    }

    /// Lot M28 (point 3.10): the drawing profile of the FREMM Aquitaine from the built-in base and
    /// the engine: published dimensions and draught, its NH90 and hangar, 32 cells (16 Aster 15,
    /// 16 MdCN), 8 Exocet, the 76 mm at the bow, hull sonar and towed array, one mast amidships.
    #[test]
    fn hull_profile_of_a_frigate() {
        let base = Base::from_bytes(BASE_OSINT).expect("built-in base");
        let l = storm_scenario::file::load(include_str!("../../../data/scenarios/groupe-aeronaval.toml"), &base).expect("scenario");
        let id = UnitId(*l.names.iter().find(|(_, n)| n.as_str() == "Aquitaine").unwrap().0);
        let h = hull_profile(&l.engine, &base, id).expect("a ship");
        assert_eq!((h.length, h.beam, h.draught), (142.0, 20.0, 7.6));
        assert_eq!((h.helicopters, h.hangar, h.cells, h.canisters), (1, true, 32, 8));
        assert!(h.gun_bow && !h.gun_stern && h.bow_sonar && h.towed_array, "{h:?}");
        assert_eq!(h.radar_slices, vec![storm_data::SLICE_CENTRE]);
        // Off the sea: none.
        let air = UnitId(*l.names.iter().find(|(_, n)| n.as_str() == "Hawkeye").unwrap().0);
        assert!(hull_profile(&l.engine, &base, air).is_none());
    }

    /// Lot M15 (point 3.10): every ski-jump ship is in the built-in base, drawn as a carrier or an
    /// amphibious ship with a flight deck; the other carriers have none.
    #[test]
    fn ski_jump_ships() {
        let base = Base::from_bytes(BASE_OSINT).expect("built-in base");
        for k in SKI_JUMP_SHIPS {
            let p = base.platforms.iter().find(|p| p.key.rsplit(':').next() == Some(k)).unwrap_or_else(|| panic!("{k} not in the base"));
            let deck = base.physics.get(&p.key).and_then(|x| x.flight_deck.as_ref()).map(|d| &d.value);
            assert!(matches!(storm_data::app6::hull_kind(p, deck), "carrier" | "lhd"), "{k}");
            assert!(ski_jump(&p.key));
        }
        assert!(!ski_jump("dbs:surface:charles-de-gaulle") && !ski_jump("dbs:surface:mistral-lhd"));
    }

    /// Lot M15 (point 24.36): an aircraft whose flight model stores a battery (no mass per unit of
    /// store) is electric, its reserve in joules; the same model burning fuel is not.
    #[test]
    fn electric_aircraft() {
        let base = Base::from_bytes(BASE_OSINT).expect("built-in base");
        let p = base.platforms.iter().find(|p| p.key == "dbs:aircraft:rafale-m").expect("Rafale M");
        let fuel = storm_scenario::models::air_model_with(p, base.physics.get(&p.key)).expect("flight model");
        let battery = storm_core::flight::AirModel { store_mass: 0.0, ..fuel.clone() };
        let mut e = Engine::new(1);
        for (i, m) in [(1u32, fuel), (2, battery)] {
            let k = e.add_air_model(m);
            e.spawn(UnitSpec { id: UnitId(i), side: 0, platform: 0, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: 300.0, hdg: 0.0, max_speed: 100.0, motion: Motion::Air(k), spd: 50.0, fuel: 1000.0, home: None }).unwrap();
        }
        let u = |i| e.unit(UnitId(i)).unwrap();
        assert!(!electric(&e, &u(1)) && electric(&e, &u(2)));
    }

    #[test]
    fn months() {
        assert_eq!(month_of(1_802_703_600.0), 2);       // 2027-02-15T15:00:00Z
        assert_eq!(month_of(0.0), 1);
        assert_eq!(month_of(1_798_761_599.0), 12);      // 2026-12-31T23:59:59Z
    }

    #[test]
    fn demo_scenario_loads() {
        let base = Base::load(std::path::Path::new(&std::env::var("STORM_BASE").unwrap_or_default()));
        if let Ok(b) = base { let s = scenario(&b).unwrap(); assert!(s.engine.unit_count() > 20 && !s.title.is_empty() && !s.names.is_empty()); }
    }

    #[test]
    fn frame_layout() {
        let mut e = Engine::new(1);
        for i in 1..=3u32 {
            e.spawn(UnitSpec { id: UnitId(i), side: (i % 2) as u8, platform: 0, lat: 55.0 * DEG, lon: (20.0 + f64::from(i)) * DEG, alt: 100.0, hdg: 0.0, max_speed: 10.0, motion: storm_core::engine::Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
        }
        let b = encode(&e, 7, true, 3, false, 1.5, 42, 0.25, true);
        assert_eq!(b.len(), HEADER_BYTES + 3 * UNIT_BYTES + 4 + 4 + 4);
        assert_eq!(&b[..4], b"STRM");
        assert_eq!(u32::from_le_bytes(b[8..12].try_into().unwrap()), 7);
        assert_eq!(b[20], 1);
        assert_eq!(b[21], 3);
        assert_eq!(u32::from_le_bytes(b[28..32].try_into().unwrap()), 42);
        assert_eq!(u32::from_le_bytes(b[36..40].try_into().unwrap()), 3);
        let u = &b[HEADER_BYTES + UNIT_BYTES..HEADER_BYTES + 2 * UNIT_BYTES];
        assert_eq!(u32::from_le_bytes(u[0..4].try_into().unwrap()), 2);
        assert!((f32::from_le_bytes(u[12..16].try_into().unwrap()) - 22.0).abs() < 1e-5);
    }
}

#[cfg(test)]
mod strike_tests {
    use super::*;

    /// Series 1: a ship's Tomahawk and an aircraft of one coordination group with a chosen time on
    /// target: the Missions window sees the group's time and the launcher, the journal tells the
    /// launch and the arrival time, the Plan window has both rows and no conflict.
    #[test]
    fn missions_window_journal_and_plan_of_a_coordinated_strike() {
        let txt = "[scenario]\nname = \"plan\"\nstart = \"2027-06-15T12:00:00Z\"\nseed = 3\n\n\
            [[base]]\nname = \"Khrabrovo\"\nlat = 54.89\nlon = 20.59\nelevation_m = 50\n\n\
            [[unit]]\nname = \"Near\"\nplatform = \"dbs:aircraft:su-24m\"\nside = \"blue\"\nbase = \"Khrabrovo\"\nstores = [{ weapon = \"dbs:munition:storm-shadow\", count = 2 }]\n\n\
            [[unit]]\nname = \"PC\"\nplatform = \"dbs:facility:command-bunker\"\nside = \"red\"\nlat = 55.0\nlon = 18.5\n\n\
            [[unit]]\nname = \"Dewey\"\nplatform = \"dbs:surface:arleigh-burke-iia\"\nside = \"blue\"\nlat = 56.0\nlon = 13.0\nstores = [{ weapon = \"dbs:munition:tomahawk-block-4\", count = 2 }]\n\n\
            [[planned_target]]\nside = \"blue\"\nunits = [\"PC\"]\n\n\
            [[mission]]\nside = \"blue\"\nname = \"Air\"\nkind = \"frappe\"\ndomains = [\"terre\"]\nzone = { lat = 55.0, lon = 18.5, radius_km = 5 }\nunits = [\"Near\"]\nalt = 3000\ncoord = \"alpha\"\nflight_size = 1\n\n\
            [[mission]]\nside = \"blue\"\nname = \"Sea\"\nkind = \"frappe\"\ndomains = [\"terre\"]\nzone = { lat = 55.0, lon = 18.5, radius_km = 5 }\nunits = [\"Dewey\"]\ncoord = \"alpha\"\n\n\
            [[coord_group]]\nside = \"blue\"\nname = \"alpha\"\ntot_min = 70\n";
        let base = storm_data::Base::from_bytes(BASE_OSINT).expect("built-in base");
        let l = storm_scenario::file::load(txt, &base).unwrap();
        let names = l.names.clone();
        let mut e = l.engine;
        e.run_until(storm_core::time::Tick(50 * 6000));
        let sea = *e.missions().iter().find(|(_, m)| m.name == "Sea").unwrap().0;
        let m = e.missions().get(&sea).unwrap().clone();
        let sched = e.strike_schedule(sea);
        let v = strike_view(&e, &m, sched.as_ref());
        assert_eq!((v.group_tot, v.tot_force, v.tot_chosen), (Some(70 * 6000), Some(70 * 6000), true));
        let dewey = *names.iter().find(|(_, n)| n.as_str() == "Dewey").unwrap().0;
        assert!(e.is_strike_launcher(UnitId(dewey), strike_domains(&m.kind)));
        let lines = strike_lines(&e, &names, Some(PLAYER_SIDE));
        let fired = lines.iter().find(|l| l.kind == "tir").expect("launch in the journal");
        assert!(fired.text.contains("Dewey") && fired.text.contains("Z"), "{}", fired.text);
        let p = schedule_view(&e, &names, false);
        assert_eq!(p.missions.len(), 2);
        let s = p.missions.iter().find(|x| x.id == sea).unwrap();
        assert_eq!(s.launches.len(), 1);
        assert!(s.launches[0].fired && s.launches[0].arrive.is_some_and(|a| a.abs_diff(70 * 6000) < 9000), "{:?}", s.launches[0].arrive);
        let air = p.missions.iter().find(|x| x.name == "Air").unwrap();
        assert_eq!(air.flights.len(), 1);
        assert!(air.flights[0].arrive.is_some() && p.conflicts.is_empty());
    }
}

#[cfg(test)]
mod builtin_tests {
    /// The base built into the executable loads, and every built-in scenario builds on it (lot P10.8).
    #[test]
    fn built_in_base_runs_every_built_in_scenario() {
        let base = storm_data::Base::from_bytes(super::BASE_OSINT).expect("built-in base");
        for (id, _) in super::BUILTIN {
            assert!(super::build_scenario(&base, id, true, true, None).is_ok(), "{id}");
        }
    }
}
