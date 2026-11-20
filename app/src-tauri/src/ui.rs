//! Windows and menu of the application (lot P9.1, decision 1 of lot P9; P9.1 bis).
//!
//! - The main window holds the map and the time bar only. Each information panel (unit card,
//!   journal, contacts, AI decisions…) opens in a window of its own: moved to any screen,
//!   resized at will; its position and size are kept by the window-state plugin, and the panels
//!   open at the end of a session reopen at the next.
//! - The state the windows share (selection, Ares mode) lives here and is broadcast to every
//!   window as a `ui` event when it changes.
//! - The native menu bar of the main window holds the management of the game (§8 bis of the
//!   lot P9 fiche); a choice is sent to the main window as a `menu` event carrying its id. Items
//!   whose function comes later in the lot are shown greyed out.

use std::sync::Mutex;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, Wry};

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
}

#[derive(Default)]
pub struct Ui(pub Mutex<UiState>);

fn broadcast(app: &AppHandle, s: &UiState) { let _ = app.emit("ui", s.clone()); }

#[tauri::command]
pub fn ui_get(ui: tauri::State<'_, Ui>) -> UiState { ui.0.lock().map(|s| s.clone()).unwrap_or_default() }

#[tauri::command]
pub fn ui_select(app: AppHandle, ui: tauri::State<'_, Ui>, ids: Vec<u32>, formation: Option<u32>) {
    let s = { let mut s = ui.0.lock().expect("ui lock"); s.selected = ids; s.formation = formation; s.clone() };
    broadcast(&app, &s);
}

#[tauri::command]
pub fn ui_ares(app: AppHandle, ui: tauri::State<'_, Ui>, on: bool) {
    let s = { let mut s = ui.0.lock().expect("ui lock"); if s.ares == on { return; } s.ares = on; s.clone() };
    broadcast(&app, &s);
}

/// Panels: key (title "panel.<key>" in the dictionary), default size.
pub const PANELS: [(&str, f64, f64); 4] = [("card", 420.0, 720.0), ("journal", 640.0, 420.0), ("contacts", 720.0, 420.0), ("ai", 560.0, 480.0)];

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
    WebviewWindowBuilder::new(&app, &label, WebviewUrl::App(format!("panel.html?p={key}").into()))
        .initialization_script(format!("window.STORM_PANEL = '{key}';"))
        .title(format!("STORM · {}", t(&format!("panel.{key}"), &[]))).inner_size(w, h).min_inner_size(260.0, 160.0).resizable(true)
        .build().map(|_| ()).map_err(|e| e.to_string())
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
    if let (Ok(m), Some(w)) = (menu(app), app.get_webview_window("main")) { let _ = w.set_menu(m); }
    menu_check(app.clone(), "opt:lang:fr".into(), l == Lang::Fr);
    menu_check(app.clone(), "opt:lang:en".into(), l == Lang::En);
    for (key, _, _) in PANELS {
        if let Some(w) = app.get_webview_window(&format!("panel-{key}")) { let _ = w.set_title(&format!("STORM · {}", t(&format!("panel.{key}"), &[]))); }
    }
    let _ = app.emit("lang", l.code());
}

/// Tick or untick a check item of the menu (the main window keeps them in step with its state).
#[tauri::command]
pub fn menu_check(app: AppHandle, id: String, on: bool) {
    // The menu bar belongs to the map window (main.rs), not to the application.
    let m = app.get_webview_window("main").and_then(|w| w.menu());
    if let Some(m) = m && let Some(item) = find(&m, &id) && let Some(c) = item.as_check_menuitem() { let _ = c.set_checked(on); }
}

fn find(m: &Menu<Wry>, id: &str) -> Option<tauri::menu::MenuItemKind<Wry>> {
    for k in m.items().ok()? {
        if let Some(s) = k.as_submenu() && let Some(x) = s.get(id) { return Some(x); }
    }
    None
}

/// The menu bar (§8 bis of the lot P9 fiche).
pub fn menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    // The shortcut is shown in the label but handled by the pages themselves (menuKey in main.js and panels.js):
    // on Windows the webview keeps the keyboard, so native accelerators never fire.
    // Labels from the dictionary: key "menu." + the item id with "." for ":".
    let text = |id: &str| t(&format!("menu.{}", id.replace(':', ".")), &[]);
    let item = |id: &str, on: bool, acc: Option<&str>| {
        let label = match acc { Some(k) => format!("{}\t{}", text(id), k.replace("CmdOrCtrl", "Ctrl").replace("Space", &t("key.space", &[]))), None => text(id) };
        MenuItem::with_id(app, id, label, on, None::<&str>)
    };
    let check = |id: &str| CheckMenuItem::with_id(app, id, text(id), true, false, None::<&str>);
    let later = |id: &str| MenuItem::with_id(app, id, t("menu.later", &[&text(id)]), false, None::<&str>);
    let sep = || PredefinedMenuItem::separator(app);
    let partie = Submenu::with_items(app, t("menu.game", &[]), true, &[
        &later("game:home")?, &later("game:new")?, &later("game:open")?, &later("game:briefing")?, &sep()?,
        &item("game:save", true, Some("CmdOrCtrl+S"))?, &item("game:load", true, Some("CmdOrCtrl+O"))?, &later("game:replay")?, &sep()?,
        &later("game:debrief")?, &sep()?, &item("game:quit", true, Some("Alt+F4"))?,
    ])?;
    let temps = Submenu::with_items(app, t("menu.time", &[]), true, &[
        &item("time:play", true, Some("Space"))?, &item("time:faster", true, Some("+"))?, &item("time:slower", true, Some("-"))?, &sep()?,
        &later("time:until")?, &later("time:stops")?,
    ])?;
    let affichage = Submenu::with_items(app, t("menu.view", &[]), true, &[
        &Submenu::with_items(app, t("menu.view.theme", &[]), true, &[&item("view:theme:standard", true, None)?, &item("view:theme:modern", true, None)?,
                                                    &item("view:theme:futurist", true, None)?, &item("view:theme:jour", true, None)?])?,
        &Submenu::with_items(app, t("menu.view.symbols", &[]), true, &[&item("view:symb:ntds", true, None)?, &item("view:symb:app6", true, None)?])?,
        &check("view:3d")?, &sep()?,
        &check("layer:night")?, &check("layer:weather")?, &check("layer:landcover")?,
        &check("layer:nets")?, &check("layer:ai")?, &check("layer:ranges")?, &sep()?,
        &check("view:ares")?,
    ])?;
    let fenetres = Submenu::with_items(app, t("menu.windows", &[]), true, &[
        &later("panel:oob")?, &item("panel:card", true, Some("F2"))?, &item("panel:contacts", true, Some("F3"))?,
        &item("panel:journal", true, Some("F4"))?, &item("panel:ai", true, Some("F5"))?, &sep()?,
        &later("panel:missions")?, &later("panel:objectives")?, &later("panel:doctrine")?,
        &later("panel:table")?, &later("panel:todo")?, &later("panel:why")?,
    ])?;
    let commandement = Submenu::with_items(app, t("menu.command", &[]), true, &[
        &later("cmd:mission")?, &later("cmd:objectives")?, &later("cmd:doctrine")?,
        &later("cmd:posts")?, &later("cmd:emcon")?,
    ])?;
    let editeurs = Submenu::with_items(app, t("menu.editors", &[]), true, &[
        &later("edit:scenario")?, &later("edit:missions")?, &later("edit:formations")?,
        &later("edit:objectives")?, &later("edit:weather")?,
    ])?;
    let options = Submenu::with_items(app, t("menu.options", &[]), true, &[
        &later("opt:realism")?, &later("opt:display")?, &later("opt:units")?,
        &later("opt:time")?, &Submenu::with_items(app, t("menu.opt.lang", &[]), true, &[&check("opt:lang:fr")?, &check("opt:lang:en")?])?, &later("opt:keys")?, &later("opt:folders")?,
    ])?;
    let aide = Submenu::with_items(app, t("menu.help", &[]), true, &[
        &later("help:keys")?, &later("help:palette")?, &item("help:about", true, None)?,
    ])?;
    Menu::with_items(app, &[&partie, &temps, &affichage, &fenetres, &commandement, &editeurs, &options, &aide])
}
