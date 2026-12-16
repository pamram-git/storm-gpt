//! Point 7.7 (lot M26): delegation of a component to the AI and allies commanded by the AI.

use storm_core::engine::save::Snapshot;
use storm_core::engine::{Engine, Motion, UnitId};
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const AIAI: &str = include_str!("../../../data/scenarios/test-ia-contre-ia.toml");

/// test-ia-contre-ia with the blue commander given `extra` lines (scope keys) after its doctrine.
/// The file is read with Unix line ends: a Windows checkout (CRLF) left the key unmatched, the
/// scope was never set and both tests failed on Windows only.
fn with_scope(extra: &str) -> String {
    let src = AIAI.replace("\r\n", "\n");
    let text = src.replacen("doctrine = \"otan\"\n", &format!("doctrine = \"otan\"\n{extra}"), 1);
    assert_ne!(text, src, "the blue doctrine line of test-ia-contre-ia was not found");
    text
}

fn load(extra: &str) -> storm_scenario::file::Loaded {
    storm_scenario::file::load(&with_scope(extra), &base()).expect("scenario")
}

fn blue_with_mission(e: &Engine) -> Vec<storm_core::engine::Unit> {
    e.units().into_iter().filter(|u| u.side == 0 && e.mission_of(u.id).is_some()).collect()
}

#[test]
fn an_air_component_delegated_leaves_the_rest_of_the_side_alone() {
    let l = load("domains = [\"air\"]\n");
    let mut e = l.engine;
    let ground: Vec<(UnitId, f64, f64)> = e.units().iter().filter(|u| u.side == 0 && matches!(u.motion, Motion::Ground(_))).map(|u| (u.id, u.lat, u.lon)).collect();
    assert!(!ground.is_empty());
    assert!(e.ai_commands(e.units().iter().find(|u| u.side == 0 && matches!(u.motion, Motion::Air(_))).unwrap().id));
    assert!(!e.ai_commands(ground[0].0));
    e.run_until(Tick(100 * 1800));
    let busy = blue_with_mission(&e);
    assert!(busy.iter().any(|u| matches!(u.motion, Motion::Air(_))), "the AI flies the air missions");
    assert!(busy.iter().all(|u| matches!(u.motion, Motion::Air(_))), "nothing else gets a mission");
    // The ground units stay where the player left them.
    for (id, lat, lon) in &ground {
        let u = e.unit(*id).unwrap();
        assert!(storm_core::engine::motion::distance(u.lat, u.lon, *lat, *lon) < 1.0, "{id:?} moved");
    }
    // Missions of the AI only, recorded in its scope.
    let scope = e.ai_scope(0).unwrap().clone();
    assert!(!scope.missions.is_empty());
    assert!(e.missions().values().filter(|m| m.side == 0).all(|m| scope.missions.contains(&m.id)));
    // Saved and resumed bit for bit.
    let snap = Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
    let mut c = Engine::from_snapshot(&snap).unwrap();
    assert_eq!(c.ai_scope(0), Some(&scope));
    e.run_until(Tick(100 * 2400));
    c.run_until(Tick(100 * 2400));
    assert_eq!(e.fingerprint(), c.fingerprint());
    // Taken back: no commander on blue any more.
    e.detach_commander(0);
    assert_eq!(e.ai_sides(), vec![1]);
    assert!(e.ai_scope(0).is_none() && !e.ai_commands(ground[0].0));
}

#[test]
fn allies_of_one_nation_are_commanded_by_the_ai_and_the_others_not() {
    let l = load("nations = [\"US\"]\n");
    let us: Vec<u32> = l.unit_nations.iter().filter(|(_, n)| n.as_str() == "US").map(|(i, _)| *i).collect();
    assert!(!us.is_empty(), "{:?}", l.unit_nations.values().collect::<std::collections::BTreeSet<_>>());
    let mut e = l.engine;
    e.run_until(Tick(100 * 1800));
    let busy = blue_with_mission(&e);
    assert!(!busy.is_empty());
    assert!(busy.iter().all(|u| us.contains(&u.id.0)), "only US units get missions");
    // An unknown nation is refused at load.
    assert!(storm_scenario::file::load(&with_scope("nations = [\"XX\"]\n"), &base()).is_err());
}
