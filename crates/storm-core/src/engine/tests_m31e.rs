//! Registry 26.18 (rest): munitions at sea, channels declared by the player; point 24.38: moored
//! mines seen by a side-scan sonar.

use super::tests::{launcher, ship, test_frigate};
use super::weapons::{Arsenal, Event};
use super::*;
#[allow(unused_imports)]
use crate::math::DEG;

#[test]
fn a_frigate_rearms_its_empty_launcher_from_a_supply_ship_alongside() {
    let mut e = Engine::new(7);
    let fr = e.add_sea_model(test_frigate());
    let w = e.add_weapon_model(super::tests::test_mine());
    let other = e.add_weapon_model(super::tests::test_mine());
    // Supply ship (no fuel cargo), receiver with an empty launcher of `w` and one of another weapon.
    e.spawn(ship(1, 0, 55.0, 18.0, fr, 400_000.0)).unwrap();
    e.spawn(ship(2, 0, 54.99, 18.0, fr, 500_000.0)).unwrap();
    let mut l = launcher(w, 8, 0, 1, 1);
    l.ready = 0;
    let mut l2 = launcher(other, 4, 0, 1, 1);
    l2.ready = 0;
    e.fit_weapons(UnitId(2), Arsenal { launchers: vec![l, l2], stores: vec![], channels: 0 }).unwrap();
    e.set_supply(UnitId(1), [(w, 20)].into()).unwrap();
    // No replenishment from a ship carrying nothing.
    e.submit(Command::Replenish { unit: UnitId(1), tanker: UnitId(2) });
    e.submit(Command::Replenish { unit: UnitId(2), tanker: UnitId(1) });
    e.run_until(Tick(100 * 3600));
    let got: Vec<(UnitId, u32, u32)> = e.engagements().iter().filter_map(|ev| if let Event::Rearmed { unit, weapon, rounds, .. } = ev { Some((*unit, *weapon, *rounds)) } else { None }).collect();
    assert_eq!(got, vec![(UnitId(2), w, 8)], "{:?}", e.naval_ops().ras);
    let a = &e.world.resource::<weapons::Arsenals>().0[&UnitId(2)];
    assert_eq!((a.launchers[0].ready, a.launchers[1].ready), (8, 0), "the other weapon is not carried");
    assert_eq!(e.logistics().freight[&UnitId(1)][&w], 12);
    assert!(e.naval_ops().ras.is_empty());
}

#[test]
fn a_load_crosses_at_the_stores_rate() {
    // 8 rounds of 100 kg at 8 kg/s: 100 s.
    assert_eq!(navalops::ras_load_s(100.0, 8), 100);
    assert_eq!(navalops::ras_load_s(0.0, 0), 1);
}

#[test]
fn the_player_declares_a_channel_through_its_minefield() {
    let mut e = Engine::new(8);
    e.submit(Command::DeclareChannel { side: 0, a: (55.0 * DEG, 18.0 * DEG), b: (55.1 * DEG, 18.0 * DEG), width: 500.0 });
    // Refused: too narrow.
    e.submit(Command::DeclareChannel { side: 0, a: (55.0 * DEG, 18.0 * DEG), b: (55.1 * DEG, 18.0 * DEG), width: 10.0 });
    e.run_until(Tick(10));
    let ch = &e.mine_channels().0;
    assert_eq!(ch.len(), 1);
    assert_eq!(ch[0].known, 1);
    assert!(e.mine_channels().safe(0, 0, 55.05 * DEG, 18.0 * DEG) && !e.mine_channels().safe(0, 1, 55.05 * DEG, 18.0 * DEG));
}

#[test]
fn a_ground_mission_changes_role_in_place() {
    use super::missions::{MissionKind, Zone};
    let mut e = Engine::new(9);
    let z = Zone { lat: 50.0 * DEG, lon: 10.0 * DEG, radius: 2000.0 };
    e.define_mission(1 << 24 | 5, 1, "ATK-5", MissionKind::GroundAttack { zone: z }).unwrap();
    let z2 = Zone { lat: 50.1 * DEG, ..z };
    e.submit(Command::RetaskMission { id: 1 << 24 | 5, kind: MissionKind::GroundDefend { zone: z2 } });
    // Not to an air kind.
    e.submit(Command::RetaskMission { id: 1 << 24 | 5, kind: MissionKind::Recon { zone: z } });
    e.run_until(Tick(10));
    let m = &e.missions()[&(1 << 24 | 5)];
    assert_eq!(m.kind, MissionKind::GroundDefend { zone: z2 });
    assert_eq!(m.name, "DEF-5");
}
