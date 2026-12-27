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

/// Registry 24.20: contacts seen by a reconnaissance drone are not exact. The attack still ends
/// (hit or miss) on a halted and on a moving vehicle, and a hit on a tank goes through its armour.
#[test]
fn fpv_attack_resolves_on_contacts_reported_by_an_observer() {
    let base = storm_data::Base::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).unwrap();
    let mut armour_hits = 0;
    // The moving tank starts closer: the battery of the drone lasts about 7 km at full speed.
    for (lat, extra) in [(54.03, ""), (54.012, "goto = [54.12, 20.0]\n")] {
        let (mut hits, mut misses, mut offset) = (0, 0, 0.0_f64);
        for seed in 1..=16u64 {
            let text = format!(r#"
[scenario]
name = "FPV on reported contacts"
start = "2027-06-15T12:00:00Z"
seed = {seed}

[[unit]]
name = "Observer"
platform = "dbs:aircraft:leleka-100"
side = "blue"
lat = 54.01
lon = 20.0
alt_m = 600

[[unit]]
name = "Test FPV"
platform = "dbs:aircraft:fpv-ua"
side = "blue"
lat = 54.0
lon = 20.0
alt_m = 100

[[unit]]
name = "Tank"
platform = "dbs:ground:t-72b3"
side = "red"
lat = {lat}
lon = 20.0
{extra}"#);
            let mut loaded = load(&text, &base).unwrap();
            let id = |name: &str| UnitId(*loaded.names.iter().find(|(_, n)| n.as_str() == name).unwrap().0);
            let (fpv, tank) = (id("Test FPV"), id("Tank"));
            let e = &mut loaded.engine;
            let mut contact = None;
            for k in 1..=60 {
                e.run_until(Tick(k * 100));
                contact = e.picture(0).track_of(tank).filter(|x| x.solved).map(|x| x.contact);
                if contact.is_some_and(|c| e.can_attack(fpv, c)) { break; }
            }
            let Some(contact) = contact else { continue };
            e.submit(Command::Attack { unit: fpv, contact });
            let mut end = None;
            for _ in 0..180 {
                e.run_until(Tick(e.tick().0 + 100));
                end = e.engagements().iter().find_map(|x| if let Event::Fpv { success, .. } = x { Some(*success) } else { None });
                if end.is_some() || !e.unit(fpv).unwrap().alive { break; }
            }
            let (u, q) = (e.unit(fpv).unwrap(), e.unit(tank).unwrap());
            // Shot down on its way: no result, as for any aircraft.
            assert!(end.is_some() || !u.alive, "seed {seed} {extra}: the attack never ends");
            match end { Some(true) => hits += 1, Some(false) => misses += 1, None => continue }
            assert!(!u.alive);
            offset = offset.max(storm_core::engine::motion::distance(u.lat, u.lon, q.lat, q.lon));
            e.run_until(Tick(e.tick().0 + 200));
            armour_hits += e.engagements().iter().filter(|x| matches!(x, Event::DirectResult { shooter, target,
                result: storm_core::engine::combat::HitResult::Hit { pen, .. }, .. } if *shooter == fpv && *target == tank && *pen > 0.3)).count();
        }
        println!("extra {extra:?}: {hits} hits, {misses} misses, contact error up to {offset:.0} m");
        assert!(hits > 0 && misses > 0);
    }
    assert!(armour_hits > 0);
}
