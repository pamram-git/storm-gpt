//! Registry 24.39: a contact keeps the objects it covers (a column in one ground-radar contact),
//! passes to one of them when its own object is destroyed, and saves them (format 55). Fixed seeds.

use super::save::{tail_len, Snapshot};
use super::sense::{Fit, SensorKind, Signature, LAND};
use super::tests::{test_sensor, test_vehicle};
use super::*;
use crate::math::DEG;

/// A blue ground radar (side 0) on flat open ground and a red column of `n` tanks 10 km north of
/// it, 40 m apart, standing still.
fn column_world(n: u32) -> Engine {
    struct Flat;
    impl crate::ground::Land for Flat {
        fn elevation(&self, _lat: f64, _lon: f64) -> f64 { 0.0 }
        fn cover(&self, _lat: f64, _lon: f64) -> crate::ground::Cover { crate::ground::Cover::Bare }
    }
    let mut e = Engine::new(24);
    e.set_land(std::sync::Arc::new(Flat));
    let tank = e.add_ground_model(crate::ground::test_tank());
    let radar = e.add_sensor_model(test_sensor(SensorKind::Radar, LAND, 30_000.0, 1.0));
    let k = |id: u32, side: u8, lat: f64| UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: 20.0 * DEG, alt: 0.0, hdg: 0.0,
        max_speed: 15.0, motion: Motion::Ground(tank), spd: 0.0, fuel: 1000.0, home: None };
    e.spawn(k(1, 0, 55.0)).unwrap();
    e.fit_sensors(UnitId(1), vec![Fit { model: radar, on: true }]).unwrap();
    let sig = e.add_signature(Signature { rcs: [20.0; 4], rcs_low: [20.0; 4], ..Default::default() });
    e.set_signature(UnitId(1), sig).unwrap();
    for i in 0..n {
        let id = 10 + i;
        e.spawn(k(id, 1, 55.0 + (10_000.0 + 40.0 * f64::from(i)) / 111_200.0)).unwrap();
        e.set_signature(UnitId(id), sig).unwrap();
        e.set_vehicle(UnitId(id), test_vehicle(0)).unwrap();
    }
    e
}

fn kill(e: &mut Engine, id: UnitId) {
    let ent = e.index[&id];
    e.world.get_mut::<Unit>(ent).unwrap().alive = false;
}

#[test]
fn a_radar_contact_over_a_column_stays_on_the_column() {
    let mut e = column_world(5);
    e.run_until(Tick(100 * 60));
    let p = e.picture(0);
    let c: Vec<_> = p.confirmed().collect();
    assert_eq!(c.len(), 1, "{p:?}");
    assert!(c[0].covered.len() >= 2, "{:?}", c[0]);
    let (contact, dead) = (c[0].contact, c[0].src);
    kill(&mut e, dead);
    e.run_until(Tick(100 * 62));
    let p = e.picture(0);
    let tr = p.tracks.get(&contact).unwrap_or_else(|| panic!("contact {contact} dropped: {p:?}"));
    assert!(tr.src != dead && (10..15).contains(&tr.src.0) && !tr.covered.contains(&dead), "{tr:?}");
    e.run_until(Tick(100 * 120));
    let p = e.picture(0);
    assert!(p.tracks.get(&contact).is_some_and(|t| t.last.0 + 300 > e.tick().0), "{p:?}");
    assert_eq!(p.confirmed().count(), 1);
}

#[test]
fn a_lone_vehicle_destroyed_ends_its_contact() {
    let mut e = column_world(1);
    e.run_until(Tick(100 * 60));
    let contact = e.picture(0).track_of(UnitId(10)).expect("seen").contact;
    assert_eq!(e.picture(0).tracks[&contact].covered, [UnitId(10)].into());
    kill(&mut e, UnitId(10));
    e.run_until(Tick(100 * 62));
    assert!(!e.picture(0).tracks.contains_key(&contact));
}

#[test]
fn the_covered_objects_survive_save_and_resume() {
    let mut e = column_world(5);
    e.run_until(Tick(100 * 60));
    let s = e.snapshot();
    assert!(!s.track_cover.0.is_empty());
    let bytes = s.to_bytes();
    assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), super::save::SAVE_FORMAT);
    let back = Snapshot::from_bytes(&bytes).unwrap();
    assert_eq!(back, s);
    let mut r = Engine::from_snapshot(&back).unwrap();
    r.set_land(e.world.resource::<LandData>().0.clone());
    assert_eq!(r.picture(0), e.picture(0));
    // The followed vehicle destroyed in both: the same future.
    let dead = e.picture(0).confirmed().next().unwrap().src;
    kill(&mut e, dead);
    kill(&mut r, dead);
    e.run_until(Tick(100 * 180));
    r.run_until(Tick(100 * 180));
    assert_eq!(r.fingerprint(), e.fingerprint());
    assert_eq!(r.picture(0), e.picture(0));
}

/// Format 54 is format 55 without the trailing acoustic generations and covered objects: read with empty sets.
#[test]
fn a_format_54_save_is_read_without_covered_objects() {
    let mut e = column_world(5);
    e.run_until(Tick(100 * 60));
    let s = e.snapshot();
    let mut raw = bincode::serialize(&s).unwrap();
    // Format 54 as released: without the acoustic generations nor the covered objects.
    raw.truncate(raw.len() - tail_len(&s, "sub_noise"));
    let mut bytes = b"STORMSAV".to_vec();
    bytes.extend_from_slice(&54u32.to_le_bytes());
    bytes.extend_from_slice(&0u64.to_le_bytes());
    bytes.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    let back = Snapshot::from_bytes(&bytes).unwrap();
    assert!(back.track_cover.0.is_empty());
    assert_eq!(back.units, s.units);
    assert!(back.pictures.0[&0].tracks.values().all(|t| t.covered.is_empty()));
    assert_eq!(back.pictures.0[&0].tracks.len(), s.pictures.0[&0].tracks.len());
    let mut r = Engine::from_snapshot(&back).unwrap();
    r.run_until(Tick(100 * 70));
    // The association fills the sets again.
    assert!(r.picture(0).confirmed().all(|t| !t.covered.is_empty()));
}

/// Registry 26.51: the fuel of the logistics journal is saved (format 56); a format 55 save keeps
/// the old sum in `rounds` and reads with no fuel.
#[test]
fn the_fuel_of_the_shipments_is_saved_and_a_format_55_save_is_read_without_it() {
    use super::logistics::{Logistics, Shipment, ShipmentKind};
    let mut e = column_world(1);
    e.world.resource_mut::<Logistics>().journal.push(Shipment { tick: Tick(5), unit: UnitId(1), base: "A".into(), rounds: 30, fuel_kg: 5000, what: ShipmentKind::Loaded });
    e.world.resource_mut::<Logistics>().journal.push(Shipment { tick: Tick(9), unit: UnitId(1), base: "B".into(), rounds: 7, fuel_kg: 0, what: ShipmentKind::Delivered });
    let s = e.snapshot();
    assert_eq!(super::save::SAVE_FORMAT, 56);
    let back = Snapshot::from_bytes(&s.to_bytes()).unwrap();
    assert_eq!(back.logistics.journal, e.world.resource::<Logistics>().journal);
    assert_eq!(back.logistics.journal[0].fuel_kg, 5000);
    // Format 55: no trailing fuel column; the journal line keeps `rounds` and gets no fuel.
    let mut raw = bincode::serialize(&s).unwrap();
    raw.truncate(raw.len() - tail_len(&s, "shipment_fuel"));
    let mut bytes = b"STORMSAV".to_vec();
    bytes.extend_from_slice(&55u32.to_le_bytes());
    bytes.extend_from_slice(&0u64.to_le_bytes());
    bytes.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    let old = Snapshot::from_bytes(&bytes).unwrap();
    assert_eq!(old.logistics.journal.len(), 2);
    assert_eq!((old.logistics.journal[0].rounds, old.logistics.journal[0].fuel_kg), (30, 0));
    assert!(Engine::from_snapshot(&old).is_ok());
}
