//! Lot M21: an imposed configuration barred to the aircraft's nation is refused (point 26.16);
//! a mine imaged by a side-scan sonar is told in the engagement log (point 24.38).

use super::airlog::LoadoutDef;
use super::missions::{MissionKind, Zone};
use super::weapons::{Arsenal, Event, Launcher, WeaponKind, WeaponModel};
use super::*;
use crate::math::DEG;

fn weapon(name: &str, range: [f64; 4]) -> WeaponModel {
    let none = crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 };
    WeaponModel { name: name.into(), kind: WeaponKind::Missile, range_min: [0.0; 4], range_max: range, speed: 300.0, explosive: 20.0,
        pok: [0.9; 4], needs_channel: false, kin: None, profile: none, stage: None, seeker: None, lethal_radius: 10.0, decoy: None, cep: [0.0; 2],
        rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 }
}

fn launcher(weapon: u32, n: u32) -> Launcher {
    Launcher { weapon, ready: n, capacity: n, reserve: 0, cycle: 100, reload: 100, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None }
}

/// A fighter on the ground at a base stocked with 10 air-to-air missiles and 10 bombs, carrying 4
/// bombs, on a strike mission; its platform has two configurations: 0 "strike" (4 bombs), 1 "cap"
/// (4 AAM). With `bar`, configuration 1 is barred to the aircraft (its nation).
fn strike_base(bar: bool) -> (Engine, u32, u32) {
    let mut e = Engine::new(121);
    let f = e.add_air_model(crate::flight::test_fighter());
    let aam = e.add_weapon_model(weapon("AAM", [120_000.0, 0.0, 0.0, 0.0]));
    let bomb = e.add_weapon_model(weapon("BOMB", [0.0, 8_000.0, 8_000.0, 0.0]));
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 1, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(f), spd: 0.0, fuel: 3_200.0, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(bomb, 4)], stores: vec![], channels: 0 }).unwrap();
    e.set_base_stock("B", 55.0 * DEG, 18.0 * DEG, [(aam, 10), (bomb, 10)].into());
    e.set_loadout_catalog(1, vec![
        LoadoutDef { key: "strike".into(), name: "strike".into(), launchers: vec![launcher(bomb, 4)] },
        LoadoutDef { key: "cap".into(), name: "cap".into(), launchers: vec![launcher(aam, 4)] },
    ]);
    if bar { e.bar_loadouts(UnitId(1), vec![1]); }
    e.exec(Tick(0), Command::HoldOnGround { unit: UnitId(1), until: Tick(3_000) });
    let z = Zone { lat: 56.0 * DEG, lon: 18.0 * DEG, radius: 10_000.0 };
    e.define_mission(1, 0, "STRIKE-1", MissionKind::Strike { zone: z, domains: sense::LAND, alt: 3_000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e.run_until(Tick(300));
    (e, aam, bomb)
}

fn load_of(e: &Engine) -> Vec<(u32, u32)> { e.arsenal(UnitId(1)).unwrap().launchers.iter().map(|l| (l.weapon, l.ready)).collect() }

fn said(e: &Engine, prefix: &str) -> bool { e.decisions().iter().any(|d| d.text.starts_with(prefix)) }

#[test]
fn an_imposed_configuration_barred_to_the_nation_is_refused() {
    // Barred: the order is taken, but the aircraft keeps its bombs and the log says why, once.
    let (mut e, aam, bomb) = strike_base(true);
    assert!(e.exec(e.tick(), Command::SetMissionLoadout { id: 1, platform: 1, loadout: Some(1) }));
    let t = e.tick().0;
    e.run_until(Tick(t + 200));
    assert_eq!(load_of(&e), vec![(bomb, 4)], "{:?}", e.decisions());
    assert!(said(&e, "@air.loadout_barred|1|cap|STRIKE-1"), "{:?}", e.decisions());
    assert!(!said(&e, "@air.loadout|"));
    let stock = &e.world.resource::<damage::Airbases>().stocks[0].items;
    assert_eq!((stock[&aam], stock[&bomb]), (10, 10), "nothing taken from the stock");
    assert_eq!(e.air_logistics().fitted.get(&UnitId(1)), None);
    let n = e.decisions().iter().filter(|d| d.text.starts_with("@air.loadout_barred")).count();
    let t = e.tick().0;
    e.run_until(Tick(t + 500));
    assert_eq!(e.decisions().iter().filter(|d| d.text.starts_with("@air.loadout_barred")).count(), n, "said once");

    // Not barred: the same order is applied (behaviour unchanged).
    let (mut e, aam, _) = strike_base(false);
    assert!(e.exec(e.tick(), Command::SetMissionLoadout { id: 1, platform: 1, loadout: Some(1) }));
    let t = e.tick().0;
    e.run_until(Tick(t + 200));
    assert_eq!(load_of(&e), vec![(aam, 4)]);
    assert!(said(&e, "@air.loadout|1|cap|STRIKE-1|~air.why_loadout.imposed"), "{:?}", e.decisions());
    assert!(!said(&e, "@air.loadout_barred"));
}

#[test]
fn a_mine_imaged_by_a_side_scan_sonar_is_told_in_the_log() {
    let (e, ids) = super::tests::side_scan_run(1, 30.0, 25.0, &[30.0, -20.0, 120.0]);
    let seen: Vec<u32> = e.engagements().iter().filter_map(|ev| match ev { Event::MineDetected { unit, mine, .. } if *unit == UnitId(7) => Some(*mine), _ => None }).collect();
    // One event per mine found, none for the mine out of the swath.
    assert!(super::tests::known_to(&e, 1, ids[0]) && super::tests::known_to(&e, 1, ids[1]));
    let mut sorted = seen.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, vec![ids[0], ids[1]], "{seen:?}");
    // Same seed, same events.
    let (f, _) = super::tests::side_scan_run(1, 30.0, 25.0, &[30.0, -20.0, 120.0]);
    assert_eq!(f.engagements(), e.engagements());
}
