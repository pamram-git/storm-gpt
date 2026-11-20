// STORM application shell: Tauri window with the MapLibre map (lot P2.6), engine reachable by command.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod geo;
mod sim;
mod ui;

use storm_core::bench::{Bench, BenchConfig};
use tauri::{Emitter, Manager};
use storm_core::time::TICK_S;

#[derive(serde::Serialize)]
struct EngineCheck { version: String, units: usize, seconds: f64, hash: String }

/// Engine version, plus a short deterministic run proving the engine is linked in.
#[tauri::command]
fn engine_check() -> EngineCheck {
    let (units, seconds) = (200usize, 10.0);
    let mut b = Bench::new(BenchConfig { units, ..Default::default() });
    for _ in 0..(seconds / TICK_S) as u64 { b.step(); }
    EngineCheck { version: storm_core::version_string(), units, seconds, hash: format!("{:016x}", b.report().hash) }
}

// generate_context! expands to a HashMap: the engine rule does not apply to the shell.
#[allow(clippy::disallowed_types)]
fn main() {
    let root = geo::root();
    let sim = sim::Sim::start();
    tauri::Builder::default()
        // Position and size of every window kept between sessions (lot P9.1).
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .manage(sim)
        .manage(ui::Ui::default())
        .setup(|app| {
            let m = ui::menu(app.handle())?;
            if let Some(w) = app.get_webview_window("main") { w.set_menu(m)?; }
            Ok(())
        })
        .on_menu_event(|app, ev| {
            let id = ev.id().0.clone();
            if id == "game:quit" { app.exit(0); return; }
            if let Some(l) = id.strip_prefix("opt:lang:") { ui::set_lang(app, storm_scenario::i18n::Lang::parse(l)); return; }
            // Give the keyboard back to the map after a menu choice.
            if let Some(w) = app.get_webview_window("main") { let _ = w.set_focus(); }
            let _ = app.emit_to("main", "menu", id);
        })
        // Closing the map ends the game: the panel windows close with it.
        .on_window_event(|w, ev| {
            if w.label() == "main" && matches!(ev, tauri::WindowEvent::CloseRequested { .. }) { w.app_handle().exit(0); }
        })
        .register_asynchronous_uri_scheme_protocol("storm", move |_ctx, request, responder| {
            let root = root.clone();
            // File reads happen off the webview thread.
            std::thread::spawn(move || responder.respond(geo::serve(&root, &request)));
        })
        .invoke_handler(tauri::generate_handler![engine_check, geo::geo_info, sim::sim_info, sim::sim_subscribe, sim::sim_control, sim::sim_order, sim::sim_save, sim::sim_saves, sim::sim_load, sim::sim_env, sim::sim_unit, sim::ocean_profile, sim::terrain_info, sim::sim_god_eyes, sim::sim_log, sim::sim_networks, sim::sim_ai, sim::sim_contacts, sim::sim_brief, ui::ui_get, ui::ui_select, ui::ui_ares, ui::open_panel, ui::open_panels, ui::menu_check, ui::ui_dict, ui::ui_lang])
        .run(tauri::generate_context!())
        .expect("error while running STORM");
}
