//! Local geographic data for the map (lot P2.6): shared with STORM Editor in
//! `storm_app_common::geo` (lot P18.1); the command stays here.

pub use storm_app_common::geo::*;

/// What the map can load from the data folder.
#[tauri::command]
pub fn geo_info() -> GeoInfo { info(&root()) }

/// The map search box (P, 14/12/2026): places of the installed map packs, units and bases of the
/// scenario (sent by the page), coordinates.
#[tauri::command(async)]
pub fn map_search(sim: tauri::State<'_, crate::sim::Sim>, query: String, items: Vec<storm_app_common::mapsearch::Item>, lang: String) -> storm_app_common::mapsearch::Answer {
    let base = sim.base();
    storm_app_common::mapsearch::answer(&root(), &query, items, &lang, base.as_deref())
}
