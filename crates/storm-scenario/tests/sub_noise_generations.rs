//! Registry 26.5 (sub-noise-v2): every nuclear submarine of the reconstructed base takes the
//! acoustic generation of its year of entry into service; other boats have none.

fn base() -> storm_data::Base {
    storm_data::Base::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/base/storm-base-osint.bin"))).expect("base")
}

#[test]
fn nuclear_submarines_of_the_base_have_their_generation() {
    use storm_core::naval::Store;
    let b = base();
    let mut seen = Vec::new();
    for p in &b.platforms {
        let Some(m) = storm_scenario::models::sea_model(p) else { continue };
        let generation = storm_scenario::models::noise_generation(p, &m);
        let nuclear = m.submarine && m.plants.iter().any(|pl| pl.store == Store::Unlimited);
        if !nuclear { assert_eq!(generation, 0, "{}", p.key); continue; }
        println!("{} {:?} -> {}", p.key, p.in_service.as_ref().map(|t| t.value.0), generation);
        seen.push((p.key.clone(), generation));
    }
    let generation_of = |k: &str| seen.iter().find(|(key, _)| key.ends_with(k)).map(|x| x.1);
    assert_eq!(generation_of(":rubis"), Some(2));
    assert_eq!(generation_of(":vanguard-class"), Some(2));
    assert_eq!(generation_of(":triomphant"), Some(3));
    assert_eq!(generation_of(":astute"), Some(3));
    assert_eq!(generation_of(":suffren"), Some(3));
}
