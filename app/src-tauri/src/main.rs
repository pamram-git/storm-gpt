// STORM application shell (lot L0): Tauri window with the MapLibre map, engine reachable by command.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use storm_core::bench::{Bench, BenchConfig};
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

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![engine_check])
        .run(tauri::generate_context!())
        .expect("error while running STORM");
}
