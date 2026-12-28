// STORM application shell: Tauri window with the MapLibre map (lot P2.6), engine reachable by command.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ambience;
mod dbsheet;
mod diag;
mod editor;
mod geo;
mod images;
mod legal;
mod names;
mod orbits;
mod packs;
mod paths;
mod replay;
mod sim;
mod sounds;
mod ui;

use storm_core::bench::{Bench, BenchConfig};
use tauri::Manager;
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
    diag::start();
    let root = geo::root();
    if geo::theatres(&root).is_empty() {
        diag::log("geo", &format!("no geographic data in {}: map without relief, no ocean (Options › Geographic data folder)", root.display()));
    } else {
        diag::log("geo", &format!("geographic data: {}", root.display()));
    }
    // Orbit file of the scenarios (lot diffusion 2): the newest download, else reference orbits.
    // Set before the first scenario loads.
    orbits::install();
    // Shipped tutorials (P, 28/12/2026): copied into the player's scenarios folder before the
    // start window lists it; a tutorial the player modified is kept. Never stops the start-up.
    match storm_app_common::tutorials::install_shipped() {
        Ok(Some((dir, r))) => {
            diag::log("tutorials", &format!("{} ({})", r.summary(), dir.display()));
            if !r.kept.is_empty() { diag::log("tutorials", &format!("kept as modified by the player: {}", r.kept.join(", "))); }
        }
        Ok(None) => diag::log("tutorials", "no shipped tutorials folder beside the executable"),
        Err(e) => diag::log("tutorials", &format!("tutorials not fully installed: {e}")),
    }
    let builder = tauri::Builder::default()
        // Position and size of every window kept between sessions (lot P9.1).
        .plugin(tauri_plugin_window_state::Builder::default().build());
    // Signed updates (lot P13.3), only in the installer build.
    #[cfg(feature = "updater")]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    builder
        // The engine loads on its own thread once the window is up (loading screen, 26/11/2026):
        // the map window shows the steps (`load_progress`) and asks for the engine once ready.
        .setup(|app| {
            let h = app.handle().clone();
            std::thread::Builder::new().name("storm-load".into()).spawn(move || {
                let sim = sim::Sim::start();
                h.manage(sim);
                sim::load_step("load.ready", 1.0);
            })?;
            Ok(())
        })
        .manage(ui::Ui::default())
        // Closing the map ends the game: the panel windows close with it.
        .on_window_event(|w, ev| {
            if w.label() == "main" && matches!(ev, tauri::WindowEvent::CloseRequested { .. }) { w.app_handle().exit(0); }
        })
        .register_asynchronous_uri_scheme_protocol("storm", move |_ctx, request, responder| {
            // Read at each request: a pack installed during the session is served after reloading.
            let root = geo::root();
            // File reads happen off the webview thread.
            std::thread::spawn(move || responder.respond(geo::serve(&root, &request)));
        })
        // Platform pictures for the unit card (lot P10.107).
        .register_asynchronous_uri_scheme_protocol("stormimg", move |_ctx, request, responder| {
            std::thread::spawn(move || responder.respond(images::serve(&images::root(), &request)));
        })
        .invoke_handler(tauri::generate_handler![engine_check, geo::geo_info, geo::map_search, sim::sim_info, sim::load_progress, sim::sim_subscribe, sim::sim_control, sim::sim_order, sim::sim_save, sim::sim_saves, sim::sim_load, sim::sim_scenarios, sim::sim_new_game, sim::sim_briefing, sim::sim_open_guide, sim::sim_clock, sim::sim_alerts, sim::sim_autosave, diag::ui_log, diag::log_info, diag::help_text, editor::editor_open, editor::editor_search, editor::editor_formation_tree, editor::editor_stores, editor::editor_hulls, editor::editor_nations, editor::editor_loadouts, editor::editor_platform_nations, editor::editor_check, editor::editor_save, editor::editor_ranges, editor::editor_trial, editor::editor_templates, editor::editor_templates_save, editor::editor_section_toml, editor::editor_section_parse, sim::sim_realism, sim::sim_debrief, sim::sim_end, sim::sim_env, sim::sim_weather, sim::sim_unit, sim::ocean_profile, sim::terrain_info, sim::sight_line, sim::sight_fan, sim::sim_god_eyes, sim::sim_log, sim::sim_networks, sim::sim_net_watch, sim::sim_bases, sim::sim_space, sim::sim_space_region, sim::sim_gnss, sim::sim_warnings, sim::sim_sat_card, sim::sim_intel, sim::sim_space_request, sim::sim_space_cancel, sim::sim_space_roe, sim::sim_asat_target, sim::sim_asat_cancel, sim::sim_geo, sim::sim_geo_territories, sim::sim_geo_escalate, sim::sim_geo_decision, sim::sim_cyber_start, sim::sim_cyber_cancel, sim::sim_cyber_posture, sim::sim_ai, sim::sim_delegation, sim::sim_delegate, sim::sim_contacts, sim::sim_brief, sim::sim_roster, sim::sim_attack, sim::sim_mission_new, sim::sim_resupply_new, sim::sim_mission_cancel, sim::sim_mission_links, sim::sim_mission_area, sim::sim_strike_plan, sim::sim_flight_plan, sim::sim_group_tot, sim::sim_schedule, sim::sim_objective_new, sim::sim_objective_edit, sim::sim_objective_remove, sim::sim_plans, sim::sim_why, sim::sim_doctrine, sim::sim_status, sim::sim_losses, sim::sim_doctrine_set, sim::sim_doctrine_domain, sim::sim_doctrine_weapons, sim::sim_ammo_economy, sim::sim_doctrine_emcon, sim::sim_air_tactic, sim::sim_sub_reflex, sim::sim_shoot_scoot, sim::sim_fire_reserve, sim::sim_escort_jam, sim::sim_standoff, sim::sim_air_logistics, sim::sim_mission_loadout, sim::sim_unit_loadout, ui::ui_get, ui::ui_select, ui::ui_select_sat, ui::ui_select_contact, ui::ui_select_base, sim::sim_contact_card, sim::sim_roe_blocked, ui::ui_ares, ui::open_panel, ui::close_panel, ui::open_panels, ui::ui_dict, ui::ui_lang, ui::app_quit, ui::app_update, ui::ui_focus_main, ui::ui_title, images::platform_image, images::image_credits, ambience::ambience_info, ambience::ambience_track, sounds::sounds_info, sounds::sounds_restore, sounds::sounds_open, sounds::sound_file, sim::sim_sounds, images::open_source, legal::legal_text, names::platform_sources, names::open_reference, dbsheet::db_search, dbsheet::db_sheet, packs::geo_packs, packs::geo_pack_install, packs::geo_pack_remove, paths::paths_info, paths::paths_set, paths::paths_pick, editor::editor_unit_nations, editor::editor_template_save, editor::editor_template_list, editor::editor_template_open, sim::sim_mine_channel, replay::replay_open, replay::replay_control, replay::replay_subscribe, replay::replay_state, replay::replay_close, sim::sim_posture, sim::sim_roe_zones, sim::sim_roe_zone_set, sim::sim_roe_zone_remove, sim::sim_scenario_events, sim::sim_mission_objective, sim::sim_group, sim::sim_formations, orbits::orbits_info, orbits::orbits_prompted, orbits::orbits_download, sim::sim_launched, editor::loadout_templates, editor::loadout_templates_save, editor::loadout_templates_remove])
        .run(tauri::generate_context!())
        .expect("error while running STORM");
}
