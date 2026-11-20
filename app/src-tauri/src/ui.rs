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

/// Panels: (key, title, default width, height).
pub const PANELS: [(&str, &str, f64, f64); 4] = [
    ("card", "STORM · Fiche d'unité", 420.0, 720.0),
    ("journal", "STORM · Journal des engagements", 640.0, 420.0),
    ("contacts", "STORM · Contacts", 720.0, 420.0),
    ("ai", "STORM · Décisions de l'IA", 560.0, 480.0),
];

/// Open a panel in its own window, or bring it to the front.
/// Async on purpose: building a window inside a synchronous command deadlocks on
/// Windows (the command runs on the main thread the new webview needs).
#[tauri::command]
pub async fn open_panel(app: AppHandle, name: String) -> Result<(), String> {
    let (key, title, w, h) = *PANELS.iter().find(|p| p.0 == name).ok_or_else(|| format!("unknown panel {name}"))?;
    let label = format!("panel-{key}");
    if let Some(win) = app.get_webview_window(&label) {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        return Ok(());
    }
    WebviewWindowBuilder::new(&app, &label, WebviewUrl::App(format!("panel.html?p={key}").into()))
        .initialization_script(format!("window.STORM_PANEL = '{key}';"))
        .title(title).inner_size(w, h).min_inner_size(260.0, 160.0).resizable(true)
        .build().map(|_| ()).map_err(|e| e.to_string())
}

/// Panels open now (to reopen them at the next session).
#[tauri::command]
pub fn open_panels(app: AppHandle) -> Vec<String> {
    PANELS.iter().filter(|p| app.get_webview_window(&format!("panel-{}", p.0)).is_some()).map(|p| p.0.to_string()).collect()
}

/// Tick or untick a check item of the menu (the main window keeps them in step with its state).
#[tauri::command]
pub fn menu_check(app: AppHandle, id: String, on: bool) {
    if let Some(m) = app.menu() && let Some(item) = find(&m, &id) && let Some(c) = item.as_check_menuitem() { let _ = c.set_checked(on); }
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
    let item = |id: &str, text: &str, on: bool, acc: Option<&str>| {
        let label = match acc { Some(k) => format!("{text}\t{}", k.replace("CmdOrCtrl", "Ctrl").replace("Space", "Espace")), None => text.to_string() };
        MenuItem::with_id(app, id, label, on, None::<&str>)
    };
    let check = |id: &str, text: &str| CheckMenuItem::with_id(app, id, text, true, false, None::<&str>);
    let later = |id: &str, text: &str| MenuItem::with_id(app, id, format!("{text} (à venir)"), false, None::<&str>);
    let sep = || PredefinedMenuItem::separator(app);
    let partie = Submenu::with_items(app, "Partie", true, &[
        &later("game:home", "Accueil")?, &later("game:new", "Nouvelle partie…")?, &later("game:open", "Ouvrir un scénario…")?, &later("game:briefing", "Briefing")?, &sep()?,
        &item("game:save", "Sauvegarder", true, Some("CmdOrCtrl+S"))?, &item("game:load", "Charger…", true, Some("CmdOrCtrl+O"))?, &later("game:replay", "Rejouer une sauvegarde…")?, &sep()?,
        &later("game:debrief", "Débriefing")?, &sep()?, &item("game:quit", "Quitter", true, Some("Alt+F4"))?,
    ])?;
    let temps = Submenu::with_items(app, "Temps", true, &[
        &item("time:play", "Pause / lecture", true, Some("Space"))?, &item("time:faster", "Plus vite", true, Some("+"))?, &item("time:slower", "Plus lent", true, Some("-"))?, &sep()?,
        &later("time:until", "Avancer jusqu'à…")?, &later("time:stops", "Arrêts automatiques…")?,
    ])?;
    let affichage = Submenu::with_items(app, "Affichage", true, &[
        &Submenu::with_items(app, "Thème", true, &[&item("view:theme:standard", "Standard", true, None)?, &item("view:theme:modern", "Militaire moderne", true, None)?,
                                                    &item("view:theme:futurist", "Futuriste", true, None)?, &item("view:theme:jour", "Jour", true, None)?])?,
        &Submenu::with_items(app, "Symboles", true, &[&item("view:symb:ntds", "NTDS", true, None)?, &item("view:symb:app6", "APP-6", true, None)?])?,
        &check("view:3d", "Relief en 3D")?, &sep()?,
        &check("layer:night", "Nuit et crépuscules")?, &check("layer:weather", "Zones météo")?, &check("layer:landcover", "Occupation du sol")?,
        &check("layer:nets", "Réseaux de communication")?, &check("layer:ai", "Missions")?, &check("layer:ranges", "Portées de l'unité sélectionnée")?, &sep()?,
        &check("view:ares", "Mode Ares (la vérité, toutes les unités)")?,
    ])?;
    let fenetres = Submenu::with_items(app, "Fenêtres", true, &[
        &later("panel:oob", "Ordre de bataille")?, &item("panel:card", "Fiche d'unité", true, Some("F2"))?, &item("panel:contacts", "Contacts", true, Some("F3"))?,
        &item("panel:journal", "Journal des engagements", true, Some("F4"))?, &item("panel:ai", "Décisions de l'IA (mode Ares)", true, Some("F5"))?, &sep()?,
        &later("panel:missions", "Missions")?, &later("panel:objectives", "Objectifs et phases")?, &later("panel:doctrine", "Doctrine et ROE")?,
        &later("panel:table", "Vue tableau")?, &later("panel:todo", "À traiter")?, &later("panel:why", "Pourquoi ?")?,
    ])?;
    let commandement = Submenu::with_items(app, "Commandement", true, &[
        &later("cmd:mission", "Nouvelle mission…")?, &later("cmd:objectives", "Objectifs et phases…")?, &later("cmd:doctrine", "Doctrine et ROE du camp…")?,
        &later("cmd:posts", "Postes de commandement et délais…")?, &later("cmd:emcon", "Émissions du camp…")?,
    ])?;
    let editeurs = Submenu::with_items(app, "Éditeurs", true, &[
        &later("edit:scenario", "Éditeur de scénario")?, &later("edit:missions", "Éditeur de missions")?, &later("edit:formations", "Éditeur de formations")?,
        &later("edit:objectives", "Éditeur d'objectifs")?, &later("edit:weather", "Météo du scénario")?,
    ])?;
    let options = Submenu::with_items(app, "Options", true, &[
        &later("opt:realism", "Réalisme (délais, réseaux, réflexes)…")?, &later("opt:display", "Carte et affichage…")?, &later("opt:units", "Unités de mesure…")?,
        &later("opt:time", "Heure Zulu ou locale…")?, &later("opt:lang", "Langue…")?, &later("opt:keys", "Raccourcis clavier…")?, &later("opt:folders", "Dossiers…")?,
    ])?;
    let aide = Submenu::with_items(app, "Aide", true, &[
        &later("help:keys", "Raccourcis")?, &later("help:palette", "Palette de commandes")?, &item("help:about", "À propos de STORM", true, None)?,
    ])?;
    Menu::with_items(app, &[&partie, &temps, &affichage, &fenetres, &commandement, &editeurs, &options, &aide])
}
