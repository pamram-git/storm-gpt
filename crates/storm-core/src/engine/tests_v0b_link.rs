//! Registry 27.7a: a drone that loses its operator link holds, returns, and takes up its last
//! order when the link comes back.

use super::comms::{CommFit, CommModel, CommRole};
use super::linkloss::{LinkEventKind, LinkPhase, HOLD_S};
use super::save::Snapshot;
use super::*;
use crate::math::DEG;

fn kinds(e: &Engine) -> Vec<LinkEventKind> { e.link_loss().events.iter().map(|x| x.kind).collect() }

fn world() -> Engine {
    let mut e = Engine::new(27);
    let vhf = e.add_comm_model(CommModel { name: "vhf".into(), role: CommRole::Voice, family: 1, range: 185_000.0, quality: 1, latency: 2,
        beyond_los: false, secure: true, jam_resistant: false, lpi: false, band: (3e7, 3e8), ground_wave: false });
    let op = e.add_comm_model(super::comms::operator_link());
    // Unit 1: the operator's ground terminal; unit 2: the drone, 20 km north at 100 m, sent 150 km
    // further north, beyond the radio horizon of the terminal.
    e.spawn(super::tests::mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(super::tests::mover(2, 0, 55.18, 20.0, 100.0, 0.0, 50.0)).unwrap();
    e.fit_comms(UnitId(1), vec![CommFit { model: vhf, relay: true }]).unwrap();
    e.fit_comms(UnitId(2), vec![CommFit { model: op, relay: false }]).unwrap();
    e.set_link_drone(UnitId(2));
    e.submit(Command::Goto { unit: UnitId(2), lat: 56.5 * DEG, lon: 20.0 * DEG, speed: 50.0 });
    e
}

/// Runs second by second until the drone's last event is `k` (at most `limit` s).
fn run_to(e: &mut Engine, k: LinkEventKind, limit: u64) {
    let n = e.link_loss().events.len();
    for _ in 0..limit {
        let t = e.tick();
        e.run_until(Tick(t.0 + 100));
        if e.link_loss().events.len() > n && e.link_loss().events.last().map(|x| x.kind) == Some(k) { return; }
    }
    panic!("no {k:?} within {limit} s: {:?}", kinds(e));
}

#[test]
fn a_drone_without_its_operator_link_holds_returns_and_resumes() {
    let mut e = world();
    let order = Task::Goto { lat: 56.5 * DEG, lon: 20.0 * DEG, speed: 50.0 };
    e.run_until(Tick(100 * 10));
    assert_eq!(e.unit(UnitId(2)).unwrap().task, order);
    assert!(!e.operator_link_lost(UnitId(2)));
    // 1. Beyond the horizon: the link drops, the drone holds where it is.
    run_to(&mut e, LinkEventKind::Lost, 3_600);
    let since = e.tick();
    let held = e.unit(UnitId(2)).unwrap();
    assert_eq!(held.task, Task::Idle);
    assert_eq!(e.link_loss().lost[&UnitId(2)].phase, LinkPhase::Holding);
    e.run_until(Tick(since.0 + 100 * 120));
    let u = e.unit(UnitId(2)).unwrap();
    assert!(motion::distance(u.lat, u.lon, held.lat, held.lon) < 10.0, "it holds its position");
    assert_eq!(kinds(&e), vec![LinkEventKind::Lost]);
    // Saved while holding, resumed: the same future.
    let mut r = Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap();
    assert_eq!(r.link_loss(), e.link_loss());
    // 2. Five minutes without a link: it returns to its starting point.
    run_to(&mut e, LinkEventKind::Returning, 400);
    let waited = (e.tick().0 - since.0) as f64 * crate::time::TICK_S;
    assert!((HOLD_S..HOLD_S + 2.0).contains(&waited), "{waited} s");
    let origin = e.link_loss().drones[&UnitId(2)].origin;
    assert!(matches!(e.unit(UnitId(2)).unwrap().task, Task::Goto { lat, lon, .. } if (lat, lon) == origin));
    // 3. Back within the horizon on its way home: it takes up its last order again.
    run_to(&mut e, LinkEventKind::Resumed, 3_600);
    assert_eq!(e.unit(UnitId(2)).unwrap().task, order);
    assert!(e.link_loss().lost.is_empty());
    assert_eq!(kinds(&e), vec![LinkEventKind::Lost, LinkEventKind::Returning, LinkEventKind::Resumed]);
    // The resumed run is the same as the continuous one.
    r.run_until(e.tick());
    assert_eq!(r.fingerprint(), e.fingerprint());
    assert_eq!(r.link_loss(), e.link_loss());
}

/// A drone that is not registered (a class searching on its own) keeps its order without a link.
#[test]
fn an_unregistered_drone_keeps_its_order_without_a_link() {
    let mut e = world();
    e.world.resource_mut::<super::linkloss::LinkLoss>().drones.clear();
    e.run_until(Tick(100 * 1_500));
    assert!(e.operator_link_lost(UnitId(2)), "{:?}", e.comms().nets);
    assert!(matches!(e.unit(UnitId(2)).unwrap().task, Task::Goto { .. }));
    assert!(e.link_loss().events.is_empty());
}
