//! Lot M30a: registry points 27.10 to 27.22 (naval, mines, ocean, space, sensors, electronic
//! warfare), engine side.

use super::sense::{Class, Fit, SensorKind, Signature, SonarPhys, AIR, SUBSURFACE, SURFACE};
use super::tests::{launcher, mover, ship, test_frigate, test_mine, test_sensor, test_signature};
use super::weapons::Event;
use super::*;
use crate::math::DEG;

/// Sea 30 m deep everywhere.
struct ShallowSea;
impl crate::acoustic::OceanEnv for ShallowSea {
    fn profile(&self, _lat: f64, _lon: f64, _month: u32) -> Vec<(f64, f64)> { vec![(0.0, 1450.0), (30.0, 1450.0)] }
    fn identity(&self) -> u64 { 30 }
}

/// Sea whose floor deepens by 10 m every 0.01° of latitude north of 55° (point 27.14).
struct Slope;
impl crate::acoustic::OceanEnv for Slope {
    fn profile(&self, lat: f64, _lon: f64, _month: u32) -> Vec<(f64, f64)> {
        let floor = (20.0 + 1000.0 * (lat / DEG - 55.0)).clamp(10.0, 400.0);
        let floor = (floor / 5.0).round() * 5.0;
        vec![(0.0, 1450.0), (floor, 1450.0)]
    }
    fn identity(&self) -> u64 { 77 }
}

fn sub_at(e: &mut Engine, id: u32, side: u8, lat: f64, depth: f64) {
    let kilo = e.add_sea_model(crate::naval::test_kilo());
    e.spawn(UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: 18.0 * DEG, alt: -depth, hdg: 0.0, max_speed: 10.0,
        motion: Motion::Sea(kilo), spd: 0.0, fuel: 100_000.0, home: None }).unwrap();
    e.submit(Command::SetAltitude { unit: UnitId(id), alt: -depth });
}

// --- Point 27.11: masts of the submarines, pings heard, reverberation -------------------------

/// A radar detector hears a submarine radiating at mast depth, not one below it; and a submarine
/// uses its own radar detector only at mast depth.
#[test]
fn radar_detectors_and_submarine_masts_work_only_at_mast_depth() {
    for (depth, heard) in [(15.0, true), (60.0, false)] {
        let mut e = Engine::new(3);
        e.set_ocean(std::sync::Arc::new(ShallowSea));
        let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 50_000.0, 2.0));
        let esm = e.add_sensor_model(test_sensor(SensorKind::Esm, AIR | SURFACE, 100_000.0, 2.0));
        sub_at(&mut e, 1, 1, 55.1, depth);
        e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }, Fit { model: esm, on: true }]).unwrap();
        e.spawn(mover(2, 0, 55.0, 18.0, 0.0, 0.0, 0.0)).unwrap();
        e.fit_sensors(UnitId(2), vec![Fit { model: esm, on: true }, Fit { model: radar, on: true }]).unwrap();
        e.run_until(Tick(100 * 60));
        assert_eq!(e.picture(0).track_of(UnitId(1)).is_some(), heard, "blue hears the submarine's radar at {depth} m");
        assert_eq!(e.picture(1).track_of(UnitId(2)).is_some(), heard, "the submarine hears the ship's radar at {depth} m");
    }
}

fn pinger_and_listener(ping: bool) -> Engine {
    let mut e = Engine::new(9);
    e.set_ocean(std::sync::Arc::new(ShallowSea));
    let fr = e.add_sea_model(test_frigate());
    let mut active = test_sensor(SensorKind::SonarActive, SURFACE | SUBSURFACE, 8_000.0, 5.0);
    active.sonar = Some(SonarPhys { di: 20.0, rd_passive: 6.0, rd_active: 12.0, sl_active: 225.0, bands: 0b0100, active_band: 2, depth: 0.0, self_noise: 50.0, hull: true });
    let mut passive = test_sensor(SensorKind::SonarPassive, SURFACE | SUBSURFACE, 60_000.0, 5.0);
    passive.sonar = Some(SonarPhys { di: 15.0, rd_passive: 10.0, rd_active: 0.0, sl_active: 0.0, bands: 0b0110, active_band: 0, depth: 0.0, self_noise: 40.0, hull: false });
    let (a, p) = (e.add_sensor_model(active), e.add_sensor_model(passive));
    e.spawn(ship(1, 0, 55.0, 18.0, fr, 400_000.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: a, on: ping }]).unwrap();
    // A silent signature: only the pings can give the ship away.
    let quiet = e.add_signature(Signature { noise: [[0.0; 4]; 4], ..test_signature() });
    e.set_signature(UnitId(1), quiet).unwrap();
    sub_at(&mut e, 2, 1, 55.25, 25.0);
    e.fit_sensors(UnitId(2), vec![Fit { model: p, on: true }]).unwrap();
    e.run_until(Tick(100 * 120));
    e
}

/// The pings of an active sonar are heard by the passive sonar of the other side well beyond
/// the active sonar's own reach (28 km against 8 km); silent, the ship is not heard.
#[test]
fn the_pings_of_an_active_sonar_are_heard_far_away() {
    let e = pinger_and_listener(true);
    let pic = e.picture(1);
    let tr = pic.track_of(UnitId(1));
    assert!(tr.is_some(), "{:?}", e.picture(1));
    assert!(e.picture(0).track_of(UnitId(2)).is_none(), "the echo does not reach that far");
    let f = pinger_and_listener(false);
    assert!(f.picture(1).track_of(UnitId(1)).is_none(), "{:?}", f.picture(1));
}

/// Lot M31h (registry 26.44, rest): a helicopter hovering low with its dipping sonar lowered and
/// pinging, 28 km from a submarine listening: the pings give it away; not pinging, it is not heard.
fn dipper_and_listener(ping: bool) -> Engine {
    let mut e = Engine::new(9);
    e.set_ocean(std::sync::Arc::new(ShallowSea));
    let heli = e.add_air_model(crate::flight::test_helicopter());
    let mut dip = test_sensor(SensorKind::SonarActive, SURFACE | SUBSURFACE, 8_000.0, 5.0);
    dip.sonar = Some(SonarPhys { di: 15.0, rd_passive: 6.0, rd_active: 12.0, sl_active: 220.0, bands: 0b0100, active_band: 2, depth: 20.0, self_noise: 40.0, hull: false });
    let mut passive = test_sensor(SensorKind::SonarPassive, SURFACE | SUBSURFACE, 60_000.0, 5.0);
    passive.sonar = Some(SonarPhys { di: 15.0, rd_passive: 10.0, rd_active: 0.0, sl_active: 0.0, bands: 0b0110, active_band: 0, depth: 0.0, self_noise: 40.0, hull: false });
    let (a, p) = (e.add_sensor_model(dip), e.add_sensor_model(passive));
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 0, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: 15.0, hdg: 0.0, max_speed: 70.0,
        motion: Motion::Air(heli), spd: 0.0, fuel: 2000.0, home: None }).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: a, on: ping }]).unwrap();
    sub_at(&mut e, 2, 1, 55.25, 25.0);
    e.fit_sensors(UnitId(2), vec![Fit { model: p, on: true }]).unwrap();
    e.run_until(Tick(100 * 120));
    e
}

#[test]
fn the_pings_of_a_dipping_sonar_are_heard_far_away() {
    let e = dipper_and_listener(true);
    assert!(super::navalops::dipping(&e.unit(UnitId(1)).unwrap()), "still lowered: {:?}", e.unit(UnitId(1)));
    assert!(e.picture(1).track_of(UnitId(1)).is_some(), "{:?}", e.picture(1));
    let f = dipper_and_listener(false);
    assert!(f.picture(1).track_of(UnitId(1)).is_none(), "{:?}", f.picture(1));
}

/// Reverberation grows with the pulse and is stronger over a shallow floor.
#[test]
fn reverberation_is_stronger_in_shallow_water() {
    let (sl, tl, r) = (220.0, 70.0, 10_000.0);
    let shallow = super::sense::reverberation(sl, tl, r, Some(50.0));
    let deep = super::sense::reverberation(sl, tl, r, Some(2000.0));
    assert!((shallow - deep - (super::sense::REVERB_BOTTOM_DB - super::sense::REVERB_SURFACE_DB)).abs() < 1e-9);
    assert!(super::sense::reverberation(sl + 10.0, tl, r, Some(50.0)) - shallow > 9.99);
}

// --- Point 27.12: dipping helicopters on the ground ------------------------------------------

/// A dip ordered to a helicopter on the ground waits for its turnaround (it used to leave at once).
#[test]
fn a_helicopter_on_the_ground_takes_off_for_its_dip_after_its_turnaround() {
    let mut e = Engine::new(7);
    e.set_ocean(std::sync::Arc::new(ShallowSea));
    let heli = e.add_air_model(crate::flight::test_helicopter());
    let mut sonar = test_sensor(SensorKind::SonarActive, SURFACE | SUBSURFACE, 15_000.0, 5.0);
    sonar.sonar = Some(SonarPhys { di: 15.0, rd_passive: 6.0, rd_active: 12.0, sl_active: 230.0, bands: 0b1100, active_band: 2, depth: 20.0, self_noise: 40.0, hull: false });
    let dip = e.add_sensor_model(sonar);
    let home = (55.0 * DEG, 18.0 * DEG, 0.0);
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 0, lat: home.0, lon: home.1, alt: 0.0, hdg: 0.0, max_speed: 70.0,
        motion: Motion::Air(heli), spd: 0.0, fuel: 2000.0, home: Some(home) }).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: dip, on: true }]).unwrap();
    e.submit(Command::HoldOnGround { unit: UnitId(1), until: Tick(100 * 600) });
    e.run_until(Tick(10));
    assert!(matches!(e.unit(UnitId(1)).unwrap().task, Task::Grounded { .. }), "held: {:?}", e.unit(UnitId(1)));
    e.submit(Command::Dip { unit: UnitId(1), lat: 55.1 * DEG, lon: 18.0 * DEG });
    e.run_until(Tick(20));
    assert!(matches!(e.unit(UnitId(1)).unwrap().task, Task::Grounded { .. }), "after the order: {:?}", e.unit(UnitId(1)));
    e.run_until(Tick(100 * 300));
    assert!(matches!(e.unit(UnitId(1)).unwrap().task, Task::Grounded { .. }), "{:?}", e.unit(UnitId(1)));
    assert!(e.naval_ops().dips.contains_key(&UnitId(1)), "the dip waits for the take-off");
    e.run_until(Tick(100 * 1500));
    let h = e.unit(UnitId(1)).unwrap();
    assert!(motion::distance(h.lat, h.lon, 55.1 * DEG, 18.0 * DEG) < 1_000.0 && h.alt < super::navalops::DIP_ALT_MAX, "{h:?}");
}

// --- Point 27.13: burst point, escalation, replenishment rigs --------------------------------

fn field_and_victim() -> Engine {
    let mut e = Engine::new(5);
    e.set_ocean(std::sync::Arc::new(ShallowSea));
    let fr = e.add_sea_model(test_frigate());
    let mine = e.add_weapon_model(test_mine());
    e.spawn(ship(1, 0, 55.0, 18.0, fr, 400_000.0)).unwrap();
    e.fit_weapons(UnitId(1), super::weapons::Arsenal { launchers: vec![launcher(mine, 20, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::LayMines { unit: UnitId(1), launcher: 0, lat: 55.05 * DEG, lon: 18.0 * DEG, radius: 600.0, count: 12 });
    e.run_until(Tick(100 * 3 * 3600));
    e.spawn(ship(2, 1, 55.03, 18.0, fr, 400_000.0)).unwrap();
    e.submit(Command::Goto { unit: UnitId(2), lat: 55.3 * DEG, lon: 18.0 * DEG, speed: 6.0 });
    let t0 = e.tick().0;
    e.run_until(Tick(t0 + 100 * 3600));
    e
}

/// A mine's burst is logged at the mine, and the AI's suspected area is there, not where the
/// ship has gone since.
#[test]
fn the_suspected_area_is_the_point_of_the_burst() {
    let e = field_and_victim();
    let burst = e.engagements().iter().find_map(|ev| if let Event::MineBurst { side, target, lat, lon, .. } = ev { Some((*side, *target, *lat, *lon)) } else { None });
    let (side, target, la, lo) = burst.expect("a mine burst");
    assert_eq!((side, target), (0, UnitId(2)));
    assert!(motion::distance(la, lo, 55.05 * DEG, 18.0 * DEG) < 700.0);
    let view = super::ai::SideView::new(&e, 1);
    let hits = view.mine_hits_since(Tick(0));
    assert_eq!(hits.len(), 1);
    assert!((hits[0].1 - la).abs() < 1e-12 && (hits[0].2 - lo).abs() < 1e-12);
    let u = e.unit(UnitId(2)).unwrap();
    if u.alive { assert!(motion::distance(u.lat, u.lon, la, lo) > 2_000.0, "the ship went on"); }
}

/// Three ships replenishing from one tanker: one on each side, the third waits astern.
#[test]
fn a_tanker_replenishes_one_ship_on_each_side_the_others_wait_astern() {
    let mut e = Engine::new(6);
    let fr = e.add_sea_model(test_frigate());
    e.spawn(ship(1, 0, 55.0, 18.0, fr, 400_000.0)).unwrap();
    for (id, lat) in [(2, 54.98), (3, 54.975), (4, 54.97)] { e.spawn(ship(id, 0, lat, 18.0, fr, 100_000.0)).unwrap(); }
    e.set_cargo(UnitId(1), 3_000_000.0).unwrap();
    e.submit(Command::Goto { unit: UnitId(1), lat: 56.0 * DEG, lon: 18.0 * DEG, speed: 6.0 });
    for id in 2..=4 { e.submit(Command::Replenish { unit: UnitId(id), tanker: UnitId(1) }); }
    // Alongside after a while: the first two on opposite beams, the third astern, not fed yet.
    e.run_until(Tick(100 * 1800));
    let t = e.unit(UnitId(1)).unwrap();
    let side = |id: u32| { let u = e.unit(UnitId(id)).unwrap(); let (_, b) = motion::distance_bearing(t.lat, t.lon, u.lat, u.lon); crate::math::wrap_pi(b - t.hdg) };
    let (b2, b3) = (side(2), side(3));
    assert!(b2 > 0.0 && b3 < 0.0, "starboard and port: {b2} {b3}");
    let b4 = side(4).abs();
    assert!(b4 > 2.5, "astern: {b4}");
    let fed = |id: u32| e.naval_ops().ras.get(&UnitId(id)).map_or(f64::INFINITY, |r| r.received);
    assert!(fed(4) == 0.0, "the third waits its turn");
    // In the end all three are full.
    e.run_until(Tick(100 * 6 * 3600));
    let n = e.engagements().iter().filter(|ev| matches!(ev, Event::Replenished { .. })).count();
    assert_eq!(n, 3);
}

// --- Point 27.14: depth of the floor on the fine square --------------------------------------

#[test]
fn the_floor_is_read_where_the_unit_is_not_at_the_centre_of_a_quarter_degree_cell() {
    let mut e = Engine::new(1);
    e.set_ocean(std::sync::Arc::new(Slope));
    let ac = e.world.resource::<super::sense::Acoustics>();
    let epoch = e.world.resource::<Epoch>();
    // 55.02° and 55.20° share one 0.25° cell; the floor differs by 180 m there.
    let a = super::navalops::water_depth(ac, epoch, Tick(0), 55.02 * DEG, 18.0 * DEG).unwrap();
    let b = super::navalops::water_depth(ac, epoch, Tick(0), 55.20 * DEG, 18.0 * DEG).unwrap();
    assert!((a - 40.0).abs() <= 5.0 && (b - 220.0).abs() <= 5.0, "{a} {b}");
    assert_eq!(crate::acoustic::propagation_month(12), 1);
    assert_eq!(crate::acoustic::propagation_month(8), 7);
}

// --- Point 27.17: lasers off at the start, satellite jammers heard -----------------------------

#[test]
fn a_dazzling_laser_is_fitted_switched_off() {
    let mut e = Engine::new(1);
    e.spawn(mover(1, 1, 55.0, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.fit_laser(UnitId(1), 1_500_000.0);
    assert!(!e.counter_space().lasers[&UnitId(1)].on);
    e.submit(Command::SetJammer { unit: UnitId(1), kind: JAM_LASER, on: true });
    e.run_until(Tick(10));
    assert!(e.counter_space().lasers[&UnitId(1)].on);
}

// --- Points 27.21 and 27.22: sensors and jammers ------------------------------------------------

/// A contact stays "detected" for `CLASSIFY_S`, then its domain is told.
#[test]
fn a_contact_is_detected_before_it_is_classified() {
    let mut e = Engine::new(5);
    let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 100_000.0, 2.0));
    e.spawn(mover(1, 0, 55.0, 20.0, 9000.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 1, 55.3, 20.0, 8000.0, 0.0, 0.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    e.run_until(Tick(100 * 12));
    let t = e.picture(0).track_of(UnitId(2)).cloned().expect("shown");
    assert!(t.hits >= 3 && t.class == Class::Detected, "{t:?}");
    e.run_until(Tick(100 * 40));
    assert_eq!(e.picture(0).track_of(UnitId(2)).map(|t| t.class), Some(Class::Classified));
}

/// A pulse-Doppler airborne radar sees a ship standing still (sea-search mode).
#[test]
fn an_airborne_doppler_radar_sees_a_ship() {
    let mut e = Engine::new(5);
    let mut m = test_sensor(SensorKind::Radar, AIR | SURFACE, 150_000.0, 2.0);
    m.radar = Some(super::sense::RadarPhys { r50_5m2: 80_000.0, doppler: true, frequency: 10e9 });
    let radar = e.add_sensor_model(m);
    e.spawn(mover(1, 0, 55.0, 18.0, 6000.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 1, 55.4, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    let sig = e.add_signature(Signature { rcs: [3000.0; 4], ..test_signature() });
    e.set_signature(UnitId(2), sig).unwrap();
    e.run_until(Tick(100 * 30));
    assert!(e.picture(0).track_of(UnitId(2)).is_some());
}

/// A destroyed passive sensor hears nothing.
#[test]
fn a_destroyed_passive_sensor_hears_nothing() {
    let run = |broken: bool| {
        let mut e = Engine::new(5);
        let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 100_000.0, 2.0));
        let esm = e.add_sensor_model(test_sensor(SensorKind::Esm, AIR | SURFACE, 300_000.0, 2.0));
        e.spawn(mover(1, 0, 55.0, 18.0, 9000.0, 0.0, 0.0)).unwrap();
        e.spawn(mover(2, 1, 55.4, 18.0, 0.0, 0.0, 0.0)).unwrap();
        e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
        e.fit_sensors(UnitId(2), vec![Fit { model: esm, on: true }]).unwrap();
        if broken {
            let mut h = super::damage::Hull::new(1000.0);
            h.systems.push(super::damage::System { kind: super::damage::SysKind::Sensor(0), zone: 0, state: super::damage::SysState::Destroyed, was_on: true });
            e.world.resource_mut::<super::damage::Hulls>().0.insert(UnitId(2), h);
        }
        e.run_until(Tick(100 * 30));
        e.picture(1).track_of(UnitId(1)).is_some()
    };
    assert!(run(false) && !run(true));
}

/// `SetJammer` switches one kind of jammer only; `SetJamming` all of them.
#[test]
fn one_kind_of_jammer_is_switched_alone() {
    let mut e = Engine::new(1);
    e.spawn(mover(1, 1, 55.0, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.fit_jammers(UnitId(1), vec![super::sense::Jammer { power: 1000.0, gain_db: 10.0, bandwidth: 1e8, on: false }]).unwrap();
    e.fit_comm_jammers(UnitId(1), vec![comms::CommJammer { erp: 500.0, band: (3e7, 3e8), on: false }]).unwrap();
    e.submit(Command::SetJammer { unit: UnitId(1), kind: JAM_COMMS, on: true });
    e.run_until(Tick(10));
    assert!(e.comms().jammers[&UnitId(1)][0].on && !e.jammers(UnitId(1)).unwrap()[0].on);
    e.submit(Command::SetJamming { unit: UnitId(1), on: true });
    e.run_until(Tick(20));
    assert!(e.jammers(UnitId(1)).unwrap()[0].on);
    // Latency grade "none" is no delay (point 27.22).
    assert_eq!(comms::hop_delay(0), 0.0);
    assert_eq!(comms::hop_delay(2), 60.0);
}
