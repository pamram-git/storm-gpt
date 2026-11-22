//! Compilation of the reconstructed base storm-dbs into the engine's binary base (lot P10.3).
//!
//! `storm-tools dbs-compile <storm-dbs> <out.bin> [gaps.md]` reads every object file, keeps the
//! class of each value as its source (`Source::Reconstructed`: P public, C computed, E analogy;
//! class I values are left out), and writes a format 10 base the engine loads like the imported
//! one. What the engine uses but storm-dbs does not hold yet (engine performance tables, aspect
//! signatures, mounts and loadouts, armour, damage) is listed in the gap report: those parts stay
//! empty in the compiled base and the engine falls back on its defaults, flagged as such.

use std::collections::BTreeMap;
use std::path::Path;
use storm_data::*;
use toml::{Table, Value};

/// Namespace of the engine key of each folder.
const FOLDERS: [(&str, &str, Domain); 4] = [
    ("platforms/air", "aircraft", Domain::Air),
    ("platforms/surface", "surface", Domain::Surface),
    ("platforms/subsurface", "subsurface", Domain::Subsurface),
    ("platforms/ground", "ground", Domain::Ground),
];

fn read_folder(root: &Path, folder: &str) -> Result<Vec<Table>, String> {
    let dir = root.join(folder);
    let Ok(rd) = std::fs::read_dir(&dir) else { return Ok(Vec::new()) };
    let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
    paths.sort();
    paths.iter().map(|p| {
        let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        text.parse::<Table>().map_err(|e| format!("{}: {e}", p.display()))
    }).collect()
}

fn s<'a>(t: &'a Table, k: &str) -> &'a str { t.get(k).and_then(Value::as_str).unwrap_or("") }

/// A traced value of class P, C or E with its provenance; `None` for class I or absent.
fn traced(t: &Table, field: &str) -> Option<Traced<f64>> {
    let q = t.get(field)?.as_table()?;
    let class = q.get("class")?.as_str()?;
    let v = match q.get("value")? { Value::Float(f) => *f, Value::Integer(i) => *i as f64, _ => return None };
    let (c, origin, conf) = match class {
        "P" => ('P', s(q, "source").to_string(), Confidence::Manufacturer),
        "C" => ('C', s(q, "model").to_string(), Confidence::Estimated),
        "E" => ('E', s(q, "like").to_string(), Confidence::Estimated),
        _ => return None,
    };
    Some(Traced::new(v, Source::Reconstructed { class: c, origin }, conf))
}

/// First of several candidate fields that holds a usable value.
fn first(t: &Table, fields: &[&str]) -> Option<Traced<f64>> { fields.iter().find_map(|f| traced(t, f)) }

fn map<T, U>(t: Option<Traced<T>>, f: impl FnOnce(T) -> U) -> Option<Traced<U>> {
    t.map(|t| Traced { value: f(t.value), source: t.source, confidence: t.confidence })
}

/// Keys of a link block array (`[[sensor]]`, `[[weapon]]`, `[[store]]`, `[[comm]]`).
fn links(t: &Table, block: &str) -> Vec<(String, String)> {
    t.get(block).and_then(Value::as_array).map(|a| a.iter().filter_map(|b| {
        let b = b.as_table()?;
        Some((b.get("key")?.as_str()?.to_string(), s(b, "source").to_string()))
    }).collect()).unwrap_or_default()
}

/// Engine links of an aircraft: (engine key, count).
fn engine_links(t: &Table) -> Vec<(String, u32)> {
    t.get("engine").and_then(Value::as_array).map(|a| a.iter().filter_map(|b| {
        let b = b.as_table()?;
        Some((b.get("key")?.as_str()?.to_string(), b.get("count").and_then(Value::as_integer).unwrap_or(1) as u32))
    }).collect()).unwrap_or_default()
}

fn val(t: &Table, f: &str) -> Option<f64> { traced(t, f).map(|x| x.value) }

/// A jet aircraft fitted by perf-aircraft-v1, before the fuel flows are recalibrated.
struct Fitted { ekey: String, ename: String, count: u32, inputs: crate::perf::Inputs, range: f64, alt: f64, published: Option<f64>, ferry: Option<f64> }

/// Fit perf-aircraft-v1 on an aircraft; `Err` names what is missing.
fn fit_aircraft(p: &Platform, t: &Table, engines: &BTreeMap<String, Table>) -> Result<Fitted, String> {
    let Some((ekey, count)) = engine_links(t).into_iter().next() else { return Err("pas de moteur".into()) };
    let Some(e) = engines.get(&ekey) else { return Err(format!("moteur {ekey} absent")) };
    let n = f64::from(count);
    let fuel = val(t, "fuel_internal");
    let missing: Vec<&str> = [("masse à vide", val(t, "mass_empty")), ("carburant interne", fuel), ("surface alaire", val(t, "wing_area")),
        ("envergure", val(t, "span")), ("poussée à sec", val(e, "thrust_dry")), ("consommation spécifique à sec", val(e, "sfc_dry")),
        ("vitesse maximale", first(t, &["speed_max_altitude", "speed_max"]).map(|x| x.value)), ("plafond", val(t, "ceiling"))]
        .iter().filter(|(_, v)| v.is_none()).map(|(n, _)| *n).collect();
    if !missing.is_empty() { return Err(format!("modèle de performances impossible, manque : {}", missing.join(", "))); }
    let inputs = crate::perf::Inputs {
        mass: val(t, "mass_empty").unwrap_or(0.0) + fuel.unwrap_or(0.0),
        wing_area: val(t, "wing_area").unwrap_or(0.0), span: val(t, "span").unwrap_or(0.0),
        thrust_dry: n * val(e, "thrust_dry").unwrap_or(0.0), thrust_ab: val(e, "thrust_afterburner").map(|x| n * x),
        sfc_dry: val(e, "sfc_dry").unwrap_or(0.0), sfc_ab: val(e, "sfc_afterburner"),
        v_alt: first(t, &["speed_max_altitude", "speed_max"]).map(|x| x.value).unwrap_or(0.0), v_sl: val(t, "speed_max_sea_level"),
        ceiling: val(t, "ceiling").unwrap_or(0.0),
    };
    let ename = s(e, "name").to_string();
    let eng = crate::perf::engine(&ekey, &ename, count, &inputs, 1.0);
    if eng.performance.is_empty() { return Err("modèle de performances : aucune tranche tenable".into()); }
    let mut probe = p.clone();
    probe.propulsion = Some(Traced::new(vec![eng], Source::Reconstructed { class: 'C', origin: crate::perf::MODEL.into() }, Confidence::Estimated));
    probe.fuel = fuel.map(|f| Traced::new(vec![Tank { kind: FuelKind::Aviation, capacity: f }], Source::Default, Confidence::Estimated));
    let phys = PlatformPhysics { mass_empty: traced(t, "mass_empty"), wing_area: None, load_factor: traced(t, "load_factor_max") };
    let m = storm_scenario::models::air_model_with(&probe, Some(&phys)).ok_or("modèle de vol non ajustable")?;
    let (alt, range, _) = storm_scenario::models::best_range(&m, 0.0);
    Ok(Fitted { ekey, ename, count, inputs, range, alt, published: val(t, "range_internal_altitude").filter(|r| *r > 0.0), ferry: val(t, "range_ferry") })
}

/// What the engine reads for a platform and storm-dbs does not provide yet.
fn platform_gaps(domain: Domain, p: &Platform) -> Vec<&'static str> {
    let mut g = Vec::new();
    if p.length.is_none() { g.push("longueur"); }
    if p.mass.is_none() { g.push("masse"); }
    if p.max_speed.is_none() { g.push("vitesse maximale"); }
    if p.rcs.is_none() { g.push("SER"); }
    match domain {
        Domain::Air => {
            if p.propulsion.is_none() { g.push("tables de performance des moteurs (vitesse et consommation par tranche d'altitude)"); }
            if p.fuel.is_none() { g.push("carburant interne"); }
            g.push("emports et configurations (montures, soutes)");
        }
        Domain::Surface | Domain::Subsurface => {
            g.push("bruit rayonné par bande et par aspect");
            g.push("surface sonar active (indice de cible)");
            g.push("propulsion et réserves (endurance)");
            g.push("montures et soutes d'armes");
            g.push("zones de dégâts et cloisonnement (remplace les points de dégâts)");
        }
        Domain::Ground => {
            g.push("blindage par face (RHA équivalent)");
            g.push("conduite de tir, optiques, dotation en munitions");
        }
        Domain::Facility => {}
    }
    g.push("signatures visuelles et infrarouges par aspect");
    g
}

fn platform(ns: &str, domain: Domain, t: &Table) -> Platform {
    let key = format!("dbs:{ns}:{}", s(t, "key"));
    let rcs = first(t, &["rcs_front", "rcs_mean"]);
    let year = map(traced(t, "in_service"), |y| (y as u16, 0u16));
    let mut sensors: Vec<String> = links(t, "sensor").into_iter().map(|(k, _)| k).collect();
    sensors.sort();
    let mut weapons: Vec<String> = links(t, "weapon").into_iter().chain(links(t, "store")).map(|(k, _)| k).collect();
    weapons.sort();
    weapons.dedup();
    let comms = links(t, "comm").into_iter().map(|(k, src)| CommFit {
        comm: k, relay: false, source: Source::Reconstructed { class: 'P', origin: src }, confidence: Confidence::Manufacturer,
    }).collect();
    Platform {
        key,
        name: s(t, "name").to_string(),
        domain,
        class: s(t, "category").to_string(),
        nations: t.get("nations").and_then(Value::as_array).map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default(),
        in_service: year,
        length: traced(t, "length"),
        width: first(t, &["span", "width", "beam"]),
        height: first(t, &["height", "draught"]),
        mass: first(t, &["mass_max", "mass_combat", "displacement_full", "displacement_submerged", "mass"]),
        crew: map(first(t, &["crew"]), |c| c as u32),
        max_speed: first(t, &["speed_max", "speed_max_altitude", "speed_max_sea_level", "speed_max_submerged", "speed_max_road"]),
        // Version 1: one cross-section for every aspect (frontal for aircraft, median for ships).
        rcs: map(rcs, |v| Aspects { front: v, side: v, rear: v, top: v }),
        armour: Armour { kinetic: BTreeMap::new(), shaped: BTreeMap::new(), era: None },
        sensors,
        weapons,
        type_code: None,
        propulsion: None,
        fuel: None,
        signatures: None,
        running_gear: None,
        arms: None,
        protection: None,
        ground: None,
        comms,
    }
}

fn sensor(t: &Table) -> Sensor {
    // Reference range of the engine: 50 % per scan against 5 m2, from the range against 1 m2.
    let reference = map(traced(t, "range_1m2"), |r| r * storm_core::math::pow(5.0, 0.25));
    Sensor {
        key: format!("dbs:sensor:{}", s(t, "key")),
        name: s(t, "name").to_string(),
        kind: s(t, "kind").to_string(),
        range_max: traced(t, "range_max"),
        peak_power: first(t, &["peak_power", "average_power"]),
        frequency: None,
        detail: None,
        reference_range: reference,
    }
}

fn weapon(ns: &str, t: &Table) -> Weapon {
    let range = traced(t, "range_max");
    let published = range.as_ref().map(|r| Traced {
        value: Published {
            domain: 1,
            range: r.value,
            range_min: traced(t, "range_min").map(|x| x.value),
            max_speed: first(t, &["speed_max", "muzzle_velocity"]).map(|x| x.value),
            ..Default::default()
        },
        source: r.source.clone(),
        confidence: r.confidence,
    });
    Weapon {
        key: format!("dbs:{ns}:{}", s(t, "key")),
        name: s(t, "name").to_string(),
        kind: s(t, "kind").to_string(),
        range_air_max: None,
        range_surface_max: range,
        range_land_max: None,
        mass: traced(t, "mass"),
        penetration_kinetic: None,
        penetration_shaped: None,
        detail: None,
        published,
        ground: None,
        comms: Vec::new(),
    }
}

fn comm(t: &Table) -> Comm {
    Comm {
        key: format!("dbs:comm:{}", s(t, "key")),
        name: s(t, "name").to_string(),
        type_code: 0,
        role: if s(t, "kind") == "tactical-data-link" { CommRole::TacticalLink } else { CommRole::Other },
        range: traced(t, "range_max"),
        channels: 1,
        quality: Traced::new(CommQuality::TacticalPicture, Source::Default, Confidence::Placeholder),
        latency: Traced::new(CommLatency::Normal, Source::Default, Confidence::Placeholder),
        caps: CommCaps { line_of_sight: s(t.get("line_of_sight").and_then(Value::as_table).unwrap_or(&Table::new()), "value") == "oui", ..Default::default() },
    }
}

fn formation(t: &Table) -> Formation {
    let kind = match s(t, "echelon") { "section" => FormationKind::Section, "platoon" => FormationKind::Platoon, _ => FormationKind::Company };
    let mut members = Vec::new();
    if let Some(a) = t.get("member").and_then(Value::as_array) {
        for m in a.iter().filter_map(Value::as_table) {
            let n = m.get("count").and_then(Value::as_table).and_then(|c| c.get("value")).and_then(Value::as_integer).unwrap_or(0);
            for _ in 0..n { members.push(Member::Platform(s(m, "key").to_string())); }
        }
    }
    Formation {
        key: format!("dbs:formation:{}", s(t, "key")),
        name: s(t, "name").to_string(),
        nation: t.get("nations").and_then(Value::as_array).and_then(|a| a.first()).and_then(Value::as_str).unwrap_or("").to_string(),
        kind,
        from: (2026, 1),
        to: (0, 0),
        members,
    }
}

/// Compiles the repository; returns the base and the gap report (markdown, French).
pub fn compile(root: &Path) -> Result<(Base, String), String> {
    let mut platforms = Vec::new();
    let mut physics = BTreeMap::new();
    let mut perf_lines = Vec::new();
    let mut fits: Vec<(usize, Result<Fitted, String>)> = Vec::new();
    let engines: BTreeMap<String, Table> = read_folder(root, "engines")?.into_iter().map(|t| (format!("dbs:engine:{}", s(&t, "key")), t)).collect();
    let mut report = String::from("# Compilation de storm-dbs vers le moteur\n\nGénéré par `storm-tools dbs-compile`. Base au format 10 ; chaque valeur garde sa classe (P, C, E) ; les valeurs I sont absentes.\n\n## Ce que le moteur lit et que storm-dbs ne fournit pas encore\n\nCes parties restent vides dans la base compilée ; le moteur applique alors ses valeurs par défaut, signalées comme telles.\n\n");
    for (folder, ns, domain) in FOLDERS {
        for t in read_folder(root, folder)? {
            let mut p = platform(ns, domain, &t);
            physics.insert(p.key.clone(), PlatformPhysics { mass_empty: traced(&t, "mass_empty"), wing_area: traced(&t, "wing_area"), load_factor: traced(&t, "load_factor_max") });
            if domain == Domain::Air {
                p.fuel = traced(&t, "fuel_internal").map(|f| Traced { value: vec![Tank { kind: FuelKind::Aviation, capacity: f.value }], source: f.source, confidence: f.confidence });
                fits.push((platforms.len(), fit_aircraft(&p, &t, &engines)));
            }
            platforms.push(p);
        }
    }
    // Fuel flows: recalibrated on the published range on internal fuel where there is one; the
    // others take the geometric mean of those factors (reported).
    let factors: Vec<f64> = fits.iter().filter_map(|(_, f)| f.as_ref().ok().and_then(|f| f.published.map(|r| f.range / r))).collect();
    let mean = if factors.is_empty() { 1.0 } else { storm_core::math::exp(factors.iter().map(|f| storm_core::math::ln(*f)).sum::<f64>() / factors.len() as f64) };
    for (idx, f) in &fits {
        let p = &mut platforms[*idx];
        match f {
            Err(why) => perf_lines.push(format!("- **{}** : {why}.", p.name)),
            Ok(f) => {
                let (factor, how) = match f.published {
                    Some(r) => (f.range / r, format!("publiée {:.0} km (carburant interne)", r / 1000.0)),
                    None => (mean, format!("pas de distance publiée sur carburant interne{}, facteur moyen", f.ferry.map(|r| format!(" (convoyage publié {:.0} km, réservoirs externes possibles)", r / 1000.0)).unwrap_or_default())),
                };
                perf_lines.push(format!("- **{}** : distance du modèle {:.0} km à {:.0} m ; {how} : débits × {factor:.2}, soit {:.0} km.", p.name, f.range / 1000.0, f.alt, f.range / factor / 1000.0));
                let e = crate::perf::engine(&f.ekey, &f.ename, f.count, &f.inputs, factor);
                p.propulsion = Some(Traced::new(vec![e], Source::Reconstructed { class: 'C', origin: crate::perf::MODEL.into() }, Confidence::Estimated));
            }
        }
    }
    perf_lines.push(format!("\nFacteur moyen (moyenne géométrique de {} avions recalés) : {mean:.2}.", factors.len()));
    // Gaps are listed once the propulsion is known.
    for p in &platforms {
        let gaps = platform_gaps(p.domain, p);
        report.push_str(&format!("- **{}** (`{}`) : {}.\n", p.name, p.key, gaps.join(" ; ")));
    }
    let sensors: Vec<Sensor> = read_folder(root, "sensors")?.iter().map(sensor).collect();
    let mut weapons: Vec<Weapon> = read_folder(root, "weapons")?.iter().map(|t| weapon("weapon", t)).collect();
    weapons.extend(read_folder(root, "munitions")?.iter().map(|t| weapon("munition", t)));
    let comms: Vec<Comm> = read_folder(root, "comms")?.iter().map(comm).collect();
    let formations: Vec<Formation> = read_folder(root, "orbats")?.iter().map(formation).collect();
    // References that do not resolve inside the compiled base.
    let mut known: Vec<&str> = platforms.iter().map(|p| p.key.as_str()).chain(sensors.iter().map(|x| x.key.as_str()))
        .chain(weapons.iter().map(|x| x.key.as_str())).chain(comms.iter().map(|x| x.key.as_str())).collect();
    known.sort_unstable();
    let mut dangling = Vec::new();
    for p in &platforms {
        for k in p.sensors.iter().chain(&p.weapons).chain(p.comms.iter().map(|c| &c.comm)) {
            if known.binary_search(&k.as_str()).is_err() { dangling.push(format!("{} → {k}", p.key)); }
        }
    }
    for f in &formations {
        for m in &f.members {
            if let Member::Platform(k) = m && known.binary_search(&k.as_str()).is_err() { dangling.push(format!("{} → {k}", f.key)); }
        }
    }
    dangling.sort();
    dangling.dedup();
    report.push_str(&format!("\n## Performances des avions ({})\n\n{}\n", crate::perf::MODEL, perf_lines.join("\n")));
    report.push_str(&format!("\n## Contenu\n\n{} plateformes, {} capteurs, {} armes et munitions, {} moyens de communication, {} formations.\n",
        platforms.len(), sensors.len(), weapons.len(), comms.len(), formations.len()));
    report.push_str("\n## Hypothèses de la version 1 (à revoir)\n\n- SER : une seule valeur reprise pour les quatre aspects (frontale des aéronefs, médiane des navires).\n- Portée de référence des radars (50 % contre 5 m²) = portée contre 1 m² × 5^¼.\n- Armes et munitions : portée publiée rangée comme portée contre la surface faute de domaine de cible dans storm-dbs.\n- Liaisons : qualité « image tactique » et latence « normale » par défaut (classe de valeur absente de storm-dbs).\n");
    if !dangling.is_empty() {
        report.push_str("\n## Références sans cible dans la base compilée\n\n");
        for d in &dangling { report.push_str(&format!("- {d}\n")); }
    }
    let weapon_physics = read_folder(root, "munitions")?.iter().map(|t| (format!("dbs:munition:{}", s(t, "key")),
        WeaponPhysics { warhead_mass: traced(t, "warhead_mass"), explosive_mass: traced(t, "explosive_mass") })).collect();
    let base = Base { format: BASE_FORMAT, theatre: "storm-dbs".into(), year: 2026, platforms, sensors, weapons, formations, comms, physics, weapon_physics };
    Ok((base, report))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_become_sources_and_class_i_is_left_out() {
        let t: Table = "key = \"x\"\nname = \"X\"\ncategory = \"fighter\"\nnations = [\"PL\"]\n\
            [length]\nvalue = 14.8\nunit = \"m\"\nclass = \"P\"\nsource = \"usaf\"\n\
            [rcs_front]\nvalue = 2.16\nunit = \"m2\"\nclass = \"C\"\nmodel = \"rcs-air-size-v1\"\n\
            [mass_max]\nclass = \"I\"\n\
            [[comm]]\nkey = \"dbs:comm:link-16\"\nsource = \"fas\"\n".parse().unwrap();
        let p = platform("aircraft", Domain::Air, &t);
        assert_eq!(p.key, "dbs:aircraft:x");
        assert_eq!(p.length.as_ref().unwrap().source, Source::Reconstructed { class: 'P', origin: "usaf".into() });
        assert_eq!(p.rcs.as_ref().unwrap().value.rear, 2.16);
        assert!(p.mass.is_none());
        assert_eq!(p.comms[0].comm, "dbs:comm:link-16");
        let b = Base { format: BASE_FORMAT, theatre: "t".into(), year: 2026, platforms: vec![p], sensors: vec![], weapons: vec![], formations: vec![], comms: vec![], physics: Default::default(), weapon_physics: Default::default() };
        assert_eq!(Base::from_bytes(&b.to_bytes()).unwrap(), b);
    }
}
