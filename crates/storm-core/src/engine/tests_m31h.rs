//! Lot M31h: an escort flies its own derived plan behind a package with a custom plan
//! (registry 26.24, rest). Fixed seeds.

use super::flightplan::WpEdit;
use super::missions::{MissionKind, Zone};
use super::*;
use crate::math::DEG;

fn zone(lat: f64, lon: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: lon * DEG, radius: km * 1000.0 } }
fn run_s(e: &mut Engine, s: u64) { let t = e.tick().0 + 100 * s; e.run_until(Tick(t)); }

fn jet(id: u32, lat: f64, lon: f64) -> UnitSpec {
    UnitSpec { id: UnitId(id), side: 0, platform: 1, lat: lat * DEG, lon: lon * DEG, alt: 3000.0, hdg: 0.0, max_speed: 600.0,
        motion: Motion::Air(0), spd: 220.0, fuel: 3_200.0, home: Some((55.0 * DEG, 18.0 * DEG, 0.0)) }
}

/// Two land-attack rounds for an aircraft (a strike without rounds goes home at once).
fn arm(e: &mut Engine, id: u32) {
    let w = e.add_weapon_model(weapons::WeaponModel { name: "test bomb".into(), kind: weapons::WeaponKind::Missile, range_min: [0.0; 4],
        range_max: [0.0, 0.0, 20_000.0, 0.0], speed: 300.0, explosive: 100.0, pok: [0.0; 4], needs_channel: false, kin: None,
        profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None,
        lethal_radius: 10.0, decoy: None, cep: [10.0, 0.0], rounds: 1, torpedo: None, wire: false, damage: 100.0, rcs: 0.1 });
    e.fit_weapons(UnitId(id), weapons::Arsenal { launchers: vec![super::tests::launcher(w, 2, 0, 2, 2)], stores: vec![], channels: 0 }).unwrap();
}

/// A strike to the north and its escort, both leaving the base; with `custom`, the strike's plan
/// gets a dogleg east.
fn escort_world(custom: bool) -> Engine {
    let mut e = Engine::new(31);
    e.add_air_model(crate::flight::test_fighter());
    e.spawn(jet(1, 55.0, 18.0)).unwrap();
    e.spawn(jet(5, 55.0, 18.05)).unwrap();
    arm(&mut e, 1);
    e.define_mission(1, 0, "STK-1", MissionKind::Strike { zone: zone(57.0, 18.0, 10.0), domains: sense::LAND, alt: 5000.0 }).unwrap();
    e.define_mission(3, 0, "ESC-3", MissionKind::Escort { lead: 1 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e.submit(Command::AssignMission { unit: UnitId(5), mission: 3 });
    if custom { assert!(e.exec(Tick(0), Command::EditFlightPlan { id: 1, edit: WpEdit::Insert { at: 1, lat: 56.0 * DEG, lon: 19.0 * DEG } })); }
    run_s(&mut e, 1);
    e
}

#[test]
fn an_escort_flies_its_derived_plan_behind_a_custom_plan() {
    let mut e = escort_world(true);
    run_s(&mut e, 20);
    let (esc, _, _) = e.flight_plan(3).unwrap();
    let u = e.unit(UnitId(5)).unwrap();
    // Heading for the first point of its own (offset) plan, not for the strike aircraft.
    let Task::Goto { lat, lon, .. } = u.task else { panic!("{:?}", u.task) };
    assert!(motion::distance(lat, lon, esc.wps[0].lat, esc.wps[0].lon) < 1.0, "goes to its plan first point: {:?}", e.missions()[&3].legs[&UnitId(5)]);
    assert_eq!(e.missions()[&3].legs[&UnitId(5)].wp, 1);
    // Later, along its route, 5 km right of the package's leg (the dogleg east: south-east of it).
    run_s(&mut e, 300);
    let (l, x) = (e.unit(UnitId(1)).unwrap(), e.unit(UnitId(5)).unwrap());
    let d = motion::distance(l.lat, l.lon, x.lat, x.lon);
    assert!(d > 2_000.0 && d < 9_000.0, "{d}");
    assert!(x.alt > l.alt + 500.0, "higher: {} {}", x.alt, l.alt);
    // Save and load keep its progress (leg.wp is saved with the mission).
    let back = Engine::from_snapshot(&save::Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.fingerprint(), e.fingerprint());
}

#[test]
fn behind_a_generated_plan_the_escort_still_flies_with_the_package() {
    let mut e = escort_world(false);
    run_s(&mut e, 20);
    let (l, u) = (e.unit(UnitId(1)).unwrap(), e.unit(UnitId(5)).unwrap());
    let Task::Goto { lat, lon, .. } = u.task else { panic!("{:?}", u.task) };
    assert!(motion::distance(lat, lon, l.lat, l.lon) < 300.0, "goes to the strike aircraft");
    assert_eq!(e.missions()[&3].legs[&UnitId(5)].wp, 0);
}

/// Registry 24.38 (rest): the side-scan sonar's bottom by theatre (H defaults).
#[test]
fn the_side_scan_bottom_follows_the_theatre() {
    use super::navalops::{side_scan_bed, BALTIC_MUD_DEPTH};
    use crate::uuv::Seabed;
    // Baltic: sand on the coastal shelf, mud in the deep basins (Gotland Deep).
    assert_eq!(side_scan_bed(57.0 * DEG, 18.0 * DEG, 30.0), Seabed::Sand);
    assert_eq!(side_scan_bed(57.3 * DEG, 20.0 * DEG, BALTIC_MUD_DEPTH + 100.0), Seabed::Mud);
    // Black Sea: mud, shallow or deep.
    assert_eq!(side_scan_bed(44.5 * DEG, 33.5 * DEG, 20.0), Seabed::Mud);
    assert_eq!(side_scan_bed(43.0 * DEG, 35.0 * DEG, 2000.0), Seabed::Mud);
    // Elsewhere (North Sea): the former sand default.
    assert_eq!(side_scan_bed(56.0 * DEG, 3.0 * DEG, 60.0), super::navalops::SIDE_SCAN_BED);
    // Mud partly buries a mine: a lower detection than on sand.
    assert!(Seabed::Mud.factor() < Seabed::Sand.factor());
}
