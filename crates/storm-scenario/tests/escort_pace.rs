//! Registry 46.13 and 46.14 (tutorial 1, 18-19/12/2026): an escort keeps pace with the aircraft it
//! escorts on its derived plan (it flew at its own transit speed, reached the target point 20 min
//! ahead, waited there down to its bingo and went home before the Il-20M arrived), and an aircraft
//! whose ordered speed takes all its thrust climbs at cruise speed (the Il-20M flew its 1 000 km
//! transit at 340 m).

use storm_core::engine::{Task, UnitId};
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

#[test]
fn an_escort_keeps_pace_with_its_package_up_to_the_target() {
    let text = include_str!("../../../data/scenarios/tuto-ta-01-police-du-ciel.toml");
    let a = "name = \"Escorte sur la Baltique\"\nkind = \"reconnaissance\"\nunits = [\"Flanker 1\", \"Flanker 2\"]\nzone = { lat = 58.40, lon = 20.30, radius_km = 10 }\nalt = 8000\nwaypoints = [\n  { lat = 57.40, lon = 20.60, alt_m = 8000 },\n]";
    assert!(text.contains(a), "the tutorial's escort mission changed");
    let text = text.replace(a, "name = \"Escorte sur la Baltique\"\nkind = \"escorte\"\nlead = \"Vol de renseignement\"\nunits = [\"Flanker 1\", \"Flanker 2\"]");
    let l = storm_scenario::file::load(&text, &base()).expect("scenario");
    let id = |n: &str| UnitId(l.names.iter().find(|(_, x)| x.as_str() == n).map(|(i, _)| *i).expect("unit"));
    let (coot, f1) = (id("Coot"), id("Flanker 1"));
    let mut e = l.engine;
    let (zlat, zlon) = (59.95_f64.to_radians(), 25.40_f64.to_radians());
    let mut climbed = false;
    for k in 1..=120 {
        e.run_until(Tick(k * 100 * 60));
        let c = e.unit(coot).expect("coot");
        if c.alt > 7000.0 { climbed = true; }
        let to_zone = storm_core::engine::motion::distance(c.lat, c.lon, zlat, zlon);
        let f = e.unit(f1).expect("flanker");
        if k > 20 && to_zone > 30_000.0 {
            // On the way: the escort stays with the Il-20M (within 40 km) and does not go home.
            let gap = storm_core::engine::motion::distance(c.lat, c.lon, f.lat, f.lon);
            assert!(gap < 40_000.0 && f.task != Task::ReturnToBase, "t {} min: escort {gap:.0} m from its package, {:?}", k, f.task);
        }
        if to_zone < 20_000.0 {
            assert!(climbed, "the Il-20M never climbed to its transit altitude");
            let gap = storm_core::engine::motion::distance(c.lat, c.lon, f.lat, f.lon);
            assert!(gap < 40_000.0, "escort {gap:.0} m away when the package reached its target");
            return;
        }
    }
    panic!("the Il-20M did not reach its zone in 2 h");
}
