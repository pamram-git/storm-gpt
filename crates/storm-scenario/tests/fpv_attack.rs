//! Registry 24.20: the compiled base gives the player a one-use FPV action.

use std::path::Path;
use storm_core::engine::{Command, UnitId, weapons::{Event, WeaponKind}};
use storm_core::rng::{Stream, uniform};
use storm_core::time::Tick;
use storm_scenario::{file::load, i18n::Lang, log::lines};

#[test]
fn fpv_attack_loads_from_the_base_and_logs_in_both_languages() {
    let base = storm_data::Base::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).unwrap();
    let scenario = r#"
[scenario]
name = "FPV game action"
start = "2027-06-15T12:00:00Z"
seed = SEED

[[unit]]
name = "Test FPV"
platform = "dbs:aircraft:fpv-ua"
side = "blue"
lat = 54.0
lon = 20.0
alt_m = 100

[[unit]]
name = "Test ground target"
platform = "dbs:ground:92n6e"
side = "red"
lat = 54.0
lon = 20.0
"#;
    let load_seed = |seed: u64| load(&scenario.replace("SEED", &seed.to_string()), &base).unwrap();
    let probe = load_seed(1);
    let id = |name| UnitId(*probe.names.iter().find(|(_, n)| n.as_str() == name).unwrap().0);
    let fpv = id("Test FPV");
    let target = id("Test ground target");
    let seed = (0..100).find(|&seed| uniform(seed, Stream::Fpv, u64::from(fpv.0), u64::from(target.0), 0) < 0.4).unwrap();
    let mut loaded = load_seed(seed);
    let e = &mut loaded.engine;
    let launcher = &e.arsenal(fpv).unwrap().launchers[0];
    let model = e.weapon_model(launcher.weapon).unwrap();
    assert_eq!(model.kind, WeaponKind::Fpv);
    assert!(model.damage > 0.0);
    assert_eq!(model.range_max, [0.0; 4]);
    let contact = e.add_planned_target(0, target).unwrap();
    assert!(e.can_attack(fpv, contact));
    e.submit(Command::Attack { unit: fpv, contact });
    e.run_until(Tick(30));
    assert!(e.engagements().iter().any(|ev| matches!(ev, Event::Fpv { unit, target: hit, success: true, .. } if *unit == fpv && *hit == target)));
    assert!(!e.unit(fpv).unwrap().alive);
    for (lang, words) in [(Lang::En, "resolves its FPV attack"), (Lang::Fr, "réussit son attaque FPV")] {
        let journal = lines(e, &loaded.names, &|_| String::new(), Some(0), 20, lang);
        assert!(journal.iter().any(|line| line.text.contains(words)), "{journal:?}");
    }
}
