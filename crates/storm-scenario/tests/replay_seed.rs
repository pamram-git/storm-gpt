//! Lot V0d: replay of a simulation by the player (F-05, F-141) and reuse of its seed (F-172), on
//! scenarios shipped with the application.

use storm_core::engine::save::{Rewind, Snapshot};
use storm_core::time::{Tick, TICK_S};
use storm_scenario::file::{load_seeded, load_with, summary, LoadOptions};

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

fn scenario(name: &str) -> String {
    std::fs::read_to_string(format!("{}/../../data/scenarios/{name}.toml", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

const OPTS: LoadOptions = LoadOptions { space: false, geopolitics: true };

fn minutes(m: f64) -> Tick { Tick((m * 60.0 / TICK_S) as u64) }

/// F-172: without a seed the load is the scenario's own (same fingerprint as before); the
/// scenario's seed given again changes nothing; another seed is the engine's seed.
#[test]
fn a_given_seed_replaces_the_scenarios_seed() {
    let b = base();
    let text = scenario("frappe-mixte");
    let own = summary(&text).unwrap().seed;
    assert_eq!(own, 20270216);
    let run = |seed: Option<u64>| {
        let mut e = load_seeded(&text, &b, OPTS, seed).unwrap().engine;
        e.run_until(minutes(2.0));
        (e.seed(), e.fingerprint())
    };
    let mut plain = load_with(&text, &b, OPTS).unwrap().engine;
    plain.run_until(minutes(2.0));
    assert_eq!(run(None), (own, plain.fingerprint()));
    assert_eq!(run(Some(own)), (own, plain.fingerprint()));
    let other = run(Some(12345));
    assert_eq!(other.0, 12345);
    assert_eq!(run(Some(12345)), other, "the same seed gives the same simulation");
}

/// F-05, F-141: the replay of a scenario with an AI commander, rebuilt from its initial image
/// carried by the save, reaches the run's fingerprint; sent back halfway it shows the units as
/// they were then; the running engine is not touched.
#[test]
fn replay_of_a_scenario_matches_the_run() {
    storm_ai::install();
    let b = base();
    let text = scenario("ia-kaliningrad");
    let mut e = load_with(&text, &b, OPTS).unwrap().engine;
    let origin = e.snapshot().to_bytes();
    let end = minutes(20.0);
    e.run_until(Tick(end.0 / 2));
    let half = (e.units(), e.engagements().len(), e.decisions().len());
    e.run_until(end);
    let fp = e.fingerprint();
    let save = e.snapshot().to_bytes_with(1, Some(&origin));
    let initial = Snapshot::origin_of(&save).unwrap().expect("initial image in the save");
    let journal = Snapshot::from_bytes(&save).unwrap().journal;
    let mut r = Rewind::from_bytes(&initial, journal, end, e.land(), None, None).unwrap();
    while !r.advance(end, 6_000) {}
    assert_eq!(r.engine().fingerprint(), fp);
    r.goto(Tick(end.0 / 2)).unwrap();
    assert_eq!((r.engine().units(), r.engine().engagements().len(), r.engine().decisions().len()), half);
    assert_eq!(e.fingerprint(), fp);
    assert_eq!(e.tick(), end);
}
