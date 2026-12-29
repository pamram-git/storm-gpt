//! Determinism tests of the engine (lot P1): continuous run = save + resume = replay,
//! 1 thread = several threads, orders applied at the next tick and journaled.

use super::save::{Replay, SaveError, Snapshot, KEYFRAME_TICKS};
use super::*;
use crate::math::DEG;
use super::sense::{Class, Emitter, Fit, RadarPhys, SensorKind, SensorModel, Signature, SonarPhys, Track, AIR, LAND, SUBSURFACE, SURFACE};

/// Synthetic land: rolling hills, a forest band from 54.15 to 54.3°N, a lake around (54.6°N, 14.9°E).
struct TestLand;
impl crate::ground::Land for TestLand {
    fn elevation(&self, lat: f64, lon: f64) -> f64 { 60.0 + 40.0 * crate::math::sin(lon * 400.0) * crate::math::cos(lat * 300.0) }
    fn cover(&self, lat: f64, lon: f64) -> crate::ground::Cover {
        use crate::ground::Cover;
        let (la, lo) = (lat / DEG, lon / DEG);
        if (la - 54.6).abs() < 0.05 && (lo - 14.9).abs() < 0.08 { Cover::Water } else if la > 54.15 && la < 54.3 { Cover::Tree } else { Cover::Crop }
    }
}
pub(super) fn test_land() -> std::sync::Arc<dyn crate::ground::Land> { std::sync::Arc::new(TestLand) }

/// `n` units; one in four (ids 1003, 1007…) is an aircraft flying the test flight model, one in
/// four (ids 1002, 1006…) a submarine with the test model, one in four (ids 1001, 1005…) a tank
/// on the synthetic land.
fn world(n: u32, seed: u64) -> Engine {
    let mut e = Engine::new(seed);
    e.set_land(test_land());
    let tank = e.add_ground_model(crate::ground::test_tank());
    e.add_route(vec![(54.6 * DEG, 14.6 * DEG), (54.9 * DEG, 14.6 * DEG)]);
    let fighter = e.add_air_model(crate::flight::test_fighter());
    let kilo = e.add_sea_model(crate::naval::test_kilo());
    for i in 0..n {
        let lat = (54.0 + (i % 40) as f64 * 0.05) * DEG;
        let lon = (14.0 + (i / 40) as f64 * 0.07) * DEG;
        let air = i % 4 == 3;
        let (motion, alt, spd, fuel, max_speed) = if air { (Motion::Air(fighter), 3000.0 + i as f64, 240.0, 1500.0 + i as f64, 340.0) }
                                                  else if i % 4 == 2 { (Motion::Sea(kilo), -50.0 - i as f64 % 30.0, 0.0, 100_000.0, 12.0) }
                                                  else if i % 4 == 1 { (Motion::Ground(tank), 0.0, 0.0, 1100.0, 60.0 / 3.6) }
                                                  else { (Motion::Kinematic, 0.0, 0.0, 0.0, 5.0 + (i % 50) as f64) };
        e.spawn(UnitSpec { id: UnitId(1000 + i), side: (i % 2) as u8, platform: i % 17, lat, lon, alt,
                           hdg: 0.0, max_speed, motion, spd, fuel, home: air.then_some((lat, lon, 0.0)) }).unwrap();
    }
    // Sensors (lot P4): every aircraft a radar and an ESM, every submarine a passive sonar,
    // every other unit an eye; so that the determinism tests also cover detection.
    let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 60_000.0, 2.0));
    let esm = e.add_sensor_model(test_sensor(SensorKind::Esm, AIR | SURFACE | LAND, 150_000.0, 5.0));
    let sonar = e.add_sensor_model(test_sensor(SensorKind::SonarPassive, SURFACE | SUBSURFACE, 20_000.0, 10.0));
    let eye = e.add_sensor_model(test_sensor(SensorKind::Visual, AIR | SURFACE | LAND, 8_000.0, 1.0));
    for i in 0..n {
        let f = match i % 4 { 3 => vec![Fit { model: radar, on: true }, Fit { model: esm, on: true }], 2 => vec![Fit { model: sonar, on: true }], _ => vec![Fit { model: eye, on: true }] };
        e.fit_sensors(UnitId(1000 + i), f).unwrap();
    }
    let sig = e.add_signature(test_signature());
    for i in 0..n { e.set_signature(UnitId(1000 + i), sig).unwrap(); }
    e
}

pub(super) fn test_signature() -> Signature {
    Signature { rcs: [5.0, 10.0, 5.0, 15.0], visual: [7e3, 14e3, 7e3, 18e3], visual_class: [3e3, 7e3, 3e3, 9e3], ir: [7e3, 17e3, 26e3, 20e3], ir_class: [3e3, 7e3, 3e3, 9e3], ..Default::default() }
}

pub(super) fn test_sensor(kind: SensorKind, domains: u8, range: f64, scan: f64) -> SensorModel {
    SensorModel { name: format!("{kind:?}"), kind, domains, range_max: range, scan, accuracy_range: 150.0, accuracy_angle: 0.01,
        emitter: (kind == SensorKind::Radar).then_some(Emitter { peak_power: 20_000.0, gain_dbi: 33.0, frequency: 9.5e9, sector: crate::math::PI }),
        esm_dbm: -60.0, precise_id: true, zoom: (1.0, 1.0), radar: None, sonar: None }
}

/// Orders given along the run: (tick at which they are submitted, command).
fn script(n: u32) -> Vec<(u64, Command)> {
    let mut v = Vec::new();
    for i in 0..n {
        let u = UnitId(1000 + i);
        if i % 8 == 7 { v.push((0, Command::Patrol { unit: u, route: 0, speed: 230.0, alt: 6000.0 })); }
        else { v.push((0, Command::Goto { unit: u, lat: (57.0 - (i % 7) as f64 * 0.3) * DEG, lon: (20.0 + (i % 5) as f64 * 0.4) * DEG, speed: 400.0 })); }
        if i % 3 == 0 { v.push((3000 + i as u64, Command::SetSpeed { unit: u, speed: 7.5 })); }
        if i % 11 == 0 { v.push((9000, Command::Stop { unit: u })); }
    }
    v.push((500, Command::Stop { unit: UnitId(999_999) })); // unknown unit: rejected, still journaled
    v.sort_by_key(|(t, _)| *t);
    v
}

fn run(e: &mut Engine, script: &[(u64, Command)], until: u64) {
    let mut i = script.iter().position(|(t, _)| *t >= e.tick().0).unwrap_or(script.len());
    while e.tick().0 < until {
        while i < script.len() && script[i].0 == e.tick().0 { e.submit(script[i].1); i += 1; }
        e.step();
    }
}

#[test]
fn order_applies_at_next_tick_and_is_journaled() {
    let mut e = world(1, 1);
    e.submit(Command::SetAltitude { unit: UnitId(1000), alt: 3000.0 });
    assert_eq!(e.unit(UnitId(1000)).unwrap().alt, 0.0);
    e.step(); // tick 0 → 1: order due at tick 1, not yet
    assert_eq!(e.unit(UnitId(1000)).unwrap().alt, 0.0);
    e.step(); // tick 1: applied
    assert_eq!(e.unit(UnitId(1000)).unwrap().alt, 3000.0);
    assert_eq!(e.journal().len(), 1);
    assert_eq!(e.journal()[0].tick, Tick(1));
}

#[test]
fn preview_shows_due_orders_and_leaves_the_engine_untouched() {
    let (mut a, mut b) = (world(20, 3), world(20, 3));
    a.run_until(Tick(250));
    b.run_until(Tick(250));
    assert!(!a.has_orders_due_next());
    let c = Command::SetAltitude { unit: UnitId(1000), alt: 3000.0 };
    a.submit(c);
    b.submit(c);
    assert!(a.has_orders_due_next());
    let before = a.fingerprint();
    let p = a.preview().unwrap();
    assert_eq!(p.tick(), Tick(250));
    assert_eq!(p.unit(UnitId(1000)).unwrap().alt, 3000.0);
    assert_eq!(p.journal().len(), a.journal().len() + 1);
    assert_eq!(a.fingerprint(), before);
    assert_eq!(a.unit(UnitId(1000)), b.unit(UnitId(1000)));
    a.run_until(Tick(600));
    b.run_until(Tick(600));
    assert_eq!(a.fingerprint(), b.fingerprint());
    assert_eq!(a.journal(), b.journal());
}

#[test]
fn goto_reaches_target_at_platform_speed() {
    let mut e = world(1, 1);
    let (lat0, lon0) = (e.unit(UnitId(1000)).unwrap().lat, e.unit(UnitId(1000)).unwrap().lon);
    let (lat1, lon1) = motion::destination(lat0, lon0, 90.0 * DEG, 1000.0); // 1 km east
    e.submit(Command::Goto { unit: UnitId(1000), lat: lat1, lon: lon1, speed: 1e6 }); // clamped to 5 m/s
    e.run_until(Tick(100 * 150)); // 150 s
    let u = e.unit(UnitId(1000)).unwrap();
    let d = motion::distance(u.lat, u.lon, lat1, lon1);
    assert!(d > 200.0 && d < 300.0, "about 750 m covered in 150 s, {d} m left");
    e.run_until(Tick(100 * 300));
    let u = e.unit(UnitId(1000)).unwrap();
    assert_eq!((u.lat, u.lon, u.task), (lat1, lon1, Task::Idle));
    assert_eq!(e.stats().arrivals, 1);
}

#[test]
fn continuous_equals_save_resume_equals_replay() {
    let s = script(300);
    let end = 20_000;
    let initial = world(300, 7).snapshot();

    let mut a = world(300, 7);
    run(&mut a, &s, end);

    let mut b = world(300, 7);
    run(&mut b, &s, 8_123);
    let bytes = b.snapshot().to_bytes();
    let mut b = Engine::from_snapshot(&Snapshot::from_bytes(&bytes).unwrap()).unwrap();
    b.set_land(test_land());
    run(&mut b, &s, end);

    let c = Engine::replay(&initial, a.journal(), Tick(end), &a.land(), None).unwrap();

    assert_eq!(a.fingerprint(), b.fingerprint());
    assert_eq!(a.fingerprint(), c.fingerprint());
    assert_eq!(a.units(), c.units());
    assert_eq!(a.stats().orders_rejected, 1);
}

#[test]
fn thread_count_does_not_change_the_result() {
    let s = script(500);
    let fp = |threads: usize| {
        rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap().install(|| {
            let mut e = world(500, 3);
            run(&mut e, &s, 6_000);
            e.fingerprint()
        })
    };
    assert_eq!(fp(1), fp(4));
}

#[test]
fn replay_key_frames_allow_seeking() {
    let s = script(50);
    let mut a = world(50, 5);
    let initial = a.snapshot();
    let end = 2 * KEYFRAME_TICKS + 1234;
    run(&mut a, &s, end);
    let (r, last) = Replay::build(initial, a.journal().to_vec(), Tick(end), a.land(), None).unwrap();
    assert_eq!(last.fingerprint(), a.fingerprint());
    assert_eq!(r.keyframes(), vec![Tick(0), Tick(KEYFRAME_TICKS), Tick(2 * KEYFRAME_TICKS)]);
    let mid = Tick(KEYFRAME_TICKS + 777);
    let mut direct = world(50, 5);
    run(&mut direct, &s, mid.0);
    assert_eq!(r.seek(mid).unwrap().fingerprint(), direct.fingerprint());
}

/// Lot V0d (F-05, F-141): the replay player, played forward in small steps, sent back between two
/// key frames and forward again, gives the fingerprint of the run at every instant; the initial
/// image travels in the save (format 54) and is what the player starts from.
#[test]
fn rewind_replays_the_run_bit_for_bit_and_seeks() {
    use super::save::{Dress, Rewind};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let s = script(50);
    let mut a = world(50, 5);
    let initial = a.snapshot();
    let end = 2 * KEYFRAME_TICKS + 1234;
    run(&mut a, &s, end);
    let dressed = Arc::new(AtomicUsize::new(0));
    let d2 = dressed.clone();
    let dress: Dress = Arc::new(move |_e: &mut Engine| { d2.fetch_add(1, Ordering::Relaxed); });
    let mut r = Rewind::new(&initial, a.journal().to_vec(), Tick(end), a.land(), None, Some(dress)).unwrap();
    assert_eq!((r.start(), r.end()), (Tick(0), Tick(end)));
    while !r.advance(Tick(end + 10_000), 997) {}
    assert_eq!(r.tick(), Tick(end), "never past the end");
    assert_eq!(r.engine().fingerprint(), a.fingerprint());
    assert_eq!(r.keyframes(), vec![Tick(0), Tick(KEYFRAME_TICKS), Tick(2 * KEYFRAME_TICKS)]);
    // Back to an instant between two key frames.
    let mid = Tick(KEYFRAME_TICKS + 777);
    let mut direct = world(50, 5);
    run(&mut direct, &s, mid.0);
    r.goto(mid).unwrap();
    assert_eq!(r.engine().fingerprint(), direct.fingerprint());
    assert_eq!(r.engine().units(), direct.units());
    // Further back (the start), then forward again to the end.
    // (the orders still to come wait in the replay engine, so only the units are compared there).
    r.goto(Tick(0)).unwrap();
    assert_eq!(r.engine().units(), world(50, 5).units());
    r.goto(Tick(end)).unwrap();
    assert_eq!(r.engine().fingerprint(), a.fingerprint());
    assert!(dressed.load(Ordering::Relaxed) >= 3, "every rebuilt engine is dressed");
    // The save carries the initial image (format 54), read back for the player.
    let snap = a.snapshot();
    let bytes = snap.to_bytes_with(7, Some(&initial.to_bytes()));
    assert_eq!(Snapshot::from_bytes(&bytes).unwrap(), snap);
    assert_eq!(Snapshot::base_of(&bytes).unwrap(), Some(7));
    let origin = Snapshot::origin_of(&bytes).unwrap().expect("initial image");
    assert_eq!(Snapshot::from_bytes(&origin).unwrap(), initial);
    // Saved again with that save as its origin: only the image of the origin is kept.
    let again = snap.to_bytes_with(7, Some(&bytes));
    assert_eq!(Snapshot::from_bytes(&Snapshot::origin_of(&again).unwrap().unwrap()).unwrap(), snap);
    assert_eq!(Snapshot::origin_of(&snap.to_bytes()).unwrap(), None);
    let mut r2 = Rewind::from_bytes(&origin, Snapshot::from_bytes(&bytes).unwrap().journal, Tick(end), a.land(), None, None).unwrap();
    r2.goto(mid).unwrap();
    assert_eq!(r2.engine().fingerprint(), direct.fingerprint());
    // A format 53 save (same layout, no initial image) is still read.
    let mut old = snap.to_bytes_for(7);
    old[8..12].copy_from_slice(&53u32.to_le_bytes());
    assert_eq!(Snapshot::from_bytes(&old).unwrap(), snap);
    assert_eq!(Snapshot::origin_of(&old).unwrap(), None);
    // Pacing of the player: 60 simulated seconds per wall second, in frames of 16 ms.
    let mut carry = 0.0;
    let n: u64 = (0..1000).map(|_| Rewind::ticks_for(60.0, 0.016, &mut carry)).sum();
    assert!((95_999..=96_000).contains(&n), "{n}");
    let mut carry = 0.0;
    let slow: u64 = (0..100).map(|_| Rewind::ticks_for(0.5, 0.016, &mut carry)).sum();
    assert!((79..=80).contains(&slow), "{slow}");
    // A trailer cut short is refused cleanly.
    let mut cut = bytes.clone();
    let n = cut.len();
    cut[n - 16..n - 8].copy_from_slice(&(u64::MAX / 2).to_le_bytes());
    assert!(matches!(Snapshot::from_bytes(&cut), Err(SaveError::Corrupt(_))));
}

#[test]
fn saves_record_the_equipment_base() {
    use crate::engine::save::base_fingerprint;
    let snap = world(3, 1).snapshot();
    let id = base_fingerprint(b"some compiled base");
    assert_ne!(id, base_fingerprint(b"another compiled base"));
    let bytes = snap.to_bytes_for(id);
    assert_eq!(Snapshot::base_of(&bytes).unwrap(), Some(id));
    assert_eq!(Snapshot::from_bytes(&bytes).unwrap(), snap);
    assert_eq!(Snapshot::base_of(&snap.to_bytes()).unwrap(), None);
    // A format 52 save (no fingerprint in the header) is still read, without a base.
    let raw = lz4_flex::decompress_size_prepended(&bytes[20..]).unwrap();
    let mut old = bytes[..8].to_vec();
    old.extend_from_slice(&52u32.to_le_bytes());
    old.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    assert_eq!(Snapshot::base_of(&old).unwrap(), None);
    assert_eq!(Snapshot::from_bytes(&old).unwrap(), snap);
    // A format 53 header cut short is refused cleanly.
    assert!(matches!(Snapshot::from_bytes(&bytes[..16]), Err(SaveError::Corrupt(_))));
}

#[test]
fn an_oversized_image_size_is_refused_before_allocating() {
    let mut b = world(3, 1).snapshot().to_bytes();
    // The lz4 block starts with the announced image size (u32): claim 4 GiB - 1.
    b[20..24].copy_from_slice(&u32::MAX.to_le_bytes());
    match Snapshot::from_bytes(&b) {
        Err(SaveError::Corrupt(m)) => assert!(m.contains("announced image"), "{m}"),
        r => panic!("{r:?}"),
    }
    // Just above the bound, same answer; the real size is accepted.
    b[20..24].copy_from_slice(&((crate::engine::save::MAX_IMAGE + 1) as u32).to_le_bytes());
    assert!(matches!(Snapshot::from_bytes(&b), Err(SaveError::Corrupt(_))));
    assert!(Snapshot::from_bytes(&b[..22]).is_err());
}

#[test]
fn invalid_saves_are_refused_cleanly() {
    assert_eq!(Snapshot::from_bytes(b"hello world, not a save").unwrap_err(), SaveError::NotASave);
    let mut b = world(3, 1).snapshot().to_bytes();
    b[8] = 99;
    assert_eq!(Snapshot::from_bytes(&b).unwrap_err(), SaveError::Format(99));
    let mut b = world(3, 1).snapshot().to_bytes();
    let n = b.len();
    b.truncate(n - 5);
    assert!(matches!(Snapshot::from_bytes(&b), Err(SaveError::Corrupt(_))));
    let mut e = world(2, 1);
    assert!(e.spawn(UnitSpec { id: UnitId(1000), side: 0, platform: 0, lat: 0.0, lon: 0.0, alt: 0.0, hdg: 0.0, max_speed: 1.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).is_err());
}

#[test]
fn aircraft_fly_burn_fuel_and_crash_when_dry() {
    let mut e = world(4, 2);
    let id = UnitId(1003);
    let u0 = e.unit(id).unwrap();
    let (lat1, lon1) = motion::destination(u0.lat, u0.lon, 90.0 * DEG, 50_000.0);
    e.submit(Command::Goto { unit: id, lat: lat1, lon: lon1, speed: 240.0 });
    e.submit(Command::SetAltitude { unit: id, alt: 6000.0 });
    e.run_until(Tick(100 * 120));
    let u = e.unit(id).unwrap();
    assert!(u.fuel < u0.fuel && u.alt > u0.alt && u.alive, "{u:?}");
    let (_, brg) = motion::distance_bearing(u.lat, u.lon, lat1, lon1);
    assert!((u.hdg - brg).abs() < 2.0 * DEG, "{u:?} bearing {brg}");
    // A crosswind does not push the aircraft off its route: it crabs.
    e.set_wind(Wind { east: 0.0, north: 30.0 });
    e.run_until(Tick(100 * 240));
    let u = e.unit(id).unwrap();
    assert_eq!(e.stats().arrivals, 1, "{u:?}");
    // Low on fuel, it goes home on its own whatever it was told (lot P9, 21/11/2026: the bingo
    // used to watch patrols only) and lands before its tanks run dry.
    e.submit(Command::SetAltitude { unit: id, alt: 0.0 });
    e.run_until(Tick(100 * 3600 * 2));
    let u = e.unit(id).unwrap();
    assert!(u.alive && e.stats().crashes == 0 && e.stats().arrivals >= 2, "{u:?}");
    // With no home base it cannot: out of fuel, low, it glides down and crashes.
    let mut e = world(4, 2);
    let u0 = e.unit(id).unwrap();
    let spec = UnitSpec { id: UnitId(2000), side: 0, platform: u0.platform, lat: u0.lat, lon: u0.lon, alt: 500.0, hdg: 0.0, max_speed: 340.0, motion: u0.motion, spd: 240.0, fuel: 300.0, home: None };
    e.spawn(spec).unwrap();
    e.submit(Command::SetAltitude { unit: UnitId(2000), alt: 0.0 });
    e.run_until(Tick(100 * 3600 * 2));
    assert!(!e.unit(UnitId(2000)).unwrap().alive);
    assert_eq!(e.stats().crashes, 1);
}

#[test]
fn bingo_brings_any_aircraft_home() {
    // A strike aircraft sent far away and left to loiter there (the raid scenario lost its four
    // Su-30 and Su-34 this way): it turns back at bingo and lands with fuel to spare.
    let mut e = world(4, 2);
    let id = UnitId(1003);
    let u0 = e.unit(id).unwrap();
    let (lat1, lon1) = motion::destination(u0.lat, u0.lon, 90.0 * DEG, 400_000.0);
    e.submit(Command::Goto { unit: id, lat: lat1, lon: lon1, speed: 300.0 });
    let mut seen_rtb = false;
    for k in 1..=240 {
        e.run_until(Tick(100 * 60 * k));
        let u = e.unit(id).unwrap();
        seen_rtb |= u.task == Task::ReturnToBase;
        assert!(u.alive, "{u:?}");
    }
    assert!(seen_rtb && e.stats().crashes == 0);
}

#[test]
fn submarine_sails_dives_and_stops_at_its_point() {
    let mut e = world(3, 4);
    let id = UnitId(1002);
    let u0 = e.unit(id).unwrap();
    let (lat1, lon1) = motion::destination(u0.lat, u0.lon, 45.0 * DEG, 5_000.0);
    e.submit(Command::Goto { unit: id, lat: lat1, lon: lon1, speed: 5.0 * 1852.0 / 3600.0 });
    e.submit(Command::SetAltitude { unit: id, alt: -150.0 });
    e.run_until(Tick(100 * 3600));
    let u = e.unit(id).unwrap();
    assert_eq!(u.task, Task::Idle, "{u:?}");
    // It coasts about one hull length past the point after stopping the engine.
    assert!(motion::distance(u.lat, u.lon, lat1, lon1) < 100.0 && (u.alt + 150.0).abs() < 1.0 && u.battery < 8000.0, "{u:?}");
    // Stopped: it no longer moves.
    e.run_until(Tick(100 * 3900));
    let v = e.unit(id).unwrap();
    assert!(v.spd < 0.05 && motion::distance(u.lat, u.lon, v.lat, v.lon) < 60.0, "{v:?}");
}

#[test]
fn tank_slows_in_forest_and_stops_at_water() {
    let mut e = world(2, 6);
    let id = UnitId(1001);
    let land = TestLand;
    use crate::ground::Land;
    // Across crops then into the forest band (north): slower in the forest.
    e.submit(Command::Goto { unit: id, lat: 54.28 * DEG, lon: 14.0 * DEG, speed: 99.0 });
    let speed_in = |e: &mut Engine, cover: crate::ground::Cover| {
        for _ in 0..200_000 { e.step(); let u = e.unit(id).unwrap(); if land.cover(u.lat, u.lon) == cover && e.tick().0.is_multiple_of(1000) { return u.spd; } }
        panic!("never reached {cover:?}");
    };
    let crop = speed_in(&mut e, crate::ground::Cover::Crop);
    let tree = speed_in(&mut e, crate::ground::Cover::Tree);
    assert!(tree < 0.6 * crop, "crop {crop} tree {tree}");
    let u = e.unit(id).unwrap();
    assert!((u.alt - land.elevation(u.lat, u.lon)).abs() < 1e-9 && u.fuel < 1100.0);
    // Towards the lake: stops at its edge.
    e.submit(Command::Goto { unit: id, lat: 54.6 * DEG, lon: 14.9 * DEG, speed: 99.0 });
    e.run_until(Tick(e.tick().0 + 100 * 3 * 3600));
    let u = e.unit(id).unwrap();
    assert!(u.spd < 0.01 && matches!(u.task, Task::Goto { .. }), "{u:?}");
    assert_ne!(land.cover(u.lat, u.lon), crate::ground::Cover::Water);
    // To a point beyond the lake: it goes round it and arrives.
    let arrivals = e.stats().arrivals;
    e.submit(Command::Goto { unit: id, lat: 54.75 * DEG, lon: 14.9 * DEG, speed: 99.0 });
    e.run_until(Tick(e.tick().0 + 100 * 3 * 3600));
    let u = e.unit(id).unwrap();
    assert!(u.task == Task::Idle && e.stats().arrivals > arrivals, "{u:?}");
}

#[test]
fn patrol_bingo_return_refuel_and_resume() {
    let mut e = world(4, 9);
    let id = UnitId(1003);
    let home = e.unit(id).unwrap().home.unwrap();
    e.submit(Command::Patrol { unit: id, route: 0, speed: 230.0, alt: 6000.0 });
    // 1 503 kg of fuel at about 40 kg/min: bingo within the hour, then home.
    let mut seen = (false, false, false);
    let mut legs = std::collections::BTreeSet::new();
    for _ in 0..(100 * 3 * 3600) {
        e.step();
        let u = e.unit(id).unwrap();
        match u.task {
            Task::Patrol { leg, .. } => { legs.insert(leg); if seen.1 { seen.2 = true; break; } }
            Task::ReturnToBase => seen.0 = true,
            Task::Grounded { .. } => { seen.1 = true; assert!(motion::distance(u.lat, u.lon, home.0, home.1) < 1.0 && u.spd == 0.0); }
            _ => {}
        }
        assert!(u.alive, "{u:?}");
    }
    assert!(legs.len() == 2, "both patrol points flown: {legs:?}");
    assert_eq!(seen, (true, true, true), "bingo → base → turnaround → patrol again");
    let u = e.unit(id).unwrap();
    assert!((u.fuel - 3200.0).abs() < 50.0, "refuelled to full tanks: {}", u.fuel);
}

#[test]
fn rates_are_phase_shifted() {
    let due = |r: Rate| (0..1000).filter(|&t| r.due(Tick(t))).collect::<Vec<_>>();
    assert_eq!(due(Rate::Hz10).len(), 100);
    assert_eq!(due(Rate::Hz1), vec![50, 150, 250, 350, 450, 550, 650, 750, 850, 950]);
    assert_eq!(due(Rate::Hz01), vec![505]);
}

#[test]
fn radar_sees_within_range_and_horizon_esm_hears_emitters() {
    let mut e = Engine::new(5);
    let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 100_000.0, 2.0));
    let esm = e.add_sensor_model(test_sensor(SensorKind::Esm, AIR | SURFACE, 300_000.0, 5.0));
    let k = |id: u32, side: u8, lat: f64, alt: f64| UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: 20.0 * DEG, alt, hdg: 0.0,
        max_speed: 0.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None };
    e.spawn(k(1, 0, 55.0, 9000.0)).unwrap();                 // radar aircraft
    e.spawn(k(2, 1, 55.4, 8000.0)).unwrap();                 // 44 km: seen
    e.spawn(k(3, 1, 56.4, 8000.0)).unwrap();                 // 156 km: out of range
    e.spawn(k(4, 1, 55.7, 60.0)).unwrap();                   // 78 km, very low: beyond the horizon? no, 4120(√9000+√60) ≈ 423 km
    e.spawn(k(5, 1, 55.0 + 0.85, 0.0)).unwrap();             // ship 94 km: within range, close to the edge
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    e.fit_sensors(UnitId(2), vec![Fit { model: esm, on: true }]).unwrap();
    e.run_until(Tick(100 * 30));
    let blue = e.picture(0);
    assert!(blue.track_of(UnitId(2)).is_some() && blue.track_of(UnitId(3)).is_none(), "{blue:?}");
    let t2 = blue.track_of(UnitId(2)).unwrap();
    assert!(t2.class == Class::Classified && t2.domain == AIR && t2.by & SensorKind::Radar.bit() != 0 && t2.error < 2_000.0, "{t2:?}");
    // Contact numbers start at 1 and never expose the object id; a contact not yet confirmed
    // holds a provisional number, never shown (TA-06).
    assert!(blue.confirmed().all(|t| t.contact >= 1 && t.contact <= blue.next_contact));
    assert!(blue.tracks.values().all(|t| t.hits >= 3 || t.contact >= super::fusion::PROVISIONAL));
    // The red aircraft hears the blue radar and identifies it.
    let red = e.picture(1);
    assert_eq!(red.track_of(UnitId(1)).map(|t| t.class), Some(Class::Identified), "{red:?}");
    // Radar off: the ESM loses it (the track is no longer refreshed), the blue picture ages.
    e.submit(Command::SetEmission { unit: UnitId(1), on: false });
    e.run_until(Tick(100 * 90));
    let red = e.picture(1);
    let t = red.track_of(UnitId(1)).unwrap();
    assert!(t.last.0 < 100 * 32 && t.by == 0 && t.error > 30.0, "{t:?}");
    assert!(!e.fits(UnitId(1))[0].on);
    // A sensor below the horizon of a low target: a ship radar at sea level against a ship 60 km away.
    let mut e = Engine::new(5);
    let r = e.add_sensor_model(test_sensor(SensorKind::Radar, SURFACE, 100_000.0, 1.0));
    e.spawn(k(1, 0, 55.0, 0.0)).unwrap();
    e.spawn(k(2, 1, 55.55, 0.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: r, on: true }]).unwrap();
    e.run_until(Tick(100 * 20));
    assert!(e.picture(0).tracks.is_empty(), "61 km is beyond the 32 km horizon of two 15 m masts");
}

#[test]
fn pictures_survive_save_and_resume() {
    let n = 40;
    let mut a = world(n, 21);
    run(&mut a, &script(n), 100 * 120);
    assert!(!a.picture(0).tracks.is_empty() || !a.picture(1).tracks.is_empty(), "the test world detects something");
    let snap = a.snapshot();
    let mut b = Engine::from_snapshot(&Snapshot::from_bytes(&snap.to_bytes()).unwrap()).unwrap();
    b.set_land(test_land());
    run(&mut a, &script(n), 100 * 400);
    run(&mut b, &script(n), 100 * 400);
    assert_eq!(a.fingerprint(), b.fingerprint());
    assert_eq!(a.picture(0), b.picture(0));
}

#[test]
fn eyes_need_light_and_clear_air_thermal_imagers_less() {
    use crate::weather::{Conditions, Timeline, Weather};
    // Two ships 3.4 km apart, head-on: within half the 7 km visual reference range by day.
    let setup = |start_utc: f64, vis: f64| {
        let mut e = Engine::new(9);
        e.set_start(start_utc);
        e.set_weather(Weather { default: Timeline(vec![(Tick(0), Conditions { visibility: vis, ..Conditions::default() })]), zones: vec![] });
        let eye = e.add_sensor_model(test_sensor(SensorKind::Visual, SURFACE, 30_000.0, 1.0));
        let flir = e.add_sensor_model(test_sensor(SensorKind::Infrared, SURFACE, 30_000.0, 1.0));
        let k = |id: u32, side: u8, lat: f64, hdg: f64| UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: 20.0 * DEG, alt: 0.0, hdg,
            max_speed: 0.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None };
        e.spawn(k(1, 0, 55.0, 0.0)).unwrap();
        e.spawn(k(2, 1, 55.0306, crate::math::PI)).unwrap();
        e.spawn(k(3, 0, 55.0, 0.0)).unwrap();
        e.fit_sensors(UnitId(1), vec![Fit { model: eye, on: true }]).unwrap();
        e.fit_sensors(UnitId(3), vec![Fit { model: flir, on: true }]).unwrap();
        let sig = e.add_signature(test_signature());
        for id in 1..=3 { e.set_signature(UnitId(id), sig).unwrap(); }
        e.run_until(Tick(100 * 60));
        let t = e.picture(0).track_of(UnitId(2)).cloned();
        t.map(|t| (t.by, t.class))
    };
    let noon = crate::astro::unix_time(2027, 6, 21, 11, 0, 0.0);
    let night = crate::astro::unix_time(2027, 12, 21, 23, 0, 0.0);
    let eye = SensorKind::Visual.bit();
    let ir = SensorKind::Infrared.bit();
    // Day, clear: seen by both, classified (3.4 km is beyond the 3 km classification range).
    let day = setup(noon, 20_000.0).unwrap();
    assert!(day.0 & eye != 0 && day.0 & ir != 0 && day.1 == Class::Classified, "{day:?}");
    // Night: the eye loses it, the thermal imager keeps it.
    let dark = setup(night, 20_000.0).unwrap();
    assert!(dark.0 & eye == 0 && dark.0 & ir != 0, "{dark:?}");
    // Fog of 1 km: nobody at 3.4 km.
    assert_eq!(setup(noon, 1_000.0).map(|x| x.0 & (eye | ir)).unwrap_or(0), 0);
}

#[test]
fn radar_follows_the_fourth_root_of_rcs_and_has_a_notch() {
    let rp = RadarPhys { r50_5m2: 100_000.0, doppler: true, frequency: 9.5e9 };
    assert!((rp.range_at(0.5, 5.0) - 100_000.0).abs() < 1.0);
    assert!((rp.range_at(0.5, 80.0) - 200_000.0).abs() < 1.0);
    assert!(rp.range_at(0.9, 5.0) < 0.7 * 100_000.0);
    // In the engine: a fighter radar at 9 km against two aircraft at 60 km and 2 km altitude, one
    // flying straight at it, one beaming (90°) at 200 m/s: the second sits in the notch.
    let mut e = Engine::new(3);
    let mut m = test_sensor(SensorKind::Radar, AIR, 150_000.0, 1.0);
    m.radar = Some(rp);
    let radar = e.add_sensor_model(m);
    let k = |id: u32, side: u8, lat: f64, alt: f64, hdg: f64, spd: f64| UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: 20.0 * DEG, alt, hdg,
        max_speed: 300.0, motion: Motion::Kinematic, spd, fuel: 0.0, home: None };
    e.spawn(k(1, 0, 55.0, 9000.0, 0.0, 0.0)).unwrap();
    e.spawn(k(2, 1, 55.54, 2000.0, crate::math::PI, 200.0)).unwrap();
    e.spawn(k(3, 1, 55.54, 2000.0, 0.5 * crate::math::PI, 200.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    let sig = e.add_signature(test_signature());
    for id in 1..=3 { e.set_signature(UnitId(id), sig).unwrap(); }
    e.run_until(Tick(100 * 20));
    let p = e.picture(0);
    assert!(p.track_of(UnitId(2)).is_some() && p.track_of(UnitId(3)).is_none(), "{p:?}");
}

#[test]
fn hills_and_forests_hide_low_targets() {
    // Synthetic land: a 300 m ridge between latitudes 55.1° and 55.15°.
    struct Ridge;
    impl crate::ground::Land for Ridge {
        fn elevation(&self, lat: f64, _lon: f64) -> f64 { if lat > 55.1 * DEG && lat < 55.15 * DEG { 300.0 } else { 0.0 } }
        fn cover(&self, _lat: f64, _lon: f64) -> crate::ground::Cover { crate::ground::Cover::Grass }
    }
    let mut e = Engine::new(4);
    e.set_land(std::sync::Arc::new(Ridge));
    let eye = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR, 100_000.0, 1.0));
    let k = |id: u32, side: u8, lat: f64, alt: f64| UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: 20.0 * DEG, alt, hdg: 0.0,
        max_speed: 0.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None };
    e.spawn(k(1, 0, 55.0, 60.0)).unwrap();   // coastal site, antenna at 60 m
    e.spawn(k(2, 1, 55.3, 100.0)).unwrap();  // behind the ridge, low
    e.spawn(k(3, 1, 55.3, 4000.0)).unwrap(); // behind the ridge, high
    e.fit_sensors(UnitId(1), vec![Fit { model: eye, on: true }]).unwrap();
    e.run_until(Tick(100 * 20));
    let p = e.picture(0);
    assert!(p.track_of(UnitId(2)).is_none() && p.track_of(UnitId(3)).is_some(), "{p:?}");
}

#[test]
fn an_aircraft_keeps_its_minimum_safe_height_over_the_relief() {
    // Registry 27.6: a 400 m plateau north of 55.05° N, sea elsewhere (west of 19.5° E too).
    struct Plateau;
    impl crate::ground::Land for Plateau {
        fn elevation(&self, lat: f64, lon: f64) -> f64 { if lat > 55.05 * DEG && lon > 19.5 * DEG { 400.0 } else { 0.0 } }
        fn cover(&self, _lat: f64, _lon: f64) -> crate::ground::Cover { crate::ground::Cover::Grass }
    }
    let mut e = Engine::new(4);
    e.set_land(std::sync::Arc::new(Plateau));
    let f = e.add_air_model(crate::flight::test_fighter());
    let a = |id: u32, lon: f64| UnitSpec { id: UnitId(id), side: 0, platform: 0, lat: 55.0 * DEG, lon: lon * DEG, alt: 200.0, hdg: 0.0,
        max_speed: 340.0, motion: Motion::Air(f), spd: 200.0, fuel: 3000.0, home: None };
    e.spawn(a(1, 20.0)).unwrap(); // over the plateau after 5.5 km
    e.spawn(a(2, 19.0)).unwrap(); // over the sea all the way
    for (id, lon) in [(1, 20.0), (2, 19.0)] { e.schedule(Tick(0), Command::Goto { unit: UnitId(id), lat: 55.5 * DEG, lon: lon * DEG, speed: 200.0 }); }
    let mut lowest = f64::INFINITY;
    for s in 1..=180 {
        e.run_until(Tick(100 * s));
        let u = e.unit(UnitId(1)).unwrap();
        if u.lat > 55.1 * DEG { lowest = lowest.min(u.alt - 400.0); }
    }
    assert!(lowest > 0.0, "never below the plateau: {lowest}");
    let u = e.unit(UnitId(1)).unwrap();
    assert!((u.alt - 550.0).abs() < 20.0, "150 m over the plateau: {}", u.alt);
    let w = e.unit(UnitId(2)).unwrap();
    assert!((w.alt - 200.0).abs() < 5.0, "no floor over the sea: {}", w.alt);
}

struct Profile(Vec<(f64, f64)>);
impl crate::acoustic::OceanEnv for Profile {
    fn profile(&self, _lat: f64, _lon: f64, _m: u32) -> Vec<(f64, f64)> { self.0.clone() }
}

fn sonar_world(profile: Vec<(f64, f64)>, sub_depth: f64, km: f64, array_depth: f64, sub_noise: [f64; 4]) -> Option<Track> {
    let mut e = Engine::new(8);
    e.set_ocean(std::sync::Arc::new(Profile(profile)));
    let mut m = test_sensor(SensorKind::SonarPassive, SURFACE | SUBSURFACE, 40_000.0, 1.0);
    // Hull sonar, or a towed array at `array_depth` (VLF and LF).
    m.sonar = Some(if array_depth > 0.0 {
        SonarPhys { di: 20.0, rd_passive: 0.0, rd_active: 10.0, sl_active: 0.0, bands: 0b0011, active_band: 1, depth: array_depth, self_noise: 45.0, hull: false }
    } else {
        SonarPhys { di: 18.0, rd_passive: 6.0, rd_active: 12.0, sl_active: 0.0, bands: 0b0110, active_band: 2, depth: 0.0, self_noise: 55.0, hull: true }
    });
    let sonar = e.add_sensor_model(m);
    let kilo = crate::naval::test_kilo();
    let km_ = e.add_sea_model(kilo);
    let k = |id: u32, side: u8, lat: f64, alt: f64, motion| UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: 20.0 * DEG, alt, hdg: 0.0,
        max_speed: 10.0, motion, spd: 0.0, fuel: 100_000.0, home: None };
    e.spawn(k(1, 0, 55.0, 0.0, Motion::Kinematic)).unwrap();
    e.spawn(k(2, 1, 55.0 + km / 111.2, -sub_depth, Motion::Sea(km_))).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: sonar, on: true }]).unwrap();
    let a = |x: f64| [x, x + 1.0, x + 2.0, x + 1.0];
    let ship = e.add_signature(Signature { noise: [a(135.0), a(106.0), a(98.0), a(89.0)], ..Default::default() });
    let sub = e.add_signature(Signature { noise: sub_noise.map(a), ..Default::default() });
    e.set_signature(UnitId(1), ship).unwrap();
    e.set_signature(UnitId(2), sub).unwrap();
    e.run_until(Tick(100 * 120));
    e.picture(0).track_of(UnitId(2)).cloned()
}

#[test]
fn a_quiet_submarine_hides_below_the_summer_layer() {
    // A corvette at 5 kn, calm sea, two minutes; submarine at 60 m.
    let winter = vec![(0.0, 1430.0), (50.0, 1430.5), (70.0, 1440.0), (100.0, 1448.0), (150.0, 1452.0)];
    let summer = vec![(0.0, 1485.0), (20.0, 1484.0), (40.0, 1440.0), (60.0, 1437.0), (90.0, 1450.0), (150.0, 1455.0)];
    let (kilo, akula) = ([95.0, 66.0, 58.0, 49.0], [115.0, 86.0, 78.0, 69.0]);
    let hits = |p: &Vec<(f64, f64)>, km: f64, array: f64, n: [f64; 4]| sonar_world(p.clone(), 60.0, km, array, n).map(|t| t.hits).unwrap_or(0);
    // Hull sonar: a Kilo on battery is all but silent; a noisier boat is heard, less far below
    // the summer layer.
    assert!(hits(&winter, 2.0, 0.0, kilo) + hits(&summer, 2.0, 0.0, kilo) <= 2);
    assert!(hits(&winter, 1.0, 0.0, akula) > 60 && hits(&summer, 1.0, 0.0, akula) > 20);
    assert!(hits(&winter, 4.0, 0.0, akula) > 20 && hits(&summer, 4.0, 0.0, akula) < 10, "{} {}", hits(&winter, 4.0, 0.0, akula), hits(&summer, 4.0, 0.0, akula));
    assert!(hits(&winter, 30.0, 0.0, akula) + hits(&summer, 30.0, 0.0, akula) < 5);
    // Towed array at 15 m (VLF and LF): the Kilo within a few kilometres, not at 30.
    assert!(hits(&winter, 2.0, 15.0, kilo) > 60 && hits(&summer, 2.0, 15.0, kilo) > 60);
    assert!(hits(&winter, 30.0, 15.0, kilo) + hits(&summer, 30.0, 15.0, kilo) < 8);
}



fn fusion_world(seed: u64) -> (Engine, u32) {
    let mut e = Engine::new(seed);
    let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 150_000.0, 1.0));
    (e, radar)
}

pub(super) fn mover(id: u32, side: u8, lat: f64, lon: f64, alt: f64, hdg_deg: f64, spd: f64) -> UnitSpec {
    UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: lon * DEG, alt, hdg: hdg_deg * DEG,
        max_speed: spd.max(1.0), motion: Motion::Kinematic, spd, fuel: 0.0, home: None }
}

#[test]
fn a_tight_formation_is_one_contact_until_it_splits() {
    let (mut e, radar) = fusion_world(31);
    e.spawn(mover(1, 0, 55.0, 20.0, 10_000.0, 0.0, 0.0)).unwrap();
    // Two aircraft 60 km north, 250 m apart, flying east together.
    e.spawn(mover(2, 1, 55.54, 20.0, 8_000.0, 90.0, 220.0)).unwrap();
    e.spawn(mover(3, 1, 55.54, 20.004, 8_000.0, 90.0, 220.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    e.run_until(Tick(100 * 40));
    let p = e.picture(0);
    assert_eq!(p.confirmed().count(), 1, "one contact for the pair: {p:?}");
    // The wingman breaks north: two contacts within a minute or two.
    e.submit(Command::SetHeading { unit: UnitId(3), hdg: 0.0 });
    e.run_until(Tick(100 * 160));
    // Contacts held now (lost ones coast and fade until dropped).
    let p = e.picture(0);
    let live: Vec<_> = p.confirmed().filter(|t| t.last.0 + 1000 > e.tick().0).collect();
    assert!(live.len() == 2 && live.iter().any(|t| t.src == UnitId(2)) && live.iter().any(|t| t.src == UnitId(3)), "{p:?}");
}

#[test]
fn a_radar_track_learns_course_and_speed() {
    let (mut e, radar) = fusion_world(32);
    e.spawn(mover(1, 0, 55.0, 20.0, 10_000.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 1, 55.5, 20.0, 8_000.0, 90.0, 250.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    e.run_until(Tick(100 * 90));
    let p = e.picture(0);
    let t = p.track_of(UnitId(2)).unwrap();
    let u = e.unit(UnitId(2)).unwrap();
    assert!((t.spd - 250.0).abs() < 40.0 && crate::math::wrap_pi(t.hdg - u.hdg).abs() < 10.0 * DEG, "{t:?}");
    let miss = crate::engine::motion::distance(t.lat, t.lon, u.lat, u.lon);
    assert!(miss < 1.5 * t.error.max(500.0), "{miss} m off, error {}", t.error);
}

#[test]
fn bearings_alone_fix_a_ship_only_after_a_manoeuvre() {
    let mut e = Engine::new(33);
    let mut m = test_sensor(SensorKind::SonarPassive, SURFACE, 40_000.0, 1.0);
    m.accuracy_angle = 0.5 * DEG;
    let sonar = e.add_sensor_model(m);
    // Our ship heads north at 8 m/s; the other one is 15 km east, heading north at 5 m/s.
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 8.0)).unwrap();
    e.spawn(mover(2, 1, 55.0, 20.0 + 15.0 / (111.2 * 0.5736), 0.0, 0.0, 5.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: sonar, on: true }]).unwrap();
    let check = |e: &Engine| {
        let p = e.picture(0);
        let t = p.track_of(UnitId(2)).cloned().unwrap();
        let u = e.unit(UnitId(2)).unwrap();
        (t.solved, t.error, crate::engine::motion::distance(t.lat, t.lon, u.lat, u.lon))
    };
    e.run_until(Tick(100 * 600));
    let (solved, err, _) = check(&e);
    assert!(!solved || err > 4_000.0, "a straight leg leaves the range open: {solved} {err}");
    // Turn away to the north-west, ten minutes on the new leg.
    e.submit(Command::SetHeading { unit: UnitId(1), hdg: 300.0 * DEG });
    e.run_until(Tick(100 * 1200));
    let (solved, err, miss) = check(&e);
    assert!(solved && err < 3_000.0 && miss < 1.5 * err.max(500.0), "after the turn: {solved} {err} m, {miss} m off");
}

#[test]
fn emcon_levels_switch_the_right_emitters() {
    use crate::engine::sense::Emcon;
    let mut e = Engine::new(41);
    let nav = e.add_sensor_model(test_sensor(SensorKind::Radar, SURFACE, 40_000.0, 3.0));
    let air = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 150_000.0, 3.0));
    let ping = e.add_sensor_model(test_sensor(SensorKind::SonarActive, SUBSURFACE, 20_000.0, 10.0));
    let ears = e.add_sensor_model(test_sensor(SensorKind::SonarPassive, SUBSURFACE, 20_000.0, 10.0));
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 5.0)).unwrap();
    e.fit_sensors(UnitId(1), [nav, air, ping, ears].map(|model| Fit { model, on: true }).to_vec()).unwrap();
    assert_eq!(e.emcon(UnitId(1)), Emcon::Active);
    let on = |e: &Engine| e.fits(UnitId(1)).iter().map(|f| f.on).collect::<Vec<_>>();
    for (level, want) in [(Emcon::Silent, [false, false, false, true]), (Emcon::Navigation, [true, false, false, true]),
                          (Emcon::Radars, [true, true, false, true]), (Emcon::Active, [true, true, true, true])] {
        e.submit(Command::SetEmcon { unit: UnitId(1), level });
        e.run_until(Tick(e.tick().0 + 10));
        assert_eq!(on(&e), want.to_vec(), "{level:?}");
        assert_eq!(e.emcon(UnitId(1)), level);
    }
}

#[test]
fn a_side_picture_depends_only_on_what_it_detects() {
    // Two worlds that differ only by red units blue cannot detect (far beyond every sensor):
    // blue's picture must be the same, contact for contact, bit for bit.
    let build = |extra: bool| {
        let (mut e, radar) = fusion_world(51);
        e.spawn(mover(1, 0, 55.0, 20.0, 10_000.0, 0.0, 0.0)).unwrap();
        e.spawn(mover(2, 1, 55.6, 20.0, 8_000.0, 90.0, 220.0)).unwrap();
        e.spawn(mover(3, 1, 55.4, 20.5, 6_000.0, 200.0, 200.0)).unwrap();
        if extra {
            for k in 0..5 { e.spawn(mover(10 + k, 1, 62.0, 28.0 + k as f64 * 0.1, 9_000.0, 45.0, 250.0)).unwrap(); }
        }
        e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
        e.run_until(Tick(100 * 300));
        e.picture(0)
    };
    let (a, b) = (build(false), build(true));
    assert!(!a.tracks.is_empty());
    assert_eq!(a, b, "blue's picture changed with red units it cannot see");
}

// --- Engagements (lot P5.2) ---------------------------------------------------------------------

use super::weapons::{Aim, Arsenal, Event, Launcher, Loss, Store, WeaponKind, WeaponModel};

fn sam(range: f64, needs_channel: bool) -> WeaponModel {
    WeaponModel { name: "test SAM".into(), kind: WeaponKind::Missile, range_min: [1000.0, 1000.0, 0.0, 0.0],
        range_max: [range, range, 0.0, 0.0], speed: 600.0, explosive: 20.0, pok: [0.8, 0.8, 0.0, 0.0], needs_channel,
        kin: None, profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None, lethal_radius: 10.0, decoy: None, cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 }
}

pub(super) fn launcher(weapon: u32, ready: u32, reserve: u32, cycle_s: u64, reload_s: u64) -> Launcher {
    Launcher { weapon, ready, capacity: ready, reserve, cycle: cycle_s * 100, reload: reload_s * 100, arcs: u16::MAX,
        next: Tick(0), loading: None, salvo: None }
}

fn launches(e: &Engine) -> Vec<(u64, u32)> {
    e.engagements().iter().filter_map(|ev| match ev { Event::Launch { t, munition, .. } => Some((t.0, *munition)), _ => None }).collect()
}

#[test]
fn a_salvo_leaves_at_the_launcher_cycle_and_reloads_from_the_reserve() {
    let mut e = Engine::new(5);
    // No kill probability: every round reaches the aircraft (the effect is tested in P5.5).
    let w = e.add_weapon_model(WeaponModel { pok: [0.0; 4], ..sam(40_000.0, false) });
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 1, 55.2, 20.0, 5_000.0, 0.0, 0.0)).unwrap();
    // Two rounds ready, two in the reserve; 2 s between rounds, 5 s to reload one round.
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 2, 2, 2, 5)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 4 });
    e.run_until(Tick(100 * 30));
    let l = launches(&e);
    assert_eq!(l.len(), 4, "{l:?}");
    // First two at the cycle (2 s apart); the reloads come at the reload interval.
    assert_eq!(l[1].0 - l[0].0, 200, "{l:?}");
    assert!(l[2].0 - l[1].0 >= 200 && l[3].0 - l[2].0 >= 200, "{l:?}");
    let a = e.arsenal(UnitId(1)).unwrap();
    assert_eq!(a.rounds(w), 0);
    // Every round reached the aircraft 22 km away at 600 m/s in about 37 s; ids allocated in order.
    e.run_until(Tick(100 * 90));
    let arrivals: Vec<(u32, UnitId)> = e.engagements().iter().filter_map(|ev| match ev { Event::Arrival { munition, target, .. } => Some((*munition, *target)), _ => None }).collect();
    assert_eq!(arrivals, vec![(0, UnitId(2)), (1, UnitId(2)), (2, UnitId(2)), (3, UnitId(2))]);
    assert!(e.munitions().is_empty());
}

#[test]
fn fire_orders_outside_the_envelope_are_rejected() {
    let mut e = Engine::new(6);
    let w = e.add_weapon_model(sam(40_000.0, false));
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 1, 55.5, 20.0, 5_000.0, 0.0, 0.0)).unwrap(); // 56 km: out of range
    e.spawn(mover(3, 1, 55.003, 20.0, 5_000.0, 0.0, 0.0)).unwrap(); // 330 m: inside the minimum range
    e.spawn(mover(4, 1, 54.9, 20.0, 5_000.0, 0.0, 0.0)).unwrap(); // astern, outside a forward arc
    let mut fwd = launcher(w, 2, 0, 2, 5);
    fwd.arcs = 0b1000_0000_0000_0001; // 337.5° to 22.5°
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 2, 0, 2, 5), fwd], stores: vec![], channels: 0 }).unwrap();
    for (l, t) in [(0, 2), (0, 3), (1, 4), (5, 4)] {
        e.submit(Command::Fire { unit: UnitId(1), launcher: l, aim: Aim::Unit(UnitId(t)), salvo: 1 });
    }
    // Firing at a point under the sea: no subsurface range.
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Point { lat: 55.1 * DEG, lon: 20.0 * DEG, alt: -50.0 }, salvo: 1 });
    e.run_until(Tick(100 * 5));
    assert_eq!(e.stats().orders_rejected, 5);
    assert!(launches(&e).is_empty());
    assert_eq!(e.journal().len(), 5, "rejected orders are journaled too");
}

#[test]
fn guided_rounds_wait_for_a_free_fire_control_channel() {
    let mut e = Engine::new(7);
    let w = e.add_weapon_model(sam(40_000.0, true));
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 1, 55.15, 20.0, 5_000.0, 0.0, 0.0)).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 4, 0, 1, 5)], stores: vec![], channels: 1 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 2 });
    e.run_until(Tick(100 * 60));
    let l = launches(&e);
    assert_eq!(l.len(), 2);
    // The second round leaves only when the first has ended (about 28 s of flight), not after the 1 s cycle.
    let first_end = e.engagements().iter().find_map(|ev| match ev { Event::Arrival { t, munition: 0, .. } => Some(t.0), _ => None }).unwrap();
    assert!(l[1].0 > first_end && l[1].0 <= first_end + 10, "{l:?}, first ended at {first_end}");
}

#[test]
fn a_magazine_refills_an_empty_launcher_and_a_fleeing_target_outruns_the_range_budget() {
    let mut e = Engine::new(8);
    let mut slow = sam(20_000.0, false);
    slow.speed = 300.0;
    let w = e.add_weapon_model(slow);
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    // Target 15 km north flying away at 250 m/s: a 300 m/s round with a 20 km budget never catches it.
    // Still within reach (17.5 km) when the round comes up after 10 s: since commit c6323e7
    // (P, 20/12/2026, before v0.0.193) a round without a flight model is not fired at an aim
    // already beyond its range (the target was 18 km out, 20.5 km at the launch).
    e.spawn(mover(2, 1, 55.135, 20.0, 5_000.0, 0.0, 250.0)).unwrap();
    let mut empty = launcher(w, 0, 0, 1, 5);
    empty.capacity = 1;
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![empty], stores: vec![Store { weapon: w, count: 1, cycle: 1000 }], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
    e.run_until(Tick(100 * 100));
    let l = launches(&e);
    assert_eq!(l.len(), 1);
    assert!(l[0].0 >= 1000, "the round came up from the magazine after 10 s: {l:?}");
    assert!(e.engagements().iter().any(|ev| matches!(ev, Event::Lost { why: Loss::OutOfRange, .. })), "{:?}", e.engagements());
}

#[test]
fn a_round_fired_at_a_contact_flies_to_where_the_side_believes_the_target_is() {
    let (mut e, radar) = fusion_world(9);
    let w = e.add_weapon_model(sam(60_000.0, false));
    e.spawn(mover(1, 0, 55.0, 20.0, 20.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 1, 55.3, 20.0, 6_000.0, 270.0, 200.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 2, 0, 2, 5)], stores: vec![], channels: 0 }).unwrap();
    // Point 27.19: held at first (tight would engage the contact once identified by this radar).
    e.submit(Command::SetRoe { unit: UnitId(1), level: super::weapons::RoeLevel::Hold });
    e.run_until(Tick(100 * 20));
    let c = e.picture(0).confirmed().find(|t| t.src == UnitId(2)).expect("target tracked").contact;
    // A radar contact is not identified: firing on it needs weapons free (lot P5.9).
    e.submit(Command::SetRoe { unit: UnitId(1), level: super::weapons::RoeLevel::Free });
    // A contact number the side does not hold is refused.
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Contact(c + 50), salvo: 1 });
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Contact(c), salvo: 1 });
    e.run_until(Tick(100 * 120));
    assert_eq!(e.stats().orders_rejected, 1);
    // The track is good (radar, a few hundred metres): the round arrives near the aircraft, with
    // the miss distance of a round flown on the track alone (no seeker before P5.4).
    let hit = e.engagements().iter().find_map(|ev| match ev { Event::Arrival { target, miss, .. } => Some((*target, *miss)), _ => None });
    assert!(matches!(hit, Some((UnitId(2), m)) if m > 0.0 && m < 500.0), "{:?}", e.engagements());
}

#[test]
fn save_resume_and_replay_with_munitions_in_flight_are_bit_identical() {
    let build = || {
        let mut e = Engine::new(10);
        let w = e.add_weapon_model(sam(40_000.0, true));
        e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
        e.spawn(mover(2, 1, 55.25, 20.1, 5_000.0, 200.0, 220.0)).unwrap();
        e.spawn(mover(3, 1, 55.2, 19.8, 3_000.0, 120.0, 180.0)).unwrap();
        e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 3, 3, 2, 4)], stores: vec![], channels: 3 }).unwrap();
        e
    };
    let mut a = build();
    let initial = a.snapshot();
    a.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 3 });
    a.run_until(Tick(100 * 5));
    a.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(3)), salvo: 2 });
    a.run_until(Tick(100 * 12));
    assert!(!a.munitions().is_empty(), "rounds in flight at the save");
    let bytes = a.snapshot().to_bytes();
    let mut b = Engine::from_snapshot(&Snapshot::from_bytes(&bytes).unwrap()).unwrap();
    a.run_until(Tick(100 * 90));
    b.run_until(Tick(100 * 90));
    assert_eq!(a.fingerprint(), b.fingerprint());
    assert_eq!(a.engagements(), b.engagements());
    let c = Engine::replay(&initial, a.journal(), Tick(100 * 90), &a.land(), None).unwrap();
    assert_eq!(a.fingerprint(), c.fingerprint());
    assert_eq!(a.engagements(), c.engagements());
    assert_eq!(launches(&a).len(), 5);
    let _ = build();
}

// --- Missile kinematics in the engine (lot P5.3) -------------------------------------------------

use crate::missile::{self as msl, Band, Motor, Reference, Spec};

const KT: f64 = 1852.0 / 3600.0;

fn bands(v: [f64; 4]) -> Vec<Band> {
    vec![Band { alt_min: 0.0, alt_max: 3657.6, speed: v[0] * KT }, Band { alt_min: 3657.6, alt_max: 7315.2, speed: v[1] * KT },
         Band { alt_min: 7315.2, alt_max: 10972.8, speed: v[2] * KT }, Band { alt_min: 10972.8, alt_max: 30000.0, speed: v[3] * KT }]
}

/// A weapon model with calibrated kinematics.
fn calibrated(name: &str, spec: &Spec, domain: usize, profile: msl::Profile) -> (WeaponModel, f64) {
    let mut spec = spec.clone();
    spec.profile = profile;
    let c = msl::calibrate(&spec);
    let mut range_max = [0.0; 4];
    range_max[domain] = spec.target_range * 1.5;
    (WeaponModel { name: name.into(), kind: WeaponKind::Missile, range_min: [0.0; 4], range_max, speed: 0.0, explosive: 20.0,
        pok: [0.9; 4], needs_channel: false, kin: Some(c.params), profile, stage: None, seeker: None, lethal_radius: 10.0, decoy: None, cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 }, c.achieved)
}

/// Kinematics of a subsonic sea-skimming anti-ship missile (Harpoon class: 690 kg, 0.343 m,
/// 124 km), for the tests that need a missile hitting a ship by the physical endgame.
fn ssm_kin() -> msl::Params {
    let spec = Spec { mass0: 690.0, diameter: 0.343, motor: Motor::AirBreathing, burn: None, table: bands([460.0, 460.0, 460.0, 460.0]),
        target_range: 124_000.0, reference: Reference { h_launch: 10.0, v_launch: 0.0, gamma0: 0.0, h_target: 0.0, v_target: 0.0 }, profile: SKIM };
    msl::calibrate(&spec).params
}

/// Kinematics of a ship's surface-to-air missile (ESSM class, 50 km).
fn sam_kin() -> msl::Params {
    let spec = Spec { mass0: 280.0, diameter: 0.254, motor: Motor::Rocket, burn: None, table: bands([1460.0, 1590.0, 1960.0, 2250.0]),
        target_range: 50_000.0, reference: Reference { h_launch: 10.0, v_launch: 0.0, gamma0: 0.6, h_target: 8_000.0, v_target: 250.0 }, profile: NONE };
    msl::calibrate(&spec).params
}

const SKIM: msl::Profile = msl::Profile { cruise_alt: 15.0, terminal_alt: 5.0, terminal_range: 10_000.0 };

/// Fire one round at a unit placed `range` m north and say whether it arrives.
fn shot(w: &WeaponModel, shooter: UnitSpec, mut target: UnitSpec, range: f64) -> (bool, Vec<Event>) {
    let mut e = Engine::new(21);
    let wi = e.add_weapon_model(w.clone());
    let (la, _) = motion::destination(shooter.lat, shooter.lon, 0.0, range);
    target.lat = la;
    e.spawn(shooter).unwrap();
    e.spawn(target).unwrap();
    e.fit_weapons(shooter.id, Arsenal { launchers: vec![launcher(wi, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: shooter.id, launcher: 0, aim: Aim::Unit(target.id), salvo: 1 });
    e.run_until(Tick(100 * 1200));
    let arrived = e.engagements().iter().any(|ev| matches!(ev, Event::Arrival { .. }));
    (arrived, e.engagements().to_vec())
}

const NONE: msl::Profile = msl::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 };

#[test]
fn an_amraam_class_missile_reaches_a_head_on_target_within_15_percent_of_its_range() {
    let spec = Spec { mass0: 161.5, diameter: 0.178, motor: Motor::Rocket, burn: Some(7.75), table: bands([1620.0, 1770.0, 2180.0, 2500.0]),
        target_range: 120_000.0, reference: Reference { h_launch: 10_000.0, v_launch: 250.0, gamma0: 0.0, h_target: 10_000.0, v_target: 250.0 }, profile: NONE };
    let (w, _) = calibrated("AMRAAM", &spec, 0, NONE);
    let fighter = |id, side, hdg| mover(id, side, 55.0, 18.0, 10_000.0, hdg, 250.0);
    let (near, ev) = shot(&w, fighter(1, 0, 0.0), fighter(2, 1, 180.0), 0.85 * 120_000.0);
    assert!(near, "{ev:?}");
    let (far, ev) = shot(&w, fighter(1, 0, 0.0), fighter(2, 1, 180.0), 1.15 * 120_000.0);
    assert!(!far && ev.iter().any(|e| matches!(e, Event::Lost { why: Loss::Spent, .. })), "{ev:?}");
    // The same shot at a target running away falls short well inside the head-on range.
    let (tail, _) = shot(&w, fighter(1, 0, 0.0), fighter(2, 1, 0.0), 0.6 * 120_000.0);
    assert!(!tail);
}

#[test]
fn a_surface_to_air_missile_climbs_to_its_target_within_15_percent_of_its_range() {
    let spec = Spec { mass0: 280.0, diameter: 0.254, motor: Motor::Rocket, burn: None, table: bands([1460.0, 1590.0, 1960.0, 2250.0]),
        target_range: 50_000.0, reference: Reference { h_launch: 10.0, v_launch: 0.0, gamma0: 0.6, h_target: 8_000.0, v_target: 250.0 }, profile: NONE };
    let (w, _) = calibrated("ESSM", &spec, 0, NONE);
    let ship = mover(1, 0, 55.0, 18.0, 0.0, 0.0, 0.0);
    let jet = mover(2, 1, 55.0, 18.0, 8_000.0, 180.0, 250.0);
    assert!(shot(&w, ship, jet, 0.85 * 50_000.0).0);
    assert!(!shot(&w, ship, jet, 1.15 * 50_000.0).0);
}

#[test]
fn a_ramjet_anti_ship_missile_keeps_its_range_high_and_loses_it_low() {
    let spec = Spec { mass0: 610.0, diameter: 0.36, motor: Motor::AirBreathing, burn: None, table: bands([1610.0, 1680.0, 1870.0, 2000.0]),
        target_range: 70_000.0, reference: Reference { h_launch: 15_000.0, v_launch: 250.0, gamma0: 0.0, h_target: 15_000.0, v_target: 0.0 }, profile: NONE };
    let prof = msl::Profile { cruise_alt: 15_000.0, terminal_alt: 10.0, terminal_range: 20_000.0 };
    let (w, _) = calibrated("Kh-31A", &spec, 1, prof);
    let ship = mover(2, 1, 55.0, 18.0, 0.0, 0.0, 0.0);
    let jet = |alt| mover(1, 0, 55.0, 18.0, alt, 0.0, 250.0);
    assert!(shot(&w, jet(15_000.0), ship, 0.85 * 70_000.0).0);
    assert!(!shot(&w, jet(15_000.0), ship, 1.15 * 70_000.0).0);
    // The same missile flying its whole course low (a sea-skimming profile from 5 km) goes far shorter.
    let mut low = w.clone();
    low.profile = msl::Profile { cruise_alt: 5_000.0, terminal_alt: 10.0, terminal_range: 20_000.0 };
    assert!(!shot(&low, jet(5_000.0), ship, 0.85 * 70_000.0).0, "far shorter in thick air");
}

#[test]
fn a_glide_bomb_reaches_its_range_from_high_and_falls_short_from_low() {
    // GBU-39 class (lot P10.87): 129 kg, 111 km from 10 000 m at 250 m/s, no motor.
    let spec = Spec { mass0: 129.0, diameter: 0.19, motor: Motor::Glide, burn: None, table: vec![Band { alt_min: -100.0, alt_max: 30_000.0, speed: 250.0 }],
        target_range: 111_000.0, reference: Reference { h_launch: 10_000.0, v_launch: 250.0, gamma0: 0.0, h_target: 0.0, v_target: 0.0 }, profile: NONE };
    let (w, achieved) = calibrated("SDB", &spec, 1, NONE);
    assert!((achieved - 111_000.0).abs() < 3_000.0, "{achieved}");
    let ship = mover(2, 1, 55.0, 18.0, 0.0, 0.0, 0.0);
    let jet = |alt| mover(1, 0, 55.0, 18.0, alt, 0.0, 250.0);
    assert!(shot(&w, jet(10_000.0), ship, 0.85 * 111_000.0).0);
    assert!(!shot(&w, jet(10_000.0), ship, 1.15 * 111_000.0).0);
    assert!(!shot(&w, jet(3_000.0), ship, 0.5 * 111_000.0).0, "released low, it glides far shorter");
}

#[test]
fn a_free_fall_bomb_hits_within_its_arc_and_waits_for_it_beyond() {
    // KAB-500 class (lot P10.87 bis): 525 kg, released at 5 000 m and 319 m/s, no wings.
    let spec = Spec { mass0: 525.0, diameter: 0.4, motor: Motor::Fall, burn: None, table: vec![Band { alt_min: -100.0, alt_max: 30_000.0, speed: 319.4 }],
        target_range: 0.0, reference: Reference { h_launch: 5_000.0, v_launch: 319.4, gamma0: 0.0, h_target: 0.0, v_target: 0.0 }, profile: NONE };
    let c = msl::calibrate(&spec);
    let (w, _) = calibrated("KAB", &Spec { target_range: c.achieved, ..spec }, 1, NONE);
    let ship = mover(2, 1, 55.0, 18.0, 0.0, 0.0, 0.0);
    let jet = mover(1, 0, 55.0, 18.0, 5_000.0, 0.0, 319.4);
    let (ok, ev) = shot(&w, jet, ship, 0.9 * c.achieved);
    assert!(ok, "near the end of its arc {} {ev:?}", c.achieved);
    assert!(shot(&w, jet, ship, 0.4 * c.achieved).0, "well inside: it steers down onto the aim");
    // Beyond its arc (lot P10.93): the bomb is not dropped to fall short; the jet, flying on
    // towards the aim, releases it once the arc reaches, and it hits.
    let (hit, ev) = shot(&w, jet, ship, 1.15 * c.achieved);
    let launched = ev.iter().find_map(|x| if let Event::Launch { t, .. } = x { Some(*t) } else { None }).expect("released at last");
    assert!(launched.0 >= 100 && hit, "held then released in reach: {ev:?}");
}

// --- Seekers (lot P5.4) -----------------------------------------------------------------------------

use super::weapons::{Seeker, SeekerKind};

pub(super) fn amraam_with(seeker: Option<Seeker>) -> WeaponModel {
    let spec = Spec { mass0: 161.5, diameter: 0.178, motor: Motor::Rocket, burn: Some(7.75), table: bands([1620.0, 1770.0, 2180.0, 2500.0]),
        target_range: 120_000.0, reference: Reference { h_launch: 10_000.0, v_launch: 250.0, gamma0: 0.0, h_target: 10_000.0, v_target: 250.0 }, profile: NONE };
    let (mut w, _) = calibrated("AMRAAM", &spec, 0, NONE);
    w.seeker = seeker;
    w
}

const ACTIVE: Seeker = Seeker { kind: SeekerKind::ActiveRadar, range: 18_000.0, half_fov: 45.0 * DEG };

/// Fire at a point `offset` m east of an aircraft flying 40 km north, as a bad track would.
fn fire_at_offset(w: WeaponModel, offset: f64, wingman: bool) -> Engine {
    let mut e = Engine::new(31);
    let wi = e.add_weapon_model(w);
    e.spawn(mover(1, 0, 55.0, 18.0, 10_000.0, 0.0, 250.0)).unwrap();
    e.spawn(mover(2, 1, 55.36, 18.0, 10_000.0, 180.0, 220.0)).unwrap();
    if wingman { e.spawn(mover(3, 1, 55.36, 18.0048, 10_000.0, 180.0, 220.0)).unwrap(); }
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(wi, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    let (la, lo) = motion::destination(55.36 * DEG, 18.0 * DEG, 0.5 * crate::math::PI, offset);
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Point { lat: la, lon: lo, alt: 10_000.0 }, salvo: 1 });
    e.run_until(Tick(100 * 200));
    e
}

#[test]
fn an_active_seeker_finds_the_aircraft_a_bad_track_misses() {
    // Aimed 2 km beside the aircraft (a point that does not move): without a seeker the round
    // flies to the empty point; with one it locks on the aircraft and arrives on it.
    let blind = fire_at_offset(amraam_with(None), 2_000.0, false);
    assert!(blind.engagements().iter().any(|e| matches!(e, Event::Lost { why: Loss::Missed, .. })), "{:?}", blind.engagements());
    let e = fire_at_offset(amraam_with(Some(ACTIVE)), 2_000.0, false);
    let ev = e.engagements();
    assert!(ev.iter().any(|x| matches!(x, Event::Lock { target: UnitId(2), .. })), "{ev:?}");
    assert!(ev.iter().any(|x| matches!(x, Event::Arrival { target: UnitId(2), miss, .. } if *miss < 50.0)), "{ev:?}");
}

#[test]
fn every_round_of_a_volley_searches_whatever_its_number() {
    // Ten shooters side by side, one round each: munitions 0 to 9 cover every phase of the
    // seeker schedule. Each is aimed 2 km beside the aircraft and must lock it on its own.
    let mut e = Engine::new(31);
    let wi = e.add_weapon_model(amraam_with(Some(ACTIVE)));
    e.spawn(mover(2, 1, 55.36, 18.0, 10_000.0, 180.0, 220.0)).unwrap();
    let (la, lo) = motion::destination(55.36 * DEG, 18.0 * DEG, 0.5 * crate::math::PI, 2_000.0);
    for k in 0..10u32 {
        let id = UnitId(10 + k);
        e.spawn(mover(10 + k, 0, 55.0, 18.0 + 0.002 * f64::from(k), 10_000.0, 0.0, 250.0)).unwrap();
        e.fit_weapons(id, Arsenal { launchers: vec![launcher(wi, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
        e.submit(Command::Fire { unit: id, launcher: 0, aim: Aim::Point { lat: la, lon: lo, alt: 10_000.0 }, salvo: 1 });
    }
    e.run_until(Tick(100 * 200));
    let ev = e.engagements();
    let launched: Vec<u32> = ev.iter().filter_map(|x| match x { Event::Launch { munition, .. } => Some(*munition), _ => None }).collect();
    assert_eq!(launched.len(), 10, "{ev:?}");
    for m in launched {
        assert!(ev.iter().any(|x| matches!(x, Event::Lock { munition, target: UnitId(2), .. } if *munition == m)), "round {m} never locked: {ev:?}");
    }
}

#[test]
fn a_seeker_locks_one_aircraft_of_a_tight_pair() {
    let e = fire_at_offset(amraam_with(Some(ACTIVE)), 150.0, true);
    let locks: Vec<UnitId> = e.engagements().iter().filter_map(|x| match x { Event::Lock { target, .. } => Some(*target), _ => None }).collect();
    assert!(!locks.is_empty() && locks.iter().all(|t| *t == UnitId(2) || *t == UnitId(3)), "{:?}", e.engagements());
    assert!(e.engagements().iter().any(|x| matches!(x, Event::Arrival { .. })));
}

#[test]
fn an_anti_radiation_seeker_loses_its_lock_when_the_radar_goes_silent() {
    let mut e = Engine::new(32);
    let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 150_000.0, 1.0));
    let mut w = amraam_with(Some(Seeker { kind: SeekerKind::AntiRadiation, range: 60_000.0, half_fov: 45.0 * DEG }));
    w.range_max = [0.0, 150_000.0, 0.0, 0.0];
    w.profile = msl::Profile { cruise_alt: 0.0, terminal_alt: 10.0, terminal_range: 15_000.0 };
    let wi = e.add_weapon_model(w);
    e.spawn(mover(1, 0, 55.0, 18.0, 10_000.0, 0.0, 250.0)).unwrap();
    e.spawn(mover(2, 1, 55.5, 18.0, 0.0, 90.0, 8.0)).unwrap();
    e.fit_sensors(UnitId(2), vec![Fit { model: radar, on: true }]).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(wi, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
    e.run_until(Tick(100 * 20));
    assert!(e.engagements().iter().any(|x| matches!(x, Event::Lock { target: UnitId(2), .. })), "{:?}", e.engagements());
    e.submit(Command::SetEmission { unit: UnitId(2), on: false });
    e.run_until(Tick(100 * 22));
    assert!(e.engagements().iter().any(|x| matches!(x, Event::LockLost { .. })), "{:?}", e.engagements());
}

/// Registry 48.16: an anti-radiation missile at a radar, with the warhead of a HARM (lethal radius
/// about 12 m); the radar switched off `silence` seconds after launch, if given.
fn arm_at_radar(seed: u64, silence: Option<u64>) -> Engine {
    let mut e = Engine::new(seed);
    let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 150_000.0, 1.0));
    let mut w = amraam_with(Some(Seeker { kind: SeekerKind::AntiRadiation, range: 60_000.0, half_fov: 45.0 * DEG }));
    w.range_max = [0.0, 150_000.0, 0.0, 0.0];
    w.profile = msl::Profile { cruise_alt: 0.0, terminal_alt: 10.0, terminal_range: 15_000.0 };
    w.lethal_radius = lethal_radius(30.0);
    let wi = e.add_weapon_model(w);
    e.spawn(mover(1, 0, 55.0, 18.0, 10_000.0, 0.0, 250.0)).unwrap();
    e.spawn(mover(2, 1, 55.3, 18.0, 0.0, 90.0, 0.0)).unwrap();
    e.fit_sensors(UnitId(2), vec![Fit { model: radar, on: true }]).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(wi, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
    match silence {
        Some(s) => {
            e.run_until(Tick(100 * s));
            e.submit(Command::SetEmission { unit: UnitId(2), on: false });
            e.run_until(Tick(100 * 200));
        }
        None => e.run_until(Tick(100 * 200)),
    }
    e
}

#[test]
fn an_anti_radiation_missile_near_the_radar_puts_it_out_of_action() {
    use super::weapons::ARM_REACH;
    let reach = ARM_REACH * lethal_radius(30.0);
    let effect = |e: &Engine| e.engagements().iter().find_map(|x| match x {
        Event::Effect { target: UnitId(2), miss, outcome, .. } => Some((*miss, *outcome)),
        _ => None,
    });
    let radar_out = |e: &Engine| e.engagements().iter().any(|x| matches!(x, Event::SystemHit { unit: UnitId(2), destroyed: true, .. }));
    // Emitting radar: every arrival within the reach puts it out, including those beyond the
    // lethal radius of the warhead (19 to 20 m for a HARM, no effect before the rule).
    let mut beyond = 0;
    for seed in 1..=12 {
        let e = arm_at_radar(seed, None);
        let (miss, outcome) = effect(&e).unwrap_or_else(|| panic!("seed {seed}: {:?}", e.engagements()));
        if miss <= reach {
            assert!(outcome != Outcome::Unharmed && radar_out(&e), "seed {seed}: {miss} m, {outcome:?}");
            if miss > lethal_radius(30.0) { beyond += 1; }
        }
    }
    assert!(beyond > 0, "no arrival between the lethal radius and the reach");
}

#[test]
fn an_anti_radiation_missile_remembers_a_radar_switched_off_in_the_last_seconds() {
    use super::weapons::{recent_lock, ARM_REACH};
    // The radar goes silent 4 s before the arrival: within the reach, still put out.
    let e = arm_at_radar(3, None);
    let arrival = e.engagements().iter().find_map(|x| match x { Event::Effect { t, target: UnitId(2), .. } => Some(t.0), _ => None }).expect("arrival");
    let late = arm_at_radar(3, Some(arrival / 100 - 4));
    assert!(late.engagements().iter().any(|x| matches!(x, Event::LockLost { .. })), "{:?}", late.engagements());
    let (miss, outcome) = late.engagements().iter().find_map(|x| match x {
        Event::Effect { target: UnitId(2), miss, outcome, .. } => Some((*miss, *outcome)),
        _ => None,
    }).expect("arrival on the silent radar");
    if miss <= ARM_REACH * lethal_radius(30.0) {
        assert!(outcome != Outcome::Unharmed && late.engagements().iter().any(|x| matches!(x, Event::SystemHit { unit: UnitId(2), destroyed: true, .. })), "{miss} {outcome:?}");
    }
    // The memory: 10 s after the lock is lost, the seeker has forgotten the radar.
    let log = [Event::Lock { t: Tick(0), munition: 7, target: UnitId(2) }, Event::LockLost { t: Tick(1000), munition: 7 }];
    assert!(recent_lock(&log, 7, UnitId(2), Tick(1500)));
    assert!(!recent_lock(&log, 7, UnitId(2), Tick(2100)));
    assert!(!recent_lock(&log, 7, UnitId(3), Tick(1500)));
    assert!(!recent_lock(&log, 8, UnitId(2), Tick(1500)));
    assert!(!recent_lock(&log[..1], 7, UnitId(2), Tick(1500)));
}

// --- Endgame and effect (lot P5.5) -----------------------------------------------------------------

use super::weapons::{endgame, lethal_radius, Outcome};

/// Share of kills over `n` draws of the endgame.
fn kill_rate(cpa: f64, seeker: Option<SeekerKind>, n_t: f64, n_m: f64, lethal: f64) -> f64 {
    let n = 2000;
    let kills = (0..n).filter(|&i| {
        let u = |k| crate::rng::uniform(7, crate::rng::Stream::Kill, i, 0, k);
        endgame(cpa, seeker, 1.0, n_t, n_m, lethal, true, 12.0, u(0), u(1)).1 == Outcome::Killed
    }).count();
    kills as f64 / n as f64
}

#[test]
fn a_hit_to_kill_interceptor_beats_a_large_blast_warhead() {
    // Lot M11: PAC-3 MSE (hit-to-kill) against GEM-T (26 kg of explosive, semi-active).
    use super::weapons::HTK_LETHAL;
    let gem = lethal_radius(26.3);
    let htk_easy = kill_rate(0.0, Some(SeekerKind::HitToKill), 1.0, 40.0, HTK_LETHAL);
    let gem_easy = kill_rate(0.0, Some(SeekerKind::SemiActive), 1.0, 40.0, gem);
    let htk_hard = kill_rate(0.0, Some(SeekerKind::HitToKill), 9.0, 40.0, HTK_LETHAL);
    let gem_hard = kill_rate(0.0, Some(SeekerKind::SemiActive), 9.0, 40.0, gem);
    assert!(htk_easy > 0.75 && htk_easy > gem_easy, "{htk_easy} {gem_easy}");
    assert!(htk_hard > gem_hard && htk_hard < htk_easy - 0.3, "{htk_hard} {gem_hard}");
    // A geometric miss of 10 m is a miss for a body strike.
    assert!(kill_rate(10.0, Some(SeekerKind::HitToKill), 1.0, 40.0, HTK_LETHAL) < 0.01);
}

#[test]
fn active_radar_air_to_air_endgame_meets_the_game_balance_targets() {
    let draws = 50_000;
    for target in [1.0, 5.0, 9.0] {
        // P, 20/12/2026: about nine in ten on a straight-flying aircraft, one in two to three in four on
        // a hard-turning one.
        let expected = if target == 1.0 { 0.85..=0.95 } else { 0.45..=0.8 };
        for missile in [10.0, 20.0, 30.0] {
            let kills = (0..draws).filter(|&i| {
                let u = |k| crate::rng::uniform(7, crate::rng::Stream::Kill, i, 0, k);
                endgame(0.0, Some(SeekerKind::ActiveRadar), 1.0, target, missile, 8.0, true, 0.0, u(0), u(1)).1 == Outcome::Killed
            }).count();
            let rate = kills as f64 / draws as f64;
            assert!(expected.contains(&rate), "target {target} g, missile {missile} g, kill rate {rate}");
        }
    }
}

#[test]
fn the_endgame_kills_a_straight_flying_aircraft_and_struggles_against_a_hard_turning_one() {
    let r = lethal_radius(23.0);
    assert!((r - 11.4).abs() < 0.2, "{r}");
    let easy = kill_rate(0.0, Some(SeekerKind::ActiveRadar), 1.0, 30.0, r);
    let hard = kill_rate(0.0, Some(SeekerKind::ActiveRadar), 9.0, 30.0, r);
    let tired = kill_rate(0.0, Some(SeekerKind::ActiveRadar), 9.0, 8.0, r);
    assert!(easy > 0.7, "{easy}");
    assert!(hard < easy - 0.1 && hard > 0.05, "{hard}");
    // The capped agility penalty still favours the faster missile without halving the kill rate.
    assert!(tired < hard - 0.04 && tired > hard / 2.0, "tired {tired}, fresh {hard}");
    // A small warhead needs a precise guidance; a geometric miss of 40 m is beyond any warhead here.
    assert!(kill_rate(0.0, Some(SeekerKind::Infrared), 1.0, 30.0, lethal_radius(3.0)) > kill_rate(0.0, Some(SeekerKind::SemiActive), 1.0, 30.0, lethal_radius(3.0)));
    assert!(kill_rate(40.0, Some(SeekerKind::ActiveRadar), 1.0, 30.0, r) < 0.01);
    // Ships: a direct hit or nothing.
    let (_, o) = endgame(0.0, Some(SeekerKind::ActiveRadar), 1.0, 0.0, 20.0, r, false, 12.0, 0.5, 0.5);
    assert_eq!(o, Outcome::Impact);
    let (_, o) = endgame(30.0, Some(SeekerKind::ActiveRadar), 1.0, 0.0, 20.0, r, false, 12.0, 0.5, 0.5);
    assert_eq!(o, Outcome::Unharmed);
}

#[test]
fn a_kill_removes_the_aircraft_and_is_logged() {
    let mut w = amraam_with(Some(ACTIVE));
    w.lethal_radius = 500.0;
    let fighter = |id, side, hdg| mover(id, side, 55.0, 18.0, 10_000.0, hdg, 250.0);
    let mut e = Engine::new(41);
    let wi = e.add_weapon_model(w);
    let (la, _) = motion::destination(55.0 * DEG, 18.0 * DEG, 0.0, 40_000.0);
    let mut target = fighter(2, 1, 180.0);
    target.lat = la;
    e.spawn(fighter(1, 0, 0.0)).unwrap();
    e.spawn(target).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(wi, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
    e.run_until(Tick(100 * 120));
    assert!(e.engagements().iter().any(|x| matches!(x, Event::Effect { target: UnitId(2), outcome: Outcome::Killed, pok: None, .. })), "{:?}", e.engagements());
    assert!(!e.unit(UnitId(2)).unwrap().alive);
    assert_eq!(e.harm(UnitId(2)).unwrap().hits, 1);
}

#[test]
fn a_weapon_without_a_physical_model_has_no_effect() {
    // Lot P10.10: the imported kill probability is gone; a weapon with neither kinematics,
    // gun, bomb nor torpedo model does nothing at the target.
    let mut e = Engine::new(42);
    let w = WeaponModel { name: "gun".into(), kind: WeaponKind::Missile, range_min: [0.0; 4], range_max: [0.0, 20_000.0, 0.0, 0.0], speed: 600.0, explosive: 5.0,
        pok: [0.0, 1.0, 0.0, 0.0], needs_channel: false, kin: None, profile: NONE, stage: None, seeker: None, lethal_radius: 5.0, decoy: None, cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 };
    let wi = e.add_weapon_model(w);
    e.spawn(mover(1, 0, 55.0, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 1, 55.05, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(wi, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
    e.run_until(Tick(100 * 60));
    assert!(e.engagements().iter().any(|x| matches!(x, Event::Effect { outcome: Outcome::Unharmed, pok: None, .. })), "{:?}", e.engagements());
    assert!(e.unit(UnitId(2)).unwrap().alive);
    assert!(e.harm(UnitId(2)).is_none_or(|h| h.hits == 0));
}

// --- Countermeasures and jamming (lot P5.6) ---------------------------------------------------------

use super::sense::{burn_through, Jammer};
use super::weapons::DecoyKind;

/// A radar on the ground and a jamming aircraft at `range` m; says whether the radar holds a
/// track on it after 30 s.
fn jammed_radar_sees(range: f64, jamming: bool) -> bool {
    let mut e = Engine::new(51);
    let mut m = test_sensor(SensorKind::Radar, AIR, 300_000.0, 1.0);
    m.radar = Some(RadarPhys { r50_5m2: 150_000.0, doppler: false, frequency: 9.5e9 });
    let radar = e.add_sensor_model(m);
    e.spawn(mover(1, 0, 55.0, 18.0, 20.0, 0.0, 0.0)).unwrap();
    let (la, _) = motion::destination(55.0 * DEG, 18.0 * DEG, 0.0, range);
    let mut jet = mover(2, 1, 55.0, 18.0, 10_000.0, 180.0, 0.0);
    jet.lat = la;
    e.spawn(jet).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    e.fit_jammers(UnitId(2), vec![Jammer { power: 100.0, gain_db: 10.0, bandwidth: 50e6, on: false }]).unwrap();
    if jamming { e.submit(Command::SetJamming { unit: UnitId(2), on: true }); }
    e.run_until(Tick(100 * 30));
    e.picture(0).track_of(UnitId(2)).is_some()
}

#[test]
fn a_self_protection_jammer_hides_its_aircraft_down_to_the_burn_through_range() {
    // Jamming equation: 100 W, 10 dB, 50 MHz spread over a 1 MHz receiver, against 20 kW and
    // 33 dB on 5 m²: burn-through about 6.5 km.
    let em = Emitter { peak_power: 20_000.0, gain_dbi: 33.0, frequency: 9.5e9, sector: crate::math::PI };
    let j = Jammer { power: 100.0, gain_db: 10.0, bandwidth: 50e6, on: true };
    let bt = burn_through(&em, 5.0, j.erp_in_band());
    assert!((bt - 6_470.0).abs() < 100.0, "{bt}");
    assert!(jammed_radar_sees(60_000.0, false));
    assert!(!jammed_radar_sees(60_000.0, true));
    // At four times the burn-through range the chance per scan is 0.2 %: nothing in 30 scans.
    assert!(!jammed_radar_sees(4.0 * bt, true));
    assert!(jammed_radar_sees(0.5 * bt, true));
}

/// Lot P24 (registry 44.1): a ground surveillance radar (100 kW, 30 dBi, 50 % per scan on 5 m² at
/// 340 km) and a 5 m² aircraft `range` m north of it; a stand-off jammer 100 km north on the same
/// bearing (main lobe) radiating 1 kW, 10 dB over 1 GHz (10 W in a 1 MHz receiver, the jammer the
/// scenario loader builds from an ecm-v1 radar-jammer), switched on or not. Track after 30 s?
fn standoff_jammed_radar_sees(range: f64, jamming: bool) -> bool {
    let mut e = Engine::new(52);
    let mut m = test_sensor(SensorKind::Radar, AIR, 400_000.0, 1.0);
    m.emitter = Some(Emitter { peak_power: 100_000.0, gain_dbi: 30.0, frequency: 3e9, sector: crate::math::PI });
    m.radar = Some(RadarPhys { r50_5m2: 340_000.0, doppler: false, frequency: 3e9 });
    let radar = e.add_sensor_model(m);
    e.spawn(mover(1, 0, 55.0, 18.0, 20.0, 0.0, 0.0)).unwrap();
    let at = |id: u32, d: f64, alt: f64| { let (la, _) = motion::destination(55.0 * DEG, 18.0 * DEG, 0.0, d); let mut u = mover(id, 1, 55.0, 18.0, alt, 180.0, 0.0); u.lat = la; u };
    e.spawn(at(2, range, 10_000.0)).unwrap();
    e.spawn(at(3, 100_000.0, 9_000.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    let j = Jammer { power: 1_000.0, gain_db: 10.0, bandwidth: 1e9, on: false };
    assert!((j.erp_in_band() - 10.0).abs() < 1e-9);
    e.fit_jammers(UnitId(3), vec![j]).unwrap();
    if jamming { e.submit(Command::SetJamming { unit: UnitId(3), on: true }); }
    e.run_until(Tick(100 * 30));
    e.picture(0).track_of(UnitId(2)).is_some()
}

#[test]
fn a_standoff_jammer_shortens_a_ground_radars_detection() {
    // Without jamming: SNR 3.4 x SNR50 at 250 km, 81 % per scan. Jammed in the main lobe:
    // J/S about 100 at 250 km (nothing), about 0.06 at 40 km (43 % per scan).
    assert!(standoff_jammed_radar_sees(250_000.0, false));
    assert!(!standoff_jammed_radar_sees(250_000.0, true));
    assert!(standoff_jammed_radar_sees(40_000.0, true));
}

/// A launcher of decoys.
fn decoys(e: &mut Engine, kind: DecoyKind, n: u32) -> Launcher {
    let w = e.add_weapon_model(WeaponModel { name: format!("{kind:?}"), kind: WeaponKind::Decoy, range_min: [0.0; 4], range_max: [0.0; 4], speed: 0.0,
        explosive: 0.0, pok: [0.0; 4], needs_channel: false, kin: None, profile: NONE, stage: None, seeker: None, lethal_radius: 0.0, decoy: Some(kind), cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 });
    launcher(w, n, 0, 1, 1)
}

/// Fire `w` from 30 km at an aircraft carrying `cm` decoys, for `runs` seeds; counts
/// (decoyed, killed).
fn decoy_duel(w: &WeaponModel, cm: Option<(DecoyKind, u32)>, runs: u64) -> (u32, u32) {
    let (mut decoyed, mut killed) = (0, 0);
    for seed in 0..runs {
        let mut e = Engine::new(600 + seed);
        let wi = e.add_weapon_model(w.clone());
        let (la, _) = motion::destination(55.0 * DEG, 18.0 * DEG, 0.0, 30_000.0);
        let mut target = mover(2, 1, 55.0, 18.0, 6_000.0, 180.0, 250.0);
        target.lat = la;
        e.spawn(mover(1, 0, 55.0, 18.0, 6_000.0, 0.0, 250.0)).unwrap();
        e.spawn(target).unwrap();
        let sg = e.add_signature(test_signature());
        e.set_signature(UnitId(2), sg).unwrap();
        e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(wi, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
        if let Some((k, n)) = cm { let l = decoys(&mut e, k, n); e.fit_weapons(UnitId(2), Arsenal { launchers: vec![l], stores: vec![], channels: 0 }).unwrap(); }
        e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
        e.run_until(Tick(100 * 90));
        let ev = e.engagements();
        decoyed += ev.iter().any(|x| matches!(x, Event::Seduced { .. })) as u32;
        killed += ev.iter().any(|x| matches!(x, Event::Effect { outcome: Outcome::Killed, .. })) as u32;
    }
    (decoyed, killed)
}

#[test]
fn chaff_draws_off_radar_homers_and_flares_infrared_ones() {
    let mut radar = amraam_with(Some(ACTIVE));
    radar.lethal_radius = 12.0;
    let clean = decoy_duel(&radar, None, 12);
    let chaffed = decoy_duel(&radar, Some((DecoyKind::Chaff, 30)), 12);
    assert_eq!(clean.0, 0);
    assert!(chaffed.0 >= 3 && chaffed.1 < clean.1, "chaff {chaffed:?} against {clean:?}");
    // Flares do nothing against a radar homer, and work against an infrared one.
    assert_eq!(decoy_duel(&radar, Some((DecoyKind::Flare, 30)), 4).0, 0);
    let mut ir = amraam_with(Some(Seeker { kind: SeekerKind::Infrared, range: 15_000.0, half_fov: 30.0 * DEG }));
    ir.lethal_radius = 12.0;
    let flared = decoy_duel(&ir, Some((DecoyKind::Flare, 30)), 12);
    assert!(flared.0 >= 3, "{flared:?}");
}

#[test]
fn a_towed_decoy_is_streamed_once_and_may_still_let_the_warhead_reach_its_aircraft() {
    let mut radar = amraam_with(Some(ACTIVE));
    radar.lethal_radius = 12.0;
    let (decoyed, _) = decoy_duel(&radar, Some((DecoyKind::Towed, 2)), 12);
    assert!(decoyed >= 3, "{decoyed}");
}

#[test]
fn homing_on_a_jammer_doubles_the_seeker_noise() {
    let r = lethal_radius(3.0);
    let rate = |mul: f64| (0..2000).filter(|&i| {
        let u = |k| crate::rng::uniform(9, crate::rng::Stream::Kill, i, 0, k);
        endgame(0.0, Some(SeekerKind::ActiveRadar), mul, 1.0, 30.0, r, true, 12.0, u(0), u(1)).1 == Outcome::Killed
    }).count();
    assert!(rate(2.0) * 10 < rate(1.0) * 8, "{} {}", rate(2.0), rate(1.0));
}

// --- Guns, bombs, torpedoes (lot P5.7) --------------------------------------------------------------

use super::weapons::{bomb_fall, gun_burst, TorpedoRun};

fn burst_kill_rate(dist: f64, tof: f64, rounds: u32, n_t: f64, w_round: f64) -> f64 {
    let n = 2000;
    (0..n).filter(|&i| gun_burst(dist, tof, rounds, n_t, 10.0, w_round, true, &|k| crate::rng::uniform(3, crate::rng::Stream::Kill, i, 1, k)).1 == Outcome::Killed).count() as f64 / n as f64
}

#[test]
fn a_gun_burst_kills_close_and_fades_with_range_and_manoeuvre() {
    // A 30 mm burst of 30 rounds (50 g each) against a fighter.
    let close = burst_kill_rate(800.0, 1.0, 30, 2.0, 0.05);
    let far = burst_kill_rate(3000.0, 4.0, 30, 2.0, 0.05);
    let jinking = burst_kill_rate(3000.0, 4.0, 30, 9.0, 0.05);
    assert!(close > 0.4, "{close}");
    assert!(far < close / 2.0 && jinking < far, "{far} {jinking}");
    // Ships cannot dodge: almost every burst hits at 5 km.
    let ship = (0..200).filter(|&i| gun_burst(5000.0, 8.0, 2, 0.0, 600.0, 2.0, false, &|k| crate::rng::uniform(4, crate::rng::Stream::Kill, i, 1, k)).1 == Outcome::Impact).count();
    assert!(ship > 150, "{ship}");
}

#[test]
fn a_guided_bomb_hits_a_ship_and_an_unguided_one_rarely_does() {
    let rate = |cep: f64| (0..2000).filter(|&i| bomb_fall(0.0, cep, 12.0, crate::rng::uniform(5, crate::rng::Stream::Kill, i, 0, 0)).1 == Outcome::Impact).count() as f64 / 2000.0;
    assert!(rate(2.0) > 0.99);
    let dumb = rate(50.0);
    assert!(dumb > 0.03 && dumb < 0.15, "{dumb}");
}

/// A submarine fires a torpedo at a ship 6 km north steaming east at 8 m/s.
fn torpedo_at_ship(seeker: Option<Seeker>, wire: bool) -> Vec<Event> {
    let mut e = Engine::new(71);
    let w = e.add_weapon_model(WeaponModel { name: "torpedo".into(), kind: WeaponKind::Torpedo, range_min: [0.0; 4], range_max: [0.0, 20_000.0, 0.0, 20_000.0],
        speed: 25.0, explosive: 250.0, pok: [0.0; 4], needs_channel: false, kin: None, profile: NONE, stage: None, seeker, lethal_radius: lethal_radius(250.0), decoy: None,
        cep: [0.0; 2], rounds: 1, torpedo: Some(TorpedoRun { cruise_speed: 15.0, cruise_range: 40_000.0, full_speed: 25.0, full_range: 20_000.0 }), wire, damage: 270.0, rcs: 0.1 });
    e.spawn(mover(1, 0, 55.0, 18.0, -50.0, 0.0, 2.0)).unwrap();
    e.spawn(mover(2, 1, 55.054, 18.0, 0.0, 90.0, 8.0)).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
    e.run_until(Tick(100 * 900));
    e.engagements().to_vec()
}

#[test]
fn a_straight_runner_misses_a_moving_ship_that_a_wire_or_a_homing_torpedo_hits() {
    let impact = |ev: &[Event]| ev.iter().any(|x| matches!(x, Event::Effect { target: UnitId(2), outcome: Outcome::Impact, .. }));
    let straight = torpedo_at_ship(None, false);
    assert!(!impact(&straight), "{straight:?}");
    let wired = torpedo_at_ship(None, true);
    assert!(impact(&wired), "{wired:?}");
    let homing = torpedo_at_ship(Some(Seeker { kind: SeekerKind::Acoustic, range: 2_500.0, half_fov: 45.0 * DEG }), false);
    assert!(homing.iter().any(|x| matches!(x, Event::Lock { target: UnitId(2), .. })), "{homing:?}");
    assert!(impact(&homing), "{homing:?}");
}

// --- System-by-system damage (lot P5.8) -------------------------------------------------------------

use super::damage::{self, Hull, SysKind, SysState};
use super::sense::{Fits, SensorModels};
use super::weapons::{Arsenals, EngageLog};

/// A ship with one radar and one launcher, `dp` damage points, struck by `n` rounds of a
/// weapon of `damage` points (sea-skimming missile with an active radar seeker) from dead ahead.
fn strike(dp: f64, damage: f64, kind: WeaponKind, n: u32, run_s: u64) -> Engine {
    let mut e = Engine::new(81);
    let w = e.add_weapon_model(WeaponModel { name: "hit".into(), kind: WeaponKind::Missile, range_min: [0.0; 4], range_max: [0.0, 30_000.0, 0.0, 0.0], speed: 300.0,
        explosive: 100.0, pok: [0.0; 4], needs_channel: false, kin: Some(ssm_kin()), profile: SKIM, stage: None, seeker: Some(Seeker { kind: SeekerKind::ActiveRadar, range: 20_000.0, half_fov: 45.0 * DEG }), lethal_radius: 10.0, decoy: None,
        cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage, rcs: 0.1 });
    let _ = kind;
    let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 100_000.0, 1.0));
    e.spawn(mover(1, 0, 55.0, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 1, 55.1, 18.0, 0.0, 180.0, 10.0)).unwrap();
    e.set_damage_points(UnitId(2), dp).unwrap();
    e.fit_sensors(UnitId(2), vec![Fit { model: radar, on: true }]).unwrap();
    let sam = e.add_weapon_model(sam(20_000.0, false));
    e.fit_weapons(UnitId(2), Arsenal { launchers: vec![launcher(sam, 4, 0, 1, 1)], stores: vec![], channels: 1 }).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, n, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: n });
    e.run_until(Tick(100 * run_s));
    e
}

#[test]
fn a_small_ship_is_put_out_of_combat_by_one_heavy_warhead_and_a_large_one_fights_its_fires() {
    // 166 points (a Harpoon) on 140 (a Visby): out of combat at once. Registry 26.79 (10/12/2026):
    // no longer sunk at once, a hit costs at most the share of its slice and a ship is lost at 1.5
    // times her staying power (the Eilat took two hits of 1.6 times hers and stayed afloat).
    let small = strike(140.0, 166.0, WeaponKind::Missile, 1, 120);
    let h = small.hull(UnitId(2)).unwrap();
    assert!(small.unit(UnitId(2)).unwrap().alive && h.out_of_combat(), "{h:?}");
    // The same on 1 270 (an Arleigh Burke): it survives, its damage control puts the fire out.
    let big = strike(1270.0, 166.0, WeaponKind::Missile, 1, 1800);
    let u = big.unit(UnitId(2)).unwrap();
    let h = big.hull(UnitId(2)).unwrap();
    assert!(u.alive && h.dp_lost >= 166.0 && h.dp_lost < 400.0, "{h:?}");
    assert!(!h.burning(), "{h:?}");
    assert!(!h.systems.is_empty());
}

fn bare_ship(dp: f64) -> (Unit, Hull, Fits, SensorModels, Arsenals, EngageLog) {
    let mut e = Engine::new(82);
    e.spawn(mover(1, 0, 55.0, 18.0, 0.0, 0.0, 10.0)).unwrap();
    (e.unit(UnitId(1)).unwrap(), Hull::new(dp), Fits::default(), SensorModels::default(), Arsenals::default(), EngageLog::default())
}

#[test]
fn torpedoes_flood_the_hull_until_it_sinks_and_hits_knock_out_systems() {
    // Lot M10: a light torpedo under the bow floods the fore slice, the bulkheads hold: she floats.
    let (mut u, mut h, mut f, sm, mut a, mut log) = bare_ship(1000.0);
    damage::hit(&mut u, &mut h, Tick(0), 1, 120.0, 0.0, true, WeaponKind::Torpedo, &mut f, &sm, &mut a, &mut log, 0);
    assert!(h.zones[1].leak > 0.3 && !h.keel, "{h:?}");
    for s in 0..3600 { assert!(!damage::evolve_one(&mut u, &mut h, 1.0, 1, Tick(s * 100), &mut f, &sm, &mut a, &mut log)); }
    assert!(h.zones[1].flood > 0.5 && h.flooding() < 0.3, "{h:?}");
    // A heavyweight torpedo under the keel amidships breaks the girder: the slices around flood and
    // she sinks within the hour.
    let (mut u, mut h, mut f, sm, mut a, mut log) = bare_ship(1000.0);
    damage::hit(&mut u, &mut h, Tick(0), 1, 300.0, 0.5 * crate::math::PI, true, WeaponKind::Torpedo, &mut f, &sm, &mut a, &mut log, 0);
    assert!(h.keel, "{h:?}");
    let sunk = (0..3600).any(|s| damage::evolve_one(&mut u, &mut h, 1.0, 1, Tick(s * 100), &mut f, &sm, &mut a, &mut log));
    assert!(sunk && !u.alive, "{}", h.flooding());
    assert!(log.0.iter().any(|x| matches!(x, Event::Sunk { .. })));
    // Water passes a breached bulkhead into the next slice, unless the damage control shores it
    // (registry 26.79): a full crew stops it, a crew at a quarter of its effect does not.
    for (dc, passes) in [(1.0, false), (0.25, true)] {
        let (mut u, mut h, mut f, sm, mut a, mut log) = bare_ship(1000.0);
        h.zones[3].leak = 2.0;
        h.bulkheads[1] = true;
        for s in 0..1200 { damage::evolve_one(&mut u, &mut h, dc, 1, Tick(s * 100), &mut f, &sm, &mut a, &mut log); }
        assert!((h.zones[5].flood > 0.1) == passes && h.zones[7].flood == 0.0 && h.zones[1].flood == 0.0, "{h:?}");
    }
    // Propulsion is in the machinery slice, below: hits there stop the ship.
    let (mut u, mut h, mut f, sm, mut a, mut log) = bare_ship(1000.0);
    let mut k = 0;
    while h.state_of(SysKind::Propulsion) != Some(SysState::Destroyed) && k < 40 {
        damage::hit(&mut u, &mut h, Tick(k), 2, 60.0, 0.5 * crate::math::PI, true, WeaponKind::Missile, &mut f, &sm, &mut a, &mut log, k);
        k += 1;
    }
    assert_eq!(h.state_of(SysKind::Propulsion), Some(SysState::Destroyed));
    assert_eq!(u.max_speed, 0.0);
    assert!(h.out_of_combat());
    assert!(log.0.iter().any(|x| matches!(x, Event::SystemHit { system: SysKind::Propulsion, destroyed: true, .. })));
    // The display: wrecked, hit and intact zones.
    let st = h.zone_states();
    assert!(st.contains(&2) || st.contains(&1));
}

// --- Rules of engagement and layered defence (lot P5.9) ---------------------------------------------

use super::weapons::RoeLevel;

/// Two ships 30 km apart; side 0 sees side 1 with its radar.
fn two_ships(seed: u64) -> (Engine, u32) {
    let mut e = Engine::new(seed);
    let mut m = test_sensor(SensorKind::Radar, AIR | SURFACE, 80_000.0, 1.0);
    m.radar = Some(RadarPhys { r50_5m2: 60_000.0, doppler: false, frequency: 9.5e9 });
    let radar = e.add_sensor_model(m);
    e.spawn(mover(1, 0, 55.0, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 1, 55.27, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    let w = e.add_weapon_model(WeaponModel { pok: [0.0; 4], ..sam(40_000.0, false) });
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 4, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::SetWeaponDoctrine { side: 0, unit: None, domain: 1, rounds: 4, range_pct: 90 });
    (e, w)
}

#[test]
fn rules_of_engagement_hold_restrict_and_free_the_fire() {
    let launched = |e: &Engine| e.engagements().iter().filter(|x| matches!(x, Event::Launch { .. })).count();
    // Hold: an order on the contact is refused; nothing leaves.
    let (mut e, _) = two_ships(91);
    e.submit(Command::SetSideRoe { side: 0, level: RoeLevel::Hold });
    e.run_until(Tick(100 * 20));
    let c = e.picture(0).track_of(UnitId(2)).map(|t| t.contact).expect("seen");
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Contact(c), salvo: 1 });
    e.run_until(Tick(100 * 40));
    assert_eq!(launched(&e), 0);
    assert!(e.engagements().iter().any(|x| matches!(x, Event::Refused { unit: UnitId(1), .. })));
    // Tight (the default): a radar contact is not identified, the order is refused too.
    let (mut e, _) = two_ships(92);
    assert_eq!(e.roe(UnitId(1)), Some(RoeLevel::Tight));
    e.run_until(Tick(100 * 20));
    let c = e.picture(0).track_of(UnitId(2)).map(|t| t.contact).expect("seen");
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Contact(c), salvo: 1 });
    e.run_until(Tick(100 * 40));
    assert_eq!(launched(&e), 0);
    // Free: the ship engages the contact by itself. Fire-observe-fire: one missile at a time.
    let (mut e, _) = two_ships(93);
    e.submit(Command::SetRoe { unit: UnitId(1), level: RoeLevel::Free });
    e.run_until(Tick(100 * 40));
    assert_eq!(launched(&e), 1, "{:?}", e.engagements());
}

#[test]
fn an_attack_order_fires_whatever_the_rules_and_a_route_ends_it() {
    let launched = |e: &Engine| e.engagements().iter().filter(|x| matches!(x, Event::Launch { .. })).count();
    // Weapons hold for the side: the ordered contact is still engaged (a salvo of four on a ship).
    let (mut e, _) = two_ships(97);
    e.submit(Command::SetSideRoe { side: 0, level: RoeLevel::Hold });
    e.run_until(Tick(100 * 20));
    let c = e.picture(0).track_of(UnitId(2)).map(|t| t.contact).expect("seen");
    e.submit(Command::Attack { unit: UnitId(1), contact: c });
    e.run_until(Tick(100 * 21));
    assert_eq!(e.attack_of(UnitId(1)), Some(c));
    e.run_until(Tick(100 * 40));
    // Fire-observe-fire: the ordered contact is engaged one missile at a time, despite weapons
    // hold for the side; the order stays while the contact is still reachable.
    assert!(launched(&e) >= 1, "{:?}", e.engagements());
    assert_eq!(e.attack_of(UnitId(1)), Some(c));
    // An explicit attack order is never held back by the self-defence reserve: its four
    // rounds go one by one, and once they are gone nothing reaches the contact any more, so
    // the order ends on its own.
    e.run_until(Tick(100 * 400));
    assert_eq!(launched(&e), 4, "{:?}", e.engagements());
    assert_eq!(e.attack_of(UnitId(1)), None);
    // An unknown contact is refused.
    e.submit(Command::Attack { unit: UnitId(1), contact: 9_999 });
    e.run_until(Tick(100 * 410));
    assert_eq!(e.attack_of(UnitId(1)), None);
}

#[test]
fn an_attack_can_be_cancelled_without_a_new_route() {
    let (mut e, _) = two_ships(96);
    e.submit(Command::SetSideRoe { side: 0, level: RoeLevel::Hold });
    e.run_until(Tick(100 * 20));
    let c = e.picture(0).track_of(UnitId(2)).map(|t| t.contact).expect("seen");
    assert!(e.can_attack(UnitId(1), c));
    assert!(!e.can_attack(UnitId(1), 9_999));
    e.submit(Command::Attack { unit: UnitId(1), contact: c });
    e.submit(Command::CancelAttack { unit: UnitId(1) });
    e.run_until(Tick(100 * 40));
    assert_eq!(e.attack_of(UnitId(1)), None);
    assert_eq!(e.engagements().iter().filter(|x| matches!(x, Event::Launch { .. })).count(), 0, "weapons hold again");
}

#[test]
fn two_attackers_of_one_contact_do_not_double_their_rounds() {
    let (mut e, w) = two_ships(99);
    e.spawn(mover(3, 0, 55.0, 18.02, 0.0, 0.0, 0.0)).unwrap();
    e.fit_weapons(UnitId(3), Arsenal { launchers: vec![launcher(w, 4, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::SetSideRoe { side: 0, level: RoeLevel::Hold });
    e.run_until(Tick(100 * 20));
    let c = e.picture(0).track_of(UnitId(2)).map(|t| t.contact).expect("seen");
    e.submit(Command::Attack { unit: UnitId(1), contact: c });
    e.submit(Command::Attack { unit: UnitId(3), contact: c });
    e.run_until(Tick(100 * 40));
    let n = e.engagements().iter().filter(|x| matches!(x, Event::Launch { .. })).count();
    // Fire-observe-fire: one missile each between them, not doubled.
    assert_eq!(n, 2, "one missile each, not doubled: {:?}", e.engagements());
}

#[test]
fn an_attacker_out_of_reach_closes_in_then_fires() {
    let mut e = Engine::new(98);
    let mut m = test_sensor(SensorKind::Radar, AIR | SURFACE, 80_000.0, 1.0);
    m.radar = Some(RadarPhys { r50_5m2: 60_000.0, doppler: false, frequency: 9.5e9 });
    let radar = e.add_sensor_model(m);
    let boat = e.add_sea_model(crate::naval::test_kilo());
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 0, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 12.0,
                       motion: Motion::Sea(boat), spd: 0.0, fuel: 100_000.0, home: None }).unwrap();
    e.spawn(mover(2, 1, 55.27, 18.0, 0.0, 0.0, 0.0)).unwrap();
    // Point 26.14: the boat is held on the surface (no depth reflex).
    e.submit(Command::SetSubReflex { side: 0, unit: None, on: Some(false) });
    e.submit(Command::SetWeaponDoctrine { side: 0, unit: None, domain: 1, rounds: 4, range_pct: 90 });
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    let w = e.add_weapon_model(WeaponModel { pok: [0.0; 4], ..sam(15_000.0, false) });
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 4, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.run_until(Tick(100 * 20));
    let c = e.picture(0).track_of(UnitId(2)).map(|t| t.contact).expect("seen");
    e.submit(Command::Attack { unit: UnitId(1), contact: c });
    e.run_until(Tick(100 * 60));
    // Out of reach (30 km for 15 km): it heads for the contact, and holds its fire.
    assert!(matches!(e.unit(UnitId(1)).unwrap().task, Task::Goto { .. }), "{:?}", e.unit(UnitId(1)).unwrap().task);
    assert_eq!(e.engagements().iter().filter(|x| matches!(x, Event::Launch { .. })).count(), 0);
    // A surfaced diesel boat makes about 5 m/s: within 15 km after an hour or so.
    e.run_until(Tick(100 * 4_000));
    let u = e.unit(UnitId(1)).unwrap();
    assert!(u.lat > 55.1 * DEG, "moved north: {}", u.lat / DEG);
    assert!(e.engagements().iter().any(|x| matches!(x, Event::Launch { shooter: UnitId(1), .. })), "{:?}", e.engagements());
}

/// A ship with a long-range missile, a short-range missile and a gun, attacked by `n`
/// sea-skimmers fired from 40 km.
fn layered(n: u32, seed: u64) -> Engine { layered_with(n, seed, false) }

fn layered_with(n: u32, seed: u64, ripple: bool) -> Engine {
    let mut e = Engine::new(seed);
    let mut m = test_sensor(SensorKind::Radar, AIR | SURFACE, 100_000.0, 1.0);
    m.radar = Some(RadarPhys { r50_5m2: 80_000.0, doppler: false, frequency: 9.5e9 });
    let radar = e.add_sensor_model(m);
    let skimmer = e.add_weapon_model(WeaponModel { name: "skimmer".into(), kind: WeaponKind::Missile, range_min: [0.0; 4], range_max: [0.0, 60_000.0, 0.0, 0.0], speed: 280.0,
        explosive: 150.0, pok: [0.0; 4], needs_channel: false, kin: Some(ssm_kin()), profile: SKIM, stage: None, seeker: Some(Seeker { kind: SeekerKind::ActiveRadar, range: 20_000.0, half_fov: 45.0 * DEG }), lethal_radius: 20.0, decoy: None,
        cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 150.0, rcs: 0.1 });
    let semi = Some(Seeker { kind: SeekerKind::SemiActive, range: 30_000.0, half_fov: 45.0 * DEG });
    let long = e.add_weapon_model(WeaponModel { range_min: [2_000.0, 0.0, 0.0, 0.0], range_max: [30_000.0, 0.0, 0.0, 0.0], speed: 900.0, pok: [0.0; 4], kin: Some(sam_kin()), seeker: semi, ..sam(30_000.0, ripple) });
    let short = e.add_weapon_model(WeaponModel { range_min: [500.0, 0.0, 0.0, 0.0], range_max: [9_000.0, 0.0, 0.0, 0.0], speed: 700.0, pok: [0.0; 4], kin: Some(sam_kin()), seeker: semi, ..sam(9_000.0, ripple) });
    let gun = e.add_weapon_model(WeaponModel { name: "CIWS".into(), kind: WeaponKind::Gun, range_min: [0.0; 4], range_max: [2_000.0, 0.0, 0.0, 0.0], speed: 1_000.0,
        explosive: 1.0, pok: [0.0; 4], needs_channel: false, kin: None, profile: NONE, stage: None, seeker: None, lethal_radius: 0.0, decoy: None,
        cep: [0.0; 2], rounds: 75, torpedo: None, wire: false, damage: 1.0, rcs: 0.0 });
    e.spawn(mover(1, 0, 55.0, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 1, 55.36, 18.0, 10.0, 180.0, 0.0)).unwrap();
    e.set_damage_points(UnitId(1), 1000.0).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(long, 4, 0, 2, 2), launcher(short, 4, 0, 2, 2), launcher(gun, 20, 0, 1, 1)], stores: vec![], channels: if ripple { 1 } else { 0 } }).unwrap();
    // A ripple salvo leaves 0.1 s apart and arrives all together.
    let mut l = launcher(skimmer, n, 0, 1, 1);
    if ripple { l.cycle = 10; }
    e.fit_weapons(UnitId(2), Arsenal { launchers: vec![l], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(2), launcher: 0, aim: Aim::Unit(UnitId(1)), salvo: n });
    e.run_until(Tick(100 * 300));
    e
}

#[test]
fn a_ship_defends_itself_in_layers_against_sea_skimmers() {
    let e = layered(1, 95);
    let ev = e.engagements();
    let weapons: Vec<u32> = ev.iter().filter_map(|x| match x { Event::Launch { shooter: UnitId(1), weapon, .. } => Some(*weapon), _ => None }).collect();
    assert!(!weapons.is_empty(), "{ev:?}");
    // The long-range layer fires first (model 1), at the radar horizon of a sea-skimmer.
    assert_eq!(weapons[0], 1, "{weapons:?}");
    assert!(ev.iter().any(|x| matches!(x, Event::Intercept { kill: true, .. })), "{ev:?}");
    assert!(e.hull(UnitId(1)).is_none_or(|h| h.dp_lost == 0.0));
    // A ripple of eight against one fire-control channel saturates the defence: some get through.
    let hits: u32 = (0..4).map(|sd| layered_with(8, 300 + sd, true).hull(UnitId(1)).map(|h| (h.dp_lost > 0.0) as u32).unwrap_or(0)).sum();
    assert!(hits >= 1, "{hits}");
}

/// A road from (54.10°N, 14.00°E) north through the forest band to (54.40°N, 14.00°E), with a
/// bridge section in the middle, and a parallel detour road 5 km to the east (lot P6.2).
pub(super) fn test_roads() -> std::sync::Arc<crate::roads::RoadNet> {
    use crate::roads::{RoadClass, RoadData, RoadNet, Section};
    let ud = |la: f64, lo: f64| ((la * 1e6).round() as i32, (lo * 1e6).round() as i32);
    let nodes = vec![ud(54.10, 14.00), ud(54.24, 14.00), ud(54.26, 14.00), ud(54.40, 14.00), ud(54.10, 14.08), ud(54.40, 14.08)];
    let s = |a, b, bridge| Section { a, b, class: RoadClass::Secondary, bridge, pts: (0, 0) };
    std::sync::Arc::new(RoadNet::new(RoadData { nodes, points: vec![ud(54.17, 14.0005)], sections: vec![
        Section { a: 0, b: 1, class: RoadClass::Secondary, bridge: false, pts: (0, 1) }, s(1, 2, true), s(2, 3, false),
        s(0, 4, false), s(4, 5, false), s(5, 3, false),
    ] }))
}

pub(super) fn road_world() -> Engine {
    let mut e = Engine::new(7);
    e.set_land(test_land());
    e.set_roads(test_roads());
    let tank = e.add_ground_model(crate::ground::test_tank());
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 0, lat: 54.099 * DEG, lon: 14.001 * DEG, alt: 0.0, hdg: 0.0,
        max_speed: 60.0 / 3.6, motion: Motion::Ground(tank), spd: 0.0, fuel: 1100.0, home: None }).unwrap();
    e
}

#[test]
fn ground_vehicle_takes_the_road_through_the_forest() {
    // With roads: north through the forest band on the road, at road speed.
    let mut e = road_world();
    e.submit(Command::Goto { unit: UnitId(1), lat: 54.401 * DEG, lon: 14.001 * DEG, speed: 60.0 / 3.6 });
    e.run_until(Tick(100));
    assert!(matches!(e.unit(UnitId(1)).unwrap().task, Task::Drive { .. }));
    assert!(e.drive(UnitId(1)).is_some_and(|w| w.iter().any(|p| p.road.is_some())));
    let mut t = 0;
    while !matches!(e.unit(UnitId(1)).unwrap().task, Task::Idle) && t < 7200 { t += 10; e.run_until(Tick(t * 100)); }
    let u = e.unit(UnitId(1)).unwrap();
    assert!(motion::distance(u.lat, u.lon, 54.401 * DEG, 14.001 * DEG) < 1.0, "{u:?}");
    // 33 km at up to 60 km/h on a secondary road: well under the hour; across the forest at
    // a quarter of road speed it would take far longer.
    assert!(t < 3000, "took {t} s");
    assert!(e.drive(UnitId(1)).is_none(), "route dropped on arrival");
}

#[test]
fn a_vehicle_told_to_keep_off_the_roads_drives_across_country() {
    let mut e = road_world();
    e.submit(Command::SetRoads { unit: UnitId(1), roads: false });
    e.submit(Command::Goto { unit: UnitId(1), lat: 54.401 * DEG, lon: 14.001 * DEG, speed: 60.0 / 3.6 });
    e.run_until(Tick(100));
    assert!(e.off_road(UnitId(1)));
    assert!(matches!(e.unit(UnitId(1)).unwrap().task, Task::Goto { .. }), "{:?}", e.unit(UnitId(1)).unwrap().task);
    assert!(e.drive(UnitId(1)).is_none());
    // Back to the roads on the way: the route is planned again at once.
    e.submit(Command::SetRoads { unit: UnitId(1), roads: true });
    e.run_until(Tick(200));
    assert!(!e.off_road(UnitId(1)));
    assert!(matches!(e.unit(UnitId(1)).unwrap().task, Task::Drive { .. }));
    // Kept in a save.
    e.submit(Command::SetRoads { unit: UnitId(1), roads: false });
    e.run_until(Tick(300));
    let back = Engine::from_snapshot(&crate::engine::save::Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert!(back.off_road(UnitId(1)));
}

#[test]
fn broken_bridge_reroutes_and_save_resume_is_exact() {
    let mut e = road_world();
    e.submit(Command::Goto { unit: UnitId(1), lat: 54.401 * DEG, lon: 14.001 * DEG, speed: 60.0 / 3.6 });
    e.run_until(Tick(60 * 100));
    // The bridge (section 1) is cut ahead: the route now goes by the eastern road.
    e.submit(Command::BreakBridge { section: 1 });
    e.submit(Command::BreakBridge { section: 0 }); // not a bridge: rejected
    e.run_until(Tick(61 * 100));
    assert!(e.broken_bridges().contains(&1) && !e.broken_bridges().contains(&0));
    let w = e.drive(UnitId(1)).expect("new route").to_vec();
    assert!(w.iter().all(|p| p.sec != 1));
    assert!(w.iter().any(|p| p.lon > 14.07 * DEG), "goes east");
    // Save in the middle of the drive, resume: identical future.
    let snap = Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
    let mut r = Engine::from_snapshot(&snap).unwrap();
    r.set_land(test_land());
    r.set_roads(test_roads());
    e.run_until(Tick(1800 * 100));
    r.run_until(Tick(1800 * 100));
    assert_eq!(e.fingerprint(), r.fingerprint());
}

#[test]
fn formation_drives_in_column_and_spreads_in_line() {
    let mut e = road_world();
    let tank = 0u32;
    for k in 0..3u32 {
        e.spawn(UnitSpec { id: UnitId(10 + k), side: 0, platform: 0, lat: (54.098 - 0.001 * f64::from(k)) * DEG, lon: 14.001 * DEG, alt: 0.0, hdg: 0.0,
            max_speed: 60.0 / 3.6, motion: Motion::Ground(tank), spd: 0.0, fuel: 1100.0, home: None }).unwrap();
    }
    let f = e.add_formation("1re compagnie", vec![UnitId(1), UnitId(10), UnitId(11), UnitId(12)]);
    e.submit(Command::FormationGoto { formation: f, lat: 54.401 * DEG, lon: 14.001 * DEG, speed: 60.0 / 3.6 });
    e.run_until(Tick(100));
    // Same route for all, staggered starts 50 m apart at road speed (3 s).
    let starts: Vec<u64> = [1, 10, 11, 12].iter().map(|&i| match e.unit(UnitId(i)).unwrap().task { Task::Drive { start, .. } => start, t => panic!("{t:?}") }).collect();
    let mut s = starts.clone();
    s.sort_unstable();
    assert_eq!(s[1] - s[0], 300);
    assert!(e.drive(UnitId(1)) == e.drive(UnitId(12)));
    e.run_until(Tick(600 * 100));
    // All moving north along the road, in a column: spread along the road, not abreast.
    let lats: Vec<f64> = [1, 10, 11, 12].iter().map(|&i| e.unit(UnitId(i)).unwrap().lat / DEG).collect();
    let lons: Vec<f64> = [1, 10, 11, 12].iter().map(|&i| e.unit(UnitId(i)).unwrap().lon / DEG).collect();
    assert!(lats.iter().all(|&l| l > 54.15), "{lats:?}");
    assert!(lons.iter().all(|&l| (l - 14.0).abs() < 0.002), "{lons:?}");
    // Stop: everyone halts.
    e.submit(Command::FormationStop { formation: f });
    e.run_until(Tick(620 * 100));
    assert!([1, 10, 11, 12].iter().all(|&i| e.unit(UnitId(i)).unwrap().spd == 0.0));
    // Across country (no road nearer than 3 km to the goal): a line abreast, 100 m apart.
    e.submit(Command::FormationGoto { formation: f, lat: 54.30 * DEG, lon: 14.40 * DEG, speed: 10.0 });
    e.run_until(Tick(621 * 100));
    let goals: Vec<(f64, f64)> = [1, 10, 11, 12].iter().map(|&i| match e.unit(UnitId(i)).unwrap().task { Task::Goto { lat, lon, .. } => (lat, lon), t => panic!("{t:?}") }).collect();
    let d01 = motion::distance(goals[0].0, goals[0].1, goals[1].0, goals[1].1);
    assert!((d01 - 100.0).abs() < 1.0, "{d01}");
}

// ---- Ground combat (lot P6.4) ----

use super::combat::{Vehicle, VClass, VDamage};

pub(super) fn test_vehicle(smoke: u32) -> Vehicle {
    Vehicle { ke: [0.5; 7], ce: [0.6; 7], era: None, era_left: [0; 7], era_in_armour: [false; 7], aps_hard: false, aps_shots: 0, smoke,
        rangefinder: 3, fire_control: 0.5, stabilised: true, thermal: true, length: 6.9, width: 3.6, hull_h: 1.6, turret_h: 0.7,
        class: VClass::Tank { carousel: false }, crew: 3, guns: vec![], damage: VDamage::default(), shots: 0 }
}

/// Two tanks on open flat ground, the target `km` north of the observer, seen by eye with a
/// naked-eye detection range of 2.4 km (imported size 4), no wind.
fn ground_pair(km: f64, target_moves: bool) -> Engine { ground_pair_seeded(km, target_moves, 21) }

fn ground_pair_seeded(km: f64, target_moves: bool, seed: u64) -> Engine {
    use crate::weather::{Conditions, Timeline, Weather};
    struct Flat;
    impl crate::ground::Land for Flat {
        fn elevation(&self, _lat: f64, _lon: f64) -> f64 { 0.0 }
        fn cover(&self, _lat: f64, _lon: f64) -> crate::ground::Cover { crate::ground::Cover::Grass }
    }
    let mut e = Engine::new(seed);
    e.set_land(std::sync::Arc::new(Flat));
    e.set_start(crate::astro::unix_time(2027, 6, 21, 11, 0, 0.0));
    e.set_weather(Weather { default: Timeline(vec![(Tick(0), Conditions { wind_speed: 0.0, visibility: 20_000.0, ..Conditions::default() })]), zones: vec![] });
    let tank = e.add_ground_model(crate::ground::test_tank());
    let eye = e.add_sensor_model(test_sensor(SensorKind::Visual, AIR | SURFACE | LAND, 8_000.0, 1.0));
    let k = |id: u32, side: u8, lat: f64| UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: 20.0 * DEG, alt: 0.0, hdg: 0.0,
        max_speed: 15.0, motion: Motion::Ground(tank), spd: 0.0, fuel: 1000.0, home: None };
    e.spawn(k(1, 0, 55.0)).unwrap();
    e.spawn(k(2, 1, 55.0 + km / 111.2)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: eye, on: true }]).unwrap();
    let sig = e.add_signature(Signature { visual: [2400.0; 4], visual_class: [720.0; 4], ..Default::default() });
    for id in 1..=2 { e.set_signature(UnitId(id), sig).unwrap(); }
    e.set_vehicle(UnitId(1), test_vehicle(2)).unwrap();
    e.set_vehicle(UnitId(2), test_vehicle(0)).unwrap();
    if target_moves { e.submit(Command::Goto { unit: UnitId(2), lat: 55.0 * DEG, lon: 20.2 * DEG, speed: 10.0 }); }
    e
}

#[test]
fn a_moving_vehicle_is_seen_farther_than_a_still_one() {
    let mut still = ground_pair(3.0, false);
    still.run_until(Tick(100 * 60));
    assert!(still.picture(0).track_of(UnitId(2)).is_none());
    let mut moving = ground_pair(3.0, true);
    moving.run_until(Tick(100 * 60));
    assert!(moving.picture(0).track_of(UnitId(2)).is_some());
}

#[test]
fn smoke_hides_for_two_minutes_and_survives_save_resume() {
    // Without smoke: seen at 1.5 km.
    let mut clear = ground_pair(1.5, false);
    clear.run_until(Tick(100 * 20));
    assert!(clear.picture(0).track_of(UnitId(2)).is_some());
    // The observer pops smoke at once: hidden while the cloud lasts, seen again after.
    let mut e = ground_pair(1.5, false);
    e.submit(Command::PopSmoke { unit: UnitId(1) });
    e.submit(Command::PopSmoke { unit: UnitId(2) }); // no salvo: rejected
    e.run_until(Tick(100 * 30));
    assert_eq!(e.vehicle(UnitId(1)).unwrap().smoke, 1);
    assert_eq!(e.battlefield().smokes.len(), 1);
    assert_eq!(e.stats().orders_rejected, 1);
    let snap = Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
    let mut r = Engine::from_snapshot(&snap).unwrap();
    r.set_land(e.land());
    e.run_until(Tick(100 * 100));
    assert!(e.picture(0).track_of(UnitId(2)).is_none(), "seen through the smoke");
    e.run_until(Tick(100 * 150));
    assert!(e.picture(0).track_of(UnitId(2)).is_some() && e.battlefield().smokes.is_empty());
    r.run_until(Tick(100 * 150));
    assert_eq!(r.fingerprint(), e.fingerprint());
}

// ---- Direct fire, penetration, effects (lot P6.5–P6.7) ----

use super::combat::{self as cb, DKind, DirectModel, Effect, Gun, HitResult, Round};

fn test_gun_model() -> DirectModel {
    DirectModel { name: "120mm".into(), kind: DKind::Gun, range: 4000.0, pen_ke: 0.70, ke_range: 2000.0, pen_ce: 0.60, pen_he: 0.05,
        tandem: false, top_attack: false, anti_era: false, speed: 1500.0, cycle: 7.0 }
}

fn test_atgm_model() -> DirectModel {
    DirectModel { name: "ATGM".into(), kind: DKind::Atgm { command: true }, range: 5000.0, pen_ke: 0.0, ke_range: 0.0, pen_ce: 0.90, pen_he: 0.0,
        tandem: true, top_attack: false, anti_era: false, speed: 200.0, cycle: 15.0 }
}

#[test]
fn hit_probability_is_calibrated_on_a_modern_tank() {
    let mut v = test_vehicle(0);
    v.fire_control = 0.6;
    let m = test_gun_model();
    let p = |r: f64| cb::p_hit(&v, &m, Round::Sabot, r, &test_vehicle(0), 0.0, false, 0.0, false);
    for (r, want) in [(1000.0, 0.9), (2000.0, 0.7), (3000.0, 0.5)] { assert!((p(r) - want).abs() < 0.05, "{r} m: {}", p(r)); }
    // A side view is wider; hull down only the turret shows; on the move without a stabiliser
    // almost nothing; an optical range finder with a slow shaped-charge round loses much at 3 km.
    assert!(cb::p_hit(&v, &m, Round::Sabot, 3000.0, &test_vehicle(0), 0.5 * crate::math::PI, false, 0.0, false) > p(3000.0) + 0.1);
    assert!(cb::p_hit(&v, &m, Round::Sabot, 2000.0, &test_vehicle(0), 0.0, true, 0.0, false) < 0.5 * p(2000.0));
    let mut old = v.clone();
    old.stabilised = false;
    assert!(cb::p_hit(&old, &m, Round::Sabot, 2000.0, &test_vehicle(0), 0.0, false, 0.0, true) < 0.1);
    old.rangefinder = 2;
    old.fire_control = 0.2;
    assert!(cb::p_hit(&old, &m, Round::Heat, 3000.0, &test_vehicle(0), 0.0, false, 0.0, false) < 0.15);
    // A crossing target at 10 m/s costs a good fire control little, a poor one more.
    let crossing = cb::p_hit(&v, &m, Round::Sabot, 2000.0, &test_vehicle(0), 0.0, false, 10.0, false);
    old.rangefinder = 3;
    assert!(crossing > 0.5 && cb::p_hit(&old, &m, Round::Sabot, 2000.0, &test_vehicle(0), 0.0, false, 10.0, false) < crossing - 0.1, "{crossing}");
}

#[test]
fn faces_obliquity_and_kinetic_fall_with_range() {
    let d = crate::math::DEG;
    assert_eq!(cb::face_of(0.0, false, false).0, cb::HULL_FRONT);
    let (f, ob) = cb::face_of(30.0 * d, true, false);
    assert!(f == cb::TURRET_FRONT && (ob - 30.0 * d).abs() < 1e-12);
    let (f, ob) = cb::face_of(-100.0 * d, false, false);
    assert!(f == cb::HULL_SIDE && (ob - 10.0 * d).abs() < 1e-9);
    assert_eq!(cb::face_of(170.0 * d, false, false).0, cb::HULL_REAR);
    assert_eq!(cb::face_of(0.0, false, true).0, cb::TOP);
    let m = test_gun_model();
    assert!((cb::penetration(&m, Round::Sabot, 2000.0) - 0.70).abs() < 1e-12);
    assert!((cb::penetration(&m, Round::Sabot, 4000.0) / 0.70 - crate::math::exp(-0.08)).abs() < 1e-9);
    assert_eq!(cb::penetration(&m, Round::Heat, 4000.0), 0.60);
}

#[test]
fn hard_protection_stops_most_missiles_and_era_eats_a_single_charge() {
    let shot = |id: u32| cb::Shot { id, shooter: UnitId(1), target: UnitId(2), model: 0, round: Round::Missile, fired: Tick(0), impact: Tick(1), p_hit: 1.0, range: 2000.0, hull_down: false };
    let target = UnitSpec { id: UnitId(2), side: 1, platform: 0, lat: 0.95, lon: 0.35, alt: 0.0, hdg: 0.0, max_speed: 15.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None };
    let mk = |spec: &UnitSpec| { let mut e = Engine::new(1); e.spawn(*spec).unwrap(); e.unit(spec.id).unwrap() };
    let base = mk(&target);
    let mut m = test_atgm_model();
    let n = 400;
    let mut stopped = 0;
    for i in 0..n {
        let mut tv = test_vehicle(0);
        tv.aps_hard = true;
        tv.aps_shots = 1;
        let mut u = base;
        if cb::resolve(7, &shot(i), &m, None, &mut u, &mut tv, true) == HitResult::Intercepted { stopped += 1; }
    }
    assert!((stopped as f64 / n as f64 - 0.8).abs() < 0.06, "{stopped}");
    // Heavy reactive armour on bare armour (500 mm against shaped charges, full cover): a single
    // charge of 900 mm meets 1 100 mm; a tandem one meets the bare 500 mm.
    m.tandem = false;
    let mut tv = test_vehicle(0);
    tv.ce = [0.5; 7];
    tv.era = Some(cb::Era::Heavy);
    tv.era_left = [20; 7];
    let mut u = base;
    let r = cb::resolve(7, &shot(1), &m, None, &mut u, &mut tv, true);
    assert!(matches!(r, HitResult::Hit { era: true, armour, .. } if (armour - 1.1).abs() < 1e-9), "{r:?}");
    assert_eq!(tv.era_left[cb::HULL_FRONT] + tv.era_left[cb::TURRET_FRONT], 39);
    m.tandem = true;
    let mut tv2 = test_vehicle(0);
    tv2.ce = [0.5; 7];
    tv2.era = Some(cb::Era::Heavy);
    tv2.era_left = [20; 7];
    let r = cb::resolve(7, &shot(1), &m, None, &mut { base }, &mut tv2, true);
    assert!(matches!(r, HitResult::Hit { armour, .. } if (armour - 0.5).abs() < 1e-9), "{r:?}");
}

/// Registry 24.20 (P, 28/12/2026): an FPV drone that reaches an armoured vehicle destroys a tank one
/// time in three and a carrier 45 % of the time, whatever its armour; hits add up.
#[test]
fn fpv_effects_on_armour_follow_their_own_odds() {
    use super::combat::{self as cb, HitResult, Round, VClass};
    let shot = |id: u32| cb::Shot { id, shooter: UnitId(1), target: UnitId(2), model: 0, round: Round::Heat, fired: Tick(0), impact: Tick(1), p_hit: 1.0, range: 0.0, hull_down: false };
    let mut e = Engine::new(1);
    e.spawn(UnitSpec { id: UnitId(2), side: 1, platform: 0, lat: 0.95, lon: 0.35, alt: 0.0, hdg: 0.0, max_speed: 15.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    let base = e.unit(UnitId(2)).unwrap();
    let mut m = test_atgm_model();
    m.name = super::fpv::ARMOUR_MODEL.into();
    let n = 4000_u32;
    for (class, want) in [(VClass::Tank { carousel: true }, cb::FPV_KILL_TANK), (VClass::Carrier, cb::FPV_KILL_CARRIER)] {
        let (mut first, mut hits, mut id) = (0, 0, 0);
        for _ in 0..n {
            let (mut tv, mut u) = (test_vehicle(0), base);
            tv.class = class;
            tv.era = Some(cb::Era::Heavy);
            tv.era_left = [20; 7];
            let mut k = 0;
            while u.alive {
                id += 1;
                k += 1;
                assert!(matches!(cb::resolve(7, &shot(id), &m, None, &mut u, &mut tv, true), HitResult::Hit { face: 6, era: false, .. }));
            }
            hits += k;
            if k == 1 { first += 1; }
        }
        let (first, mean) = (f64::from(first) / f64::from(n), f64::from(hits) / f64::from(n));
        println!("{class:?}: {first:.3} at the first hit, {mean:.2} hits per kill, {:.1} drones by day", mean / 0.3);
        assert!((first - want).abs() < 0.03, "{class:?} {first}");
    }
}

/// Shooter (id 1, side 0) and target (id 2, side 1) on flat ground, `km` apart, the target
/// showing the given face angle; shooter armed with a gun and a missile.
fn duel(km: f64, target_hdg: f64, carousel: bool, seed: u64) -> Engine {
    let mut e = ground_pair_seeded(km, false, seed);
    let gun = e.add_direct_model(test_gun_model());
    let atgm = e.add_direct_model(test_atgm_model());
    let mut sv = test_vehicle(2);
    sv.fire_control = 0.6;
    sv.guns = vec![Gun { model: gun, he: 5, ap: 0, heat: 5, sabot: 20, next: Tick(0) }, Gun { model: atgm, he: 0, ap: 4, heat: 0, sabot: 0, next: Tick(0) }];
    e.set_vehicle(UnitId(1), sv).unwrap();
    let mut tv = test_vehicle(3);
    tv.ke = [0.75, 0.08, 0.06, 0.75, 0.2, 0.1, 0.05];
    tv.class = cb::VClass::Tank { carousel };
    e.set_vehicle(UnitId(2), tv).unwrap();
    e.submit(Command::SetHeading { unit: UnitId(2), hdg: target_hdg });
    e.run_until(Tick(10));
    e
}

fn results(e: &Engine) -> Vec<HitResult> {
    e.engagements().iter().filter_map(|x| if let Event::DirectResult { result, .. } = x { Some(*result) } else { None }).collect()
}

#[test]
fn a_side_hit_blows_up_a_carousel_tank_and_a_frontal_one_bounces() {
    // Side shots at 1 km: hull side pierced; the carousel goes up more often than not.
    let mut exploded = 0;
    for seed in 0..12u64 {
        let mut e = duel(1.0, 0.5 * crate::math::PI, true, seed);
        for k in 0..4 { e.submit(Command::FireAt { unit: UnitId(1), target: UnitId(2), gun: 0, round: Some(Round::Sabot) }); e.run_until(Tick(e.tick().0 + 800 * (k + 1))); }
        if results(&e).iter().any(|r| matches!(r, HitResult::Hit { effect: Effect::Exploded, .. })) { exploded += 1; }
        assert_eq!(e.unit(UnitId(2)).unwrap().alive, !results(&e).iter().any(|r| matches!(r, HitResult::Hit { effect: Effect::Killed | Effect::Exploded, .. })));
    }
    assert!(exploded >= 3, "{exploded}");
    // Head on at 3 km: 750 mm of front against a rod down to 672 mm: hits do not go through.
    let mut e = duel(3.0, crate::math::PI, true, 5);
    for k in 0..6 { e.submit(Command::FireAt { unit: UnitId(1), target: UnitId(2), gun: 0, round: Some(Round::Sabot) }); e.run_until(Tick(e.tick().0 + 800 * (k + 1))); }
    let r = results(&e);
    assert!(r.iter().any(|x| matches!(x, HitResult::Hit { .. })), "{r:?}");
    assert!(r.iter().all(|x| !matches!(x, HitResult::Hit { face, pen, armour, .. } if (*face as usize).is_multiple_of(3) && pen > armour)), "{r:?}");
    assert_eq!(e.vehicle(UnitId(1)).unwrap().guns[0].sabot, 14);
}

#[test]
fn a_command_missile_is_lost_when_the_target_hides_in_smoke() {
    let mut e = duel(3.0, crate::math::PI, false, 5);
    e.submit(Command::FireAt { unit: UnitId(1), target: UnitId(2), gun: 1, round: None });
    e.run_until(Tick(e.tick().0 + 300));
    e.submit(Command::PopSmoke { unit: UnitId(2) });
    e.run_until(Tick(e.tick().0 + 2000));
    assert_eq!(results(&e), vec![HitResult::Lost]);
    // Through the smoke, no new shot.
    let before = e.stats().orders_rejected;
    e.submit(Command::FireAt { unit: UnitId(1), target: UnitId(2), gun: 0, round: None });
    e.run_until(Tick(e.tick().0 + 10));
    assert_eq!(e.stats().orders_rejected, before + 1);
}

// ---- Air-defence batteries (lot P6.8) ----

/// Two batteries of side 0, each a launcher with no channel of its own (ids 1, 4) and a
/// fire-control radar with two (ids 3, 5); an aircraft of side 1 (id 2) 22 km north; a command
/// post (id 6) that falls out of the sky at once when `cp_dies`. Weapons free.
fn battery_world(seed: u64, cp: Option<bool>, radar_on: bool) -> Engine {
    let (mut e, radar) = fusion_world(seed);
    let w = e.add_weapon_model(WeaponModel { pok: [0.0; 4], ..sam(60_000.0, true) });
    for (id, lon) in [(1, 20.0), (3, 20.01), (4, 20.3), (5, 20.31)] {
        e.spawn(mover(id, 0, 55.0, lon, 10.0, 0.0, 0.0)).unwrap();
        e.fit_sensors(UnitId(id), vec![Fit { model: radar, on: radar_on }]).unwrap();
    }
    for id in [1, 4] { e.fit_weapons(UnitId(id), Arsenal { launchers: vec![launcher(w, 4, 0, 2, 5)], stores: vec![], channels: 0 }).unwrap(); }
    for id in [3, 5] { e.fit_weapons(UnitId(id), Arsenal { launchers: vec![], stores: vec![], channels: 2 }).unwrap(); }
    e.spawn(mover(2, 1, 55.2, 20.15, 6_000.0, 270.0, 150.0)).unwrap();
    let sig = e.add_signature(test_signature());
    e.set_signature(UnitId(2), sig).unwrap();
    let cp_id = cp.map(|dies| {
        let spec = if dies {
            let f = e.add_air_model(crate::flight::test_fighter());
            UnitSpec { motion: Motion::Air(f), alt: 20.0, spd: 80.0, fuel: 0.0, max_speed: 340.0, ..mover(6, 0, 54.9, 20.1, 20.0, 0.0, 80.0) }
        } else { mover(6, 0, 54.9, 20.1, 0.0, 0.0, 0.0) };
        e.spawn(spec).unwrap();
        UnitId(6)
    });
    e.add_battery(super::weapons::Battery { name: "A".into(), cp: cp_id, members: vec![UnitId(1), UnitId(3)] }).unwrap();
    e.add_battery(super::weapons::Battery { name: "B".into(), cp: cp_id, members: vec![UnitId(4), UnitId(5)] }).unwrap();
    e.submit(Command::SetWeaponDoctrine { side: 0, unit: None, domain: 0, rounds: 2, range_pct: 85 });
    e.submit(Command::SetSideRoe { side: 0, level: RoeLevel::Free });
    e
}

#[test]
fn launchers_fire_through_the_battery_radar_and_the_command_post_shares_targets() {
    // Command post alive: the side fires its two rounds at the aircraft, not four.
    let mut e = battery_world(31, Some(false), true);
    e.run_until(Tick(100 * 40));
    let alive = launches(&e).len();
    assert_eq!(alive, 2, "{:?}", e.engagements());
    // Radars silent: no channel, no launch.
    let mut quiet = battery_world(31, Some(false), false);
    quiet.run_until(Tick(100 * 40));
    assert!(launches(&quiet).is_empty());
    // Command post destroyed: each battery engages on its own. Fire-observe-fire: one missile
    // at a time per launcher, so each firing battery looses one in the window.
    let mut e = battery_world(31, Some(true), true);
    e.run_until(Tick(100 * 40));
    assert!(!e.unit(UnitId(6)).unwrap().alive);
    assert_eq!(launches(&e).len(), 2, "{:?}", e.engagements());
    // Save and resume with a battery: identical.
    let mut a = battery_world(32, None, true);
    a.run_until(Tick(100 * 10));
    let snap = Snapshot::from_bytes(&a.snapshot().to_bytes()).unwrap();
    let mut b = Engine::from_snapshot(&snap).unwrap();
    a.run_until(Tick(100 * 40));
    b.run_until(Tick(100 * 40));
    assert_eq!(a.fingerprint(), b.fingerprint());
    assert_eq!(b.batteries().len(), 2);
}

// ---- Ground engagement (lot P6.9) ----

fn shots(e: &Engine) -> usize { e.engagements().iter().filter(|x| matches!(x, Event::DirectShot { .. })).count() }

#[test]
fn vehicles_engage_on_their_own_within_their_rules() {
    // Weapons tight: the tank 2 km off is only classified by eye, not identified: no fire.
    let mut e = duel(2.0, 0.5 * crate::math::PI, true, 3);
    e.run_until(Tick(100 * 30));
    assert!(e.picture(0).track_of(UnitId(2)).is_some());
    assert_eq!(shots(&e), 0);
    // Weapons free: it fires its gun (long rods at a tank), the coaxial gun stays silent
    // against armour, and the target ends up destroyed; the target, weapons held, never fires.
    let mut e = duel(2.0, 0.5 * crate::math::PI, true, 3);
    e.submit(Command::SetRoe { unit: UnitId(1), level: RoeLevel::Free });
    e.submit(Command::SetRoe { unit: UnitId(2), level: RoeLevel::Hold });
    e.run_until(Tick(100 * 90));
    let fired: Vec<(UnitId, Round)> = e.engagements().iter().filter_map(|x| if let Event::DirectShot { shooter, round, .. } = x { Some((*shooter, *round)) } else { None }).collect();
    assert!(!fired.is_empty() && fired.iter().all(|&(s, r)| s == UnitId(1) && r == Round::Sabot), "{fired:?}");
    assert!(!e.unit(UnitId(2)).unwrap().alive, "{:?}", results(&e));
    let n = shots(&e);
    e.run_until(Tick(100 * 120));
    assert_eq!(shots(&e), n, "no fire at a wreck");
}

#[test]
fn a_vehicle_without_stabiliser_halts_to_fire() {
    let mut e = duel(1.5, 0.5 * crate::math::PI, true, 4);
    let mut v = e.vehicle(UnitId(1)).unwrap().clone();
    v.stabilised = false;
    e.set_vehicle(UnitId(1), v).unwrap();
    e.submit(Command::Goto { unit: UnitId(1), lat: 55.0 * DEG, lon: 20.5 * DEG, speed: 10.0 });
    e.run_until(Tick(100 * 15));
    assert!(e.unit(UnitId(1)).unwrap().spd > 5.0 && shots(&e) == 0);
    e.submit(Command::SetRoe { unit: UnitId(1), level: RoeLevel::Free });
    // It brakes first, then fires once stopped.
    let mut first = None;
    for _ in 0..100 * 30 {
        e.step();
        if shots(&e) > 0 { first = Some(e.unit(UnitId(1)).unwrap().spd); break; }
    }
    let v = first.expect("fired");
    assert!(v <= 1.0, "fired at {v} m/s");
}

#[test]
fn a_vehicle_laid_out_in_a_lake_lands_on_the_shore_and_a_goal_in_it_moves_ashore() {
    use crate::ground::Land;
    // The test lake spans 54.55–54.65° N, 14.82–14.98° E.
    let mut e = Engine::new(3);
    let tank = e.add_ground_model(crate::ground::test_tank());
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 0, lat: 54.64 * DEG, lon: 14.9 * DEG, alt: 0.0, hdg: 0.0,
        max_speed: 15.0, motion: Motion::Ground(tank), spd: 0.0, fuel: 1000.0, home: None }).unwrap();
    e.set_land(test_land());
    e.settle_ground();
    let u = e.unit(UnitId(1)).unwrap();
    assert_ne!(TestLand.cover(u.lat, u.lon), crate::ground::Cover::Water);
    assert_eq!(u.alt, TestLand.elevation(u.lat, u.lon));
    assert!((u.lat / DEG - 54.65).abs() < 0.003, "{}", u.lat / DEG); // nearest shore: north, 1.1 km
    let (la, lo) = e.dry(54.63 * DEG, 14.9 * DEG);
    assert_ne!(TestLand.cover(la, lo), crate::ground::Cover::Water);
    e.submit(Command::Goto { unit: UnitId(1), lat: 54.63 * DEG, lon: 14.9 * DEG, speed: 10.0 });
    e.run_until(Tick(100));
    assert!(matches!(e.unit(UnitId(1)).unwrap().task, Task::Goto { lat, lon, .. } if (lat, lon) == (la, lo)));
}

#[test]
fn practical_range_of_a_modern_tank_gun_is_below_its_maximum() {
    let mut v = test_vehicle(0);
    v.fire_control = 0.6;
    let g = Gun { model: 0, he: 5, ap: 0, heat: 5, sabot: 20, next: Tick(0) };
    // A long-reaching gun: 15 % against a tank front at about 6.8 km for a modern fire control.
    let m = DirectModel { range: 8000.0, ..test_gun_model() };
    let r = cb::practical_range(&v, &g, &m);
    assert!((6000.0..7500.0).contains(&r), "{r}");
    let mut old = v.clone();
    (old.rangefinder, old.fire_control) = (2, 0.2);
    let ro = cb::practical_range(&old, &g, &m);
    assert!(ro < r - 1000.0, "{ro}");
    assert_eq!(cb::practical_range(&v, &g, &test_gun_model()), 4000.0);
    assert_eq!(cb::practical_range(&v, &g, &test_atgm_model()), 5000.0);
}

// --- Command networks and transmitted picture (lot P7.2–P7.4) ------------------------------------

use super::comms::{CommFit, CommModel, CommRole};

fn comm(role: CommRole, family: u32, range: f64, quality: u8, latency: u8) -> CommModel {
    CommModel { name: format!("{role:?}"), role, family, range, quality, latency, beyond_los: false, secure: true, jam_resistant: false, lpi: false, band: (3e7, 3e8), ground_wave: false }
}
fn fit(model: u32) -> CommFit { CommFit { model, relay: false } }

#[test]
fn a_radio_link_needs_the_horizon_and_a_satellite_does_not() {
    let mut e = Engine::new(71);
    let vhf = e.add_comm_model(comm(CommRole::Voice, 1, 185_000.0, 1, 2));
    let sat = e.add_comm_model(comm(CommRole::Satcom, 2, 0.0, 1, 2));
    // Ships: 15 m masts, horizon 32 km between them.
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 0, 55.225, 20.0, 0.0, 0.0, 0.0)).unwrap(); // 25 km
    e.spawn(mover(3, 0, 55.54, 20.0, 0.0, 0.0, 0.0)).unwrap();  // 60 km
    e.spawn(mover(4, 0, 56.5, 20.0, 0.0, 0.0, 0.0)).unwrap();   // 167 km
    for id in 1..=4 { e.fit_comms(UnitId(id), vec![fit(vhf)]).unwrap(); }
    e.run_until(Tick(200));
    let c = e.comms();
    assert!(c.reach(0, UnitId(1)).is_some() && c.reach(0, UnitId(2)).is_some());
    assert!(c.reach(0, UnitId(3)).is_none() && c.reach(0, UnitId(4)).is_none(), "{:?}", c.nets);
    // A satellite terminal on 1 and 4 joins them, whatever the distance.
    e.fit_comms(UnitId(1), vec![fit(vhf), fit(sat)]).unwrap();
    e.fit_comms(UnitId(4), vec![fit(vhf), fit(sat)]).unwrap();
    e.run_until(Tick(e.tick().0 + 100 * super::comms::NET_EVERY_S));
    let c = e.comms();
    assert!(c.reach(0, UnitId(4)).is_some() && c.reach(0, UnitId(3)).is_none(), "{:?}", c.nets);
}

#[test]
fn a_satellite_steered_drone_stays_on_its_side_network_beyond_the_horizon() {
    // Lot P10.112: the Magura V5 by Starlink. Unit 1 (radio only) is the ground station; unit 2,
    // 167 km away beyond every horizon, carries only the satellite operator link.
    let mut e = Engine::new(71);
    let vhf = e.add_comm_model(comm(CommRole::Voice, 1, 185_000.0, 1, 2));
    let sat = e.add_comm_model(super::comms::operator_satellite_link());
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 0, 56.5, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(3, 0, 57.5, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.fit_comms(UnitId(1), vec![fit(vhf)]).unwrap();
    e.fit_comms(UnitId(2), vec![fit(sat)]).unwrap();
    e.fit_comms(UnitId(3), vec![fit(vhf)]).unwrap();
    e.run_until(Tick(200));
    let c = e.comms();
    assert!(c.reach(0, UnitId(1)).is_some() && c.reach(0, UnitId(2)).is_some(), "{:?}", c.nets);
    // The hub joins the station only: a distant radio unit stays out.
    assert!(c.reach(0, UnitId(3)).is_none(), "{:?}", c.nets);
}

#[test]
fn a_ground_wave_radio_reaches_past_the_horizon_within_its_range() {
    let mut e = Engine::new(71);
    let cnr = e.add_comm_model(CommModel { ground_wave: true, ..comm(CommRole::Voice, 1, 70_000.0, 2, 2) });
    // Ships: horizon 32 km between them; the 60 km pair holds only by the ground wave.
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 0, 55.54, 20.0, 0.0, 0.0, 0.0)).unwrap();  // 60 km
    e.spawn(mover(3, 0, 56.5, 20.0, 0.0, 0.0, 0.0)).unwrap();   // 167 km
    for id in 1..=3 { e.fit_comms(UnitId(id), vec![fit(cnr)]).unwrap(); }
    e.run_until(Tick(200));
    let c = e.comms();
    assert!(c.reach(0, UnitId(1)).is_some() && c.reach(0, UnitId(2)).is_some(), "{:?}", c.nets);
    assert!(c.reach(0, UnitId(3)).is_none(), "{:?}", c.nets);
}

/// Second at which the aircraft first appears as a confirmed contact of blue, observed by unit 2
/// (radar) linked to unit 1 by `link` (voice or Link 16); unit 1 also carries a Link 16 so it is the root.
fn first_contact(link: CommModel, isolated: bool) -> (Option<u64>, Engine) {
    let (mut e, radar) = fusion_world(72);
    let l16 = e.add_comm_model(comm(CommRole::TacticalLink, 4004, 555_000.0, 2, 4));
    let l = e.add_comm_model(link);
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 0, if isolated { 53.0 } else { 55.1 }, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(3, 1, if isolated { 53.5 } else { 55.6 }, 20.0, 8_000.0, 90.0, 200.0)).unwrap();
    e.fit_comms(UnitId(1), vec![fit(l16), fit(l)]).unwrap();
    e.fit_comms(UnitId(2), vec![fit(l)]).unwrap();
    e.fit_sensors(UnitId(2), vec![Fit { model: radar, on: true }]).unwrap();
    let mut first = None;
    for s in 1..=120u64 {
        e.run_until(Tick(100 * s));
        if first.is_none() && e.picture(0).confirmed().any(|t| t.src == UnitId(3)) { first = Some(s); }
    }
    (first, e)
}

#[test]
fn a_contact_reaches_the_side_picture_after_the_delay_of_its_link() {
    // Voice report: about a minute; Link 16: within 15 s (criterion of P7).
    let (voice, _) = first_contact(comm(CommRole::Voice, 1, 185_000.0, 1, 2), false);
    let (l16, _) = first_contact(comm(CommRole::TacticalLink, 4004, 555_000.0, 2, 4), false);
    let (voice, l16) = (voice.expect("voice report arrives"), l16.expect("Link 16 report arrives"));
    assert!(l16 <= 15, "Link 16: {l16} s");
    assert!((60..=75).contains(&voice), "voice: {voice} s");
    // A voice report carries a general location only: the contact's error is at least 1 km.
    let (_, e) = first_contact(comm(CommRole::Voice, 1, 185_000.0, 1, 2), false);
    let tr = e.picture(0).confirmed().find(|t| t.src == UnitId(3)).cloned().unwrap();
    assert!(tr.error >= 500.0, "{}", tr.error);
}

#[test]
fn an_isolated_unit_keeps_what_it_sees_to_itself() {
    // Unit 2 is 220 km from the network (beyond every horizon): it sees the aircraft, its side does not.
    let (first, e) = first_contact(comm(CommRole::Voice, 1, 185_000.0, 1, 2), true);
    assert_eq!(first, None);
    assert!(e.comms().saw(UnitId(2), UnitId(3), e.tick()));
    // Bit for bit: the side picture is the one of a world where unit 2 has no radar at all.
    let (mut b, _) = fusion_world(72);
    let l16 = b.add_comm_model(comm(CommRole::TacticalLink, 4004, 555_000.0, 2, 4));
    let l = b.add_comm_model(comm(CommRole::Voice, 1, 185_000.0, 1, 2));
    b.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    b.spawn(mover(2, 0, 53.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    b.spawn(mover(3, 1, 53.5, 20.0, 8_000.0, 90.0, 200.0)).unwrap();
    b.fit_comms(UnitId(1), vec![fit(l16), fit(l)]).unwrap();
    b.fit_comms(UnitId(2), vec![fit(l)]).unwrap();
    b.run_until(e.tick());
    assert_eq!(e.picture(0), b.picture(0));
}

#[test]
fn networks_and_reports_in_transit_survive_save_and_resume() {
    let (_, mut e) = first_contact(comm(CommRole::Voice, 1, 185_000.0, 1, 2), false);
    let mut r = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert!(!e.comms().nets.is_empty());
    e.run_until(Tick(e.tick().0 + 100 * 90));
    r.run_until(e.tick());
    assert_eq!(e.fingerprint(), r.fingerprint());
}

/// Ship 1 carries a SAM needing a fire-control channel but no radar; ship 2, 5 km away, tracks the
/// aircraft; `link` joins them. Launches of ship 1 in 60 s, weapons free.
fn remote_shots(link: CommModel) -> usize {
    let (mut e, radar) = fusion_world(73);
    let w = e.add_weapon_model(sam(40_000.0, true));
    let l = e.add_comm_model(link);
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 0, 55.045, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(3, 1, 55.27, 20.0, 5_000.0, 90.0, 200.0)).unwrap();
    e.fit_comms(UnitId(1), vec![fit(l)]).unwrap();
    e.fit_comms(UnitId(2), vec![fit(l)]).unwrap();
    e.fit_sensors(UnitId(2), vec![Fit { model: radar, on: true }]).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 2, 0, 2, 5)], stores: vec![], channels: 1 }).unwrap();
    e.submit(Command::SetWeaponDoctrine { side: 0, unit: None, domain: 0, rounds: 2, range_pct: 85 });
    e.submit(Command::SetRoe { unit: UnitId(1), level: RoeLevel::Free });
    e.run_until(Tick(100 * 60));
    launches(&e).len()
}

#[test]
fn a_remote_track_takes_a_fire_control_link_cec_not_link_16() {
    assert_eq!(remote_shots(comm(CommRole::TacticalLink, 4004, 555_000.0, 2, 4)), 0, "Link 16 passes a picture, not a fire-control track");
    assert!(remote_shots(comm(CommRole::TacticalLink, 4011, 300_000.0, 3, 5)) > 0, "CEC allows engaging on the remote track");
}

#[test]
fn a_missile_is_updated_only_while_its_launcher_holds_the_link() {
    use super::comms::{guided, Comms};
    let mut c = Comms::default();
    c.weapon_links.insert(0, 74_000.0); // AIM-120 class, 40 nautical miles
    c.weapon_links.insert(1, 0.0);      // no datalink
    let shooter = |lat: f64, alive: bool| Unit { alive, ..e_unit(lat) };
    // Missile 60 km ahead at 10 km: held; 90 km: lost; launcher dead: lost; no link: never.
    assert!(guided(&c, 0, Some(&shooter(55.0, true)), 55.54 * DEG, 20.0 * DEG, 10_000.0));
    assert!(!guided(&c, 0, Some(&shooter(55.0, true)), 55.81 * DEG, 20.0 * DEG, 10_000.0));
    assert!(!guided(&c, 0, Some(&shooter(55.0, false)), 55.54 * DEG, 20.0 * DEG, 10_000.0));
    assert!(!guided(&c, 1, Some(&shooter(55.0, true)), 55.1 * DEG, 20.0 * DEG, 10_000.0));
    // A weapon the scenario said nothing about keeps the behaviour of lot P5.
    assert!(guided(&c, 7, None, 55.1 * DEG, 20.0 * DEG, 10_000.0));
}

fn e_unit(lat: f64) -> Unit {
    let mut e = Engine::new(1);
    e.spawn(mover(1, 0, lat, 20.0, 10_000.0, 0.0, 250.0)).unwrap();
    e.unit(UnitId(1)).unwrap()
}

// --- Communications jamming, command posts and delays, interception (lot P7.5–P7.7) -------------

use super::comms::{jam_margin, CommJammer, OrderDelays};

/// Two blue ships 10 km apart linked by `radio`; a red aircraft 60 km from them carrying a
/// 26 kW (ERP) VHF jammer, switched on or not. Returns the reach of ship 2.
fn jammed_link(radio: CommModel, on: bool) -> Option<super::comms::Reach> {
    let mut e = Engine::new(74);
    let r = e.add_comm_model(radio);
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 0, 55.09, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(3, 1, 55.585, 20.0, 3_000.0, 90.0, 0.0)).unwrap();
    e.fit_comms(UnitId(1), vec![fit(r)]).unwrap();
    e.fit_comms(UnitId(2), vec![fit(r)]).unwrap();
    e.fit_comm_jammers(UnitId(3), vec![CommJammer { erp: 26_000.0, band: (2e7, 5e8), on: false }]).unwrap();
    if on { e.submit(Command::SetJamming { unit: UnitId(3), on: true }); }
    e.run_until(Tick(100 * 6));
    e.comms().reach(0, UnitId(2)).copied()
}

#[test]
fn a_jammer_cuts_a_radio_link_and_frequency_hopping_holds_longer() {
    let voice = comm(CommRole::Voice, 1, 185_000.0, 1, 2);
    let quiet = jammed_link(voice.clone(), false).expect("linked without jamming");
    assert!(jammed_link(voice.clone(), true).is_none(), "plain radio: cut (J/S about 14)");
    // Frequency hopping (20 dB): J/S about 0.14, degraded (delay doubled) but held.
    let hop = jammed_link(CommModel { jam_resistant: true, ..voice.clone() }, true).expect("hopping radio holds");
    assert!((hop.delay - 2.0 * quiet.delay).abs() < 1e-9, "{} vs {}", hop.delay, quiet.delay);
    // Out of the jammer's band: untouched.
    let uhf = jammed_link(CommModel { band: (6e8, 3e9), ..voice }, true).expect("other band");
    assert_eq!(uhf.delay, quiet.delay);
}

/// Lot P24 (registry 44.1): two blue units 10 km apart on a V/UHF voice radio (50 W), and a
/// Borisoglebsk-2 class jammer (ERP 312.5 W over 3 MHz-3 GHz, ecm-v1) `dj` m beyond the second,
/// switched on. All at 40 m so that the horizon (61 km) never decides. Returns the reach of unit 2.
fn borisoglebsk_link(dj: Option<f64>) -> Option<super::comms::Reach> {
    let mut e = Engine::new(75);
    let r = e.add_comm_model(comm(CommRole::Voice, 1, 185_000.0, 1, 2));
    let at = |id: u32, side: u8, d: f64| { let (la, _) = motion::destination(55.0 * DEG, 20.0 * DEG, 0.0, d); let mut u = mover(id, side, 55.0, 20.0, 40.0, 0.0, 0.0); u.lat = la; u };
    e.spawn(at(1, 0, 0.0)).unwrap();
    e.spawn(at(2, 0, 10_000.0)).unwrap();
    e.fit_comms(UnitId(1), vec![fit(r)]).unwrap();
    e.fit_comms(UnitId(2), vec![fit(r)]).unwrap();
    if let Some(dj) = dj {
        e.spawn(at(3, 1, 10_000.0 + dj)).unwrap();
        e.fit_comm_jammers(UnitId(3), vec![CommJammer { erp: 312.5, band: (3e6, 3e9), on: false }]).unwrap();
        e.submit(Command::SetJamming { unit: UnitId(3), on: true });
    }
    e.run_until(Tick(100 * 6));
    e.comms().reach(0, UnitId(2)).copied()
}

#[test]
fn a_borisoglebsk_class_jammer_cuts_a_vuhf_link_within_25_km() {
    // J/S = ERP d² / (P dj²): exactly 1 (cut) at 25 km for 312.5 W against 50 W over 10 km.
    assert!((jam_margin(312.5 / 25_000.0_f64 / 25_000.0, 50.0, 1.0, 10_000.0) - 1.0).abs() < 1e-12);
    let quiet = borisoglebsk_link(None).expect("linked without jamming");
    assert!(borisoglebsk_link(Some(24_000.0)).is_none(), "cut at 24 km");
    // At 40 km: J/S 0.39, degraded (delay doubled) but held.
    let far = borisoglebsk_link(Some(40_000.0)).expect("held at 40 km");
    assert!((far.delay - 2.0 * quiet.delay).abs() < 1e-9, "{} vs {}", far.delay, quiet.delay);
}

/// Lot P17, point 24.19: a blue ship carrying a voice radio (the operator's side) and a drone
/// `d` metres north at `alt` carrying only `link`; a red jammer 3 km beyond the drone, every band,
/// switched on or not. Returns the reach of the drone.
fn drone_link(link: CommModel, d: f64, alt: f64, jam: bool) -> Option<super::comms::Reach> {
    let mut e = Engine::new(76);
    let vhf = e.add_comm_model(comm(CommRole::Voice, 1, 185_000.0, 1, 2));
    let l = e.add_comm_model(link);
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    let k = 1.0 / (crate::math::R_EARTH * DEG);
    e.spawn(mover(2, 0, 55.0 + d * k, 20.0, alt, 0.0, 0.0)).unwrap();
    e.spawn(mover(3, 1, 55.0 + (d + 3_000.0) * k, 20.0, 1_000.0, 0.0, 0.0)).unwrap();
    e.fit_comms(UnitId(1), vec![fit(vhf)]).unwrap();
    e.fit_comms(UnitId(2), vec![fit(l)]).unwrap();
    e.fit_comm_jammers(UnitId(3), vec![CommJammer { erp: 1_000.0, band: (0.0, 0.0), on: false }]).unwrap();
    if jam { e.submit(Command::SetJamming { unit: UnitId(3), on: true }); }
    e.run_until(Tick(100 * 6));
    e.comms().reach(0, UnitId(2)).copied()
}

#[test]
fn an_fpv_radio_is_short_and_jammable_and_a_fibre_is_neither() {
    use super::comms::{fiber_link, fpv_radio_link, FPV_RADIO_RANGE};
    // FPV radio: within its 10 km, in sight; cut beyond, and by a jammer near the drone.
    assert!(drone_link(fpv_radio_link(), 5_000.0, 100.0, false).is_some());
    assert!(drone_link(fpv_radio_link(), FPV_RADIO_RANGE + 2_000.0, 100.0, false).is_none());
    assert!(drone_link(fpv_radio_link(), 5_000.0, 100.0, true).is_none(), "1 W against a 1 kW jammer 3 km away");
    // Fibre: as long as the fibre, jammer or not, and past the radio horizon (a drone at 5 m, 40 km).
    assert!(drone_link(fiber_link(20_000.0), 15_000.0, 100.0, true).is_some());
    assert!(drone_link(fiber_link(20_000.0), 25_000.0, 100.0, false).is_none());
    assert!(drone_link(fiber_link(50_000.0), 40_000.0, 5.0, false).is_some());
    let far = CommModel { range: 50_000.0, ..fpv_radio_link() };
    assert!(drone_link(far, 40_000.0, 5.0, false).is_none(), "a radio needs the horizon");
    // The generic operator link of the other drones is unchanged.
    assert!(drone_link(super::comms::operator_link(), 15_000.0, 100.0, false).is_some());
}

#[test]
fn a_fibre_drone_is_not_heard_and_two_fpv_drones_do_not_relay() {
    use super::comms::{fiber_link, fpv_radio_link, tx_power, is_wired, is_operator};
    assert_eq!(tx_power(&fiber_link(10_000.0)), 0.0);
    assert!(is_wired(fiber_link(10_000.0).family) && !is_wired(fpv_radio_link().family));
    assert!(is_operator(fiber_link(1.0).family) && is_operator(fpv_radio_link().family));
    // Drone 3 is out of the radio's reach of the ship, 4 km from drone 2 which is in reach: no relay.
    let mut e = Engine::new(77);
    let vhf = e.add_comm_model(comm(CommRole::Voice, 1, 185_000.0, 1, 2));
    let r = e.add_comm_model(fpv_radio_link());
    let k = 1.0 / (crate::math::R_EARTH * DEG);
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 0, 55.0 + 8_000.0 * k, 20.0, 100.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(3, 0, 55.0 + 12_000.0 * k, 20.0, 100.0, 0.0, 0.0)).unwrap();
    e.fit_comms(UnitId(1), vec![fit(vhf)]).unwrap();
    e.fit_comms(UnitId(2), vec![fit(r)]).unwrap();
    e.fit_comms(UnitId(3), vec![fit(r)]).unwrap();
    e.run_until(Tick(100 * 6));
    assert!(e.comms().reach(0, UnitId(2)).is_some());
    assert!(e.comms().reach(0, UnitId(3)).is_none(), "{:?}", e.comms().nets);
}

#[test]
fn the_burn_through_distance_follows_the_jamming_equation() {
    // J/S = (ERP_j / d_j²) · d² / (P_tx · G): 1 at d = d_j · √(P_tx · G / ERP_j).
    let (erp, dj, tx) = (26_000.0, 60_000.0, 50.0);
    let d_bt = dj * crate::math::sqrt(tx / erp);
    let j = erp / (dj * dj);
    assert!((jam_margin(j, tx, 1.0, d_bt) - 1.0).abs() < 1e-9);
    assert!(jam_margin(j, tx, 1.0, 0.9 * d_bt) < 1.0 && jam_margin(j, tx, 1.0, 1.1 * d_bt) > 1.0);
    // Frequency hopping pushes it ten times further (20 dB).
    assert!((jam_margin(j, tx, 100.0, 10.0 * d_bt) - 1.0).abs() < 1e-9);
}

/// Blue: command post 1, ship 2 at 20 km linked by voice (60 s per hop), ship 3 out of reach at
/// 80 km steaming towards them at 10 m/s. Orders to 2 and 3 at t = 10 s under `delays`.
fn ordered(delays: OrderDelays) -> (Engine, Snapshot) {
    let mut e = Engine::new(75);
    let voice = e.add_comm_model(comm(CommRole::Voice, 1, 185_000.0, 1, 2));
    let l16 = e.add_comm_model(comm(CommRole::TacticalLink, 4004, 555_000.0, 2, 4));
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 0, 55.18, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(3, 0, 55.72, 20.0, 0.0, 180.0, 10.0)).unwrap();
    e.spawn(mover(4, 0, 54.9, 20.0, 0.0, 0.0, 0.0)).unwrap(); // better equipped, but not the post
    e.fit_comms(UnitId(1), vec![fit(voice)]).unwrap();
    e.fit_comms(UnitId(2), vec![fit(voice)]).unwrap();
    e.fit_comms(UnitId(3), vec![fit(voice)]).unwrap();
    e.fit_comms(UnitId(4), vec![fit(voice), fit(l16)]).unwrap();
    e.set_command_post(0, UnitId(1));
    e.set_order_delays(delays);
    let initial = e.snapshot();
    e.run_until(Tick(100 * 10));
    e.submit(Command::SetSpeed { unit: UnitId(2), speed: 5.0 });
    e.submit(Command::SetSpeed { unit: UnitId(3), speed: 1.0 });
    e.run_until(Tick(100 * 3600));
    (e, initial)
}

fn applied_at(e: &Engine, unit: u32) -> Option<f64> {
    e.journal().iter().find(|j| j.command.unit() == UnitId(unit)).map(|j| j.tick.0 as f64 / 100.0)
}

#[test]
fn orders_travel_the_network_and_wait_for_an_unreachable_unit() {
    let (e, _) = ordered(OrderDelays::None);
    assert_eq!(applied_at(&e, 2), Some(10.01));
    let (e, initial) = ordered(OrderDelays::Simplified);
    assert_eq!(e.comms().nets[&0].root, Some(UnitId(1)), "the command post is the root");
    // One voice hop: a minute.
    assert_eq!(applied_at(&e, 2), Some(70.01));
    // Ship 3, 60 km from ship 2 and closing at 10 m/s, comes within the radio horizon (32 km)
    // after about 45 min: the order waits until then, then travels.
    let t3 = applied_at(&e, 3).expect("delivered once in reach");
    assert!(t3 > 2500.0 && t3 < 3200.0, "{t3}");
    // Replay from the start with the journal: same world (held orders are not applied twice).
    let r = Engine::replay(&initial, e.journal(), e.tick(), &test_land(), None).unwrap();
    assert_eq!(r.fingerprint(), e.fingerprint());
}

#[test]
fn radios_are_heard_by_comint_and_silence_hides_them() {
    // Blue ship 2 reports what its radar sees to ship 1 by voice; a red ship 15 km away carries
    // an ESM able to hear VHF. With radio silence, ship 2 is not heard, and its reports stop.
    let run = |silent: bool| {
        let (mut e, _) = fusion_world(76);
        // A radar that radiates nothing an ESM could hear (only the radio should give ship 2 away).
        let radar = e.add_sensor_model(SensorModel { emitter: None, ..test_sensor(SensorKind::Radar, AIR | SURFACE, 150_000.0, 1.0) });
        let mut esm = test_sensor(SensorKind::Esm, SURFACE, 150_000.0, 1.0);
        esm.esm_dbm = -90.0;
        let esm = e.add_sensor_model(esm);
        e.set_esm_band(esm, (2e7, 5e8));
        let voice = e.add_comm_model(comm(CommRole::Voice, 1, 185_000.0, 1, 2));
        e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
        e.spawn(mover(2, 0, 55.1, 20.0, 0.0, 0.0, 0.0)).unwrap();
        e.spawn(mover(3, 1, 55.235, 20.0, 0.0, 0.0, 0.0)).unwrap();
        e.fit_comms(UnitId(1), vec![fit(voice)]).unwrap();
        e.fit_comms(UnitId(2), vec![fit(voice)]).unwrap();
        e.fit_sensors(UnitId(2), vec![Fit { model: radar, on: true }]).unwrap();
        e.fit_sensors(UnitId(3), vec![Fit { model: esm, on: true }]).unwrap();
        if silent { e.submit(Command::SetRadioSilence { unit: UnitId(2), on: true }); }
        e.run_until(Tick(100 * 180));
        (e.picture(1).tracks.values().any(|t| t.src == UnitId(2)), e.picture(0).tracks.values().any(|t| t.src == UnitId(3)))
    };
    assert_eq!(run(false), (true, true), "heard, and its reports reach its side");
    assert_eq!(run(true), (false, false), "silent: not heard, reports kept to itself");
}

/// A test commander (lot P8.1): every 10 s sends its first unit somewhere that depends on what
/// its side sees, and once tries to order an enemy unit.
#[derive(serde::Serialize, serde::Deserialize)]
struct TestCommander { side: u8, calls: u64 }

impl ai::Commander for TestCommander {
    fn side(&self) -> u8 { self.side }
    fn think(&mut self, view: &ai::SideView) -> ai::Thought {
        let mut th = ai::Thought::default();
        self.calls += 1;
        if self.calls % 10 == 1 {
            let own = view.own();
            let n = view.contacts().len() as f64;
            if let Some(u) = own.first() {
                th.orders.push(Command::Goto { unit: u.id, lat: u.lat + 0.001 * (1.0 + n), lon: u.lon, speed: 5.0 });
                th.decisions.push((ai::Level::Operational, format!("{} part vers le nord ({n} contacts)", u.id.0)));
            }
            if self.calls == 1 { th.orders.push(Command::Stop { unit: UnitId(1000 + u32::from(1 - self.side)) }); }
        }
        th
    }
    fn save(&self) -> Vec<u8> { bincode::serialize(self).unwrap() }
}

fn test_factory(side: u8, st: &[u8]) -> Result<Box<dyn ai::Commander>, String> {
    let c: TestCommander = bincode::deserialize(st).map_err(|e| e.to_string())?;
    assert_eq!(c.side, side);
    Ok(Box::new(c))
}

#[test]
fn ai_commander_orders_are_deterministic_saved_and_replayed() {
    ai::install(test_factory);
    let end = 100 * 120;
    let make = || { let mut e = world(40, 3); e.attach_commander(Box::new(TestCommander { side: 1, calls: 0 })); e };
    let initial = make().snapshot();
    let mut a = make();
    a.run_until(Tick(end));
    // The orders went through (not journaled), the order to an enemy unit was lost, decisions logged.
    assert!(a.journal().is_empty());
    assert_eq!(a.ai_orders_lost(), 1);
    // (Without the crews' air tactics of point 7.2, logged at the tactical level for every side.)
    let ops: Vec<&ai::Decision> = a.decisions().iter().filter(|d| d.level != ai::Level::Tactical).collect();
    assert_eq!(ops.len(), 12);
    assert_eq!(ops[0].tick, Tick(75));
    assert!(a.stats().orders_applied >= 12);
    assert_eq!(a.ai_sides(), vec![1]);

    let mut b = make();
    b.run_until(Tick(100 * 47 + 33));
    let bytes = b.snapshot().to_bytes();
    let mut b = Engine::from_snapshot(&Snapshot::from_bytes(&bytes).unwrap()).unwrap();
    b.set_land(test_land());
    b.run_until(Tick(end));
    let c = Engine::replay(&initial, a.journal(), Tick(end), &a.land(), None).unwrap();
    assert_eq!(a.fingerprint(), b.fingerprint());
    assert_eq!(a.fingerprint(), c.fingerprint());
    assert_eq!(a.decisions(), c.decisions());
    // The commander's orders change the world.
    let mut d = world(40, 3);
    d.run_until(Tick(end));
    assert_ne!(d.fingerprint(), a.fingerprint());
}

// ---- Missions and objectives (lot P8.2) ----

use super::missions::{MissionKind, MissionState, Objective, ObjectiveKind, Status, Zone};

fn zone(lat: f64, lon: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: lon * DEG, radius: km * 1000.0 } }

#[test]
fn an_air_patrol_flies_its_racetrack_goes_home_at_bingo_and_comes_back() {
    let mut e = world(4, 9);
    let id = UnitId(1003);
    let z = zone(54.6, 14.9, 40.0);
    e.define_mission(1 << 24 | 1, 1, "CAP nord", MissionKind::AirPatrol { zone: z, alt: 6000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: id, mission: 1 << 24 | 1 });
    let (mut inside, mut wps, mut grounded, mut back) = (false, std::collections::BTreeSet::new(), false, false);
    for _ in 0..(3 * 3600) {
        e.run_until(Tick(e.tick().0 + 100));
        let u = e.unit(id).unwrap();
        assert!(u.alive, "{u:?}");
        if let Some(l) = e.missions()[&(1 << 24 | 1)].legs.get(&id) && l.stage == 1 { inside = true; wps.insert(l.wp); }
        if matches!(u.task, Task::Grounded { .. }) { grounded = true; }
        if grounded && !matches!(u.task, Task::Grounded { .. }) && z.contains(u.lat, u.lon) { back = true; break; }
    }
    assert!(inside && wps.len() == 2 && grounded && back, "{inside} {wps:?} {grounded} {back}");
    assert_eq!(e.missions()[&(1 << 24 | 1)].state, MissionState::Active);
    assert_eq!(e.mission_of(id), Some(1 << 24 | 1));
    // Orders to join a mission of the other side are refused.
    e.define_mission(1, 0, "bleue", MissionKind::Recon { zone: z }).unwrap();
    let before = e.stats().orders_rejected;
    e.submit(Command::AssignMission { unit: id, mission: 1 });
    e.step(); e.step();
    assert_eq!(e.stats().orders_rejected, before + 1);
}

/// Registry 48.4: the zone and altitude of a patrol under way are moved by a journaled order; the
/// aircraft on station heads for the new zone and takes the new altitude.
#[test]
fn a_patrol_zone_moved_under_way_takes_its_aircraft_there() {
    let mut e = world(4, 9);
    let id = UnitId(1003);
    let mid = 1 << 24 | 1;
    let z = zone(54.6, 14.9, 40.0);
    e.define_mission(mid, 1, "CAP", MissionKind::AirPatrol { zone: z, alt: 6000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: id, mission: mid });
    let mut on_station = false;
    for _ in 0..3600 {
        e.run_until(Tick(e.tick().0 + 100));
        if e.missions()[&mid].legs.get(&id).is_some_and(|l| l.stage == 1) { on_station = true; break; }
    }
    assert!(on_station);
    let n = zone(54.0, 14.2, 20.0);
    e.submit(Command::SetMissionArea { id: mid, side: 1, lat: Some(n.lat), lon: Some(n.lon), radius: Some(n.radius), alt: Some(8000.0) });
    e.run_until(Tick(e.tick().0 + 200));
    assert_eq!(e.missions()[&mid].kind, MissionKind::AirPatrol { zone: n, alt: 8000.0 });
    assert!(e.journal().iter().any(|j| matches!(j.command, Command::SetMissionArea { id: x, .. } if x == mid)));
    let u = e.unit(id).unwrap();
    assert_eq!(u.cmd_alt, 8000.0);
    assert!(matches!(u.task, Task::Goto { lat, lon, .. } if lat == n.lat && lon == n.lon), "{:?}", u.task);
    let mut arrived = false;
    for _ in 0..3600 {
        e.run_until(Tick(e.tick().0 + 100));
        let u = e.unit(id).unwrap();
        if n.contains(u.lat, u.lon) && e.missions()[&mid].legs.get(&id).is_some_and(|l| l.stage == 1) { arrived = true; break; }
        if u.task == Task::ReturnToBase || matches!(u.task, Task::Grounded { .. }) { break; }
    }
    assert!(arrived, "{:?}", e.unit(id));
    // Only the radius: kept centre; only the altitude.
    assert!(e.exec(e.tick(), Command::SetMissionArea { id: mid, side: 1, lat: None, lon: None, radius: Some(30_000.0), alt: None }));
    assert!(e.exec(e.tick(), Command::SetMissionArea { id: mid, side: 1, lat: None, lon: None, radius: None, alt: Some(7000.0) }));
    assert_eq!(e.missions()[&mid].kind, MissionKind::AirPatrol { zone: Zone { radius: 30_000.0, ..n }, alt: 7000.0 });
}

/// Registry 48.4: the zone of another side's mission, out-of-bounds values, half a centre, a
/// kind without a zone and an ended mission are refused.
#[test]
fn a_mission_area_change_is_refused_out_of_its_rules() {
    let mut e = world(4, 9);
    let z = zone(54.6, 14.9, 40.0);
    e.define_mission(1 << 24 | 1, 1, "CAP", MissionKind::AirPatrol { zone: z, alt: 6000.0 }).unwrap();
    e.define_mission(1, 0, "bleue", MissionKind::AirPatrol { zone: z, alt: 6000.0 }).unwrap();
    e.define_mission(1 << 24 | 2, 1, "ESC", MissionKind::Escort { lead: 1 << 24 | 1 }).unwrap();
    e.define_mission(1 << 24 | 3, 1, "REC", MissionKind::Recon { zone: z }).unwrap();
    let area = |id: u32, side: u8, radius: Option<f64>, alt: Option<f64>| Command::SetMissionArea { id, side, lat: Some(54.0 * DEG), lon: Some(14.0 * DEG), radius, alt };
    // The other side's mission, ordered by side 1 (the player) or claimed by the wrong side.
    assert!(!e.exec(e.tick(), area(1, 1, None, None)));
    assert!(!e.exec(e.tick(), area(1 << 24 | 1, 0, None, None)));
    for (r, a) in [(Some(500.0), None), (Some(600_000.0), None), (Some(f64::NAN), None), (None, Some(10.0)), (None, Some(25_000.0))] {
        assert!(!e.exec(e.tick(), area(1 << 24 | 1, 1, r, a)), "{r:?} {a:?}");
    }
    assert!(!e.exec(e.tick(), Command::SetMissionArea { id: 1 << 24 | 1, side: 1, lat: Some(54.0 * DEG), lon: None, radius: None, alt: None }));
    assert!(!e.exec(e.tick(), Command::SetMissionArea { id: 1 << 24 | 1, side: 1, lat: None, lon: None, radius: None, alt: None }));
    assert!(!e.exec(e.tick(), area(1 << 24 | 2, 1, None, None)));
    assert!(!e.exec(e.tick(), Command::SetMissionArea { id: 1 << 24 | 3, side: 1, lat: None, lon: None, radius: None, alt: Some(5000.0) }));
    assert_eq!(e.missions()[&1].kind, MissionKind::AirPatrol { zone: z, alt: 6000.0 });
    assert_eq!(e.missions()[&(1 << 24 | 1)].kind, MissionKind::AirPatrol { zone: z, alt: 6000.0 });
    // A recon takes a new zone (no altitude), then refuses once cancelled.
    assert!(e.exec(e.tick(), area(1 << 24 | 3, 1, Some(5000.0), None)));
    assert!(e.cancel_mission(1 << 24 | 3));
    assert!(!e.exec(e.tick(), area(1 << 24 | 3, 1, Some(6000.0), None)));
}

#[test]
fn the_player_defines_and_cancels_a_mission_by_orders() {
    let mut e = world(4, 9);
    let z = zone(54.6, 14.9, 40.0);
    // The test world's aircraft are on side 1.
    let id = e.next_mission_id(1);
    e.submit(Command::DefineMission { id, side: 1, kind: MissionKind::AirPatrol { zone: z, alt: 6000.0 } });
    // An id outside the side's range is refused.
    e.submit(Command::DefineMission { id: 99, side: 1, kind: MissionKind::Recon { zone: z } });
    e.run_until(Tick(10));
    assert_eq!(e.missions()[&id].name, format!("CAP-{}", id & 0xff_ffff));
    assert!(!e.missions().contains_key(&99));
    // One of its aircraft joins it, then the mission is cancelled: the aircraft leaves it.
    let plane = e.units().into_iter().find(|u| u.side == 1 && matches!(u.motion, Motion::Air(_))).expect("an aircraft").id;
    e.submit(Command::AssignMission { unit: plane, mission: id });
    e.run_until(Tick(200));
    assert_eq!(e.mission_of(plane), Some(id));
    e.submit(Command::CancelMission { id });
    e.run_until(Tick(300));
    assert_eq!(e.missions()[&id].state, MissionState::Cancelled);
    assert_eq!(e.mission_of(plane), None);
    // The orders are journaled: a replay from the start rebuilds the same missions.
    assert!(e.journal().iter().any(|j| matches!(j.command, Command::DefineMission { .. })));
}

#[test]
fn rules_by_level_keep_unit_settings_unless_overwritten() {
    use crate::engine::weapons::Level;
    let mut e = world(8, 9);
    let z = zone(54.6, 14.9, 40.0);
    let id = e.next_mission_id(1);
    e.submit(Command::DefineMission { id, side: 1, kind: MissionKind::AirPatrol { zone: z, alt: 6000.0 } });
    e.run_until(Tick(10));
    let planes: Vec<UnitId> = e.units().into_iter().filter(|u| u.side == 1 && matches!(u.motion, Motion::Air(_))).map(|u| u.id).collect();
    let (a, b) = (planes[0], planes[1]);
    for &p in &planes { e.submit(Command::AssignMission { unit: p, mission: id }); }
    // One aircraft set one by one.
    e.submit(Command::SetRoe { unit: b, level: RoeLevel::Hold });
    e.submit(Command::SetLevelRoe { level: Level::Mission(id), roe: Some(RoeLevel::Free), overwrite: false });
    e.run_until(Tick(100));
    assert_eq!((e.roe(a), e.roe_origin(a)), (Some(RoeLevel::Free), Some(Level::Mission(id))));
    assert_eq!((e.roe(b), e.roe_origin(b)), (Some(RoeLevel::Hold), Some(Level::Unit)), "kept without overwrite");
    // Overwrite: the unit setting goes, the mission's rules apply.
    e.submit(Command::SetLevelRoe { level: Level::Mission(id), roe: Some(RoeLevel::Tight), overwrite: true });
    e.run_until(Tick(200));
    assert_eq!((e.roe(b), e.roe_origin(b)), (Some(RoeLevel::Tight), Some(Level::Mission(id))));
    // Kept in a save and replayed alike.
    let back = Engine::from_snapshot(&crate::engine::save::Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.roe(b), Some(RoeLevel::Tight));
    assert_eq!(back.fingerprint(), e.fingerprint());
    // Leaving the mission: back to the side's rules; a unit's own rules can be dropped.
    e.submit(Command::LeaveMission { unit: a });
    e.submit(Command::SetRoe { unit: b, level: RoeLevel::Free });
    e.submit(Command::ClearRoe { unit: b });
    e.run_until(Tick(300));
    assert_eq!(e.roe_origin(a), Some(Level::Side(1)));
    assert_eq!(e.roe_origin(b), Some(Level::Mission(id)));
    // Taking the mission level off: its units follow the side again.
    e.submit(Command::SetLevelRoe { level: Level::Mission(id), roe: None, overwrite: false });
    e.run_until(Tick(400));
    assert_eq!(e.roe_origin(b), Some(Level::Side(1)));
}

#[test]
fn a_strike_closes_fires_what_it_carries_and_ends() {
    let mut e = Engine::new(4);
    let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 100_000.0, 1.0));
    let w = e.add_weapon_model(WeaponModel { name: "ssm".into(), kind: WeaponKind::Missile, range_min: [0.0; 4], range_max: [0.0, 30_000.0, 0.0, 0.0], speed: 300.0,
        explosive: 100.0, pok: [0.0; 4], needs_channel: false, kin: Some(ssm_kin()), profile: SKIM, stage: None, seeker: Some(Seeker { kind: SeekerKind::ActiveRadar, range: 20_000.0, half_fov: 45.0 * DEG }), lethal_radius: 10.0, decoy: None,
        cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 500.0, rcs: 0.1 });
    e.spawn(mover(1, 0, 55.0, 18.0, 0.0, 0.0, 12.0)).unwrap();
    e.spawn(mover(2, 1, 55.45, 18.0, 0.0, 90.0, 3.0)).unwrap();
    e.set_damage_points(UnitId(2), 300.0).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 2, 0, 5, 5)], stores: vec![], channels: 0 }).unwrap();
    e.add_objective(Objective { id: 1, side: 0, name: "couler le navire".into(), kind: ObjectiveKind::Destroy { zone: zone(55.45, 18.0, 20.0), platforms: vec![] }, value: 10.0, phase: 1 }).unwrap();
    e.add_objective(Objective { id: 2, side: 0, name: "tenir".into(), kind: ObjectiveKind::Endure { until: Tick(100 * 7200) }, value: 1.0, phase: 2 }).unwrap();
    e.define_mission(5, 0, "Frappe", MissionKind::Strike { zone: zone(55.45, 18.0, 15.0), domains: SURFACE, alt: 0.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 5 });
    assert_eq!(e.objective_status(&e.objectives()[0].clone()), Status::Pending);
    // Registry 26.79: the one missile that strikes floods the ship, which sinks within two hours.
    // The anti-ship missile is offensive (no air reach), so the self-defence reserve never
    // holds it back: the strike fires one missile at a time (fire-observe-fire) and, the ship
    // still afloat while it floods, looses the second too, spending what it carries, then ends.
    e.run_until(Tick(100 * 3 * 3600));
    assert!(!e.unit(UnitId(2)).unwrap().alive, "target sunk");
    assert_eq!(e.rounds_for(UnitId(1), SURFACE), 0);
    assert_eq!(e.missions()[&5].state, MissionState::Done);
    assert_eq!(e.mission_of(UnitId(1)), None);
    assert_eq!(e.objective_status(&e.objectives()[0].clone()), Status::Achieved);
    assert_eq!(e.phase(0), 2);
    // Missions and objectives are saved.
    let snap = Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
    let r = Engine::from_snapshot(&snap).unwrap();
    assert_eq!(r.fingerprint(), e.fingerprint());
}

#[test]
fn a_ground_attack_drives_to_its_zone_and_a_lost_mission_fails() {
    let mut e = world(8, 2);
    let tanks = [UnitId(1001), UnitId(1005)];
    let start = e.unit(tanks[0]).unwrap();
    let z = Zone { lat: start.lat + 3000.0 / crate::math::R_EARTH, lon: start.lon, radius: 1500.0 };
    e.define_mission(1 << 24 | 7, 1, "Attaque", MissionKind::GroundAttack { zone: z }).unwrap();
    for t in tanks { e.submit(Command::AssignMission { unit: t, mission: 1 << 24 | 7 }); }
    e.run_until(Tick(100 * 3600));
    assert_eq!(e.missions()[&(1 << 24 | 7)].state, MissionState::Done, "{:?}", e.missions()[&(1 << 24 | 7)]);
    // A recon whose only unit is lost fails.
    e.define_mission(1 << 24 | 8, 1, "Reco", MissionKind::Recon { zone: z }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1001), mission: 1 << 24 | 8 });
    e.step(); e.step();
    let ent = e.index[&UnitId(1001)];
    e.world.get_mut::<Unit>(ent).unwrap().alive = false;
    e.run_until(Tick(e.tick().0 + 200));
    assert_eq!(e.missions()[&(1 << 24 | 8)].state, MissionState::Failed, "{:?} {:?}", e.missions()[&(1 << 24 | 8)], e.unit(UnitId(1001)));
}

// ---- Tactical reflexes (lot P8.4) ----

/// A fighter (flight model) 83 km north, flying south at 9 000 m; an AMRAAM fired at it.
fn evasion(reflexes: bool) -> (Engine, bool) {
    let mut e = Engine::new(33);
    let fighter = e.add_air_model(crate::flight::test_fighter());
    let wi = e.add_weapon_model(amraam_with(Some(ACTIVE)));
    e.spawn(mover(1, 0, 55.0, 18.0, 10_000.0, 0.0, 250.0)).unwrap();
    e.spawn(UnitSpec { id: UnitId(2), side: 1, platform: 0, lat: 55.75 * DEG, lon: 18.0 * DEG, alt: 9000.0, hdg: crate::math::PI, max_speed: 600.0,
                       motion: Motion::Air(fighter), spd: 250.0, fuel: 3000.0, home: None }).unwrap();
    e.submit(Command::SetAltitude { unit: UnitId(2), alt: 9000.0 });
    // The last-ditch evasion alone: the earlier notch of point 7.2 would spend the missile first.
    e.submit(Command::SetAirTactic { side: 1, unit: None, tactic: airtactics::NOTCH as u8, on: Some(false) });
    e.set_reflexes(1, reflexes);
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(wi, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
    let mut evaded = false;
    for _ in 0..(100 * 120) {
        e.step();
        if matches!(e.unit(UnitId(2)).unwrap().task, Task::Evade { .. }) { evaded = true; }
    }
    (e, evaded)
}

/// Lot M13 (point 3.4): a fighter sent to a point takes its transit up again after an evasion.
#[test]
fn a_fighter_sent_to_a_point_resumes_its_transit_after_an_evasion() {
    let mut e = Engine::new(33);
    let fighter = e.add_air_model(crate::flight::test_fighter());
    let wi = e.add_weapon_model(amraam_with(Some(ACTIVE)));
    e.spawn(mover(1, 0, 55.0, 18.0, 10_000.0, 0.0, 250.0)).unwrap();
    e.spawn(UnitSpec { id: UnitId(2), side: 1, platform: 0, lat: 55.75 * DEG, lon: 18.0 * DEG, alt: 9000.0, hdg: crate::math::PI, max_speed: 600.0,
                       motion: Motion::Air(fighter), spd: 250.0, fuel: 3000.0, home: None }).unwrap();
    // Sent 300 km west.
    let (glat, glon) = (55.75 * DEG, 13.0 * DEG);
    e.submit(Command::Goto { unit: UnitId(2), lat: glat, lon: glon, speed: 250.0 });
    e.set_reflexes(1, true);
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(wi, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
    let mut evaded = false;
    for _ in 0..(100 * 120) {
        e.step();
        if matches!(e.unit(UnitId(2)).unwrap().task, Task::Evade { .. }) { evaded = true; }
    }
    assert!(evaded, "the fighter evades");
    e.run_until(Tick(e.tick().0 + 100 * 60));
    let u = e.unit(UnitId(2)).unwrap();
    assert!(matches!(u.task, Task::Goto { .. }), "transit taken up again: {:?}", u.task);
    // Heading west again, towards the point.
    let (_, brg) = crate::engine::motion::distance_bearing(u.lat, u.lon, glat, glon);
    assert!(crate::math::wrap_pi(u.hdg - brg).abs() < 30.0 * DEG, "towards the point: hdg {} brg {}", u.hdg / DEG, brg / DEG);
}

#[test]
fn a_fighter_beams_and_dives_away_from_a_radar_missile() {
    let miss = |e: &Engine| e.engagements().iter().find_map(|x| match x { Event::Arrival { miss, .. } => Some(*miss), _ => None });
    let (still, ev0) = evasion(false);
    let (dodger, ev1) = evasion(true);
    assert!(!ev0 && ev1);
    // Fired from 83 km: it reaches a target coming on; beamed, it runs out of energy.
    assert!(miss(&still).is_some_and(|m| m < 20.0), "{:?}", still.engagements());
    assert!(miss(&dodger).is_none() && dodger.engagements().iter().any(|x| matches!(x, Event::Lost { why: Loss::Spent, .. })), "{:?}", dodger.engagements());
    let u = dodger.unit(UnitId(2)).unwrap();
    assert!(u.alt < 8000.0, "dived: {u:?}");
}

// ---- Realism of the networks (lot P9.9) ----

/// The same world as `ordered`, with the networks off: no network, orders without delay, and
/// the setting survives a save; simplified: networks still built, but recomputed every 30 s.
#[test]
fn network_modes_off_and_simplified() {
    use super::comms::NetMode;
    let build = |m: NetMode| {
        let mut e = Engine::new(75);
        let voice = e.add_comm_model(comm(CommRole::Voice, 1, 185_000.0, 1, 2));
        e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
        e.spawn(mover(2, 0, 55.18, 20.0, 0.0, 0.0, 0.0)).unwrap();
        e.fit_comms(UnitId(1), vec![fit(voice)]).unwrap();
        e.fit_comms(UnitId(2), vec![fit(voice)]).unwrap();
        e.set_command_post(0, UnitId(1));
        e.set_order_delays(OrderDelays::Simplified);
        e.set_net_mode(m);
        e
    };
    let mut off = build(NetMode::Off);
    off.run_until(Tick(100 * 10));
    off.submit(Command::SetSpeed { unit: UnitId(2), speed: 5.0 });
    off.run_until(Tick(100 * 120));
    assert!(off.comms().networked.is_empty() && off.comms().nets.is_empty());
    assert_eq!(applied_at(&off, 2), Some(10.01), "no delay without networks");
    let back = Engine::from_snapshot(&Snapshot::from_bytes(&off.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.net_mode(), NetMode::Off);
    assert_eq!(back.fingerprint(), off.fingerprint());
    let full = build(NetMode::Full);
    assert_ne!(full.fingerprint(), build(NetMode::Off).fingerprint(), "the mode is part of the state");

    let mut simple = build(NetMode::Simplified);
    simple.run_until(Tick(100 * 12));
    assert_eq!(simple.comms().nets[&0].root, Some(UnitId(1)));
    let first = simple.comms().computed;
    simple.run_until(Tick(100 * 29));
    assert_eq!(simple.comms().computed, first, "not recomputed before 30 s");
    simple.run_until(Tick(100 * 31));
    assert_ne!(simple.comms().computed, first);
}

// ---- Rules by domain of contact (lot P9.5) ----

#[test]
fn rules_by_domain_of_the_contact() {
    use crate::engine::weapons::Level;
    let build = || {
        let mut e = Engine::new(4);
        let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 100_000.0, 1.0));
        let w = e.add_weapon_model(WeaponModel { name: "ssm".into(), kind: WeaponKind::Missile, range_min: [0.0; 4], range_max: [0.0, 30_000.0, 0.0, 0.0], speed: 300.0,
            explosive: 100.0, pok: [0.0; 4], needs_channel: false, kin: Some(ssm_kin()), profile: SKIM, stage: None, seeker: Some(Seeker { kind: SeekerKind::ActiveRadar, range: 20_000.0, half_fov: 45.0 * DEG }), lethal_radius: 10.0, decoy: None,
            cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 500.0, rcs: 0.1 });
        e.spawn(mover(1, 0, 55.0, 18.0, 0.0, 0.0, 0.0)).unwrap();
        e.spawn(mover(2, 1, 55.2, 18.0, 0.0, 90.0, 0.0)).unwrap();
        e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
        e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 2, 0, 5, 5)], stores: vec![], channels: 0 }).unwrap();
        e
    };
    // Tight for the side; free against aircraft only: the ship is not engaged.
    let mut e = build();
    e.submit(Command::SetDomainRoe { level: Level::Side(0), unit: UnitId(0), domain: AIR, roe: Some(RoeLevel::Free) });
    e.run_until(Tick(100 * 600));
    assert_eq!(e.rounds_for(UnitId(1), SURFACE), 2, "nothing fired at a ship");
    assert_eq!(e.roe_against(UnitId(1), AIR), Some(RoeLevel::Free));
    assert_eq!(e.roe_against(UnitId(1), SURFACE), Some(RoeLevel::Tight));
    // Free against surface contacts for this unit: it fires.
    e.submit(Command::SetDomainRoe { level: Level::Unit, unit: UnitId(1), domain: SURFACE, roe: Some(RoeLevel::Free) });
    e.run_until(Tick(100 * 900));
    assert!(e.rounds_for(UnitId(1), SURFACE) < 2, "fired at the ship");
    // The unit's general rules come after its domain setting, before the side's domain setting.
    e.submit(Command::SetRoe { unit: UnitId(1), level: RoeLevel::Hold });
    e.run_until(Tick(100 * 901));
    assert_eq!(e.roe_against(UnitId(1), SURFACE), Some(RoeLevel::Free));
    assert_eq!(e.roe_against(UnitId(1), AIR), Some(RoeLevel::Hold));
    // Saved and read back alike; inherit again.
    let back = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.fingerprint(), e.fingerprint());
    assert_eq!(back.roe_against(UnitId(1), SURFACE), Some(RoeLevel::Free));
    e.submit(Command::SetDomainRoe { level: Level::Unit, unit: UnitId(1), domain: SURFACE, roe: None });
    e.run_until(Tick(100 * 902));
    assert!(e.domain_roe().units.is_empty());
    assert_eq!(e.roe_against(UnitId(1), SURFACE), Some(RoeLevel::Hold));
}

#[test]
fn emission_postures_by_level() {
    use crate::engine::weapons::Level;
    use crate::engine::sense::Emcon;
    let mut e = Engine::new(4);
    let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 100_000.0, 1.0));
    for i in 1..=3 {
        e.spawn(mover(i, 0, 55.0 + 0.01 * i as f64, 18.0, 0.0, 0.0, 0.0)).unwrap();
        e.fit_sensors(UnitId(i), vec![Fit { model: radar, on: true }]).unwrap();
    }
    let z = zone(55.0, 18.0, 20.0);
    e.define_mission(1, 0, "recce", MissionKind::Recon { zone: z }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 1 });
    e.submit(Command::SetLevelEmcon { level: Level::Mission(1), emcon: Some(Emcon::Silent) });
    e.run_until(Tick(100));
    assert_eq!(e.emcon(UnitId(1)), Emcon::Silent);
    assert_eq!(e.emcon(UnitId(2)), Emcon::Radars);
    assert_eq!(e.emcon_wanted(UnitId(1)), Some((Level::Mission(1), Emcon::Silent)));
    // A unit that joins the mission later takes its posture.
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 1 });
    e.run_until(Tick(200));
    assert_eq!(e.emcon(UnitId(2)), Emcon::Silent);
    // The side's posture reaches every unit; the mission's stays the nearer level for its units.
    e.submit(Command::SetLevelEmcon { level: Level::Side(0), emcon: Some(Emcon::Radars) });
    e.run_until(Tick(300));
    assert_eq!(e.emcon(UnitId(3)), Emcon::Radars);
    assert_eq!(e.emcon_wanted(UnitId(3)), Some((Level::Side(0), Emcon::Radars)));
    assert_eq!(e.emcon_wanted(UnitId(1)), Some((Level::Mission(1), Emcon::Silent)));
    // Saved and read back alike; a side cannot drop its posture, a mission can.
    let back = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.fingerprint(), e.fingerprint());
    assert_eq!(back.level_emcon(), e.level_emcon());
    let before = e.stats().orders_rejected;
    e.submit(Command::SetLevelEmcon { level: Level::Side(0), emcon: None });
    e.submit(Command::SetLevelEmcon { level: Level::Mission(1), emcon: None });
    e.run_until(Tick(400));
    assert_eq!(e.stats().orders_rejected, before + 1);
    assert!(e.level_emcon().missions.is_empty());
}

#[test]
fn the_player_defines_and_removes_objectives() {
    use crate::engine::missions::{ObjectiveKind, PlayerObjective, Objective};
    let mut e = Engine::new(4);
    e.spawn(mover(1, 0, 55.0, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.add_objective(Objective { id: 7, side: 0, name: "scenario".into(), kind: ObjectiveKind::Endure { until: Tick(1) }, value: 10.0, phase: 0 }).unwrap();
    let id = e.next_objective_id(0);
    let z = zone(55.0, 18.0, 5.0);
    e.submit(Command::DefineObjective { id, side: 0, kind: PlayerObjective::Hold { zone: z }, value: 50.0, phase: 0 });
    e.submit(Command::DefineObjective { id: id + 1, side: 0, kind: PlayerObjective::Protect { unit: UnitId(1) }, value: 20.0, phase: 0 });
    // Wrong side range, unit of another side, scenario objective: refused.
    e.submit(Command::DefineObjective { id: 5, side: 0, kind: PlayerObjective::Take { zone: z }, value: 1.0, phase: 0 });
    e.run_until(Tick(100));
    assert_eq!(e.objectives().len(), 3);
    let o = e.objectives().iter().find(|o| o.id == id).unwrap();
    assert!(o.name.starts_with("HOLD-") && matches!(o.kind, ObjectiveKind::Hold { .. }));
    assert_eq!(e.next_objective_id(0), id + 2);
    let back = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.fingerprint(), e.fingerprint());
    assert_eq!(back.objectives().len(), 3);
    let before = e.stats().orders_rejected;
    e.submit(Command::RemoveObjective { id });
    e.submit(Command::RemoveObjective { id: 7 });
    e.run_until(Tick(200));
    assert_eq!(e.stats().orders_rejected, before + 1);
    assert_eq!(e.objectives().len(), 2);
}

/// Precomputed transmission-loss tables (decision of P, 21/11/2026): a table loaded from a file
/// gives exactly the loss computed on demand, and a file is refused with other ocean data.
#[test]
fn precomputed_sonar_tables_match_on_demand() {
    use super::sense::Acoustics;
    struct Other;
    impl crate::acoustic::OceanEnv for Other {
        fn profile(&self, _: f64, _: f64, _: u32) -> Vec<(f64, f64)> { vec![(0.0, 1450.0), (100.0, 1450.0)] }
        fn identity(&self) -> u64 { 2 }
    }
    let iso = std::sync::Arc::new(crate::acoustic::Isovelocity);
    let (lat, lon) = (57.0 * DEG, 20.0 * DEG);
    let lazy = Acoustics::new(iso.clone());
    let want: Vec<f64> = (1..30).map(|k| lazy.tl(lat, lon, 7, 40.0, 60.0, 1, 3.0, k as f64 * 1700.0)).collect();
    let build = Acoustics::new(iso.clone());
    let keys: Vec<_> = (0..3).map(|level| build.key(lat, lon, 7, 40.0, 60.0, level)).collect();
    assert_eq!(build.precompute(&keys), 3);
    assert_eq!(build.precompute(&keys), 0);
    let file = build.export();
    let loaded = Acoustics::new(iso);
    assert_eq!(loaded.import(&file), Ok(3));
    let got: Vec<f64> = (1..30).map(|k| loaded.tl(lat, lon, 7, 40.0, 60.0, 1, 3.0, k as f64 * 1700.0)).collect();
    assert_eq!(got, want);
    // Sea state 3 is a stored level: one table read, none computed.
    assert_eq!(loaded.tables(), 3);
    // Tables are named by their profile: other ocean data with the same water reuses them.
    let other = Acoustics::new(std::sync::Arc::new(Other));
    assert_eq!(other.import(&file), Ok(3));
    assert_eq!(other.tl(lat, lon, 7, 40.0, 60.0, 1, 3.0, 5100.0), want[2]);
    let mut bad = file.clone();
    bad.truncate(20);
    assert!(other.import(&bad).is_err());
    // Delta coding is lossless.
    let q: Vec<u8> = vec![12, 13, 13, 250, 3, 0, 255];
    assert_eq!(storm_core_delta_roundtrip(&q), q);
}

fn storm_core_delta_roundtrip(q: &[u8]) -> Vec<u8> { crate::acoustic::delta_decode(&crate::acoustic::delta_encode(q)) }

#[test]
fn a_patrolling_fighter_takes_up_its_patrol_again_after_an_evasion() {
    // Same duel, the fighter on a standing patrol: once the missile is gone, it patrols again
    // instead of flying straight on (lot P10.43).
    let mut e = Engine::new(33);
    let fighter = e.add_air_model(crate::flight::test_fighter());
    let wi = e.add_weapon_model(amraam_with(Some(ACTIVE)));
    e.spawn(mover(1, 0, 55.0, 18.0, 10_000.0, 0.0, 250.0)).unwrap();
    e.spawn(UnitSpec { id: UnitId(2), side: 1, platform: 0, lat: 55.75 * DEG, lon: 18.0 * DEG, alt: 9000.0, hdg: crate::math::PI, max_speed: 600.0,
                       motion: Motion::Air(fighter), spd: 250.0, fuel: 3000.0, home: None }).unwrap();
    let route = e.add_route(vec![(55.75 * DEG, 18.0 * DEG), (55.75 * DEG, 18.5 * DEG)]);
    e.submit(Command::Patrol { unit: UnitId(2), route, speed: 250.0, alt: 9000.0 });
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(wi, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
    let mut evaded = false;
    for _ in 0..(100 * 240) {
        e.step();
        if matches!(e.unit(UnitId(2)).unwrap().task, Task::Evade { .. }) { evaded = true; }
    }
    let u = e.unit(UnitId(2)).unwrap();
    assert!(evaded && matches!(u.task, Task::Patrol { .. }), "{u:?}");
}

#[test]
fn a_patrolling_fighter_ordered_home_goes_home_again_after_an_evasion() {
    // Same duel, the fighter ordered home: once the missile is gone, it goes home again, neither
    // idle nor back on its patrol (TA-06, 28/12/2026).
    let mut e = Engine::new(33);
    let fighter = e.add_air_model(crate::flight::test_fighter());
    let wi = e.add_weapon_model(amraam_with(Some(ACTIVE)));
    e.spawn(mover(1, 0, 55.0, 18.0, 10_000.0, 0.0, 250.0)).unwrap();
    e.spawn(UnitSpec { id: UnitId(2), side: 1, platform: 0, lat: 55.75 * DEG, lon: 18.0 * DEG, alt: 9000.0, hdg: crate::math::PI, max_speed: 600.0,
                       motion: Motion::Air(fighter), spd: 250.0, fuel: 3000.0, home: Some((58.0 * DEG, 18.0 * DEG, 0.0)) }).unwrap();
    let route = e.add_route(vec![(55.75 * DEG, 18.0 * DEG), (55.75 * DEG, 18.5 * DEG)]);
    e.submit(Command::Patrol { unit: UnitId(2), route, speed: 250.0, alt: 9000.0 });
    e.step();
    e.submit(Command::ReturnToBase { unit: UnitId(2) });
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(wi, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
    let mut evaded = false;
    for _ in 0..(100 * 240) {
        e.step();
        if matches!(e.unit(UnitId(2)).unwrap().task, Task::Evade { .. }) { evaded = true; }
    }
    let u = e.unit(UnitId(2)).unwrap();
    assert!(evaded && u.task == Task::ReturnToBase, "{u:?}");
}

// ---- Indirect fire (lot P10.64) ----

#[test]
fn a_lob_reaches_the_published_range_at_45_degrees() {
    use super::weapons::lob;
    let (theta, tof, apex) = lob(30_000.0, 30_000.0);
    assert!((theta - std::f64::consts::FRAC_PI_4).abs() < 1e-9);
    // v = sqrt(g Rmax) = 542 m/s: 78 s, apex 7.5 km.
    assert!((tof - 78.2).abs() < 0.5, "{tof}");
    assert!((apex - 7_500.0).abs() < 10.0, "{apex}");
    // Half the range: low angle 15°, shorter and flatter.
    let (t2, f2, a2) = lob(15_000.0, 30_000.0);
    assert!((t2 - 15.0 * DEG).abs() < 1e-9 && f2 < tof && a2 < apex);
}

#[test]
fn a_howitzer_salvo_lands_around_its_aim_and_spares_armour_farther_out() {
    let mut e = ground_pair(0.5, false);
    // A battery 20 km south of the pair, firing six unguided 155 mm shells (10 kg TNT, CEP 0.64 % of the range).
    let w = e.add_weapon_model(WeaponModel { name: "test howitzer".into(), kind: WeaponKind::Indirect, range_min: [0.0; 4],
        range_max: [0.0, 0.0, 30_000.0, 0.0], speed: 900.0, explosive: 10.0, pok: [0.0; 4], needs_channel: false, kin: None,
        profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None,
        lethal_radius: super::weapons::lethal_radius(10.0), decoy: None, cep: [0.0, 0.0064], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.02 });
    let tank = e.unit(UnitId(1)).unwrap().motion;
    e.spawn(UnitSpec { id: UnitId(3), side: 0, platform: 0, lat: (55.0 - 20.0 / 111.2) * DEG, lon: 20.0 * DEG, alt: 0.0, hdg: 0.0,
        max_speed: 15.0, motion: tank, spd: 0.0, fuel: 1000.0, home: None }).unwrap();
    // A soft target (no vehicle record) at the aim point, next to the red tank.
    e.spawn(UnitSpec { id: UnitId(4), side: 1, platform: 0, lat: (55.0 + 0.5 / 111.2) * DEG, lon: 20.0005 * DEG, alt: 0.0, hdg: 0.0,
        max_speed: 15.0, motion: tank, spd: 0.0, fuel: 1000.0, home: None }).unwrap();
    e.fit_weapons(UnitId(3), Arsenal { launchers: vec![launcher(w, 6, 0, 6, 6)], stores: vec![], channels: 0 }).unwrap();
    let aim = e.unit(UnitId(4)).unwrap();
    e.submit(Command::Fire { unit: UnitId(3), launcher: 0, aim: Aim::Point { lat: aim.lat, lon: aim.lon, alt: 0.0 }, salvo: 6 });
    e.run_until(Tick(100 * 140));
    assert_eq!(launches(&e).len(), 6);
    assert!(e.munitions().is_empty(), "every shell landed");
    let blasts: Vec<(UnitId, f64)> = e.engagements().iter().filter_map(|ev| match ev { Event::Blast { target, miss, .. } => Some((*target, *miss)), _ => None }).collect();
    // CEP at 20 km: 128 m; the soft target is reached by some shells (within 2 × 13 m) or none:
    // every burst reported is within reach, none farther.
    assert!(blasts.iter().all(|(_, m)| *m <= super::weapons::blast_reach(10.0) + 1e-6), "{blasts:?}");
    // The blue observer 500 m away is never touched.
    assert!(blasts.iter().all(|(t, _)| *t != UnitId(1)), "{blasts:?}");
    // Same seed, same outcome.
    let mut f = ground_pair(0.5, false);
    let w2 = f.add_weapon_model(e.weapon_model(w).unwrap().clone());
    f.spawn(UnitSpec { id: UnitId(3), side: 0, platform: 0, lat: (55.0 - 20.0 / 111.2) * DEG, lon: 20.0 * DEG, alt: 0.0, hdg: 0.0,
        max_speed: 15.0, motion: tank, spd: 0.0, fuel: 1000.0, home: None }).unwrap();
    f.spawn(UnitSpec { id: UnitId(4), side: 1, platform: 0, lat: aim.lat, lon: aim.lon, alt: 0.0, hdg: 0.0, max_speed: 15.0, motion: tank, spd: 0.0, fuel: 1000.0, home: None }).unwrap();
    f.fit_weapons(UnitId(3), Arsenal { launchers: vec![launcher(w2, 6, 0, 6, 6)], stores: vec![], channels: 0 }).unwrap();
    f.submit(Command::Fire { unit: UnitId(3), launcher: 0, aim: Aim::Point { lat: aim.lat, lon: aim.lon, alt: 0.0 }, salvo: 6 });
    f.run_until(Tick(100 * 140));
    assert_eq!(e.fingerprint(), f.fingerprint());
    assert_eq!(e.engagements(), f.engagements());
}

#[test]
fn a_fire_mission_stops_after_its_rounds_and_waits_for_the_assessment() {
    // A howitzer 10 km south of the blue observer, weapons free, against a red tank it cannot
    // destroy (50 cm everywhere): three salvos, then nothing until the first rounds leave the window.
    let mut e = ground_pair(0.5, false);
    let w = e.add_weapon_model(WeaponModel { name: "test howitzer".into(), kind: WeaponKind::Indirect, range_min: [0.0; 4],
        range_max: [0.0, 0.0, 30_000.0, 0.0], speed: 900.0, explosive: 10.0, pok: [0.0; 4], needs_channel: false, kin: None,
        profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None,
        lethal_radius: super::weapons::lethal_radius(10.0), decoy: None, cep: [0.0, 0.0064], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.02 });
    let tank = e.unit(UnitId(1)).unwrap().motion;
    e.spawn(UnitSpec { id: UnitId(3), side: 0, platform: 0, lat: (55.0 - 10.0 / 111.2) * DEG, lon: 20.0 * DEG, alt: 0.0, hdg: 0.0,
        max_speed: 15.0, motion: tank, spd: 0.0, fuel: 1000.0, home: None }).unwrap();
    e.fit_weapons(UnitId(3), Arsenal { launchers: vec![launcher(w, 6, 200, 6, 6)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::SetRoe { unit: UnitId(3), level: RoeLevel::Free });
    let window = 100 * super::weapons::ARTY_MISSION_S;
    e.run_until(Tick(window));
    let first = launches(&e).len() as u32;
    assert!(first > 0, "the howitzer fires");
    assert!(first <= super::weapons::ARTY_MISSION, "{first} rounds in the first window");
    e.run_until(Tick(3 * window));
    let all = launches(&e);
    // Never more than a mission's worth within any window.
    for (i, (t0, _)) in all.iter().enumerate() {
        let n = all[i..].iter().take_while(|(t, _)| *t < t0 + window).count() as u32;
        assert!(n <= super::weapons::ARTY_MISSION, "{n} rounds from tick {t0}");
    }
}

#[test]
fn a_burst_kills_soft_targets_close_and_needs_a_hit_on_a_tank() {
    use super::combat::{blast, Effect};
    let mut e = ground_pair(0.5, false);
    let mut soft = e.unit(UnitId(2)).unwrap();
    // 480 kg (ballistic missile) at 5 m: the half-chance radius is 47 m, out of action almost surely.
    let mut kills = 0;
    for k in 0..20 { let mut u = soft; if blast(7, k, &mut u, None, 5.0, 480.0) == Effect::Killed { kills += 1; } }
    assert!(kills >= 18, "{kills}");
    // A 155 mm shell 60 m away from a truck: far beyond twice the 13 m radius, no chance.
    assert_eq!(blast(7, 1, &mut soft, None, 60.0, 10.0), Effect::None);
    // A tank with 50 cm everywhere: a 155 mm burst 6 m away (outside half its length) does
    // nothing; on its roof a 480 kg warhead (26 cm equivalent) still does not go through.
    let mut tv = test_vehicle(0);
    let mut u = e.unit(UnitId(2)).unwrap();
    assert_eq!(blast(7, 2, &mut u, Some(&mut tv), 6.0, 10.0), Effect::None);
    let mut thin = test_vehicle(0);
    thin.ke = [0.02; 7];
    thin.class = VClass::Carrier;
    let mut hits = 0;
    for k in 0..20 { let mut u = e.unit(UnitId(2)).unwrap(); let mut v = thin.clone(); if blast(7, 100 + k, &mut u, Some(&mut v), 1.0, 10.0) != Effect::None { hits += 1; } }
    assert!(hits >= 15, "a burst on a 2 cm roof goes through: {hits}");
    let _ = &mut e;
}

// ---- Physical infrared model (lot P10.73) ----

#[test]
fn infrared_intensity_follows_power_speed_and_afterburner() {
    use super::sense::{band_radiance, IR_AFTERBURNER, IR_HOT_FRONT, IR_HOT_REAR, IR_T_AB, IR_T_IDLE, IR_T_MIL};
    // Planck in the 3–5 µm band: hotter is brighter, steeply.
    assert!(band_radiance(IR_T_AB) > 3.0 * band_radiance(IR_T_MIL));
    assert!(band_radiance(IR_T_MIL) > 4.0 * band_radiance(IR_T_IDLE));
    // The combination used by ir_factor, at the reference state (military power, Mach 0.8, sea
    // level) gives 1 from every aspect, and the published afterburner ratio from behind.
    let l = band_radiance(IR_T_MIL);
    let ab_area = (IR_AFTERBURNER * IR_AFTERBURNER - (1.0 - IR_HOT_REAR)) / IR_HOT_REAR / (band_radiance(IR_T_AB) / l);
    let rear_ab = crate::math::sqrt(IR_HOT_REAR * band_radiance(IR_T_AB) / l * ab_area + (1.0 - IR_HOT_REAR));
    assert!((rear_ab - IR_AFTERBURNER).abs() < 1e-9, "{rear_ab}");
    let front_ab = crate::math::sqrt(IR_HOT_FRONT * band_radiance(IR_T_AB) / l * ab_area + (1.0 - IR_HOT_FRONT));
    assert!(front_ab > 1.5 && front_ab < IR_AFTERBURNER, "{front_ab}");
}

// ---- Physical burst model (lot P10.74) ----

#[test]
fn a_burst_harms_by_blast_close_and_by_fragments_farther() {
    use super::weapons::{blast_reach, overpressure, soft_kill, soft_radius};
    // Kinney-Graham: 1 kg TNT gives about 1 bar of overpressure near 3 m, and it falls with range.
    let p3 = overpressure(1.0, 3.0);
    assert!(p3 > 50_000.0 && p3 < 200_000.0, "{p3}");
    assert!(overpressure(10.0, 20.0) < overpressure(10.0, 10.0));
    // 155 mm shell (about 11 kg TNT): half chance on a truck near 20 m, nothing beyond its reach.
    let r50 = soft_radius(10.8);
    assert!(r50 > 12.0 && r50 < 30.0, "{r50}");
    assert!(soft_kill(10.8, 5.0) > 0.99);
    let reach = blast_reach(10.8);
    assert!(soft_kill(10.8, reach + 1.0) < 0.01, "{reach}");
    // A ballistic missile warhead reaches much farther than a shell.
    assert!(soft_radius(480.0) > 3.0 * r50);
}

// --- Infrared of ships and ground vehicles (lot P10.80) ------------------------------------------

#[test]
fn ship_and_vehicle_infrared_follow_power() {
    use super::sense::{ir_factor, IR_SEA_P_REF};
    let mut u = e_unit(55.0);
    u.motion = Motion::Sea(0);
    u.max_speed = 15.0;
    let at = |u: &mut Unit, v: f64, rel: f64| { u.spd = v; ir_factor(u, &[], rel, false) };
    let cruise = at(&mut u, 15.0 * crate::math::pow(IR_SEA_P_REF, 1.0 / 3.0), 0.0);
    assert!((cruise - 1.0).abs() < 1e-6, "{cruise}");
    let (rest, full) = (at(&mut u, 0.0, 0.0), at(&mut u, 15.0, 0.0));
    assert!(rest < 1.0 && full > 1.5, "ship {rest} {full}");
    u.alt = -50.0;
    assert!(at(&mut u, 5.0, 0.0) < rest);
    let mut g = e_unit(55.0);
    g.motion = Motion::Ground(0);
    g.max_speed = 20.0;
    g.alt = 0.0;
    assert!((at(&mut g, 10.0, 0.0) - 1.0).abs() < 1e-9);
    let (front, rear) = (at(&mut g, 0.0, 0.0), at(&mut g, 0.0, std::f64::consts::PI));
    assert!(rear < front && front < 1.0, "idle {front} {rear}");
    assert!(at(&mut g, 20.0, std::f64::consts::PI) > at(&mut g, 20.0, 0.0));
}

// --- Several network groups on one side (lot P10.83) ---------------------------------------------

#[test]
fn a_second_network_group_reports_through_the_higher_echelons() {
    let mut e = Engine::new(83);
    let r = e.add_comm_model(comm(CommRole::Voice, 1, 40_000.0, 2, 2));
    // Three ships linked together, and a pair 300 km away linked to each other only.
    for (id, lat) in [(1, 55.0), (2, 55.1), (3, 55.2), (4, 57.9), (5, 58.0)] { e.spawn(mover(id, 0, lat, 20.0, 0.0, 0.0, 0.0)).unwrap(); }
    e.spawn(mover(6, 0, 60.0, 30.0, 0.0, 0.0, 0.0)).unwrap();
    for id in 1..=6 { e.fit_comms(UnitId(id), vec![fit(r)]).unwrap(); }
    e.run_until(Tick(100 * 6));
    let c = e.comms();
    let main = c.reach(0, UnitId(2)).copied().expect("main group");
    let far = c.reach(0, UnitId(5)).copied().expect("second group bridged");
    assert!(far.delay >= super::comms::BRIDGE_DELAY_S && far.delay > main.delay);
    // A lone unit with no partner stays outside.
    assert!(c.reach(0, UnitId(6)).is_none());
}

#[test]
fn an_aircraft_orbits_at_the_end_of_its_transit() {
    let mut e = world(4, 2);
    let id = UnitId(1003);
    let u0 = e.unit(id).unwrap();
    let (lat1, lon1) = motion::destination(u0.lat, u0.lon, 90.0 * DEG, 30_000.0);
    e.submit(Command::Goto { unit: id, lat: lat1, lon: lon1, speed: 240.0 });
    e.submit(Command::SetAltitude { unit: id, alt: 6000.0 });
    e.run_until(Tick(100 * 300));
    assert_eq!(e.stats().arrivals, 1);
    // Ten minutes later it still circles near the point instead of flying straight on (lot P10.83).
    e.run_until(Tick(100 * 900));
    let u = e.unit(id).unwrap();
    let d = motion::distance(u.lat, u.lon, lat1, lon1);
    assert!(u.alive && d < 15_000.0, "{d} m from the point: {u:?}");
}

// --- Explosive drone boats (lot P10.103 ter) ---------------------------------------------------------

/// A radar ship (1) and a drone boat with a 200 kg contact charge (3) of side 0, 5 km south of an
/// enemy ship (2) sailing east at 5 m/s.
fn drone_boat(seed: u64) -> Engine {
    let mut e = Engine::new(seed);
    let mut m = test_sensor(SensorKind::Radar, AIR | SURFACE, 80_000.0, 1.0);
    m.radar = Some(RadarPhys { r50_5m2: 60_000.0, doppler: false, frequency: 9.5e9 });
    let radar = e.add_sensor_model(m);
    e.spawn(mover(1, 0, 54.8, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 1, 55.045, 18.0, 0.0, 90.0, 5.0)).unwrap();
    e.spawn(UnitSpec { max_speed: 21.6, ..mover(3, 0, 55.0, 18.0, 0.0, 0.0, 0.0) }).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    let w = e.add_weapon_model(WeaponModel { name: "charge".into(), kind: WeaponKind::Contact, range_min: [0.0; 4],
        range_max: [0.0, super::weapons::RAM_RADIUS, 0.0, 0.0], speed: 0.0, explosive: 200.0, pok: [0.0; 4], needs_channel: false, kin: None,
        profile: NONE, stage: None, seeker: None, lethal_radius: 0.0, decoy: None, cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 200.0, rcs: 0.0 });
    e.fit_weapons(UnitId(3), Arsenal { launchers: vec![launcher(w, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e
}

#[test]
fn a_drone_boat_ordered_to_attack_rams_its_target_and_blows_up() {
    let mut e = drone_boat(104);
    e.submit(Command::SetSideRoe { side: 0, level: RoeLevel::Hold });
    e.run_until(Tick(100 * 20));
    let c = e.picture(0).track_of(UnitId(2)).map(|t| t.contact).expect("seen");
    assert!(e.can_attack(UnitId(3), c), "a contact charge reaches a surface contact");
    e.submit(Command::Attack { unit: UnitId(3), contact: c });
    e.run_until(Tick(100 * 600));
    assert!(e.engagements().iter().any(|x| matches!(x, Event::Rammed { unit: UnitId(3), target: UnitId(2), .. })), "{:?}", e.engagements());
    assert!(!e.unit(UnitId(3)).unwrap().alive, "the boat is lost with its charge");
    let hull = e.hull(UnitId(2)).expect("struck");
    // Registry 26.79: the 200 kg cost the ship at most the share of the slice struck (a fifth of
    // her 500 points at the ends).
    assert!(hull.dp_lost >= 100.0 && hull.flooding() > 0.0, "{hull:?}");
    assert_eq!(e.attack_of(UnitId(3)), None);
    // No launch: the charge is not a munition.
    assert_eq!(e.engagements().iter().filter(|x| matches!(x, Event::Launch { .. })).count(), 0);
}

#[test]
fn a_drone_boat_with_weapons_free_picks_the_nearest_ship_and_holds_otherwise() {
    // Weapons tight (the default): no order, no attack.
    let mut e = drone_boat(105);
    e.run_until(Tick(100 * 300));
    assert!(e.unit(UnitId(3)).unwrap().alive);
    assert_eq!(e.attack_of(UnitId(3)), None);
    // Weapons free against surface contacts: it takes the ship and rams it.
    let mut e = drone_boat(106);
    e.submit(Command::SetRoe { unit: UnitId(3), level: RoeLevel::Free });
    e.run_until(Tick(100 * 600));
    assert!(e.engagements().iter().any(|x| matches!(x, Event::Rammed { unit: UnitId(3), target: UnitId(2), .. })), "{:?}", e.engagements());
}

#[test]
fn a_drone_boat_run_replays_bit_for_bit() {
    let run = || {
        let mut e = drone_boat(107);
        e.submit(Command::SetRoe { unit: UnitId(3), level: RoeLevel::Free });
        e.run_until(Tick(100 * 400));
        e.fingerprint()
    };
    assert_eq!(run(), run());
}

/// Lot P10.109, command-noise-v1: the guidance error drawn from a published single-shot kill
/// probability gives that probability back against the reference target (1 g, closest approach nil).
#[test]
fn command_noise_gives_back_the_published_kill_probability() {
    use super::weapons::{command_noise, lethal_radius};
    let l = lethal_radius(5.5);
    let noise = command_noise(0.7, l);
    assert!((noise - 2.17).abs() < 0.05, "{noise}");
    let sigma = noise + 1.25 * crate::missile::G * 0.09;
    let pk = l * l / (l * l + 2.0 * sigma * sigma);
    assert!((pk - 0.7).abs() < 1e-9, "{pk}");
}

/// Lot P10.109, iff-v1: an air contact fixed within ten seconds is hostile; an older fix, a
/// surface contact or a tentative one is not.
#[test]
fn iff_marks_fresh_air_radar_contacts_hostile() {
    use super::sense::{iff_hostile, Class, Track, AIR, SURFACE};
    let t = Tick(100_000);
    let tr = Track { contact: 1, first: Tick(0), last: t, lat: 0.95, lon: 0.33, alt: 8000.0, hdg: 0.0, spd: 250.0, error: 500.0, class: Class::Classified,
        domain: AIR, by: 0, hits: 10, vn: 250.0, ve: 0.0, cpv: 0.0, cvv: 1.0, fix: Tick(t.0 - 500), solved: true, sensed: AIR, bearings: Vec::new(), src: UnitId(9), covered: Default::default() };
    assert!(iff_hostile(&tr, t));
    assert!(!iff_hostile(&Track { fix: Tick(t.0 - 2_000), ..tr.clone() }, t));
    assert!(!iff_hostile(&Track { domain: SURFACE, sensed: SURFACE, ..tr.clone() }, t));
    assert!(!iff_hostile(&Track { hits: 2, ..tr }, t));
}

/// Carrier (kinematic, steaming north at 14 m/s) with a deck of 30 s between launches, and
/// `n` test fighters embarked on it, waiting for orders.
fn carrier(n: u32) -> Engine {
    let mut e = Engine::new(123);
    let fighter = e.add_air_model(crate::flight::test_fighter());
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 0, lat: 45.0 * DEG, lon: 5.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 14.0,
                       motion: Motion::Kinematic, spd: 14.0, fuel: 0.0, home: None }).unwrap();
    e.schedule(Tick(0), Command::Goto { unit: UnitId(1), lat: 47.0 * DEG, lon: 5.0 * DEG, speed: 14.0 });
    e.add_deck(UnitId(1), "CdG", decks::DeckSpec { catapults: 2, launch_interval: 30.0, aircraft_max: 40 }).unwrap();
    for i in 0..n {
        let id = UnitId(10 + i);
        e.spawn(UnitSpec { id, side: 0, platform: 1, lat: 45.0 * DEG, lon: 5.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 340.0,
                           motion: Motion::Air(fighter), spd: 0.0, fuel: 3000.0, home: None }).unwrap();
        e.embark(id, UnitId(1)).unwrap();
        e.schedule(Tick(0), Command::HoldOnGround { unit: id, until: decks::AWAITING });
    }
    e
}

#[test]
fn a_carrier_launches_and_recovers_its_aircraft_one_at_a_time() {
    let mut e = carrier(4);
    e.run_until(Tick(100));
    // Kept on the deck until ordered, moving with the ship.
    let ship = e.unit(UnitId(1)).unwrap();
    // (The deck follows the ship once a step: at most a step behind.)
    for i in 0..4 { let u = e.unit(UnitId(10 + i)).unwrap(); assert!(matches!(u.task, Task::Grounded { .. }) && motion::distance(u.lat, u.lon, ship.lat, ship.lon) < 50.0, "{u:?}"); }
    for i in 0..4 { e.schedule(Tick(100), Command::Goto { unit: UnitId(10 + i), lat: 45.3 * DEG, lon: 5.0 * DEG, speed: 250.0 }); }
    // Launch times: one every 30 s at the soonest.
    let mut off: BTreeMap<u32, u64> = BTreeMap::new();
    while e.tick() < Tick(100 * 300) {
        e.step();
        for i in 0..4 { if !matches!(e.unit(UnitId(10 + i)).unwrap().task, Task::Grounded { .. }) { off.entry(i).or_insert(e.tick().0); } }
    }
    assert_eq!(off.len(), 4, "all launched: {off:?}");
    let mut t: Vec<u64> = off.values().copied().collect();
    t.sort_unstable();
    for w in t.windows(2) { assert!(w[1] - w[0] >= 100 * 30 - 10, "launches {t:?}"); }
    assert_eq!(e.decks().decks[&UnitId(1)].launches, 4, "{t:?} {:?}", e.decks().decks[&UnitId(1)]);
    // Home: they fly the pattern and are recovered one every 45 s, least fuel first.
    for i in 0..4 { e.schedule(Tick(100 * 301), Command::ReturnToBase { unit: UnitId(10 + i) }); }
    let mut on: BTreeMap<u32, u64> = BTreeMap::new();
    while e.tick() < Tick(100 * 1800) {
        e.step();
        for i in 0..4 { if matches!(e.unit(UnitId(10 + i)).unwrap().task, Task::Grounded { .. }) { on.entry(i).or_insert(e.tick().0); } }
    }
    assert_eq!(on.len(), 4, "all recovered: {on:?}");
    let mut t: Vec<u64> = on.values().copied().collect();
    t.sort_unstable();
    for w in t.windows(2) { assert!(w[1] - w[0] >= 100 * 45 - 10, "recoveries {t:?}"); }
    let ship = e.unit(UnitId(1)).unwrap();
    for i in 0..4 { let u = e.unit(UnitId(10 + i)).unwrap(); assert!(u.alive && u.alt == decks::DECK_ALT && motion::distance(u.lat, u.lon, ship.lat, ship.lon) < 50.0, "{u:?}"); }
    assert_eq!(e.decks().decks[&UnitId(1)].recoveries, 4);
    // Save and resume give the same future.
    let s = e.snapshot();
    let mut r = Engine::from_snapshot(&Snapshot::from_bytes(&s.to_bytes()).unwrap()).unwrap();
    e.run_until(Tick(100 * 1900));
    r.run_until(Tick(100 * 1900));
    assert_eq!(e.fingerprint(), r.fingerprint());
    // Back from a transit with no mission, they stay on the deck after their turnaround.
    e.run_until(Tick(100 * (1900 + TURNAROUND_S as u64 + 60)));
    for i in 0..4 { assert!(matches!(e.unit(UnitId(10 + i)).unwrap().task, Task::Grounded { .. })); }
    assert_eq!(e.decks().decks[&UnitId(1)].launches, 4);
}

#[test]
fn aircraft_on_the_deck_are_lost_with_their_carrier_and_those_aloft_go_elsewhere() {
    let mut e = carrier(2);
    e.schedule(Tick(100), Command::Goto { unit: UnitId(10), lat: 45.3 * DEG, lon: 5.0 * DEG, speed: 250.0 });
    // A runway of the same side 100 km west.
    e.spawn(UnitSpec { id: UnitId(50), side: 0, platform: 2, lat: 45.0 * DEG, lon: 3.73 * DEG, alt: 0.0, hdg: 0.0, max_speed: 0.0,
                       motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    e.set_structure(UnitId(50), damage::Rule { function: damage::Function::Runway, threshold: 0.5, repair: 3600.0, radius: 500.0 }).unwrap();
    e.run_until(Tick(100 * 120));
    assert!(!matches!(e.unit(UnitId(10)).unwrap().task, Task::Grounded { .. }), "launched");
    // The carrier sinks.
    let ent = e.index[&UnitId(1)];
    e.world.get_mut::<Unit>(ent).unwrap().alive = false;
    e.run_until(Tick(100 * 121));
    assert!(!e.unit(UnitId(11)).unwrap().alive, "lost with the ship");
    assert!(e.engagements().iter().any(|x| matches!(x, weapons::Event::Sunk { unit: UnitId(11), .. })));
    e.schedule(e.tick(), Command::ReturnToBase { unit: UnitId(10) });
    e.run_until(Tick(100 * 1800));
    let u = e.unit(UnitId(10)).unwrap();
    let rw = e.unit(UnitId(50)).unwrap();
    assert!(u.alive && matches!(u.task, Task::Grounded { .. }) && motion::distance(u.lat, u.lon, rw.lat, rw.lon) < 3000.0, "diverted to the runway: {u:?}");
    assert!(!e.decks().hosted.contains_key(&UnitId(10)));
}

#[test]
fn catapults_set_the_launch_rate_and_a_ski_jump_its_own() {
    // Registry 27.6: one catapult launches every 60 s, two every 30 s; without catapult (ski-jump)
    // one rolling take-off a minute, with a limited take-off mass.
    let s = |catapults| decks::DeckSpec { catapults, launch_interval: 30.0, aircraft_max: 40 };
    assert_eq!((s(2).launch_interval_s(), s(1).launch_interval_s(), s(4).launch_interval_s()), (30.0, 60.0, 30.0));
    assert!(s(0).ski_jump() && s(0).launch_interval_s() == decks::SKI_JUMP_S && !s(1).ski_jump());
    let m = crate::flight::test_fighter();
    let cap = decks::ski_jump_fuel(&m);
    assert!(cap < m.fuel_max && (m.mass(cap) - decks::SKI_JUMP_MASS_SHARE * m.mass(m.fuel_max)).abs() < 1e-6, "{cap}");
    for (catapults, gap, full) in [(1, 60, true), (0, 60, false)] {
        let mut e = carrier(2);
        e.world.resource_mut::<decks::Decks>().decks.get_mut(&UnitId(1)).unwrap().spec.catapults = catapults;
        for i in 0..2 { e.schedule(Tick(100), Command::Goto { unit: UnitId(10 + i), lat: 45.3 * DEG, lon: 5.0 * DEG, speed: 250.0 }); }
        let mut off: BTreeMap<u32, (u64, f64)> = BTreeMap::new();
        while e.tick() < Tick(100 * 200) {
            e.step();
            for i in 0..2 { let u = e.unit(UnitId(10 + i)).unwrap(); if !matches!(u.task, Task::Grounded { .. }) { off.entry(i).or_insert((e.tick().0, u.fuel)); } }
        }
        assert_eq!(off.len(), 2, "{catapults}: {off:?}");
        assert!(off[&1].0 - off[&0].0 >= 100 * gap - 10, "{catapults}: {off:?}");
        // Off the deck with full tanks after a catapult launch, with less from a ski-jump.
        assert_eq!(off[&0].1 > cap + 1.0, full, "{catapults}: {off:?}");
    }
}

#[test]
fn helicopters_leave_the_deck_without_waiting_for_the_catapults() {
    let mut e = carrier(0);
    let mut helo = crate::flight::test_fighter();
    helo.wing = crate::flight::Wing::Rotary;
    let h = e.add_air_model(helo);
    for i in 0..2 {
        let id = UnitId(20 + i);
        e.spawn(UnitSpec { id, side: 0, platform: 3, lat: 45.0 * DEG, lon: 5.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 80.0,
                           motion: Motion::Air(h), spd: 0.0, fuel: 1500.0, home: None }).unwrap();
        e.embark(id, UnitId(1)).unwrap();
        e.schedule(Tick(0), Command::Goto { unit: id, lat: 45.1 * DEG, lon: 5.0 * DEG, speed: 60.0 });
    }
    e.run_until(Tick(100 * 2));
    for i in 0..2 { assert!(!matches!(e.unit(UnitId(20 + i)).unwrap().task, Task::Grounded { .. })); }
    assert_eq!(e.decks().decks[&UnitId(1)].launches, 0);
}

#[test]
fn an_aircraft_rearms_on_the_deck_from_the_magazine_of_its_ship() {
    let mut e = carrier(1);
    let w = e.add_weapon_model(sam(15_000.0, false));
    let mut l = launcher(w, 4, 0, 1, 1);
    l.ready = 1;
    e.fit_weapons(UnitId(10), Arsenal { launchers: vec![l], stores: vec![], channels: 0 }).unwrap();
    e.set_deck_stock(UnitId(1), [(w, 10)].into_iter().collect()).unwrap();
    e.schedule(Tick(0), Command::Goto { unit: UnitId(10), lat: 45.2 * DEG, lon: 5.0 * DEG, speed: 250.0 });
    e.schedule(Tick(100 * 300), Command::ReturnToBase { unit: UnitId(10) });
    e.run_until(Tick(100 * 900));
    assert!(matches!(e.unit(UnitId(10)).unwrap().task, Task::Grounded { .. }), "recovered");
    assert_eq!(e.arsenal(UnitId(10)).unwrap().launchers[0].ready, 4, "rearmed");
    let ship = e.unit(UnitId(1)).unwrap();
    let s = e.airbases().stocks.iter().find(|s| s.name == "CdG").unwrap();
    assert_eq!(s.items[&w], 7);
    assert!(motion::distance(s.lat, s.lon, ship.lat, ship.lon) < 50.0, "the magazine moves with the ship");
}

// ---- End of the simulation (lot 131) ---------------------------------------------------------

/// A ship that can sink a lone enemy ship (as in the strike test), blue objective: sink it.
fn end_world(spec: super::ends::EndSpec) -> Engine {
    let mut e = Engine::new(4);
    let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 100_000.0, 1.0));
    let w = e.add_weapon_model(WeaponModel { name: "ssm".into(), kind: WeaponKind::Missile, range_min: [0.0; 4], range_max: [0.0, 30_000.0, 0.0, 0.0], speed: 300.0,
        explosive: 100.0, pok: [0.0; 4], needs_channel: false, kin: Some(ssm_kin()), profile: SKIM, stage: None, seeker: Some(Seeker { kind: SeekerKind::ActiveRadar, range: 20_000.0, half_fov: 45.0 * DEG }), lethal_radius: 10.0, decoy: None,
        cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 500.0, rcs: 0.1 });
    e.spawn(mover(1, 0, 55.0, 18.0, 0.0, 0.0, 12.0)).unwrap();
    e.spawn(mover(2, 1, 55.45, 18.0, 0.0, 90.0, 3.0)).unwrap();
    e.set_damage_points(UnitId(2), 300.0).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 2, 0, 5, 5)], stores: vec![], channels: 0 }).unwrap();
    e.add_objective(Objective { id: 1, side: 0, name: "couler le navire".into(), kind: ObjectiveKind::Destroy { zone: zone(55.45, 18.0, 20.0), platforms: vec![] }, value: 10.0, phase: 0 }).unwrap();
    e.define_mission(5, 0, "Frappe", MissionKind::Strike { zone: zone(55.45, 18.0, 15.0), domains: SURFACE, alt: 0.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 5 });
    e.set_end(spec);
    e
}

#[test]
fn a_scenario_ends_at_its_time_or_at_the_safety_limit() {
    use super::ends::{EndReason, EndSpec};
    // No end set: the safety limit (here 1 h) applies, and does not replace an end set.
    let mut a = world(8, 1);
    a.default_end(1.0);
    assert!(a.end_spec().safety);
    a.run_until(Tick(100 * 3000));
    assert!(a.ended().is_none());
    a.run_until(Tick(100 * 3700));
    let r = a.ended().expect("ended").clone();
    assert_eq!(r.reason, EndReason::Safety);
    assert_eq!(r.tick, Tick(100 * 3600 + 85));
    assert_eq!(a.verdict().winner, None, "no objective, no loss: a draw");
    // The simulation goes on after the end, which does not fire again.
    a.run_until(Tick(100 * 4000));
    assert_eq!(a.ended().unwrap().tick, r.tick);
    let mut b = world(8, 1);
    b.set_end(EndSpec { at: Some(Tick(100 * 1800)), ..Default::default() });
    b.default_end(1.0);
    assert!(!b.end_spec().safety);
    b.run_until(Tick(100 * 2000));
    assert_eq!(b.ended().unwrap().reason, EndReason::Time);
    // The end is saved: resuming gives the same record and the same future.
    let snap = Snapshot::from_bytes(&b.snapshot().to_bytes()).unwrap();
    let mut c = Engine::from_snapshot(&snap).unwrap();
    assert_eq!(c.ended(), b.ended());
    c.set_land(test_land());
    b.run_until(Tick(100 * 2400));
    c.run_until(Tick(100 * 2400));
    assert_eq!(c.fingerprint(), b.fingerprint());
}

#[test]
fn conditions_end_on_objectives_score_losses_or_quiet() {
    use super::ends::{EndReason, EndSpec, Sides};
    // A: blue's only objective decided once the ship is sunk (registry 26.79: by flooding, within
    // two hours of the hit).
    let mut a = end_world(EndSpec { decided: Some(Sides::Blue), ..Default::default() });
    assert_eq!(a.scores(), [0.0, 0.0]);
    a.run_until(Tick(100 * 3 * 3600));
    let r = a.ended().expect("ended").clone();
    assert_eq!(r.reason, EndReason::Decided { side: 0 });
    assert_eq!(r.scores, [10.0, 0.0]);
    assert_eq!(r.status, vec![(1, Status::Achieved)]);
    assert_eq!(r.losses, [(0, 1), (1, 1)]);
    let v = a.verdict();
    assert_eq!((v.winner, v.decisive), (Some(0), true));
    // Red has nothing to decide: "red" never ends, "either" ends like "blue".
    let mut b = end_world(EndSpec { decided: Some(Sides::Red), ..Default::default() });
    b.run_until(Tick(100 * 3 * 3600));
    assert!(b.ended().is_none());
    // B: the same moment, by the score; C: red has lost all its units (checked first).
    let mut c = end_world(EndSpec { margin: Some(5.0), ..Default::default() });
    c.run_until(Tick(100 * 3 * 3600));
    assert_eq!(c.ended().unwrap().reason, EndReason::Margin { side: 0 });
    assert_eq!(c.ended().unwrap().tick, r.tick);
    let mut d = end_world(EndSpec { margin: Some(5.0), attrition: Some((0.5, 0)), ..Default::default() });
    d.run_until(Tick(100 * 3 * 3600));
    assert_eq!(d.ended().unwrap().reason, EndReason::Attrition { side: 1 });
    // C limited to aircraft: no aircraft, no end.
    let mut f = end_world(EndSpec { attrition: Some((0.5, AIR)), ..Default::default() });
    f.run_until(Tick(100 * 3 * 3600));
    assert!(f.ended().is_none());
    // D: 20 min without a shot after the last missile (the approach, longer, does not count).
    let mut g = end_world(EndSpec { quiet: Some(Tick(100 * 1200)), ..Default::default() });
    g.run_until(Tick(100 * 7200));
    let last = g.engagements().iter().rev().find_map(|ev| match ev { super::weapons::Event::Launch { t, .. } => Some(*t), _ => None }).expect("fired");
    let q = g.ended().expect("quiet end");
    assert_eq!(q.reason, EndReason::Quiet);
    assert!(q.tick.0 >= last.0 + 100 * 1200 && q.tick.0 < last.0 + 100 * 1201);
}

#[test]
fn objectives_that_cannot_be_decided_are_judged_at_the_end() {
    use super::ends::EndSpec;
    let mut e = end_world(EndSpec { at: Some(Tick(100 * 60)), ..Default::default() });
    // Blue must also hold a zone and keep its ship; red must deny the sea to blue.
    e.add_objective(Objective { id: 2, side: 0, name: "tenir".into(), kind: ObjectiveKind::Hold { zone: zone(55.0, 18.0, 5.0) }, value: 4.0, phase: 0 }).unwrap();
    e.add_objective(Objective { id: 3, side: 0, name: "protéger".into(), kind: ObjectiveKind::Protect { units: vec![UnitId(1)] }, value: 2.0, phase: 0 }).unwrap();
    e.add_objective(Objective { id: 4, side: 1, name: "interdire".into(), kind: ObjectiveKind::Deny { zone: zone(55.0, 18.0, 5.0), domains: SURFACE }, value: 3.0, phase: 0 }).unwrap();
    // Before the end, holding, protecting and denying count for nothing yet.
    assert_eq!(e.scores(), [0.0, 0.0]);
    e.run_until(Tick(100 * 70));
    let r = e.ended().expect("ended");
    // At the end (1 min): the ship is not sunk yet (failed), the zone is held and the ship
    // alive (achieved); red has a blue ship in its zone (failed).
    assert_eq!(r.status, vec![(1, Status::Failed), (2, Status::Achieved), (3, Status::Achieved), (4, Status::Failed)]);
    assert_eq!(r.scores, [-10.0 + 4.0 + 2.0, -3.0]);
}

// --- Mines, replenishment, dipping sonar (lots M11-M12) ---------------------------------------------

struct ShallowSea;
impl crate::acoustic::OceanEnv for ShallowSea {
    fn profile(&self, _lat: f64, _lon: f64, _month: u32) -> Vec<(f64, f64)> { vec![(0.0, 1450.0), (30.0, 1450.0)] }
    fn identity(&self) -> u64 { 30 }
}

pub(super) fn test_frigate() -> crate::naval::SeaModel {
    use crate::naval::{Plant, PlantBand, SeaModel, Store};
    const KT: f64 = 1852.0 / 3600.0;
    SeaModel { submarine: false, length: 130.0, fuel_max: 500_000.0, battery_max: 0.0, aip_max: 0.0, max_depth: 0.0, snorkel: 0.0, lithium: false,
        plants: vec![Plant { store: Store::Fuel, bands: vec![PlantBand { lo: 0.0, hi: 0.0,
            rows: vec![(5.0 * KT, 1.0 / 60.0), (18.0 * KT, 2.0 / 60.0), (28.0 * KT, 4.0 / 60.0)] }] }] }
}

pub(super) fn test_mine() -> WeaponModel {
    WeaponModel { name: "MDM-1".into(), kind: WeaponKind::Mine, range_min: [12.0, 120.0, 0.0, 0.0], range_max: [0.0; 4], speed: 7.72, explosive: 1120.0,
        pok: [0.0; 4], needs_channel: false, kin: None, profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 },
        stage: None, seeker: None, lethal_radius: lethal_radius(1120.0), decoy: None, cep: [4.12, 0.0], rounds: 1, torpedo: None, wire: false, damage: 1120.0, rcs: 0.0 }
}

pub(super) fn ship(id: u32, side: u8, lat: f64, lon: f64, model: u32, fuel: f64) -> UnitSpec {
    UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: lon * DEG, alt: 0.0, hdg: 0.0, max_speed: 14.0, motion: Motion::Sea(model), spd: 0.0, fuel, home: None }
}

#[test]
fn a_ship_lays_a_minefield_that_sinks_or_harms_an_enemy_frigate_and_a_minehunter_clears_mines() {
    let mut e = Engine::new(5);
    e.set_ocean(std::sync::Arc::new(ShallowSea));
    let fr = e.add_sea_model(test_frigate());
    let mine = e.add_weapon_model(test_mine());
    e.spawn(ship(1, 0, 55.0, 18.0, fr, 400_000.0)).unwrap();
    e.fit_weapons(UnitId(1), super::weapons::Arsenal { launchers: vec![launcher(mine, 20, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::LayMines { unit: UnitId(1), launcher: 0, lat: 55.05 * DEG, lon: 18.0 * DEG, radius: 600.0, count: 12 });
    e.run_until(Tick(100 * 3 * 3600));
    let laid = e.naval_ops().mines.len();
    assert_eq!(laid, 12, "{:?}", e.naval_ops().lays);
    assert!(e.engagements().iter().filter(|ev| matches!(ev, Event::MineLaid { .. })).count() == 12);
    // Laying speed never above the published 15 kn inside the zone; the mines lie within it.
    for m in e.naval_ops().mines.values() { assert!(motion::distance(m.lat, m.lon, 55.05 * DEG, 18.0 * DEG) < 700.0 && (m.water - 30.0).abs() < 1e-9); }
    // An enemy frigate crosses the field: a mine fires under it.
    e.spawn(ship(2, 1, 55.03 * 1.0, 18.0, fr, 400_000.0)).unwrap();
    e.submit(Command::Goto { unit: UnitId(2), lat: 55.08 * DEG, lon: 18.0 * DEG, speed: 6.0 });
    let t0 = e.tick().0;
    e.run_until(Tick(t0 + 100 * 1800));
    let fired: Vec<_> = e.engagements().iter().filter_map(|ev| if let Event::MineFired { target, miss, .. } = ev { Some((*target, *miss)) } else { None }).collect();
    assert!(!fired.is_empty() && fired.iter().all(|(t, _)| *t == UnitId(2)), "{fired:?}");
    assert!(e.hull(UnitId(2)).is_some_and(|h| h.dp_lost > 0.0));
    // The other side does not know the mines; its own side does.
    assert_eq!(e.naval_ops().known_to(1).count(), 0);
    assert_eq!(e.naval_ops().known_to(0).count(), e.naval_ops().mines.len());
    // A minehunter of side 1 (amagnetic, slow) goes into the field and clears mines.
    let hunt = e.add_sensor_model(test_sensor(SensorKind::MineHunting, 0, super::navalops::HUNT_RANGE, 1.0));
    e.spawn(ship(3, 1, 55.05, 18.0, fr, 400_000.0)).unwrap();
    e.fit_sensors(UnitId(3), vec![Fit { model: hunt, on: true }]).unwrap();
    let before = e.naval_ops().mines.len();
    let t1 = e.tick().0;
    e.run_until(Tick(t1 + 100 * 4 * 3600));
    let after = e.naval_ops().mines.len();
    assert!(after < before, "{before} -> {after}");
    assert!(e.engagements().iter().any(|ev| matches!(ev, Event::MineCleared { unit, .. } if *unit == UnitId(3))));
    assert!(e.unit(UnitId(3)).unwrap().alive);
}

/// Point 3.9: a field of `count` mines around (55.05, 18.0), with its options, and an enemy frigate.
fn mined_world(ships: u8, moored: f64) -> (Engine, u32) {
    let mut e = Engine::new(9);
    e.set_ocean(std::sync::Arc::new(ShallowSea));
    let fr = e.add_sea_model(test_frigate());
    let mine = e.add_weapon_model(test_mine());
    e.add_minefield(0, mine, 55.05 * DEG, 18.0 * DEG, 150.0, 6).unwrap();
    e.set_minefield_options(ships, moored);
    e.spawn(ship(1, 0, 54.9, 18.0, fr, 400_000.0)).unwrap();
    e.run_until(Tick(200));
    (e, fr)
}

/// Point 3.9 (rest, lot M15): with `own_risk`, a ship of the laying side fires its own mine;
/// without it (default), it crosses the field untouched. The option survives a save.
#[test]
fn own_risk_makes_a_field_dangerous_to_its_own_side() {
    let crossing = |own: bool| {
        let mut e = Engine::new(9);
        e.set_ocean(std::sync::Arc::new(ShallowSea));
        let fr = e.add_sea_model(test_frigate());
        let mine = e.add_weapon_model(test_mine());
        e.add_minefield(0, mine, 55.05 * DEG, 18.0 * DEG, 150.0, 6).unwrap();
        if own { e.set_minefield_own_risk(true); }
        e.run_until(Tick(200));
        assert_eq!(e.naval_ops().mines.len(), 6);
        assert_eq!(e.mine_risk().mines.len(), if own { 6 } else { 0 });
        if own {
            let back = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
            assert_eq!(back.mine_risk(), e.mine_risk());
            assert_eq!(back.fingerprint(), e.fingerprint());
        }
        // A frigate of the laying side (0) crosses the field.
        e.spawn(ship(2, 0, 55.03, 18.0, fr, 400_000.0)).unwrap();
        e.submit(Command::Goto { unit: UnitId(2), lat: 55.08 * DEG, lon: 18.0 * DEG, speed: 6.0 });
        e.run_until(Tick(200 + 100 * 1200));
        e.engagements().iter().any(|ev| matches!(ev, Event::MineFired { target, .. } if *target == UnitId(2)))
    };
    assert!(!crossing(false), "channels assumed known: own mines spare their side");
    assert!(crossing(true), "own_risk: the own ship fires a mine");
}

/// Format 39 is format 40 without the trailing mine risk: read with none.
#[test]
fn a_format_39_save_is_read_without_mine_risk() {
    let (e, _) = mined_world(0, 0.0);
    let s = e.snapshot();
    let mut raw = bincode::serialize(&s).unwrap();
    // Registry 26.73: the whole end of the image from the mine risk on (format 40 and later).
    raw.truncate(raw.len() - super::save::tail_len(&s, "mine_risk"));
    let mut bytes = b"STORMSAV".to_vec();
    bytes.extend_from_slice(&39u32.to_le_bytes());
    bytes.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    let back = Snapshot::from_bytes(&bytes).unwrap();
    assert_eq!(back.mine_risk, super::navalops::MineRisk::default());
    assert_eq!(back.units, s.units);
}

#[test]
fn a_ship_counter_lets_the_first_ships_pass() {
    let (mut e, fr) = mined_world(2, 0.0);
    assert_eq!(e.naval_ops().mines.len(), 6);
    assert_eq!(e.mine_settings().counters.len(), 6);
    // A first frigate crosses the field untouched, the second one fires a mine.
    e.spawn(ship(2, 1, 55.03, 18.0, fr, 400_000.0)).unwrap();
    e.submit(Command::Goto { unit: UnitId(2), lat: 55.08 * DEG, lon: 18.0 * DEG, speed: 6.0 });
    let t0 = e.tick().0;
    e.run_until(Tick(t0 + 100 * 1200));
    assert!(!e.engagements().iter().any(|ev| matches!(ev, Event::MineFired { .. })), "the first ship passes");
    e.spawn(ship(3, 1, 55.03, 18.0, fr, 400_000.0)).unwrap();
    e.submit(Command::Goto { unit: UnitId(3), lat: 55.08 * DEG, lon: 18.0 * DEG, speed: 6.0 });
    let t1 = e.tick().0;
    e.run_until(Tick(t1 + 100 * 1200));
    assert!(e.engagements().iter().any(|ev| matches!(ev, Event::MineFired { target, .. } if *target == UnitId(3))), "the second one fires it");
}

#[test]
fn a_moored_mine_fires_only_under_a_hull_reaching_its_case() {
    // Case 4 m under the surface: the frigate (5.9 m draught) fires one.
    let (mut e, fr) = mined_world(0, 4.0);
    assert_eq!(e.mine_settings().moored.len(), 6);
    e.spawn(ship(2, 1, 55.03, 18.0, fr, 400_000.0)).unwrap();
    e.submit(Command::Goto { unit: UnitId(2), lat: 55.08 * DEG, lon: 18.0 * DEG, speed: 6.0 });
    let t0 = e.tick().0;
    e.run_until(Tick(t0 + 100 * 1200));
    assert!(e.engagements().iter().any(|ev| matches!(ev, Event::MineFired { target, .. } if *target == UnitId(2))));
    // Case 10 m deep: the same frigate passes over.
    let (mut g, fr) = mined_world(0, 10.0);
    g.spawn(ship(2, 1, 55.03, 18.0, fr, 400_000.0)).unwrap();
    g.submit(Command::Goto { unit: UnitId(2), lat: 55.08 * DEG, lon: 18.0 * DEG, speed: 6.0 });
    let t0 = g.tick().0;
    g.run_until(Tick(t0 + 100 * 1200));
    assert!(!g.engagements().iter().any(|ev| matches!(ev, Event::MineFired { .. })));
}

#[test]
fn a_minehunter_sweeping_at_eight_knots_clears_moored_and_ground_mines() {
    for moored in [0.0, 4.0] {
        let (mut e, fr) = mined_world(0, moored);
        let hunt = e.add_sensor_model(test_sensor(SensorKind::MineHunting, 0, super::navalops::HUNT_RANGE, 1.0));
        e.spawn(ship(2, 1, 55.035, 18.0, fr, 400_000.0)).unwrap();
        e.fit_sensors(UnitId(2), vec![Fit { model: hunt, on: true }]).unwrap();
        // Back and forth across the field at 8 kn (above the hunting speed, within the sweeping one).
        let before = e.naval_ops().mines.len();
        for k in 0..6 {
            let lat = if k % 2 == 0 { 55.065 } else { 55.035 };
            e.submit(Command::Goto { unit: UnitId(2), lat: lat * DEG, lon: 18.0 * DEG, speed: 4.1 });
            let t = e.tick().0;
            e.run_until(Tick(t + 100 * 900));
        }
        let after = e.naval_ops().mines.len();
        assert!(after < before, "moored {moored}: {before} -> {after}");
        assert!(e.engagements().iter().any(|ev| matches!(ev, Event::MineCleared { unit, .. } if *unit == UnitId(2))));
        assert!(e.unit(UnitId(2)).unwrap().alive);
    }
}

#[test]
fn laying_where_the_floor_does_not_suit_the_mine_is_refused() {
    struct DeepSea;
    impl crate::acoustic::OceanEnv for DeepSea {
        fn profile(&self, _lat: f64, _lon: f64, _month: u32) -> Vec<(f64, f64)> { vec![(0.0, 1450.0), (400.0, 1450.0)] }
        fn identity(&self) -> u64 { 400 }
    }
    let mut e = Engine::new(5);
    e.set_ocean(std::sync::Arc::new(DeepSea));
    let fr = e.add_sea_model(test_frigate());
    let mine = e.add_weapon_model(test_mine());
    e.spawn(ship(1, 0, 55.0, 18.0, fr, 400_000.0)).unwrap();
    e.fit_weapons(UnitId(1), super::weapons::Arsenal { launchers: vec![launcher(mine, 20, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::LayMines { unit: UnitId(1), launcher: 0, lat: 55.05 * DEG, lon: 18.0 * DEG, radius: 600.0, count: 12 });
    e.run_until(Tick(300));
    assert!(e.naval_ops().lays.is_empty(), "400 m of water: beyond the 120 m of the MDM-1");
}

#[test]
fn a_frigate_replenishes_from_a_tanker_alongside() {
    let mut e = Engine::new(6);
    let fr = e.add_sea_model(test_frigate());
    e.spawn(ship(1, 0, 55.0, 18.0, fr, 400_000.0)).unwrap();
    e.spawn(ship(2, 0, 54.98, 18.0, fr, 100_000.0)).unwrap();
    e.set_cargo(UnitId(1), 1_000_000.0).unwrap();
    e.submit(Command::Goto { unit: UnitId(1), lat: 56.0 * DEG, lon: 18.0 * DEG, speed: 6.0 });
    e.submit(Command::Replenish { unit: UnitId(2), tanker: UnitId(1) });
    // Not from a ship without cargo, nor from the other side.
    e.submit(Command::Replenish { unit: UnitId(1), tanker: UnitId(2) });
    e.run_until(Tick(100 * 3 * 3600));
    let r = e.engagements().iter().find_map(|ev| if let Event::Replenished { unit, kg, .. } = ev { Some((*unit, *kg)) } else { None });
    let (u, kg) = r.unwrap_or_else(|| panic!("{:?} {:?} {:?} {:?}", e.unit(UnitId(1)), e.unit(UnitId(2)), e.naval_ops().ras, e.naval_ops().cargo));
    assert_eq!(u, UnitId(2));
    let f = e.unit(UnitId(2)).unwrap().fuel;
    assert!(f > 499_000.0 && kg > 390_000.0, "{f} {kg}");
    assert!((e.naval_ops().cargo[&UnitId(1)] - (1_000_000.0 - kg)).abs() < 1.0);
    // Then it keeps the tanker's course and speed.
    let (a, b) = (e.unit(UnitId(1)).unwrap(), e.unit(UnitId(2)).unwrap());
    assert!(motion::distance(a.lat, a.lon, b.lat, b.lon) < 400.0, "{:.0}", motion::distance(a.lat, a.lon, b.lat, b.lon));
}

#[test]
fn a_dipping_sonar_listens_only_while_its_helicopter_hovers() {
    let mut e = Engine::new(7);
    e.set_ocean(std::sync::Arc::new(ShallowSea));
    let heli = e.add_air_model(crate::flight::test_helicopter());
    let kilo = e.add_sea_model(crate::naval::test_kilo());
    let mut sonar = test_sensor(SensorKind::SonarActive, SURFACE | SUBSURFACE, 15_000.0, 5.0);
    sonar.sonar = Some(super::sense::SonarPhys { di: 15.0, rd_passive: 6.0, rd_active: 12.0, sl_active: 230.0, bands: 0b1100, active_band: 2, depth: 20.0, self_noise: 40.0, hull: false });
    let dip = e.add_sensor_model(sonar);
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 0, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: 300.0, hdg: 0.0, max_speed: 70.0,
        motion: Motion::Air(heli), spd: 60.0, fuel: 2000.0, home: None }).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: dip, on: true }]).unwrap();
    let sub = UnitSpec { id: UnitId(2), side: 1, platform: 0, lat: 55.03 * DEG, lon: 18.0 * DEG, alt: -20.0, hdg: 0.0, max_speed: 10.0, motion: Motion::Sea(kilo), spd: 0.0, fuel: 100_000.0, home: None };
    e.spawn(sub).unwrap();
    let sig = e.add_signature(Signature { sonar_area: [100.0; 4], ..test_signature() });
    e.set_signature(UnitId(2), sig).unwrap();
    // Flying past: nothing.
    e.run_until(Tick(100 * 60));
    assert!(e.picture(0).tracks.is_empty());
    // Dip 1 km from the submarine: it hovers low and gains contact.
    e.submit(Command::Dip { unit: UnitId(1), lat: 55.021 * DEG, lon: 18.0 * DEG });
    e.run_until(Tick(100 * 20 * 60));
    let h = e.unit(UnitId(1)).unwrap();
    assert!(h.spd < super::navalops::DIP_SPEED && h.alt < super::navalops::DIP_ALT_MAX, "{h:?}");
    assert!(!e.picture(0).tracks.is_empty());
}

// --- Damage by compartment, calibration on documented cases (lot M10) ------------------------------

/// Beall's staying power (kg TNT) of a ship of `t` tonnes (staying-power-beall-v1).
fn beall(t: f64) -> f64 { 0.070 * crate::math::pow(t, 1.0 / 3.0) * 299.4 }

/// A warship's systems for the layout: two radars, a bow sonar, launchers fore, amidships and aft.
fn warship(seed: u64, dp: f64) -> (Unit, Hull, Fits, SensorModels, Arsenals) {
    let mut e = Engine::new(seed);
    e.spawn(mover(1, 0, 55.0, 18.0, 0.0, 0.0, 10.0)).unwrap();
    let mut sm = SensorModels::default();
    sm.0.push(test_sensor(SensorKind::Radar, AIR | SURFACE, 100_000.0, 2.0));
    sm.0.push(test_sensor(SensorKind::Radar, AIR | SURFACE, 40_000.0, 1.0));
    sm.0.push(test_sensor(SensorKind::SonarActive, SURFACE | SUBSURFACE, 20_000.0, 5.0));
    let mut f = Fits::default();
    f.0.insert(UnitId(1), vec![Fit { model: 0, on: true }, Fit { model: 1, on: true }, Fit { model: 2, on: true }]);
    let mut a = Arsenals::default();
    let l = |arcs: u16| Launcher { arcs, ..launcher(0, 8, 0, 2, 2) };
    a.0.insert(UnitId(1), super::weapons::Arsenal { launchers: vec![l(0xF00F), l(u16::MAX), l(0x0FF0)], stores: vec![], channels: 2 });
    (e.unit(UnitId(1)).unwrap(), Hull::new(dp), f, sm, a)
}

/// `n` anti-ship missile hits (TNT kg each) 30 s apart at random aspects, then `hours` of damage
/// control: (sunk, out of combat at the end, out of combat one hour after the first hit).
fn salvo(seed: u64, dp: f64, dc: f64, tnt: f64, n: u32, hours: f64) -> (bool, bool, bool) {
    let (mut u, mut h, mut f, sm, mut a) = warship(seed, dp);
    let mut log = EngageLog::default();
    let mut out_1h = false;
    let total = (hours * 3600.0) as u64;
    for s in 0..total {
        let t = Tick(s * 100);
        if s % 30 == 0 && (s / 30) < u64::from(n) {
            let rel = crate::math::wrap_pi(2.0 * crate::math::PI * crate::rng::uniform(seed, crate::rng::Stream::Kill, s, 77, 1));
            damage::hit(&mut u, &mut h, t, seed, tnt, rel, false, WeaponKind::Missile, &mut f, &sm, &mut a, &mut log, s);
        }
        if damage::evolve_one(&mut u, &mut h, dc, seed, t, &mut f, &sm, &mut a, &mut log) { return (true, true, true); }
        if s == 3600 { out_1h = h.out_of_combat(); }
    }
    (false, h.out_of_combat(), out_1h)
}

/// Mean number of hits needed (1..=6) for `goal` over `trials` seeds.
fn hits_needed(dp: f64, dc: f64, tnt: f64, hours: f64, trials: u64, goal: impl Fn((bool, bool, bool)) -> bool) -> f64 {
    let mut sum = 0.0;
    for seed in 0..trials {
        let n = (1..=6).find(|&n| goal(salvo(1000 + seed, dp, dc, tnt, n, hours))).unwrap_or(7);
        sum += f64::from(n);
    }
    sum / trials as f64
}

#[test]
fn published_sensor_places_override_the_rule() {
    // Lot M28 (point 1b.1): by the rule the first radar stands amidships (zone 2), the second fore
    // (zone 0), the bow sonar fore and low (zone 1). Published: first radar on the aft mast, sonar
    // amidships (a sonar stays below the waterline).
    let zone = |h: &Hull, i: u16| h.systems.iter().find(|s| s.kind == SysKind::Sensor(i)).map(|s| s.zone).unwrap();
    let (mut u, mut h, mut f, sm, mut a) = warship(5, 1000.0);
    let mut log = EngageLog::default();
    damage::hit(&mut u, &mut h, Tick(0), 5, 1.0, 0.5 * crate::math::PI, false, WeaponKind::Missile, &mut f, &sm, &mut a, &mut log, 0);
    assert_eq!((zone(&h, 0), zone(&h, 1), zone(&h, 2)), (2, 0, 1));
    let (_, mut h, f, sm, a) = warship(5, 1000.0);
    let places = damage::SensorPlaces([(UnitId(1), vec![(0, 3), (2, 1)])].into_iter().collect());
    damage::lay_out(&mut h, UnitId(1), &f, &sm, &a, &places);
    assert_eq!((zone(&h, 0), zone(&h, 1), zone(&h, 2)), (6, 0, 3));
    // A burst aft that wrecks the aft slice destroys the radar of the aft mast, not the others.
    let (mut u, _, mut f, sm, mut a) = warship(5, 1000.0);
    damage::hit(&mut u, &mut h, Tick(0), 5, 400.0, crate::math::PI, false, WeaponKind::Missile, &mut f, &sm, &mut a, &mut log, 1);
    let state = |i: u16| h.state_of(SysKind::Sensor(i)).unwrap();
    assert_eq!(state(0), SysState::Destroyed);
    assert_eq!((state(1), state(2)), (SysState::Ok, SysState::Ok));
    // The engine checks the places and keeps them in its saves.
    let mut e = Engine::new(5);
    e.spawn(mover(1, 0, 55.0, 18.0, 0.0, 0.0, 10.0)).unwrap();
    e.add_sensor_model(test_sensor(SensorKind::Radar, AIR | SURFACE, 100_000.0, 2.0));
    e.fit_sensors(UnitId(1), vec![Fit { model: 0, on: true }]).unwrap();
    assert!(e.set_sensor_places(UnitId(1), vec![(1, 0)]).is_err(), "no second sensor");
    assert!(e.set_sensor_places(UnitId(1), vec![(0, 4)]).is_err(), "four slices");
    e.set_sensor_places(UnitId(1), vec![(0, 3)]).unwrap();
    let back = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.sensor_places(UnitId(1)), &[(0, 3)]);
    // A save of format 46 has no places: read with none.
    let mut e = Engine::new(5);
    e.run_until(Tick(250));
    let snap = e.snapshot();
    let bytes = snap.to_bytes();
    let mut raw = lz4_flex::decompress_size_prepended(&bytes[20..]).unwrap();
    raw.truncate(raw.len() - super::save::tail_len(&snap, "sensor_places"));
    let mut old = bytes[..8].to_vec();
    old.extend_from_slice(&46u32.to_le_bytes());
    old.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    assert_eq!(Snapshot::from_bytes(&old).unwrap(), snap);
}

/// Damage-control quality of the navies of the reference cases (registry 26.79, decision of P of
/// 10/12/2026), as in storm-dbs `countries/` (class E): US Navy 1.5 (USS Stark and USS Samuel
/// B. Roberts saved by their damage control, Perry class), Russian Navy 0.7 (Moskva). The HMS
/// Sheffield is taken at 0.5 (Royal Navy of 1982, Type 42: deficiencies of the fire-fighting
/// equipment and of the readiness found by the Board of Inquiry, The National Archives DEFE 25/555;
/// the class is not in the base); the Israeli and Argentine navies at 1 (nothing published).
const DC_US: f64 = 1.5;
const DC_RU: f64 = 0.7;
const DC_SHEFFIELD: f64 = 0.5;

#[test]
fn compartment_damage_matches_the_sheffield_and_the_moskva_within_15_percent() {
    // HMS Sheffield (Type 42, 4 820 t): one Exocet AM39 (56.8 kg × 1.17 TNT) put her out of combat
    // (fire, no power, no fire main), lost six days later.
    let sheffield = hits_needed(beall(4820.0), DC_SHEFFIELD, 56.8 * 1.17, 1.5, 80, |r| r.2);
    // Moskva (Slava, 12 490 t): two Neptune (51.6 kg × 1.17 TNT) sank her within the day.
    let moskva = hits_needed(beall(12_490.0), DC_RU, 51.6 * 1.17, 24.0, 80, |r| r.0);
    eprintln!("Sheffield: {sheffield:.2} Exocet to put her out of combat; Moskva: {moskva:.2} Neptune to sink her");
    // Registry 26.79 (10/12/2026): Sheffield 1.09, Moskva 2.09.
    assert!((sheffield - 1.0).abs() <= 0.15, "Sheffield {sheffield}");
    assert!((moskva - 2.0).abs() <= 0.30, "Moskva {moskva}");
}

/// Point 3.8 (hypotheses H2): bursts `(kg TNT, under the keel, kind)` 60 s apart on a ship of
/// staying power `dp`, then `hours` of damage control: (sunk, out of combat at the end, keel
/// broken).
fn bursts(seed: u64, dp: f64, dc: f64, list: &[(f64, bool, WeaponKind)], hours: f64) -> (bool, bool, bool) {
    let (mut u, mut h, mut f, sm, mut a) = warship(seed, dp);
    let mut log = EngageLog::default();
    let total = (hours * 3600.0) as u64;
    for s in 0..total {
        let t = Tick(s * 100);
        if s % 60 == 0 && let Some(&(tnt, below, kind)) = list.get((s / 60) as usize) {
            let rel = crate::math::wrap_pi(2.0 * crate::math::PI * crate::rng::uniform(seed, crate::rng::Stream::Kill, s, 77, 1));
            damage::hit(&mut u, &mut h, t, seed, tnt, rel, below, kind, &mut f, &sm, &mut a, &mut log, s);
        }
        if damage::evolve_one(&mut u, &mut h, dc, seed, t, &mut f, &sm, &mut a, &mut log) { return (true, true, h.keel); }
    }
    (false, h.out_of_combat(), h.keel)
}

#[test]
fn compartment_damage_matches_the_six_reference_cases_in_70_percent_of_the_draws() {
    // Registry 26.79 (criterion of P of 09/12/2026): each case ends as it did (lost or saved) in at
    // least 70 % of 100 draws (deterministic seeds: 1000 + i for the two calibration cases, as
    // `hits_needed`, 2000 + i for the others, as `share_of`).
    const N: u64 = 100;
    let share = |f: &dyn Fn(u64) -> bool, from: u64| (0..N).filter(|&i| f(from + i)).count() as f64 / N as f64;
    // USS Stark (FFG-31, Perry class, 4 100 t full load), 17/05/1987: two Exocet AM39, one warhead
    // burst (56.8 kg × 1.17 TNT); fire, out of action, saved (Wikipedia « USS Stark incident »).
    let stark = share(&|s| !bursts(s, beall(4100.0), DC_US, &[(56.8 * 1.17, false, WeaponKind::Missile)], 24.0).0, 2000);
    // USS Samuel B. Roberts (FFG-58, 4 100 t), 14/04/1988: a moored mine of 250 lb of TNT (113 kg)
    // against the hull, keel broken, engine room flooded, saved after five hours of damage
    // control (USNI News, B. Peniston, 22/05/2015; Wikipedia).
    let sbr_run = |s| bursts(s, beall(4100.0), DC_US, &[(113.0, true, WeaponKind::Mine)], 24.0);
    let sbr = share(&|s| !sbr_run(s).0, 2000);
    let sbr_keel = share(&|s| sbr_run(s).2, 2000);
    // INS Eilat (2 570 t full load), 21/10/1967: two P-15 (454 kg warhead) did not sink her
    // within the hour; a third amidships did, two minutes later (Wikipedia).
    let eilat2 = share(&|s| !bursts(s, beall(2570.0), 1.0, &[(454.0, false, WeaponKind::Missile); 2], 1.0).0, 2000);
    let eilat3 = share(&|s| bursts(s, beall(2570.0), 1.0, &[(454.0, false, WeaponKind::Missile); 3], 1.0).0, 2000);
    // HMS Sheffield: one Exocet, out of combat within the hour (lost six days later under tow).
    let sheffield = share(&|s| salvo(s, beall(4820.0), DC_SHEFFIELD, 56.8 * 1.17, 1, 1.5).2, 1000);
    // Moskva: two Neptune, sunk within the day.
    let moskva = share(&|s| salvo(s, beall(12_490.0), DC_RU, 51.6 * 1.17, 2, 24.0).0, 1000);
    // ARA General Belgrano (12 242 t full load), 02/05/1982: two Mk 8 torpedoes (363 kg of Torpex
    // each, × 1.5 TNT), power lost, abandoned after 20 min, sunk (Wikipedia).
    let belgrano = share(&|s| bursts(s, beall(12_242.0), 1.0, &[(363.0 * 1.5, true, WeaponKind::Torpedo); 2], 4.0).0, 2000);
    eprintln!("Stark saved {stark:.2}; Samuel B. Roberts saved {sbr:.2} (keel broken {sbr_keel:.2}); Eilat afloat after two P-15 {eilat2:.2}, \
               sunk by three {eilat3:.2}; Sheffield out of combat {sheffield:.2}; Moskva sunk {moskva:.2}; Belgrano sunk {belgrano:.2}");
    // Before registry 26.79 (09/12/2026): 0.35, 0.00, 0.00, 1.00, 0.87, 0.67, 1.00. After (10/12/2026):
    // 1.00, 1.00, 0.75, 0.72, 0.91, 0.75, 1.00.
    for (case, rate) in [("Stark saved", stark), ("Samuel B. Roberts saved", sbr), ("Samuel B. Roberts keel broken", sbr_keel),
                         ("Eilat afloat after two hits", eilat2), ("Eilat sunk by three hits", eilat3), ("Sheffield out of combat", sheffield),
                         ("Moskva sunk", moskva), ("General Belgrano sunk", belgrano)] {
        assert!(rate >= 0.7, "{case}: {rate:.2} of the draws, 0.70 at least");
    }
}

#[test]
fn weather_shapes_survive_a_save_and_format_33_is_read() {
    use crate::time::Tick;
    use crate::weather::{Conditions, Front, FrontKind, Precip, Shape, Timeline, Weather, Zone};
    let rain = Conditions { precip: Precip::Rain, precip_rate: 5.0, ..Conditions::default() };
    let shape = Shape { edge: 30_000.0, showers: 0.7, cell: 20_000.0,
                        front: Some(Front { kind: FrontKind::Cold, line: vec![(54.0 * DEG, 14.0 * DEG), (58.0 * DEG, 15.0 * DEG)], behind: 100_000.0, ahead: 20_000.0 }) };
    let mut e = world(3, 1);
    e.set_weather(Weather { default: Timeline(vec![(Tick(0), Conditions::default())]),
                            zones: vec![Zone { name: "front".into(), polygon: vec![], timeline: Timeline(vec![(Tick(0), rain)]), drift: Some((1.5, 8.0)), shape: shape.clone() }] });
    let b = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(b.weather().zones[0].shape, shape);
    assert_eq!(b.fingerprint(), e.fingerprint());
    // A format 33 save is the same image without the trailing list of shapes.
    let plain = world(3, 1);
    let raw = v37_raw(&plain.snapshot());
    let mut old = b"STORMSAV".to_vec();
    old.extend_from_slice(&33u32.to_le_bytes());
    old.extend_from_slice(&lz4_flex::compress_prepend_size(&raw[..raw.len() - 8]));
    let s = Snapshot::from_bytes(&old).unwrap();
    assert!(s.weather_shapes.is_empty());
    assert_eq!(Engine::from_snapshot(&s).unwrap().fingerprint(), plain.fingerprint());
}

/// Point 3.17 (Test 1 Naval, 02/12/2026): a ship is hit across the width of its hull seen from the
/// munition's track (ship-hit-v1), no longer within a fixed 12 m radius.
#[test]
fn a_ship_is_hit_across_its_hull() {
    use super::weapons::{ship_hit_radius, HIT_RADIUS_SURFACE};
    let half_pi = crate::math::PI / 2.0;
    // A 105 m corvette taken broadside: half its length.
    assert!((ship_hit_radius(105.0, 0.0, half_pi) - 52.5).abs() < 1e-6);
    // Bow-on: half its beam (105 / 8 / 2 = 6.6 m), never under the former radius.
    assert_eq!(ship_hit_radius(105.0, 0.0, 0.0), HIT_RADIUS_SURFACE);
    // At 45 degrees, in between.
    let r = ship_hit_radius(105.0, 0.0, half_pi / 2.0);
    assert!(r > 35.0 && r < 45.0, "{r}");
}


// ---- Mission links (point 7.4) ----

use super::missions::{ChainLink, LinkOn, MissionEventKind, MissionLinks};

fn chain(mission: u32, on: LinkOn, delay_s: u64, take_units: bool) -> Option<ChainLink> { Some(ChainLink { mission, on, delay: Tick(delay_s * 100), take_units }) }

/// Side 1's aircraft of the test world (1003, 1007), the first held on the ground at its base.
fn linked_world() -> Engine {
    let mut e = world(8, 9);
    e.submit(Command::HoldOnGround { unit: UnitId(1007), until: Tick(100 * 3600 * 10) });
    e.step();
    e
}

#[test]
fn a_chained_mission_waits_holds_its_units_then_starts_and_takes_the_units_of_the_first() {
    let mut e = linked_world();
    let (a, b) = (1 << 24 | 1, 1 << 24 | 2);
    let at = e.unit(UnitId(1003)).unwrap();
    // A: a recon over the first aircraft (in the zone until its bingo fuel since point 26.29,
    // well within the hour of the loop below, then home: done).
    e.define_mission(a, 1, "RECCE", MissionKind::Recon { zone: Zone { lat: at.lat, lon: at.lon, radius: 20_000.0 } }).unwrap();
    e.define_mission(b, 1, "CAP", MissionKind::AirPatrol { zone: zone(54.6, 14.9, 30.0), alt: 6000.0 }).unwrap();
    e.set_mission_links(b, MissionLinks { after: chain(a, LinkOn::Done, 120, true), ..Default::default() }).unwrap();
    assert_eq!(e.missions()[&b].state, MissionState::Waiting);
    assert_eq!(e.missions()[&b].started, None);
    assert!(e.link_can_fire(b));
    e.submit(Command::AssignMission { unit: UnitId(1003), mission: a });
    e.submit(Command::AssignMission { unit: UnitId(1007), mission: b });
    e.run_until(Tick(e.tick().0 + 200));
    // B's own aircraft is held on the ground at its base.
    assert_eq!(e.mission_of(UnitId(1007)), Some(b));
    assert_eq!(e.unit(UnitId(1007)).unwrap().task, Task::Grounded { until: decks::AWAITING });
    let mut done = None;
    for _ in 0..3600 {
        e.run_until(Tick(e.tick().0 + 100));
        if done.is_none() && e.missions()[&a].state == MissionState::Done { done = e.missions()[&a].ended; }
        if e.missions()[&b].state == MissionState::Active { break; }
        assert_eq!(e.missions()[&b].state, MissionState::Waiting);
        assert!(matches!(e.unit(UnitId(1007)).unwrap().task, Task::Grounded { .. }), "held while waiting");
    }
    let done = done.expect("the recon ends");
    let started = e.missions()[&b].started.expect("B started");
    assert!(started.0 >= done.0 + 120 * 100 && started.0 <= done.0 + 122 * 100, "{done:?} {started:?}");
    assert_eq!(e.missions()[&a].last_units, vec![UnitId(1003)]);
    assert!(e.mission_events().iter().any(|v| v.mission == b && v.kind == MissionEventKind::Started { by: Some(a) }));
    // The recon's aircraft joins B; B's own takes off.
    e.run_until(Tick(e.tick().0 + 300));
    assert_eq!(e.mission_of(UnitId(1003)), Some(b));
    assert!(!matches!(e.unit(UnitId(1007)).unwrap().task, Task::Grounded { .. }), "{:?}", e.unit(UnitId(1007)));
    assert_eq!(e.missions()[&b].legs.len(), 2);
}

/// One aircraft of the test world on a recon over its own base (in the zone at once): seconds
/// spent in the zone until its leg ends, whether it went home then, and its fuel and bingo fuel
/// at that moment. `drone`: marked as an uncrewed aircraft (registry 26.71).
fn recon_station(alt: f64, fuel: f64, drone: bool) -> (f64, bool, f64, f64) {
    use super::missions::RECON_LOOK_S;
    let mut e = world(4, 9);
    let id = UnitId(1003);
    let ent = e.index[&id];
    e.world.get_mut::<Unit>(ent).unwrap().fuel = fuel;
    if drone { e.set_gnss_drone(id); }
    e.submit(Command::SetAltitude { unit: id, alt });
    let at = e.unit(id).unwrap();
    let m = 1 << 24 | 1;
    e.define_mission(m, 1, "RECCE", MissionKind::Recon { zone: Zone { lat: at.lat, lon: at.lon, radius: 20_000.0 } }).unwrap();
    e.submit(Command::AssignMission { unit: id, mission: m });
    let mut entered: Option<Tick> = None;
    for _ in 0..(12 * 3600) {
        e.run_until(Tick(e.tick().0 + 100));
        // (Its only leg ended, the mission is done and its legs are cleared.)
        if e.missions()[&m].state == MissionState::Done {
            let u = e.unit(id).unwrap();
            let Motion::Air(i) = u.motion else { unreachable!() };
            let bingo = super::motion::bingo_fuel(&e.world.resource::<super::AirModels>().0[i as usize], &u);
            let s = (e.missions()[&m].ended.unwrap().0 - entered.expect("in the zone").0) as f64 * crate::time::TICK_S;
            return (s, u.task == Task::ReturnToBase, u.fuel, bingo);
        }
        let Some(leg) = e.missions()[&m].legs.get(&id).copied() else { continue };
        if entered.is_none() && leg.wp == 1 { entered = Some(leg.since); }
        // Point 26.29: still over the zone well past the old 10-min look.
        if let Some(t0) = entered && (e.tick().0 - t0.0) as f64 * crate::time::TICK_S > 2.0 * RECON_LOOK_S {
            assert_eq!(e.missions()[&m].state, MissionState::Active);
            assert_ne!(e.unit(id).unwrap().task, Task::ReturnToBase);
        }
    }
    panic!("the recon never ends");
}

/// Point 26.29 (decision of P, 05/12/2026): a recon aircraft stays over the zone until its fuel to
/// go home, `RECON_STATION_S` at most, instead of the 10 min of a ship or a ground unit.
#[test]
fn a_recon_aircraft_stays_on_station_until_bingo_or_two_hours() {
    use super::missions::{RECON_LOOK_S, RECON_STATION_S};
    // Short endurance (half its fuel, low): home at its bingo fuel, well after 10 min.
    let (s, home, fuel, bingo) = recon_station(3000.0, 1500.0, false);
    assert!(home && s > 2.0 * RECON_LOOK_S && s < RECON_STATION_S, "{s} {fuel} {bingo}");
    assert!(fuel <= bingo * 1.05 + 1.0, "{s} {fuel} {bingo}");
    // Long endurance (full, high): the 2-h cap ends the station, with fuel to spare.
    let (s, home, fuel, bingo) = recon_station(12_000.0, 3200.0, false);
    assert!(home && (s - RECON_STATION_S).abs() <= 2.0, "{s} {fuel} {bingo}");
    assert!(fuel > bingo * 1.05, "{s} {fuel} {bingo}");
}

/// Registry 26.71 (decision of P of 13/12/2026): a drone on a recon has no 2-h cap; it stays over
/// the zone until its fuel to go home, where the same aircraft manned leaves at 2 h.
#[test]
fn a_recon_drone_stays_on_station_beyond_two_hours_until_bingo() {
    use super::missions::RECON_STATION_S;
    let (s, home, fuel, bingo) = recon_station(12_000.0, 3200.0, true);
    assert!(home && s > RECON_STATION_S + 60.0, "{s} {fuel} {bingo}");
    assert!(fuel <= bingo * 1.05 + 1.0, "{s} {fuel} {bingo}");
}

#[test]
fn a_chain_on_failure_starts_and_linked_cancellations_cascade() {
    let mut e = linked_world();
    let [a, b, c, d, x] = [1, 2, 3, 4, 5].map(|n| 1 << 24 | n);
    let z = zone(54.6, 14.9, 20.0);
    e.define_mission(a, 1, "A", MissionKind::Recon { zone: z }).unwrap();
    for (id, name) in [(b, "B"), (c, "C"), (d, "D"), (x, "X")] { e.define_mission(id, 1, name, MissionKind::AirPatrol { zone: z, alt: 6000.0 }).unwrap(); }
    e.set_mission_links(b, MissionLinks { after: chain(a, LinkOn::Failed, 0, false), ..Default::default() }).unwrap();
    e.set_mission_links(c, MissionLinks { cancel_with: Some(a), ..Default::default() }).unwrap();
    e.set_mission_links(d, MissionLinks { after: chain(c, LinkOn::Ended, 0, false), cancel_with: Some(c), ..Default::default() }).unwrap();
    e.set_mission_links(x, MissionLinks { after: chain(a, LinkOn::Done, 0, false), ..Default::default() }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1003), mission: a });
    e.run_until(Tick(e.tick().0 + 300));
    assert_eq!(e.missions()[&a].state, MissionState::Active);
    // A's only aircraft is lost: A fails.
    let ent = e.index[&UnitId(1003)];
    e.world.get_mut::<Unit>(ent).unwrap().alive = false;
    e.run_until(Tick(e.tick().0 + 300));
    assert_eq!(e.missions()[&a].state, MissionState::Failed);
    assert_eq!(e.missions()[&b].state, MissionState::Active, "chained on failure");
    assert_eq!(e.missions()[&c].state, MissionState::Cancelled, "cancelled with A");
    assert_eq!(e.missions()[&d].state, MissionState::Cancelled, "cancelled with C, though waiting");
    assert_eq!(e.missions()[&x].state, MissionState::Waiting, "a chain on success never fires");
    assert!(!e.link_can_fire(x));
    let ev = e.mission_events();
    assert!(ev.iter().any(|v| v.mission == c && v.kind == MissionEventKind::LinkedCancel { by: a }));
    assert!(ev.iter().any(|v| v.mission == d && v.kind == MissionEventKind::LinkedCancel { by: c }));
}

#[test]
fn links_are_checked_journaled_and_saved() {
    let mut e = world(8, 9);
    let z = zone(54.6, 14.9, 20.0);
    let initial = e.snapshot();
    let [a, b, c] = [1, 2, 3].map(|n| 1 << 24 | n);
    for id in [a, b, c] { e.submit(Command::DefineMission { id, side: 1, kind: MissionKind::AirPatrol { zone: z, alt: 6000.0 } }); }
    e.step(); e.step();
    e.submit(Command::SetMissionLinks { id: b, links: MissionLinks { after: chain(a, LinkOn::Done, 60, false), ..Default::default() } });
    e.submit(Command::SetMissionLinks { id: c, links: MissionLinks { after: chain(b, LinkOn::Ended, 0, true), coord: Some(1 << 24 | 1), ..Default::default() } });
    e.step(); e.step();
    assert_eq!((e.missions()[&b].state, e.missions()[&c].state), (MissionState::Waiting, MissionState::Waiting));
    // Loops, self links, other side, a foreign group, an unknown mission: refused.
    assert!(e.set_mission_links(a, MissionLinks { after: chain(c, LinkOn::Done, 0, false), ..Default::default() }).unwrap_err().contains("loops"));
    assert!(e.set_mission_links(a, MissionLinks { cancel_with: Some(a), ..Default::default() }).is_err());
    e.set_mission_links(a, MissionLinks { cancel_with: Some(b), ..Default::default() }).unwrap();
    assert!(e.set_mission_links(b, MissionLinks { after: chain(a, LinkOn::Done, 60, false), cancel_with: Some(a), ..Default::default() }).unwrap_err().contains("loops"));
    e.define_mission(7, 0, "blue", MissionKind::Recon { zone: z }).unwrap();
    assert!(e.set_mission_links(a, MissionLinks { cancel_with: Some(7), ..Default::default() }).unwrap_err().contains("other side"));
    assert!(e.set_mission_links(a, MissionLinks { coord: Some(1), ..Default::default() }).is_err());
    assert!(e.set_mission_links(a, MissionLinks { cancel_with: Some(99), ..Default::default() }).is_err());
    // An active mission with units cannot start waiting; taking the chain off a waiting one starts it.
    e.submit(Command::AssignMission { unit: UnitId(1003), mission: a });
    e.step(); e.step();
    assert!(e.set_mission_links(a, MissionLinks { after: chain(c, LinkOn::Done, 0, false), ..Default::default() }).is_err());
    e.submit(Command::SetMissionLinks { id: c, links: MissionLinks { coord: Some(1 << 24 | 1), ..Default::default() } });
    e.step(); e.step();
    assert_eq!(e.missions()[&c].state, MissionState::Active);
    assert!(e.mission_events().iter().any(|v| v.mission == c && v.kind == MissionEventKind::Started { by: None }));
    // A refused order is journaled too, and rejected again in a replay.
    e.submit(Command::SetMissionLinks { id: a, links: MissionLinks { after: chain(a, LinkOn::Done, 0, false), ..Default::default() } });
    e.run_until(Tick(e.tick().0 + 500));
    let r = Engine::replay(&initial, e.journal(), e.tick(), &test_land(), None).unwrap();
    // (The links set above through the API, not by orders, are not in the journal.)
    for id in [b, c] { assert_eq!(r.missions()[&id], e.missions()[&id]); }
    assert_eq!(r.mission_events(), e.mission_events());
    // Saved and read back.
    let back = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.missions(), e.missions());
    assert_eq!(back.mission_events(), e.mission_events());
    assert_eq!(back.snapshot(), e.snapshot());
}

/// Image of `s` in the layout of format 37 (missions without links), uncompressed.
fn v37_raw(s: &Snapshot) -> Vec<u8> {
    #[derive(serde::Serialize)]
    struct OldRec { id: u32, side: u8, name: String, kind: MissionKind, state: MissionState, created: Tick, legs: std::collections::BTreeMap<UnitId, missions::Leg>, had: u32 }
    #[derive(serde::Serialize)]
    struct OldPlans<'a> { objectives: &'a Vec<Objective>, phases: &'a std::collections::BTreeMap<u8, u32>, missions: std::collections::BTreeMap<u32, OldRec>,
        assigned: &'a std::collections::BTreeMap<UnitId, u32>, reflexes: &'a reflexes::Reflexes }
    fn old_plans(p: &missions::Plans) -> OldPlans<'_> {
        OldPlans { objectives: &p.objectives, phases: &p.phases, assigned: &p.assigned, reflexes: &p.reflexes,
            missions: p.missions.iter().map(|(k, m)| (*k, OldRec { id: m.id, side: m.side, name: m.name.clone(), kind: m.kind, state: m.state, created: m.created, legs: m.legs.clone(), had: m.had })).collect() }
    }
    let mut raw = Vec::new();
    raw.extend(bincode::serialize(&s.seed).unwrap());
    raw.extend(bincode::serialize(&s.tick).unwrap());
    raw.extend(bincode::serialize(&s.units).unwrap());
    raw.extend(bincode::serialize(&s.next_seq).unwrap());
    raw.extend(bincode::serialize(&s.pending).unwrap());
    raw.extend(bincode::serialize(&s.journal).unwrap());
    raw.extend(bincode::serialize(&s.stats).unwrap());
    raw.extend(bincode::serialize(&s.air_models).unwrap());
    raw.extend(bincode::serialize(&s.weather).unwrap());
    raw.extend(bincode::serialize(&s.sea_models).unwrap());
    raw.extend(bincode::serialize(&s.ground_models).unwrap());
    raw.extend(bincode::serialize(&s.epoch).unwrap());
    raw.extend(bincode::serialize(&s.routes).unwrap());
    raw.extend(bincode::serialize(&s.sensor_models).unwrap());
    raw.extend(bincode::serialize(&s.fits).unwrap());
    raw.extend(bincode::serialize(&s.pictures).unwrap());
    raw.extend(bincode::serialize(&s.signatures).unwrap());
    raw.extend(bincode::serialize(&s.weapon_models).unwrap());
    raw.extend(bincode::serialize(&s.arsenals).unwrap());
    raw.extend(bincode::serialize(&s.munitions).unwrap());
    raw.extend(bincode::serialize(&s.engagements).unwrap());
    raw.extend(bincode::serialize(&s.harms).unwrap());
    raw.extend(bincode::serialize(&s.jammers).unwrap());
    raw.extend(bincode::serialize(&s.hulls).unwrap());
    raw.extend(bincode::serialize(&s.roe).unwrap());
    raw.extend(bincode::serialize(&s.threats).unwrap());
    raw.extend(bincode::serialize(&s.drives).unwrap());
    raw.extend(bincode::serialize(&s.broken_bridges).unwrap());
    raw.extend(bincode::serialize(&s.ground_masses).unwrap());
    raw.extend(bincode::serialize(&s.formations).unwrap());
    raw.extend(bincode::serialize(&s.battlefield).unwrap());
    raw.extend(bincode::serialize(&s.vehicles).unwrap());
    raw.extend(bincode::serialize(&s.direct_models).unwrap());
    raw.extend(bincode::serialize(&s.batteries).unwrap());
    raw.extend(bincode::serialize(&s.comms).unwrap());
    raw.extend(bincode::serialize(&s.ai).unwrap());
    raw.extend(bincode::serialize(&old_plans(&s.plans)).unwrap());
    raw.extend(bincode::serialize(&s.attacks).unwrap());
    raw.extend(bincode::serialize(&s.off_road).unwrap());
    raw.extend(bincode::serialize(&s.doctrine).unwrap());
    raw.extend(bincode::serialize(&s.realism).unwrap());
    raw.extend(bincode::serialize(&s.domain_roe).unwrap());
    raw.extend(bincode::serialize(&s.level_emcon).unwrap());
    raw.extend(bincode::serialize(&s.structures).unwrap());
    raw.extend(bincode::serialize(&s.airbases).unwrap());
    raw.extend(bincode::serialize(&s.loiter).unwrap());
    raw.extend(bincode::serialize(&s.logistics).unwrap());
    raw.extend(bincode::serialize(&s.decks).unwrap());
    raw.extend(bincode::serialize(&s.ends).unwrap());
    raw.extend(bincode::serialize(&s.naval).unwrap());
    raw.extend(bincode::serialize(&s.space).unwrap());
    raw.extend(bincode::serialize(&s.intel).unwrap());
    raw.extend(bincode::serialize(&s.gnss).unwrap());
    raw.extend(bincode::serialize(&s.satcom).unwrap());
    raw.extend(bincode::serialize(&s.early_warning).unwrap());
    raw.extend(bincode::serialize(&s.counter_space).unwrap());
    raw.extend(bincode::serialize(&s.geopolitics).unwrap());
    raw.extend(bincode::serialize(&s.cyber).unwrap());
    raw.extend(bincode::serialize(&s.weather_shapes).unwrap());
    raw.extend(bincode::serialize(&s.shapes).unwrap());
    raw.extend(bincode::serialize(&s.weapon_doctrine).unwrap());
    raw.extend(bincode::serialize(&s.mine_settings).unwrap());
    raw
}

#[test]
fn a_format_37_save_is_read_with_unlinked_missions() {
    let mut e = world(8, 9);
    e.define_mission(1 << 24 | 1, 1, "CAP", MissionKind::AirPatrol { zone: zone(54.6, 14.9, 20.0), alt: 6000.0 }).unwrap();
    e.submit(Command::AssignMission { unit: UnitId(1003), mission: 1 << 24 | 1 });
    e.run_until(Tick(300));
    let s = e.snapshot();
    let raw = v37_raw(&s);
    let mut bytes = b"STORMSAV".to_vec();
    bytes.extend_from_slice(&37u32.to_le_bytes());
    bytes.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    let back = Snapshot::from_bytes(&bytes).unwrap();
    let m = &back.plans.missions[&(1 << 24 | 1)];
    assert_eq!((m.state, m.legs.len(), m.links, m.started), (MissionState::Active, 1, MissionLinks::default(), Some(Tick(0))));
    assert_eq!(back.units, s.units);
}

/// Point 7.4: a coordination group named by an order is rebuilt by a replay (same names, same state).
#[test]
fn coordination_group_names_are_journaled() {
    use super::missions::{coord_name_bytes, coord_name_str};
    let mut e = world(8, 9);
    let initial = e.snapshot();
    assert_eq!(coord_name_str(&coord_name_bytes("  alpha ")), "alpha");
    assert_eq!(coord_name_str(&coord_name_bytes(&"é".repeat(40))).len(), 32);
    e.submit(Command::DefineCoordGroup { side: 1, name: coord_name_bytes("alpha") });
    e.submit(Command::DefineCoordGroup { side: 1, name: coord_name_bytes("alpha") });
    e.submit(Command::DefineCoordGroup { side: 1, name: coord_name_bytes("bravo") });
    e.submit(Command::DefineCoordGroup { side: 1, name: [0; 32] });
    e.run_until(Tick(e.tick().0 + 300));
    let names: Vec<_> = e.coord_groups().values().map(|g| g.name.clone()).collect();
    assert_eq!(names, ["alpha", "bravo"]);
    let r = Engine::replay(&initial, e.journal(), e.tick(), &test_land(), None).unwrap();
    assert_eq!(r.coord_groups(), e.coord_groups());
    assert_eq!(r.snapshot(), e.snapshot());
}

// --- Unmanned underwater vehicles (lot P17, point 24.8) ------------------------------------------

pub(super) fn uuv_model(endurance: f64) -> crate::naval::SeaModel {
    let i = crate::uuv::UuvInputs { diameter: 0.19, v_max: 2.31, range: Some(67_000.0 * endurance / 36_000.0), endurance: Some(endurance), speed: None, energy: None };
    crate::uuv::UuvPlant::fit(&i).unwrap().sea_model(1.85, 100.0)
}

#[test]
fn a_submerged_uuv_keeps_to_its_route_out_of_its_operator_link_and_rejoins_at_the_surface() {
    let mut e = Engine::new(24);
    let vhf = e.add_comm_model(comm(CommRole::Voice, 1, 185_000.0, 1, 2));
    let op = e.add_comm_model(super::comms::operator_link());
    let m = e.add_sea_model(uuv_model(36_000.0));
    // Unit 1: the mother ship (operator terminal); unit 2: the UUV 2 km away, diving to 50 m.
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(UnitSpec { id: UnitId(2), side: 0, platform: 0, lat: 55.018 * DEG, lon: 20.0 * DEG, alt: -50.0, hdg: 0.0, max_speed: 2.31,
                       motion: Motion::Sea(m), spd: 0.0, fuel: 0.0, home: None }).unwrap();
    e.fit_comms(UnitId(1), vec![fit(vhf)]).unwrap();
    e.fit_comms(UnitId(2), vec![fit(op)]).unwrap();
    let u0 = e.unit(UnitId(2)).unwrap();
    let (lat1, lon1) = motion::destination(u0.lat, u0.lon, 0.0, 4_000.0);
    e.submit(Command::Goto { unit: UnitId(2), lat: lat1, lon: lon1, speed: 1.86 });
    e.run_until(Tick(100 * 600));
    // Submerged: out of the network, still on its route.
    assert!(e.comms().reach(0, UnitId(2)).is_none(), "{:?}", e.comms().nets);
    assert!(matches!(e.unit(UnitId(2)).unwrap().task, Task::Goto { .. }));
    e.run_until(Tick(100 * 3600));
    let u = e.unit(UnitId(2)).unwrap();
    assert!(motion::distance(u.lat, u.lon, lat1, lon1) < 50.0 && u.task == Task::Idle, "{u:?}");
    assert!(u.battery > 0.0 && u.battery < e.sea_model(m).unwrap().battery_max);
    // Surfacing near the mother ship: back on the side's network through the operator link.
    e.submit(Command::SetAltitude { unit: UnitId(2), alt: 0.0 });
    e.run_until(Tick(100 * 3600 + 100 * 300));
    assert!(e.unit(UnitId(2)).unwrap().alt > -2.0);
    assert!(e.comms().reach(0, UnitId(2)).is_some(), "{:?}", e.comms().nets);
}

#[test]
fn a_uuv_stops_when_its_battery_is_empty() {
    let mut e = Engine::new(24);
    // A 10-minute battery at the published speed: about 1.1 km, then the vehicle stops short.
    let m = e.add_sea_model(uuv_model(600.0));
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 0, lat: 55.0 * DEG, lon: 20.0 * DEG, alt: -30.0, hdg: 0.0, max_speed: 2.31,
                       motion: Motion::Sea(m), spd: 0.0, fuel: 0.0, home: None }).unwrap();
    let u0 = e.unit(UnitId(1)).unwrap();
    let (lat1, lon1) = motion::destination(u0.lat, u0.lon, 0.0, 5_000.0);
    e.submit(Command::Goto { unit: UnitId(1), lat: lat1, lon: lon1, speed: 1.86 });
    e.run_until(Tick(100 * 3600));
    let u = e.unit(UnitId(1)).unwrap();
    let run = motion::distance(u0.lat, u0.lon, u.lat, u.lon);
    assert_eq!(u.battery, 0.0);
    assert!(u.spd < 0.01 && run > 900.0 && run < 1_400.0, "{} m, {u:?}", run);
}

#[test]
fn a_uuv_with_a_flat_battery_floats_up_to_the_surface() {
    let mut e = Engine::new(24);
    // A 10-minute battery: the vehicle runs out about 1.1 km out at 30 m, then rises.
    let m = e.add_sea_model(uuv_model(600.0));
    assert!(e.sea_model(m).unwrap().battery_only());
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 0, lat: 55.0 * DEG, lon: 20.0 * DEG, alt: -30.0, hdg: 0.0, max_speed: 2.31,
                       motion: Motion::Sea(m), spd: 0.0, fuel: 0.0, home: None }).unwrap();
    let u0 = e.unit(UnitId(1)).unwrap();
    let (lat1, lon1) = motion::destination(u0.lat, u0.lon, 0.0, 5_000.0);
    e.submit(Command::Goto { unit: UnitId(1), lat: lat1, lon: lon1, speed: 1.86 });
    e.run_until(Tick(100 * 590));
    assert!(e.unit(UnitId(1)).unwrap().alt < -29.0, "still at its depth while the battery lasts");
    e.run_until(Tick(100 * 3600));
    let u = e.unit(UnitId(1)).unwrap();
    assert_eq!(u.battery, 0.0);
    assert!(u.alt == 0.0 && u.spd < 0.01 && sense::domain_of(&u) == SURFACE, "{u:?}");
    // A manned submarine on a flat battery stays deep (the Kilo has diesels).
    let k = e.add_sea_model(crate::naval::test_kilo());
    assert!(!e.sea_model(k).unwrap().battery_only());
}

// --- Side-scan survey by UUVs (point 24.28) ------------------------------------------------------

/// Sea of uniform depth for the side-scan tests.
pub(super) struct Floor(pub f64);
impl crate::acoustic::OceanEnv for Floor {
    fn profile(&self, _lat: f64, _lon: f64, _month: u32) -> Vec<(f64, f64)> { vec![(0.0, 1450.0), (self.0, 1450.0)] }
    fn identity(&self) -> u64 { self.0 as u64 }
}

pub(super) fn side_scan_model() -> SensorModel {
    SensorModel { accuracy_range: 0.1, accuracy_angle: crate::uuv::SideScan::HIGH_FREQUENCY.beamwidth, ..test_sensor(SensorKind::SideScan, 0, 50.0, 1.0) }
}

/// A UUV of side 1 at `depth` metres running 2 km north at 1.86 m/s in `water` metres of water,
/// over ground mines of side 0 laid 1 km north at the given offsets east of its track (m).
/// Returns the engine after the run and the mine ids.
pub(super) fn side_scan_run(seed: u64, water: f64, depth: f64, offsets: &[f64]) -> (Engine, Vec<u32>) {
    let mut e = Engine::new(seed);
    e.set_ocean(std::sync::Arc::new(Floor(water)));
    let m = e.add_sea_model(uuv_model(36_000.0));
    let mine = e.add_weapon_model(test_mine());
    let ss = e.add_sensor_model(side_scan_model());
    e.spawn(UnitSpec { id: UnitId(7), side: 1, platform: 0, lat: 55.0 * DEG, lon: 18.0 * DEG, alt: -depth, hdg: 0.0, max_speed: 2.31,
                       motion: Motion::Sea(m), spd: 1.86, fuel: 0.0, home: None }).unwrap();
    e.fit_sensors(UnitId(7), vec![Fit { model: ss, on: true }]).unwrap();
    let (la, lo) = motion::destination(55.0 * DEG, 18.0 * DEG, 0.0, 1_000.0);
    let ids: Vec<u32> = offsets.iter().map(|&x| {
        let (ml, mo) = motion::destination(la, lo, 0.5 * crate::math::PI, x);
        // Never armed: the test looks at the survey only.
        e.world.resource_mut::<super::navalops::NavalOps>().add_mine(0, mine, ml, mo, water, Tick(u64::MAX), UnitId(u32::MAX))
    }).collect();
    let (gl, go) = motion::destination(55.0 * DEG, 18.0 * DEG, 0.0, 2_000.0);
    e.submit(Command::Goto { unit: UnitId(7), lat: gl, lon: go, speed: 1.86 });
    e.run_until(Tick(100 * 1500));
    (e, ids)
}

pub(super) fn known_to(e: &Engine, side: u8, mine: u32) -> bool { e.naval_ops().mines.get(&mine).is_some_and(|m| m.known & (1 << side) != 0) }

#[test]
fn a_uuv_side_scan_finds_the_mines_in_its_swath_only() {
    // 30 m of water, sonar 5 m above the sand: 30 m to starboard and 20 m to port are in the
    // swath; 120 m is beyond the 50 m range; 3 m lies in the nadir gap.
    let (e, ids) = side_scan_run(1, 30.0, 25.0, &[30.0, -20.0, 120.0, 3.0]);
    let u = e.unit(UnitId(7)).unwrap();
    assert!(u.alt < -24.0 && u.task == Task::Idle, "{u:?}");
    assert!(known_to(&e, 1, ids[0]) && known_to(&e, 1, ids[1]), "{:?}", e.naval_ops().mines);
    assert!(!known_to(&e, 1, ids[2]) && !known_to(&e, 1, ids[3]));
    // Out of the swath or under the vehicle: never, whatever the seed.
    for seed in 0..8 {
        let (g, ids) = side_scan_run(seed, 30.0, 25.0, &[120.0, -75.0, 3.0]);
        assert!(ids.iter().all(|&m| !known_to(&g, 1, m)), "seed {seed}");
    }
    // About 95 % per pass on sand within the swath (one draw per pass and mine).
    let hits: usize = (0..20).map(|k| { let (g, i) = side_scan_run(100 + k, 30.0, 25.0, &[30.0, -20.0]); i.iter().filter(|&&m| known_to(&g, 1, m)).count() }).sum();
    assert!(hits >= 34, "{hits} of 40");
    // Same seed, same survey.
    let (f, _) = side_scan_run(1, 30.0, 25.0, &[30.0, -20.0, 120.0, 3.0]);
    assert_eq!(f.naval_ops(), e.naval_ops());
}

#[test]
fn a_uuv_too_high_above_the_bottom_sees_nothing() {
    // 80 m of water, the vehicle at 20 m: 60 m above the mines, beyond the 50 m slant range.
    for seed in 0..8 {
        let (e, ids) = side_scan_run(seed, 80.0, 20.0, &[30.0, -20.0, 45.0]);
        assert!(ids.iter().all(|&m| !known_to(&e, 1, m)), "seed {seed}");
    }
    // The same vehicle near the bottom (5 m above it) finds them.
    let (e, ids) = side_scan_run(3, 80.0, 75.0, &[30.0, -20.0]);
    assert!(ids.iter().any(|&m| known_to(&e, 1, m)));
}

#[test]
fn a_mine_found_by_a_uuv_is_neutralised_by_a_minehunter() {
    let (mut e, ids) = side_scan_run(11, 30.0, 25.0, &[30.0]);
    assert!(known_to(&e, 1, ids[0]));
    // A minehunter of side 1, stopped 700 m from the mine: beyond the reach of its own sonar
    // (500 m), within that of its neutralisation (1 km); it clears the mine the UUV found.
    let fr = e.add_sea_model(test_frigate());
    let hunt = e.add_sensor_model(test_sensor(SensorKind::MineHunting, 0, super::navalops::HUNT_RANGE, 1.0));
    let m = e.naval_ops().mines[&ids[0]];
    let (hl, ho) = motion::destination(m.lat, m.lon, 0.5 * crate::math::PI, 700.0);
    e.spawn(UnitSpec { id: UnitId(8), side: 1, platform: 0, lat: hl, lon: ho, alt: 0.0, hdg: 0.0, max_speed: 7.0, motion: Motion::Sea(fr), spd: 0.0, fuel: 400_000.0, home: None }).unwrap();
    e.fit_sensors(UnitId(8), vec![Fit { model: hunt, on: true }]).unwrap();
    let t0 = e.tick().0;
    e.run_until(Tick(t0 + 100 * 1200));
    assert!(e.naval_ops().mines.is_empty());
    assert!(e.engagements().iter().any(|ev| matches!(ev, Event::MineCleared { unit, mine, .. } if *unit == UnitId(8) && *mine == ids[0])));
}

// --- Ground sight (point 24.31) --------------------------------------------------------------------

#[test]
fn a_tall_vehicle_is_seen_over_a_bank_that_hides_a_low_one() {
    // Flat bare ground with a 2.7 m bank across the middle of a 1 km path (heights of the ends
    // are taken to the metre: eye 3 m, default target 2 m).
    struct Bank;
    impl crate::ground::Land for Bank {
        fn elevation(&self, _lat: f64, lon: f64) -> f64 { if (lon / DEG - 20.0075).abs() < 0.001 { 2.7 } else { 0.0 } }
        fn cover(&self, _lat: f64, _lon: f64) -> crate::ground::Cover { crate::ground::Cover::Bare }
    }
    let s = Unit { lat: 55.0 * DEG, lon: 20.0 * DEG, alt: 0.0, ..ground_unit() };
    let t = Unit { id: UnitId(2), lat: 55.0 * DEG, lon: 20.015 * DEG, ..s };
    let mut v = super::combat::Vehicles::default();
    // No vehicle: the 2.2 m default, hidden; a soft vehicle of 3.4 m published height: seen.
    assert_eq!(sense::target_height(&v, t.id), sense::GROUND_TARGET);
    let memo = sense::LosMemo::default();
    assert!(sense::ground_masked(&Bank, &memo, &s, &t, sense::GROUND_EYE, sense::target_height(&v, t.id)));
    let mut truck = test_vehicle(0);
    (truck.hull_h, truck.turret_h) = (3.4, 0.0);
    v.0.insert(t.id, truck);
    assert_eq!(sense::target_height(&v, t.id), 3.4);
    assert!(!sense::ground_masked(&Bank, &memo, &s, &t, sense::GROUND_EYE, sense::target_height(&v, t.id)));
}

fn ground_unit() -> Unit {
    Unit { id: UnitId(1), side: 0, platform: 0, lat: 0.0, lon: 0.0, alt: 0.0, hdg: 0.0, spd: 0.0, max_speed: 15.0, alive: true, task: Task::Idle,
           motion: Motion::Ground(0), fuel: 0.0, cmd_spd: 0.0, cmd_alt: 0.0, vs: 0.0, battery: 0.0, aip: 0.0, home: None, mission: Mission::None }
}

#[test]
fn a_contact_over_two_objects_passes_to_the_survivor() {
    let (mut e, radar) = fusion_world(31);
    e.spawn(mover(1, 0, 55.0, 20.0, 10_000.0, 0.0, 0.0)).unwrap();
    // Two aircraft in close formation: one contact.
    e.spawn(mover(2, 1, 55.54, 20.0, 8_000.0, 90.0, 220.0)).unwrap();
    e.spawn(mover(3, 1, 55.54, 20.004, 8_000.0, 90.0, 220.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    e.run_until(Tick(100 * 40));
    let p = e.picture(0);
    let c: Vec<_> = p.confirmed().collect();
    assert_eq!(c.len(), 1, "{p:?}");
    let (contact, src) = (c[0].contact, c[0].src);
    let other = if src == UnitId(2) { UnitId(3) } else { UnitId(2) };
    // The object it follows is destroyed: the contact stays, on the other aircraft.
    let ent = e.index[&src];
    e.world.get_mut::<Unit>(ent).unwrap().alive = false;
    e.run_until(Tick(100 * 42));
    let p = e.picture(0);
    let tr = p.tracks.get(&contact).unwrap_or_else(|| panic!("contact {contact} dropped: {p:?}"));
    assert_eq!(tr.src, other);
    e.run_until(Tick(100 * 60));
    assert!(e.picture(0).tracks.get(&contact).is_some_and(|t| t.src == other && t.last.0 + 300 > e.tick().0));
    // Both gone: the contact ends.
    let ent = e.index[&other];
    e.world.get_mut::<Unit>(ent).unwrap().alive = false;
    e.run_until(Tick(100 * 62));
    assert!(!e.picture(0).tracks.contains_key(&contact));
}

// --- Submarines and the sea floor (reported by P on 04/12/2026: Suffren at 349 m over 70 m of water) ---

#[test]
fn a_submarine_stays_above_the_sea_floor() {
    let mut e = Engine::new(31);
    e.set_ocean(std::sync::Arc::new(ShallowSea));
    let kilo = e.add_sea_model(crate::naval::test_kilo());
    let sub = |id: u32, alt: f64| UnitSpec { id: UnitId(id), side: 0, platform: 0, lat: 55.0 * DEG, lon: 18.0 * DEG + f64::from(id) * 0.05 * DEG, alt,
        hdg: 0.0, max_speed: 10.0, motion: Motion::Sea(kilo), spd: 3.0, fuel: 100_000.0, home: None };
    // One ordered to 150 m in 30 m of water, one already 100 m deep there.
    e.spawn(sub(1, -10.0)).unwrap();
    e.spawn(sub(2, -100.0)).unwrap();
    for id in [1, 2] { e.submit(Command::SetAltitude { unit: UnitId(id), alt: -150.0 }); }
    e.run_until(Tick(100 * 600));
    let limit = -(30.0 - super::motion::seabed_clearance(73.0));
    for id in [1, 2] {
        let u = e.unit(UnitId(id)).unwrap();
        assert!(u.alt >= limit - 0.5 && u.alt < limit + 2.0, "unit {id}: {} m", u.alt);
    }
    // Without ocean data (isovelocity placeholder) the floor does not limit the dive.
    let mut f = Engine::new(31);
    let kilo = f.add_sea_model(crate::naval::test_kilo());
    f.spawn(UnitSpec { motion: Motion::Sea(kilo), ..sub(1, -10.0) }).unwrap();
    f.submit(Command::SetAltitude { unit: UnitId(1), alt: -150.0 });
    f.run_until(Tick(100 * 600));
    assert!(f.unit(UnitId(1)).unwrap().alt < -100.0, "{}", f.unit(UnitId(1)).unwrap().alt);
}

// ---- Weapon-locating radars (lot M26, point 26.22) ----

/// The ground pair, a blue howitzer `km` south of it (shell range 30 km, or a rocket launcher of
/// 70 km) and a red air-search radar next to the red tank, weapon-locating for 45 km (rockets) and
/// 23 km (shells), switched on or not. The howitzer fires one round at the red tank.
fn locating_world(km: f64, rocket: bool, on: bool) -> Engine {
    let mut e = ground_pair(0.5, false);
    let reach = if rocket { 70_000.0 } else { 30_000.0 };
    let w = e.add_weapon_model(WeaponModel { name: "test gun".into(), kind: WeaponKind::Indirect, range_min: [0.0; 4],
        range_max: [0.0, 0.0, reach, 0.0], speed: 900.0, explosive: 10.0, pok: [0.0; 4], needs_channel: false, kin: None,
        profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None,
        lethal_radius: super::weapons::lethal_radius(10.0), decoy: None, cep: [0.0, 0.0064], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.02 });
    let tank = e.unit(UnitId(1)).unwrap().motion;
    e.spawn(UnitSpec { id: UnitId(3), side: 0, platform: 0, lat: (55.0 - km / 111.2) * DEG, lon: 20.0 * DEG, alt: 0.0, hdg: 0.0,
        max_speed: 15.0, motion: tank, spd: 0.0, fuel: 1000.0, home: None }).unwrap();
    e.fit_weapons(UnitId(3), Arsenal { launchers: vec![launcher(w, 1, 0, 6, 6)], stores: vec![], channels: 0 }).unwrap();
    let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR, 100_000.0, 2.0));
    e.set_weapon_locator(radar, 45_000.0, 23_000.0);
    e.spawn(UnitSpec { id: UnitId(5), side: 1, platform: 0, lat: (55.0 + 1.0 / 111.2) * DEG, lon: 20.0 * DEG, alt: 0.0, hdg: 0.0,
        max_speed: 15.0, motion: tank, spd: 0.0, fuel: 1000.0, home: None }).unwrap();
    e.fit_sensors(UnitId(5), vec![Fit { model: radar, on }]).unwrap();
    let aim = e.unit(UnitId(2)).unwrap();
    e.submit(Command::Fire { unit: UnitId(3), launcher: 0, aim: Aim::Point { lat: aim.lat, lon: aim.lon, alt: 0.0 }, salvo: 1 });
    e
}

#[test]
fn a_weapon_locating_radar_finds_the_battery_that_fired() {
    let mut e = locating_world(20.0, false, true);
    assert!(e.picture(1).track_of(UnitId(3)).is_none());
    e.run_until(Tick(100 * 15));
    assert_eq!(launches(&e).len(), 1);
    let pic = e.picture(1);
    let tr = pic.track_of(UnitId(3)).expect("the howitzer is located");
    let u = e.unit(UnitId(3)).unwrap();
    // 21 km away: sigma 84 m per axis; the estimate is within 5 sigma and its error says so.
    let miss = motion::distance(tr.lat, tr.lon, u.lat, u.lon);
    assert!(miss < 5.0 * 84.0, "{miss} m");
    assert!((tr.error - 2.0 * 0.004 * 21_000.0).abs() < 20.0, "{}", tr.error);
    assert_eq!(e.located_batteries(1), vec![tr.contact]);
    assert!(e.located_batteries(0).is_empty());
    // Kept LOCATED_KEEP, then forgotten by the counter-battery list.
    e.run_until(Tick(100 * (15 + super::weaponloc::LOCATED_KEEP as u64 + 5)));
    assert!(e.located_batteries(1).is_empty());
    // Saved and restored.
    let mut f = locating_world(20.0, false, true);
    f.run_until(Tick(100 * 15));
    let g = Engine::from_snapshot(&super::save::Snapshot::from_bytes(&f.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(g.weapon_locating(), f.weapon_locating());
    assert_eq!(g.fingerprint(), f.fingerprint());
}

#[test]
fn a_silent_or_distant_radar_locates_nothing_and_shells_are_seen_closer_than_rockets() {
    // Radar switched off.
    let mut off = locating_world(20.0, false, false);
    off.run_until(Tick(100 * 15));
    assert!(off.picture(1).track_of(UnitId(3)).is_none() && off.located_batteries(1).is_empty());
    // Shells from 30 km: beyond the 23 km shell range.
    let mut far = locating_world(29.0, false, true);
    far.run_until(Tick(100 * 15));
    assert_eq!(launches(&far).len(), 1);
    assert!(far.located_batteries(1).is_empty());
    // Rockets from 30 km: within the 45 km rocket range.
    let mut rocket = locating_world(29.0, true, true);
    rocket.run_until(Tick(100 * 15));
    assert_eq!(launches(&rocket).len(), 1);
    assert_eq!(rocket.located_batteries(1).len(), 1);
}

// ---- Lot M31d (point 26.22): setting up and shoot and scoot of the artillery ----

#[test]
fn a_howitzer_that_moved_fires_only_once_set_up() {
    // After its first round it is sent 1 km north, then ordered to fire again: it does not fire on
    // the move, nor before its setting-up time once stopped.
    let mut e = locating_world(20.0, false, true);
    e.world.resource_mut::<weapons::Arsenals>().0.get_mut(&UnitId(3)).unwrap().launchers[0].reserve = 5;
    e.run_until(Tick(100 * 15));
    let n0 = launches(&e).len();
    assert!(n0 >= 1);
    let u = e.unit(UnitId(3)).unwrap();
    e.submit(Command::Goto { unit: UnitId(3), lat: u.lat + 1000.0 / 6_371_000.0, lon: u.lon, speed: 10.0 });
    e.run_until(Tick(100 * 20));
    assert!(e.unit(UnitId(3)).unwrap().spd > 1.0);
    let aim = e.unit(UnitId(2)).unwrap();
    e.submit(Command::Fire { unit: UnitId(3), launcher: 0, aim: Aim::Point { lat: aim.lat, lon: aim.lon, alt: 0.0 }, salvo: 1 });
    assert_eq!(e.setup_time(UnitId(3)), Some(super::emplace::SETUP_GUN_S));
    let mut moved = true;
    let mut stop = None;
    for s in 21..=400u64 {
        e.run_until(Tick(100 * s));
        let v = e.unit(UnitId(3)).unwrap().spd;
        if v > super::emplace::MOVING { moved = true; } else if moved { stop = Some(s); break; }
    }
    let stop = stop.expect("it arrives");
    let moving_from = 100 * 16;
    assert!(launches(&e).iter().all(|l| l.0 < moving_from), "no round on the move");
    e.run_until(Tick(100 * (stop + 120)));
    let l = launches(&e);
    let next = l.iter().find(|x| x.0 >= moving_from).expect("it fires again");
    let waited = next.0 as f64 / 100.0 - stop as f64;
    assert!((super::emplace::SETUP_GUN_S - 1.0..=super::emplace::SETUP_GUN_S + 2.0).contains(&waited), "fired {waited} s after stopping");
    assert!(e.emplacement_of(UnitId(3)).is_none(), "set up");
    // A rocket launcher (several rounds ready) sets up in 30 s.
    let mut r = locating_world(20.0, true, true);
    r.world.resource_mut::<weapons::Arsenals>().0.get_mut(&UnitId(3)).unwrap().launchers[0].capacity = 12;
    assert_eq!(r.setup_time(UnitId(3)), Some(super::emplace::SETUP_ROCKET_S));
    // Shoot and scoot off by default: the battery stays where it fired.
    let mut f = locating_world(20.0, false, true);
    let at = f.unit(UnitId(3)).unwrap();
    f.run_until(Tick(100 * 200));
    assert_eq!(launches(&f).len(), 1);
    let now = f.unit(UnitId(3)).unwrap();
    assert!(motion::distance(at.lat, at.lon, now.lat, now.lon) < 1.0 && f.emplacement().is_empty());
}

#[test]
fn shoot_and_scoot_moves_the_battery_off_its_located_firing_point() {
    let mut e = locating_world(20.0, false, true);
    e.submit(Command::SetShootScoot { side: 0, unit: None, on: Some(true) });
    let at = e.unit(UnitId(3)).unwrap();
    e.run_until(Tick(100 * 15));
    assert_eq!(launches(&e).len(), 1);
    assert_eq!(e.located_batteries(1).len(), 1, "the red radar located it");
    assert!(matches!(e.emplacement_of(UnitId(3)), Some(super::emplace::Emp::Scooting { .. })), "{:?}", e.emplacement_of(UnitId(3)));
    assert!(e.decisions().iter().any(|d| d.side == 0 && d.text.starts_with("@ai.shoot_scoot|3|")));
    // Within two minutes of the shot (the counter-battery's reaction) it is off its firing point
    // by more than the dispersion of 155 mm shells at 20 km (CEP 128 m).
    e.run_until(Tick(100 * 135));
    let u = e.unit(UnitId(3)).unwrap();
    let d = motion::distance(at.lat, at.lon, u.lat, u.lon);
    assert!(d > 400.0, "{d} m");
    // It arrives within 0.5 to 2 km, then sets up again and can fire anew.
    e.run_until(Tick(100 * 600));
    let u = e.unit(UnitId(3)).unwrap();
    let d = motion::distance(at.lat, at.lon, u.lat, u.lon);
    assert!((super::emplace::SCOOT_MIN - super::emplace::ARRIVED..=super::emplace::SCOOT_MAX + 1.0).contains(&d), "{d} m");
    assert!(e.emplacement_of(UnitId(3)).is_none());
    // Saved during a displacement: the same future.
    let mut a = locating_world(20.0, false, true);
    a.submit(Command::SetShootScoot { side: 0, unit: None, on: Some(true) });
    a.run_until(Tick(100 * 30));
    let mut b = Engine::from_snapshot(&super::save::Snapshot::from_bytes(&a.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(b.emplacement(), a.emplacement());
    assert_eq!(b.fingerprint(), a.fingerprint());
    // (A moving ground vehicle's fuel already differs a little after a load, without this lot:
    // the positions and the emplacement are compared rather than the fingerprints.)
    a.run_until(Tick(100 * 200));
    b.run_until(Tick(100 * 200));
    assert_eq!(b.emplacement(), a.emplacement());
    let (ua, ub) = (a.unit(UnitId(3)).unwrap(), b.unit(UnitId(3)).unwrap());
    assert!(motion::distance(ua.lat, ua.lon, ub.lat, ub.lon) < 1.0);
    // Switched off for the unit, it stays.
    let mut c = locating_world(20.0, false, true);
    c.submit(Command::SetShootScoot { side: 0, unit: None, on: Some(true) });
    c.submit(Command::SetShootScoot { side: 0, unit: Some(UnitId(3)), on: Some(false) });
    c.run_until(Tick(100 * 200));
    let u = c.unit(UnitId(3)).unwrap();
    assert!(motion::distance(at.lat, at.lon, u.lat, u.lon) < 1.0);
}

// ---- Lot M30b (registry 27.19 and 27.20) ----

#[test]
fn a_ground_unit_blows_the_bridge_it_stands_by_after_the_demolition_time() {
    let mut e = road_world();
    let tank = e.unit(UnitId(1)).unwrap().motion;
    // Unit 2 stands 30 m from the bridge (section 1, 54.24-54.26° N); unit 1 is 15 km south.
    e.spawn(UnitSpec { id: UnitId(2), side: 0, platform: 0, lat: 54.25 * DEG, lon: 14.0004 * DEG, alt: 0.0, hdg: 0.0,
        max_speed: 15.0, motion: tank, spd: 0.0, fuel: 1000.0, home: None }).unwrap();
    assert!(e.bridge_in_reach(UnitId(2), 1) && !e.bridge_in_reach(UnitId(1), 1) && !e.bridge_in_reach(UnitId(2), 0));
    e.submit(Command::DemolishBridge { unit: UnitId(1), section: 1 });
    e.submit(Command::DemolishBridge { unit: UnitId(2), section: 1 });
    // Not before the demolition time (charges being placed)…
    e.run_until(Tick((DEMOLITION_S as u64 - 10) * 100));
    assert!(e.broken_bridges().is_empty());
    // … then blown by the unit next to it; the order of the unit far away is refused.
    let rejected = e.stats().orders_rejected;
    e.run_until(Tick((DEMOLITION_S as u64 + 10) * 100));
    assert!(e.broken_bridges().contains(&1));
    assert_eq!(e.stats().orders_rejected, rejected + 1);
    // Both orders are journaled when they come due (the replay applies them again the same way).
    assert_eq!(e.journal().iter().filter(|j| matches!(j.command, Command::DemolishBridge { .. }) && j.tick.0 >= (DEMOLITION_S as u64) * 100).count(), 2);
}

#[test]
fn cyber_delays_apply_without_order_delays() {
    // Point 27.20: the defensive posture (and a jammed command) delays the orders even with the
    // order delays off; before, only with them on.
    let mut e = Engine::new(3);
    e.spawn(mover(1, 0, 55.0, 18.0, 0.0, 0.0, 0.0)).unwrap();
    let stop = Command::Stop { unit: UnitId(1) };
    assert_eq!(e.order_delay(&stop), None);
    e.world.resource_mut::<super::cyber::Cyber>().posture[0] = 2;
    assert_eq!(e.order_delay(&stop), Some(Some(super::cyber::POSTURE_DELAY_S[2])));
    e.submit(stop);
    e.run_until(Tick(100 * 179));
    assert!(e.journal().is_empty());
    e.run_until(Tick(100 * 181));
    assert_eq!(e.journal().len(), 1);
}

#[test]
fn a_vehicle_smokes_against_a_direct_fire_missile() {
    // Point 27.19: the smoke reflex sees the anti-tank missiles of direct fire: the target lays
    // its smoke and the command-guided missile loses its guidance.
    let mut e = duel(3.0, crate::math::PI, false, 5);
    e.submit(Command::FireAt { unit: UnitId(1), target: UnitId(2), gun: 1, round: None });
    e.run_until(Tick(e.tick().0 + 2000));
    assert_eq!(e.vehicle(UnitId(2)).unwrap().smoke, 2);
    assert_eq!(results(&e), vec![HitResult::Lost]);
}

#[test]
fn weapons_tight_engage_an_identified_contact_with_missiles_too() {
    // Point 27.19: tight means the identified contacts for every weapon, as in direct fire.
    let launched = |e: &Engine| e.engagements().iter().filter(|x| matches!(x, Event::Launch { .. })).count();
    let (mut e, _) = two_ships(94);
    e.run_until(Tick(100 * 20));
    let c = e.picture(0).track_of(UnitId(2)).map(|t| t.contact).expect("seen");
    assert_ne!(e.picture(0).tracks[&c].class, Class::Identified);
    assert_eq!(launched(&e), 0, "classified only: no fire under tight");
    e.world.resource_mut::<super::sense::Pictures>().0.get_mut(&0).unwrap().tracks.get_mut(&c).unwrap().class = Class::Identified;
    e.run_until(Tick(100 * 40));
    // Fire-observe-fire: one missile at a time at the identified contact.
    assert_eq!(launched(&e), 1, "{:?}", e.engagements());
}

#[test]
fn automatic_artillery_spares_a_contact_next_to_friends_and_shows_the_battery() {
    let howitzer = |e: &mut Engine| {
        let w = e.add_weapon_model(WeaponModel { name: "test howitzer".into(), kind: WeaponKind::Indirect, range_min: [0.0; 4],
            range_max: [0.0, 0.0, 30_000.0, 0.0], speed: 900.0, explosive: 10.0, pok: [0.0; 4], needs_channel: false, kin: None,
            profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None,
            lethal_radius: super::weapons::lethal_radius(10.0), decoy: None, cep: [0.0, 0.0064], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.02 });
        let tank = e.unit(UnitId(1)).unwrap().motion;
        e.spawn(UnitSpec { id: UnitId(3), side: 0, platform: 0, lat: (55.0 - 10.0 / 111.2) * DEG, lon: 20.0 * DEG, alt: 0.0, hdg: 0.0,
            max_speed: 15.0, motion: tank, spd: 0.0, fuel: 1000.0, home: None }).unwrap();
        e.fit_weapons(UnitId(3), Arsenal { launchers: vec![launcher(w, 6, 200, 6, 6)], stores: vec![], channels: 0 }).unwrap();
        e.submit(Command::SetRoe { unit: UnitId(3), level: RoeLevel::Free });
    };
    // The red tank 300 m from the blue observer: inside the 400 m, no automatic fire.
    let mut close = ground_pair(0.3, false);
    howitzer(&mut close);
    close.run_until(Tick(100 * 120));
    assert!(close.picture(0).track_of(UnitId(2)).is_some());
    assert!(launches(&close).is_empty());
    // 500 m away: it fires, and the battery is easier to see for a while after each round.
    let mut far = ground_pair(0.5, false);
    howitzer(&mut far);
    while launches(&far).is_empty() && far.tick().0 < 100 * 120 { far.step(); }
    assert!(!launches(&far).is_empty());
    assert_eq!(far.battlefield().fired.get(&UnitId(3)), Some(&Tick(far.tick().0 - 1)));
}




/// Lot P20, micro-lot 1: the carried state starts empty and links both ways; the fingerprint is
/// unchanged while nothing is carried (micro-lot 5).
#[test]
fn carried_state_links_and_keeps_fingerprint() {
    let mut e = Engine::new(7);
    let before = e.fingerprint();
    assert!(e.carried().carrier_of.is_empty());
    let (p, c) = (UnitId(11), UnitId(22));
    e.carried_mut().set_link(p, c);
    assert!(e.is_carried(p));
    assert_eq!(e.carrier_of(p), Some(c));
    assert_eq!(e.carried().direct_count(c), 1);
    // Lot P20, micro-lot 5: the links count in the fingerprint once there are some, not before.
    assert_ne!(e.fingerprint(), before);
    assert_eq!(e.carried_mut().remove_link(p), Some(c));
    assert!(!e.is_carried(p));
    assert_eq!(e.fingerprint(), before);
}

/// Lot P20, micro-lot 2a: a carried unit follows its carrier (nested: a passenger of a passenger
/// too), with zero speed, and is back on its own once unlinked.
#[test]
fn carried_units_follow_their_carrier() {
    let mut e = world(8, 3);
    let (carrier, p, q) = (UnitId(1000), UnitId(1004), UnitId(1006));
    let start = e.unit(carrier).unwrap();
    assert!(e.link_carried(p, carrier) && e.link_carried(q, p));
    assert!(!e.link_carried(carrier, q), "no loop");
    e.submit(Command::Goto { unit: carrier, lat: start.lat + 0.01 * DEG, lon: start.lon, speed: 5.0 });
    e.run_until(Tick(6000));
    let c = e.unit(carrier).unwrap();
    assert!(motion::distance(start.lat, start.lon, c.lat, c.lon) > 100.0, "the carrier moved");
    for id in [p, q] {
        let u = e.unit(id).unwrap();
        assert!(motion::distance(u.lat, u.lon, c.lat, c.lon) < 1.0, "passenger {} follows", id.0);
        assert_eq!(u.spd, 0.0);
    }
    assert_eq!(e.unlink_carried(p), Some(carrier));
    assert!(!e.is_carried(p) && e.is_carried(q));
}

/// Lot P20, micro-lot 2b: a carried unit refuses orders to move, keeps its fuel, and is out of the
/// queries of motion, sensors and fire (the `Aboard` marker); unlinked, it is back.
#[test]
fn carried_units_are_out_of_motion_sensors_and_orders() {
    let mut e = world(8, 4);
    let (carrier, p) = (UnitId(1000), UnitId(1003)); // a kinematic unit carrying an aircraft
    let fuel = e.unit(p).unwrap().fuel;
    assert!(e.link_carried(p, carrier));
    let pe = e.index[&p];
    assert!(e.world.get::<transport::Aboard>(pe).is_some());
    let before = e.unit(p).unwrap();
    e.submit(Command::Goto { unit: p, lat: before.lat + 0.1 * DEG, lon: before.lon, speed: 240.0 });
    e.run_until(Tick(3000));
    let u = e.unit(p).unwrap();
    assert_eq!(u.fuel, fuel, "no fuel burnt while carried");
    let c = e.unit(carrier).unwrap();
    assert!(motion::distance(u.lat, u.lon, c.lat, c.lon) < 1.0, "still with its carrier, order refused");
    assert!(e.unlink_carried(p).is_some());
    assert!(e.world.get::<transport::Aboard>(pe).is_none());
}

/// Lot P20, micro-lot 3: the Embark order is checked at once (same side, distance, room) and done
/// after the carrier's delay; a second vehicle finds the only place taken and stays out.
#[test]
fn embark_after_the_delay_within_capacity() {
    use super::transport::{load_of, Cap};
    let mut e = Engine::new(5);
    for (id, side, lat) in [(1u32, 0u8, 54.0), (2, 0, 54.001), (3, 0, 54.0), (4, 1, 54.0), (5, 0, 54.1)] {
        e.spawn(UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: 14.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 10.0,
                           motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
    }
    e.set_lift(UnitId(1), Some(Cap { persons: 0, mass_kg: 0.0, vehicles: 1 }), None);
    for id in 2..=5 { e.set_lift(UnitId(id), None, Some(load_of(false, false, Some(3), Some(20_000.0)))); }
    e.submit(Command::Embark { unit: UnitId(2), carrier: UnitId(1) });
    e.submit(Command::Embark { unit: UnitId(3), carrier: UnitId(1) }); // accepted now, no room once 2 is aboard
    e.submit(Command::Embark { unit: UnitId(4), carrier: UnitId(1) }); // other side: refused
    e.submit(Command::Embark { unit: UnitId(5), carrier: UnitId(1) }); // 11 km away: refused
    e.submit(Command::Embark { unit: UnitId(1), carrier: UnitId(1) }); // itself: refused
    e.run_until(Tick(100));
    assert_eq!(e.stats().orders_rejected, 3);
    assert!(!e.is_carried(UnitId(2)), "not before the delay");
    e.run_until(Tick(6200));
    assert_eq!(e.carrier_of(UnitId(2)), Some(UnitId(1)));
    assert!(!e.is_carried(UnitId(3)), "the only vehicle place is taken");
    let (c, p) = (e.unit(UnitId(1)).unwrap(), e.unit(UnitId(2)).unwrap());
    assert!(motion::distance(c.lat, c.lon, p.lat, p.lon) < 1.0);
    assert!(e.lift().pending.is_empty());
}

/// Lot P20: a small world of kinematic units at one place, unit 1 able to carry `persons`, the
/// others infantry teams of 4.
fn transport_world(n: u32, persons: u32) -> Engine {
    use super::transport::{load_of, Cap};
    let mut e = Engine::new(11);
    for id in 1..=n {
        e.spawn(UnitSpec { id: UnitId(id), side: 0, platform: 0, lat: 54.0 * DEG, lon: 14.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: 10.0,
                           motion: Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).unwrap();
        if id == 1 { e.set_lift(UnitId(1), Some(Cap { persons, mass_kg: 0.0, vehicles: 0 }), None); }
        else { e.set_lift(UnitId(id), None, Some(load_of(true, false, Some(4), None))); }
    }
    e
}

/// Lot P20, micro-lots 4 and 6: units aboard from the start (capacity checked) follow their
/// carrier; ordered to disembark while it moves, it sets them down once stopped and its delay
/// over, spread around it, waiting, and the journal tells both.
#[test]
fn disembark_once_stopped_after_the_delay() {
    use super::transport::CarryEvent;
    let mut e = transport_world(4, 8);
    assert!(e.embark_at_start(UnitId(2), UnitId(1)).is_ok());
    assert!(e.embark_at_start(UnitId(3), UnitId(1)).is_ok());
    assert!(e.embark_at_start(UnitId(4), UnitId(1)).is_err(), "8 persons aboard already");
    let start = e.unit(UnitId(1)).unwrap();
    e.submit(Command::Goto { unit: UnitId(1), lat: start.lat + 0.005 * DEG, lon: start.lon, speed: 10.0 });
    e.submit(Command::Disembark { carrier: UnitId(1) });
    e.run_until(Tick(3000));
    assert!(e.is_carried(UnitId(2)), "still moving: still aboard");
    e.run_until(Tick(20_000)); // arrived after ~56 s, then 60 s of delay
    let c = e.unit(UnitId(1)).unwrap();
    assert!(motion::distance(start.lat, start.lon, c.lat, c.lon) > 500.0);
    for id in [2, 3] {
        let u = e.unit(UnitId(id)).unwrap();
        assert!(!e.is_carried(UnitId(id)));
        assert!(matches!(u.task, Task::Idle) && u.spd == 0.0);
        let d = motion::distance(u.lat, u.lon, c.lat, c.lon);
        assert!(d > 20.0 && d < 40.0, "spread around the carrier: {d}");
    }
    let n = e.engagements().iter().filter(|ev| matches!(ev, weapons::Event::Carry { what: CarryEvent::Disembarked, .. })).count();
    assert_eq!(n, 2);
}

/// Lot P20, micro-lot 4, decision D3: the passengers of a destroyed ground carrier survive one in
/// two (by a counter draw), set down where it stood; the others are lost.
#[test]
fn passengers_of_a_destroyed_ground_carrier() {
    use super::transport::CarryEvent;
    let mut e = transport_world(21, 80);
    for id in 2..=21 { assert!(e.embark_at_start(UnitId(id), UnitId(1)).is_ok()); }
    e.run_until(Tick(100));
    assert!(e.write_off(UnitId(1)));
    e.run_until(Tick(200));
    let alive = (2..=21).filter(|&id| e.unit(UnitId(id)).unwrap().alive).count();
    assert!((3..=17).contains(&alive), "about one in two: {alive}");
    assert!((2..=21).all(|id| !e.is_carried(UnitId(id))));
    let told = e.engagements().iter().filter(|ev| matches!(ev, weapons::Event::Carry { what: CarryEvent::Lost | CarryEvent::Escaped, .. })).count();
    assert_eq!(told, 20);
}

/// Lot P20, micro-lot 5: a save holds the units aboard (marker set again) and the orders waiting;
/// the resumed run is the continuous one, bit for bit.
#[test]
fn transport_is_saved_and_resumed_identically() {
    let mut e = transport_world(3, 8);
    assert!(e.embark_at_start(UnitId(2), UnitId(1)).is_ok());
    e.submit(Command::Embark { unit: UnitId(3), carrier: UnitId(1) });
    e.submit(Command::Disembark { carrier: UnitId(1) });
    e.run_until(Tick(1000));
    let mut r = Engine::from_snapshot(&super::save::Snapshot::from_bytes(&e.snapshot().to_bytes()).map_err(|x| x.to_string()).unwrap()).unwrap();
    assert!(r.is_carried(UnitId(2)));
    assert!(r.world.get::<super::transport::Aboard>(r.index[&UnitId(2)]).is_some());
    assert_eq!(r.fingerprint(), e.fingerprint());
    e.run_until(Tick(30_000));
    r.run_until(Tick(30_000));
    assert_eq!(r.fingerprint(), e.fingerprint());
    assert!(!e.is_carried(UnitId(2)));
}

/// Lot P20: a carrier ordered to set down at a point of its way halts there, sets its units down
/// after its delay, then goes on to its destination.
#[test]
fn disembark_at_a_point_of_the_way_then_go_on() {
    let mut e = transport_world(3, 8);
    assert!(e.embark_at_start(UnitId(2), UnitId(1)).is_ok());
    let s = e.unit(UnitId(1)).unwrap();
    let (mid, end) = (s.lat + 0.005 * DEG, s.lat + 0.01 * DEG);
    e.submit(Command::Goto { unit: UnitId(1), lat: end, lon: s.lon, speed: 10.0 });
    e.submit(Command::DisembarkAt { carrier: UnitId(1), lat: mid, lon: s.lon });
    e.run_until(Tick(7_000)); // ~26 s to 300 m short of the point, then the 60 s delay
    let p = e.unit(UnitId(2)).unwrap();
    assert!(e.is_carried(UnitId(2)), "halted, not yet set down");
    assert!(motion::distance(p.lat, p.lon, mid, s.lon) < transport::HALT_RADIUS + 50.0);
    e.run_until(Tick(30_000));
    let (p, c) = (e.unit(UnitId(2)).unwrap(), e.unit(UnitId(1)).unwrap());
    assert!(!e.is_carried(UnitId(2)));
    assert!(motion::distance(p.lat, p.lon, mid, s.lon) < transport::HALT_RADIUS + 50.0, "set down at the point");
    assert!(motion::distance(c.lat, c.lon, end, s.lon) < 50.0, "the carrier went on to its destination");
}

/// Lot P20.5: a team on foot walks at the walking speed whatever the speed ordered.
#[test]
fn infantry_walks() {
    let mut e = Engine::new(3);
    let k = e.add_ground_model(crate::ground::GroundModel::on_foot());
    e.spawn(UnitSpec { id: UnitId(1), side: 0, platform: 0, lat: 54.0 * DEG, lon: 14.0 * DEG, alt: 0.0, hdg: 0.0, max_speed: crate::ground::FOOT_SPEED,
                       motion: Motion::Ground(k), spd: 0.0, fuel: 0.0, home: None }).unwrap();
    e.submit(Command::Goto { unit: UnitId(1), lat: 54.1 * DEG, lon: 14.0 * DEG, speed: 20.0 });
    e.run_until(Tick(100 * 600));
    let u = e.unit(UnitId(1)).unwrap();
    let d = motion::distance(54.0 * DEG, 14.0 * DEG, u.lat, u.lon);
    assert!(d > 600.0 && d < 1.6 * 600.0, "about 1.5 m/s for 10 min: {d}");
}

/// Lot P20: the search for land goes out to its limit (last ring at the limit itself).
#[test]
fn land_is_searched_out_to_the_limit() {
    struct Sea;
    impl crate::ground::Land for Sea {
        fn elevation(&self, _: f64, _: f64) -> f64 { 0.0 }
        fn cover(&self, lat: f64, _: f64) -> crate::ground::Cover { if lat > 54.0255 * DEG { crate::ground::Cover::Grass } else { crate::ground::Cover::Water } }
    }
    let mut e = Engine::new(1);
    e.set_land(std::sync::Arc::new(Sea));
    // Land begins 2.8 km north: beyond the 1.6 km ring, within the 3 km limit.
    let p = e.land_near(54.0 * DEG, 14.0 * DEG, 3_000.0).expect("land within 3 km");
    assert!(p.0 > 54.0255 * DEG);
    assert!(e.land_near(54.0 * DEG, 14.0 * DEG, 2_000.0).is_none());
}

#[test]
fn p28_vehicle_machine_gun_is_not_a_munition_interceptor() {
    for kind in [DKind::Autocannon, DKind::MachineGun] {
        let mut e = ground_pair(1.0, false);
        let mut v = test_vehicle(0);
        let model = e.add_direct_model(DirectModel { name: "test mount".into(), kind, ..test_gun_model() });
        v.guns.push(Gun { model, he: 10, ap: 0, heat: 0, sabot: 0, next: Tick(0) });
        e.set_vehicle(UnitId(1), v).unwrap();
        let gun = e.add_weapon_model(WeaponModel { name: "test mount".into(), kind: WeaponKind::Gun, range_min: [0.0; 4],
            range_max: [5_000.0, 0.0, 0.0, 0.0], ..sam(5_000.0, false) });
        let dummy = e.add_weapon_model(WeaponModel { range_max: [0.0, 0.0, 5_000.0, 0.0], speed: 10.0, ..sam(5_000.0, false) });
        for (id, w) in [(1, gun), (2, dummy)] {
            e.fit_weapons(UnitId(id), Arsenal { launchers: vec![launcher(w, 10, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
        }
        e.submit(Command::Fire { unit: UnitId(2), launcher: 0, aim: Aim::Unit(UnitId(1)), salvo: 1 });
        e.run_until(Tick(30));
        let mid = e.munitions()[0].id;
        e.world.resource_mut::<sense::Threats>().0.entry(0).or_default().insert(mid, Tick(30));
        e.run_until(Tick(150));
        let fired = e.engagements().iter().any(|ev| matches!(ev, Event::Launch { shooter: UnitId(1), aim: Aim::Munition(_), .. }));
        assert_eq!(fired, kind != DKind::MachineGun, "{kind:?}: {:?}", e.engagements());
    }
}

fn p28_game(name: &str, kind: WeaponKind, height: f64) -> Engine {
    let mut e = ground_pair(0.8, false);
    let mut u = e.world.get_mut::<Unit>(e.index[&UnitId(1)]).unwrap();
    u.motion = Motion::Kinematic;
    u.alt = height;
    let w = e.add_weapon_model(WeaponModel { name: name.into(), kind, speed: 100.0,
        range_max: [0.0, 0.0, 2_000.0, 0.0], ..sam(2000.0, false) });
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 40, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
    e
}

fn p28_sight(e: &mut Engine, id: u32, kind: SensorKind, range: f64) {
    let model = e.add_sensor_model(SensorModel { name: "test (laser)".into(), ..test_sensor(kind, LAND, range, 1.0) });
    e.fit_sensors(UnitId(id), vec![Fit { model, on: true }]).unwrap();
}

#[test]
fn p28_ground_burst_requires_low_pass_and_consumes_one_burst() {
    for (alt, left) in [(100.0, 20), (900.0, 40)] {
        let mut e = p28_game("test gun", WeaponKind::Gun, alt);
        e.run_until(Tick(30));
        assert_eq!(e.arsenal(UnitId(1)).unwrap().launchers[0].ready, left);
        assert_eq!(e.decisions().iter().any(|d| d.text.contains("p28_burst")), left == 20);
    }
}

#[test]
fn p28_laser_needs_a_mark_and_accepts_a_friendly_relay() {
    let mut e = p28_game("GBU-12 test", WeaponKind::Bomb, 100.0);
    e.run_until(Tick(30));
    assert!(launches(&e).is_empty());
    assert!(e.decisions().iter().any(|d| d.text.contains("p28_blocked")));
    assert_eq!(e.arsenal(UnitId(1)).unwrap().launchers[0].ready, 40);
    let mut e = p28_game("GBU-12 test", WeaponKind::Bomb, 100.0);
    p28_sight(&mut e, 1, SensorKind::Visual, 2000.0);
    e.run_until(Tick(30));
    assert_eq!(launches(&e).len(), 1);
    e.fit_sensors(UnitId(1), vec![]).unwrap();
    e.spawn(UnitSpec { id: UnitId(3), side: 0, platform: 0, lat: 55.0 * DEG, lon: 20.0 * DEG,
        alt: 100.0, hdg: 0.0, max_speed: 100.0, motion: Motion::Kinematic, spd: 0.0, fuel: 1.0, home: None }).unwrap();
    p28_sight(&mut e, 3, SensorKind::Visual, 2000.0);
    e.run_until(Tick(110));
    assert_eq!(e.munitions().len(), 1);
    e.fit_sensors(UnitId(3), vec![]).unwrap();
    e.run_until(Tick(210));
    assert!(e.munitions().is_empty());
    assert!(e.decisions().iter().any(|d| d.text.contains("p28_lost")));
}

#[test]
fn p28_night_mark_requires_thermal_with_reduced_range() {
    // P29: test the game radius, independent of the sensor catalogue range.
    for (kind, km, allowed) in [(SensorKind::Visual, 0.8, false), (SensorKind::Infrared, 7.6, false), (SensorKind::Infrared, 7.4, true)] {
        let mut e = p28_game("AGM-65E test", WeaponKind::Missile, 100.0);
        e.set_start(crate::astro::unix_time(2027, 12, 21, 23, 0, 0.0));
        p28_sight(&mut e, 1, kind, 100.0);
        let mut provider = e.unit(UnitId(1)).unwrap();
        let target = e.unit(UnitId(2)).unwrap();
        provider.lat = target.lat + km / 111.2 * DEG;
        let markers = support::Markers { laser: e.world.resource(), fits: e.world.resource(), models: e.world.resource(),
            land: e.world.resource::<LandData>().0.as_ref(), memo: e.world.resource() };
        assert_eq!(markers.provider([&provider].into_iter(), &provider, support::Mark::Endpoint(&target), true).is_some(), allowed);
        // The shot below stays at 800 m, inside both game radii.
        e.run_until(Tick(30));
        assert_eq!(!launches(&e).is_empty(), kind == SensorKind::Infrared);
    }
    let mut e = p28_game("AGM-65G test", WeaponKind::Missile, 100.0);
    e.run_until(Tick(30));
    assert_eq!(launches(&e).len(), 1);
}

#[test]
fn p28_direct_air_shooter_remains_an_air_target() {
    let mut e = ground_pair(2.0, false);
    let mut u = e.world.get_mut::<Unit>(e.index[&UnitId(1)]).unwrap();
    u.motion = Motion::Kinematic;
    u.alt = 100.0;
    let mut v = test_vehicle(0);
    for model in [DirectModel { name: "AGM-114R test".into(), ..test_atgm_model() },
                  DirectModel { kind: DKind::Autocannon, ..test_gun_model() }] {
        v.guns.push(Gun { model: e.add_direct_model(model), he: 0, ap: 4, heat: 0, sabot: 0, next: Tick(0) });
    }
    e.set_vehicle(UnitId(1), v).unwrap();
    p28_sight(&mut e, 1, SensorKind::Visual, 5000.0);
    let w = e.add_weapon_model(sam(5000.0, false));
    e.fit_weapons(UnitId(2), Arsenal { launchers: vec![launcher(w, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    assert_eq!(e.fire_at(UnitId(1), UnitId(2), 1, None, Tick(0)), Err(cb::Refusal::OutOfRange));
    e.submit(Command::FireAt { unit: UnitId(1), target: UnitId(2), gun: 0, round: None });
    e.submit(Command::Fire { unit: UnitId(2), launcher: 0, aim: Aim::Unit(UnitId(1)), salvo: 1 });
    e.run_until(Tick(30));
    assert_eq!(shots(&e), 1);
    assert_eq!(launches(&e).len(), 1);
    e.fit_sensors(UnitId(1), vec![]).unwrap();
    e.run_until(Tick(110));
    assert_eq!(results(&e), vec![HitResult::Lost]);
}

#[test]
fn p28_direct_night_penalty_only_affects_air_support() {
    let chance = |night: bool, airborne: bool, kind| {
        let mut e = ground_pair(0.8, false);
        if airborne {
            let mut u = e.world.get_mut::<Unit>(e.index[&UnitId(1)]).unwrap();
            u.motion = Motion::Kinematic;
            u.alt = 100.0;
        }
        if night { e.set_start(crate::astro::unix_time(2027, 12, 21, 23, 0, 0.0)); }
        let mut v = test_vehicle(0);
        let model = e.add_direct_model(DirectModel { kind, ..test_gun_model() });
        v.guns.push(Gun { model, he: 4, ap: 4, heat: 0, sabot: 0, next: Tick(0) });
        e.set_vehicle(UnitId(1), v).unwrap();
        e.fire_at(UnitId(1), UnitId(2), 0, Some(Round::He), Tick(0)).unwrap().p_hit
    };
    for kind in [DKind::Autocannon, DKind::Rocket] {
        assert_eq!(chance(true, true, kind), 0.5 * chance(false, true, kind));
        assert_eq!(chance(true, false, kind), chance(false, false, kind));
    }
}

#[test]
fn p29_terrain_is_checked_at_both_ends_only() {
    struct Ridge;
    impl crate::ground::Land for Ridge {
        fn elevation(&self, _: f64, _: f64) -> f64 { 500.0 }
        fn cover(&self, _: f64, _: f64) -> crate::ground::Cover { crate::ground::Cover::Grass }
    }
    for blocked_at_release in [true, false] {
        let mut e = p28_game("GBU-12 test", WeaponKind::Bomb, 100.0);
        p28_sight(&mut e, 1, SensorKind::Visual, 1.0);
        if blocked_at_release { e.set_land(std::sync::Arc::new(Ridge)); }
        e.run_until(Tick(30));
        if blocked_at_release {
            assert!(launches(&e).is_empty());
            assert!(e.decisions().iter().any(|d| d.text.contains("p28_blocked")));
            continue;
        }
        assert_eq!(launches(&e).len(), 1);
        e.set_land(std::sync::Arc::new(Ridge));
        e.run_until(Tick(210));
        assert_eq!(e.munitions().len(), 1);
        e.run_until(Tick(1000));
        assert!(e.decisions().iter().any(|d| d.text.contains("p28_lost")));
    }
}

#[test]
fn p29_without_an_airborne_provider_in_range_the_mark_ends() {
    for destroyed in [true, false] {
        let mut e = p28_game("GBU-12 test", WeaponKind::Bomb, 100.0);
        p28_sight(&mut e, 1, SensorKind::Visual, 50_000.0);
        e.run_until(Tick(30));
        assert_eq!(e.munitions().len(), 1);
        let mut u = e.world.get_mut::<Unit>(e.index[&UnitId(1)]).unwrap();
        if destroyed { u.alive = false; } else { u.lat -= 0.15 * DEG; }
        e.run_until(Tick(110));
        assert!(e.munitions().is_empty());
        assert!(e.decisions().iter().any(|d| d.text.contains("p28_lost")));
    }
}

#[test]
fn p32b_absent_interception_target_is_not_a_miss() {
    let mut e = p28_game("test", WeaponKind::Missile, 100.0);
    e.run_until(Tick(30));
    let id = e.munitions()[0].id;
    let m = e.world.resource_mut::<weapons::Munitions>().into_inner().live.get_mut(&id).unwrap();
    m.aim = Aim::Munition(999);
    m.range_left = 0.0;
    e.run_until(Tick(50));
    let ends: Vec<_> = e.engagements().iter().filter_map(|ev| match ev {
        Event::Lost { munition, why, .. } if *munition == id => Some(*why),
        _ => None,
    }).collect();
    assert_eq!(ends, [Loss::TargetGone]);
}

#[test]
fn p32b_structure_hits_accumulate_and_an_outage_precedes_destruction() {
    use damage::{Function, Rule, Status};
    let mut e = ground_pair(1.0, false);
    let id = UnitId(2);
    e.set_damage_points(id, 100.0).unwrap();
    e.set_structure(id, Rule { function: Function::Industrial, threshold: 0.5, repair: 3600.0, radius: 5.0 }).unwrap();
    for n in 1..=4 {
        e.world.resource_mut::<weapons::PendingEffects>().0.push(weapons::Hit {
            target: id, outcome: Outcome::Impact, radar_hit: false, explosive: 25.0, hits: 1,
            rel: 0.0, below: false, damage: 25.0, kind: WeaponKind::Bomb, miss: 0.0, salt: n,
        });
        e.run_until(Tick(u64::from(n) * 10));
        assert_eq!(e.hull(id).unwrap().dp_lost, 25.0 * f64::from(n));
        match n {
            1 => assert_eq!(e.status(id), Some(Status::Damaged)),
            2 | 3 => assert!(matches!(e.status(id), Some(Status::OutOfAction { .. }))),
            _ => assert_eq!(e.status(id), Some(Status::Destroyed)),
        }
    }
    assert_eq!(e.engagements().iter().filter(|ev| matches!(ev, Event::OutOfAction { unit, .. } if *unit == id)).count(), 1);
}

/// Registry 52.2: an explicit air doctrine of one round caps the interceptors a battery fires at
/// an incoming munition; without doctrine the cap stays two.
#[test]
fn p35_air_doctrine_caps_interceptors_per_munition() {
    for doctrine in [None, Some(1u8), Some(4u8)] {
        let mut e = ground_pair(4.0, false);
        let sam_w = e.add_weapon_model(WeaponModel { range_min: [0.0; 4], ..sam(10_000.0, false) });
        let dummy = e.add_weapon_model(WeaponModel { range_min: [0.0; 4], range_max: [0.0, 0.0, 10_000.0, 0.0], speed: 10.0, ..sam(10_000.0, false) });
        e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(sam_w, 4, 0, 1, 1), launcher(sam_w, 4, 0, 1, 1), launcher(sam_w, 4, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
        e.fit_weapons(UnitId(2), Arsenal { launchers: vec![launcher(dummy, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
        if let Some(r) = doctrine { e.submit(Command::SetWeaponDoctrine { side: 0, unit: None, domain: 0, rounds: r, range_pct: 90 }); }
        e.submit(Command::Fire { unit: UnitId(2), launcher: 0, aim: Aim::Unit(UnitId(1)), salvo: 1 });
        e.run_until(Tick(30));
        let mid = e.munitions()[0].id;
        e.world.resource_mut::<sense::Threats>().0.entry(0).or_default().insert(mid, Tick(30));
        e.run_until(Tick(200));
        let fired = e.engagements().iter().filter(|ev| matches!(ev, Event::Launch { shooter: UnitId(1), aim: Aim::Munition(m), .. } if *m == mid)).count();
        assert_eq!(fired, if doctrine == Some(1) { 1 } else { 2 }, "{doctrine:?}: {:?}", e.engagements());
    }
}

/// Registry 52.1: a missile whose target unit another round has destroyed ends "target gone",
/// not "missed"; with its target alive, it does not.
#[test]
fn p35_missile_at_a_destroyed_unit_ends_target_gone() {
    for destroyed in [true, false] {
        let mut e = p28_game("test", WeaponKind::Missile, 100.0);
        e.run_until(Tick(30));
        let id = e.munitions()[0].id;
        if destroyed { e.world.get_mut::<Unit>(e.index[&UnitId(2)]).unwrap().alive = false; }
        else { e.world.get_mut::<Unit>(e.index[&UnitId(2)]).unwrap().lat += 0.05 * DEG; }
        e.run_until(Tick(100 * 120));
        let ends: Vec<_> = e.engagements().iter().filter_map(|ev| match ev {
            Event::Lost { munition, why, .. } if *munition == id => Some(*why),
            _ => None,
        }).collect();
        if destroyed { assert_eq!(ends, [Loss::TargetGone], "{:?}", e.engagements()); }
        else { assert!(!ends.contains(&Loss::TargetGone), "{:?}", e.engagements()); }
    }
}

#[test]
fn p37b_explicit_laser_flags_survive_save_and_override_labels() {
    for (name, guided, sensor_name, designator, expected) in [
        ("Training store", true, "Training optic", true, 1),
        ("Training store", true, "Sniper", false, 0),
        ("GBU-12 test", false, "Training optic", false, 1),
    ] {
        let mut e = p28_game(name, WeaponKind::Bomb, 100.0);
        e.set_start(crate::astro::unix_time(2027, 6, 21, 12, 0, 0.0));
        let weapon = e.arsenal(UnitId(1)).unwrap().launchers[0].weapon;
        e.set_weapon_laser_guided(weapon, guided);
        let sensor = e.add_sensor_model(SensorModel {
            name: sensor_name.into(), ..test_sensor(SensorKind::Visual, LAND, 2000.0, 1.0)
        });
        e.set_laser_designator(sensor, designator);
        e.fit_sensors(UnitId(1), vec![Fit { model: sensor, on: true }]).unwrap();
        let image = Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
        let mut resumed = Engine::from_snapshot(&image).unwrap();
        e.run_until(Tick(30));
        resumed.run_until(Tick(30));
        assert_eq!(launches(&e).len(), expected);
        assert_eq!(e.engagements(), resumed.engagements());
        assert_eq!(e.decisions(), resumed.decisions());
    }
}

#[test]
fn p37b_save_65_defaults_to_legacy_flags() {
    let e = Engine::new(1);
    let mut image = e.snapshot().to_bytes();
    let mut raw = lz4_flex::decompress_size_prepended(&image[20..]).unwrap();
    // Format 67 appended the ammunition economy after the laser capabilities.
    raw.truncate(raw.len() - super::save::tail_len(&e.snapshot(), "ammo_economy"));
    let flags = bincode::serialize(&support::LaserFlags::default()).unwrap();
    assert!(raw.ends_with(&flags));
    raw.truncate(raw.len() - flags.len());
    image.truncate(20);
    image[8..12].copy_from_slice(&65_u32.to_le_bytes());
    image.extend(lz4_flex::compress_prepend_size(&raw));
    let decoded = Snapshot::from_bytes(&image).unwrap();
    assert!(decoded.laser.is_empty());
    assert_eq!(e.fingerprint(), Engine::from_snapshot(&decoded).unwrap().fingerprint());
}

/// Fire an incoming slow drone and give the defender its radar track.
fn p39_defence(km: f64, ir: bool, area: f64, speed: f64, gun: bool) -> (Engine, u32, u32) {
    let mut e = Engine::new(39);
    let ground = e.add_ground_model(crate::ground::test_tank());
    let defender = UnitSpec { motion: Motion::Ground(ground), ..mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0) };
    e.spawn(defender).unwrap();
    e.spawn(mover(2, 1, 55.0 + km / 111.2, 20.0, 0.0, 0.0, 0.0)).unwrap();
    let seeker = Seeker { kind: if ir { SeekerKind::Infrared } else { SeekerKind::ActiveRadar }, range: 30_000.0, half_fov: crate::math::PI };
    let w = e.add_weapon_model(WeaponModel { seeker: Some(seeker), ..sam(if ir { 10_000.0 } else { 30_000.0 }, false) });
    let dummy = e.add_weapon_model(WeaponModel { range_max: [0.0, 30_000.0, 30_000.0, 0.0], speed, rcs: area, ..sam(30_000.0, false) });
    let mut launchers = vec![launcher(w, 2, 0, 1, 1)];
    if gun {
        let model = e.add_weapon_model(WeaponModel { kind: WeaponKind::Gun, ..sam(10_000.0, false) });
        launchers.push(launcher(model, 2, 0, 1, 1));
    }
    e.fit_weapons(UnitId(1), Arsenal { launchers, ..Default::default() }).unwrap();
    e.fit_weapons(UnitId(2), Arsenal { launchers: vec![launcher(dummy, 1, 0, 1, 1)], ..Default::default() }).unwrap();
    e.submit(Command::Fire { unit: UnitId(2), launcher: 0, aim: Aim::Unit(UnitId(1)), salvo: 1 });
    e.run_until(Tick(30));
    let drone = e.munitions()[0].id;
    e.world.resource_mut::<sense::Threats>().0.entry(0).or_default().insert(drone, Tick(30));
    (e, w, drone)
}

fn p39_interceptor(e: &Engine, drone: u32) -> Option<u32> {
    e.engagements().iter().find_map(|ev| match *ev {
        Event::Launch { shooter: UnitId(1), weapon, aim: Aim::Munition(id), .. } if id == drone => Some(weapon),
        _ => None,
    })
}

#[test]
fn p39_ammo_economy_respects_overrides_and_nearby_threats() {
    for (on, override_on, km, protect, gun, expected) in [
        (false, None, 7.0, false, false, Some(0)),
        (true, None, 7.0, false, false, None),
        (true, Some(false), 7.0, false, false, Some(0)),
        (true, None, 4.0, false, false, Some(0)),
        (true, None, 7.0, true, false, Some(0)),
        (true, None, 7.0, false, true, Some(2)),
    ] {
        let (mut e, missile, drone) = p39_defence(km, false, 0.1, 50.0, gun);
        if protect {
            e.spawn(mover(3, 0, 55.0 + km / 111.2, 20.01, 0.0, 0.0, 0.0)).unwrap();
            e.submit(Command::DefineObjective { id: e.next_objective_id(0), side: 0, kind: missions::PlayerObjective::Protect { unit: UnitId(3) }, value: 1.0, phase: 0 });
        }
        e.submit(Command::SetAmmoEconomy { side: 0, unit: None, on: Some(on) });
        if let Some(value) = override_on {
            e.submit(Command::SetAmmoEconomy { side: 0, unit: Some(UnitId(1)), on: Some(value) });
        }
        e.run_until(Tick(60));
        let snapshot = Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
        let mut resumed = Engine::from_snapshot(&snapshot).unwrap();
        e.run_until(Tick(180));
        resumed.run_until(Tick(180));
        assert_eq!(e.engagements(), resumed.engagements());
        assert_eq!(p39_interceptor(&e, drone), expected.map(|n| missile + n), "{on} {override_on:?} {km} {protect} {gun}");
    }
}

#[test]
fn p39_short_range_ir_accepts_only_the_slow_drone_exception() {
    for (area, speed, expected) in [(0.038, 50.0, true), (0.038, 150.0, false), (0.01, 50.0, false)] {
        let (mut e, missile, drone) = p39_defence(4.0, true, area, speed, false);
        e.run_until(Tick(180));
        assert_eq!(p39_interceptor(&e, drone), expected.then_some(missile), "{area} {speed}");
    }
}

/// Save bytes of `snap` in an older format: the image without its tail from `cut` (or the whole
/// image), plus `extra` bytes, under the format number `v`.
fn p39_old_save(snap: &Snapshot, v: u32, cut: Option<&str>, extra: &[u8]) -> Vec<u8> {
    let bytes = snap.to_bytes();
    let mut raw = lz4_flex::decompress_size_prepended(&bytes[20..]).unwrap();
    if let Some(field) = cut { raw.truncate(raw.len() - super::save::tail_len(snap, field)); }
    raw.extend_from_slice(extra);
    let mut old = bytes[..20].to_vec();
    old[8..12].copy_from_slice(&v.to_le_bytes());
    old.extend(lz4_flex::compress_prepend_size(&raw));
    old
}

/// Save format 67 (registry 51.11): the ammunition economy by side and by unit is kept in the
/// image; a plain format 66 save is read with none, and a format 66 save of the provisional P39b
/// branch (economy appended as an optional extension) is read with its settings.
#[test]
fn p39_save_67_keeps_the_ammo_economy_and_reads_format_66() {
    let (mut e, _, _) = p39_defence(7.0, false, 0.1, 50.0, false);
    e.submit(Command::SetAmmoEconomy { side: 0, unit: None, on: Some(true) });
    e.submit(Command::SetAmmoEconomy { side: 0, unit: Some(UnitId(1)), on: Some(false) });
    e.submit(Command::SetAmmoEconomy { side: 1, unit: Some(UnitId(2)), on: Some(true) });
    // Game rules of the air tactics (48.15, 48.17), also in format 67.
    e.submit(Command::SetAirTactic { side: 0, unit: None, tactic: airtactics::RADAR_BATTERY as u8, on: Some(true) });
    e.submit(Command::SetAirTactic { side: 1, unit: Some(UnitId(2)), tactic: airtactics::PLAN_FIRST as u8, on: Some(false) });
    e.run_until(Tick(40));
    let snap = e.snapshot();
    assert!(!snap.air_rules.is_empty());
    assert_eq!(snap.ammo_economy.sides.iter().copied().collect::<Vec<_>>(), vec![0]);
    assert_eq!(snap.ammo_economy.units.get(&UnitId(1)), Some(&false));
    assert_eq!(snap.ammo_economy.units.get(&UnitId(2)), Some(&true));
    let bytes = snap.to_bytes();
    assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), super::save::SAVE_FORMAT);
    let back = Snapshot::from_bytes(&bytes).unwrap();
    assert_eq!(back, snap);
    let mut resumed = Engine::from_snapshot(&back).unwrap();
    assert_eq!(resumed.ammo_economy(), e.ammo_economy());
    assert_eq!(resumed.fingerprint(), e.fingerprint());
    e.run_until(Tick(180));
    resumed.run_until(Tick(180));
    assert_eq!(e.engagements(), resumed.engagements());
    assert_eq!(e.fingerprint(), resumed.fingerprint());

    // Plain format 66: no economy in the image.
    let plain = p39_old_save(&snap, 66, Some("ammo_economy"), &[]);
    let read = Snapshot::from_bytes(&plain).unwrap();
    assert_eq!(read.ammo_economy, weapons::AmmoEconomy::default());
    assert!(read.air_rules.is_empty());
    assert_eq!(read.laser, snap.laser);
    assert_eq!(read.units, snap.units);
    // Format 66 of the provisional P39b branch: economy appended after the laser capabilities.
    let ext = bincode::serialize(&snap.ammo_economy).unwrap();
    let provisional = p39_old_save(&snap, 66, Some("ammo_economy"), &ext);
    let read = Snapshot::from_bytes(&provisional).unwrap();
    assert_eq!(read.ammo_economy, snap.ammo_economy);
    assert!(read.air_rules.is_empty());
    assert_eq!(Snapshot { air_rules: snap.air_rules.clone(), ..read }, snap);
    // Format 65 (before the laser capabilities) still reads with no economy.
    let older = p39_old_save(&snap, 65, Some("laser"), &[]);
    assert_eq!(Snapshot::from_bytes(&older).unwrap().ammo_economy, weapons::AmmoEconomy::default());
}

/// The economy settings by side and by unit, given as journaled orders, are found again by a
/// replay from the initial image and kept by a resume in the middle of the replay.
#[test]
fn p39_replay_keeps_the_ammo_economy_settings() {
    let mut e = Engine::new(7);
    e.spawn(mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 1, 55.2, 20.0, 0.0, 0.0, 0.0)).unwrap();
    let initial = e.snapshot();
    e.run_until(Tick(10));
    e.submit(Command::SetAmmoEconomy { side: 0, unit: None, on: Some(true) });
    e.run_until(Tick(20));
    e.submit(Command::SetAmmoEconomy { side: 0, unit: Some(UnitId(1)), on: Some(false) });
    e.submit(Command::SetAmmoEconomy { side: 1, unit: Some(UnitId(2)), on: Some(true) });
    e.run_until(Tick(30));
    e.submit(Command::SetAmmoEconomy { side: 1, unit: Some(UnitId(2)), on: None });
    e.submit(Command::SetAirTactic { side: 0, unit: Some(UnitId(1)), tactic: airtactics::PLAN_FIRST as u8, on: Some(true) });
    e.run_until(Tick(50));
    let journal = e.journal().to_vec();
    let land = e.land();
    let r = Engine::replay(&initial, &journal, Tick(50), &land, None).unwrap();
    assert_eq!(r.ammo_economy(), e.ammo_economy());
    assert!(r.ammo_economy().on(0, UnitId(3)));
    assert!(!r.ammo_economy().on(0, UnitId(1)));
    assert!(!r.ammo_economy().on(1, UnitId(2)));
    assert_eq!(r.world.resource::<airtactics::AirRules>(), e.world.resource::<airtactics::AirRules>());
    assert_eq!(r.fingerprint(), e.fingerprint());
    // Resume from a save taken in the middle, then carry on: same settings, same state.
    let mid = Engine::replay(&initial, &journal, Tick(25), &land, None).unwrap();
    let mut resumed = Engine::from_snapshot(&Snapshot::from_bytes(&mid.snapshot().to_bytes()).unwrap()).unwrap();
    resumed.run_until(Tick(50));
    assert_eq!(resumed.ammo_economy(), e.ammo_economy());
    assert_eq!(resumed.fingerprint(), e.fingerprint());
}

#[test]
fn p47_a_command_launcher_waits_for_the_previous_impact() {
    let mut e = duel(4.5, crate::math::PI, false, 5);
    let mut target = e.vehicle(UnitId(2)).unwrap().clone();
    target.ce = [8.0; 7];
    target.smoke = 0;
    e.set_vehicle(UnitId(2), target).unwrap();
    let fire = Command::FireAt { unit: UnitId(1), target: UnitId(2), gun: 1, round: None };
    e.submit(fire);
    e.run_until(Tick(1610));
    assert_eq!(shots(&e), 1);
    let impact = e.battlefield().shots[0].impact;
    e.submit(fire);
    e.run_until(Tick(1630));
    assert_eq!(shots(&e), 1, "the tube is ready but the gunner is still guiding");
    e.run_until(Tick(impact.0 + 100));
    assert!(e.battlefield().shots.is_empty());
    assert!(e.fire_at(UnitId(1), UnitId(2), 1, None, e.tick()).is_ok());
    assert_eq!(shots(&e), 2);
}

fn p47_carrier_gun(e: &mut Engine, id: UnitId) {
    let model = e.add_direct_model(DirectModel {
        kind: DKind::Autocannon, range: 3000.0, cycle: 0.1, pen_he: 0.001, pen_ke: 0.023, ..test_gun_model()
    });
    let mut carrier = e.vehicle(id).unwrap().clone();
    carrier.class = VClass::Carrier;
    carrier.guns = vec![Gun { model, he: 40, ap: 40, heat: 0, sabot: 0, next: Tick(0) }];
    e.set_vehicle(id, carrier).unwrap();
    e.submit(Command::SetRoe { unit: id, level: RoeLevel::Free });
}

fn p47_enemy(e: &mut Engine, id: UnitId, offset_km: f64, class: VClass) {
    let template = e.unit(UnitId(2)).unwrap();
    e.spawn(UnitSpec { id, motion: template.motion, ..mover(id.0, 1, 55.0 + offset_km / 111.2, 20.0, 0.0, 180.0, 0.0) }).unwrap();
    let sig = e.add_signature(Signature { visual: [4000.0; 4], visual_class: [1000.0; 4], ..Default::default() });
    e.set_signature(id, sig).unwrap();
    let mut v = test_vehicle(0);
    v.class = class;
    v.ke = [0.026; 7];
    e.set_vehicle(id, v).unwrap();
}

#[test]
fn p47_carrier_switches_to_a_round_that_can_hurt_an_armoured_vehicle() {
    let mut e = ground_pair(1.0, false);
    p47_carrier_gun(&mut e, UnitId(1));
    let mut target = test_vehicle(0);
    target.class = VClass::Carrier;
    target.ke = [0.026; 7]; // Low enough to prefer HE, high enough to reject that particular round.
    e.set_vehicle(UnitId(2), target).unwrap();
    e.run_until(Tick(600));
    assert!(e.engagements().iter().any(|event| matches!(event, Event::DirectShot {
        shooter: UnitId(1), target: UnitId(2), round: Round::Ap, ..
    })));
}

#[test]
fn p47_automatic_bursts_favour_armour_and_leave_time_to_observe() {
    let mut e = ground_pair(0.5, false);
    p47_carrier_gun(&mut e, UnitId(1));
    let mut soft = test_vehicle(0);
    soft.class = VClass::Light;
    soft.ke = [0.0; 7];
    e.set_vehicle(UnitId(2), soft).unwrap();
    p47_enemy(&mut e, UnitId(3), 1.5, VClass::Carrier);
    e.run_until(Tick(6000));
    let fire: Vec<_> = e.engagements().iter().filter_map(|event| match event {
        Event::DirectShot { t, shooter: UnitId(1), target, .. } => Some((*t, *target)),
        _ => None,
    }).collect();
    assert_eq!(fire.first().map(|x| x.1), Some(UnitId(3)), "{fire:?}");
    assert!((2..=4).contains(&fire.len()), "{fire:?}");
    assert!(fire.windows(2).all(|pair| pair[1].0.0 - pair[0].0.0 >= 1500));
}

#[test]
fn p47_other_shooters_pass_over_a_target_with_a_missile_in_flight() {
    let mut e = duel(1.0, crate::math::PI, false, 5);
    p47_enemy(&mut e, UnitId(4), 1.8, VClass::Carrier);
    let mut first = test_vehicle(0);
    first.class = VClass::Carrier;
    first.ke = [0.026; 7];
    e.set_vehicle(UnitId(2), first).unwrap();
    let source = e.unit(UnitId(1)).unwrap();
    e.spawn(UnitSpec { motion: source.motion, ..mover(3, 0, 54.999, 20.0, 0.0, 0.0, 0.0) }).unwrap();
    e.set_vehicle(UnitId(3), test_vehicle(0)).unwrap();
    p47_carrier_gun(&mut e, UnitId(3));
    let mut shooter = e.vehicle(UnitId(3)).unwrap().clone();
    shooter.guns[0].he = 0;
    e.set_vehicle(UnitId(3), shooter).unwrap();
    let sensor = e.add_sensor_model(test_sensor(SensorKind::Visual, LAND, 8000.0, 1.0));
    e.fit_sensors(UnitId(3), vec![Fit { model: sensor, on: true }]).unwrap();
    e.submit(Command::FireAt { unit: UnitId(1), target: UnitId(2), gun: 1, round: None });
    e.run_until(Tick(400));
    assert!(e.engagements().iter().any(|event| matches!(event, Event::DirectShot {
        shooter: UnitId(1), target: UnitId(2), round: Round::Missile, ..
    })));
    assert!(e.engagements().iter().any(|event| matches!(event, Event::DirectShot {
        shooter: UnitId(3), target: UnitId(4), ..
    })), "{:?}", e.engagements());
    assert!(!e.engagements().iter().any(|event| matches!(event, Event::DirectShot {
        shooter: UnitId(3), target: UnitId(2), ..
    })));
}

#[test]
fn p47_a_loiterer_searches_then_dives_on_its_selected_target() {
    let mut e = ground_pair(1.0, false);
    let sensor = e.add_sensor_model(test_sensor(SensorKind::Radar, AIR, 2000.0, 1.0));
    e.fit_sensors(UnitId(2), vec![Fit { model: sensor, on: true }]).unwrap();
    let weapon = e.add_weapon_model(WeaponModel {
        kind: WeaponKind::Missile, range_min: [0.0; 4], range_max: [0.0, 7000.0, 7000.0, 0.0], kin: None,
        seeker: None, speed: 40.0, lethal_radius: 20.0, cep: [1.0; 2], ..sam(7000.0, false)
    });
    e.set_loiter(weapon, 120.0);
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(weapon, 1, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    let target = e.unit(UnitId(2)).unwrap();
    let aim = Aim::Area { lat: target.lat, lon: target.lon, radius: 300.0 };
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim, salvo: 1 });
    e.run_until(Tick(12000));
    assert!(e.engagements().iter().any(|x| matches!(x, Event::Lock { target: UnitId(2), .. })), "{:?}", e.engagements());
    assert!(e.engagements().iter().any(|x| matches!(x, Event::Arrival { target: UnitId(2), miss: 0.0, .. })), "{:?}", e.engagements());
}

#[test]
fn p47_ground_aa_rejects_long_slant_shots_and_spaces_bursts() {
    let mut e = ground_pair(1.0, false);
    let gun = e.add_weapon_model(WeaponModel { kind: WeaponKind::Gun, kin: None, seeker: None, speed: 2000.0,
        explosive: 0.0, ..sam(6000.0, false) });
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(gun, 4, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.spawn(mover(3, 1, 55.0, 20.0, 3100.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(4, 1, 55.0, 20.0, 1500.0, 0.0, 0.0)).unwrap();
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(3)), salvo: 1 });
    e.run_until(Tick(50));
    assert!(launches(&e).is_empty());
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(4)), salvo: 3 });
    e.run_until(Tick(1150));
    let times: Vec<_> = e.engagements().iter().filter_map(|x| if let Event::Launch { t, .. } = x { Some(t.0) } else { None }).collect();
    assert_eq!(times.len(), 3, "{:?}", e.engagements());
    assert!(times.windows(2).all(|pair| pair[1] - pair[0] >= 500));
}
