//! Windows of the application and the state they share (lot P9.1, decision 1 of lot P9; P9.1 bis).
//!
//! - The main window holds the map and the time bar only. Each information panel (unit card,
//!   journal, contacts, AI decisions…) opens in a window of its own: moved to any screen,
//!   resized at will; its position and size are kept by the window-state plugin, and the panels
//!   open at the end of a session reopen at the next.
//! - The state the windows share (selection, Ares mode) lives here and is broadcast to every
//!   window as a `ui` event when it changes.
//! - The menu bar of the main window (management of the game, §8 bis of the lot P9 fiche) is
//!   drawn by the page since P9.2 bis (menubar.js): Windows draws the native one light and STORM
//!   cannot style it. Shortcuts typed in a panel window reach the main window as `menu` events.

use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

use std::sync::atomic::{AtomicU8, Ordering};
use storm_scenario::i18n::{self, Lang};

/// Language of the interface and of the logs (lot P9.2): 0 French, 1 English.
static LANG: AtomicU8 = AtomicU8::new(0);

pub fn lang() -> Lang { if LANG.load(Ordering::Relaxed) == 1 { Lang::En } else { Lang::Fr } }

/// Text of a dictionary key in the current language.
pub fn t(key: &str, args: &[&str]) -> String { i18n::tr(lang(), key, args) }

/// What every window needs to know.
#[derive(Clone, Default, serde::Serialize)]
pub struct UiState {
    /// Selected units (first = the one shown in the unit card) and formation, if one is.
    pub selected: Vec<u32>,
    pub formation: Option<u32>,
    /// Ares mode: the truth, every unit.
    pub ares: bool,
    /// Selected satellite (lot P11.3 bis): its card replaces the unit card.
    pub sat: Option<u32>,
    /// Selected identified contact (request of P, 02/12/2026): its card replaces the unit card.
    pub contact: Option<u32>,
    /// Point 27.62: selected air base (index among the scenario's bases): its card replaces the
    /// unit card.
    pub base: Option<u32>,
}

#[derive(Default)]
pub struct Ui(pub Mutex<UiState>);

fn broadcast(app: &AppHandle, s: &UiState) { let _ = app.emit("ui", s.clone()); }

#[tauri::command]
pub fn ui_get(ui: tauri::State<'_, Ui>) -> UiState { ui.0.lock().map(|s| s.clone()).unwrap_or_default() }

#[tauri::command]
pub fn ui_select(app: AppHandle, ui: tauri::State<'_, Ui>, ids: Vec<u32>, formation: Option<u32>) {
    let s = { let mut s = ui.0.lock().expect("ui lock"); s.selected = ids; s.formation = formation; s.sat = None; s.contact = None; s.base = None; s.clone() };
    broadcast(&app, &s);
}

/// Selects a satellite (lot P11.3 bis): the card window shows it instead of a unit.
#[tauri::command]
pub fn ui_select_sat(app: AppHandle, ui: tauri::State<'_, Ui>, sat: Option<u32>) {
    let s = { let mut s = ui.0.lock().expect("ui lock"); s.sat = sat; if sat.is_some() { s.selected.clear(); s.formation = None; s.contact = None; s.base = None; } s.clone() };
    broadcast(&app, &s);
}

/// Selects an identified contact: the card window shows what the player knows of it.
#[tauri::command]
pub fn ui_select_contact(app: AppHandle, ui: tauri::State<'_, Ui>, contact: Option<u32>) {
    let s = { let mut s = ui.0.lock().expect("ui lock"); s.contact = contact; if contact.is_some() { s.selected.clear(); s.formation = None; s.sat = None; s.base = None; } s.clone() };
    broadcast(&app, &s);
}

/// Point 27.62: selects an air base: the card window shows its installations, stock and aircraft.
#[tauri::command]
pub fn ui_select_base(app: AppHandle, ui: tauri::State<'_, Ui>, base: Option<u32>) {
    let s = { let mut s = ui.0.lock().expect("ui lock"); s.base = base; if base.is_some() { s.selected.clear(); s.formation = None; s.sat = None; s.contact = None; } s.clone() };
    broadcast(&app, &s);
}

#[tauri::command]
pub fn ui_ares(app: AppHandle, ui: tauri::State<'_, Ui>, on: bool) {
    let s = { let mut s = ui.0.lock().expect("ui lock"); if s.ares == on { return; } s.ares = on; s.clone() };
    broadcast(&app, &s);
}

/// Panels: key (title "panel.<key>" in the dictionary), default size.
pub const PANELS: [(&str, f64, f64); 22] = [("dbsheet", 640.0, 760.0), ("space", 760.0, 560.0), ("geo", 720.0, 640.0), ("product", 760.0, 720.0), ("card", 420.0, 720.0), ("journal", 640.0, 420.0), ("contacts", 720.0, 420.0), ("ai", 560.0, 480.0),
    ("oob", 380.0, 640.0), ("table", 900.0, 420.0), ("todo", 460.0, 420.0), ("missions", 1120.0, 560.0), ("plan", 1000.0, 560.0), ("why", 460.0, 520.0), ("doctrine", 560.0, 620.0), ("losses", 520.0, 560.0),
    ("briefing", 560.0, 680.0), ("debrief", 760.0, 720.0), ("options", 620.0, 720.0), ("sounds", 900.0, 760.0), ("editor", 620.0, 760.0), ("help", 720.0, 780.0)];

/// Minimum size of the Missions window (three columns).
const MISSIONS_MIN: (f64, f64) = (900.0, 480.0);

/// Open a panel in its own window, or bring it to the front.
/// Async on purpose: building a window inside a synchronous command deadlocks on
/// Windows (the command runs on the main thread the new webview needs).
#[tauri::command]
pub async fn open_panel(app: AppHandle, name: String) -> Result<(), String> {
    let (key, w, h) = *PANELS.iter().find(|p| p.0 == name).ok_or_else(|| format!("unknown panel {name}"))?;
    let label = format!("panel-{key}");
    if let Some(win) = app.get_webview_window(&label) {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        return Ok(());
    }
    let (min_w, min_h) = if key == "missions" { MISSIONS_MIN } else { (260.0, 160.0) };
    let mut b = WebviewWindowBuilder::new(&app, &label, WebviewUrl::App(format!("panel.html?p={key}").into()))
        .initialization_script(format!("window.STORM_PANEL = '{key}';"))
        .title(format!("STORM · {}", t(&format!("panel.{key}"), &[]))).inner_size(w, h).min_inner_size(min_w, min_h).resizable(true)
        // Registry 46.20 (P, 19/12/2026, Mac): the first click in a panel that is not in front acts
        // at once (macOS otherwise only brings the window forward).
        .accept_first_mouse(true);
    // Owned by the map window: on Windows an owned window stays above its owner, so going back
    // to the map from another application brings every panel back with it, and minimising the
    // map hides them (lot P10.107).
    if let Some(main) = app.get_webview_window("main") { b = b.parent(&main).map_err(|e| e.to_string())?; }
    let win = b.build().map_err(|e| e.to_string())?;
    // The window-state plugin gives back the size kept from a previous version (a narrow list):
    // a Missions window that comes out at its minimum or below opens at the default size.
    if key == "missions" && let (Ok(size), Ok(scale)) = (win.inner_size(), win.scale_factor()) {
        let size = size.to_logical::<f64>(scale);
        // Half a pixel more: rounding of the screen scale.
        if size.width < min_w + 0.5 || size.height < min_h + 0.5 {
            let _ = win.set_size(tauri::LogicalSize::new(w, h));
        }
    }
    Ok(())
}

/// Close a panel window, if it is open, and give the keyboard back to the map
/// (the briefing closes itself once the clock runs: P, 26/11/2026).
/// Async for the same reason as `open_panel`: it may be called from the window it closes.
#[tauri::command]
pub async fn close_panel(app: AppHandle, name: String) -> Result<(), String> {
    let (key, _, _) = *PANELS.iter().find(|p| p.0 == name).ok_or_else(|| format!("unknown panel {name}"))?;
    if let Some(main) = app.get_webview_window("main") { let _ = main.set_focus(); }
    if let Some(win) = app.get_webview_window(&format!("panel-{key}")) { win.close().map_err(|e| e.to_string())?; }
    Ok(())
}

/// Panels open now (to reopen them at the next session).
#[tauri::command]
pub fn open_panels(app: AppHandle) -> Vec<String> {
    PANELS.iter().filter(|p| app.get_webview_window(&format!("panel-{}", p.0)).is_some()).map(|p| p.0.to_string()).collect()
}

/// The dictionary of the current language, for the pages (lot P9.2).
#[tauri::command]
pub fn ui_dict() -> Dict { Dict { lang: lang().code(), dict: i18n::dict(lang()) } }

#[derive(serde::Serialize)]
pub struct Dict { lang: &'static str, dict: &'static std::collections::BTreeMap<String, String> }

/// Change the language: menu rebuilt, panel titles renamed, every window told (`lang` event).
#[tauri::command]
pub fn ui_lang(app: AppHandle, lang: String) {
    set_lang(&app, Lang::parse(&lang));
}

pub fn set_lang(app: &AppHandle, l: Lang) {
    LANG.store(u8::from(l == Lang::En), Ordering::Relaxed);
    for (key, _, _) in PANELS {
        if let Some(w) = app.get_webview_window(&format!("panel-{key}")) { let _ = w.set_title(&format!("STORM · {}", t(&format!("panel.{key}"), &[]))); }
    }
    let _ = app.emit("lang", l.code());
}

/// Title of the map window: "STORM : <exercise>" (the scenario of the exercise banner), or
/// "STORM" with no scenario (P, 26/11/2026).
#[tauri::command]
pub fn ui_title(app: AppHandle, exercise: Option<String>) {
    let title = match exercise.as_deref().map(str::trim) {
        Some(x) if !x.is_empty() => format!("STORM : {x}"),
        _ => "STORM".to_string(),
    };
    if let Some(w) = app.get_webview_window("main") { let _ = w.set_title(&title); }
}

/// Bring the map window to the front (the Ares access window opens there).
#[tauri::command]
pub fn ui_focus_main(app: AppHandle) {
    // Lot P22b: a maximised Missions window (a child of the map, so always above it) would hide
    // the map while the player draws a zone: it goes back to its normal size first.
    if let Some(p) = app.get_webview_window("panel-missions") && p.is_maximized().unwrap_or(false) { let _ = p.unmaximize(); }
    if let Some(w) = app.get_webview_window("main") { let _ = w.unminimize(); let _ = w.show(); let _ = w.set_focus(); }
}

/// Quit STORM (menu Partie > Quitter).
#[tauri::command]
pub fn app_quit(app: AppHandle) { app.exit(0); }

/// Update of the installed application (lot P13.3, menu Help > Check for updates): `install`
/// false only asks whether a newer version is published (its number, or none); true downloads,
/// checks its signature, installs it and restarts. Without the feature `updater` (builds by
/// build.cmd without -Installer), the answer says so.
#[tauri::command(async)]
pub async fn app_update(app: AppHandle, install: bool) -> Result<Option<String>, String> {
    #[cfg(feature = "updater")]
    {
        use tauri_plugin_updater::UpdaterExt;
        let update = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
        let Some(update) = update else { return Ok(None) };
        let version = update.version.clone();
        if install {
            update.download_and_install(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
            app.restart();
        }
        Ok(Some(version))
    }
    #[cfg(not(feature = "updater"))]
    {
        let _ = (app, install);
        Err("updater-off".into())
    }
}
