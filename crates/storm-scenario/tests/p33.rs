//! P33: use real catalogue loadouts and the automatic engagement loop.
use storm_core::engine::weapons::{Event, WeaponKind};
use storm_core::engine::{Engine, save::Snapshot};
use storm_core::time::Tick;
use storm_scenario::file::{LoadOptions, load_seeded};

#[test]
fn p33_fighter_saves_missiles_for_fast_contacts() {
    let base = storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).unwrap();
    for (platform, speed, count, distance, ammo, altitude) in [
        ("gerbera", 90, 3, 0.02, 200, 1000),
        ("f-16c-block-52", 400, 1, 0.06, 200, 1000),
        ("gerbera", 90, 3, 0.02, 0, 1000),
        ("gerbera", 90, 3, 0.02, 200, 2000),
    ] {
        let scene = format!(r#"
[scenario]
name = "Gun pass"
start = "2027-06-15T12:00:00Z"
seed = 42
[[unit]]
name = "Fighter"
platform = "dbs:aircraft:f-16c-block-52"
side = "blue"
lat = 52.0
lon = 20.0
alt_m = 1000
speed_kt = 400
heading = 0
roe = "libres"
stores = [{{weapon = "dbs:munition:aim-120c", count = 6}}, {{weapon = "dbs:weapon:m61a1", count = {ammo}}}]
[[unit]]
name = "Target"
platform = "dbs:aircraft:{platform}"
side = "red"
lat = {}
lon = 20.0
count = {count}
alt_m = {altitude}
speed_kt = {speed}
heading = 180
roe = "restreintes"
"#, 52.0 + distance);
        let mut e = load_seeded(&scene, &base, LoadOptions { space: false, geopolitics: false }, None).unwrap().engine;
        let id = e.units().into_iter().find(|u| u.side == 0).unwrap().id;
        let rounds = |e: &Engine| e.arsenal(id).unwrap().launchers.iter()
            .filter(|l| e.weapon_model(l.weapon).unwrap().kind == WeaponKind::Gun).map(|l| l.ready).sum::<u32>();
        let before = rounds(&e);
        assert_eq!(before, ammo);
        e.run_until(Tick(1200));
        let snapshot = Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
        let mut resumed = Engine::from_snapshot(&snapshot).unwrap();
        e.run_until(Tick(3000));
        resumed.run_until(Tick(3000));
        assert_eq!(e.fingerprint(), resumed.fingerprint());
        assert_eq!(e.engagements(), resumed.engagements());
        let mut bursts = 0;
        let mut missiles = 0;
        for ev in e.engagements() {
            if let Event::Launch { shooter, weapon, munition, .. } = *ev && shooter == id {
                let w = e.weapon_model(weapon).unwrap();
                if w.kind == WeaponKind::Gun {
                    bursts += 1;
                    assert_eq!(e.engagements().iter().filter(|x| storm_scenario::log::shot_end(x).is_some_and(|(m, _)| m == munition)).count(), 1);
                }
                if w.name.contains("AIM-120C") { missiles += 1; }
            }
        }
        if count > 1 && ammo > 0 {
            assert_eq!(missiles, 0);
            assert_eq!(bursts > 0, altitude == 1000);
            assert_eq!(before - rounds(&e), 20 * bursts);
        } else {
            assert!(missiles > 0, "{platform}: {:?}", e.picture(0).tracks);
            assert_eq!(bursts, 0);
        }
    }
}

#[test]
fn p33_gun_pass_against_a_detected_one_way_drone() {
    use storm_core::engine::{Command, weapons::Aim};
    let base = storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).unwrap();
    let scene = r#"
[scenario]
name = "Drone"
start = "2027-06-15T12:00:00Z"
seed = 42
[[unit]]
name = "Fighter"
platform = "dbs:aircraft:f-16c-block-52"
side = "blue"
lat = 52.0
lon = 20.0
alt_m = 300
speed_kt = 400
heading = 0
roe = "libres"
stores = [{weapon = "dbs:munition:aim-120c", count = 6}, {weapon = "dbs:weapon:m61a1", count = 200}]
[[unit]]
name = "Launcher"
platform = "dbs:ground:geran-2-launcher"
side = "red"
lat = 52.04
lon = 20.0
[[mission]]
name = "Patrol"
side = "blue"
kind = "patrouille-aerienne"
units = ["Fighter"]
zone = { lat = 52.0, lon = 20.0, radius_km = 20 }
alt = 1000
"#;
    let mut e = load_seeded(scene, &base, LoadOptions { space: false, geopolitics: false }, None).unwrap().engine;
    let unit = e.units().into_iter().find(|u| u.side == 1).unwrap().id;
    let aim = Aim::Point { lat: 51.0_f64.to_radians(), lon: 20.0_f64.to_radians(), alt: 0.0 };
    e.submit(Command::Fire { unit, launcher: 0, aim, salvo: 1 });
    e.run_until(Tick(1000));
    let fighter = e.units().into_iter().find(|u| u.side == 0).unwrap().id;
    let snapshot = Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
    let mut resumed = Engine::from_snapshot(&snapshot).unwrap();
    assert!(e.unit(fighter).unwrap().cmd_alt < 1000.0);
    e.run_until(Tick(9000));
    resumed.run_until(Tick(9000));
    assert_eq!(e.fingerprint(), resumed.fingerprint());
    assert_eq!(e.engagements(), resumed.engagements());
    assert_eq!(e.unit(fighter).unwrap().cmd_alt, 1000.0);
    let mut passes = 0;
    for ev in e.engagements() {
        if let Event::Launch { shooter, weapon, munition, aim: Aim::Munition(target), .. } = *ev && shooter != unit {
            assert_eq!(e.weapon_model(weapon).unwrap().kind, WeaponKind::Gun);
            assert!(e.engagements().iter().any(|x| matches!(*x, Event::Intercept { munition: m, target: d, .. } if m == munition && d == target)));
            passes += 1;
        }
    }
    assert!(passes > 0, "{:?}", e.engagements());
}
