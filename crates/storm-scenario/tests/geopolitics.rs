//! Geopolitics (lot P12.1): switch, territories, escalation requests, save and resume.

use storm_core::engine::{save::Snapshot, Command, Engine};
use storm_core::math::DEG;
use storm_scenario::file::{load, load_with, LoadOptions};

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const KAL: &str = include_str!("../../../data/scenarios/ia-kaliningrad.toml");
const ON: LoadOptions = LoadOptions { space: false, geopolitics: true };

fn run(e: &mut Engine, ticks: u64) { for _ in 0..ticks { e.step(); } }

/// The Kaliningrad scenario with a geopolitics section.
fn with_geo(extra: &str) -> String { format!("{KAL}\n[geopolitics]\ndelay_h = 1.0\n{extra}") }

#[test]
fn without_the_section_or_the_option_nothing_changes() {
    let b = base();
    let mut a = load(KAL, &b).unwrap().engine;
    let mut c = load_with(KAL, &b, ON).unwrap().engine;
    let mut d = load_with(&with_geo(""), &b, LoadOptions { space: false, geopolitics: false }).unwrap().engine;
    assert!(!a.geopolitics_enabled() && !c.geopolitics_enabled() && !d.geopolitics_enabled());
    run(&mut a, 2000);
    run(&mut c, 2000);
    run(&mut d, 2000);
    assert_eq!(a.fingerprint(), c.fingerprint());
    assert_eq!(a.fingerprint(), d.fingerprint());
}

#[test]
fn territories_come_from_the_countries_of_the_units() {
    let b = base();
    let e = load_with(&with_geo(""), &b, ON).unwrap().engine;
    let g = e.geopolitics();
    assert!(g.enabled);
    assert!(g.territory[1].countries.contains(&"RU".to_string()), "red: {:?}", g.territory[1].countries);
    assert!(g.territory[0].countries.contains(&"PL".to_string()), "blue: {:?}", g.territory[0].countries);
    assert_eq!(g.owner(54.71 * DEG, 20.51 * DEG), Some(1), "Kaliningrad");
    assert_eq!(g.owner(53.5 * DEG, 21.0 * DEG), Some(0), "north-east Poland");
    assert_eq!(g.owner(55.5 * DEG, 19.0 * DEG), None, "Baltic Sea");
    assert_eq!(g.sides[0].allowed, 1);
}

#[test]
fn scenario_sets_levels_countries_and_polygons() {
    let b = base();
    let extra = "[[geopolitics.side]]\nside = \"blue\"\nlevel = \"conflit limité\"\nadd = [\"SE\"]\n\n\
                 [[geopolitics.side]]\nside = \"red\"\nlevel = 3\npolygon = [[[18.0, 55.0], [18.6, 55.0], [18.6, 55.4], [18.0, 55.4]]]\n";
    let e = load_with(&with_geo(extra), &b, ON).unwrap().engine;
    let g = e.geopolitics();
    assert_eq!((g.sides[0].allowed, g.sides[1].allowed), (2, 3));
    assert_eq!(g.owner(57.5 * DEG, 18.5 * DEG), Some(0), "Gotland, added to blue");
    assert_eq!(g.owner(55.2 * DEG, 18.3 * DEG), Some(1), "polygon at sea, added to red");
    assert!(load_with(&with_geo("[[geopolitics.side]]\nside = \"red\"\nlevel = \"guerre\"\n"), &b, ON).is_err());
    assert!(load_with(&with_geo("[[geopolitics.side]]\nside = \"red\"\nadd = [\"XX\"]\n"), &b, ON).is_err());
}

#[test]
fn escalation_is_granted_after_the_delay_or_refused_without_legitimacy() {
    let b = base();
    let mut e = load_with(&with_geo(""), &b, ON).unwrap().engine;
    e.submit(Command::RequestEscalation { side: 0 });
    run(&mut e, 200);
    assert!(e.geopolitics().sides[0].request.is_some());
    // A second request while one waits is refused.
    e.submit(Command::RequestEscalation { side: 0 });
    run(&mut e, 30 * 60 * 100);
    assert_eq!(e.geopolitics().sides[0].allowed, 1, "not before the delay (1 h)");
    run(&mut e, 31 * 60 * 100);
    assert_eq!(e.geopolitics().sides[0].allowed, 2);
    assert!(e.geopolitics().sides[0].request.is_none());
    // Going down is at once.
    e.submit(Command::RequestDeescalation { side: 0 });
    run(&mut e, 200);
    assert_eq!(e.geopolitics().sides[0].allowed, 1);
    // A threshold above the starting legitimacy: refused.
    let mut r = load_with(&with_geo("legitimacy_min = 90\n"), &b, ON).unwrap().engine;
    r.submit(Command::RequestEscalation { side: 1 });
    run(&mut r, 61 * 60 * 100 + 1000);
    assert_eq!(r.geopolitics().sides[1].allowed, 1);
    use storm_core::engine::geopol::GeoKind;
    assert!(r.geopolitics().events.iter().any(|ev| ev.kind == GeoKind::Refused && ev.side == 1));
}

#[test]
fn geopolitics_survives_save_and_replay() {
    let b = base();
    let mut a = load_with(&with_geo(""), &b, ON).unwrap().engine;
    a.submit(Command::RequestEscalation { side: 1 });
    run(&mut a, 3000);
    let snap = Snapshot::from_bytes(&a.snapshot().to_bytes()).unwrap();
    let mut c = Engine::from_snapshot(&snap).unwrap();
    c.set_land(a.land());
    assert_eq!(c.geopolitics(), a.geopolitics());
    run(&mut a, 61 * 60 * 100);
    run(&mut c, 61 * 60 * 100);
    assert_eq!(a.geopolitics().sides[1].allowed, 2);
    assert_eq!(a.fingerprint(), c.fingerprint());
}
