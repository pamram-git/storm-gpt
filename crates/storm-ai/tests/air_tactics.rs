//! Air tactics of a doctrine (point 7.2): all on unless the doctrine file switches one off; the
//! commander then sets the side's option at its first call and logs it.

use storm_ai::doctrine::{params, DoctrineParams};
use storm_ai::{attach, Config, Difficulty, Doctrine, Profile};
use storm_core::engine::airtactics as at;
use storm_core::engine::Engine;
use storm_core::time::Tick;

#[test]
fn doctrines_keep_every_air_tactic_and_a_file_may_switch_one_off() {
    for d in [Doctrine::Nato, Doctrine::Russia] { assert_eq!(params(d).air_tactics(), at::DEFAULTS); }
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/doctrines/russie.toml")).unwrap();
    // Point 27.25: the four tactics are written in the files (all on).
    assert!(src.contains("\nemcon_threat = true\n"));
    let p: DoctrineParams = toml::from_str(&src.replace("\nemcon_threat = true\n", "\nemcon_threat = false\n")).unwrap();
    assert_eq!(p.air_tactics(), [true, true, false, true]);
    // A commander with the doctrines as they are sets no option.
    let mut e = Engine::new(5);
    attach(&mut e, 1, Config { doctrine: Doctrine::Russia, profile: Profile::Methodical, difficulty: Difficulty::Veteran });
    e.run_until(Tick(300));
    assert!(e.air_tactics().sides.is_empty());
    assert!(!e.decisions().iter().any(|d| d.text.starts_with("@ai.air_tactic_off")));
}
