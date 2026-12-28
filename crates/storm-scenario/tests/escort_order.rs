//! Registry 46.16 (P, 19/12/2026, tutorial 1): an escort order. Two Typhoons ordered to escort a
//! hostile contact keep station on it (mostly within 3 km; never beyond 12 km while it orbits)
//! until told otherwise, and an order of route
//! ends it; a ship escorts another of its side; the order is kept in a save.

use storm_core::engine::follow::FollowTarget;
use storm_core::engine::{Command, UnitId};
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

#[test]
fn typhoons_escort_a_hostile_contact_until_ordered_away() {
    let text = include_str!("../../../data/tutorials/tuto-ta-01-police-du-ciel.toml");
    let l = storm_scenario::file::load(text, &base()).expect("scenario");
    let id = |n: &str| UnitId(l.names.iter().find(|(_, x)| x.as_str() == n).map(|(i, _)| *i).expect("unit"));
    let (r1, r2, coot) = (id("Rambo 1"), id("Rambo 2"), id("Coot"));
    let mut e = l.engine;
    // Let the Il-20M come up the Baltic, the Typhoons scramble and the E-3 track it.
    let mut t = 0;
    let contact = loop {
        t += 60;
        assert!(t < 4 * 3600, "no confirmed track of the Il-20M");
        e.run_until(Tick(t * 100));
        // Within 200 km of Ämari, where the Typhoons wait on alert, well inside the radar cover
        // (registry 46.6: farther out the Il-20M may leave it and its contact be lost).
        let near = |tr: &&storm_core::engine::sense::Track| storm_core::engine::motion::distance(tr.lat, tr.lon, 59.26_f64.to_radians(), 24.21_f64.to_radians()) < 200_000.0;
        if let Some(c) = e.picture(0).confirmed().filter(near).find(|tr| tr.src == coot).map(|tr| tr.contact) { break c; }
    };
    // Weapons hold, as the tutorial tells the player (event « Règles d'engagement »): since the
    // air-combat revision of 20/12/2026 (v0.0.193 to v0.0.197: shots judged on the aircraft behind
    // the contact), Typhoons left on the default rules (tight) engage the identified Il-20M on
    // their own and shoot it down, and the escort order ends with its contact.
    for u in [r1, r2] { e.submit(Command::SetRoe { unit: u, level: storm_core::engine::weapons::RoeLevel::Hold }); }
    for u in [r1, r2] { e.submit(Command::Follow { unit: u, target: FollowTarget::Contact(contact) }); }
    e.run_until(Tick((t + 1) * 100));
    assert_eq!(e.follow_of(r1), Some(FollowTarget::Contact(contact)), "the order was refused");
    // Over the last 10 of 50 min, both are on its wing.
    let mut close = 0;
    for k in 1..=50 {
        e.run_until(Tick((t + 60 * k) * 100));
        if k >= 40 {
            for u in [r1, r2] {
                let x = e.unit(u).expect("typhoon");
                // Station kept on the contact it escorts (the picture may have given the Il-20M,
                // flying with its Su-30 escort, another number on the way).
                let Some(FollowTarget::Contact(now)) = e.follow_of(u) else { panic!("t+{k} min: escort order lost") };
                let tr = e.picture(0).tracks.get(&now).cloned().expect("track");
                let d = storm_core::engine::motion::distance(x.lat, x.lon, tr.lat, tr.lon);
                if d < 3_000.0 { close += 1; }
                // In the Il-20M's tight orbit (112 m/s) a fighter swings wide of it, never far.
                assert!(d < 12_000.0, "t+{k} min: escort {d:.0} m from its contact");
            }
        }
    }
    // P45 (28/12/2026): 8 rather than 12. The count is taken at 22 instants of a chaotic chase
    // (v0.0.235 passed with exactly 12); the contact now starts again from each radar fix that
    // falls outside its gate instead of opening a new number, so it no longer drifts with the
    // poor optical fixes of the Typhoons in between, and they swing a little wider of it.
    assert!(close >= 8, "the Typhoons were within 3 km of their contact only {close} times of 22");
    // The order is kept in a save.
    let bytes = e.snapshot().to_bytes();
    let snap = storm_core::engine::save::Snapshot::from_bytes(&bytes).expect("read");
    let back = storm_core::engine::Engine::from_snapshot(&snap).expect("load");
    assert_eq!(back.follow_of(r1), Some(FollowTarget::Contact(contact)));
    // An order of route ends it.
    let x = e.unit(r1).unwrap();
    e.submit(Command::Goto { unit: r1, lat: x.lat - 0.01, lon: x.lon, speed: 250.0 });
    e.run_until(Tick((t + 60 * 51) * 100));
    assert_eq!(e.follow_of(r1), None);
    assert!(e.follow_of(r2).is_some());
}

#[test]
fn a_frigate_escorts_the_carrier_astern() {
    let text = include_str!("../../../data/scenarios/groupe-aeronaval.toml");
    let l = storm_scenario::file::load(text, &base()).expect("scenario");
    let id = |n: &str| UnitId(l.names.iter().find(|(_, x)| x.as_str() == n).map(|(i, _)| *i).expect("unit"));
    let (cdg, forbin) = (id("Charles de Gaulle"), id("Forbin"));
    let mut e = l.engine;
    e.submit(Command::Follow { unit: forbin, target: FollowTarget::Unit(cdg) });
    let c = e.unit(cdg).unwrap();
    e.submit(Command::Goto { unit: cdg, lat: c.lat + 0.004, lon: c.lon + 0.006, speed: 9.0 });
    e.run_until(Tick(100 * 3600));
    assert_eq!(e.follow_of(forbin), Some(FollowTarget::Unit(cdg)));
    let (c, f) = (e.unit(cdg).unwrap(), e.unit(forbin).unwrap());
    let d = storm_core::engine::motion::distance(c.lat, c.lon, f.lat, f.lon);
    assert!((1_000.0..6_000.0).contains(&d), "the Forbin is {d:.0} m from the carrier after an hour");
}
