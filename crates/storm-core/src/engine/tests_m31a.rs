//! Lot M31a, point 26.33: the neutral side (decision of P, 06/12/2026): passive, never engaged
//! on anyone's own, fired on only by an explicit order (an overstep for the geopolitics), seen by
//! both sides as an ordinary contact, never firing.

use super::geopol::{GeoConfig, GeoKind, Territory};
use super::sense::{Fit, RadarPhys, SensorKind, AIR, SURFACE};
use super::tests::{launcher, mover, test_sensor};
use super::weapons::{Aim, Arsenal, Event, RoeLevel, WeaponKind, WeaponModel};
use super::*;

fn sam() -> WeaponModel {
    WeaponModel { name: "test SAM".into(), kind: WeaponKind::Missile, range_min: [1000.0, 1000.0, 0.0, 0.0],
        range_max: [40_000.0, 40_000.0, 0.0, 0.0], speed: 600.0, explosive: 20.0, pok: [0.0; 4], needs_channel: false,
        kin: None, profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None, lethal_radius: 10.0,
        decoy: None, cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 }
}

/// An armed ship of `side` with a radar, and a ship of `other` 30 km north.
fn ships(seed: u64, side: u8, other: u8) -> Engine {
    let mut e = Engine::new(seed);
    let mut m = test_sensor(SensorKind::Radar, AIR | SURFACE, 80_000.0, 1.0);
    m.radar = Some(RadarPhys { r50_5m2: 60_000.0, doppler: false, frequency: 9.5e9 });
    let radar = e.add_sensor_model(m);
    e.spawn(mover(1, side, 55.0, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, other, 55.27, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    let w = e.add_weapon_model(sam());
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 4, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::SetWeaponDoctrine { side: 0, unit: None, domain: 1, rounds: 4, range_pct: 90 });
    e
}

fn launched(e: &Engine) -> usize { e.engagements().iter().filter(|x| matches!(x, Event::Launch { .. })).count() }

/// Weapons free: an enemy ship is engaged on the unit's own, a neutral one never, though it is a
/// contact of the picture like any other.
#[test]
fn a_neutral_is_never_engaged_automatically() {
    let mut e = ships(31, 0, NEUTRAL_SIDE);
    e.submit(Command::SetRoe { unit: UnitId(1), level: RoeLevel::Free });
    e.run_until(Tick(100 * 60));
    assert!(e.picture(0).track_of(UnitId(2)).is_some(), "the neutral is a contact");
    assert_eq!(launched(&e), 0, "{:?}", e.engagements());
    // The same ship of the enemy side is engaged.
    let mut e = ships(31, 0, 1);
    e.submit(Command::SetRoe { unit: UnitId(1), level: RoeLevel::Free });
    e.run_until(Tick(100 * 60));
    assert!(launched(&e) > 0);
}

/// An attack order fires at the neutral; with the geopolitics on, it counts as a strike on a
/// neutral country (an overstep at every level).
#[test]
fn an_attack_order_on_a_neutral_fires_and_is_an_overstep() {
    let mut e = ships(32, 0, NEUTRAL_SIDE);
    e.set_geopolitics(GeoConfig::default(), [3, 3], [Territory::default(), Territory::default()], Territory::default(),
        [17.0 * crate::math::DEG, 54.0 * crate::math::DEG, 19.0 * crate::math::DEG, 56.0 * crate::math::DEG]);
    e.run_until(Tick(100 * 20));
    let c = e.picture(0).track_of(UnitId(2)).map(|t| t.contact).expect("seen");
    e.submit(Command::Attack { unit: UnitId(1), contact: c });
    e.run_until(Tick(100 * 60));
    assert!(launched(&e) > 0, "{:?}", e.engagements());
    let g = e.geopolitics();
    assert!(g.sides[0].neutral_strikes > 0);
    assert!(g.events.iter().any(|ev| ev.side == 0 && ev.kind == GeoKind::Neutral));
}

/// Both sides see the neutral as a contact through their sensors; the neutral does not fire,
/// neither on its own nor on an order.
#[test]
fn both_sides_see_a_neutral_and_a_neutral_never_fires() {
    let mut e = ships(33, NEUTRAL_SIDE, 1);
    let mut m = test_sensor(SensorKind::Radar, AIR | SURFACE, 80_000.0, 1.0);
    m.radar = Some(RadarPhys { r50_5m2: 60_000.0, doppler: false, frequency: 9.5e9 });
    let radar = e.add_sensor_model(m);
    e.fit_sensors(UnitId(2), vec![Fit { model: radar, on: true }]).unwrap();
    e.spawn(mover(3, 0, 54.73, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.fit_sensors(UnitId(3), vec![Fit { model: radar, on: true }]).unwrap();
    e.submit(Command::SetRoe { unit: UnitId(1), level: RoeLevel::Free });
    e.run_until(Tick(100 * 30));
    assert!(e.picture(0).track_of(UnitId(1)).is_some(), "blue sees the neutral");
    assert!(e.picture(1).track_of(UnitId(1)).is_some(), "red sees the neutral");
    e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
    e.run_until(Tick(100 * 60));
    assert_eq!(launched(&e), 0, "{:?}", e.engagements());
    // Its losses count on neither side.
    assert_eq!(e.losses_by_side(0), [(0, 1), (0, 1)]);
}

/// A world with a neutral unit saves and resumes bit for bit.
#[test]
fn a_world_with_a_neutral_resumes_bit_for_bit() {
    let mut e = ships(34, 0, NEUTRAL_SIDE);
    e.submit(Command::SetRoe { unit: UnitId(1), level: RoeLevel::Free });
    e.submit(Command::SetSpeed { unit: UnitId(2), speed: 8.0 });
    e.run_until(Tick(100 * 30));
    let snap = save::Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap();
    let mut r = Engine::from_snapshot(&snap).unwrap();
    assert_eq!(r.unit(UnitId(2)).unwrap().side, NEUTRAL_SIDE);
    e.run_until(Tick(100 * 300));
    r.run_until(Tick(100 * 300));
    assert_eq!(e.fingerprint(), r.fingerprint());
    assert_eq!(launched(&r), 0);
}
