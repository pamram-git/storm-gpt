//! F-34: zones of engagement (rules of a side for the contacts inside a zone, after the unit's
//! own setting and before the formation's, mission's and side's) and postures by contact (the
//! player's judgement in place of the classification for the fire on the units' own).

use super::save::Snapshot;
use super::sense::{Fit, RadarPhys, SensorKind, AIR, SURFACE};
use super::tests::{launcher, mover, test_sensor};
use super::weapons::{Arsenal, Event, Posture, RoeExt, RoeLevel, RoeZone, WeaponKind, WeaponModel};
use super::*;
use crate::math::DEG;

fn sam() -> WeaponModel {
    WeaponModel { name: "test SAM".into(), kind: WeaponKind::Missile, range_min: [1000.0, 1000.0, 0.0, 0.0],
        range_max: [40_000.0, 40_000.0, 0.0, 0.0], speed: 600.0, explosive: 20.0, pok: [0.0; 4], needs_channel: false,
        kin: None, profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }, stage: None, seeker: None, lethal_radius: 10.0,
        decoy: None, cep: [0.0; 2], rounds: 1, torpedo: None, wire: false, damage: 10.0, rcs: 0.1 }
}

/// An armed ship of side 0 with a radar, and an enemy ship 30 km north (55.27° N, 18° E).
fn ships(seed: u64) -> Engine {
    let mut e = Engine::new(seed);
    let mut m = test_sensor(SensorKind::Radar, AIR | SURFACE, 80_000.0, 1.0);
    m.radar = Some(RadarPhys { r50_5m2: 60_000.0, doppler: false, frequency: 9.5e9 });
    let radar = e.add_sensor_model(m);
    e.spawn(mover(1, 0, 55.0, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(2, 1, 55.27, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    let w = e.add_weapon_model(sam());
    e.fit_weapons(UnitId(1), Arsenal { launchers: vec![launcher(w, 4, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    e.submit(Command::SetWeaponDoctrine { side: 0, unit: None, domain: 1, rounds: 4, range_pct: 90 });
    e
}

fn launched(e: &Engine) -> usize { e.engagements().iter().filter(|x| matches!(x, Event::Launch { .. })).count() }

/// A circle of 10 km round the enemy ship.
fn zone(side: u8, level: RoeLevel) -> Command { Command::DefineRoeZone { id: 1, side, level, lat: 55.27 * DEG, lon: 18.0 * DEG, radius: 10_000.0 } }

fn contact(e: &Engine) -> u32 { e.picture(0).track_of(UnitId(2)).map(|t| t.contact).expect("enemy seen") }

/// Order of priority: a zone comes before the side's rules, the unit's own setting before the zone.
#[test]
fn zone_comes_after_the_unit_and_before_the_side() {
    // Weapons free for the side, held in the zone: no fire.
    let mut e = ships(41);
    e.submit(Command::SetSideRoe { side: 0, level: RoeLevel::Free });
    e.submit(zone(0, RoeLevel::Hold));
    e.run_until(Tick(100 * 60));
    let c = contact(&e);
    assert_eq!(launched(&e), 0, "{:?}", e.engagements());
    assert_eq!(e.roe_at_contact(UnitId(1), c), Some(RoeLevel::Hold));
    assert_eq!(e.roe_against(UnitId(1), SURFACE), Some(RoeLevel::Free), "the general rules are the side's");
    // Saved and read back alike (format 54).
    let back = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.fingerprint(), e.fingerprint());
    assert_eq!(back.roe_ext(), e.roe_ext());
    // The unit's own setting comes before the zone: it fires.
    e.submit(Command::SetRoe { unit: UnitId(1), level: RoeLevel::Free });
    e.run_until(Tick(100 * 120));
    assert_eq!(e.roe_at_contact(UnitId(1), c), Some(RoeLevel::Free));
    assert!(launched(&e) > 0);

    // Weapons held for the side, free in the zone: it fires; a zone of the other side is not its.
    let mut e = ships(42);
    e.submit(Command::SetSideRoe { side: 0, level: RoeLevel::Hold });
    e.submit(zone(1, RoeLevel::Free));
    e.run_until(Tick(100 * 60));
    assert_eq!(launched(&e), 0, "the enemy's zone does not apply");
    e.submit(zone(0, RoeLevel::Free));
    e.run_until(Tick(100 * 120));
    assert_eq!(e.roe_at_contact(UnitId(1), contact(&e)), Some(RoeLevel::Free));
    assert!(launched(&e) > 0);
    // Removing the zone: back to the side's rules.
    e.submit(Command::RemoveRoeZone { id: 1 });
    e.run_until(Tick(100 * 121));
    assert_eq!(e.roe_at_contact(UnitId(1), contact(&e)), Some(RoeLevel::Hold));
    assert!(e.roe_ext().is_empty());
}

/// A polygon drawn point by point; outside the zone the side's rules apply; overlapping zones:
/// the most restrictive.
#[test]
fn polygon_zone_and_overlaps() {
    let mut e = ships(43);
    e.submit(Command::SetSideRoe { side: 0, level: RoeLevel::Hold });
    e.submit(Command::DefineRoeZone { id: 7, side: 0, level: RoeLevel::Free, lat: 0.0, lon: 0.0, radius: 0.0 });
    for (la, lo) in [(55.2, 17.9), (55.2, 18.1), (55.35, 18.1), (55.35, 17.9)] { e.submit(Command::AddRoeZonePoint { id: 7, lat: la * DEG, lon: lo * DEG }); }
    e.run_until(Tick(100 * 120));
    let z = &e.roe_ext().zones[&7];
    assert_eq!(z.polygon.len(), 4);
    assert!(z.contains(55.27 * DEG, 18.0 * DEG) && !z.contains(55.0 * DEG, 18.0 * DEG));
    assert!(launched(&e) > 0, "fired at the contact inside the polygon");
    assert_eq!(e.next_roe_zone_id(), 8);
    // Overlaps (pure function): hold before tight before free.
    let mut rx = RoeExt::default();
    let circle = |level| RoeZone { side: 0, level, lat: 55.0 * DEG, lon: 18.0 * DEG, radius: 5_000.0, ..Default::default() };
    rx.zones.insert(1, circle(RoeLevel::Free));
    rx.zones.insert(2, circle(RoeLevel::Tight));
    assert_eq!(rx.zone_level(0, 55.0 * DEG, 18.0 * DEG), Some(RoeLevel::Tight));
    rx.zones.insert(3, circle(RoeLevel::Hold));
    assert_eq!(rx.zone_level(0, 55.0 * DEG, 18.0 * DEG), Some(RoeLevel::Hold));
    assert_eq!(rx.zone_level(1, 55.0 * DEG, 18.0 * DEG), None);
    assert_eq!(rx.zone_level(0, 56.0 * DEG, 18.0 * DEG), None);
}

/// Posture by contact: neutral, assumed friend or ignored are not engaged under weapons free;
/// hostile is engaged under weapons tight though not identified; dropped when the contact is lost.
#[test]
fn posture_by_contact() {
    use super::weapons::auto_allowed;
    // The decision itself.
    for p in [Posture::Neutral, Posture::Friend, Posture::Ignore] { assert!(!auto_allowed(RoeLevel::Free, Some(p), true)); }
    assert!(auto_allowed(RoeLevel::Tight, Some(Posture::Hostile), false));
    assert!(!auto_allowed(RoeLevel::Hold, Some(Posture::Hostile), true));
    assert!(auto_allowed(RoeLevel::Tight, None, true) && !auto_allowed(RoeLevel::Tight, None, false) && auto_allowed(RoeLevel::Free, None, false));

    // Weapons free, contact set neutral: no fire; back to the classification: fire.
    let mut e = ships(44);
    e.run_until(Tick(100 * 20));
    let c = contact(&e);
    e.submit(Command::SetPosture { side: 0, contact: c, posture: Some(Posture::Neutral) });
    e.submit(Command::SetSideRoe { side: 0, level: RoeLevel::Free });
    e.run_until(Tick(100 * 80));
    assert_eq!(e.posture(0, c), Some(Posture::Neutral));
    assert_eq!(launched(&e), 0, "{:?}", e.engagements());
    e.submit(Command::SetPosture { side: 0, contact: c, posture: None });
    e.run_until(Tick(100 * 140));
    assert!(launched(&e) > 0);

    // Weapons tight, contact not identified: no fire; set hostile: fire.
    let mut e = ships(45);
    e.run_until(Tick(100 * 60));
    let c = contact(&e);
    assert_ne!(e.picture(0).tracks[&c].class, super::sense::Class::Identified, "test premise");
    assert_eq!(launched(&e), 0);
    e.submit(Command::SetPosture { side: 0, contact: c, posture: Some(Posture::Hostile) });
    e.run_until(Tick(100 * 120));
    assert!(launched(&e) > 0);
    // A posture on a contact the side does not hold is refused.
    e.submit(Command::SetPosture { side: 0, contact: 999, posture: Some(Posture::Ignore) });
    e.run_until(Tick(100 * 121));
    assert_eq!(e.posture(0, 999), None);
    // Radar off: the contact is lost (30 min), its posture with it.
    e.submit(Command::SetEmission { unit: UnitId(1), on: false });
    e.run_until(Tick(100 * (121 + 35 * 60)));
    assert!(!e.picture(0).tracks.contains_key(&c));
    assert_eq!(e.posture(0, c), None);
    assert!(e.roe_ext().is_empty());
}
