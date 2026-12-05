//! Lot M26 (point 26.22): the weapon-locating radars of the base are registered by the loader.

use storm_core::engine::{Engine, Motion, UnitId, UnitSpec};
use storm_scenario::models::{fit_sensors, weapon_locator};

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

#[test]
fn the_kind_suffixes_give_the_locating_ranges() {
    assert_eq!(weapon_locator("radar-ground-surveillance-wl45000-wls23000"), Some((45_000.0, 23_000.0)));
    assert_eq!(weapon_locator("radar-ground-air-search-scan1.00-wl100000"), Some((100_000.0, 0.0)));
    assert_eq!(weapon_locator("radar-ground-air-search"), None);
    assert_eq!(weapon_locator("esm-naval-wl5"), None);
}

#[test]
fn the_zoopark_is_a_weapon_locator_switched_on() {
    let base = base();
    let p = base.platforms.iter().find(|p| p.key == "dbs:ground:zoopark-1m").expect("zoopark");
    let mut e = Engine::new(1);
    e.spawn(UnitSpec { id: UnitId(1), side: 1, platform: 0, lat: 0.96, lon: 0.35, alt: 0.0, hdg: 0.0, max_speed: 10.0,
        motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    fit_sensors(&mut e, &base, &mut Default::default(), UnitId(1), p, None).unwrap();
    let wl = e.weapon_locating();
    let f = e.fits(UnitId(1)).iter().find(|f| wl.models.contains_key(&f.model)).copied().expect("a locating radar");
    let loc = wl.models[&f.model];
    assert_eq!((loc.range, loc.shell), (45_000.0, 23_000.0));
    assert!(f.on, "kept radiating");
}
