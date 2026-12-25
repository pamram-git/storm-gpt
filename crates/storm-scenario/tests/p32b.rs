//! P32b: audit the same terminal messages used by the desktop session log.
use std::collections::{BTreeMap, BTreeSet};
use storm_core::engine::weapons::{Event, Loss, Outcome};
use storm_core::time::Tick;
use storm_scenario::log::shot_end;

#[test]
fn p32b_interception_lines_distinguish_hits_from_misses() {
    for (kill, verb) in [(true, "intercepted"), (false, "missed")] {
        let ev = Event::Intercept { t: Tick(100), munition: 67, target: 4, miss: 2.0, kill };
        assert_eq!(shot_end(&ev), Some((67, format!("tick 100 m67 {verb} munition m4"))));
    }
}

#[test]
fn p32b_tutorial_has_one_end_per_launch() {
    use storm_scenario::file::{LoadOptions, load_seeded};
    storm_ai::install();
    let base = storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).unwrap();
    let scene = include_str!("data/ta-09-saturation-varsovie.toml");
    let mut e = load_seeded(scene, &base, LoadOptions { space: false, geopolitics: true }, Some(20271118)).unwrap().engine;
    while e.tick().0 < 720 * 6000 && e.ended().is_none() { e.run_until(Tick(e.tick().0 + 100)); }
    assert!(e.engagements().len() < storm_core::engine::weapons::LOG_MAX);
    let mut launches = BTreeSet::new();
    let mut ends = BTreeMap::new();
    let mut kills = BTreeSet::new();
    let mut down = BTreeSet::new();
    let (mut hits, mut attempts, mut gone, mut effects) = (0, 0, 0, 0);
    for ev in e.engagements() {
        if let Some((id, line)) = shot_end(ev) {
            assert!(ends.insert(id, line).is_none(), "two endings for m{id}");
        }
        match *ev {
            Event::Launch { munition, .. } => assert!(launches.insert(munition)),
            Event::Intercept { target, kill, .. } => {
                attempts += 1;
                if kill { assert!(kills.insert(target), "two kills for m{target}"); }
            }
            Event::Lost { munition, why: Loss::Intercepted, .. } => { down.insert(munition); }
            Event::Lost { why: Loss::TargetGone, .. } => gone += 1,
            Event::Effect { outcome, .. } => {
                effects += 1;
                if outcome != Outcome::Unharmed { hits += 1; }
            }
            Event::OutOfAction { unit, t, .. } | Event::BackInAction { unit, t } => println!("service event {unit:?} at {t:?}: {ev:?}"),
            _ => {}
        }
    }
    println!("launches={} ends={} interceptions={attempts} down={} gone={gone} effects={effects} hits={hits} live={} hash={:016x}",
        launches.len(), ends.len(), down.len(), e.munitions().len(), e.fingerprint());
    for id in [3, 7, 9].map(storm_core::engine::UnitId) {
        let h = e.hull(id).unwrap();
        println!("site {id:?}: {:.3}/{:.3} {:?} {:?}", h.dp_lost, h.dp_max, e.structure(id), e.status(id));
    }
    assert!(attempts > 0 && !kills.is_empty() && hits > 0);
    assert_eq!(kills, down);
    assert!(e.munitions().is_empty());
    assert_eq!(launches, ends.keys().copied().collect());
}
