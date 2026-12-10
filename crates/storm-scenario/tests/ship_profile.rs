//! Lot M28: what the reconstructed base now carries for the ships and their drawing (draught,
//! helicopter deck, published sensor places, radar cross-section by aspect), and the places the
//! scenario gives to the sensors of the damage model (point 1b.1).

use storm_core::engine::UnitId;
use storm_scenario::models::PlaceRule;

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

const GAN: &str = include_str!("../../../data/scenarios/groupe-aeronaval.toml");

#[test]
fn the_base_carries_the_draught_the_helicopter_deck_and_the_published_places() {
    let b = base();
    let fremm = &b.physics["dbs:surface:fremm-aquitaine"];
    assert_eq!(fremm.draught.as_ref().map(|d| d.value), Some(7.6));
    assert_eq!(fremm.helicopters.as_ref().map(|h| h.value), Some(storm_data::HeloDeck { count: 1, hangar: true }));
    // A platform for a helicopter, without a hangar ("sans hangar").
    let decks: Vec<_> = b.physics.values().filter_map(|p| p.helicopters.as_ref()).filter(|h| !h.value.hangar).collect();
    assert!(!decks.is_empty());
    // Queen Elizabeth: long-range radar on the forward island, medium-range on the aft one.
    let qe = &b.physics["dbs:surface:queen-elizabeth"].sensor_places;
    assert_eq!(qe, &vec![("dbs:sensor:s1850m".to_string(), storm_data::SLICE_CENTRE), ("dbs:sensor:type-997".to_string(), storm_data::SLICE_MACHINERY)]);
    // Point 1.5: a ship is seen bigger by the beam than from the bow, a fighter too.
    let rcs = |k: &str| b.platform(k).and_then(|p| p.rcs.as_ref()).map(|r| r.value).unwrap();
    let f = rcs("dbs:surface:fremm-aquitaine");
    assert!(f.side > 3.0 * f.front && f.rear > f.front, "{f:?}");
    let r = rcs("dbs:aircraft:rafale-m");
    assert!(r.side > 4.0 * r.front && r.top > r.side, "{r:?}");
}

#[test]
fn the_rule_places_the_sensors_by_kind() {
    // Horizon: EMPAR on the forward mast, the S1850M on the aft one, the bow sonar forward.
    let mut r = PlaceRule { multifunction: true, ..PlaceRule::default() };
    assert_eq!(r.place("radar-naval-multifunction"), storm_data::SLICE_CENTRE);
    assert_eq!(r.place("radar-naval-volume-search"), storm_data::SLICE_MACHINERY);
    assert_eq!(r.place("sonar-bow"), storm_data::SLICE_FORE);
    assert_eq!(r.place("sonar-towed"), storm_data::SLICE_AFT);
    // A frigate with one search radar on its main mast; two illuminators fore and aft.
    let mut r = PlaceRule::default();
    assert_eq!(r.place("radar-naval-volume-search"), storm_data::SLICE_CENTRE);
    assert_eq!(r.place("illuminator"), storm_data::SLICE_CENTRE);
    assert_eq!(r.place("illuminator"), storm_data::SLICE_MACHINERY);
    assert_eq!(r.place("esm-naval"), storm_data::SLICE_CENTRE);
}

#[test]
fn the_scenario_gives_the_ships_the_places_of_their_sensors() {
    let b = base();
    let l = storm_scenario::file::load(GAN, &b).expect("scenario");
    let id = |name: &str| UnitId(*l.names.iter().find(|(_, n)| n.as_str() == name).unwrap_or_else(|| panic!("{name}")).0);
    let e = &l.engine;
    // Every sensor of the Forbin has its place; the EMPAR forward of the S1850M.
    let forbin = id("Forbin");
    let places = e.sensor_places(forbin);
    assert_eq!(places.len(), e.fits(forbin).len());
    let slices: Vec<u8> = places.iter().filter(|(i, _)| e.sensor_model(e.fits(forbin)[usize::from(*i)].model)
        .is_some_and(|m| m.kind == storm_core::engine::sense::SensorKind::Radar)).map(|(_, s)| *s).collect();
    let mut sorted = slices.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, vec![storm_data::SLICE_CENTRE, storm_data::SLICE_MACHINERY], "{places:?}");
    // Not the aircraft.
    assert!(e.sensor_places(id("Hawkeye")).is_empty());
}

#[test]
fn the_ships_get_the_damage_control_quality_of_their_navy() {
    // Registry 26.79 (decision of P of 10/12/2026): storm-dbs `countries/`, US Navy 1.5, Russian
    // Navy 0.7, the other navies 1 (no class override yet).
    let b = base();
    assert_eq!(b.damage_control.get("US").map(|t| t.value), Some(1.5));
    assert_eq!(b.damage_control.get("RU").map(|t| t.value), Some(0.7));
    assert_eq!(b.damage_control("dbs:surface:slava", Some("RU")), 0.7);
    assert_eq!(b.damage_control("dbs:surface:visby", Some("SE")), 1.0);
    assert_eq!(b.damage_control("dbs:surface:slava", None), 1.0);
    let l = storm_scenario::file::load(include_str!("../../../data/scenarios/crepuscule-baltique.toml"), &b).expect("scenario");
    let id = |name: &str| UnitId(*l.names.iter().find(|(_, n)| n.as_str() == name).unwrap_or_else(|| panic!("{name}")).0);
    assert_eq!(l.engine.damage_control(id("Steregushchiy")), 0.7);
    assert_eq!(l.engine.damage_control(id("B-261")), 0.7);
    assert_eq!(l.engine.damage_control(id("Visby")), 1.0);
}
