//! Registry 48.2, 48.3, 48.13 and 50.1: editing an objective, its progress in figures, and the
//! "neutraliser" and tolerant "interdire" objectives defined by the player.

use super::missions::*;
use super::save::Snapshot;
use super::sense::{AIR, SURFACE};
use super::tests::mover;
use super::*;
use crate::math::DEG;

fn zone(lat: f64, lon: f64, km: f64) -> Zone { Zone { lat: lat * DEG, lon: lon * DEG, radius: km * 1000.0 } }

fn edit(value: f64, phase: u32) -> ObjectiveEdit { ObjectiveEdit { value, phase, zone: None, allowed: None, unit: None, until: None } }

/// Unit 1 of side 0 at 55.0 N 18.0 E; units 4 and 5 of side 1 at 55.0 N 19.0 E; a scenario
/// "interdire" objective 7 of side 0 and one 8 of side 1 on the second point.
fn world() -> Engine {
    let mut e = Engine::new(36);
    e.spawn(mover(1, 0, 55.0, 18.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(4, 1, 55.0, 19.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(mover(5, 1, 55.0, 19.01, 0.0, 0.0, 0.0)).unwrap();
    let z = zone(55.0, 19.0, 5.0);
    e.add_objective(Objective { id: 7, side: 0, name: "interdire".into(), kind: ObjectiveKind::Deny { zone: z, domains: AIR | SURFACE }, value: 10.0, phase: 0 }).unwrap();
    e.add_objective(Objective { id: 8, side: 1, name: "theirs".into(), kind: ObjectiveKind::Hold { zone: z }, value: 10.0, phase: 0 }).unwrap();
    e
}

fn obj(e: &Engine, id: u32) -> Objective { e.objectives().iter().find(|o| o.id == id).unwrap().clone() }

#[test]
fn an_objective_of_the_own_side_is_edited_and_keeps_its_kind() {
    let mut e = world();
    let z2 = zone(55.0, 18.5, 8.0);
    e.submit(Command::EditObjective { id: 7, side: 0, edit: ObjectiveEdit { zone: Some(z2), allowed: Some(2), ..edit(25.0, 1) } });
    e.run_until(Tick(100));
    let o = obj(&e, 7);
    assert_eq!((o.value, o.phase), (25.0, 1));
    assert_eq!(o.kind, ObjectiveKind::DenyAtMost { zone: z2, domains: AIR | SURFACE, allowed: 2 }, "\"interdire\" with a tolerance");
    assert_eq!(o.name, "interdire");
    // Journaled: the replay of the journal gives the same state, saved and read back alike.
    let back = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.fingerprint(), e.fingerprint());
    assert_eq!(obj(&back, 7), o);
    assert!(e.journal().iter().any(|j| matches!(j.command, Command::EditObjective { id: 7, .. })));
    // A player's "protéger" objective changes its unit only to a unit of the side.
    let id = e.next_objective_id(0);
    e.submit(Command::DefineObjective { id, side: 0, kind: PlayerObjective::Protect { unit: UnitId(1) }, value: 5.0, phase: 0 });
    e.run_until(Tick(200));
    let before = e.stats().orders_rejected;
    e.submit(Command::EditObjective { id, side: 0, edit: ObjectiveEdit { unit: Some(UnitId(4)), ..edit(5.0, 0) } });
    e.run_until(Tick(300));
    assert_eq!(e.stats().orders_rejected, before + 1);
    assert_eq!(obj(&e, id).kind, ObjectiveKind::Protect { units: vec![UnitId(1)] });
}

#[test]
fn an_edit_of_another_side_or_out_of_range_is_refused() {
    let mut e = world();
    let (o7, o8) = (obj(&e, 7), obj(&e, 8));
    let before = e.stats().orders_rejected;
    // Another side's objective; an unknown one; value out of range; a radius out of range; a
    // zone for an objective without one; a unit for an "interdire"; a past end.
    e.submit(Command::EditObjective { id: 8, side: 0, edit: edit(1.0, 0) });
    e.submit(Command::EditObjective { id: 99, side: 0, edit: edit(1.0, 0) });
    e.submit(Command::EditObjective { id: 7, side: 0, edit: edit(1001.0, 0) });
    e.submit(Command::EditObjective { id: 7, side: 0, edit: edit(f64::NAN, 0) });
    e.submit(Command::EditObjective { id: 7, side: 0, edit: edit(-1.0, 0) });
    e.submit(Command::EditObjective { id: 7, side: 0, edit: ObjectiveEdit { zone: Some(zone(55.0, 19.0, 600.0)), ..edit(1.0, 0) } });
    e.submit(Command::EditObjective { id: 7, side: 0, edit: ObjectiveEdit { unit: Some(UnitId(1)), ..edit(1.0, 0) } });
    e.add_objective(Objective { id: 9, side: 0, name: "durer".into(), kind: ObjectiveKind::Endure { until: Tick(100_000) }, value: 1.0, phase: 0 }).unwrap();
    e.submit(Command::EditObjective { id: 9, side: 0, edit: ObjectiveEdit { zone: Some(zone(55.0, 19.0, 5.0)), ..edit(1.0, 0) } });
    e.submit(Command::EditObjective { id: 9, side: 0, edit: ObjectiveEdit { until: Some(Tick(0)), ..edit(1.0, 0) } });
    e.run_until(Tick(100));
    assert_eq!(e.stats().orders_rejected, before + 9);
    assert_eq!((obj(&e, 7), obj(&e, 8)), (o7, o8), "nothing changed");
    // The other side edits its own.
    e.submit(Command::EditObjective { id: 8, side: 1, edit: edit(3.0, 2) });
    e.run_until(Tick(200));
    assert_eq!((obj(&e, 8).value, obj(&e, 8).phase), (3.0, 2));
}

#[test]
fn the_progress_of_objectives_is_given_in_figures() {
    let mut e = world();
    let z = zone(55.0, 19.0, 5.0);
    let at_most = Objective { id: 10, side: 0, name: "a".into(), kind: ObjectiveKind::DenyAtMost { zone: z, domains: AIR | SURFACE, allowed: 1 }, value: 1.0, phase: 0 };
    assert!(matches!(e.objective_progress(&obj(&e, 7)), ObjectiveProgress::Zone { enemies: 2, allowed: 0, own: None, held_s: Some(s) } if s == 0.0));
    assert!(matches!(e.objective_progress(&at_most), ObjectiveProgress::Zone { enemies: 2, allowed: 1, .. }));
    let destroy = Objective { id: 11, side: 0, name: "d".into(), kind: ObjectiveKind::Destroy { zone: z, platforms: vec![] }, value: 1.0, phase: 0 };
    let neutral = Objective { id: 12, kind: ObjectiveKind::Neutralize { zone: z, platforms: vec![] }, ..destroy.clone() };
    let protect = Objective { id: 13, kind: ObjectiveKind::Protect { units: vec![UnitId(1), UnitId(4)] }, ..destroy.clone() };
    let endure = Objective { id: 14, kind: ObjectiveKind::Endure { until: Tick(6000) }, ..destroy.clone() };
    assert_eq!(e.objective_progress(&destroy), ObjectiveProgress::Count { done: 0, total: 2 });
    assert_eq!(e.objective_progress(&neutral), ObjectiveProgress::Count { done: 0, total: 2 });
    assert_eq!(e.objective_progress(&endure), ObjectiveProgress::Time { left_s: 60.0 });
    let ent = e.index[&UnitId(4)];
    e.world.get_mut::<Unit>(ent).unwrap().alive = false;
    assert_eq!(e.objective_progress(&destroy), ObjectiveProgress::Count { done: 1, total: 2 }, "1/2 destroyed");
    assert_eq!(e.objective_progress(&neutral), ObjectiveProgress::Count { done: 1, total: 2 });
    assert_eq!(e.objective_progress(&protect), ObjectiveProgress::Count { done: 1, total: 2 }, "1 of 2 alive");
    assert!(matches!(e.objective_progress(&at_most), ObjectiveProgress::Zone { enemies: 1, allowed: 1, .. }));
    // Held since the tolerance is met: the hold is counted.
    e.add_objective(at_most.clone()).unwrap();
    e.run_until(Tick(100 * 11));
    assert!(matches!(e.objective_progress(&at_most), ObjectiveProgress::Zone { held_s: Some(s), .. } if s > 0.0 && s <= HOLD_S));
}

#[test]
fn the_player_defines_neutralise_and_tolerant_deny_objectives() {
    let mut e = world();
    let id = e.next_objective_id(0);
    let z = zone(55.0, 19.0, 5.0);
    e.submit(Command::DefineObjective { id, side: 0, kind: PlayerObjective::Neutralize { zone: z }, value: 30.0, phase: 0 });
    e.submit(Command::DefineObjective { id: id + 1, side: 0, kind: PlayerObjective::DenyAtMost { zone: z, domains: AIR, allowed: 3 }, value: 10.0, phase: 0 });
    e.run_until(Tick(100));
    let n = obj(&e, id);
    assert!(n.name.starts_with("NEUTRALIZE-"));
    assert_eq!(n.kind, ObjectiveKind::Neutralize { zone: z, platforms: vec![] });
    assert_eq!(obj(&e, id + 1).kind, ObjectiveKind::DenyAtMost { zone: z, domains: AIR, allowed: 3 });
    assert!(obj(&e, id + 1).name.starts_with("DENY-"));
    let back = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(back.fingerprint(), e.fingerprint());
}
