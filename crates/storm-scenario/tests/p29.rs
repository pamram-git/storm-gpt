//! P29 game rules. Exercise both shot paths with the compiled catalogue.
use storm_core::engine::{Command, UnitId, airtactics::PROFILE, weapons::{Aim, Event}};
use storm_core::time::Tick;
use storm_scenario::file::load;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).unwrap()
}

const SCENE: &str = r#"
[scenario]
name = "P29"
start = "2027-03-10T12:00:00Z"
seed = 1

[[unit]]
name = "Scout"
platform = "dbs:aircraft:mq-9a"
loadout = "hellfire-8"
side = "blue"
lat = 0.0
lon = 0.0
alt_m = 6000

[[unit]]
name = "Tank"
platform = "dbs:ground:t-90m"
side = "red"
lat = 0.005
lon = 0.0

[[unit]]
name = "Rotor"
platform = "dbs:aircraft:ah-64e"
loadout = "anti-armor"
side = "blue"
lat = 0.02
lon = 0.0
alt_m = 100
"#;

#[test]
fn p29_scout_keeps_mission_height_and_is_outside_ground_burst_range() {
    let mut e = load(SCENE, &base()).unwrap().engine;
    e.submit(Command::Fire { unit: UnitId(2), launcher: 0, aim: Aim::Unit(UnitId(1)), salvo: 1 });
    e.run_until(Tick(30));
    assert!(!e.engagements().iter().any(|ev| matches!(ev, Event::Launch { shooter: UnitId(2), .. })));
    assert!(!e.air_tactic_on(UnitId(1), PROFILE));
    assert!(e.air_tactic_on(UnitId(3), PROFILE));
    assert!(e.unit(UnitId(1)).unwrap().alt > 5900.0);
}

#[test]
fn p29_passive_self_mark_and_direct_mark() {
    let mut e = load(SCENE, &base()).unwrap().engine;
    for id in [UnitId(1), UnitId(3)] {
        let mut fits = e.fits(id).to_vec();
        for f in &mut fits { f.on = false; }
        e.fit_sensors(id, fits).unwrap();
    }
    let launcher = e.arsenal(UnitId(1)).unwrap().launchers.iter().position(|l| e.weapon_model(l.weapon).unwrap().name.contains("Hellfire")).unwrap();
    let gun = e.vehicle(UnitId(3)).unwrap().guns.iter().position(|g| e.direct_model(g.model).unwrap().name.contains("Hellfire")).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: launcher.try_into().unwrap(), aim: Aim::Unit(UnitId(2)), salvo: 1 });
    e.submit(Command::FireAt { unit: UnitId(3), target: UnitId(2), gun: gun.try_into().unwrap(), round: None });
    e.run_until(Tick(110));
    for id in [1, 3] {
        assert!(e.decisions().iter().any(|d| d.text == format!("@mis.p28_mark|{id}|{id}")), "{:?}", e.decisions());
    }
    assert!(e.engagements().iter().any(|ev| matches!(ev, Event::Launch { shooter: UnitId(1), .. })));
    assert!(e.battlefield().shots.iter().any(|s| s.shooter == UnitId(3)));
}

/// Optional four-hour replay. Count logged refusals (P28 groups repeats),
/// track the two independent shot id spaces and sample altitude every second.
#[test]
#[ignore = "three full tutorial replays"]
fn p29_report() {
    use std::collections::BTreeSet;
    use storm_core::engine::{Task, combat::HitResult, weapons::Outcome};
    use storm_scenario::file::{LoadOptions, load_seeded};
    storm_ai::install();
    let b = base();
    let scene = include_str!("../../../gpt/p29/tuto-ta-07b-appui-suwalki-preparee.toml");
    for seed in 20271014..=20271016 {
        let mut e = load_seeded(scene, &b, LoadOptions { space: false, geopolitics: true }, Some(seed)).unwrap().engine;
        let mut spans = [(f64::INFINITY, f64::NEG_INFINITY); 2];
        let mut launched = BTreeSet::new();
        let mut hits = BTreeSet::new();
        let mut kord = BTreeSet::new();
        let mut seen = 0;
        while e.ended().is_none() && e.tick().0 < 4 * 360_000 {
            e.run_until(Tick(e.tick().0 + 100));
            for (i, (low, high)) in spans.iter_mut().enumerate() {
                let u = e.unit(UnitId(14 + i as u32)).unwrap();
                if u.alive && !matches!(u.task, Task::Grounded { .. } | Task::ReturnToBase) {
                    *low = low.min(u.alt);
                    *high = high.max(u.alt);
                }
            }
            let events = e.engagements();
            for ev in &events[seen.min(events.len())..] {
                match *ev {
                    Event::Launch { munition, weapon, aim, .. } => {
                        let name = &e.weapon_model(weapon).unwrap().name;
                        if name.contains("Hellfire") { launched.insert((false, munition)); }
                        if name.contains("Kord") && matches!(aim, Aim::Unit(UnitId(14 | 15))) { kord.insert(munition); }
                    }
                    Event::DirectShot { shot, model, .. } if e.direct_model(model).unwrap().name.contains("Hellfire") => { launched.insert((true, shot)); }
                    Event::DirectResult { shot, result: HitResult::Hit { .. }, .. } => { hits.insert((true, shot)); }
                    Event::Effect { munition, outcome: Outcome::Impact, .. } => { hits.insert((false, munition)); }
                    _ => {}
                }
            }
            seen = events.len();
            assert!(seen < storm_core::engine::weapons::LOG_MAX, "check event log retention");
        }
        let count = |key: &str| e.decisions().iter().filter(|d| d.text.contains(key) && d.text.contains("Hellfire")).count();
        let lost = |side| e.units().iter().filter(|u| !u.alive && u.side == side).count();
        println!("seed={seed} min={} fired={} refused={} mark_lost={} hits={} alt={spans:.1?} blue={} red={} kord={} hash={:016x}",
            e.tick().0 / 6000, launched.len(), count("p28_blocked"), count("p28_lost"), launched.intersection(&hits).count(), lost(0), lost(1), kord.len(), e.fingerprint());
    }
}
