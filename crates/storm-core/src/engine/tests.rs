//! Determinism tests of the engine (lot P1): continuous run = save + resume = replay,
//! 1 thread = several threads, orders applied at the next tick and journaled.

use super::save::{Replay, SaveError, Snapshot, KEYFRAME_TICKS};
use super::*;
use crate::math::DEG;

/// `n` units; one in four (ids 1003, 1007…) is an aircraft flying the test flight model, one in
/// four (ids 1002, 1006…) a submarine with the test model.
fn world(n: u32, seed: u64) -> Engine {
    let mut e = Engine::new(seed);
    let fighter = e.add_air_model(crate::flight::test_fighter());
    let kilo = e.add_sea_model(crate::naval::test_kilo());
    for i in 0..n {
        let lat = (54.0 + (i % 40) as f64 * 0.05) * DEG;
        let lon = (14.0 + (i / 40) as f64 * 0.07) * DEG;
        let air = i % 4 == 3;
        let (motion, alt, spd, fuel, max_speed) = if air { (Motion::Air(fighter), 3000.0 + i as f64, 240.0, 1500.0 + i as f64, 340.0) }
                                                  else if i % 4 == 2 { (Motion::Sea(kilo), -50.0 - i as f64 % 30.0, 0.0, 100_000.0, 12.0) }
                                                  else { (Motion::Kinematic, 0.0, 0.0, 0.0, 5.0 + (i % 50) as f64) };
        e.spawn(UnitSpec { id: UnitId(1000 + i), side: (i % 2) as u8, platform: i % 17, lat, lon, alt,
                           hdg: 0.0, max_speed, motion, spd, fuel }).unwrap();
    }
    e
}

/// Orders given along the run: (tick at which they are submitted, command).
fn script(n: u32) -> Vec<(u64, Command)> {
    let mut v = Vec::new();
    for i in 0..n {
        let u = UnitId(1000 + i);
        v.push((0, Command::Goto { unit: u, lat: (57.0 - (i % 7) as f64 * 0.3) * DEG, lon: (20.0 + (i % 5) as f64 * 0.4) * DEG, speed: 400.0 }));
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
fn goto_reaches_target_at_platform_speed() {
    let mut e = world(1, 1);
    let (lat0, lon0) = (e.unit(UnitId(1000)).unwrap().lat, e.unit(UnitId(1000)).unwrap().lon);
    let (lat1, lon1) = motion::destination(lat0, lon0, 90.0 * DEG, 1000.0); // 1 km east
    e.submit(Command::Goto { unit: UnitId(1000), lat: lat1, lon: lon1, speed: 1e6 }); // clamped to 5 m/s
    e.run_until(Tick(100 * 150)); // 150 s
    let u = e.unit(UnitId(1000)).unwrap();
    let (d, _) = motion::distance_bearing(u.lat, u.lon, lat1, lon1);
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
    run(&mut b, &s, end);

    let c = Engine::replay(&initial, a.journal(), Tick(end)).unwrap();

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
    let (r, last) = Replay::build(initial, a.journal().to_vec(), Tick(end)).unwrap();
    assert_eq!(last.fingerprint(), a.fingerprint());
    assert_eq!(r.keyframes(), vec![Tick(0), Tick(KEYFRAME_TICKS), Tick(2 * KEYFRAME_TICKS)]);
    let mid = Tick(KEYFRAME_TICKS + 777);
    let mut direct = world(50, 5);
    run(&mut direct, &s, mid.0);
    assert_eq!(r.seek(mid).unwrap().fingerprint(), direct.fingerprint());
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
    assert!(e.spawn(UnitSpec { id: UnitId(1000), side: 0, platform: 0, lat: 0.0, lon: 0.0, alt: 0.0, hdg: 0.0, max_speed: 1.0, motion: Motion::Kinematic, spd: 0.0, fuel: 0.0 }).is_err());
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
    assert!((u.hdg - 90.0 * DEG).abs() < 5.0 * DEG);
    // A crosswind does not push the aircraft off its route: it crabs.
    e.set_wind(Wind { east: 0.0, north: 30.0 });
    e.run_until(Tick(100 * 240));
    let u = e.unit(id).unwrap();
    assert_eq!(e.stats().arrivals, 1, "{u:?}");
    // Out of fuel, low: it glides down and crashes.
    e.submit(Command::SetAltitude { unit: id, alt: 0.0 });
    e.run_until(Tick(100 * 3600 * 2));
    assert!(!e.unit(id).unwrap().alive);
    assert_eq!(e.stats().crashes, 1);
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
    assert!(motion::distance_bearing(u.lat, u.lon, lat1, lon1).0 < 100.0 && (u.alt + 150.0).abs() < 1.0 && u.battery < 8000.0, "{u:?}");
    // Stopped: it no longer moves.
    e.run_until(Tick(100 * 3900));
    let v = e.unit(id).unwrap();
    assert!(v.spd < 0.05 && motion::distance_bearing(u.lat, u.lon, v.lat, v.lon).0 < 60.0, "{v:?}");
}

#[test]
fn rates_are_phase_shifted() {
    let due = |r: Rate| (0..1000).filter(|&t| r.due(Tick(t))).collect::<Vec<_>>();
    assert_eq!(due(Rate::Hz10).len(), 100);
    assert_eq!(due(Rate::Hz1), vec![50, 150, 250, 350, 450, 550, 650, 750, 850, 950]);
    assert_eq!(due(Rate::Hz01), vec![505]);
}
