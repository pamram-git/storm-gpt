//! Weapon employment doctrine (point 7.1): rounds per target and firing distance by domain.

use storm_core::engine::weapons::{Aim, Event};
use storm_core::engine::Engine;
use storm_scenario::file::load;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

/// A German frigate (weapons free) and a Russian corvette (weapons held) 20 km apart.
fn duel(doctrine: &str) -> String {
    format!("[scenario]\nname = \"duel\"\nstart = \"2027-06-15T12:00:00Z\"\nseed = 7\n\n\
             [[unit]]\nname = \"Sachsen\"\nplatform = \"dbs:surface:sachsen-f124\"\nside = \"blue\"\nlat = 55.0\nlon = 18.0\nroe = \"libres\"\n\n\
             [[unit]]\nname = \"Soobrazitelny\"\nplatform = \"dbs:surface:steregushchiy\"\nside = \"red\"\nlat = 55.0\nlon = 18.3\nroe = \"tenues\"\n{doctrine}")
}

/// Rounds blue fired at contacts (not at incoming munitions) during `secs` seconds.
fn blue_shots(e: &mut Engine, secs: u64) -> usize {
    for _ in 0..secs * 100 { e.step(); }
    let blue = e.units().into_iter().find(|u| u.side == 0).map(|u| u.id).unwrap();
    e.engagements().iter().filter(|ev| matches!(ev, Event::Launch { shooter, aim: Aim::Contact(_), .. } if *shooter == blue)).count()
}

#[test]
fn without_doctrine_nothing_changes_and_a_doctrine_sets_the_salvo() {
    let b = base();
    let mut plain = load(&duel(""), &b).unwrap().engine;
    let mut empty_side = load(&duel(""), &b).unwrap().engine;
    let n_plain = blue_shots(&mut plain, 15);
    let _ = blue_shots(&mut empty_side, 15);
    assert_eq!(plain.fingerprint(), empty_side.fingerprint());
    assert!(n_plain >= 2, "the frigate fires its default salvo: {n_plain}");
    let one = "\n[[weapon_doctrine]]\nside = \"blue\"\ndomain = \"surface\"\nrounds = 1\n";
    let mut single = load(&duel(one), &b).unwrap().engine;
    let n_one = blue_shots(&mut single, 15);
    assert!(n_one >= 1 && n_one < n_plain, "one round per target: {n_one} against {n_plain}");
}

#[test]
fn a_unit_setting_comes_before_its_side() {
    let b = base();
    let lines = "\n[[weapon_doctrine]]\nside = \"blue\"\ndomain = \"surface\"\nrounds = 2\nrange_pct = 60\n\n\
                 [[weapon_doctrine]]\nside = \"blue\"\nunit = \"Sachsen\"\ndomain = \"surface\"\nrounds = 3\n";
    let mut e = load(&duel(lines), &b).unwrap().engine;
    for _ in 0..5 { e.step(); }
    let id = e.units().into_iter().find(|u| u.side == 0).map(|u| u.id).unwrap();
    let wd = e.weapon_doctrine();
    assert_eq!(wd.rounds(0, id, 1), 3, "the unit's own rounds");
    assert!((wd.range_share(0, id, 1) - 0.6).abs() < 1e-12, "the side's distance");
    assert_eq!(wd.rounds(0, id, 0), 2, "air: the default");
    assert!((wd.range_share(0, id, 0) - 0.85).abs() < 1e-12);
    assert_eq!(wd.rounds(1, id, 1), 3, "a unit setting follows the unit");
}

#[test]
fn bad_lines_are_refused() {
    let b = base();
    assert!(load(&duel("\n[[weapon_doctrine]]\nside = \"green\"\ndomain = \"air\"\n"), &b).is_err());
    assert!(load(&duel("\n[[weapon_doctrine]]\nside = \"blue\"\ndomain = \"space\"\n"), &b).is_err());
    assert!(load(&duel("\n[[weapon_doctrine]]\nside = \"blue\"\ndomain = \"air\"\nrounds = 12\n"), &b).is_err());
    assert!(load(&duel("\n[[weapon_doctrine]]\nside = \"blue\"\ndomain = \"air\"\nrange_pct = 10\n"), &b).is_err());
    assert!(load(&duel("\n[[weapon_doctrine]]\nside = \"red\"\nunit = \"Sachsen\"\ndomain = \"air\"\nrounds = 2\n"), &b).is_err());
}
