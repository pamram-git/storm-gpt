//! Point 26.20: the scenario table `[[sub_reflex]]` (point 26.14) sets the depth reflex of the
//! submarines by side or unit; errors are reported.

use storm_core::engine::UnitId;
use storm_scenario::file::load;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

fn text(extra: &str, b: &storm_data::Base) -> String {
    let sub = b.platforms.iter().find(|p| p.domain == storm_data::Domain::Subsurface && b.physics.contains_key(&p.key)).expect("a submarine in the base").key.clone();
    format!("[scenario]\nname = \"reflex\"\nstart = \"2027-06-15T12:00:00Z\"\nseed = 7\n\n\
             [[unit]]\nname = \"S1\"\nplatform = \"{sub}\"\nside = \"blue\"\nlat = 56.0\nlon = 18.0\nalt_m = -60\n\n\
             [[unit]]\nname = \"S2\"\nplatform = \"{sub}\"\nside = \"blue\"\nlat = 56.1\nlon = 18.0\nalt_m = -60\n\n\
             [[unit]]\nname = \"R1\"\nplatform = \"{sub}\"\nside = \"red\"\nlat = 57.0\nlon = 18.0\nalt_m = -60\n{extra}")
}

#[test]
fn the_sub_reflex_table_sets_the_reflex_by_side_and_unit() {
    let b = base();
    let extra = "\n[[sub_reflex]]\nside = \"blue\"\ndepth = false\n\n[[sub_reflex]]\nside = \"bleu\"\nunit = \"S2\"\ndepth = true\n";
    let l = load(&text(extra, &b), &b).unwrap();
    let mut e = l.engine;
    for _ in 0..5 { e.step(); }
    let id = |n: &str| UnitId(*l.names.iter().find(|(_, x)| x.as_str() == n).unwrap().0);
    let sr = e.sub_reflex();
    assert_eq!(sr.sides.get(&0), Some(&2), "blue side off");
    assert_eq!(sr.units.get(&id("S2")), Some(&1), "S2 on");
    assert!(!e.sub_reflex_on(id("S1")) && e.sub_reflex_on(id("S2")) && e.sub_reflex_on(id("R1")), "red keeps the default");
    // Without the table, every submarine has its reflex on (default).
    let l = load(&text("", &b), &b).unwrap();
    let mut e = l.engine;
    for _ in 0..5 { e.step(); }
    assert!(e.sub_reflex().sides.is_empty() && e.sub_reflex().units.is_empty());
    // Errors: unknown side, unknown unit, unit of the other side, unknown key.
    for bad in ["\n[[sub_reflex]]\nside = \"green\"\ndepth = true\n", "\n[[sub_reflex]]\nside = \"blue\"\nunit = \"Nobody\"\ndepth = true\n",
                "\n[[sub_reflex]]\nside = \"blue\"\nunit = \"R1\"\ndepth = true\n", "\n[[sub_reflex]]\nside = \"blue\"\ndepth = true\nfoo = 1\n"] {
        assert!(load(&text(bad, &b), &b).is_err(), "{bad}");
    }
}
