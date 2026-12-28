//! Criterion R9 (no crash on the battery of test scenarios): every scenario shipped with the
//! application is loaded and run, space off and on, and must neither panic nor stall. The other
//! tests only load them (`scenario_format.rs`); this one makes them live.

use storm_core::time::{Tick, TICK_S};
use storm_scenario::file::{load_with, LoadOptions};

fn base() -> storm_data::Base {
    // Lot diffusion 2: the public elements of the 2026-11-28 download (test data, not in the
    // executable), so that the satellites fly the orbits the fingerprints were taken with.
    storm_scenario::orbits::set_orbit_path(Some(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/orbits-2026-11-28.tle").into()));
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

/// Simulated minutes per run: the 2,000-unit storm gets less to keep the test within minutes.
fn minutes_for(units: usize) -> f64 { if units > 1_000 { 5.0 } else { 30.0 } }

#[test]
fn shipped_scenarios_run_without_crash() {
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/scenarios"));
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
    // First tutorial, a shipped file since 28/12/2026 (data/tutorials), run as when it was built in.
    files.push(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/tutorials/tuto-ta-01-police-du-ciel.toml")).to_path_buf());
    files.sort();
    assert!(files.len() >= 13, "built-in scenarios missing: {}", files.len());
    let b = base();
    let mut failures = Vec::new();
    for p in &files {
        let name = p.file_stem().unwrap().to_string_lossy().to_string();
        let text = std::fs::read_to_string(p).unwrap();
        for space in [false, true] {
            let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<(), String> {
                let l = load_with(&text, &b, LoadOptions { space, geopolitics: true })?;
                let mut e = l.engine;
                let units = e.unit_count();
                if units == 0 { return Err("no unit".into()); }
                let minutes = if space { minutes_for(units).min(10.0) } else { minutes_for(units) };
                let end = Tick((minutes * 60.0 / TICK_S) as u64);
                // A minute at a time, stopping at the scenario's own end if it comes first.
                while e.tick() < end && e.ended().is_none() {
                    let before = e.tick();
                    e.run_until(Tick((e.tick().0 + (60.0 / TICK_S) as u64).min(end.0)));
                    if e.tick() <= before && e.ended().is_none() { return Err(format!("stalled at tick {}", before.0)); }
                }
                Ok(())
            }));
            match run {
                Ok(Ok(())) => {}
                Ok(Err(m)) => failures.push(format!("{name} (space {space}): {m}")),
                Err(_) => failures.push(format!("{name} (space {space}): panic")),
            }
        }
    }
    assert!(failures.is_empty(), "scenarios failing:\n{}", failures.join("\n"));
}
