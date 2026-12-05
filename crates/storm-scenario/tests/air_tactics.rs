//! Air tactics in a scenario (point 7.2): the `[[air_tactics]]` table sets the side's and the
//! units' options at the start.

use storm_core::engine::airtactics as at;
use storm_scenario::file::load;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

fn duel(extra: &str) -> String {
    format!("[scenario]\nname = \"duel\"\nstart = \"2027-06-15T12:00:00Z\"\nseed = 7\n\n\
             [[unit]]\nname = \"Sachsen\"\nplatform = \"dbs:surface:sachsen-f124\"\nside = \"blue\"\nlat = 55.0\nlon = 18.0\n\n\
             [[unit]]\nname = \"Soobrazitelny\"\nplatform = \"dbs:surface:steregushchiy\"\nside = \"red\"\nlat = 55.0\nlon = 18.3\n{extra}")
}

#[test]
fn the_table_sets_side_and_unit_options() {
    let b = base();
    let lines = "\n[[air_tactics]]\nside = \"blue\"\ncrank = false\nemcon = false\n\n\
                 [[air_tactics]]\nside = \"blue\"\nunit = \"Sachsen\"\ncrank = true\n";
    let mut e = load(&duel(lines), &b).unwrap().engine;
    for _ in 0..5 { e.step(); }
    let blue = e.units().into_iter().find(|u| u.side == 0).unwrap().id;
    let a = e.air_tactics();
    assert_eq!(a.sides.get(&0), Some(&[2, 0, 2, 0]));
    assert!(a.enabled(0, blue, at::CRANK) && !a.enabled(0, blue, at::EMCON) && a.enabled(0, blue, at::NOTCH));
    assert!(a.enabled(1, storm_core::engine::UnitId(u32::MAX), at::CRANK), "red keeps the defaults");
    // Without the table nothing is set and the fingerprint is that of before.
    let mut plain = load(&duel(""), &b).unwrap().engine;
    for _ in 0..5 { plain.step(); }
    assert!(plain.air_tactics().is_empty());
    assert!(load(&duel("\n[[air_tactics]]\nside = \"green\"\ncrank = false\n"), &b).is_err());
    assert!(load(&duel("\n[[air_tactics]]\nside = \"red\"\nunit = \"Sachsen\"\ncrank = false\n"), &b).is_err());
    assert!(load(&duel("\n[[air_tactics]]\nside = \"red\"\nfoo = false\n"), &b).is_err());
}
