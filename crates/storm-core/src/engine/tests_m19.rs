//! Lot M19 (point 26.12): read-only accessors of the air logistics for the interface.

use super::airlog::{self as al, LoadoutDef};
use super::missions::{MissionKind, Zone};
use super::weapons::Launcher;
use super::*;
use crate::math::DEG;

fn jet(id: u32, lat: f64, alt: f64, fuel: f64, model: u32) -> UnitSpec {
    UnitSpec { id: UnitId(id), side: 0, platform: 1, lat: lat * DEG, lon: 18.0 * DEG, alt, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(model), spd: if alt > 0.0 { 220.0 } else { 0.0 }, fuel, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }
}

fn zone(lat: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: 18.0 * DEG, radius: km * 1000.0 } }

#[test]
fn the_interface_reads_the_offload_of_a_tanker_the_catalog_and_the_mission_options() {
    let mut e = Engine::new(19);
    let f = e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, 57.5, 9_000.0, 1_300.0, f)).unwrap();
    e.spawn(jet(2, 56.0, 8_000.0, 3_200.0, f)).unwrap();
    e.set_tanker(UnitId(2), 0.0);
    // Offload: only for a tanker, and what it has above its kept fuel.
    assert_eq!(e.tanker_offload(UnitId(1)), None);
    let off = e.tanker_offload(UnitId(2)).unwrap();
    assert!(off > 0.0 && off < 3_200.0, "{off}");
    // Catalog of a platform, empty for one without.
    assert!(e.loadout_catalog(1).is_empty());
    let l = Launcher { weapon: 0, ready: 2, capacity: 2, reserve: 0, cycle: 100, reload: 100, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None };
    e.set_loadout_catalog(1, vec![LoadoutDef { key: "a".into(), name: "A".into(), launchers: vec![l.clone()] }, LoadoutDef { key: "b".into(), name: "B".into(), launchers: vec![l] }]);
    assert_eq!(e.loadout_catalog(1).iter().map(|d| d.key.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert!(e.loadout_catalog(7).is_empty());
    // Mission options and imposed configuration, as the interface sets and reads them.
    e.define_mission(1, 0, "CAP-1", MissionKind::AirPatrol { zone: zone(57.5, 30.0), alt: 9_000.0 }).unwrap();
    e.define_mission(2, 0, "AAR-2", MissionKind::Tanker { zone: zone(56.0, 20.0), alt: 8_000.0 }).unwrap();
    e.submit(Command::SetAirLogistics { side: 0, mission: Some(1), option: al::RELIEF as u8, on: Some(true) });
    e.submit(Command::SetAirLogistics { side: 0, mission: Some(1), option: al::AAR as u8, on: Some(false) });
    e.submit(Command::SetAirLogistics { side: 0, mission: None, option: al::LOADOUT as u8, on: Some(false) });
    e.submit(Command::SetMissionLoadout { id: 1, platform: 1, loadout: Some(1) });
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 2 });
    e.run_until(Tick(300));
    let a = e.air_logistics();
    assert_eq!(a.missions.get(&1), Some(&[0, 1, 2]));
    assert_eq!(a.sides.get(&0), Some(&[2, 0, 0]));
    assert_eq!(a.imposed.get(&(1, 1)), Some(&1));
    assert!(e.air_logistics_on(1, al::RELIEF) && !e.air_logistics_on(1, al::AAR) && !e.air_logistics_on(1, al::LOADOUT));
    assert!(e.air_logistics_on(2, al::AAR));
    // Short of fuel, the patrol aircraft does not go to the tanker (its mission forbids it).
    assert!(!e.air_logistics().refuelling(UnitId(1)));
}
