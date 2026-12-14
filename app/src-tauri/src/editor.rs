//! Minimal scenario editor (lot P9.10, screen S-06): the commands of the in-game editor window.
//! The logic is shared with STORM Editor in `storm_app_common::editor` (lot P18.1); these
//! commands only give it the running base, the language of the interface and STORM's folders.
//! The engine is not touched: a saved scenario is played with « New simulation ».

use crate::sim::{scenarios_dir, Sim};
use storm_app_common::editor as ed;
pub use storm_app_common::editor::{Checked, EditorDoc, Found, LoadoutChoice, Reach, Saved, StoreChoice, TemplateRow, TreeLine, Trial};

/// Words of STORM: names and texts in the language of the interface.
pub struct AppWords;
impl storm_app_common::Words for AppWords {
    fn name(&self, s: &str) -> String { crate::names::tx(s) }
    fn text(&self, key: &str, args: &[&str]) -> String { crate::ui::t(key, args) }
}

fn base(sim: &Sim) -> Result<std::sync::Arc<storm_data::Base>, String> { sim.base().ok_or_else(|| "engine not running".to_string()) }

/// Opens a scenario in the editor: a built-in (a copy is saved), a file of the scenarios
/// folder, or a new one (`id` absent).
#[tauri::command(async)]
pub fn editor_open(id: Option<String>) -> Result<EditorDoc, String> {
    ed::open(id.as_deref(), &AppWords, Some(scenarios_dir().as_path()))
}

/// Composition of a base formation, sub-formations unfolded (point 21.1).
#[tauri::command(async)]
pub fn editor_formation_tree(sim: tauri::State<'_, Sim>, key: String) -> Result<Vec<TreeLine>, String> {
    Ok(ed::formation_lines(&*base(&sim)?, &AppWords, &key, 0))
}

/// Platforms, formations or weapons of the base (see `storm_app_common::editor::search`).
#[tauri::command(async)]
pub fn editor_search(sim: tauri::State<'_, Sim>, what: String, query: String, domain: Option<String>, nation: Option<String>, limit: Option<usize>) -> Result<Vec<Found>, String> {
    Ok(ed::search(&*base(&sim)?, &AppWords, &what, &query, domain.as_deref(), nation.as_deref(), limit))
}

/// Nations of the base's platforms with their number of platforms, most first (lot ED1).
#[tauri::command(async)]
pub fn editor_nations(sim: tauri::State<'_, Sim>) -> Result<Vec<(String, usize)>, String> { Ok(ed::nations(&*base(&sim)?)) }

/// Named ships and submarines of a class (lot P16.7).
#[tauri::command(async)]
pub fn editor_hulls(sim: tauri::State<'_, Sim>, platform: String) -> Result<Vec<storm_data::Hull>, String> { Ok(ed::hulls(&*base(&sim)?, &platform)) }

/// Stores compatible with a platform (lot P10.3).
#[tauri::command(async)]
pub fn editor_stores(sim: tauri::State<'_, Sim>, platform: String) -> Result<Vec<StoreChoice>, String> { Ok(ed::stores(&*base(&sim)?, &AppWords, &platform)) }

/// Configurations published for a platform (lot P10.107).
#[tauri::command(async)]
pub fn editor_loadouts(sim: tauri::State<'_, Sim>, platform: String) -> Result<Vec<LoadoutChoice>, String> { Ok(ed::loadouts(&*base(&sim)?, &AppWords, &platform)) }

/// Nations operating a platform (lot P16.8).
#[tauri::command(async)]
pub fn editor_platform_nations(sim: tauri::State<'_, Sim>, platform: String) -> Result<Vec<String>, String> { Ok(ed::platform_nations(&*base(&sim)?, &platform)) }

/// Point 26.16: nation of each unit line of the scenario being edited, as the load computes it.
#[tauri::command(async)]
pub fn editor_unit_nations(sim: tauri::State<'_, Sim>, data: serde_json::Value) -> Result<std::collections::BTreeMap<String, String>, String> {
    ed::unit_nations(&*base(&sim)?, data)
}

/// Checks the scenario: does it build a world?
#[tauri::command(async)]
pub fn editor_check(sim: tauri::State<'_, Sim>, data: serde_json::Value) -> Result<Checked, String> {
    Ok(ed::checked_with(&*base(&sim)?, data)?.1)
}

/// Saves the scenario in the scenarios folder (even when it does not build yet; the check says
/// what is wrong). Returns its id for « New simulation ».
#[tauri::command(async)]
pub fn editor_save(sim: tauri::State<'_, Sim>, data: serde_json::Value, file: String) -> Result<Saved, String> {
    let name = ed::safe_file_name(&file)?;
    ed::save_to(&*base(&sim)?, data, &scenarios_dir().join(name))
}

/// Registry 15.10: saves the scenario as a template, in the templates folder.
#[tauri::command(async)]
pub fn editor_template_save(sim: tauri::State<'_, Sim>, data: serde_json::Value, file: String) -> Result<Saved, String> {
    ed::template_save(&*base(&sim)?, data, &file)
}

/// Registry 15.10: the scenario templates of the folder.
#[tauri::command(async)]
pub fn editor_template_list() -> Result<Vec<TemplateRow>, String> { Ok(ed::template_list()) }

/// Registry 15.10: a new scenario from a template.
#[tauri::command(async)]
pub fn editor_template_open(id: String) -> Result<EditorDoc, String> { ed::template_open(&id) }

/// Lot ED3: detection and weapon reach of a platform (km), for the range circles.
#[tauri::command(async)]
pub fn editor_ranges(sim: tauri::State<'_, Sim>, platform: String) -> Result<Reach, String> { ed::reach(&*base(&sim)?, &platform) }

/// Lot ED3, M15: ten minutes (or `minutes`) of the scenario, `runs` seeds, in the running theatre.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn editor_trial(sim: tauri::State<'_, Sim>, data: serde_json::Value, minutes: Option<f64>, runs: Option<u32>, ai_player: Option<bool>,
                    ai_doctrine: Option<String>, ai_profile: Option<String>) -> Result<Trial, String> {
    let base = base(&sim)?;
    let wall = crate::sim::wall();
    let sim: &Sim = &sim;
    let ai = ai_player.unwrap_or(false).then(|| ed::player_ai(ai_doctrine.as_deref(), ai_profile.as_deref()));
    let mut out = ed::trials(&base, data, minutes, runs.unwrap_or(1), ai, &|e| sim.dress(e))?;
    out.wall_s = wall.elapsed().as_secs_f64();
    Ok(out)
}

/// Point 27.48: a section of the scenario as TOML text (empty when absent).
#[tauri::command(async)]
pub fn editor_section_toml(key: String, value: serde_json::Value) -> Result<String, String> { ed::section_text(&key, value) }

/// Point 27.48: a section read back from TOML text (null when the text is empty).
#[tauri::command(async)]
pub fn editor_section_parse(key: String, text: String) -> Result<serde_json::Value, String> { ed::section_value(&key, &text) }

/// Lot ED3: the group templates of `Documents/STORM/modeles-groupes.toml` (empty when none yet).
#[tauri::command(async)]
pub fn editor_templates() -> Result<Vec<serde_json::Value>, String> { ed::templates() }

/// Writes the group templates to their file; returns its path.
#[tauri::command(async)]
pub fn editor_templates_save(list: Vec<serde_json::Value>) -> Result<String, String> { ed::templates_save(list) }

/// Lot P18.2: loadout templates of the file shared with STORM Editor (`Documents/STORM/gabarits-emports.toml`).
#[tauri::command(async)]
pub fn loadout_templates() -> Result<storm_app_common::loadouts::Templates, String> { storm_app_common::loadouts::templates() }

/// Lot P18.2: adds or replaces a loadout template in the shared file.
#[tauri::command(async)]
pub fn loadout_templates_save(template: storm_app_common::loadouts::LoadoutTemplate) -> Result<storm_app_common::loadouts::Templates, String> { storm_app_common::loadouts::save(template) }

/// Lot P18.2: removes a loadout template from the shared file.
#[tauri::command(async)]
pub fn loadout_templates_remove(platform: String, name: String) -> Result<storm_app_common::loadouts::Templates, String> { storm_app_common::loadouts::remove(&platform, &name) }
