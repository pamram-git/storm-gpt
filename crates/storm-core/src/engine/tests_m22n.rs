//! Lot M22, naval part: channels through minefields (point 25.3).

use super::navalops::Channel;
use super::weapons::{Arsenal, Event, Launcher, WeaponKind, WeaponModel};
use super::*;
use crate::math::DEG;

struct ShallowSea;
impl crate::acoustic::OceanEnv for ShallowSea {
    fn profile(&self, _lat: f64, _lon: f64, _month: u32) -> Vec<(f64, f64)> { vec![(0.0, 1450.0), (30.0, 1450.0)] }
    fn identity(&self) -> u64 { 30 }
}

fn frigate() -> crate::naval::SeaModel {
    use crate::naval::{Plant, PlantBand, SeaModel, Store};
    const KT: f64 = 1852.0 / 3600.0;
    SeaModel { submarine: false, length: 130.0, fuel_max: 500_000.0, battery_max: 0.0, aip_max: 0.0, max_depth: 0.0, snorkel: 0.0, lithium: false,
        plants: vec![Plant { store: Store::Fuel, bands: vec![PlantBand { lo: 0.0, hi: 0.0,
            rows: vec![(5.0 * KT, 1.0 / 60.0), (18.0 * KT, 2.0 / 60.0), (28.0 * KT, 4.0 / 60.0)] }] }] }
}

fn mine() -> WeaponModel {
    WeaponModel { name: "MDM-1".into(), kind: WeaponKind::Mine, range_min: [12.0, 120.0, 0.0, 0.0], range_max: [0.0; 4], speed: 7.72, explosive: 1120.0,
        pok: [0.0; 4], needs_channel: false, kin: None, profile: crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 },
        stage: None, seeker: None, lethal_radius: 10.0, decoy: None, cep: [4.12, 0.0], rounds: 1, torpedo: None, wire: false, damage: 1120.0, rcs: 0.0 }
}

fn ship(id: u32, side: u8, lat: f64, lon: f64, model: u32) -> UnitSpec {
    UnitSpec { id: UnitId(id), side, platform: 0, lat: lat * DEG, lon: lon * DEG, alt: 0.0, hdg: 0.0, max_speed: 14.0, motion: Motion::Sea(model), spd: 0.0, fuel: 400_000.0, home: None }
}

/// The polyline of a channel along the meridian 18° E, from 54.9° to 55.2° N.
fn meridian() -> Vec<(f64, f64)> { vec![(54.9 * DEG, 18.0 * DEG), (55.2 * DEG, 18.0 * DEG)] }

#[test]
fn a_channel_holds_the_points_within_half_its_width_of_a_leg() {
    let c = Channel { side: 0, points: vec![(55.0 * DEG, 18.0 * DEG), (55.1 * DEG, 18.0 * DEG), (55.1 * DEG, 18.2 * DEG)], width: 400.0, known: 1 };
    let east = |m: f64| 18.0 * DEG + m / (6_371_000.0 * crate::math::cos(55.05 * DEG));
    assert!(c.contains(55.05 * DEG, east(150.0)), "150 m off the first leg");
    assert!(!c.contains(55.05 * DEG, east(250.0)), "250 m off");
    assert!(c.contains(55.1 * DEG + 100.0 / 6_371_000.0, 18.1 * DEG), "100 m off the second leg");
    assert!(!c.contains(54.98 * DEG, 18.0 * DEG), "2 km before its start");
    let mut e = Engine::new(1);
    assert!(e.add_mine_channel(0, vec![(55.0 * DEG, 18.0 * DEG)], 400.0, 0).is_err(), "one point");
    assert!(e.add_mine_channel(0, meridian(), 10.0, 0).is_err(), "too narrow");
    e.add_mine_channel(1, meridian(), 400.0, 0).unwrap();
    assert_eq!(e.mine_channels().0[0].known, 0b10, "the laying side knows its channel");
}

/// A field of 60 mines of side 0, radius 600 m, around (55.05° N, 18° E), with `own_risk`;
/// optionally a channel of side 0 along the meridian, declared before the field is laid.
fn field(channel_first: bool) -> (Engine, u32) {
    let mut e = Engine::new(9);
    e.set_ocean(std::sync::Arc::new(ShallowSea));
    let fr = e.add_sea_model(frigate());
    let w = e.add_weapon_model(mine());
    e.add_minefield(0, w, 55.05 * DEG, 18.0 * DEG, 600.0, 60).unwrap();
    e.set_minefield_own_risk(true);
    if channel_first { e.add_mine_channel(0, meridian(), 300.0, 0).unwrap(); }
    e.run_until(Tick(200));
    (e, fr)
}

#[test]
fn no_mine_of_a_side_is_laid_inside_its_channel() {
    let (e, _) = field(true);
    let ch = e.mine_channels().clone();
    assert_eq!(e.naval_ops().mines.len(), 60);
    assert!(e.naval_ops().mines.values().all(|m| !ch.in_lane(0, m.lat, m.lon)), "the channel stays clear");
    // Without the channel, the same field puts mines on the meridian.
    let (f, _) = field(false);
    assert!(f.naval_ops().mines.values().any(|m| ch.in_lane(0, m.lat, m.lon)));
}

/// Mines lying inside a channel declared after the field: they spare the units of the laying
/// side, and those of the other side that know the channel, not the others.
#[test]
fn a_channel_spares_its_own_side_and_those_who_know_it() {
    let crossing = |side: u8, channel: Option<u32>| {
        let (mut e, fr) = field(false);
        if let Some(known) = channel { e.add_mine_channel(0, meridian(), 300.0, known).unwrap(); }
        e.spawn(ship(2, side, 55.0, 18.0, fr)).unwrap();
        e.submit(Command::Goto { unit: UnitId(2), lat: 55.1 * DEG, lon: 18.0 * DEG, speed: 6.0 });
        e.run_until(Tick(200 + 100 * 1500));
        e.engagements().iter().any(|ev| matches!(ev, Event::MineFired { target, .. } if *target == UnitId(2)))
    };
    assert!(crossing(0, None), "own_risk, no channel: its own ship fires a mine");
    assert!(!crossing(0, Some(0)), "inside its side's channel: spared");
    assert!(crossing(1, Some(0)), "the other side, not knowing the channel: fires");
    assert!(!crossing(1, Some(0b10)), "the other side knowing the channel: spared");
}

/// A laying order leaves the channels of the layer's side clear; the channel changes the state
/// fingerprint, its absence leaves it as before.
#[test]
fn a_layer_drops_nothing_in_its_channel() {
    let lay = |channel: bool| {
        let mut e = Engine::new(5);
        e.set_ocean(std::sync::Arc::new(ShallowSea));
        let fr = e.add_sea_model(frigate());
        let w = e.add_weapon_model(mine());
        e.spawn(ship(1, 0, 55.0, 18.0, fr)).unwrap();
        e.fit_weapons(UnitId(1), Arsenal { launchers: vec![Launcher { weapon: w, ready: 40, capacity: 40, reserve: 0, cycle: 100, reload: 100, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None }], stores: vec![], channels: 0 }).unwrap();
        if channel { e.add_mine_channel(0, meridian(), 400.0, 0).unwrap(); }
        e.submit(Command::LayMines { unit: UnitId(1), launcher: 0, lat: 55.05 * DEG, lon: 18.0 * DEG, radius: 800.0, count: 16 });
        e.run_until(Tick(100 * 4 * 3600));
        e
    };
    let with = lay(true);
    let ch = with.mine_channels().clone();
    assert!(!with.naval_ops().mines.is_empty());
    assert!(with.naval_ops().mines.values().all(|m| !ch.in_lane(0, m.lat, m.lon)), "{:?}", with.naval_ops().mines.len());
    let without = lay(false);
    assert!(without.mine_channels().0.is_empty());
    assert_ne!(with.fingerprint(), without.fingerprint());
}

#[test]
fn channels_survive_a_save() {
    let (e, _) = field(true);
    let snap = e.snapshot();
    assert!(!snap.mine_channels.0.is_empty());
    let back = super::save::Snapshot::from_bytes(&snap.to_bytes()).unwrap();
    assert_eq!(back.mine_channels, snap.mine_channels);
    let r = Engine::from_snapshot(&back).unwrap();
    assert_eq!(r.snapshot().mine_channels, snap.mine_channels);
    assert_eq!(r.fingerprint(), e.fingerprint());
}
