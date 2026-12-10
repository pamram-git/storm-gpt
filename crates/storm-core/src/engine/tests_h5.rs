//! Registry 15.7 (racetrack in a polygon, fallback zone as a polygon), 24.29 (underwater drones
//! launched and recovered by a ship) and 24.39 (drift of a drone with a flat battery, eye height
//! of the vehicles). Fixed seeds.

use super::missions::{MissionKind, Zone};
use super::save::Snapshot;
use super::shapes::{in_polygon, interior_point, polygon_racetrack};
use super::uuvops::{Berth, UuvOps, UUV_LAUNCH_S, UUV_RECOVERY_S};
use super::*;
use crate::math::DEG;

fn p(lat: f64, lon: f64) -> (f64, f64) { (lat * DEG, lon * DEG) }

#[test]
fn a_racetrack_in_a_long_polygon_runs_along_it_inside() {
    // A corridor about 110 km east-west and 22 km north-south.
    let poly = vec![p(55.0, 18.0), p(55.0, 19.75), p(55.2, 19.75), p(55.2, 18.0)];
    let (a, b) = polygon_racetrack(&poly).unwrap();
    assert!(in_polygon(&poly, a.0, a.1) && in_polygon(&poly, b.0, b.1));
    let (d, brg) = motion::distance_bearing(a.0, a.1, b.0, b.1);
    // Along the long axis of the corridor (east-west, not its diagonal) and long.
    let off = (brg / DEG).rem_euclid(180.0);
    assert!((off - 90.0).abs() < 2.0, "bearing {off}");
    assert!(d > 50_000.0, "{d}");
    // The circle's racetrack would leave the corridor.
    let (cl, co, r) = shapes::enclosing(&poly);
    let (c1, _) = missions::racetrack(&Zone { lat: cl, lon: co, radius: r });
    assert!(!in_polygon(&poly, c1.0, c1.1));
}

#[test]
fn a_patrol_mission_in_a_polygon_flies_inside_it() {
    let mut e = Engine::new(5);
    let poly = vec![p(55.0, 18.0), p(55.0, 19.75), p(55.2, 19.75), p(55.2, 18.0)];
    let (cl, co, r) = shapes::enclosing(&poly);
    e.define_mission(1, 0, "CAP-1", MissionKind::AirPatrol { zone: Zone { lat: cl, lon: co, radius: r }, alt: 8000.0 }).unwrap();
    e.set_mission_polygon(1, poly.clone());
    let m = e.missions().get(&1).unwrap().clone();
    let (a, b) = e.mission_track(&m).unwrap();
    assert!(in_polygon(&poly, a.0, a.1) && in_polygon(&poly, b.0, b.1));
    // The plan shown to the player has the same stations.
    let plan = e.generated_flight_plan(1).unwrap();
    let st: Vec<_> = plan.wps.iter().filter(|w| w.kind == flightplan::WpKind::Station).map(|w| (w.lat, w.lon)).collect();
    assert_eq!(st, vec![a, b]);
}

#[test]
fn the_inside_point_of_a_concave_polygon_lies_inside_it() {
    // An L: the mean of its points falls in the notch.
    let l = vec![p(55.0, 20.0), p(55.0, 21.0), p(55.1, 21.0), p(55.1, 20.1), p(55.6, 20.1), p(55.6, 20.0)];
    let n = l.len() as f64;
    let (ml, mo) = (l.iter().map(|x| x.0).sum::<f64>() / n, l.iter().map(|x| x.1).sum::<f64>() / n);
    assert!(!in_polygon(&l, ml, mo));
    let (a, o) = interior_point(&l);
    assert!(in_polygon(&l, a, o));
    // Convex: its middle.
    let sq = vec![p(55.0, 20.0), p(55.0, 21.0), p(56.0, 21.0), p(56.0, 20.0)];
    assert_eq!(interior_point(&sq), (55.5 * DEG, 20.5 * DEG));
}

fn uuv_world(seed: u64, wind: f64) -> Engine {
    let mut e = Engine::new(seed);
    if wind > 0.0 { e.set_weather(crate::weather::Weather::uniform_wind(270.0 * DEG, wind)); }
    let m = e.add_sea_model(super::tests::uuv_model(36_000.0));
    // The ship (kinematic, stopped) and its drone.
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 0, lat: 55.0 * DEG, lon: 20.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 10.0,
                       motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    e.spawn(UnitSpec { id: UnitId(2), side: 0, platform: 0, lat: 55.2 * DEG, lon: 20.0 * DEG, alt: -20.0, hdg: 0.0, max_speed: 2.31,
                       motion: Motion::Sea(m), spd: 0.0, fuel: 0.0, home: None }).unwrap();
    e
}

#[test]
fn a_drone_is_launched_from_its_ship_and_recovered() {
    let mut e = uuv_world(7, 0.0);
    e.embark_uuv(UnitId(2), UnitId(1)).unwrap();
    let u = e.unit(UnitId(2)).unwrap();
    let s = e.unit(UnitId(1)).unwrap();
    assert!((u.lat, u.lon, u.alt) == (s.lat, s.lon, 0.0) && matches!(u.task, Task::Grounded { .. }));
    // On board it is neither seen nor heard.
    assert!(e.uuv_ops().aboard(UnitId(2)));
    // A manned ship cannot be embarked, nor carried by a drone.
    assert!(e.embark_uuv(UnitId(1), UnitId(2)).is_err());
    // Put in the water: 15 min of work, then on the surface by the ship, off on its transit.
    let (la, lo) = motion::destination(s.lat, s.lon, 0.0, 3_000.0);
    e.submit(Command::LaunchUuv { unit: UnitId(2) });
    e.run_until(Tick(100 * 60));
    assert!(matches!(e.uuv_ops().carried[&UnitId(2)].berth, Berth::Launching { .. }));
    e.submit(Command::Goto { unit: UnitId(2), lat: la, lon: lo, speed: 2.0 });
    e.run_until(Tick((100.0 * (UUV_LAUNCH_S + 10.0)) as u64));
    assert_eq!(e.uuv_ops().carried[&UnitId(2)].berth, Berth::Out);
    assert!(matches!(e.unit(UnitId(2)).unwrap().task, Task::Goto { .. }), "{:?}", e.unit(UnitId(2)).unwrap().task);
    e.run_until(Tick((100.0 * (UUV_LAUNCH_S + 1_800.0)) as u64));
    let away = motion::distance(e.unit(UnitId(2)).unwrap().lat, e.unit(UnitId(2)).unwrap().lon, s.lat, s.lon);
    assert!(away > 2_000.0, "{away}");
    // Recovered: back to the ship on the surface, then 20 min of work, then on board again.
    e.submit(Command::RecoverUuv { unit: UnitId(2) });
    let t0 = e.tick().0;
    e.run_until(Tick(t0 + 100 * 3_600));
    assert!(matches!(e.uuv_ops().carried[&UnitId(2)].berth, Berth::Recovering { .. } | Berth::Aboard));
    e.run_until(Tick(e.tick().0 + (100.0 * UUV_RECOVERY_S) as u64 + 200));
    assert_eq!(e.uuv_ops().carried[&UnitId(2)].berth, Berth::Aboard);
    let u = e.unit(UnitId(2)).unwrap();
    assert!(u.alive && (u.lat, u.lon) == (s.lat, s.lon) && u.task == (Task::Grounded { until: decks::AWAITING }));
    // A recovery is refused on board, a launch in the water.
    assert!(!e.recover_uuv(UnitId(2)));
}

#[test]
fn a_rough_sea_holds_the_launch_and_a_sunk_ship_takes_its_drones_down() {
    // A gale: sea state above 4, the drone stays on board.
    let mut e = uuv_world(8, 20.0);
    e.embark_uuv(UnitId(2), UnitId(1)).unwrap();
    e.submit(Command::LaunchUuv { unit: UnitId(2) });
    e.run_until(Tick((100.0 * (UUV_LAUNCH_S + 300.0)) as u64));
    assert!(matches!(e.uuv_ops().carried[&UnitId(2)].berth, Berth::Launching { .. }));
    // The ship lost: the drone on board with it.
    let x = e.index[&UnitId(1)];
    e.world.get_mut::<Unit>(x).unwrap().alive = false;
    e.run_until(Tick(e.tick().0 + 200));
    assert!(!e.unit(UnitId(2)).unwrap().alive);
    assert!(e.uuv_ops().is_empty());
}

#[test]
fn carried_drones_are_saved_and_older_saves_read_without_them() {
    let mut e = uuv_world(9, 0.0);
    e.embark_uuv(UnitId(2), UnitId(1)).unwrap();
    e.submit(Command::LaunchUuv { unit: UnitId(2) });
    e.run_until(Tick(100 * 30));
    let back = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.world.resource::<UuvOps>(), e.world.resource::<UuvOps>());
    assert_eq!(back.fingerprint(), e.fingerprint());
    // A format 53 image: without the trailing fields of format 54.
    let f = uuv_world(9, 0.0);
    let s = f.snapshot();
    let mut raw = bincode::serialize(&s).unwrap();
    raw.truncate(raw.len() - bincode::serialize(&s.roe_ext).unwrap().len() - bincode::serialize(&s.scenario_events).unwrap().len() - bincode::serialize(&s.nav_missions).unwrap().len() - bincode::serialize(&s.group_ops).unwrap().len() - bincode::serialize(&s.land_missions).unwrap().len() - bincode::serialize(&s.uuv_ops).unwrap().len() - bincode::serialize(&s.damage_control).unwrap().len());
    let mut bytes = b"STORMSAV".to_vec();
    bytes.extend_from_slice(&53u32.to_le_bytes());
    bytes.extend_from_slice(&0u64.to_le_bytes());
    bytes.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    let old = Snapshot::from_bytes(&bytes).unwrap();
    assert!(old.uuv_ops.is_empty());
    assert_eq!(Engine::from_snapshot(&old).unwrap().fingerprint(), f.fingerprint());
}

#[test]
fn a_drone_with_a_flat_battery_drifts_downwind() {
    // A 10-minute battery and a 10 m/s west wind: once afloat it drifts east at 0.2 m/s.
    let mut e = Engine::new(10);
    e.set_weather(crate::weather::Weather::uniform_wind(270.0 * DEG, 10.0));
    let m = e.add_sea_model(super::tests::uuv_model(600.0));
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 0, lat: 55.0 * DEG, lon: 20.0 * DEG, alt: -5.0, hdg: 0.0, max_speed: 2.31,
                       motion: Motion::Sea(m), spd: 0.0, fuel: 0.0, home: None }).unwrap();
    let u0 = e.unit(UnitId(1)).unwrap();
    let (lat1, lon1) = motion::destination(u0.lat, u0.lon, 0.0, 5_000.0);
    e.submit(Command::Goto { unit: UnitId(1), lat: lat1, lon: lon1, speed: 1.86 });
    e.run_until(Tick(100 * 1_800));
    let a = e.unit(UnitId(1)).unwrap();
    assert!(a.battery == 0.0 && a.alt == 0.0, "{a:?}");
    e.run_until(Tick(100 * 2_800));
    let b = e.unit(UnitId(1)).unwrap();
    let (d, brg) = motion::distance_bearing(a.lat, a.lon, b.lat, b.lon);
    assert!((d - 0.02 * 10.0 * 1_000.0).abs() < 20.0, "{d}");
    assert!((brg / DEG - 90.0).abs() < 1.0, "{}", brg / DEG);
}

#[test]
fn the_sights_of_a_vehicle_follow_its_height() {
    let mut v = combat::Vehicles::default();
    assert_eq!(sense::eye_height(&v, UnitId(1)), sense::GROUND_EYE);
    let mut veh = super::tests::test_vehicle(0);
    (veh.hull_h, veh.turret_h) = (2.2, 0.8);
    v.0.insert(UnitId(1), veh.clone());
    assert!((sense::eye_height(&v, UnitId(1)) - 2.7).abs() < 1e-9);
    (veh.hull_h, veh.turret_h) = (0.9, 0.0);
    v.0.insert(UnitId(1), veh);
    assert_eq!(sense::eye_height(&v, UnitId(1)), sense::EYE_MIN);
}
