//! Requirement F-30 (lot V0d): mine laying, mine clearance and convoy missions.

use super::missions::{MissionEventKind, MissionKind, MissionState, Zone};
use super::save::Snapshot;
use super::sense::{Fit, SensorKind};
use super::weapons::{Arsenal, WeaponKind, WeaponModel};
use super::*;
use crate::math::DEG;

struct ShallowSea;
impl crate::acoustic::OceanEnv for ShallowSea {
    fn profile(&self, _lat: f64, _lon: f64, _month: u32) -> Vec<(f64, f64)> { vec![(0.0, 1450.0), (30.0, 1450.0)] }
    fn identity(&self) -> u64 { 30 }
}

fn missile() -> WeaponModel {
    let none = crate::missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 };
    WeaponModel { name: "SSM".into(), kind: WeaponKind::Missile, range_min: [0.0; 4], range_max: [0.0, 20_000.0, 0.0, 9_000.0], speed: 300.0, explosive: 20.0,
        pok: [0.9; 4], needs_channel: false, kin: None, profile: none, stage: None, seeker: None, lethal_radius: 10.0, decoy: None, cep: [4.0, 0.0], rounds: 1,
        torpedo: None, wire: false, damage: 10.0, rcs: 0.1 }
}

struct World { e: Engine, fr: u32, mine: u32, gun: u32 }

fn world(seed: u64) -> World {
    let mut e = Engine::new(seed);
    e.set_ocean(std::sync::Arc::new(ShallowSea));
    let fr = e.add_sea_model(super::tests::test_frigate());
    let mine = e.add_weapon_model(super::tests::test_mine());
    let gun = e.add_weapon_model(missile());
    World { e, fr, mine, gun }
}

impl World {
    fn ship(&mut self, id: u32, side: u8, lat: f64, lon: f64) { self.e.spawn(super::tests::ship(id, side, lat, lon, self.fr, 400_000.0)).unwrap(); }
    fn layer(&mut self, id: u32, lat: f64, lon: f64, mines: u32) {
        self.ship(id, 0, lat, lon);
        self.e.fit_weapons(UnitId(id), Arsenal { launchers: vec![super::tests::launcher(self.mine, mines, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    }
    fn armed(&mut self, id: u32, side: u8, lat: f64, lon: f64) {
        self.ship(id, side, lat, lon);
        self.e.fit_weapons(UnitId(id), Arsenal { launchers: vec![super::tests::launcher(self.gun, 8, 0, 1, 1)], stores: vec![], channels: 0 }).unwrap();
    }
    fn hunter(&mut self, id: u32, side: u8, lat: f64, lon: f64) {
        let s = self.e.add_sensor_model(super::tests::test_sensor(SensorKind::MineHunting, 0, super::navalops::HUNT_RANGE, 1.0));
        self.ship(id, side, lat, lon);
        self.e.fit_sensors(UnitId(id), vec![Fit { model: s, on: true }]).unwrap();
    }
    fn mission(&mut self, side: u8, kind: MissionKind, units: &[u32]) -> u32 {
        let id = self.e.next_mission_id(side);
        self.e.define_mission(id, side, kind.code(), kind).unwrap();
        for u in units { self.e.submit(Command::AssignMission { unit: UnitId(*u), mission: id }); }
        id
    }
    fn run_h(&mut self, h: f64) { let t = self.e.tick().0; self.e.run_until(Tick(t + (h * 360_000.0) as u64)); }
    fn state(&self, id: u32) -> MissionState { self.e.missions()[&id].state }
    fn event(&self, id: u32) -> Option<MissionEventKind> { self.e.mission_events().iter().rev().find(|v| v.mission == id).map(|v| v.kind) }
    fn kill(&mut self, id: u32) {
        let ent = self.e.index[&UnitId(id)];
        self.e.world.get_mut::<Unit>(ent).unwrap().alive = false;
    }
}

fn zone(lat: f64, lon: f64, r: f64) -> Zone { Zone { lat: lat * DEG, lon: lon * DEG, radius: r } }

#[test]
fn a_minelaying_mission_lays_its_field_at_its_spacing_then_stops() {
    let mut w = world(5);
    w.layer(1, 55.0, 18.0, 20);
    let m = w.mission(0, MissionKind::MineLay { zone: zone(55.05, 18.0, 1_000.0), count: 10, spacing: 250.0 }, &[1]);
    w.run_h(1.0);
    // Saved half way, the run goes on the same (format 54 carries the naval missions).
    let back = Engine::from_snapshot(&Snapshot::from_bytes(&w.e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.nav_missions(), w.e.nav_missions());
    assert_eq!(back.fingerprint(), w.e.fingerprint());
    w.run_h(3.0);
    assert_eq!(w.state(m), MissionState::Done, "{:?} {:?}", w.e.nav_missions(), w.e.naval_ops().lays);
    assert_eq!(w.e.naval_ops().mines.len(), 10);
    assert_eq!(w.event(m), Some(MissionEventKind::FieldLaid { mines: 10, count: 10 }));
    // Each mine at least the mission's spacing from the one laid before it, inside the zone.
    let mut mines: Vec<_> = w.e.naval_ops().mines.values().copied().collect();
    mines.sort_by_key(|x| x.id);
    for p in mines.windows(2) { assert!(motion::distance(p[0].lat, p[0].lon, p[1].lat, p[1].lon) >= 249.0); }
    for x in &mines { assert!(motion::distance(x.lat, x.lon, 55.05 * DEG, 18.0 * DEG) <= 1_000.0); }
    // The layer is released: no laying order left, no longer in the mission.
    assert!(w.e.naval_ops().lays.is_empty() && w.e.mission_of(UnitId(1)).is_none());
    assert!(w.e.nav_missions().layers.is_empty());
}

#[test]
fn a_minelaying_mission_short_of_mines_fails() {
    let mut w = world(5);
    w.layer(1, 55.0, 18.0, 4);
    let m = w.mission(0, MissionKind::MineLay { zone: zone(55.05, 18.0, 1_000.0), count: 10, spacing: 150.0 }, &[1]);
    w.run_h(4.0);
    assert_eq!(w.state(m), MissionState::Failed);
    assert_eq!(w.event(m), Some(MissionEventKind::FieldLaid { mines: 4, count: 10 }));
}

#[test]
fn a_mine_clearance_searches_its_zone_and_neutralises_the_mines_found() {
    let mut w = world(9);
    w.e.add_minefield(0, w.mine, 55.05 * DEG, 18.0 * DEG, 400.0, 5).unwrap();
    w.hunter(2, 1, 55.03, 18.0);
    let z = zone(55.05, 18.0, 1_200.0);
    let m = w.mission(1, MissionKind::MineClear { zone: z, sweep: false }, &[2]);
    let total = super::navmissions::lanes(&z, None, super::navmissions::HUNT_LANE).1.len() as u32;
    assert_eq!(total, 3);
    w.run_h(12.0);
    assert_eq!(w.state(m), MissionState::Done, "{:?} {:?}", w.e.nav_missions(), w.e.naval_ops().mines);
    assert!(matches!(w.event(m), Some(MissionEventKind::AreaSearched { lanes: 3, total: 3, known: 0 })), "{:?}", w.event(m));
    assert!(w.e.engagements().iter().any(|ev| matches!(ev, super::weapons::Event::MineCleared { unit, .. } if *unit == UnitId(2))));
    assert!(w.e.naval_ops().mines.len() < 5);
    assert!(w.e.unit(UnitId(2)).unwrap().alive && w.e.mission_of(UnitId(2)).is_none());
}

#[test]
fn a_mine_clearance_whose_vessels_are_lost_fails() {
    let mut w = world(9);
    w.e.add_minefield(0, w.mine, 55.05 * DEG, 18.0 * DEG, 400.0, 5).unwrap();
    w.hunter(2, 1, 55.03, 18.0);
    let m = w.mission(1, MissionKind::MineClear { zone: zone(55.05, 18.0, 1_200.0), sweep: true }, &[2]);
    w.run_h(0.2);
    assert_eq!(w.state(m), MissionState::Active);
    w.kill(2);
    w.run_h(0.1);
    assert_eq!(w.state(m), MissionState::Failed);
    assert!(matches!(w.event(m), Some(MissionEventKind::AreaSearched { .. })));
}

/// Two transports and an escort, from 55.0° N to 55.2° N.
fn convoy_world(loss_pct: u8) -> (World, u32) {
    let mut w = world(3);
    w.ship(1, 0, 55.0, 18.0);
    w.ship(2, 0, 55.0, 18.02);
    w.armed(3, 0, 54.98, 18.01);
    let kind = MissionKind::Convoy { from: (55.0 * DEG, 18.01 * DEG), to: (55.2 * DEG, 18.01 * DEG), speed: 5.0, loss_pct };
    let m = w.mission(0, kind, &[1, 2, 3]);
    (w, m)
}

#[test]
fn a_convoy_sails_together_with_its_escort_in_screen_and_arrives() {
    let (mut w, m) = convoy_world(50);
    let mut worst: f64 = 0.0;
    for _ in 0..30 {
        w.run_h(0.1);
        if w.state(m) != MissionState::Active { break; }
        let (a, b, e) = (w.e.unit(UnitId(1)).unwrap(), w.e.unit(UnitId(2)).unwrap(), w.e.unit(UnitId(3)).unwrap());
        // Together: the two transports within 3 km; the escort around them.
        assert!(motion::distance(a.lat, a.lon, b.lat, b.lon) < 3_000.0);
        let (cl, co) = (0.5 * (a.lat + b.lat), 0.5 * (a.lon + b.lon));
        if w.e.tick().0 > 100 * 1800 { worst = worst.max(motion::distance(e.lat, e.lon, cl, co)); }
    }
    assert_eq!(w.state(m), MissionState::Done);
    assert_eq!(w.event(m), Some(MissionEventKind::ConvoyEnded { arrived: 2, lost: 0, ships: 2 }));
    assert_eq!(w.e.nav_missions().ships[&m].len(), 2, "the armed ship is the escort");
    assert!(worst > 1_000.0 && worst < 9_000.0, "escort {worst} m from the convoy");
    let a = w.e.unit(UnitId(1)).unwrap();
    assert!(motion::distance(a.lat, a.lon, 55.2 * DEG, 18.01 * DEG) < 3_000.0);
}

#[test]
fn a_convoy_that_loses_more_than_its_threshold_fails() {
    let (mut w, m) = convoy_world(40);
    w.run_h(0.3);
    assert_eq!(w.state(m), MissionState::Active);
    w.kill(2);
    w.run_h(0.05);
    assert_eq!(w.state(m), MissionState::Failed);
    assert_eq!(w.event(m), Some(MissionEventKind::ConvoyEnded { arrived: 0, lost: 1, ships: 2 }));
    // At 50 %, the loss of one ship of two is not beyond the threshold.
    let (mut g, n) = convoy_world(50);
    g.run_h(0.3);
    g.kill(2);
    g.run_h(0.05);
    assert_eq!(g.state(n), MissionState::Active);
}

#[test]
fn a_format_53_save_is_read_without_naval_missions() {
    let mut w = world(5);
    w.layer(1, 55.0, 18.0, 20);
    w.run_h(0.01);
    let s = w.e.snapshot();
    let mut raw = bincode::serialize(&s).unwrap();
    raw.truncate(raw.len() - bincode::serialize(&s.roe_ext).unwrap().len() - bincode::serialize(&s.scenario_events).unwrap().len() - bincode::serialize(&s.nav_missions).unwrap().len() - bincode::serialize(&s.group_ops).unwrap().len() - bincode::serialize(&s.land_missions).unwrap().len() - bincode::serialize(&s.uuv_ops).unwrap().len() - bincode::serialize(&s.damage_control).unwrap().len());
    let mut bytes = b"STORMSAV".to_vec();
    bytes.extend_from_slice(&53u32.to_le_bytes());
    bytes.extend_from_slice(&0u64.to_le_bytes());
    bytes.extend_from_slice(&lz4_flex::compress_prepend_size(&raw));
    let back = Snapshot::from_bytes(&bytes).unwrap();
    assert_eq!(back, s);
}
