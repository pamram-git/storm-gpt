//! Local geographic data for the map (lot P2.6): shared with STORM Editor in
//! `storm_app_common::geo` (lot P18.1); the command stays here.

pub use storm_app_common::geo::*;

/// What the map can load from the data folder.
#[tauri::command]
pub fn geo_info() -> GeoInfo { info(&root()) }
