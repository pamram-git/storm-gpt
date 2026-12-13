//! Registry 26.46: ground vehicles saved while they drive under a simple move order resume bit for
//! bit in the shipped scenarios (real equipment base, AI commanders, order delays), on top of the
//! engine test `tests_v0a::ground_vehicles_driving_resume_bit_for_bit` (test models, roads).
//! Investigation of 13/12/2026: no drift found; the shipped ground units carry no fuel model
//! (fuel 0, not burnt), so the drift reported by lot M31d could only come from a test model.

use storm_core::engine::save::Snapshot;
use storm_core::engine::{Command, Engine, Motion, UnitId};
use storm_core::time::Tick;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

fn resume(e: &Engine) -> Engine {
    Engine::from_snapshot(&Snapshot::from_bytes(&e.snapshot().to_bytes()).unwrap()).unwrap()
}

/// Ground units of both sides, of every kind they hold (the AI scenarios move them too).
const SCENARIOS: &[(&str, &str)] = &[
    ("suwalki-bataillon", include_str!("../../../data/scenarios/suwalki-bataillon.toml")),
    ("reseaux-baltique", include_str!("../../../data/scenarios/reseaux-baltique.toml")),
    ("raid-sebastopol", include_str!("../../../data/scenarios/raid-sebastopol.toml")),
    ("tempete-baltique", include_str!("../../../data/scenarios/tempete-baltique.toml")),
    ("crise-baltique", include_str!("../../../data/scenarios/crise-baltique.toml")),
];

#[test]
fn a_ground_vehicle_driving_under_a_move_order_resumes_bit_for_bit() {
    let b = base();
    for (name, text) in SCENARIOS {
        // A continuous run: the scenario, then a move order for a vehicle of each kind and side.
        let run = || {
            let mut e = storm_scenario::file::load(text, &b).expect("scenario").engine;
            let mut seen = std::collections::BTreeSet::new();
            let movers: Vec<_> = e.units().into_iter().filter(|u| u.alive && matches!(u.motion, Motion::Ground(_)) && u.max_speed > 0.0)
                .filter(|u| seen.insert((u.side, match u.motion { Motion::Ground(k) => k, _ => 0 }))).take(6).collect();
            e.run_until(Tick(100 * 30));
            // About 8 km north-east, at full speed.
            for v in &movers { e.submit(Command::Goto { unit: v.id, lat: v.lat + 0.0012, lon: v.lon + 0.0012, speed: f64::INFINITY }); }
            (e, movers)
        };
        // Within a second and on its boundary (the vehicles move at 1 Hz).
        for at in [100 * 60 + 37, 100 * 150] {
            let (mut c, movers) = run();
            assert!(!movers.is_empty(), "{name}");
            c.run_until(Tick(at));
            let mut r = resume(&c);
            let end = Tick(at + 100 * 60 * 3);
            c.run_until(end);
            r.run_until(end);
            for m in &movers {
                let (uc, ur) = (c.unit(m.id).unwrap(), r.unit(UnitId(m.id.0)).unwrap());
                assert_eq!(uc, ur, "{name}: unit {} saved at {at}", m.id.0);
            }
            assert_eq!(c.fingerprint(), r.fingerprint(), "{name}: saved at {at}");
            // They did drive.
            assert!(movers.iter().any(|m| c.unit(m.id).is_some_and(|u| u.lat != m.lat)), "{name}");
        }
    }
}
