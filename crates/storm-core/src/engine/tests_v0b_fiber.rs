//! Registry 27.7b: a drone steered over a fibre goes no further from its launch point than its
//! fibre is long.

use super::comms::{fiber_link, CommFit, CommModel, CommRole};
use super::linkloss::LinkEventKind;
use super::save::Snapshot;
use super::*;
use crate::math::DEG;

const LEN: f64 = 5_000.0;

fn world() -> Engine {
    let mut e = Engine::new(28);
    let vhf = e.add_comm_model(CommModel { name: "vhf".into(), role: CommRole::Voice, family: 1, range: 185_000.0, quality: 1, latency: 2,
        beyond_los: false, secure: true, jam_resistant: false, lpi: false, band: (3e7, 3e8), ground_wave: false });
    let fib = e.add_comm_model(fiber_link(LEN));
    // Unit 1: the operator's ground terminal; unit 2: the drone, launched from the same place.
    e.spawn(super::tests::mover(1, 0, 55.0, 20.0, 0.0, 0.0, 0.0)).unwrap();
    e.spawn(UnitSpec { max_speed: 50.0, ..super::tests::mover(2, 0, 55.0, 20.0, 0.0, 0.0, 0.0) }).unwrap();
    e.fit_comms(UnitId(1), vec![CommFit { model: vhf, relay: true }]).unwrap();
    e.fit_comms(UnitId(2), vec![CommFit { model: fib, relay: false }]).unwrap();
    e.set_link_drone(UnitId(2));
    e
}

fn fiber_events(e: &Engine) -> usize { e.link_loss().events.iter().filter(|x| x.kind == LinkEventKind::FiberLimit).count() }

#[test]
fn a_fibre_drone_stops_at_the_end_of_its_fibre() {
    let mut e = world();
    assert_eq!(e.fiber_length(UnitId(2)), Some(LEN));
    assert_eq!(e.fiber_length(UnitId(1)), None);
    // Sent 20 km north-east: the order is cut short on the 5 km circle.
    e.submit(Command::Goto { unit: UnitId(2), lat: 55.15 * DEG, lon: 20.15 * DEG, speed: 40.0 });
    e.run_until(Tick(100 * 5));
    let Task::Goto { lat, lon, .. } = e.unit(UnitId(2)).unwrap().task else { panic!("{:?}", e.unit(UnitId(2)).unwrap().task) };
    let o = e.link_loss().drones[&UnitId(2)].origin;
    let r = motion::distance(o.0, o.1, lat, lon);
    assert!((LEN - 1.0..=LEN).contains(&r), "target {r} m from the launch point");
    // It stops at the circle, journaled once; the link held all the way.
    e.run_until(Tick(100 * 300));
    let (d, len) = e.fiber_reach(UnitId(2)).unwrap();
    assert_eq!(len, LEN);
    assert!(d <= LEN && d > LEN - 100.0, "{d} m");
    assert_eq!(e.unit(UnitId(2)).unwrap().task, Task::Idle);
    assert_eq!(e.unit(UnitId(2)).unwrap().spd, 0.0);
    assert_eq!(fiber_events(&e), 1);
    assert!(!e.operator_link_lost(UnitId(2)));
    // A heading straight out (no target): stopped within a second of the circle.
    e.submit(Command::SetHeading { unit: UnitId(2), hdg: 45.0 * DEG });
    e.submit(Command::SetSpeed { unit: UnitId(2), speed: 40.0 });
    let saved = e.snapshot().to_bytes();
    e.run_until(Tick(e.tick().0 + 100 * 120));
    let (d, _) = e.fiber_reach(UnitId(2)).unwrap();
    assert!(d <= LEN + 1.0, "{d} m");
    assert_eq!(e.unit(UnitId(2)).unwrap().spd, 0.0);
    // Saved and resumed: the same future.
    let mut r = Engine::from_snapshot(&Snapshot::from_bytes(&saved).unwrap()).unwrap();
    r.run_until(e.tick());
    assert_eq!(r.fingerprint(), e.fingerprint());
    assert_eq!(r.link_loss(), e.link_loss());
    // An order inside the circle is kept as it is.
    let back = Task::Goto { lat: 55.01 * DEG, lon: 20.0 * DEG, speed: 40.0 };
    e.submit(Command::Goto { unit: UnitId(2), lat: 55.01 * DEG, lon: 20.0 * DEG, speed: 40.0 });
    e.run_until(Tick(e.tick().0 + 100));
    assert_eq!(e.unit(UnitId(2)).unwrap().task, back);
}
