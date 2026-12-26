//! Lot V0d: missions attached to objectives (F-41), groups formed, changed and dissolved during
//! the simulation (F-24).

use super::groups::{group_name_bytes, STYLE_COLUMN, STYLE_WEDGE};
use super::missions::*;
use super::save::Snapshot;
use super::tests::{mover, test_frigate};
use super::*;
use crate::math::DEG;

fn zone(lat: f64, lon: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: lon * DEG, radius: km * 1000.0 } }

/// Frigates 1 to 3 of side 0, frigate 4 of side 1, fighter 5 of side 0 (in flight).
fn fleet() -> Engine {
    let mut e = Engine::new(54);
    let f = e.add_sea_model(test_frigate());
    let a = e.add_air_model(crate::flight::test_fighter());
    for (id, side, lon) in [(1, 0, 18.0), (2, 0, 18.05), (3, 0, 18.1), (4, 1, 19.0)] {
        e.spawn(UnitSpec { motion: Motion::Sea(f), fuel: 500_000.0, max_speed: 14.0, ..mover(id, side, 55.0, lon, 0.0, 0.0, 0.0) }).unwrap();
    }
    e.spawn(UnitSpec { motion: Motion::Air(a), fuel: 3000.0, max_speed: 600.0, ..mover(5, 0, 55.2, 18.0, 6000.0, 0.0, 200.0) }).unwrap();
    e
}

fn kill(e: &mut Engine, id: u32) {
    let ent = e.index[&UnitId(id)];
    e.world.get_mut::<Unit>(ent).unwrap().alive = false;
}

#[test]
fn a_mission_attached_to_an_objective_ends_when_it_is_decided_if_told_so() {
    let mut e = fleet();
    e.add_objective(Objective { id: 1, side: 0, name: "durer".into(), kind: ObjectiveKind::Endure { until: Tick(100 * 600) }, value: 10.0, phase: 1 }).unwrap();
    e.add_objective(Objective { id: 2, side: 0, name: "proteger".into(), kind: ObjectiveKind::Protect { units: vec![UnitId(3)] }, value: 10.0, phase: 1 }).unwrap();
    e.add_objective(Objective { id: 3, side: 1, name: "rouge".into(), kind: ObjectiveKind::Endure { until: Tick(1) }, value: 1.0, phase: 1 }).unwrap();
    for (id, lon) in [(10, 18.0), (11, 18.05), (12, 18.1)] {
        e.define_mission(id, 0, &format!("SUW-{id}"), MissionKind::SeaPatrol { zone: zone(55.1, lon, 5.0), asw: false }).unwrap();
    }
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 10 });
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 11 });
    e.submit(Command::AssignMission { unit: UnitId(3), mission: 12 });
    // 10 stops on « durer », 11 goes on after it; 12 stops on « proteger ».
    e.submit(Command::SetMissionObjective { id: 10, objective: Some(1), stop: true });
    e.submit(Command::SetMissionObjective { id: 11, objective: Some(1), stop: false });
    e.submit(Command::SetMissionObjective { id: 12, objective: Some(2), stop: true });
    // Refused: an objective of the other side, an unknown one, an unknown mission.
    e.submit(Command::SetMissionObjective { id: 10, objective: Some(3), stop: true });
    e.submit(Command::SetMissionObjective { id: 10, objective: Some(99), stop: true });
    e.submit(Command::SetMissionObjective { id: 77, objective: Some(1), stop: true });
    e.run_until(Tick(100 * 60));
    assert_eq!(e.stats().orders_rejected, 3);
    assert_eq!(e.objective_missions(1), vec![10, 11]);
    assert_eq!(e.mission_objective(12), Some(super::groups::ObjectiveLink { objective: 2, stop: true }));
    assert!(e.missions().values().all(|m| m.state == MissionState::Active));
    // « durer » reached at 10 min: 10 done (its frigate stops), 11 still under way.
    e.run_until(Tick(100 * 660));
    assert_eq!(e.missions()[&10].state, MissionState::Done);
    assert_eq!(e.missions()[&11].state, MissionState::Active);
    assert_eq!(e.mission_of(UnitId(1)), None);
    assert_eq!(e.mission_of(UnitId(2)), Some(11));
    assert!(e.mission_events().iter().any(|v| v.mission == 10 && v.kind == MissionEventKind::ObjectiveEnded { objective: 1, achieved: true }));
    // The frigate to protect is lost: « proteger » failed, mission 12 cancelled.
    assert_eq!(e.missions()[&12].state, MissionState::Active);
    kill(&mut e, 3);
    e.run_until(Tick(100 * 720));
    assert_eq!(e.missions()[&12].state, MissionState::Cancelled);
    assert!(e.mission_events().iter().any(|v| v.mission == 12 && v.kind == MissionEventKind::ObjectiveEnded { objective: 2, achieved: false }));
    // Taking an attachment off (the ended mission stays listed with its objective).
    e.submit(Command::SetMissionObjective { id: 11, objective: None, stop: false });
    e.step(); e.step();
    assert_eq!(e.objective_missions(1), vec![10]);
    // Saved and resumed alike.
    let r = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(r.group_ops(), e.group_ops());
    assert_eq!(r.fingerprint(), e.fingerprint());
}

/// Registry 48.22: a « protéger » objective is served by an attached open mission, or when each
/// of its units still alive is assigned to an open mission of its side.
#[test]
fn a_protect_objective_is_served_when_its_units_are_on_open_missions() {
    let mut e = fleet();
    e.add_objective(Objective { id: 1, side: 0, name: "proteger".into(), kind: ObjectiveKind::Protect { units: vec![UnitId(1), UnitId(2)] }, value: 10.0, phase: 1 }).unwrap();
    e.add_objective(Objective { id: 2, side: 0, name: "durer".into(), kind: ObjectiveKind::Endure { until: Tick(100 * 6000) }, value: 10.0, phase: 1 }).unwrap();
    e.define_mission(10, 0, "SUW-10", MissionKind::SeaPatrol { zone: zone(55.1, 18.0, 5.0), asw: false }).unwrap();
    e.define_mission(11, 0, "SUW-11", MissionKind::SeaPatrol { zone: zone(55.1, 18.1, 5.0), asw: false }).unwrap();
    e.step();
    assert!(!e.objective_served(1) && !e.objective_served(2));
    // One of the two units on a mission: not yet.
    e.submit(Command::AssignMission { unit: UnitId(1), mission: 10 });
    e.step(); e.step();
    assert!(!e.objective_served(1));
    // Both: served. « durer » is not served by its units' missions.
    e.submit(Command::AssignMission { unit: UnitId(2), mission: 11 });
    e.step(); e.step();
    assert!(e.objective_served(1));
    assert!(!e.objective_served(2));
    // A protected unit lost counts no more; its mission ended, the other still covers.
    kill(&mut e, 2);
    e.run_until(Tick(e.tick().0 + 200));
    assert!(e.objective_served(1));
    // Taken off its mission: no longer served; an attached open mission serves any objective.
    e.submit(Command::LeaveMission { unit: UnitId(1) });
    e.step(); e.step();
    assert!(!e.objective_served(1));
    e.define_mission(12, 0, "SUW-12", MissionKind::SeaPatrol { zone: zone(55.1, 18.2, 5.0), asw: false }).unwrap();
    e.define_mission(13, 0, "SUW-13", MissionKind::SeaPatrol { zone: zone(55.1, 18.3, 5.0), asw: false }).unwrap();
    e.submit(Command::SetMissionObjective { id: 12, objective: Some(2), stop: false });
    e.step(); e.step();
    assert!(e.objective_served(2));
    assert!(!e.objective_served(1));
    e.submit(Command::SetMissionObjective { id: 13, objective: Some(1), stop: false });
    e.step(); e.step();
    assert!(e.objective_served(1));
}

#[test]
fn removing_an_objective_drops_the_attachments() {
    let mut e = fleet();
    let id = 0x0080_0001;
    e.submit(Command::DefineObjective { id, side: 0, kind: PlayerObjective::Hold { zone: zone(55.1, 18.0, 5.0) }, value: 10.0, phase: 1 });
    e.define_mission(10, 0, "SUW-10", MissionKind::SeaPatrol { zone: zone(55.1, 18.0, 5.0), asw: false }).unwrap();
    e.step();
    e.submit(Command::SetMissionObjective { id: 10, objective: Some(id), stop: false });
    e.step(); e.step();
    assert_eq!(e.objective_missions(id), vec![10]);
    e.submit(Command::RemoveObjective { id });
    e.step(); e.step();
    assert!(e.group_ops().links.is_empty());
}

#[test]
fn groups_are_formed_changed_and_dissolved() {
    let mut e = fleet();
    let g = e.formations().len() as u32;
    e.submit(Command::FormGroup { id: g, side: 0, leader: UnitId(1), name: group_name_bytes("Groupe nord"), style: STYLE_COLUMN });
    e.submit(Command::GroupAdd { group: g, unit: UnitId(2) });
    e.submit(Command::GroupAdd { group: g, unit: UnitId(3) });
    // Refused: the other side, another medium, a second time, a group number taken.
    e.submit(Command::GroupAdd { group: g, unit: UnitId(4) });
    e.submit(Command::GroupAdd { group: g, unit: UnitId(5) });
    e.submit(Command::GroupAdd { group: g, unit: UnitId(2) });
    e.submit(Command::FormGroup { id: g, side: 0, leader: UnitId(5), name: group_name_bytes("Patrouille"), style: 0 });
    e.run_until(Tick(10));
    assert_eq!(e.stats().orders_rejected, 4);
    assert_eq!(e.formations()[g as usize].name, "Groupe nord");
    assert_eq!(e.formations()[g as usize].units, vec![UnitId(1), UnitId(2), UnitId(3)]);
    assert_eq!(e.group_style(g), STYLE_COLUMN);
    // Commanded as one: a column towards the north, the leader ahead, 1 km between ships.
    e.submit(Command::FormationGoto { formation: g, lat: 55.5 * DEG, lon: 18.05 * DEG, speed: 10.0 });
    e.step(); e.step();
    let goal = |id: u32| match e.unit(UnitId(id)).unwrap().task { Task::Goto { lat, lon, .. } => (lat, lon), t => panic!("{t:?}") };
    let (l1, l2, l3) = (goal(1), goal(2), goal(3));
    assert!((l1.0 - 55.5 * DEG).abs() < 1e-9);
    assert!((motion::distance(l1.0, l1.1, l2.0, l2.1) - SEA_GAP).abs() < 5.0 && l2.0 < l1.0);
    assert!((motion::distance(l1.0, l1.1, l3.0, l3.1) - 2.0 * SEA_GAP).abs() < 5.0 && l3.0 < l2.0);
    // Changed: leader, shape, a unit out; a second group takes a member of the first.
    e.submit(Command::SetGroupLeader { group: g, unit: UnitId(3) });
    e.submit(Command::SetGroupStyle { group: g, style: STYLE_WEDGE });
    e.submit(Command::GroupRemove { group: g, unit: UnitId(2) });
    e.submit(Command::FormGroup { id: g + 1, side: 0, leader: UnitId(1), name: group_name_bytes("Escorte"), style: 0 });
    e.run_until(Tick(30));
    assert_eq!(e.formations()[g as usize].units, vec![UnitId(3)]);
    assert_eq!(e.formations()[g as usize + 1].units, vec![UnitId(1)]);
    assert_eq!(e.group_style(g), STYLE_WEDGE);
    // An aircraft group cannot take a ship; a ground shape is refused for... nothing but ships and aircraft.
    e.submit(Command::FormGroup { id: g + 2, side: 0, leader: UnitId(5), name: group_name_bytes("Patrouille"), style: STYLE_WEDGE });
    e.submit(Command::GroupAdd { group: g + 2, unit: UnitId(2) });
    e.run_until(Tick(40));
    assert_eq!(e.formations()[g as usize + 2].units, vec![UnitId(5)]);
    // Dissolved: the list is emptied, the number stays; the last one leaving dissolves too.
    e.submit(Command::DissolveGroup { group: g });
    e.submit(Command::GroupRemove { group: g + 1, unit: UnitId(1) });
    e.run_until(Tick(50));
    assert!(e.formations()[g as usize].units.is_empty() && e.formations()[g as usize + 1].units.is_empty());
    assert_eq!(e.group_style(g), 0);
    assert!(!e.exec(Tick(50), Command::FormationGoto { formation: g, lat: 55.5 * DEG, lon: 18.0 * DEG, speed: 10.0 }));
    assert_eq!(e.group_ops().formed.len(), 3);
}

#[test]
fn a_save_with_a_group_formed_resumes_bit_for_bit() {
    let start = || {
        let mut e = fleet();
        let g = e.formations().len() as u32;
        e.submit(Command::FormGroup { id: g, side: 0, leader: UnitId(2), name: group_name_bytes("Groupe sud"), style: STYLE_WEDGE });
        e.submit(Command::GroupAdd { group: g, unit: UnitId(1) });
        e.submit(Command::GroupAdd { group: g, unit: UnitId(3) });
        e.schedule(Tick(500), Command::FormationGoto { formation: g, lat: 55.3 * DEG, lon: 18.2 * DEG, speed: 12.0 });
        e
    };
    let mut a = start();
    a.run_until(Tick(100 * 120 + 37));
    let r0 = Snapshot::from_bytes(&a.snapshot().to_bytes()).unwrap();
    let mut r = Engine::from_snapshot(&r0).unwrap();
    assert_eq!(r.formations(), a.formations());
    assert_eq!(r.group_ops(), a.group_ops());
    assert_eq!(r.fingerprint(), a.fingerprint());
    // The group is still commanded after the load.
    let g = r.formations().len() as u32 - 1;
    for e in [&mut a, &mut r] { e.submit(Command::GroupRemove { group: g, unit: UnitId(3) }); e.run_until(Tick(100 * 900)); }
    assert_eq!(r.formations()[g as usize].units, vec![UnitId(2), UnitId(1)]);
    assert_eq!(a.fingerprint(), r.fingerprint());
    // A world without groups keeps the fingerprint of before (no state of lot V0d).
    let plain = fleet();
    assert!(plain.group_ops().is_empty());
}
