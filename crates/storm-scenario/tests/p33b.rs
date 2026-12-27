//! P33b and P39b: site defence uses the side's radar picture against an incoming drone.
use storm_core::engine::{Command, weapons::{Aim, Event, WeaponKind}};
use storm_core::time::Tick;
use storm_scenario::file::{LoadOptions, load_seeded};

#[test]
fn p33b_site_engages_a_slow_drone_seen_by_another_unit() {
    site_engages_drone("dbs:weapon:azp-23-amur", 2000, WeaponKind::Gun);
}

#[test]
fn p39_site_ir_missile_engages_a_small_slow_drone() {
    site_engages_drone("dbs:munition:grom", 4, WeaponKind::Missile);
}

fn site_engages_drone(weapon: &str, count: u32, kind: WeaponKind) {
    let base = storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).unwrap();
    let scene = r#"
[scenario]
name = "Site defence"
start = "2027-11-18T21:00:00Z"
seed = 20271112
[[unit]]
name = "Site"
platform = "dbs:ground:zsu-23-4mp-biala"
nation = "PL"
side = "blue"
lat = 52.0
lon = 20.0
roe = "libres"
STORES
[[unit]]
name = "Launcher"
platform = "dbs:ground:geran-2-launcher"
side = "red"
lat = 52.09
lon = 20.0
[[unit]]
name = "Radar"
platform = "dbs:ground:trml-4d"
side = "blue"
lat = 52.03
lon = 20.03
"#;
    let scene = scene.replace("STORES", &format!(r#"stores = [{{weapon = "{weapon}", count = {count}}}]"#));
    let mut e = load_seeded(&scene, &base, LoadOptions { space: false, geopolitics: false }, None).unwrap().engine;
    let site = e.units().into_iter().find(|u| u.side == 0 && e.arsenal(u.id).is_some_and(|a| !a.launchers.is_empty())).unwrap().id;
    let unit = e.units().into_iter().find(|u| u.side == 1).unwrap().id;
    let aim = Aim::Point { lat: 52.0_f64.to_radians(), lon: 20.0_f64.to_radians(), alt: 0.0 };
    e.submit(Command::Fire { unit, launcher: 0, aim, salvo: 1 });
    e.run_until(Tick(100));
    let drone = e.munitions()[0].id;
    let mut seen = false;
    for second in 2..=230 {
        e.run_until(Tick(second * 100));
        seen |= e.threat_seen(0, drone);
    }
    assert!(seen, "the side must detect the incoming drone");
    let shots: Vec<_> = e.engagements().iter().filter_map(|ev| match *ev {
        Event::Launch { shooter, weapon, aim: Aim::Munition(id), .. } if shooter == site && id == drone =>
            Some(e.weapon_model(weapon).unwrap().kind),
        _ => None,
    }).collect();
    assert!(shots.contains(&kind), "site shots: {shots:?}");
}
