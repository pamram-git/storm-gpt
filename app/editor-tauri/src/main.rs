// STORM Editor (lot P18): the dedicated scenario builder. One window: map in the centre, catalogue
// and order of battle on the left, inspector on the right, timeline at the bottom. The editor's
// logic is shared with STORM's in-game editor (`storm_app_common::editor`); this file only gives
// it the base, English words, the native file dialogs and STORM's launch for « Play in STORM ».
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod play;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use storm_app_common::editor::{self as ed, Checked, EditorDoc, Found, LoadoutChoice, Reach, Saved, StoreChoice, TreeLine, Trial};
use storm_app_common::names::Table;
use storm_data::Base;
use storm_scenario::i18n::{self, Lang};

/// The editor's state: the equipment base (loaded on a thread at start) and its English names.
#[derive(Default)]
struct Editor {
    base: OnceLock<(Arc<Base>, Table)>,
    /// Why the base did not load, if it did not.
    error: Mutex<Option<String>>,
    /// Name of the base in use (file, or the one built in).
    shown: Mutex<String>,
}

impl Editor {
    fn get(&self) -> Result<&(Arc<Base>, Table), String> {
        self.base.get().ok_or_else(|| self.error.lock().ok().and_then(|e| e.clone()).unwrap_or_else(|| "equipment base loading".into()))
    }
}

/// English words: the interface of STORM Editor is in English (decision of P, 13/12/2026).
struct En<'a>(&'a Table);
impl storm_app_common::Words for En<'_> {
    fn name(&self, s: &str) -> String { storm_app_common::names::lookup(self.0, s, "en") }
    fn text(&self, key: &str, args: &[&str]) -> String { i18n::tr(Lang::En, key, args) }
}
/// English words before the base is there (texts only).
struct EnTexts;
impl storm_app_common::Words for EnTexts {
    fn name(&self, s: &str) -> String { s.to_string() }
    fn text(&self, key: &str, args: &[&str]) -> String { i18n::tr(Lang::En, key, args) }
}

type St<'a> = tauri::State<'a, Editor>;

// ---- Start and texts --------------------------------------------------------------------------

#[derive(serde::Serialize)]
struct Status { ready: bool, error: Option<String>, base: String, version: String, platforms: usize,
    /// A scenario file given on the command line (`storm-editor <file>`), opened at start.
    open: Option<String> }

#[tauri::command]
fn editor_status(st: St<'_>) -> Status {
    // Made absolute against the folder it was started from (a relative path would no longer be
    // found once « Play in STORM » starts STORM in its own folder).
    let open = std::env::args().skip(1).find(|a| !a.starts_with("--") && a.to_lowercase().ends_with(".toml"))
        .map(|a| std::path::absolute(&a).map_or(a, |p| p.display().to_string()));
    Status {
        ready: st.base.get().is_some(),
        error: st.error.lock().ok().and_then(|e| e.clone()),
        base: st.shown.lock().map(|s| s.clone()).unwrap_or_default(),
        version: storm_core::version_string(),
        platforms: st.base.get().map_or(0, |b| b.0.platforms.len()),
        open,
    }
}

#[derive(serde::Serialize)]
struct Dict { lang: &'static str, dict: &'static std::collections::BTreeMap<String, String> }

/// The English dictionary of STORM (data/i18n/en.toml): the shared modules use the same keys.
#[tauri::command]
fn ui_dict() -> Dict { Dict { lang: "en", dict: i18n::dict(Lang::En) } }

/// Messages of the page, warnings and errors only, to the standard error output.
#[tauri::command]
fn ui_log(level: String, window: String, text: String) { if level != "info" { eprintln!("[{level}] {window}: {text}"); } }

/// The map search box (P, 14/12/2026): places of the installed map packs, units and bases of the
/// scenario (sent by the page), coordinates. Names in English.
#[tauri::command(async)]
fn map_search(st: St<'_>, query: String, items: Vec<storm_app_common::mapsearch::Item>) -> storm_app_common::mapsearch::Answer {
    let base = st.get().ok().map(|(b, _)| b.clone());
    storm_app_common::mapsearch::answer(&storm_app_common::geo::root(), &query, items, "en", base.as_deref())
}

/// The nearest town or airfield within `max_km` (a new air base is named after it).
#[tauri::command(async)]
fn map_nearest(lat: f64, lon: f64, max_km: f64) -> Option<String> {
    storm_app_common::mapsearch::nearest(&storm_app_common::geo::root(), lat, lon, max_km)
}

#[tauri::command]
fn geo_info() -> storm_app_common::geo::GeoInfo { storm_app_common::geo::info(&storm_app_common::geo::root()) }

#[tauri::command(async)]
fn platform_image(key: String) -> Option<storm_app_common::images::PlatformImage> {
    storm_app_common::images::find(&storm_app_common::images::root(), &key)
}

#[tauri::command]
fn open_source(url: String) -> Result<(), String> { storm_app_common::images::open_commons(&url) }

// ---- Scenario files ---------------------------------------------------------------------------

/// A scenario as the editor opens it, with the editor's own data kept beside it (`.editor.json`).
#[derive(serde::Serialize)]
struct Opened { doc: EditorDoc, side: Option<serde_json::Value> }

#[tauri::command(async)]
fn editor_new(st: St<'_>) -> Result<EditorDoc, String> {
    let mut doc = match st.base.get() { Some((_, t)) => ed::open(None, &En(t), None), None => ed::open(None, &EnTexts, None) }?;
    doc.file = "new-scenario.toml".into();
    Ok(doc)
}

/// The scenarios built into STORM, as starting points: id and name.
#[tauri::command(async)]
fn editor_builtins() -> Vec<(String, String)> {
    storm_app_common::BUILTIN.iter().filter_map(|(id, text)| Some((id.to_string(), storm_scenario::file::parse(text).ok()?.scenario.name))).collect()
}

/// A built-in scenario as a new one (saved under a new name).
#[tauri::command(async)]
fn editor_open_builtin(id: String) -> Result<EditorDoc, String> { ed::open(Some(&id), &EnTexts, None) }

/// Opens a scenario file (path given), with the editor's data beside it.
#[tauri::command(async)]
fn editor_open_path(path: String) -> Result<Opened, String> {
    let p = PathBuf::from(&path);
    if !p.is_file() { return Err(format!("{path}: no such file")); }
    let doc = ed::open(Some(&path), &EnTexts, None)?;
    Ok(Opened { doc, side: ed::side_read(&p) })
}

/// Native file dialog, as STORM's folder picker (paths_pick): built on the main thread (required
/// on macOS, and the GTK dialog needs the running main loop), awaited on another thread; None when
/// cancelled. `save`: the name proposed for a new file.
fn file_dialog(app: &tauri::AppHandle, window: tauri::WebviewWindow, title: &'static str, dir: PathBuf, save: Option<String>) -> Option<PathBuf> {
    type Pick = std::pin::Pin<Box<dyn std::future::Future<Output = Option<rfd::FileHandle>> + Send>>;
    let (tx, rx) = std::sync::mpsc::channel();
    let posted = app.run_on_main_thread(move || {
        let d = rfd::AsyncFileDialog::new().set_title(title).set_parent(&window).add_filter("STORM scenario", &["toml"]).set_directory(dir);
        let pick: Pick = match save { Some(name) => Box::pin(d.set_file_name(name).save_file()), None => Box::pin(d.pick_file()) };
        std::thread::spawn(move || { let _ = tx.send(tauri::async_runtime::block_on(pick).map(|h| h.path().to_path_buf())); });
    });
    if posted.is_err() { return None; }
    rx.recv().ok().flatten()
}

fn start_dir(current: Option<&str>) -> PathBuf {
    current.map(PathBuf::from).and_then(|p| p.parent().map(Path::to_path_buf)).filter(|d| d.is_dir())
        .unwrap_or_else(storm_app_common::paths::scenarios_dir)
}

/// « Open… »: the native file dialog, then the file. None when cancelled.
#[tauri::command(async)]
fn editor_open_file(app: tauri::AppHandle, window: tauri::WebviewWindow, current: Option<String>) -> Result<Option<Opened>, String> {
    let dir = start_dir(current.as_deref());
    let picked = file_dialog(&app, window, "Open a STORM scenario", dir, None);
    match picked { Some(p) => editor_open_path(p.display().to_string()).map(Some), None => Ok(None) }
}

/// Saves the scenario at `path` (TOML read by STORM) and the editor's data beside it.
#[tauri::command(async)]
fn editor_save_path(st: St<'_>, data: serde_json::Value, path: String, side: Option<serde_json::Value>) -> Result<Saved, String> {
    let (base, _) = st.get()?;
    let p = PathBuf::from(&path);
    if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("toml")) { return Err(format!("{path}: not a .toml file")); }
    let saved = ed::save_to(base, data, &p)?;
    if let Some(s) = side { ed::side_write(&p, &s)?; }
    Ok(saved)
}

/// « Save as… »: the native save dialog (in the scenarios folder by default), then the file.
#[tauri::command(async)]
fn editor_save_as(app: tauri::AppHandle, window: tauri::WebviewWindow, st: St<'_>, data: serde_json::Value, file: String, current: Option<String>,
                  side: Option<serde_json::Value>) -> Result<Option<Saved>, String> {
    let dir = start_dir(current.as_deref());
    let name = ed::safe_file_name(&file)?;
    let _ = std::fs::create_dir_all(&dir);
    let picked = file_dialog(&app, window, "Save the STORM scenario", dir, Some(name));
    let Some(mut p) = picked else { return Ok(None) };
    if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("toml")) { p.set_extension("toml"); }
    editor_save_path(st, data, p.display().to_string(), side).map(Some)
}

// ---- The base and the checks (same commands as STORM's in-game editor) -------------------------

#[tauri::command(async)]
fn editor_search(st: St<'_>, what: String, query: String, domain: Option<String>, nation: Option<String>, limit: Option<usize>) -> Result<Vec<Found>, String> {
    let (b, t) = st.get()?;
    Ok(ed::search(b, &En(t), &what, &query, domain.as_deref(), nation.as_deref(), limit))
}
#[tauri::command(async)]
fn editor_nations(st: St<'_>) -> Result<Vec<(String, usize)>, String> { Ok(ed::nations(&st.get()?.0)) }
#[tauri::command(async)]
fn editor_hulls(st: St<'_>, platform: String) -> Result<Vec<storm_data::Hull>, String> { Ok(ed::hulls(&st.get()?.0, &platform)) }
#[tauri::command(async)]
fn editor_stores(st: St<'_>, platform: String) -> Result<Vec<StoreChoice>, String> { let (b, t) = st.get()?; Ok(ed::stores(b, &En(t), &platform)) }
#[tauri::command(async)]
fn editor_loadouts(st: St<'_>, platform: String) -> Result<Vec<LoadoutChoice>, String> { let (b, t) = st.get()?; Ok(ed::loadouts(b, &En(t), &platform)) }
#[tauri::command(async)]
fn editor_platform_nations(st: St<'_>, platform: String) -> Result<Vec<String>, String> { Ok(ed::platform_nations(&st.get()?.0, &platform)) }
#[tauri::command(async)]
fn editor_platform_info(st: St<'_>, platform: String) -> Result<ed::PlatformInfo, String> { ed::platform_info(&st.get()?.0, &platform) }
/// Lot P18.3: what a mission takes, by the engine's and the AI's rules.
#[tauri::command(async)]
fn editor_mission_need(st: St<'_>, data: serde_json::Value, name: String, side: u8, wanted: Option<u32>) -> Result<storm_app_common::missions::MissionNeed, String> {
    Ok(storm_app_common::missions::mission_need(&st.get()?.0, data, &name, side, wanted))
}
/// Lot P18.4: the point under the Sun at a start time (night shading of the map).
#[tauri::command]
fn editor_sun(start: String) -> Result<[f64; 2], String> { storm_app_common::missions::subsolar(&start) }
/// Lot P18.4: the countries of each side by default (geopolitics territories).
#[tauri::command(async)]
fn editor_side_countries(st: St<'_>, data: serde_json::Value) -> Result<[Vec<String>; 2], String> { storm_app_common::missions::side_countries(&st.get()?.0, data) }
#[tauri::command(async)]
fn editor_unit_nations(st: St<'_>, data: serde_json::Value) -> Result<std::collections::BTreeMap<String, String>, String> { ed::unit_nations(&st.get()?.0, data) }
#[tauri::command(async)]
fn editor_formation_tree(st: St<'_>, key: String) -> Result<Vec<TreeLine>, String> { let (b, t) = st.get()?; Ok(ed::formation_lines(b, &En(t), &key, 0)) }
#[tauri::command(async)]
fn editor_check(st: St<'_>, data: serde_json::Value) -> Result<Checked, String> { Ok(ed::checked_with(&st.get()?.0, data)?.1) }
#[tauri::command(async)]
fn editor_ranges(st: St<'_>, platform: String) -> Result<Reach, String> { ed::reach(&st.get()?.0, &platform) }
#[tauri::command(async)]
fn editor_section_toml(key: String, value: serde_json::Value) -> Result<String, String> { ed::section_text(&key, value) }
#[tauri::command(async)]
fn editor_section_parse(key: String, text: String) -> Result<serde_json::Value, String> { ed::section_value(&key, &text) }
#[tauri::command(async)]
fn editor_templates() -> Result<Vec<serde_json::Value>, String> { ed::templates() }
#[tauri::command(async)]
fn editor_templates_save(list: Vec<serde_json::Value>) -> Result<String, String> { ed::templates_save(list) }

/// Ten minutes (or `minutes`) of the scenario, without the theatre's land, roads and ocean (STORM
/// loads those; the editor does not): « Play in STORM » for the real thing.
#[tauri::command(async)]
fn editor_trial(st: St<'_>, data: serde_json::Value, minutes: Option<f64>, runs: Option<u32>, ai_player: Option<bool>,
                ai_doctrine: Option<String>, ai_profile: Option<String>) -> Result<Trial, String> {
    let base = st.get()?.0.clone();
    let ai = ai_player.unwrap_or(false).then(|| ed::player_ai(ai_doctrine.as_deref(), ai_profile.as_deref()));
    ed::trials(&base, data, minutes, runs.unwrap_or(1), ai, &|_| {})
}

/// Lot P18.2: loadout templates of the file shared with STORM's in-game editor (`Documents/STORM/gabarits-emports.toml`).
#[tauri::command(async)]
fn loadout_templates() -> Result<storm_app_common::loadouts::Templates, String> { storm_app_common::loadouts::templates() }

/// Lot P18.2: adds or replaces a loadout template in the shared file.
#[tauri::command(async)]
fn loadout_templates_save(template: storm_app_common::loadouts::LoadoutTemplate) -> Result<storm_app_common::loadouts::Templates, String> { storm_app_common::loadouts::save(template) }

/// Lot P18.2: removes a loadout template from the shared file.
#[tauri::command(async)]
fn loadout_templates_remove(platform: String, name: String) -> Result<storm_app_common::loadouts::Templates, String> { storm_app_common::loadouts::remove(&platform, &name) }

fn load_base(st: &Editor) {
    let path = storm_app_common::paths::base_file();
    let shown = path.as_ref().map_or_else(|| "built-in reconstructed base".to_string(), |p| p.display().to_string());
    if let Ok(mut s) = st.shown.lock() { *s = shown.clone(); }
    match path.as_ref().map_or_else(|| Base::from_bytes(storm_app_common::BASE_OSINT), |p| Base::load(p)) {
        Ok(b) => { let t = storm_app_common::names::base_table(&b); let _ = st.base.set((Arc::new(b), t)); }
        Err(e) => { if let Ok(mut x) = st.error.lock() { *x = Some(format!("equipment base {shown}: {e}")); } }
    }
}

// generate_context! expands to a HashMap: the engine rule does not apply to the shell.
#[allow(clippy::disallowed_types)]
fn main() {
    storm_ai::install();
    tauri::Builder::default()
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .manage(Editor::default())
        .manage(play::Playing::default())
        .setup(|app| {
            let h = tauri::Manager::app_handle(app).clone();
            std::thread::Builder::new().name("storm-editor-base".into()).spawn(move || {
                let st = tauri::Manager::state::<Editor>(&h);
                load_base(&st);
                let _ = tauri::Emitter::emit(&h, "editor_ready", ());
            })?;
            Ok(())
        })
        .register_asynchronous_uri_scheme_protocol("storm", move |_ctx, request, responder| {
            let root = storm_app_common::geo::root();
            std::thread::spawn(move || responder.respond(storm_app_common::geo::serve(&root, &request)));
        })
        .register_asynchronous_uri_scheme_protocol("stormimg", move |_ctx, request, responder| {
            std::thread::spawn(move || responder.respond(storm_app_common::images::serve(&storm_app_common::images::root(), &request)));
        })
        .invoke_handler(tauri::generate_handler![editor_status, ui_dict, ui_log, geo_info, map_search, map_nearest, platform_image, open_source,
            editor_new, editor_builtins, editor_open_builtin, editor_open_path, editor_open_file, editor_save_path, editor_save_as,
            editor_search, editor_nations, editor_hulls, editor_stores, editor_loadouts, editor_platform_nations, editor_platform_info, editor_mission_need, editor_sun, editor_side_countries,
            editor_unit_nations, editor_formation_tree, editor_check, editor_ranges, editor_section_toml, editor_section_parse,
            editor_templates, editor_templates_save, editor_trial, play::editor_play, play::editor_play_state,
            loadout_templates, loadout_templates_save, loadout_templates_remove])
        .run(tauri::generate_context!())
        .expect("error while running STORM Editor");
}
