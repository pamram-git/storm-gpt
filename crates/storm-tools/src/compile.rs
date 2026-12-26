//! Compilation of the reconstructed base storm-dbs into the engine's binary base (lot P10.3).
//!
//! `storm-tools dbs-compile <storm-dbs> <out.bin> [gaps.md]` reads every object file, keeps the
//! class of each value as its source (`Source::Reconstructed`: P public, C computed, E analogy;
//! class I values are left out), and writes a format 10 base the engine loads like the imported
//! one. What the engine uses but storm-dbs does not hold yet (engine performance tables, aspect
//! signatures, mounts and loadouts, armour, damage) is listed in the gap report: those parts stay
//! empty in the compiled base and the engine falls back on its defaults, flagged as such.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use storm_data::*;
use toml::{Table, Value};

/// Namespace of the engine key of each folder.
const FOLDERS: [(&str, &str, Domain); 5] = [
    ("platforms/air", "aircraft", Domain::Air),
    ("platforms/surface", "surface", Domain::Surface),
    ("platforms/subsurface", "subsurface", Domain::Subsurface),
    ("platforms/ground", "ground", Domain::Ground),
    // Fixed installations (lot P10.91): ground units that do not move.
    ("platforms/facility", "facility", Domain::Ground),
];

/// facility-template-v1 and facility-dp-v1 (lot P10.91): a generic installation (`template` key of
/// its file) takes its footprint from `[facility.<template>]` of templates.toml, and its staying
/// power (kg of TNT that puts it out of action, as for ships) from that footprint times the
/// figure of its construction class in `[facility-damage]`. Game hypotheses, tunable there.
pub const FACILITY_MODEL: &str = "facility-template-v1";
pub const FACILITY_DP_MODEL: &str = "facility-dp-v1";
fn facility(root: &Path, t: &Table, p: &mut Platform) -> Result<Option<Traced<f64>>, String> {
    let Some(name) = t.get("template").and_then(Value::as_str) else { return Ok(None) };
    let path = root.join("templates.toml");
    let tpl: Table = toml::from_str(&std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?).map_err(|e| format!("{}: {e}", path.display()))?;
    let f = tpl.get("facility").and_then(|x| x.get(name)).and_then(Value::as_table).ok_or_else(|| format!("templates.toml: missing [facility.{name}]"))?;
    let num = |q: &Table, k: &str| q.get(k).and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64)));
    let (l, w) = (num(f, "length").ok_or(format!("[facility.{name}].length"))?, num(f, "width").ok_or(format!("[facility.{name}].width"))?);
    let class = f.get("construction").and_then(Value::as_str).ok_or(format!("[facility.{name}].construction"))?;
    let k = tpl.get("facility-damage").and_then(|x| x.get(class)).and_then(|v| v.as_float()).ok_or(format!("templates.toml: missing facility-damage.{class}"))?;
    let c = |m: &str| Source::Reconstructed { class: 'C', origin: m.into() };
    p.length = Some(Traced::new(l, c(FACILITY_MODEL), Confidence::Estimated));
    p.width = Some(Traced::new(w, c(FACILITY_MODEL), Confidence::Estimated));
    if let Some(h) = num(f, "height") {
        p.height = Some(Traced::new(h, c(FACILITY_MODEL), Confidence::Estimated));
        // Seen like any other object of its height (visual-johnson-v1), from the template height.
        let all = |v: f64| Aspects { front: v, side: v, rear: v, top: v };
        let vis = (h / crate::models::EYE_CYCLE_RAD / 100.0).round() * 100.0;
        p.signatures = Some(Traced::new(Signatures { visual_detection: Some(all(vis)), visual_classification: Some(all(vis / 4.0)), ..Default::default() },
            c("visual-johnson-v1, facility-template-v1"), Confidence::Estimated));
    }
    Ok(Some(Traced::new(k * l * w, c(FACILITY_DP_MODEL), Confidence::Estimated)))
}

/// out-of-action-v1 (lot P10.92): an installation or a soft ground system is put out of action
/// when it has lost the share `threshold` of its damage points, and brought back into action
/// `repair_h` hours later (fixed delay by type, decision of P, 23/11/2026). `[out-of-action.<name>]`
/// of templates.toml, `<name>` being the facility template or `ground-system`. Game hypotheses.
///
/// Registry H 3.6 (09/12/2026), values of storm-dbs templates.toml: runway 0.25 and 4 h, which is
/// consistent with the US Air Force's Rapid Airfield Damage Recovery (about 18 craters in some
/// 6.5 h, PACOM news « Pacific Air Force civil engineers improve airfield repair skills »;
/// craters filled in 1 h 58 min in exercise, af.mil « Airmen ready to rapidly repair runways »).
/// Every other threshold (0.5) and delay (shelter, hangar, fuel tank, warehouse, barracks,
/// command bunker 12 h; industrial building 24 h; satellite ground station 48 h; ground system
/// 1 h): STORM hypothesis kept, no published value found.
pub const OUT_OF_ACTION_MODEL: &str = "out-of-action-v1";
fn out_of_action(root: &Path, name: &str) -> Result<Traced<Structure>, String> {
    let path = root.join("templates.toml");
    let tpl: Table = toml::from_str(&std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?).map_err(|e| format!("{}: {e}", path.display()))?;
    let f = tpl.get("out-of-action").and_then(|x| x.get(name)).and_then(Value::as_table).ok_or_else(|| format!("templates.toml: missing [out-of-action.{name}]"))?;
    let num = |k: &str| f.get(k).and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64))).ok_or(format!("[out-of-action.{name}].{k}"));
    let function = match name {
        "runway" => StructureFn::Runway, "aircraft-shelter" => StructureFn::AircraftShelter, "hangar" => StructureFn::Hangar,
        "fuel-tank" => StructureFn::FuelTank, "warehouse" => StructureFn::Depot, "industrial-building" => StructureFn::Industrial,
        // Lot P11.8: a satellite ground station (its loss delays the products of its side).
        "satellite-ground-station" => StructureFn::Industrial,
        "barracks" => StructureFn::Barracks, "command-bunker" => StructureFn::Command, "ground-system" => StructureFn::GroundSystem,
        x => return Err(format!("out-of-action: unknown type {x}")),
    };
    let threshold = num("threshold")?;
    if !(0.0..=1.0).contains(&threshold) || threshold <= 0.0 { return Err(format!("[out-of-action.{name}].threshold must be in ]0, 1]")); }
    Ok(Traced::new(Structure { function, threshold, repair: num("repair_h")? * 3600.0 },
        Source::Reconstructed { class: 'C', origin: OUT_OF_ACTION_MODEL.into() }, Confidence::Estimated))
}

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

/// Published configurations of an aircraft (`[[loadout]]`, lot P10.107).
fn loadouts(t: &Table) -> Vec<LoadoutConfig> {
    t.get("loadout").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table).map(|l| LoadoutConfig {
        key: s(l, "key").to_string(), name: s(l, "name").to_string(), source: s(l, "source").to_string(),
        items: l.get("items").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table)
            .map(|i| (s(i, "store").to_string(), i.get("count").and_then(Value::as_integer).unwrap_or(0).max(0) as u32)).collect(),
    }).collect()
}

/// Flight deck of an aircraft carrier (lot 123 ter): catapults, launch interval, capacity and the
/// published air wing; `None` without a published launch interval.
fn flight_deck(t: &Table) -> Option<Traced<FlightDeck>> {
    let interval = traced(t, "launch_interval")?;
    let n = |k: &str| traced(t, k).map_or(0, |v| v.value.max(0.0).round() as u32);
    let air_wing = t.get("air_wing").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table)
        .map(|w| (s(w, "key").to_string(), traced(w, "count").map_or(0, |c| c.value.max(0.0).round() as u32))).collect();
    let deck = FlightDeck { catapults: n("catapults"), launch_interval: interval.value, aircraft_max: n("aircraft_max"), air_wing };
    Some(Traced::new(deck, interval.source, interval.confidence))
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

/// perf-propeller-v1 for an aircraft whose first engine is a piston engine or a turboprop
/// (lot P10.88), its cruise and full-power flows recalibrated on the published ferry range
/// through the flight model (lot M15, point 2.18); `None` otherwise.
fn fit_propeller(p: &Platform, t: &Table, engines: &BTreeMap<String, Table>) -> Option<Result<(Engine, String), String>> {
    let (ekey, count) = engine_links(t).into_iter().next()?;
    let e = engines.get(&ekey)?;
    let kind = match s(e, "kind") { "piston" => EngineKind::Piston, "turboprop" => EngineKind::Turboprop, _ => return None };
    let need = [("puissance", val(e, "power_max")), ("carburant interne", val(t, "fuel_internal")), ("vitesse maximale", val(t, "speed_max")),
        ("endurance", val(t, "endurance")), ("distance de convoyage", val(t, "range_ferry")), ("plafond", val(t, "ceiling"))];
    let missing: Vec<&str> = need.iter().filter(|(_, v)| v.is_none_or(|v| v <= 0.0)).map(|(n, _)| *n).collect();
    if !missing.is_empty() { return Some(Err(format!("modèle hélice impossible, manque : {}", missing.join(", ")))); }
    let v = |i: usize| need[i].1.unwrap_or(0.0);
    let raw = crate::perf::propeller(&ekey, s(e, "name"), kind, count, &crate::perf::PropInputs { power: v(0), fuel: v(1), v_max: v(2), endurance: v(3), ferry: v(4), ceiling: v(5), v_cruise: val(t, "speed_cruise") });
    // Ferry range of the flight model, no reserve (as `storm range`).
    let phys = PlatformPhysics { mass_empty: traced(t, "mass_empty"), load_factor: traced(t, "load_factor_max"), ..Default::default() };
    let ferry = |eng: &Engine| {
        let mut probe = p.clone();
        probe.propulsion = Some(Traced::new(vec![eng.clone()], Source::Reconstructed { class: 'C', origin: crate::perf::PROP_MODEL.into() }, Confidence::Estimated));
        probe.fuel = Some(Traced::new(vec![Tank { kind: FuelKind::Aviation, capacity: v(1) }], Source::Default, Confidence::Estimated));
        storm_scenario::models::air_model_with(&probe, Some(&phys)).map(|m| storm_scenario::models::best_range(&m, 0.0).1)
    };
    let published = v(4);
    let (eng, calib) = match crate::perf::calibrate_ferry(&raw, published, ferry) {
        Some((eng, before, k, after)) => {
            (eng, format!(" ; distance du modèle de vol {:.0} km pour {:.0} km publiés : débits de croisière et pleine puissance × {:.2}, soit {:.0} km ({:+.0} %){}",
                before / 1000.0, published / 1000.0, k, after / 1000.0, (after / published - 1.0) * 100.0,
                if (after / published - 1.0).abs() > 0.1 { " ; écart restant au-delà de 10 % : la croisière publiée est proche de la vitesse d'attente et l'endurance publiée borne la distance" } else { "" }))
        }
        None => (raw, " ; distance du modèle de vol non calculable, pas de recalage".to_string()),
    };
    let line = format!("modèle hélice ({}) : croisière {:.0} km/h, débits {:.2e} à {:.2e} kg/s, poussée {:.1} N{calib}", crate::perf::PROP_MODEL,
        eng.performance[1].speed * 3.6, eng.performance[0].consumption, eng.performance[2].consumption, eng.thrust_military.unwrap_or(0.0));
    Some(Ok((eng, line)))
}

/// perf-electric-v1 for an aircraft declared battery-electric (`propulsion = "electric"`, lot P17,
/// point 24.7); `None` otherwise. Reads `battery_energy` (J, published or air-battery-v1), the
/// speeds, endurance, ferry range and ceiling, and the `power_max` of a linked engine of
/// `kind = "electric"` when there is one. The store is a lithium-ion battery holding the energy (J).
/// Point 25.2: the cruise and full-power powers are recalibrated on the published ferry range
/// through the flight model, as perf-propeller-v1 (lot M15), the loiter row kept; a multirotor's
/// range is measured at 300 m (point 26.64), where it flies.
fn fit_electric(p: &Platform, t: &Table, engines: &BTreeMap<String, Table>) -> Option<Result<(Engine, Tank, String), String>> {
    if !crate::models::is_electric(t) { return None; }
    let motor = engine_links(t).into_iter().next().and_then(|(k, n)| engines.get(&k).filter(|e| s(e, "kind") == "electric").map(|e| (k, n, e)));
    let need = [("énergie de la batterie (battery_energy, J ; modèle air-battery-v1 : lancer dbs-compute)", val(t, "battery_energy")),
        ("vitesse maximale", val(t, "speed_max")), ("endurance", val(t, "endurance")), ("distance de convoyage", val(t, "range_ferry")), ("plafond", val(t, "ceiling"))];
    let missing: Vec<&str> = need.iter().filter(|(_, v)| v.is_none_or(|v| v <= 0.0)).map(|(n, _)| *n).collect();
    if !missing.is_empty() {
        let why = match crate::models::air_battery_refused(t) {
            Some(kg) => format!(" (l'endurance publiée demanderait {kg:.0} kg d'éléments : plus de la moitié de la masse au décollage, propulsion électrique douteuse)"),
            None => String::new(),
        };
        return Some(Err(format!("modèle électrique impossible, manque : {}{why}", missing.join(", "))));
    }
    let v = |i: usize| need[i].1.unwrap_or(0.0);
    let power = motor.as_ref().and_then(|(_, n, e)| val(e, "power_max").map(|p| p * f64::from(*n)));
    let (key, name) = motor.as_ref().map(|(k, _, e)| (k.clone(), s(e, "name").to_string())).unwrap_or_else(|| ("air-electric:motor".into(), "moteur électrique".into()));
    let i = crate::perf::ElecInputs { energy: v(0), v_max: v(1), endurance: v(2), ferry: v(3), ceiling: v(4), v_cruise: val(t, "speed_cruise"), power };
    let raw = crate::perf::electric(&key, &name, &i);
    // Ferry range of the flight model on the battery, no reserve (as `storm range`).
    let phys = PlatformPhysics { mass_empty: traced(t, "mass_empty"), load_factor: traced(t, "load_factor_max"), ..Default::default() };
    let multirotor = t.get("category").and_then(toml::Value::as_str).is_some_and(|c| crate::models::MULTIROTOR_CATEGORIES.contains(&c));
    let ferry = |eng: &Engine| {
        let mut probe = p.clone();
        probe.propulsion = Some(Traced::new(vec![eng.clone()], Source::Reconstructed { class: 'C', origin: crate::perf::ELECTRIC_MODEL.into() }, Confidence::Estimated));
        probe.fuel = Some(Traced::new(vec![Tank { kind: FuelKind::LithiumIon, capacity: i.energy }], Source::Default, Confidence::Estimated));
        // A multirotor flies its published distance low down (point 26.64): measured at 300 m, not
        // after a climb to the middle of its altitude band.
        storm_scenario::models::air_model_with(&probe, Some(&phys))
            .map(|m| if multirotor { storm_scenario::models::ferry_range(&m, 300.0, 0.0).0 } else { storm_scenario::models::best_range(&m, 0.0).1 })
    };
    let (eng, calib) = match crate::perf::calibrate_ferry(&raw, i.ferry, ferry) {
        Some((eng, before, k, after)) => (eng, format!(" ; distance du modèle de vol {:.0} km pour {:.0} km publiés : puissances de croisière et pleine puissance × {:.2}, soit {:.0} km ({:+.0} %){}",
            before / 1000.0, i.ferry / 1000.0, k, after / 1000.0, (after / i.ferry - 1.0) * 100.0,
            if (after / i.ferry - 1.0).abs() > 0.1 { " ; écart restant au-delà de 10 % : la croisière publiée est proche de la vitesse d'attente et l'endurance publiée borne la distance" } else { "" })),
        None => (raw, " ; distance du modèle de vol non calculable, pas de recalage".to_string()),
    };
    let line = format!("modèle électrique ({}) : batterie {:.0} Wh, croisière {:.0} km/h, puissance électrique {:.0} W (attente) à {:.0} W (pleine puissance), poussée {:.1} N{}{calib}",
        crate::perf::ELECTRIC_MODEL, i.energy / 3600.0, eng.performance[1].speed * 3.6, eng.performance[0].consumption, eng.performance[2].consumption,
        eng.thrust_military.unwrap_or(0.0), if power.is_some() { " (puissance du moteur publiée)" } else { "" });
    Some(Ok((eng, Tank { kind: FuelKind::LithiumIon, capacity: i.energy }, line)))
}

/// perf-rotorcraft-v1 for a helicopter whose first engine is a turboshaft; `None` otherwise.
fn fit_rotorcraft(t: &Table, engines: &BTreeMap<String, Table>) -> Option<Result<(Engine, String), String>> {
    let (ekey, count) = engine_links(t).into_iter().next()?;
    let e = engines.get(&ekey)?;
    if s(e, "kind") != "turboshaft" { return None; }
    let mass = first(t, &["mass_normal", "mass_max"]).map(|x| x.value);
    let need = [("puissance", val(e, "power_max").map(|p| p * f64::from(count))), ("masse", mass), ("diamètre du rotor", val(t, "rotor_diameter")),
        ("carburant interne", val(t, "fuel_internal")), ("vitesse maximale", val(t, "speed_max")), ("plafond", val(t, "ceiling"))];
    let missing: Vec<&str> = need.iter().filter(|(_, v)| v.is_none_or(|v| v <= 0.0)).map(|(n, _)| *n).collect();
    if !missing.is_empty() { return Some(Err(format!("modèle hélicoptère impossible, manque : {}", missing.join(", ")))); }
    let v = |i: usize| need[i].1.unwrap_or(0.0);
    let coaxial = t.get("rotor_layout").and_then(Value::as_str) == Some("coaxial");
    let i = crate::perf::RotorInputs { power: v(0), mass: v(1), rotor_diameter: v(2), coaxial, fuel: v(3), v_max: v(4),
        v_cruise: val(t, "speed_cruise"), range: val(t, "range_internal").or(val(t, "range_ferry")), ceiling: v(5) };
    let (f, _) = crate::perf::rotor_rows(&i);
    let eng = crate::perf::rotorcraft(&ekey, s(e, "name"), count, &i);
    let line = format!("modèle hélicoptère ({}) : plaque équivalente {:.1} m², puissance minimale à {:.0} km/h, croisière {:.0} km/h, débits {:.3} à {:.3} kg/s{}",
        crate::perf::ROTOR_MODEL, f, eng.performance[0].speed * 3.6, eng.performance[1].speed * 3.6, eng.performance[0].consumption, eng.performance[2].consumption,
        if i.range.is_some() { "" } else { " (pas de distance publiée : 0,3 kg/kWh)" });
    Some(Ok((eng, line)))
}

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
    let phys = PlatformPhysics { mass_empty: traced(t, "mass_empty"), load_factor: traced(t, "load_factor_max"), ..Default::default() };
    let m = storm_scenario::models::air_model_with(&probe, Some(&phys)).ok_or("modèle de vol non ajustable")?;
    let (alt, range, _) = storm_scenario::models::best_range(&m, 0.0);
    Ok(Fitted { ekey, ename, count, inputs, range, alt, published: val(t, "range_internal_altitude").filter(|r| *r > 0.0), ferry: val(t, "range_ferry") })
}

/// sea-perf-v1: propulsion and stores of a ship or submarine from published values (lot P10.3).
/// Power follows the cube of speed (admiralty law), anchored on the installed power at top
/// speed; the store is what the published range at its speed burns. The specific consumption
/// only sets the scale of the fuel figures: endurance at the published speed does not depend
/// on it. Submarines: battery plant from the propulsion motor and the submerged range; diesel
/// plant for the surface and the snorkel (assumed depth 10 m) from the snorkel range.
pub const SEA_MODEL: &str = "sea-perf-v1";
const MARINE_SFC: f64 = 0.2 / 3.6e6; // kg/J (0.2 kg/kWh, scale only)
const SNORKEL_DEPTH: f64 = 10.0;

fn sea_propulsion(t: &Table, submarine: bool) -> Result<(Vec<Engine>, Vec<Tank>, String), String> {
    let row = |lo: f64, hi: f64, throttle: Throttle, speed: f64, c: f64| Performance { alt_min: lo, alt_max: hi, throttle, speed, consumption: c };
    let eng = |key: &str, name: &str, kind: EngineKind, rows: Vec<Performance>| Engine { key: key.into(), name: name.into(), kind, count: 1,
        thrust_military: None, thrust_afterburner: None, sfc_military: None, sfc_afterburner: None, performance: rows };
    // Lot P17 (point 24.8): an unmanned underwater vehicle has its own battery plant.
    if submarine && t.get("category").and_then(Value::as_str) == Some(crate::models::UUV_CATEGORY) { return uuv_propulsion(t); }
    // Lot P10.103 ter: an unmanned boat that publishes no power (Magura V5) takes a reference power
    // of 1 MW at top speed. The power only scales the fuel figures: speeds and endurance at the
    // published speed do not depend on it.
    let unmanned = t.get("category").and_then(Value::as_str) == Some("unmanned-surface-vessel");
    let power = match val(t, "power") { Some(p) => p, None if unmanned && !submarine => 1.0e6, None => return Err("puissance installée".into()) };
    let nuclear = t.get("category").and_then(Value::as_str) == Some("ssn")
        || t.get("propulsion").and_then(|q| q.get("value")).and_then(Value::as_str) == Some("nuclear");
    if !submarine && nuclear {
        // Lot P10.123 bis: nuclear surface ship (Charles de Gaulle): reactor plant, unlimited store.
        let vmax = val(t, "speed_max").ok_or("vitesse maximale")?;
        let p = |v: f64| power * storm_core::math::pow(v / vmax, 3.0);
        let rows = vec![row(0.0, 0.0, Throttle::Loiter, 0.25 * vmax, p(0.25 * vmax)), row(0.0, 0.0, Throttle::Cruise, 0.6 * vmax, p(0.6 * vmax)),
            row(0.0, 0.0, Throttle::Full, 0.8 * vmax, p(0.8 * vmax)), row(0.0, 0.0, Throttle::Flank, vmax, p(vmax))];
        let line = format!("réacteurs nucléaires, {:.0} kW à {:.1} nœuds, endurance illimitée", power / 1000.0, vmax / 0.514_444);
        return Ok((vec![eng("sea-perf:reactor", "propulsion nucléaire", EngineKind::Nuclear, rows)], vec![], line));
    }
    if !submarine {
        let vmax = val(t, "speed_max").ok_or("vitesse maximale")?;
        let (r, vr) = (val(t, "range_cruise").ok_or("distance franchissable")?, val(t, "range_cruise_speed").ok_or("vitesse de la distance franchissable")?);
        let p = |v: f64| power * storm_core::math::pow(v / vmax, 3.0);
        let flow = |v: f64| MARINE_SFC * p(v);
        let fuel = flow(vr) * r / vr;
        let rows = vec![row(0.0, 0.0, Throttle::Loiter, 0.5 * vr, flow(0.5 * vr)), row(0.0, 0.0, Throttle::Cruise, vr, flow(vr)),
            row(0.0, 0.0, Throttle::Full, 0.5 * (vr + vmax), flow(0.5 * (vr + vmax))), row(0.0, 0.0, Throttle::Flank, vmax, flow(vmax))];
        let line = format!("{:.0} kW à {:.1} nœuds, {:.0} milles à {:.1} nœuds", power / 1000.0, vmax / 0.514_444, r / 1852.0, vr / 0.514_444);
        return Ok((vec![eng("sea-perf:plant", "propulsion", EngineKind::Diesel, rows)], vec![Tank { kind: FuelKind::Diesel, capacity: fuel }], line));
    }
    let vb = val(t, "speed_max_submerged").ok_or("vitesse maximale en plongée")?;
    // Lot P10.123: a nuclear submarine (category ssn) has one reactor plant with unlimited
    // endurance at every depth; power still follows the cube of speed (scale only).
    if nuclear {
        let depth = val(t, "depth_operational").or(val(t, "depth_max")).unwrap_or(240.0);
        let p = |v: f64| power * storm_core::math::pow(v / vb, 3.0);
        let vc = 0.5 * vb;
        let rows = vec![row(-depth, 0.0, Throttle::Loiter, 0.25 * vb, p(0.25 * vb)), row(-depth, 0.0, Throttle::Cruise, vc, p(vc)),
            row(-depth, 0.0, Throttle::Full, 0.75 * vb, p(0.75 * vb)), row(-depth, 0.0, Throttle::Flank, vb, p(vb))];
        let line = format!("réacteur nucléaire, {:.0} kW à {:.1} nœuds en plongée, endurance illimitée", power / 1000.0, vb / 0.514_444);
        return Ok((vec![eng("sea-perf:reactor", "propulsion nucléaire", EngineKind::Nuclear, rows)], vec![], line));
    }
    let p = |v: f64| power * storm_core::math::pow(v / vb, 3.0);
    let depth = val(t, "depth_operational").or(val(t, "depth_max")).unwrap_or(240.0);
    // Registry 27.9: an air-independent plant (aip-reserve-v1); its boat's published submerged
    // range is then the AIP one, and the battery is sized on `range_battery`.
    let aip = aip_plant(t, power, vb, depth)?;
    let (rs, vs) = match &aip {
        Some(_) => (val(t, "range_battery").ok_or("distance sur batterie (range_battery) d'un sous-marin anaérobie")?, val(t, "range_battery_speed").unwrap_or(1.54)),
        None => (val(t, "range_battery").or(val(t, "range_submerged")).ok_or("distance en plongée")?,
                 if t.contains_key("range_battery") { val(t, "range_battery_speed") } else { val(t, "range_submerged_speed") }.unwrap_or(1.54)),
    };
    let battery = p(vs) * rs / vs;
    let brows = vec![row(-depth, 0.0, Throttle::Loiter, vs, p(vs)), row(-depth, 0.0, Throttle::Cruise, 2.0 * vs, p(2.0 * vs)),
        row(-depth, 0.0, Throttle::Full, 0.5 * (2.0 * vs + vb), p(0.5 * (2.0 * vs + vb))), row(-depth, 0.0, Throttle::Flank, vb, p(vb))];
    let (rn, vn) = (val(t, "range_snorkel").ok_or("distance au schnorchel")?, first(t, &["range_snorkel_speed", "speed_snorkel"]).map(|x| x.value).ok_or("vitesse au schnorchel")?);
    let vsurf = val(t, "speed_max_surfaced").unwrap_or(vn);
    let flow = |v: f64| MARINE_SFC * p(v);
    let fuel = flow(vn) * rn / vn;
    let drows = vec![row(-SNORKEL_DEPTH, 0.0, Throttle::Cruise, vn, flow(vn)), row(-SNORKEL_DEPTH, 0.0, Throttle::Full, vsurf.max(vn * 1.01), flow(vsurf.max(vn * 1.01)))];
    let mut line = format!("batterie {:.0} MJ ({:.0} milles à {:.1} nœuds), gazole {:.0} kg ({:.0} milles à {:.1} nœuds)", battery / 1e6, rs / 1852.0, vs / 0.514_444, fuel, rn / 1852.0, vn / 0.514_444);
    let mut engines = vec![eng("sea-perf:battery", "propulsion électrique", EngineKind::Electric, brows), eng("sea-perf:diesel", "diesels", EngineKind::Diesel, drows)];
    let mut tanks = vec![Tank { kind: FuelKind::Battery, capacity: battery }, Tank { kind: FuelKind::Diesel, capacity: fuel }];
    if let Some((e, tank, l)) = aip {
        engines.push(e);
        tanks.push(tank);
        line.push_str(&format!(", {l}"));
    }
    Ok((engines, tanks, line))
}

/// aip-reserve-v1 (registry 27.9): air-independent plant of a conventional submarine, read from
/// `aip_type`, `aip_speed` (published patrol speed on the plant), `aip_energy` (store, J, computed
/// by `dbs-compute`) and, when published, `aip_power`. Power follows the cube of speed as the other
/// plants (sea-perf-v1); the plant's top speed is where that power meets the published AIP power
/// (never below the patrol speed nor above the top submerged speed), else the patrol speed. Rows:
/// half the patrol speed, the patrol speed, the top speed; one store burnt as the power drawn, so
/// the published endurance is kept at the published speed. `None` for a boat without AIP data.
fn aip_plant(t: &Table, power: f64, vb: f64, depth: f64) -> Result<Option<(Engine, Tank, String)>, String> {
    let kind = t.get("aip_type").and_then(|q| q.get("value")).and_then(Value::as_str);
    let (Some(kind), Some(va)) = (kind, val(t, "aip_speed")) else {
        return if kind.is_some() { Err("vitesse sous propulsion anaérobie (aip_speed)".into()) } else { Ok(None) };
    };
    let energy = val(t, "aip_energy").ok_or("réserve anaérobie (aip_energy, modèle aip-reserve-v1 : lancer dbs-compute)")?;
    if va <= 0.0 || energy <= 0.0 || vb <= 0.0 { return Err("propulsion anaérobie : vitesse ou réserve nulle".into()); }
    let p = |v: f64| power * storm_core::math::pow(v / vb, 3.0);
    let top = val(t, "aip_power").filter(|w| *w > 0.0).map(|w| (vb * storm_core::math::pow(w / power, 1.0 / 3.0)).clamp(va, vb)).unwrap_or(va);
    let row = |throttle: Throttle, v: f64| Performance { alt_min: -depth, alt_max: 0.0, throttle, speed: v, consumption: p(v) };
    let mut rows = vec![row(Throttle::Loiter, 0.5 * va), row(Throttle::Cruise, va)];
    if top > va * 1.01 { rows.push(row(Throttle::Full, top)); }
    let name = match kind {
        "stirling" => "propulsion anaérobie (moteurs Stirling)",
        "fuel-cell" => "propulsion anaérobie (piles à combustible)",
        "reformer-fuel-cell" => "propulsion anaérobie (reformeur et pile à combustible)",
        "mesma" => "propulsion anaérobie (turbine à vapeur MESMA)",
        _ => "propulsion anaérobie",
    };
    let engine = Engine { key: format!("sea-perf:aip:{kind}"), name: name.into(), kind: EngineKind::AirIndependent, count: 1,
        thrust_military: None, thrust_afterburner: None, sfc_military: None, sfc_afterburner: None, performance: rows };
    let days = energy / p(va) / 86_400.0;
    let line = format!("AIP {kind} {:.1} MWh ({:.0} jours à {:.1} nœuds, {:.0} kW ; vitesse maximale sous AIP {:.1} nœuds)",
        energy / 3.6e9, days, va / 0.514_444, p(va) / 1000.0, top / 0.514_444);
    Ok(Some((engine, Tank { kind: FuelKind::AirIndependent, capacity: energy }, line)))
}

/// uuv-battery-v1 (lot P17, point 24.8): battery plant of an unmanned underwater vehicle from
/// `storm_core::uuv`, on the battery energy (published, or computed by `dbs-compute`) and the
/// published run. Rows: tenths of the top speed, the economical and the reference speeds; one
/// lithium-ion store whose capacity carries the Peukert term of the naval model.
fn uuv_propulsion(t: &Table) -> Result<(Vec<Engine>, Vec<Tank>, String), String> {
    use storm_core::uuv::{UuvInputs, UuvPlant};
    let energy = val(t, "battery_energy").ok_or("énergie de la batterie (battery_energy, modèle uuv-battery-v1 : lancer dbs-compute)")?;
    let i = UuvInputs { diameter: val(t, "beam").ok_or("diamètre (beam)")?, v_max: val(t, "speed_max_submerged").ok_or("vitesse maximale en plongée")?,
        range: val(t, "range_submerged"), endurance: val(t, "endurance"), speed: val(t, "range_submerged_speed"), energy: Some(energy) };
    let p = UuvPlant::fit(&i).map_err(|e| format!("modèle uuv-battery-v1 impossible ({e:?})"))?;
    let depth = val(t, "depth_operational").or(val(t, "depth_max")).unwrap_or(100.0);
    let (eco, vref) = (p.v_eco(), p.v_ref);
    let rows = p.speeds().into_iter().map(|v| {
        let throttle = if v <= eco { Throttle::Loiter } else if v <= vref { Throttle::Cruise } else if v < p.v_max { Throttle::Full } else { Throttle::Flank };
        Performance { alt_min: -depth, alt_max: 0.0, throttle, speed: v, consumption: p.power(v) }
    }).collect();
    let engine = Engine { key: "uuv:battery".into(), name: "propulsion électrique (batterie)".into(), kind: EngineKind::Electric, count: 1,
        thrust_military: None, thrust_afterburner: None, sfc_military: None, sfc_afterburner: None, performance: rows };
    let kn = |v: f64| v / 0.514_444;
    let line = format!("batterie {:.2} kWh ({}), {:.0} W à {:.1} nœuds dont {:.0} W de servitude, vitesse économique {:.1} nœuds ({:.0} km), {:.0} km à {:.1} nœuds",
        p.energy / 3.6e6, crate::models::MODELS[60].id, p.power(vref), kn(vref), p.hotel, kn(eco), p.range_at(eco) / 1000.0, p.range_at(p.v_max) / 1000.0, kn(p.v_max));
    Ok((vec![engine], vec![Tank { kind: FuelKind::LithiumIon, capacity: p.naval_capacity() }], line))
}

/// Signatures of the reconstructed base: visual detection by Johnson's criterion (recognition at
/// a quarter of that range), radiated noise from Ross's spectrum level at 1 kHz with the −20 log f
/// slope (VLF 200 Hz, LF 3 kHz, MF 7.5 kHz, HF 20 kHz), same on every aspect.
fn signatures(t: &Table) -> Option<Signatures> {
    let all = |v: f64| Aspects { front: v, side: v, rear: v, top: v };
    let vis = val(t, "visual_range");
    let noise = val(t, "noise_spectrum_1khz").map(|n| {
        let at = |f: f64| n - 20.0 * storm_core::math::log10(f / 1000.0);
        [all(at(200.0)), all(at(3000.0)), all(at(7500.0)), all(at(20_000.0))]
    });
    // Active sonar: the engine reads an area (m2), 10 log10 of which is the target strength.
    let sonar = val(t, "target_strength").map(|ts| all(storm_core::math::pow(10.0, ts / 10.0)));
    if vis.is_none() && noise.is_none() && sonar.is_none() { return None; }
    Some(Signatures { visual_detection: vis.map(all), visual_classification: vis.map(|v| all(v / 4.0)), noise, sonar_active: sonar, ..Default::default() })
}

/// ir-thrust-v1: infrared reference ranges of an aircraft from its total military thrust. The
/// engine reads, by aspect, the range at which a reference sensor detects the target (an
/// infrared seeker reaches its published range against a target of SEEKER_REF_IR). Rear: a
/// typical fighter (geometric mean of the military thrust of the storm-dbs fighters) is set at
/// SEEKER_REF_IR; the radiant intensity of the hot parts and plume grows as the thrust and the
/// range of a point source as the square root of the intensity, so R = SEEKER_REF_IR x
/// sqrt(T / T_ref). Front: 50 / 90 of the rear range, the published front / rear detection ranges
/// of a subsonic fighter by the PIRATE IRST (Wikipedia, Infrared search and track). Side and top:
/// the rear value (the plume is seen whole). Classification: 65 % of detection, the share
/// manufacturers give for identification (same source). Version 1: military power, no
/// afterburner, no speed or altitude effect.
pub const IR_MODEL: &str = "ir-thrust-v1";
const IR_FRONT_SHARE: f64 = 50.0 / 90.0;
const IR_CLASS_SHARE: f64 = 0.65;
fn ir_signatures(platforms: &mut [Platform], other_engines: &BTreeSet<String>, turboprops: &BTreeMap<String, f64>) -> Vec<String> {
    let thrust = |p: &Platform| p.propulsion.as_ref().and_then(|e| e.value.first()).and_then(|e| e.thrust_military).filter(|t| *t > 0.0);
    let fighters: Vec<f64> = platforms.iter().filter(|p| p.domain == Domain::Air && p.class == "fighter").filter_map(thrust).collect();
    if fighters.is_empty() { return Vec::new(); }
    let t_ref = storm_core::math::exp(fighters.iter().map(|t| storm_core::math::ln(*t)).sum::<f64>() / fighters.len() as f64);
    let r0 = storm_core::engine::weapons::SEEKER_REF_IR;
    let mut lines = vec![format!("Poussée de référence (moyenne géométrique de {} chasseurs) : {:.1} kN, portée arrière {:.0} km.", fighters.len(), t_ref / 1000.0, r0 / 1000.0)];
    for p in platforms.iter_mut().filter(|p| p.domain == Domain::Air && !ir_propeller_target(p, other_engines) && !turboprops.contains_key(&p.key)) {
        let Some(t) = thrust(p) else { continue };
        let rear = r0 * storm_core::math::sqrt(t / t_ref);
        let front = rear * IR_FRONT_SHARE;
        let det = Aspects { front, side: rear, rear, top: rear };
        let cls = Aspects { front: front * IR_CLASS_SHARE, side: rear * IR_CLASS_SHARE, rear: rear * IR_CLASS_SHARE, top: rear * IR_CLASS_SHARE };
        let mut sg = p.signatures.as_ref().map(|s| s.value.clone()).unwrap_or_default();
        sg.ir_detection = Some(det);
        sg.ir_classification = Some(cls);
        let origin = p.signatures.as_ref().map(|s| match &s.source { Source::Reconstructed { origin, .. } => format!("{origin}, {IR_MODEL}"), _ => IR_MODEL.to_string() }).unwrap_or_else(|| IR_MODEL.to_string());
        p.signatures = Some(Traced::new(sg, Source::Reconstructed { class: 'C', origin }, Confidence::Estimated));
        lines.push(format!("- **{}** : poussée {:.1} kN, détection infrarouge {:.1} km de face, {:.1} km de l'arrière.", p.name, t / 1000.0, front / 1000.0, rear / 1000.0));
    }
    lines
}

/// ir-propeller-v1 (lot P17, point 24.9): infrared reference ranges of a propeller drone (piston
/// or battery-electric engine, or none declared), in place of ir-thrust-v1 whose notional
/// propeller thrust says nothing of the heat. Two terms, the larger kept on each aspect:
/// - heat: the radiant intensity grows as the heat rejected in the infrared band, the range as its
///   square root, against a typical fighter at military power set at SEEKER_REF_IR from the rear
///   (geometric mean over the storm-dbs fighters of military thrust x specific consumption x
///   43 MJ/kg, its fuel power, all of it leaving in the plume): R = SEEKER_REF_IR x sqrt(Q / Q_ref).
///   Piston: Q = 0.35 x fuel power of the cruise row (a third of the fuel power leaves in the
///   exhaust, the usual energy balance of a piston engine; exhaust gas taken as hot as the jet's).
///   Battery-electric: Q = 0.19 x electrical power of the cruise row (losses of the motor,
///   controller and battery, 1 − 0.85 x 0.95) x F(330 K) / F(900 K) = 0.066, F the share of the
///   blackbody emission between 3 and 5 um (Planck), motor and battery at 330 K against an exhaust
///   at 900 K. Aspects as ir-thrust-v1 (front 50/90 of the rear), classification 65 %.
/// - airframe: a thermal imager sees the airframe against the cold sky as the eye sees it against
///   the bright one: the visual reference ranges (visual-johnson-v1), the sensor's magnification
///   being applied by the engine; classification a quarter of detection, as for the eye.
///
/// Lot M17 (point 24.36): the stored ranges are the heat term alone, what an infrared seeker
/// locks on (engine and exhaust); the airframe term is applied by the engine to thermal imagers
/// only (`storm_core::engine::sense::optical`, every aircraft), so that a man-portable missile
/// no longer locks on a cold airframe. A drone whose engine or flows are not in the base keeps
/// the airframe as its stored range (hypothesis H: its heat is unknown, the airframe stands in
/// for it rather than leaving the engine's 7 / 14 km default).
///
/// Version 1: cruise power only (no throttle effect), no solar heating, no plume shape.
pub const IR_PROP_MODEL: &str = "ir-propeller-v1";
/// Drone categories of ir-propeller-v1.
const IR_DRONE_CATEGORIES: [&str; 7] = ["male-drone", "tactical-drone", "interceptor-drone", "multirotor-interceptor-drone", "decoy-drone", "multirotor-bomber", "fpv-drone"];
/// Lower heating value of aviation fuels (J/kg), share of the fuel power in a piston exhaust,
/// share of the electrical power lost as heat, Planck band ratio F(330 K) / F(900 K) over 3-5 um.
const FUEL_LHV: f64 = 43.0e6;
const PISTON_EXHAUST_SHARE: f64 = 0.35;
const ELECTRIC_LOSS_SHARE: f64 = 1.0 - 0.85 * 0.95;
const ELECTRIC_TEMP: f64 = 330.0;
const EXHAUST_TEMP: f64 = 900.0;

/// Share of the blackbody emission at `temp` (K) between 3 and 5 um, up to a constant factor
/// (Simpson's rule on Planck's law, divided by T^4).
fn mwir_share(temp: f64) -> f64 {
    let c2 = 1.438_777e-2; // m K
    let (a, b, n) = (3.0e-6, 5.0e-6, 400usize);
    let h = (b - a) / n as f64;
    let mut sum = 0.0;
    for i in 0..=n {
        let l = a + i as f64 * h;
        let w = if i == 0 || i == n { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 };
        sum += w / (storm_core::math::pow(l, 5.0) * (storm_core::math::exp(c2 / (l * temp)) - 1.0));
    }
    sum * h / 3.0 / storm_core::math::pow(temp, 4.0)
}

/// The aircraft ir-propeller-v1 describes: a drone whose engine is a piston engine, a battery
/// motor, or none in the base. `other_engines`: the aircraft whose first declared engine is of
/// another kind (jet, turboprop), even when no performance table could be fitted for it.
fn ir_propeller_target(p: &Platform, other_engines: &BTreeSet<String>) -> bool {
    p.domain == Domain::Air && IR_DRONE_CATEGORIES.contains(&p.class.as_str()) && !other_engines.contains(&p.key)
        && p.propulsion.as_ref().and_then(|e| e.value.first()).is_none_or(|e| matches!(e.kind, EngineKind::Piston | EngineKind::Gasoline | EngineKind::Electric))
}

fn ir_propeller(platforms: &mut [Platform], other_engines: &BTreeSet<String>) -> Vec<String> {
    let (q_ref, n_ref) = fighter_heat_ref(platforms);
    let r0 = storm_core::engine::weapons::SEEKER_REF_IR;
    let band = mwir_share(ELECTRIC_TEMP) / mwir_share(EXHAUST_TEMP);
    let mut lines = vec![format!("Puissance de référence (moyenne géométrique de {} chasseurs, poussée militaire × consommation spécifique × 43 MJ/kg) : {} ; rapport de bande F(330 K) / F(900 K) = {band:.3}.",
        n_ref, q_ref.map(|q| format!("{:.1} MW", q / 1e6)).unwrap_or_else(|| "aucune".into()))];
    for p in platforms.iter_mut().filter(|p| ir_propeller_target(p, other_engines)) {
        let engine = p.propulsion.as_ref().and_then(|e| e.value.first());
        let cruise = engine.and_then(|e| e.performance.get(1).or(e.performance.first())).map(|r| r.consumption);
        let heat = match (engine.map(|e| e.kind), cruise) {
            (Some(EngineKind::Electric), Some(w)) => Some((ELECTRIC_LOSS_SHARE * w * band, "électrique")),
            (Some(_), Some(f)) => Some((PISTON_EXHAUST_SHARE * FUEL_LHV * f, "piston")),
            _ => None,
        };
        let rear = match (heat, q_ref) { (Some((q, _)), Some(qr)) => r0 * storm_core::math::sqrt(q / qr), _ => 0.0 };
        let visual = p.signatures.as_ref().and_then(|s| s.value.visual_detection.as_ref()).map(|a| a.front).unwrap_or(0.0);
        // Lot M17 (point 24.36): heat alone; the airframe only where the heat is unknown.
        let body = if rear > 0.0 { 0.0 } else { visual };
        if rear <= 0.0 && body <= 0.0 { continue; }
        let front = rear * IR_FRONT_SHARE;
        let det = Aspects { front: front.max(body), side: rear.max(body), rear: rear.max(body), top: rear.max(body) };
        let c = |x: f64| (x * IR_CLASS_SHARE).max(body / 4.0);
        let cls = Aspects { front: c(front), side: c(rear), rear: c(rear), top: c(rear) };
        let mut sg = p.signatures.as_ref().map(|s| s.value.clone()).unwrap_or_default();
        sg.ir_detection = Some(det);
        sg.ir_classification = Some(cls);
        let origin = p.signatures.as_ref().map(|s| match &s.source { Source::Reconstructed { origin, .. } => format!("{origin}, {IR_PROP_MODEL}"), _ => IR_PROP_MODEL.to_string() }).unwrap_or_else(|| IR_PROP_MODEL.to_string());
        p.signatures = Some(Traced::new(sg, Source::Reconstructed { class: 'C', origin }, Confidence::Estimated));
        let what = match heat { Some((q, k)) => format!("{k}, chaleur dans la bande {q:.0} W, {:.2} km de l'arrière par la chaleur", rear / 1000.0), None => "pas de moteur dans la base, cellule retenue".into() };
        lines.push(format!("- **{}** : {what} ; cellule {:.2} km (caméras thermiques seulement, appliquée par le moteur) ; autodirecteur : détection {:.2} km de face, {:.2} km de l'arrière.", p.name, visual / 1000.0, det.front / 1000.0, det.rear / 1000.0));
    }
    lines
}

/// Geometric mean over the storm-dbs fighters of the fuel power at military thrust (W): military
/// thrust x specific consumption x 43 MJ/kg, the reference heat of ir-propeller-v1 and
/// ir-turboprop-v1 (a typical fighter at military power is seen at SEEKER_REF_IR from the rear).
fn fighter_heat_ref(platforms: &[Platform]) -> (Option<f64>, usize) {
    let q_fighter = |p: &Platform| p.propulsion.as_ref().and_then(|e| e.value.first()).and_then(|e| Some(e.thrust_military? * e.sfc_military? * FUEL_LHV)).filter(|q| *q > 0.0);
    let qs: Vec<f64> = platforms.iter().filter(|p| p.domain == Domain::Air && p.class == "fighter").filter_map(q_fighter).collect();
    ((!qs.is_empty()).then(|| storm_core::math::exp(qs.iter().map(|q| storm_core::math::ln(*q)).sum::<f64>() / qs.len() as f64)), qs.len())
}

/// ir-turboprop-v1 (lot M17, point 24.36): infrared reference ranges of a turboprop aircraft (C-130,
/// A400M, MQ-9…), in place of ir-thrust-v1 whose notional propeller thrust (0.7 x shaft power /
/// top speed, perf-propeller-v1) says nothing of the heat. As the heat term of ir-propeller-v1:
/// R = SEEKER_REF_IR x sqrt(Q / Q_ref) from the rear, Q_ref the fuel power of a typical fighter at
/// military power, all of it in the plume (`fighter_heat_ref`), and
///   Q = P x n x (1 − η) / η x s,
/// P the published maximum shaft power of the engine (class P), n the number of engines,
/// η = TURBOPROP_EFFICIENCY the thermal efficiency, from published brake specific fuel consumptions:
/// 263 to 303 g/kWh for the PW100 family (PW150 to PW118; Wikipedia, Pratt & Whitney Canada PW100,
/// consulted 05/12/2026), 328 g/kWh for the T56-A-14 (0.54 lb/(hp h), Purdue University AAE
/// propulsion data, T56, consulted 05/12/2026); η = 3.6 MJ/kWh / (BSFC x 43 MJ/kg) = 0.32 to 0.26,
/// 0.28 kept. s = TURBOPROP_EXHAUST_SHARE: share of the rejected heat leaving in the exhaust
/// (hypothesis H: 0.9, the rest in the oil cooler, bleed air and casing). Exhaust gas taken as hot
/// as the jet's, as for the piston engine of ir-propeller-v1 (hypothesis H: a turboprop exhaust
/// cooler than the 900 K of that model would shorten the range by the square root of the band
/// ratio, about 0.9 at 800 K). Aspects as ir-thrust-v1 (front 50/90 of the rear), classification
/// 65 %. The airframe of every aircraft is added by the engine for thermal imagers only (point
/// 24.36). Version 1: maximum power (the reference of the aircraft infrared model of the engine,
/// which scales it with the power setting), no propeller mixing of the plume.
///
/// Lot M18 (point 24.36 ter): turboshaft helicopters with a published maximum shaft power take the
/// same model (they fell back on the engine's default ranges, 7 / 14 / 7 / 18 km, longer than a
/// C-130's): a turboshaft is the same gas generator and free turbine as a turboprop, its exhaust
/// carrying the heat its shaft does not (hypothesis H: same thermal efficiency, 0.28, and exhaust
/// share, 0.9). No rotor downwash mixing of the plume.
///
/// Lot N4 (point 26.6, decision of P of 09/12/2026): a helicopter whose infrared exhaust suppressor
/// is published or, by analogy, estimated (storm-dbs `ir_suppressor`, a traced text of class P or E, see `ir_suppressor`)
/// rejects half the heat in its exhaust, IR_SUPPRESSOR_FACTOR = 0.5 (hypothesis H: no admitted
/// source gives the reduction a suppressor brings; the range falls by 1 / sqrt(2), about 29 %).
pub const IR_TURBOPROP_MODEL: &str = "ir-turboprop-v1";
/// Share of the exhaust heat left by an infrared exhaust suppressor (ir-turboprop-v1,
/// lot N4, point 26.6; hypothesis H decided by P on 09/12/2026).
pub const IR_SUPPRESSOR_FACTOR: f64 = 0.5;

/// Whether a platform of storm-dbs declares an infrared exhaust suppressor: `[ir_suppressor]`, a
/// traced text (`value = "fitted"`) of class P (source cited) or E (analogy), lot N4.
pub fn ir_suppressor(t: &Table) -> bool {
    t.get("ir_suppressor").and_then(Value::as_table).is_some_and(|q| matches!(q.get("class").and_then(Value::as_str), Some("P" | "E"))
        && q.get("value").and_then(Value::as_str).is_some_and(|v| v != "none"))
}
/// Thermal efficiency of a turboprop and share of its rejected heat in the exhaust (ir-turboprop-v1).
pub const TURBOPROP_EFFICIENCY: f64 = 0.28;
pub const TURBOPROP_EXHAUST_SHARE: f64 = 0.9;

/// Whether an engine kind of storm-dbs takes ir-turboprop-v1 (with its published shaft power):
/// turboprop (lot M17) and turboshaft (lot M18, point 24.36 ter).
pub fn ir_shaft_engine(kind: &str) -> bool { matches!(kind, "turboprop" | "turboshaft") }

/// Heat (W) a turboprop installation rejects in its exhaust at maximum shaft power `shaft` (W, all
/// engines), ir-turboprop-v1.
pub fn turboprop_exhaust_heat(shaft: f64) -> f64 {
    shaft * (1.0 - TURBOPROP_EFFICIENCY) / TURBOPROP_EFFICIENCY * TURBOPROP_EXHAUST_SHARE
}

/// ir-turboprop-v1 for the aircraft of `turboprops` (key -> published shaft power of all engines, W);
/// those of `suppressed` carry an infrared exhaust suppressor (lot N4).
fn ir_turboprop(platforms: &mut [Platform], turboprops: &BTreeMap<String, f64>, suppressed: &BTreeSet<String>) -> Vec<String> {
    let (q_ref, n) = fighter_heat_ref(platforms);
    let Some(q_ref) = q_ref else { return Vec::new() };
    let r0 = storm_core::engine::weapons::SEEKER_REF_IR;
    let mut lines = vec![format!("Puissance de référence (moyenne géométrique de {n} chasseurs) : {:.1} MW ; rendement thermique {TURBOPROP_EFFICIENCY}, part de l'échappement {TURBOPROP_EXHAUST_SHARE} : chaleur à l'échappement = {:.2} × puissance sur l'arbre.",
        q_ref / 1e6, turboprop_exhaust_heat(1.0))];
    for p in platforms.iter_mut().filter(|p| p.domain == Domain::Air) {
        let Some(&shaft) = turboprops.get(&p.key) else { continue };
        let sup = suppressed.contains(&p.key);
        let q = turboprop_exhaust_heat(shaft) * if sup { IR_SUPPRESSOR_FACTOR } else { 1.0 };
        let rear = r0 * storm_core::math::sqrt(q / q_ref);
        let front = rear * IR_FRONT_SHARE;
        let mut sg = p.signatures.as_ref().map(|s| s.value.clone()).unwrap_or_default();
        sg.ir_detection = Some(Aspects { front, side: rear, rear, top: rear });
        sg.ir_classification = Some(Aspects { front: front * IR_CLASS_SHARE, side: rear * IR_CLASS_SHARE, rear: rear * IR_CLASS_SHARE, top: rear * IR_CLASS_SHARE });
        let origin = p.signatures.as_ref().map(|s| match &s.source { Source::Reconstructed { origin, .. } => format!("{origin}, {IR_TURBOPROP_MODEL}"), _ => IR_TURBOPROP_MODEL.to_string() }).unwrap_or_else(|| IR_TURBOPROP_MODEL.to_string());
        p.signatures = Some(Traced::new(sg, Source::Reconstructed { class: 'C', origin }, Confidence::Estimated));
        lines.push(format!("- **{}** : puissance sur l'arbre {:.0} kW, chaleur à l'échappement {:.1} MW{}, détection infrarouge {:.1} km de face, {:.1} km de l'arrière.", p.name, shaft / 1000.0, q / 1e6,
            if sup { format!(" (réducteur infrarouge : × {IR_SUPPRESSOR_FACTOR})") } else { String::new() }, front / 1000.0, rear / 1000.0));
    }
    lines
}

/// staying-power-beall-v1: explosive (kg TNT) that puts a ship out of action, Beall's fit on
/// historical damage (NPS thesis, 1990, as reproduced by Hatzopoulos, NPS 1990):
/// SP = 0.070 × D^(1/3) thousand-pound-bomb equivalents (one = 660 lb, 299.4 kg, of TNT), D the
/// full-load displacement in tonnes (submerged for submarines). The engine sinks a ship at 0, so
/// this out-of-action figure stands for the loss of the ship (to be refined).
pub const STAYING_MODEL: &str = "staying-power-beall-v1";
/// staying-power-small-craft-v1 (lot P10.106): under `SMALL_CRAFT_T` tonnes.
pub const STAYING_SMALL_MODEL: &str = "staying-power-small-craft-v1";
const SMALL_CRAFT_T: f64 = 100.0;
/// Published places of the sensors of a ship (lot M28, point 1b.1): `[sensor.place]`, a traced
/// text `fore`, `centre`, `machinery` or `aft` (the slice of the damage model holding the sensor's
/// mast or dome: the bow fifth, the forward middle, the after middle, the stern fifth); the
/// scenario loader places the sensors without one by its rule.
pub fn sensor_places(t: &Table) -> Vec<(String, u8)> {
    let mut v: Vec<(String, u8)> = t.get("sensor").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table)
        .filter_map(|b| {
            let place = b.get("place")?.as_table()?;
            if !matches!(place.get("class").and_then(Value::as_str), Some("P" | "C" | "E")) { return None; }
            let slice = match place.get("value")?.as_str()? {
                "fore" => storm_data::SLICE_FORE, "centre" => storm_data::SLICE_CENTRE, "machinery" => storm_data::SLICE_MACHINERY,
                "aft" => storm_data::SLICE_AFT, _ => return None,
            };
            Some((b.get("key")?.as_str()?.to_string(), slice))
        }).collect();
    v.sort();
    v.dedup();
    v
}

/// Helicopter deck of a ship (lot M28, point 3.10), from the published `helicopters` field: a
/// number (or a text starting with the number carried, 1 when it names none) and a hangar unless
/// the text says "sans hangar" (a deck alone). Display only.
pub fn helo_deck(t: &Table) -> Option<Traced<HeloDeck>> {
    let q = t.get("helicopters")?.as_table()?;
    if !matches!(q.get("class").and_then(Value::as_str), Some("P" | "E")) { return None; }
    let source = match q.get("class").and_then(Value::as_str) { Some("E") => Source::Reconstructed { class: 'E', origin: s(q, "like").to_string() },
        _ => Source::Reconstructed { class: 'P', origin: s(q, "source").to_string() } };
    let deck = match q.get("value")? {
        Value::Integer(n) => HeloDeck { count: (*n).max(0) as u32, hangar: *n > 0 },
        Value::Float(x) => HeloDeck { count: x.max(0.0) as u32, hangar: *x >= 1.0 },
        Value::String(txt) => {
            let low = txt.to_lowercase();
            let count = low.split(|c: char| !c.is_ascii_digit()).find(|w| !w.is_empty()).and_then(|w| w.parse().ok()).unwrap_or(1);
            HeloDeck { count, hangar: !low.contains("sans hangar") }
        }
        _ => return None,
    };
    (deck.count > 0).then(|| Traced::new(deck, source, Confidence::Manufacturer))
}

fn staying_power(t: &Table, domain: Domain) -> Option<Traced<f64>> {
    if !matches!(domain, Domain::Surface | Domain::Subsurface) { return None; }
    let d = first(t, &["displacement_full", "displacement_submerged", "displacement_surfaced"])?.value / 1000.0;
    let beall = |d: f64| 0.070 * storm_core::math::pow(d, 1.0 / 3.0) * 299.4;
    // Under 100 t, proportional to the displacement (staying-power-small-craft-v1, lot P10.106).
    if d < SMALL_CRAFT_T {
        return Some(Traced::new(beall(SMALL_CRAFT_T) * d / SMALL_CRAFT_T, Source::Reconstructed { class: 'C', origin: STAYING_SMALL_MODEL.into() }, Confidence::Estimated));
    }
    Some(Traced::new(beall(d), Source::Reconstructed { class: 'C', origin: STAYING_MODEL.into() }, Confidence::Estimated))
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
            if p.signatures.as_ref().is_none_or(|s| s.value.noise.is_none()) { g.push("bruit rayonné par bande"); }
            if p.signatures.as_ref().is_none_or(|s| s.value.sonar_active.is_none()) { g.push("surface sonar active (indice de cible)"); }
            if p.propulsion.is_none() { g.push("propulsion et réserves (endurance)"); }
            g.push("montures et soutes d'armes");
        }
        Domain::Ground => {
            g.push("blindage par face (RHA équivalent)");
            g.push("conduite de tir, optiques, dotation en munitions");
        }
        Domain::Facility => {}
    }
    if p.signatures.as_ref().is_none_or(|s| s.value.visual_detection.is_none()) { g.push("signature visuelle"); }
    if p.signatures.as_ref().is_none_or(|s| s.value.ir_detection.is_none()) {
        g.push(if domain == Domain::Air { "signature infrarouge (pas de poussée connue)" } else { "signature infrarouge (valeurs par défaut du moteur ; modèle pour navires et véhicules à venir)" });
    }
    g
}

/// Control link of a drone (lot P17, point 24.19), as a reserved comm key the scenario loader turns
/// into the engine's link (`storm_core::engine::comms`): `control_link = "fiber"` (simple text or
/// traced text) gives the fibre-optic link, its range the published `fiber_length` (m) or 10 km;
/// `control_link = "radio"`, and every `fpv-drone` that declares nothing, the FPV radio link.
fn control_link(t: &Table) -> Option<CommFit> {
    let declared = match t.get("control_link") {
        Some(Value::String(s)) => Some(s.as_str()),
        Some(Value::Table(q)) => q.get("value").and_then(Value::as_str),
        _ => None,
    };
    let kind = declared.or_else(|| (s(t, "category") == "fpv-drone").then_some("radio"))?;
    let (comm, source) = match kind {
        "fiber" => {
            let len = traced(t, "fiber_length").filter(|x| x.value > 0.0);
            let m = len.as_ref().map(|x| x.value).unwrap_or(storm_core::engine::comms::FIBER_LENGTH_DEFAULT);
            (format!("{}{m:.0}", storm_scenario::models::FIBER_KEY_PREFIX), len.map(|x| x.source).unwrap_or(Source::Default))
        }
        "radio" => (storm_scenario::models::FPV_RADIO_KEY.to_string(), Source::Default),
        _ => return None,
    };
    Some(CommFit { comm, relay: false, source, confidence: Confidence::Estimated })
}

fn platform(ns: &str, domain: Domain, t: &Table) -> Platform {
    let key = format!("dbs:{ns}:{}", s(t, "key"));
    let rcs = first(t, &["rcs_front", "rcs_mean"]);
    let year = map(traced(t, "in_service"), |y| (y as u16, 0u16));
    // One entry per set fitted (`count`, e.g. three illuminators), expanded by sensor_kits.
    let mut sensors: Vec<String> = t.get("sensor").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table)
        .filter_map(|b| Some((b.get("key")?.as_str()?.to_string(), b.get("count").and_then(Value::as_integer).unwrap_or(1).max(1) as usize)))
        .flat_map(|(k, n)| std::iter::repeat_n(k, n)).collect();
    sensors.sort();
    let mut weapons: Vec<String> = links(t, "weapon").into_iter().chain(links(t, "store")).map(|(k, _)| k).collect();
    weapons.sort();
    weapons.dedup();
    let mut comms: Vec<CommFit> = links(t, "comm").into_iter().map(|(k, src)| CommFit {
        comm: k, relay: false, source: Source::Reconstructed { class: 'P', origin: src }, confidence: Confidence::Manufacturer,
    }).collect();
    if domain == Domain::Air && let Some(c) = control_link(t) { comms.push(c); }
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
        // Lot M28 (point 1.5): the cross-section by aspect (rcs-air-shape-v1, rcs-aspect-v1); an
        // aspect without a value takes the frontal one (or the median of a ship).
        rcs: rcs.map(|f| {
            let a = |k: &str| traced(t, k).map_or(f.value, |x| x.value);
            Traced::new(Aspects { front: f.value, side: a("rcs_side"), rear: a("rcs_rear"), top: a("rcs_top") }, f.source, f.confidence)
        }),
        armour: Armour { kinetic: BTreeMap::new(), shaped: BTreeMap::new(), era: None },
        sensors,
        weapons,
        propulsion: None,
        fuel: None,
        signatures: None,
        ground: None,
        comms,
    }
}

fn sensor(t: &Table) -> Sensor {
    // Reference range of the engine: 50 % per scan against 5 m2, from the range against 1 m2.
    let reference = map(traced(t, "range_1m2"), |r| r * storm_core::math::pow(5.0, 0.25));
    // Lot P11.5.b: a GNSS jammer carries its airborne radius and its spoofing offset (m) in its
    // kind ("gnss-jammer-air<m>-spoof<m>"), like the scan period of lot P10.115 (base format kept).
    if s(t, "kind") == "gnss-jammer" {
        let v = |k: &str| traced(t, k).map_or(0.0, |x| x.value);
        let ground = v("range_max");
        let air = traced(t, "range_air").map_or(ground, |x| x.value);
        let band = match (traced(t, "frequency_min"), traced(t, "frequency_max")) {
            (Some(a), Some(b)) => Some(Traced::new((a.value, b.value), a.source.clone(), Confidence::Manufacturer)),
            _ => None,
        };
        return Sensor {
            key: format!("dbs:sensor:{}", s(t, "key")), name: s(t, "name").to_string(),
            kind: format!("gnss-jammer-air{:.0}-spoof{:.0}", air, v("spoof_offset")),
            range_max: traced(t, "range_max"), peak_power: traced(t, "peak_power"), frequency: band, detail: None, reference_range: None,
        };
    }
    // Lot P11.6.e: a satellite communications jammer, its radius on the terminals in range_max.
    // Lot P11.8: counter-space, their ceiling (m) in range_max.
    if matches!(s(t, "kind"), "satcom-jammer" | "asat-missile" | "laser-dazzler") {
        return Sensor {
            key: format!("dbs:sensor:{}", s(t, "key")), name: s(t, "name").to_string(), kind: s(t, "kind").into(),
            range_max: traced(t, "range_max"), peak_power: traced(t, "peak_power"), frequency: None, detail: None, reference_range: None,
        };
    }
    Sensor {
        key: format!("dbs:sensor:{}", s(t, "key")),
        name: s(t, "name").to_string(),
        // Lot P10.97: a radar that publishes a ground moving target mode carries the mark in its
        // kind (the engine then sees moving vehicles with it).
        // Lot P10.97 bis: likewise a published ground-mapping (SAR) mode.
        // Lot P10.109: a published non-cooperative target recognition (NCTR) mode identifies aircraft.
        // Lot P10.115: a published rotation rate gives the scan period (suffix "-scan<s>").
        // Lot M26: a published weapon-locating range (rockets, then gun shells) gives "-wl<m>" and "-wls<m>".
        kind: format!("{}{}{}{}{}{}{}", s(t, "kind"), if txt_yes(t, "gmti") { "-gmti" } else { "" }, if txt_yes(t, "sar") { "-sar" } else { "" }, if txt_yes(t, "nctr") { "-nctr" } else { "" },
            traced(t, "rotation_rate").filter(|r| r.value > 0.0).map(|r| format!("-scan{:.2}", 2.0 * storm_core::math::PI / r.value)).unwrap_or_default(),
            traced(t, "weapon_locating_range").filter(|r| r.value > 0.0).map(|r| format!("-wl{:.0}", r.value)).unwrap_or_default(),
            traced(t, "weapon_locating_shell_range").filter(|r| r.value > 0.0).map(|r| format!("-wls{:.0}", r.value)).unwrap_or_default()),
        range_max: traced(t, "range_max"),
        peak_power: first(t, &["peak_power", "average_power"]),
        // Band letter (IEEE 521; NATO E band 2–3 GHz; VHF for metric-wave radars, lot P16.9) as a frequency span.
        frequency: t.get("band").and_then(|q| q.get("value")).and_then(Value::as_str).and_then(|b| match b {
            "L" => Some((1e9, 2e9)), "S" => Some((2e9, 4e9)), "C" => Some((4e9, 8e9)), "X" => Some((8e9, 12e9)), "Ku" => Some((12e9, 18e9)),
            "Ka" => Some((26.5e9, 40e9)),
            "E" => Some((2e9, 3e9)), "UHF" => Some((0.3e9, 1e9)), "VHF" => Some((0.03e9, 0.3e9)), _ => None,
        }).map(|f| Traced::new(f, Source::Reconstructed { class: 'P', origin: "band".into() }, Confidence::Manufacturer)),
        detail: None,
        reference_range: reference,
    }
}

/// Model of the non-radar sensor kits (sonar, ESM, IRST, illuminators).
pub const SENSOR_KIT_MODEL: &str = "sensor-kit-v1";
/// sensor-kit-v1 defaults, used only when the sensor file gives no published value (point 1.3 of
/// the register, lot H1: each default checked against open orders of magnitude):
/// - hull and bow sonar source level 220 dB re 1 µPa at 1 m (middle of the 210–235 dB span of
///   hull-mounted medium-frequency sonars, Ainslie, Principles of Sonar Performance Modelling;
///   the largest, AN/SQS-53C, publishes 235 dB, DOSITS; the medium hull sonars of frigates and
///   corvettes that publish nothing are smaller arrays, so the middle of the span is kept);
/// - dipping sonar source level 217 dB: a helicopter dipping sonar is "approximately 18 dB less"
///   than a surface ship sonar (Federal Register 74-16, AFAST rule, 2009), 235 - 18 dB;
/// - sonar reach 30 km for a hull or bow array, 60 km for a towed array (first convergence zone
///   about 55 km, Urick; the SQS-53C publishes 64 km in convergence zone, the hull sonars of the
///   base that publish a range 15 km), a ceiling only, the physics of the engine deciding below it;
/// - ESM reach 500 km, a ceiling only (hypothesis kept, no published figure found): the radar
///   horizon limits it first against surface emitters (about 410 km from an aircraft at 10 000 m,
///   4/3 earth); between two aircraft at altitude (horizon about 820 km) the ceiling binds;
/// - ESM sensitivity -65 dBm: typical maximum sensitivity of a radar warning receiver (NAWCWD
///   Electronic Warfare and Radar Systems Engineering Handbook, TP 8347), taken for all the ESM
///   without published figure (naval and surveillance receivers are at least as sensitive);
///   bearing accuracy 1°; a naval or surveillance ESM identifies the emitter from its threat
///   library, an airborne radar warning receiver only classifies it;
/// - IRST: zoom such that a reference fighter (rear signature SEEKER_REF_IR) is seen at the
///   published rear-aspect range: zoom = (range / SEEKER_REF_IR)².
pub const SONAR_SL_DEFAULT: f64 = 220.0;
pub const SONAR_SL_DIPPING: f64 = 217.0;
pub const ESM_SENSITIVITY: f64 = -65.0;

/// Type code of a mine-hunting sonar (lot M11), read by the scenario loader.
pub const MINE_HUNTING_CODE: u32 = 5091;
/// Type code of a side-scan sonar (point 24.28), read by the scenario loader: range per side
/// from `range_max`, horizontal beamwidth from `resolution_angle` (defaults of the engine).
pub const SIDE_SCAN_CODE: u32 = 5092;

pub const SONAR_REACH_HULL: f64 = 30_000.0;
pub const SONAR_REACH_TOWED: f64 = 60_000.0;
pub const ESM_REACH: f64 = 500_000.0;
/// Electro-optical turret of a drone without published figures (lot P10.88): reach 20 km, the
/// slant range at which a turret flying at 5 000 m watches a vehicle; zoom (detection,
/// classification) of the best ground sights of the engine, day camera 10 and 15, thermal 8 and 12.
pub const EO_REACH: f64 = 20_000.0;
pub const EO_ZOOM_DAY: (f64, f64) = (10.0, 15.0);
pub const EO_ZOOM_IR: (f64, f64) = (8.0, 12.0);

/// A text field published as "yes" (or true).
fn txt_yes(t: &Table, f: &str) -> bool {
    t.get(f).and_then(|q| q.get("value")).is_some_and(|v| v.as_bool() == Some(true) || v.as_str() == Some("yes"))
}

/// Model of the targeting pods (lot P10.97).
pub const POD_MODEL: &str = "pod-zoom-v1";
/// pod-zoom-v1: a targeting pod's channel tells a target as far as its narrow field resolves it as
/// finely as the naked eye does at its own range (Johnson criteria: the same number of resolved
/// cycles across the target). Range factor = eye acuity (1 arc minute) / instantaneous field of
/// view (narrow field / pixels across); the engine stretches the ranges by the square root of the
/// zoom, so the zoom stored is the square of that factor. The pod searches one patch at a time
/// with its narrow field: a scan every 10 s, below the aircraft only (ground and sea), out to 40 km
/// of slant range (clear-air visibility of the engine).
pub const EYE_ACUITY: f64 = 1.0 / 60.0 * storm_core::math::DEG;
pub const POD_SCAN: f64 = 10.0;
pub const POD_REACH: f64 = 40_000.0;
/// Role code marking a pod channel (looks down only).
pub const POD_ROLE: u32 = 2900;

fn pod_zoom(t: &Table, ch: &str) -> Option<f64> {
    let fov = traced(t, &format!("{ch}_fov_narrow"))?.value;
    let px = traced(t, &format!("{ch}_pixels"))?.value;
    (fov > 0.0 && px > 0.0).then(|| storm_core::math::sq(EYE_ACUITY / (fov / px)))
}

/// Type code of a noise jammer's detail (no engine sensor model: the scenario loader fits it as a
/// jammer from its `ecm` parameters).
pub const ECM_CODE: u32 = 3101;

/// Jamming parameters of a radar or communications jammer of storm-dbs (ecm-v1), with the field
/// that traces them; `None` when the file lacks them.
/// - `radar-jammer`: `jam_peak_power` (W), `jam_gain` (dB), `jam_bandwidth` (Hz, stored in kHz as
///   the engine's `jammer()` reads it);
/// - `comms-jammer`, `hf-comms-jammer`: `jam_erp` (W) as the peak power with no gain, the band
///   from `frequency_min`/`frequency_max` (kHz).
pub fn ecm_params(t: &Table, kind: &str) -> Option<(EcmParams, Traced<f64>)> {
    match kind {
        "radar-jammer" => {
            let p = traced(t, "jam_peak_power")?;
            let (g, b) = (traced(t, "jam_gain")?, traced(t, "jam_bandwidth")?);
            Some((EcmParams { gain_db: g.value, peak_power: p.value, bandwidth: b.value / 1e3, targets: 1, pok_reduction: 0.0 }, p))
        }
        "comms-jammer" | "hf-comms-jammer" => {
            let e = traced(t, "jam_erp")?;
            let band = match (traced(t, "frequency_min"), traced(t, "frequency_max")) {
                (Some(a), Some(b)) => (b.value - a.value).max(0.0) / 1e3,
                _ => 0.0,
            };
            Some((EcmParams { gain_db: 0.0, peak_power: e.value, bandwidth: band, targets: 1, pok_reduction: 0.0 }, e))
        }
        _ => None,
    }
}

fn blank_detail(type_code: u32) -> SensorDetail {
    SensorDetail {
        type_code, role: 0, generation: 0, range_min: 0.0, altitude_min: 0.0, altitude_max: 0.0, altitude_min_asl: 0.0, altitude_max_asl: 0.0,
        scan_interval: 1.0, resolution_range: 0.0, resolution_height: 0.0, resolution_angle: 0.0, bearing_accuracy: 0.0,
        max_contacts: [0; 4], availability: 1.0, frequency_illuminate: None, radar: None, radar_illuminate: None, esm: None, ecm: None, sonar: None,
        visual_zoom: None, ir_zoom: None,
    }
}

fn kit(d: SensorDetail, from: Option<&Traced<f64>>) -> Traced<SensorDetail> {
    let src = from.map(|x| x.source.clone()).unwrap_or(Source::Reconstructed { class: 'C', origin: SENSOR_KIT_MODEL.into() });
    Traced::new(d, src, Confidence::Estimated)
}

/// Engine sensors of one sensor file: the sensor itself, plus the passive mode of an
/// active/passive sonar (`<key>-passive`) and the illumination channels of a multifunction radar
/// (`<key>-illumination`). The second element lists the twins added to every platform carrying
/// the sensor.
fn sensors_of(t: &Table) -> (Vec<Sensor>, Vec<String>) {
    let mut base = sensor(t);
    let kind = base.kind.clone();
    let mut extra = Vec::new();
    let mut twins = Vec::new();
    let tr = |f: &str| traced(t, f);
    match kind.as_str() {
        "sonar-hull" | "sonar-bow" | "sonar-submarine" | "sonar-towed" => {
            let towed = kind == "sonar-towed";
            let reach = tr("range_max").map(|r| r.value).unwrap_or(if towed { SONAR_REACH_TOWED } else { SONAR_REACH_HULL });
            if base.range_max.is_none() {
                base.range_max = Some(Traced::new(reach, Source::Reconstructed { class: 'C', origin: SENSOR_KIT_MODEL.into() }, Confidence::Estimated));
            }
            let sl = tr("source_level");
            let params = |sl: f64| SonarParams { source_level_db: sl, pulse_length: 0.0, directivity_db: 0.0, recognition_active_db: 0.0, recognition_passive_db: 0.0,
                machinery_distance: 0.0, tow_length: 0.0, depth_min: 0.0, depth_max: 0.0, convergence_zones: 0 };
            let passive = |code: u32| { let mut d = blank_detail(code); d.resolution_angle = 2.0 * storm_core::math::DEG; d.sonar = Some(params(0.0)); d };
            if towed {
                base.detail = Some(kit(passive(5011), sl.as_ref()));
            } else {
                // Active mode under the sensor's own key, passive mode as a twin.
                let mut d = blank_detail(5003);
                d.resolution_range = 50.0;
                d.resolution_angle = 2.0 * storm_core::math::DEG;
                d.sonar = Some(params(sl.as_ref().map(|x| x.value).unwrap_or(SONAR_SL_DEFAULT)));
                base.detail = Some(kit(d, sl.as_ref()));
                let mut p = base.clone();
                p.key = format!("{}-passive", base.key);
                p.name = format!("{} (écoute)", base.name);
                p.detail = Some(kit(passive(5001), None));
                twins.push(p.key.clone());
                extra.push(p);
            }
        }
        // Lot M12: a dipping sonar, active with a passive twin, lowered to its published depth
        // (a helicopter hovering low over the water uses it).
        "sonar-dipping" => {
            if base.range_max.is_none() {
                base.range_max = Some(Traced::new(SONAR_REACH_HULL, Source::Reconstructed { class: 'C', origin: SENSOR_KIT_MODEL.into() }, Confidence::Estimated));
            }
            let depth = tr("immersion_max").map(|d| d.value).unwrap_or(0.0);
            let sl = tr("source_level");
            let params = |sl: f64| SonarParams { source_level_db: sl, pulse_length: 0.0, directivity_db: 0.0, recognition_active_db: 0.0, recognition_passive_db: 0.0,
                machinery_distance: 0.0, tow_length: 0.0, depth_min: 0.0, depth_max: depth, convergence_zones: 0 };
            let mut d = blank_detail(5033);
            d.resolution_range = 50.0;
            d.resolution_angle = 2.0 * storm_core::math::DEG;
            d.sonar = Some(params(sl.as_ref().map(|x| x.value).unwrap_or(SONAR_SL_DIPPING)));
            base.detail = Some(kit(d, sl.as_ref()));
            let mut p = base.clone();
            p.key = format!("{}-passive", base.key);
            p.name = format!("{} (écoute)", base.name);
            let mut pd = blank_detail(5031);
            pd.resolution_angle = 2.0 * storm_core::math::DEG;
            pd.sonar = Some(params(0.0));
            p.detail = Some(kit(pd, None));
            twins.push(p.key.clone());
            extra.push(p);
        }
        // Lot M11: a mine-hunting sonar; the engine gives it its reach and its search rule.
        "sonar-mine-hunting" => {
            base.detail = Some(kit(blank_detail(MINE_HUNTING_CODE), None));
        }
        // Point 24.28: a side-scan sonar (UUV payload); published horizontal beamwidth if any.
        "sonar-side-scan" => {
            let mut d = blank_detail(SIDE_SCAN_CODE);
            d.resolution_angle = tr("beamwidth_horizontal").map(|b| b.value).unwrap_or(0.0);
            base.detail = Some(kit(d, None));
        }
        "esm-naval" | "esm-airborne" | "esm-surveillance" => {
            if base.range_max.is_none() {
                base.range_max = Some(Traced::new(ESM_REACH, Source::Reconstructed { class: 'C', origin: SENSOR_KIT_MODEL.into() }, Confidence::Estimated));
            }
            let mut d = blank_detail(3001);
            d.bearing_accuracy = storm_core::math::DEG;
            d.esm = Some(EsmParams { sensitivity_db: ESM_SENSITIVITY, loss_db: 0.0, channels: 0, precise_id: kind != "esm-airborne" });
            base.detail = Some(kit(d, None));
        }
        "irst" => {
            if let Some(r) = tr("range_rear") {
                let z = storm_core::math::pow(r.value / storm_core::engine::weapons::SEEKER_REF_IR, 2.0);
                let mut d = blank_detail(2004);
                d.resolution_range = 1_000.0;
                d.resolution_angle = 0.1 * storm_core::math::DEG;
                d.ir_zoom = Some((z, z));
                base.detail = Some(kit(d, Some(&r)));
                if base.range_max.is_none() { base.range_max = Some(r); }
            }
        }
        "electro-optical" => {
            // Day camera (visual) with a thermal twin when the turret has one (lot P10.88).
            let reach = |r: Option<Traced<f64>>| r.unwrap_or_else(|| Traced::new(EO_REACH, Source::Reconstructed { class: 'C', origin: SENSOR_KIT_MODEL.into() }, Confidence::Estimated));
            let mut d = blank_detail(2003);
            d.resolution_angle = 0.01 * storm_core::math::DEG;
            d.visual_zoom = Some(EO_ZOOM_DAY);
            base.detail = Some(kit(d, None));
            if base.range_max.is_none() { base.range_max = Some(reach(None)); }
            if t.get("thermal").and_then(|q| q.get("value")).is_some_and(|v| v.as_bool() == Some(true) || v.as_str() == Some("yes")) {
                let mut ir = blank_detail(2004);
                ir.resolution_angle = 0.01 * storm_core::math::DEG;
                ir.ir_zoom = Some(EO_ZOOM_IR);
                // Lot P10.105: a published range (thermal sight) bounds the thermal channel too.
                let tw = Sensor { key: format!("{}-thermal", base.key), name: format!("{} (thermique)", base.name), kind: "infrared".into(),
                    range_max: Some(reach(traced(t, "range_max"))), peak_power: None, frequency: None, reference_range: None, detail: Some(kit(ir, None)) };
                twins.push(tw.key.clone());
                extra.push(tw);
            }
        }
        "targeting-pod" => {
            // Lot P10.97: day television channel, plus a thermal twin (pod-zoom-v1).
            let c = || Source::Reconstructed { class: 'C', origin: POD_MODEL.into() };
            let mut d = blank_detail(2003);
            d.role = POD_ROLE;
            d.scan_interval = POD_SCAN;
            d.resolution_range = 50.0;
            d.resolution_angle = 0.01 * storm_core::math::DEG;
            d.visual_zoom = pod_zoom(t, "tv").map(|z| (z, z));
            base.detail = Some(Traced::new(d, c(), Confidence::Estimated));
            if base.range_max.is_none() { base.range_max = Some(Traced::new(POD_REACH, c(), Confidence::Estimated)); }
            if txt_yes(t, "thermal") && let Some(z) = pod_zoom(t, "flir") {
                let mut ir = blank_detail(2004);
                ir.role = POD_ROLE;
                ir.scan_interval = POD_SCAN;
                ir.resolution_range = 50.0;
                ir.resolution_angle = 0.01 * storm_core::math::DEG;
                ir.ir_zoom = Some((z, z));
                let tw = Sensor { key: format!("{}-thermal", base.key), name: format!("{} (thermique)", base.name), kind: "infrared".into(),
                    range_max: Some(Traced::new(POD_REACH, c(), Confidence::Estimated)), peak_power: None, frequency: None, reference_range: None,
                    detail: Some(Traced::new(ir, c(), Confidence::Estimated)) };
                twins.push(tw.key.clone());
                extra.push(tw);
            }
        }
        // Registry 44.1 (lot P24): noise jammers of radars and of communications (ecm-v1). Their
        // band comes from frequency_min/max; without their jamming fields they stay inert.
        "radar-jammer" | "comms-jammer" | "hf-comms-jammer" => {
            let (lo, hi) = (tr("frequency_min"), tr("frequency_max"));
            if base.frequency.is_none() && let (Some(a), Some(b)) = (&lo, &hi) {
                base.frequency = Some(Traced::new((a.value, b.value), a.source.clone(), Confidence::Manufacturer));
            }
            if let Some((ecm, from)) = ecm_params(t, &kind) {
                let mut d = blank_detail(ECM_CODE);
                d.ecm = Some(ecm);
                base.detail = Some(kit(d, Some(&from)));
            }
        }
        "illuminator" => {
            let mut d = blank_detail(0);
            d.max_contacts[3] = tr("illumination_channels").map(|c| c.value as u32).unwrap_or(1);
            base.detail = Some(kit(d, tr("illumination_channels").as_ref()));
        }
        _ => {
            // A radar that publishes its illumination channels (APAR) gets an illumination twin.
            if let Some(c) = tr("illumination_channels") {
                let mut d = blank_detail(0);
                d.max_contacts[3] = c.value as u32;
                let tw = Sensor { key: format!("{}-illumination", base.key), name: format!("{} (illumination)", base.name), kind: "illuminator".into(),
                    range_max: None, peak_power: None, frequency: None, reference_range: None, detail: Some(kit(d, Some(&c))) };
                twins.push(tw.key.clone());
                extra.push(tw);
            }
        }
    }
    let mut out = vec![base];
    out.extend(extra);
    (out, twins)
}

/// Model of the ground combat kits.
pub const GROUND_KIT_MODEL: &str = "ground-kit-v1";
/// Countermeasures carried by an active protection system whose load is not published
/// (aps-load-v1, registry 32.2): Rafael reported 18,000 Trophy countermeasures supplied for
/// 1,800 systems contracted (Janes, Future Armoured Vehicles Protection 2022), ten per system;
/// an upper bound, since the figure includes reloads and training stocks.
pub const APS_SHOTS: u32 = 10;

/// Carrying capacity from the published `troops` (persons), `transport_mass` (payload mass, kg) and
/// `transport_vehicles` (vehicles taken aboard at once) (lot P20.1).
fn transport_capacity(t: &Table) -> Option<Traced<TransportCapacity>> {
    let persons = traced(t, "troops").map(|x| x.value as u32).unwrap_or(0);
    let mass_kg = traced(t, "transport_mass").map(|x| x.value).unwrap_or(0.0);
    let vehicles = traced(t, "transport_vehicles").map(|x| x.value as u32).unwrap_or(0);
    if persons == 0 && mass_kg <= 0.0 && vehicles == 0 { return None; }
    Some(Traced::new(TransportCapacity { persons, mass_kg, vehicles }, Source::Reconstructed { class: 'P', origin: "troops".into() }, Confidence::Estimated))
}

/// ground-kit-v1: the direct-fire kit of a tank or fighting vehicle (main-battle-tank,
/// infantry-fighting-vehicle, armoured-personnel-carrier, tank-destroyer, reconnaissance-vehicle)
/// from its published armour, sights and rounds.
/// - Armour by face from the platform fields `armour_<face>` (m RHA); a face with no value takes
///   the side value (rear), half the side value (top), the hull front (turret front); the front
///   faces carry `_ke` and `_ce`.
/// - Sights: thermal generation (`thermal_generation`), laser rangefinder (`rangefinder`),
///   stabiliser (`stabiliser_axes`); fire control 70/99 with a ballistic computer and laser
///   rangefinder, 40 otherwise.
/// - Rounds: the published load of each gun; split by the published `ap_rounds` and
///   `atgm_rounds` of the weapon, else half armour-piercing (sabot for a gun of 100 mm and more)
///   and half high explosive.
/// - Active protection (`aps`, hard or soft): countermeasures from `aps_shots`, else
///   APS_SHOTS (aps-load-v1).
/// - Size class (signature until the engine reads real dimensions): length × width × height / 15,
///   1 to 6.
fn ground_kits(root: &Path, platforms: &mut [Platform], physics: &BTreeMap<String, PlatformPhysics>, guns: &BTreeMap<String, Table>, weapons: &mut [Weapon]) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    let mut direct: Vec<String> = Vec::new();
    let munitions: BTreeMap<String, Table> = read_folder(root, "munitions")?.into_iter().map(|t| (format!("dbs:munition:{}", s(&t, "key")), t)).collect();
    let mut atgms: Vec<String> = Vec::new();
    let is_atgm = |k: &str| munitions.get(k).is_some_and(|m| s(m, "kind") == "anti-tank-missile" && traced(m, "penetration_shaped").is_some());
    let mg_loads = MgLoads::collect(root, physics, guns)?;
    for t in read_folder(root, "platforms/ground")? {
        let cat = s(&t, "category");
        // Lot B5 quater: self-propelled artillery fights its machine guns through the same chain
        // (its howitzer stays an indirect-fire launcher).
        let artillery = cat == "self-propelled-artillery";
        if !artillery && !matches!(cat, "main-battle-tank" | "infantry-fighting-vehicle" | "armoured-personnel-carrier" | "tank-destroyer" | "reconnaissance-vehicle") { continue; }
        let key = format!("dbs:ground:{}", s(&t, "key"));
        let Some(p) = platforms.iter_mut().find(|p| p.key == key) else { continue };
        let v = |f: &str| traced(&t, f);
        let text = |f: &str| t.get(f).and_then(Value::as_table).and_then(|q| q.get("value")).and_then(Value::as_str).map(String::from);
        // Armour by face.
        let side_h = v("armour_hull_side");
        let side_t = v("armour_turret_side").or_else(|| side_h.clone());
        let rear = v("armour_rear").or_else(|| side_h.clone());
        let top = v("armour_top").or_else(|| side_h.as_ref().map(|x| Traced { value: 0.5 * x.value, source: Source::Reconstructed { class: 'C', origin: GROUND_KIT_MODEL.into() }, confidence: Confidence::Estimated }));
        let mut ke = BTreeMap::new();
        let mut ce = BTreeMap::new();
        // A turret front with no value of its own takes the hull front's.
        // Lot B5 quater: a hull front with no value of its own takes the side's (light armour).
        let hf_ke = v("armour_hull_front_ke").or_else(|| side_h.clone());
        let tf_ke = v("armour_turret_front_ke").or_else(|| hf_ke.clone());
        let tf_ce = v("armour_turret_front_ce").or_else(|| v("armour_hull_front_ce"));
        for (face, k, c) in [(Face::HullFront, hf_ke, v("armour_hull_front_ce")), (Face::TurretFront, tf_ke, tf_ce),
                             (Face::HullSide, side_h.clone(), None), (Face::TurretSide, side_t.clone(), None), (Face::HullRear, rear.clone(), None), (Face::TurretRear, rear.clone(), None), (Face::Top, top.clone(), None)] {
            if let Some(k) = k { ke.insert(face, k); }
            if let Some(c) = c { ce.insert(face, c); }
        }
        if ke.is_empty() { continue; }
        p.armour = Armour { kinetic: ke, shaped: ce, era: None };
        let era_kind = text("era").and_then(|e| EraKind::parse(&e));
        let mut era = [0u8; 7];
        if era_kind.is_some() { era[0] = 15; era[3] = 15; }
        let laser = text("rangefinder").as_deref() == Some("laser");
        let thermal = v("thermal_generation").map(|g| g.value as u32).unwrap_or(0);
        let vision = match thermal { 0 => 0, 1 => 42, 2 => 47, _ => 52 };
        let axes = v("stabiliser_axes").map(|a| a.value as u32).unwrap_or(0);
        let size = match (p.length.as_ref(), p.width.as_ref(), p.height.as_ref()) {
            (Some(l), Some(w), Some(h)) => (l.value * w.value * h.value / 15.0).round().clamp(1.0, 6.0) as u8,
            _ => 3,
        };
        let mut ammo = Vec::new();
        let stores = physics.get(&key).map(|ph| ph.stores.as_slice()).unwrap_or_default();
        // Lot B5: a gun-launched missile listed as a store of the vehicle (9M119M of the T-72B3)
        // flies as a missile, to its own range; it then leaves the gun's load, which keeps its shells.
        let launched = stores.iter().any(|st| is_atgm(&st.weapon));
        for st in stores {
            if is_atgm(&st.weapon) {
                ammo.push(GroundAmmo { mount: 0, weapon: st.weapon.clone(), he: 0, ap: 0, heat: st.count.value, sabot: 0 });
                atgms.push(st.weapon.clone());
                continue;
            }
            let Some(g) = guns.get(&st.weapon) else { continue };
            let cal = traced(g, "caliber").map(|c| c.value).unwrap_or(0.0);
            // Lot B5 ter (mg-burst-v1): a machine gun (under 20 mm) fires bursts, MG_BURST rounds
            // each; its published load becomes a number of bursts, half explosive (ball), half
            // armour-piercing. Lot B5 quater (mg-load-v1): a load not published takes the median of
            // the published machine-gun loads of the vehicles of the same category and calibre class.
            if cal > 0.0 && cal < 0.02 {
                let rounds = if st.count.value > 0 { st.count.value } else { mg_loads.median(cat, cal).unwrap_or(0) };
                let n = rounds.div_ceil(MG_BURST);
                let ap = n.div_ceil(2);
                ammo.push(GroundAmmo { mount: 0, weapon: st.weapon.clone(), he: n - ap, ap, heat: 0, sabot: 0 });
                direct.push(st.weapon.clone());
                continue;
            }
            if artillery { continue; }
            let atgm = traced(g, "atgm_rounds").map(|x| x.value as u32).unwrap_or(0).min(st.count.value);
            let (n, atgm) = if launched { (st.count.value - atgm, 0) } else { (st.count.value, atgm) };
            let ap = traced(g, "ap_rounds").map(|x| x.value as u32).unwrap_or((n - atgm).div_ceil(2)).min(n - atgm);
            let he = n - atgm - ap;
            let (apr, sabot) = if cal >= 0.1 { (0, ap) } else { (ap, 0) };
            ammo.push(GroundAmmo { mount: 0, weapon: st.weapon.clone(), he, ap: apr, heat: atgm, sabot });
            direct.push(st.weapon.clone());
        }
        let smoke = v("smoke_salvos").map(|x| x.value as u32).unwrap_or(0);
        // Lot P20.1: a published speed in water (`speed_max_water`, m/s) makes the vehicle amphibious.
        let water = v("speed_max_water").map(|x| x.value).filter(|x| *x > 0.0).unwrap_or(0.0);
        // Registry 32.2 (aps-load-v1): active protection, `aps` = "hard" (intercepts the missile:
        // Trophy, Arena) or "soft" (blinds its guidance); countermeasures carried from `aps_shots`
        // when published, else APS_SHOTS.
        let aps = text("aps").and_then(|k| match k.as_str() { "hard" => Some(ApsKind::Hard), "soft" => Some(ApsKind::Soft), _ => None })
            .map(|kind| Aps { kind, shots: v("aps_shots").map(|x| x.value as u32).unwrap_or(APS_SHOTS) });
        lines.push(format!("- **{}** : blindage avant {:.0} mm (cinétique), flanc {:.0} mm ; {} ; caméra thermique {} ; {} coups.",
            p.name, 1000.0 * p.armour.kinetic.get(&Face::TurretFront).or(p.armour.kinetic.get(&Face::HullFront)).map_or(0.0, |x| x.value),
            1000.0 * side_h.as_ref().map_or(0.0, |x| x.value), if laser { "télémètre laser" } else { "sans télémètre laser" },
            if thermal > 0 { format!("génération {thermal}") } else { "absente".into() }, ammo.iter().map(|a| a.he + a.ap + a.heat + a.sabot).sum::<u32>()));
        p.ground = Some(Traced::new(GroundKit {
            era_kind, era, aps, smoke, rangefinder: if laser { Rangefinder::Laser } else { Rangefinder::Optical }, vision,
            fire_control: if laser { 70 } else { 40 }, stabiliser: axes, size, amphibious: water > 0.0, ammo, amphibious_speed: water,
        }, Source::Reconstructed { class: 'C', origin: GROUND_KIT_MODEL.into() }, Confidence::Estimated));
    }
    // Attack helicopters (lot P10.65): their anti-tank missiles and gun fight through the same
    // direct-fire chain (aimed shot, penetration against the armour of the face struck), with a
    // stabilised sight so that they fire on the move; they are not targets of direct fire.
    let mut rockets: Vec<String> = Vec::new();
    for t in read_folder(root, "platforms/air")? {
        if s(&t, "category") != "attack-helicopter" { continue; }
        let key = format!("dbs:aircraft:{}", s(&t, "key"));
        let Some(p) = platforms.iter_mut().find(|p| p.key == key) else { continue };
        let mut ammo = Vec::new();
        for st in physics.get(&key).map(|ph| ph.stores.as_slice()).unwrap_or_default() {
            let n = st.count.value;
            if let Some(m) = munitions.get(&st.weapon) {
                // Unguided rockets (lot P10.72): shaped-charge head when its penetration is published, explosive otherwise.
                if s(m, "kind") == "aircraft-rocket" {
                    let heat = traced(m, "penetration_shaped").is_some();
                    ammo.push(GroundAmmo { mount: 0, weapon: st.weapon.clone(), he: if heat { 0 } else { n }, ap: 0, heat: if heat { n } else { 0 }, sabot: 0 });
                    rockets.push(st.weapon.clone());
                    continue;
                }
                if s(m, "kind") != "air-to-surface-missile" || traced(m, "penetration_shaped").is_none() { continue; }
                ammo.push(GroundAmmo { mount: 0, weapon: st.weapon.clone(), he: 0, ap: 0, heat: n, sabot: 0 });
                atgms.push(st.weapon.clone());
            } else if guns.contains_key(&st.weapon) {
                let ap = n.div_ceil(2);
                ammo.push(GroundAmmo { mount: 0, weapon: st.weapon.clone(), he: n - ap, ap, heat: 0, sabot: 0 });
                direct.push(st.weapon.clone());
            }
        }
        if ammo.is_empty() { continue; }
        lines.push(format!("- **{}** (hélicoptère) : viseur stabilisé, {} missiles antichars, {} obus.", p.name,
            ammo.iter().map(|a| a.heat).sum::<u32>(), ammo.iter().map(|a| a.he + a.ap).sum::<u32>()));
        // Sight of the gunner (lot P10.72): published laser rangefinder and thermal generation, as for
        // ground vehicles (fire control 70 with a laser rangefinder, 40 otherwise).
        let laser = t.get("rangefinder").and_then(Value::as_table).and_then(|q| q.get("value")).and_then(Value::as_str) == Some("laser");
        let thermal = traced(&t, "thermal_generation").map(|g| g.value as u32).unwrap_or(0);
        let vision = match thermal { 0 => 0, 1 => 42, 2 => 47, _ => 52 };
        p.ground = Some(Traced::new(GroundKit {
            era_kind: None, era: [0; 7], aps: None, smoke: 0, rangefinder: if laser { Rangefinder::Laser } else { Rangefinder::Optical }, vision,
            fire_control: if laser { 70 } else { 40 }, stabiliser: 2, size: 3, amphibious: false, ammo, amphibious_speed: 0.0,
        }, Source::Reconstructed { class: 'C', origin: GROUND_KIT_MODEL.into() }, Confidence::Estimated));
    }
    // Infantry teams (lot P10.89): anti-tank missiles through the same direct-fire chain, a
    // portable surface-to-air missile through the missile launches; no armour, no stabiliser,
    // the smallest size class; sights from the published launcher (laser rangefinder, thermal
    // generation), as for the vehicles.
    // Infantry sections (lot P20.2): the same kit, plus their machine guns, which fire bursts
    // (mg-burst-v1) from the load of mg-load-v1 (no published section load: median of the calibre
    // class), as on the vehicles.
    for t in read_folder(root, "platforms/ground")? {
        let cat = s(&t, "category");
        if !matches!(cat, "infantry-team" | "infantry-section") { continue; }
        let key = format!("dbs:ground:{}", s(&t, "key"));
        let Some(p) = platforms.iter_mut().find(|p| p.key == key) else { continue };
        let mut ammo = Vec::new();
        for st in physics.get(&key).map(|ph| ph.stores.as_slice()).unwrap_or_default() {
            if let Some(m) = munitions.get(&st.weapon) {
                if s(m, "kind") != "anti-tank-missile" || traced(m, "penetration_shaped").is_none() { continue; }
                ammo.push(GroundAmmo { mount: 0, weapon: st.weapon.clone(), he: 0, ap: 0, heat: st.count.value, sabot: 0 });
                atgms.push(st.weapon.clone());
                continue;
            }
            let Some(cal) = guns.get(&st.weapon).and_then(|g| traced(g, "caliber")).map(|c| c.value) else { continue };
            if cat != "infantry-section" || cal <= 0.0 || cal >= 0.02 { continue; }
            let rounds = if st.count.value > 0 { st.count.value } else { mg_loads.median(cat, cal).unwrap_or(0) };
            let n = rounds.div_ceil(MG_BURST);
            let ap = n.div_ceil(2);
            ammo.push(GroundAmmo { mount: 0, weapon: st.weapon.clone(), he: n - ap, ap, heat: 0, sabot: 0 });
            direct.push(st.weapon.clone());
        }
        let laser = t.get("rangefinder").and_then(Value::as_table).and_then(|q| q.get("value")).and_then(Value::as_str) == Some("laser");
        let thermal = traced(&t, "thermal_generation").map(|g| g.value as u32).unwrap_or(0);
        let vision = match thermal { 0 => 0, 1 => 42, 2 => 47, _ => 52 };
        lines.push(format!("- **{}** ({}) : {} missiles antichars{}, caméra thermique {}.", p.name,
            if cat == "infantry-section" { "section d'infanterie" } else { "groupe d'infanterie" },
            ammo.iter().map(|a| a.heat).sum::<u32>(),
            if cat == "infantry-section" { format!(", {} rafales de mitrailleuse", ammo.iter().map(|a| a.he + a.ap).sum::<u32>()) } else { String::new() }, if thermal > 0 { format!("génération {thermal}") } else { "absente".into() }));
        p.ground = Some(Traced::new(GroundKit {
            era_kind: None, era: [0; 7], aps: None, smoke: 0, rangefinder: if laser { Rangefinder::Laser } else { Rangefinder::Optical }, vision,
            fire_control: if laser { 70 } else { 40 }, stabiliser: 0, size: 1, amphibious: false, ammo, amphibious_speed: 0.0,
        }, Source::Reconstructed { class: 'C', origin: GROUND_KIT_MODEL.into() }, Confidence::Estimated));
    }
    for w in weapons.iter_mut().filter(|w| atgms.contains(&w.key)) {
        let Some(m) = munitions.get(&w.key) else { continue };
        w.kind = "atgm".into();
        w.range_land_max = w.range_surface_max.clone();
        w.penetration_shaped = traced(m, "penetration_shaped");
        let tandem = m.get("warhead_type").and_then(Value::as_table).and_then(|q| q.get("value")).and_then(Value::as_str).is_some_and(|x| x.contains("tandem"));
        // Lot P10.89: a published top-attack profile (Javelin, Spike) strikes the roof.
        let top_attack = m.get("attack_profile").and_then(Value::as_table).and_then(|q| q.get("value")).and_then(Value::as_str).is_some_and(|x| x.contains("top"));
        w.ground = Some(Traced::new(GroundWeapon { kinetic_range: 0.0, tandem, top_attack, class: "dbs".into(), warhead: 0, ..Default::default() },
            Source::Reconstructed { class: 'C', origin: GROUND_KIT_MODEL.into() }, Confidence::Estimated));
    }
    for w in weapons.iter_mut().filter(|w| rockets.contains(&w.key)) {
        let Some(m) = munitions.get(&w.key) else { continue };
        w.kind = "rocket".into();
        w.range_land_max = w.range_surface_max.clone().or_else(|| traced(m, "range_max"));
        w.penetration_shaped = traced(m, "penetration_shaped");
        let d = traced(m, "diameter").map(|x| x.value).unwrap_or(0.0);
        w.ground = Some(Traced::new(GroundWeapon { kinetic_range: 0.0, class: "dbs".into(), warhead: (d * 1000.0).round() as u32, ..Default::default() },
            Source::Reconstructed { class: 'C', origin: GROUND_KIT_MODEL.into() }, Confidence::Estimated));
    }
    // Direct-fire properties of the weapons the kits use.
    for w in weapons.iter_mut().filter(|w| direct.contains(&w.key)) {
        let Some(g) = guns.get(&w.key) else { continue };
        let cal = traced(g, "caliber").map(|c| c.value).unwrap_or(0.0);
        if cal < 0.06 { w.kind = "autocannon_ground".into(); }
        w.range_land_max = w.range_surface_max.clone();
        w.penetration_kinetic = traced(g, "penetration_kinetic");
        w.penetration_shaped = traced(g, "penetration_shaped");
        let kr = traced(g, "penetration_range").map(|r| r.value).unwrap_or(0.0);
        w.ground = Some(Traced::new(GroundWeapon { kinetic_range: kr, class: "dbs".into(), warhead: (cal * 1000.0).round() as u32, ..Default::default() },
            Source::Reconstructed { class: 'C', origin: GROUND_KIT_MODEL.into() }, Confidence::Estimated));
    }
    Ok(lines)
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
    // Lot P11.5.e: a weapon guided by satellite navigation carries "-gnss<r>" in its kind, with
    // r its resistance to jamming (0 to 3, playful rule gnss-guided-v1): 2 when the published
    // guidance adds a navigation independent of satellites (terrain matching, scene matching,
    // radar altimeter) or a controlled-pattern antenna (Kometa), 0 otherwise.
    let gtxt = t.get("guidance").and_then(|q| q.get("value")).and_then(Value::as_str).unwrap_or("").to_lowercase();
    let gnss = ["gps", "gnss", "glonass", "satellite"].iter().any(|k| gtxt.contains(k));
    let resist = if ["terrain", "terprom", "tercom", "dsmac", "kometa", "altimeter"].iter().any(|k| gtxt.contains(k)) { 2 } else { 0 };
    let kind = if gnss { format!("{}-gnss{resist}", s(t, "kind")) } else { s(t, "kind").to_string() };
    Weapon {
        key: format!("dbs:{ns}:{}", s(t, "key")),
        name: s(t, "name").to_string(),
        kind,
        range_air_max: None,
        range_surface_max: range,
        range_land_max: None,
        mass: traced(t, "mass"),
        penetration_kinetic: None,
        penetration_shaped: None,
        published,
        ground: None,
        comms: Vec::new(),
    }
}

/// Model of the picture a combat net radio carries.
pub const CNR_QUALITY_MODEL: &str = "cnr-quality-v1";

/// cnr-quality-v1: a combat net radio (kind "combat-net-radio"), and since lot B5 an airborne or naval
/// V/UHF radio ("vuhf-radio") or an HF radio ("hf-radio"), is a voice net; one whose data mode
/// is published (a `data_rate` field) passes contact reports with their position (tactical picture:
/// digital fire requests, battle management messages), one without passes spoken reports only
/// (general location). Band: HF, VHF and UHF from the published frequencies (an HF radio without the
/// line-of-sight field is a beyond-line-of-sight means, reached through a hub); frequency hopping makes it
/// jam resistant. Its published planning range (20 to 40 km) reaches past the geometric horizon of
/// two vehicle antennas (about 14 km): no line-of-sight field, so the engine keeps it as a ground
/// wave (range only, no horizon or relief test).
fn comm(t: &Table) -> Comm {
    let txt = |f: &str| s(t.get(f).and_then(Value::as_table).unwrap_or(&Table::new()), "value").to_string();
    let cnr = matches!(s(t, "kind"), "combat-net-radio" | "vuhf-radio" | "hf-radio");
    let role = match s(t, "kind") { "tactical-data-link" => CommRole::TacticalLink, "combat-net-radio" | "vuhf-radio" | "hf-radio" => CommRole::Voice,
        "satellite-terminal" | "military-satellite-terminal" => CommRole::Satcom, _ => CommRole::Other };
    let quality = if cnr {
        let q = if t.contains_key("data_rate") { CommQuality::TacticalPicture } else { CommQuality::GeneralLocation };
        Traced::new(q, Source::Reconstructed { class: 'C', origin: CNR_QUALITY_MODEL.into() }, Confidence::Estimated)
    } else { Traced::new(CommQuality::TacticalPicture, Source::Default, Confidence::Placeholder) };
    let mut bands = Vec::new();
    if cnr {
        let (lo, hi) = (traced(t, "frequency_min").map(|x| x.value), traced(t, "frequency_max").map(|x| x.value));
        if let (Some(lo), Some(hi)) = (lo, hi) {
            if lo < 3e7 { bands.push(CommBand::Hf); }
            if lo < 3e8 && hi > 3e7 { bands.push(CommBand::Vhf); }
            if hi > 3e8 { bands.push(CommBand::Uhf); }
        }
    }
    if s(t, "kind") == "military-satellite-terminal" { bands.push(CommBand::Shf); }
    Comm {
        key: format!("dbs:comm:{}", s(t, "key")),
        name: s(t, "name").to_string(),
        // Military satellite terminals: their own family in the engine (MILSATCOM_FAMILY, lot P11.6.c).
        type_code: if s(t, "kind") == "military-satellite-terminal" { 3 } else { 0 },
        role,
        range: traced(t, "range_max"),
        channels: 1,
        quality,
        latency: Traced::new(CommLatency::Normal, Source::Default, Confidence::Placeholder),
        caps: CommCaps { line_of_sight: txt("line_of_sight") == "oui", jam_resistant: txt("frequency_hopping") == "oui", bands, ..Default::default() },
    }
}

/// Published machine-gun loads of the ground vehicles (mg-load-v1, lot B5 quater): rounds by
/// (category, heavy) where heavy is a calibre of 10 mm or more.
struct MgLoads(BTreeMap<(String, bool), Vec<u32>>);

impl MgLoads {
    fn collect(root: &Path, physics: &BTreeMap<String, PlatformPhysics>, guns: &BTreeMap<String, Table>) -> Result<MgLoads, String> {
        let mut m: BTreeMap<(String, bool), Vec<u32>> = BTreeMap::new();
        for t in read_folder(root, "platforms/ground")? {
            let key = format!("dbs:ground:{}", s(&t, "key"));
            for st in physics.get(&key).map(|ph| ph.stores.as_slice()).unwrap_or_default() {
                let Some(cal) = guns.get(&st.weapon).and_then(|g| traced(g, "caliber")).map(|c| c.value) else { continue };
                if cal <= 0.0 || cal >= 0.02 || st.count.value == 0 { continue; }
                // Published loads only (not an analogy).
                if !matches!(st.count.source, Source::Reconstructed { class: 'P', .. }) { continue; }
                m.entry((s(&t, "category").to_string(), cal >= 0.01)).or_default().push(st.count.value);
            }
        }
        Ok(MgLoads(m))
    }
    /// Median published load of the category and calibre class, else of the calibre class.
    fn median(&self, cat: &str, cal: f64) -> Option<u32> {
        let heavy = cal >= 0.01;
        let med = |v: &mut Vec<u32>| -> Option<u32> { if v.is_empty() { return None; } v.sort_unstable(); Some(v[v.len() / 2]) };
        med(&mut self.0.get(&(cat.to_string(), heavy)).cloned().unwrap_or_default())
            .or_else(|| med(&mut self.0.iter().filter(|((_, h), _)| *h == heavy).flat_map(|(_, v)| v.iter().copied()).collect()))
    }
}

/// Rounds in a machine-gun burst (mg-burst-v1, lot B5 ter, hypothesis H): a short burst of
/// about one second at the 600 to 1 200 rounds a minute of the guns of the base.
pub const MG_BURST: u32 = 10;

/// Model of the crew lookouts.
pub const LOOKOUT_MODEL: &str = "lookout-v1";

/// lookout-v1: every crew keeps a visual watch (the engine fits the same naked eye to ground
/// crews, lot P6.10). A crewed aircraft without an optical sensor gets the naked eye (×1); a ship
/// without one gets the 7×50 binoculars of its watchkeepers (×7, the magnification in the name of
/// the standard naval binoculars, Wikipedia "Binoculars"). Detection and identification ranges
/// come from the target's visual signature (visual-johnson-v1) multiplied by √zoom in the engine;
/// the 30 km ceiling is the engine default of optical sensors. Bearing accuracy 0.2°, range from
/// the eye 200 m (same as the ground crews).
fn lookouts(platforms: &mut [Platform], sensors: &mut Vec<Sensor>) -> Vec<String> {
    // A targeting pod (lot P10.97) looks down through its narrow field: the crew still keeps watch.
    let optical: Vec<String> = sensors.iter().filter(|x| x.detail.as_ref().is_none_or(|d| d.value.role != POD_ROLE))
        .filter(|x| x.kind.starts_with("visual") || x.kind.starts_with("infrared") || x.kind.starts_with("electro-optical"))
        .map(|x| x.key.clone()).collect();
    let make = |key: &str, name: &str, zoom: f64| Sensor {
        key: key.into(), name: name.into(), kind: "visual".into(), range_max: None, peak_power: None, frequency: None, reference_range: None,
        detail: Some(Traced::new(SensorDetail {
            type_code: 2003, role: 0, generation: 0, range_min: 0.0, altitude_min: 0.0, altitude_max: 0.0, altitude_min_asl: 0.0, altitude_max_asl: 0.0,
            scan_interval: 2.0, resolution_range: 200.0, resolution_height: 0.0, resolution_angle: 0.4 * storm_core::math::DEG, bearing_accuracy: 0.0,
            max_contacts: [0; 4], availability: 1.0, frequency_illuminate: None, radar: None, radar_illuminate: None, esm: None, ecm: None, sonar: None,
            visual_zoom: Some((zoom, zoom)), ir_zoom: None,
        }, Source::Reconstructed { class: 'C', origin: LOOKOUT_MODEL.into() }, Confidence::Estimated)),
    };
    let (eye, glass) = ("dbs:sensor:naked-eye", "dbs:sensor:binoculars-7x50");
    let mut lines = Vec::new();
    let (mut used_eye, mut used_glass) = (false, false);
    for p in platforms.iter_mut() {
        let crewed = p.crew.as_ref().is_none_or(|c| c.value > 0);
        if !crewed || p.sensors.iter().any(|k| optical.contains(k)) { continue; }
        let k = match p.domain { Domain::Air => { used_eye = true; eye } Domain::Surface => { used_glass = true; glass } _ => continue };
        p.sensors.push(k.into());
        p.sensors.sort();
        lines.push(format!("- **{}** : {}.", p.name, if k == eye { "œil nu" } else { "jumelles 7×50" }));
    }
    if used_eye { sensors.push(make(eye, "Œil nu (équipage)", 1.0)); }
    if used_glass { sensors.push(make(glass, "Jumelles 7×50 (veille)", 7.0)); }
    lines
}

/// Echelons of a formation of storm-dbs and their kind in the base (lot P16.6).
pub const ECHELONS: [(&str, FormationKind); 10] = [
    ("section", FormationKind::Section), ("platoon", FormationKind::Platoon), ("company", FormationKind::Company),
    ("battery", FormationKind::Battery), ("combat-group", FormationKind::CombatGroup), ("battalion", FormationKind::Battalion),
    ("squadron", FormationKind::Squadron), ("naval-group", FormationKind::Naval), ("site", FormationKind::Site),
    ("battalion-hq", FormationKind::BattalionHq),
];

/// A formation of `orbats/`: its members in order, `count` times each; a member keyed
/// `dbs:formation:<key>` is a sub-formation (lot P16.6), expanded by the scenario.
fn formation(t: &Table) -> Formation {
    let kind = ECHELONS.iter().find(|(e, _)| *e == s(t, "echelon")).map(|(_, k)| *k).unwrap_or(FormationKind::Company);
    let mut members = Vec::new();
    if let Some(a) = t.get("member").and_then(Value::as_array) {
        for m in a.iter().filter_map(Value::as_table) {
            let n = m.get("count").and_then(Value::as_table).and_then(|c| c.get("value")).and_then(Value::as_integer).unwrap_or(0);
            let k = s(m, "key");
            for _ in 0..n {
                members.push(if k.starts_with("dbs:formation:") { Member::Formation(k.to_string()) } else { Member::Platform(k.to_string()) });
            }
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

/// Platform categories flown as large airframes (airliner or business-jet derived): their fuel
/// factor is averaged apart from the combat aircraft.
const LARGE_AIRFRAMES: [&str; 5] = ["aew", "electronic-warfare", "transport", "tanker", "maritime-patrol"];

/// Load factor (g) above which a `reconnaissance` aircraft is a combat type (registry 26.63): the
/// reconnaissance jets derived from airliners or business jets (Gulfstream IV and G550, RC-135)
/// publish no load factor or one of 2.5 to 3 g, the tactical reconnaissance fighters 7 g or more.
const RECONNAISSANCE_COMBAT_G: f64 = 5.0;

/// Fuel-factor group of a jet aircraft: 1 for the large airframes (the categories of
/// `LARGE_AIRFRAMES`, and the `reconnaissance` aircraft with no published load factor above
/// `RECONNAISSANCE_COMBAT_G`), 0 for the combat aircraft (registry 26.63).
fn fuel_group(class: &str, load_factor: Option<f64>) -> usize {
    let large = LARGE_AIRFRAMES.contains(&class) || (class == "reconnaissance" && load_factor.is_none_or(|n| n <= RECONNAISSANCE_COMBAT_G));
    usize::from(large)
}

/// Aircraft without external tanks, whose published ferry range is their range on internal fuel
/// (registry 26.63): the uncrewed aircraft (categories ending in `-drone`) and the reconnaissance
/// conversions of business jets and airliners (`reconnaissance` in the large-airframe group), for
/// which the sources publish only the range of the airframe.
fn no_external_tanks(class: &str, group: usize) -> bool { class.ends_with("-drone") || (class == "reconnaissance" && group == 1) }

/// A traced boolean capability. An omitted or unknown value allows the legacy fallback.
fn laser_flag(t: &Table, field: &str) -> Result<Option<bool>, String> {
    let Some(entry) = t.get(field) else { return Ok(None) };
    match entry.get("value").and_then(Value::as_bool) {
        Some(flag) => Ok(Some(flag)),
        None if entry.get("class").and_then(Value::as_str) == Some("I") && entry.get("value").is_none() => Ok(None),
        None => Err(format!("{}: {field}.value must be a boolean", s(t, "key"))),
    }
}

/// Compiles the repository; returns the base and the gap report (markdown, French).
pub fn compile(root: &Path) -> Result<(Base, String), String> {
    let mut platforms = Vec::new();
    let mut physics = BTreeMap::new();
    let mut perf_lines = Vec::new();
    let mut other_engines: BTreeSet<String> = BTreeSet::new();
    // Lots M17-M18 (points 24.36, 24.36 ter): turboprop aircraft and turboshaft helicopters, and
    // their published shaft power (W, all engines).
    let mut turboprops: BTreeMap<String, f64> = BTreeMap::new();
    // Lot N4 (point 26.6): the helicopters with an infrared exhaust suppressor (published, class P, or by analogy, class E).
    let mut suppressed: BTreeSet<String> = BTreeSet::new();
    let mut sea_lines: Vec<String> = Vec::new();
    let mut fits: Vec<(usize, Result<Fitted, String>)> = Vec::new();
    let engines: BTreeMap<String, Table> = read_folder(root, "engines")?.into_iter().map(|t| (format!("dbs:engine:{}", s(&t, "key")), t)).collect();
    let mut report = String::from("# Compilation de storm-dbs vers le moteur\n\nGénéré par `storm-tools dbs-compile`. Base au format 22 ; chaque valeur garde sa classe (P, C, E) ; les valeurs I sont absentes.\n\n## Ce que le moteur lit et que storm-dbs ne fournit pas encore\n\nCes parties restent vides dans la base compilée ; le moteur applique alors ses valeurs par défaut, signalées comme telles.\n\n");
    for (folder, ns, domain) in FOLDERS {
        for t in read_folder(root, folder)? {
            let mut p = platform(ns, domain, &t);
            let staying = if folder == "platforms/facility" { facility(root, &t, &mut p)? } else { staying_power(&t, domain) };
            let structure = match t.get("template").and_then(Value::as_str) { Some(n) if folder == "platforms/facility" => Some(out_of_action(root, n)?), _ => None };
            physics.insert(p.key.clone(), PlatformPhysics { mass_empty: traced(&t, "mass_empty"), wing_area: traced(&t, "wing_area"), load_factor: traced(&t, "load_factor_max"), stores: Vec::new(), staying_power: staying, store_groups: Vec::new(), payload_max: traced(&t, "payload_max"), structure, loadouts: loadouts(&t), flight_deck: flight_deck(&t),
                draught: if matches!(domain, Domain::Surface | Domain::Subsurface) { traced(&t, "draught") } else { None },
                sensor_places: sensor_places(&t), helicopters: helo_deck(&t), damage_control: traced(&t, "damage_control"), transport: transport_capacity(&t) });
            if let Some(sg) = signatures(&t) { p.signatures = Some(Traced::new(sg, Source::Reconstructed { class: 'C', origin: "visual-johnson-v1, noise-ross-v1, sonar-ts-v1".into() }, Confidence::Estimated)); }
            if matches!(domain, Domain::Surface | Domain::Subsurface) {
                match sea_propulsion(&t, domain == Domain::Subsurface) {
                    Ok((e, tanks, line)) => {
                        let src = || Source::Reconstructed { class: 'C', origin: SEA_MODEL.into() };
                        p.propulsion = Some(Traced::new(e, src(), Confidence::Estimated));
                        let mut tanks = tanks;
                        // Lot M12: fuel carried for the other ships (replenishment at sea).
                        if let Some(cg) = traced(&t, "cargo_fuel").filter(|c| c.value > 0.0) { tanks.push(Tank { kind: FuelKind::Cargo, capacity: cg.value }); }
                        p.fuel = Some(Traced::new(tanks, src(), Confidence::Estimated));
                        sea_lines.push(format!("- **{}** : {line}.", p.name));
                    }
                    Err(why) => sea_lines.push(format!("- **{}** : modèle impossible, manque : {why}.", p.name)),
                }
            }
            if domain == Domain::Air {
                // ir-propeller-v1 leaves alone the aircraft declaring a jet or turboprop engine.
                if let Some((k, _)) = engine_links(&t).into_iter().next() && !engines.get(&k).is_some_and(|e| matches!(s(e, "kind"), "piston" | "electric")) {
                    other_engines.insert(p.key.clone());
                }
                // Lot M18 (point 24.36 ter): turboshaft helicopters as well.
                if let Some((k, n)) = engine_links(&t).into_iter().next() && let Some(e) = engines.get(&k).filter(|e| ir_shaft_engine(s(e, "kind")))
                    && let Some(w) = val(e, "power_max").filter(|w| *w > 0.0) {
                    turboprops.insert(p.key.clone(), w * f64::from(n.max(1)));
                    if ir_suppressor(&t) { suppressed.insert(p.key.clone()); }
                }
                p.fuel = traced(&t, "fuel_internal").map(|f| Traced { value: vec![Tank { kind: FuelKind::Aviation, capacity: f.value }], source: f.source, confidence: f.confidence });
                let rotor = fit_rotorcraft(&t, &engines);
                let (fit, origin) = if rotor.is_some() { (rotor, crate::perf::ROTOR_MODEL) } else { (fit_propeller(&p, &t, &engines), crate::perf::PROP_MODEL) };
                // Lot P17, point 24.7: a battery-electric aircraft (perf-electric-v1).
                let fit = match (fit, fit_electric(&p, &t, &engines)) {
                    (None, Some(Ok((e, tank, line)))) => {
                        p.fuel = Some(Traced::new(vec![tank], Source::Reconstructed { class: 'C', origin: crate::perf::ELECTRIC_MODEL.into() }, Confidence::Estimated));
                        p.propulsion = Some(Traced::new(vec![e], Source::Reconstructed { class: 'C', origin: crate::perf::ELECTRIC_MODEL.into() }, Confidence::Estimated));
                        perf_lines.push(format!("- **{}** : {line}.", p.name));
                        platforms.push(p);
                        continue;
                    }
                    (None, Some(Err(why))) => Some(Err(why)),
                    (fit, _) => fit,
                };
                match fit {
                    Some(Ok((e, line))) => {
                        p.propulsion = Some(Traced::new(vec![e], Source::Reconstructed { class: 'C', origin: origin.into() }, Confidence::Estimated));
                        perf_lines.push(format!("- **{}** : {line}.", p.name));
                    }
                    Some(Err(why)) => perf_lines.push(format!("- **{}** : {why}.", p.name)),
                    None => fits.push((platforms.len(), fit_aircraft(&p, &t, &engines))),
                }
            }
            platforms.push(p);
        }
    }
    // Fuel flows: recalibrated on the published range on internal fuel where there is one; the
    // others take the geometric mean of those factors within their group (combat aircraft versus
    // large airframes derived from airliners or business jets), reported. An aircraft without
    // external tanks (drones, reconnaissance conversions of business jets and airliners) is
    // recalibrated on its published ferry range instead; it stays out of the means.
    let group = |p: &Platform| fuel_group(&p.class, physics.get(&p.key).and_then(|x| x.load_factor.as_ref()).map(|n| n.value));
    let mut means = [1.0f64; 2];
    let mut counts = [0usize; 2];
    for (g, m) in means.iter_mut().enumerate() {
        let factors: Vec<f64> = fits.iter().filter(|(i, _)| group(&platforms[*i]) == g).filter_map(|(_, f)| f.as_ref().ok().and_then(|f| f.published.map(|r| f.range / r))).collect();
        counts[g] = factors.len();
        if !factors.is_empty() { *m = storm_core::math::exp(factors.iter().map(|f| storm_core::math::ln(*f)).sum::<f64>() / factors.len() as f64); }
    }
    const GROUP_NAMES: [&str; 2] = ["avions de combat", "grands porteurs"];
    for (idx, f) in &fits {
        let g = group(&platforms[*idx]);
        let p = &mut platforms[*idx];
        match f {
            Err(why) => perf_lines.push(format!("- **{}** : {why}.", p.name)),
            Ok(f) => {
                let (factor, how) = match f.published {
                    Some(r) => (f.range / r, format!("publiée {:.0} km (carburant interne)", r / 1000.0)),
                    None if no_external_tanks(&p.class, g) && f.ferry.is_some() => {
                        let r = f.ferry.unwrap_or(1.0);
                        (f.range / r, format!("convoyage publié {:.0} km retenu comme distance sur carburant interne (appareil sans réservoirs externes)", r / 1000.0))
                    }
                    // The range on internal fuel cannot exceed a published ferry range.
                    None if f.ferry.is_some_and(|r| f.range / means[g] > r) => {
                        let r = f.ferry.unwrap_or(1.0);
                        (f.range / r, format!("pas de distance publiée sur carburant interne ; le facteur moyen des {} dépasserait le convoyage publié {:.0} km, borné à celui-ci", GROUP_NAMES[g], r / 1000.0))
                    }
                    None => (means[g], format!("pas de distance publiée sur carburant interne{}, facteur moyen des {}", f.ferry.map(|r| format!(" (convoyage publié {:.0} km, réservoirs externes possibles)", r / 1000.0)).unwrap_or_default(), GROUP_NAMES[g])),
                };
                perf_lines.push(format!("- **{}** : distance du modèle {:.0} km à {:.0} m ; {how} : débits × {factor:.2}, soit {:.0} km.", p.name, f.range / 1000.0, f.alt, f.range / factor / 1000.0));
                let e = crate::perf::engine(&f.ekey, &f.ename, f.count, &f.inputs, factor);
                p.propulsion = Some(Traced::new(vec![e], Source::Reconstructed { class: 'C', origin: crate::perf::MODEL.into() }, Confidence::Estimated));
            }
        }
    }
    for g in 0..2 {
        perf_lines.push(format!("\nFacteur moyen des {} (moyenne géométrique de {} avions recalés) : {:.2}.", GROUP_NAMES[g], counts[g], means[g]));
    }
    // Infrared signature (ir-thrust-v1), once the thrust of every aircraft is known.
    let ir_lines = ir_signatures(&mut platforms, &other_engines, &turboprops);
    // Turboprops (ir-turboprop-v1, lot M17, point 24.36).
    let ir_tp_lines = ir_turboprop(&mut platforms, &turboprops, &suppressed);
    // Propeller drones (ir-propeller-v1, lot P17, point 24.9).
    let ir_prop_lines = ir_propeller(&mut platforms, &other_engines);
    // Gaps are listed once the propulsion is known.
    for p in &platforms {
        let gaps = platform_gaps(p.domain, p);
        report.push_str(&format!("- **{}** (`{}`) : {}.\n", p.name, p.key, gaps.join(" ; ")));
    }
    let mut laser = storm_data::LaserFlags::default();
    let mut sensors: Vec<Sensor> = Vec::new();
    for t in read_folder(root, "sensors")? {
        let key = format!("dbs:sensor:{}", s(&t, "key"));
        let (list, twins) = sensors_of(&t);
        if let Some(flag) = laser_flag(&t, "laser_designator")? {
            for model in &list {
                laser.designators.insert(model.key.clone(), flag);
            }
        }
        sensors.extend(list);
        // Twins (passive mode, illumination channels) go with every set carried.
        for p in platforms.iter_mut() {
            let n = p.sensors.iter().filter(|k| **k == key).count();
            for tw in &twins { for _ in 0..n { p.sensors.push(tw.clone()); } }
            p.sensors.sort();
        }
    }
    // Crew lookouts (lookout-v1) for the crewed aircraft and ships that list no optical sensor.
    let lookout_lines = lookouts(&mut platforms, &mut sensors);
    let mut weapons = Vec::new();
    for (folder, namespace) in [("weapons", "weapon"), ("munitions", "munition")] {
        for t in read_folder(root, folder)? {
            let model = weapon(namespace, &t);
            if let Some(flag) = laser_flag(&t, "laser_guided")? {
                laser.guided.insert(model.key.clone(), flag);
            }
            weapons.push(model);
        }
    }
    let comms: Vec<Comm> = read_folder(root, "comms")?.iter().map(comm).collect();
    let formations: Vec<Formation> = read_folder(root, "orbats")?.iter().map(formation).collect();
    // References that do not resolve inside the compiled base.
    let mut known: Vec<&str> = platforms.iter().map(|p| p.key.as_str()).chain(sensors.iter().map(|x| x.key.as_str()))
        .chain(weapons.iter().map(|x| x.key.as_str())).chain(comms.iter().map(|x| x.key.as_str())).collect();
    known.sort_unstable();
    let mut dangling = Vec::new();
    for p in &platforms {
        for k in p.sensors.iter().chain(&p.weapons).chain(p.comms.iter().map(|c| &c.comm).filter(|k| storm_scenario::models::control_link_model(k).is_none())) {
            if known.binary_search(&k.as_str()).is_err() { dangling.push(format!("{} → {k}", p.key)); }
        }
    }
    for f in &formations {
        for m in &f.members {
            match m {
                Member::Platform(k) if known.binary_search(&k.as_str()).is_err() => dangling.push(format!("{} → {k}", f.key)),
                Member::Formation(k) if !formations.iter().any(|g| &g.key == k) => dangling.push(format!("{} → {k}", f.key)),
                _ => {}
            }
        }
    }
    dangling.sort();
    dangling.dedup();
    report.push_str(&format!("\n## Propulsion des navires et sous-marins ({SEA_MODEL})\n\n{}\n", sea_lines.join("\n")));
    report.push_str(&format!("\n## Performances des avions ({})\n\n{}\n", crate::perf::MODEL, perf_lines.join("\n")));
    report.push_str(&format!("\n## Signature infrarouge des avions ({IR_MODEL})\n\n{}\n", ir_lines.join("\n")));
    report.push_str(&format!("\n## Signature infrarouge des drones à hélice ({IR_PROP_MODEL})\n\n{}\n", ir_prop_lines.join("\n")));
    report.push_str(&format!("\n## Signature infrarouge des turbopropulseurs ({IR_TURBOPROP_MODEL})\n\n{}\n", ir_tp_lines.join("\n")));
    report.push_str(&format!("\n## Veille optique des équipages ({LOOKOUT_MODEL})\n\n{}\n", lookout_lines.join("\n")));
    report.push_str(&format!("\n## Contenu\n\n{} plateformes, {} capteurs, {} armes et munitions, {} moyens de communication, {} formations.\n",
        platforms.len(), sensors.len(), weapons.len(), comms.len(), formations.len()));
    report.push_str("\n## Hypothèses de la version 1 (à revoir)\n\n- SER : une seule valeur reprise pour les quatre aspects (frontale des aéronefs, médiane des navires).\n- Portée de référence des radars (50 % contre 5 m²) = portée contre 1 m² × 5^¼.\n- Armes et munitions : portée publiée rangée comme portée contre la surface faute de domaine de cible dans storm-dbs.\n- Liaisons : qualité « image tactique » et latence « normale » par défaut (classe de valeur absente de storm-dbs).\n");
    if !dangling.is_empty() {
        report.push_str("\n## Références sans cible dans la base compilée\n\n");
        for d in &dangling { report.push_str(&format!("- {d}\n")); }
    }
    // Weapons: physics of munitions and guns; stores of each platform with their number.
    let mut weapon_physics: BTreeMap<String, WeaponPhysics> = BTreeMap::new();
    let mut weapon_lines = Vec::new();
    let templates = crate::weapons::Templates::load(root)?;
    for t in read_folder(root, "munitions")? {
        let tr = |f: &str| traced(&t, f);
        let (w, line) = crate::weapons::munition(&t, &tr, &templates);
        let fill = match &w.explosive_mass {
            Some(x) => format!("explosif {} kg", (x.value * 10.0).round() / 10.0),
            None => "explosif inconnu : pas de dégâts de souffle".to_string(),
        };
        // Registry 46.1: a drop tank has no charge to report.
        if w.class == Some(storm_data::WeaponClass::DropTank) { weapon_lines.push(format!("- **{}** : {line}.", s(&t, "name"))); }
        else { weapon_lines.push(format!("- **{}** : {line} ; {fill}.", s(&t, "name"))); }
        weapon_physics.insert(format!("dbs:munition:{}", s(&t, "key")), w);
    }
    let guns: BTreeMap<String, Table> = read_folder(root, "weapons")?.into_iter().map(|t| (format!("dbs:weapon:{}", s(&t, "key")), t)).collect();
    let mut gun_targets: BTreeMap<String, [bool; 4]> = BTreeMap::new();
    for (folder, _, domain) in FOLDERS {
        for t in read_folder(root, folder)? {
            // Helicopter guns fire at the ground too (lot P10.65), and at small craft on the
            // water (lot P10.105: Ka-29 against surface drones).
            let rotary = s(&t, "category").contains("helicopter");
            // P33b (TA-09): the gun of a ground air-defence vehicle (Biała, Gepard, Pantsir…) fires
            // at air targets too; before, every ground gun was a ground-only weapon.
            let air_defence = domain == Domain::Ground && s(&t, "category").contains("air-defence");
            for (k, _) in links(&t, "weapon") {
                let e = gun_targets.entry(k).or_insert([false; 4]);
                match domain { Domain::Air if rotary => { e[0] = true; e[1] = true; e[2] = true; } Domain::Air => e[0] = true, Domain::Ground if air_defence => { e[0] = true; e[2] = true; } Domain::Ground => e[2] = true, _ => { e[0] = true; e[1] = true; e[2] = true; } }
            }
        }
    }
    for (k, t) in &guns {
        let tr = |f: &str| traced(t, f);
        weapon_physics.insert(k.clone(), crate::weapons::gun(t.get("kind").and_then(|v| v.as_str()).unwrap_or(""), &tr, gun_targets.get(k).copied().unwrap_or([false, true, true, false])));
    }
    let mut store_lines = Vec::new();
    let mut nation_limits: BTreeMap<String, storm_data::NationLimits> = BTreeMap::new();
    for (folder, ns, _) in FOLDERS {
        for t in read_folder(root, folder)? {
            let key = format!("dbs:{ns}:{}", s(&t, "key"));
            let mut stores = Vec::new();
            // Shared launchers or magazines: published capacity, the default member takes it all.
            let mut groups = Vec::new();
            for g in t.get("store_group").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table) {
                let members: Vec<String> = g.get("members").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(String::from).collect();
                let Some(cap) = traced(g, "capacity") else { continue };
                let capacity = Traced { value: cap.value.max(0.0) as u32, source: cap.source, confidence: cap.confidence };
                let default = g.get("default").and_then(Value::as_str).map(String::from).or_else(|| members.first().cloned()).unwrap_or_default();
                store_lines.push(format!("- `{key}` : groupe « {} », {} emplacements partagés entre {} ; répartition donnée par le scénario, par défaut tout en `{default}`.",
                    s(g, "name"), capacity.value, members.iter().map(|m| format!("`{m}`")).collect::<Vec<_>>().join(", ")));
                groups.push(StoreGroup { key: s(g, "key").to_string(), name: s(g, "name").to_string(), capacity, members, default });
            }
            for block in ["store", "weapon"] {
                for b in t.get(block).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table) {
                    let wk = s(b, "key").to_string();
                    if let Some(g) = b.get("group").and_then(Value::as_str).and_then(|gk| groups.iter().find(|g| g.key == gk)) {
                        let count = if g.default == wk { g.capacity.clone() } else { Traced { value: 0, source: g.capacity.source.clone(), confidence: g.capacity.confidence } };
                        stores.push(StoreFit { weapon: wk, count, group: Some(g.key.clone()), arcs: 0 });
                        continue;
                    }
                    // Lot P10.106: `mounts` counts the gun mounts of a ship; each carries the gun's
                    // published magazine (or its ready rounds).
                    let per_mount = || guns.get(&wk).and_then(|g| first(g, &["magazine", "ready_rounds"]));
                    let mounted = traced(b, "mounts").and_then(|m| per_mount().map(|r| Traced { value: m.value * r.value, source: r.source, confidence: r.confidence }));
                    // A ground machine gun without a published load takes the median published
                    // load of its category (mg-load-v1, ground_kits), not one belt.
                    let ground_mg = folder == "platforms/ground" && guns.get(&wk).and_then(|g| traced(g, "caliber")).is_some_and(|c| c.value > 0.0 && c.value < 0.02);
                    let count = traced(b, "count").or(mounted).or_else(|| if ground_mg { None } else { per_mount() });
                    // Firing arcs from the mount's place on the hull (mount-arc-v1).
                    let arcs = b.get("arc").and_then(Value::as_table).and_then(|a| a.get("value")).and_then(Value::as_str).map(mount_arcs).unwrap_or(0);
                    match count {
                        Some(c) if c.value >= 1.0 => stores.push(StoreFit { weapon: wk, count: Traced { value: c.value as u32, source: c.source, confidence: c.confidence }, group: None, arcs }),
                        _ => {
                            // Compatible but number not published: kept with 0, the scenario gives it.
                            store_lines.push(if ground_mg { format!("- `{key}` → `{wk}` : dotation non publiée, médiane des dotations publiées de la catégorie (mg-load-v1).") }
                                else { format!("- `{key}` → `{wk}` : nombre non publié, dotation donnée par le scénario.") });
                            stores.push(StoreFit { weapon: wk, count: Traced { value: 0, source: Source::Reconstructed { class: 'I', origin: String::new() }, confidence: Confidence::Placeholder }, group: None, arcs });
                        }
                    }
                }
            }
            // Decoy loads computed by decoy-load-v1 when no decoy store is listed: generic cartridges.
            let decoy = |k: &str| weapon_physics.get(k).is_some_and(|w| matches!(w.class, Some(WeaponClass::Chaff | WeaponClass::Flare | WeaponClass::AcousticDecoy)));
            if !stores.iter().any(|s: &StoreFit| decoy(&s.weapon)) {
                let air = folder == "platforms/air";
                for (field, wk) in [("chaff_load", if air { "dbs:munition:chaff-cartridge" } else { "dbs:munition:naval-chaff" }), ("flare_load", "dbs:munition:flare-cartridge")] {
                    if let Some(c) = traced(&t, field).filter(|c| c.value >= 1.0) && weapon_physics.contains_key(wk) {
                        stores.push(StoreFit { weapon: wk.to_string(), count: Traced { value: c.value as u32, source: c.source, confidence: c.confidence }, group: None, arcs: 0 });
                    }
                }
            }
            if let Some(ph) = physics.get_mut(&key) { ph.stores = stores; ph.store_groups = groups; }
            // Lot P16.8: stores and configurations used by some of the platform's nations only.
            let nations_of = |b: &Table| b.get("nations").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect::<Vec<_>>());
            let mut limits = storm_data::NationLimits::default();
            for block in ["store", "weapon"] {
                for b in t.get(block).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table) {
                    if let Some(n) = nations_of(b) { limits.stores.insert(s(b, "key").to_string(), n); }
                }
            }
            for b in t.get("loadout").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table) {
                if let Some(n) = nations_of(b) { limits.loadouts.insert(s(b, "key").to_string(), n); }
            }
            if !limits.stores.is_empty() || !limits.loadouts.is_empty() {
                store_lines.push(format!("- `{key}` : emports limités à certains pays : {}.", limits.stores.iter().chain(limits.loadouts.iter())
                    .map(|(k, n)| format!("`{k}` ({})", n.join(", "))).collect::<Vec<_>>().join(", ")));
                nation_limits.insert(key.clone(), limits);
            }
        }
    }
    // Payload (lot P10.76): the published stores of each aircraft, each at its full number, set
    // against its weapon load; the scenario chooses a loadout that fits.
    let mut payload_lines = Vec::new();
    let decoy = |w: &WeaponPhysics| matches!(w.class, Some(WeaponClass::Chaff | WeaponClass::Flare | WeaponClass::AcousticDecoy));
    for (k, ph) in &physics {
        let Some(max) = ph.payload_max.as_ref().map(|m| m.value) else { continue };
        let heaviest = ph.stores.iter().filter_map(|f| weapon_physics.get(&f.weapon).filter(|w| !decoy(w)).and_then(|w| w.mass.as_ref()).map(|m| (m.value, f)))
            .map(|(m, f)| (m, f.weapon.as_str())).fold((0.0, ""), |a, b| if b.0 > a.0 { b } else { a });
        payload_lines.push(format!("- `{k}` : charge maximale {max:.0} kg{}", if heaviest.0 > 0.0 { format!(", soit {} × `{}` ({:.0} kg)", (max / heaviest.0).floor(), heaviest.1, heaviest.0) } else { String::new() }));
    }
    report.push_str(&format!("\n## Charge des aéronefs (payload-useful-load-v1 en l'absence de valeur publiée)\n\n{}\n", payload_lines.join("\n")));
    // Ground combat kits (ground-kit-v1) of the tanks and fighting vehicles.
    let kit_lines = ground_kits(root, &mut platforms, &physics, &guns, &mut weapons)?;
    // Soft ground systems (radars, launchers, trucks: no combat kit), lot P10.92: put out of action
    // and repaired like the installations.
    let soft = out_of_action(root, "ground-system")?;
    for p in platforms.iter().filter(|p| p.domain == Domain::Ground && p.ground.is_none()) {
        if let Some(ph) = physics.get_mut(&p.key) && ph.structure.is_none() { ph.structure = Some(soft.clone()); }
    }
    report.push_str(&format!("\n## Combat terrestre ({GROUND_KIT_MODEL})\n\n{}\n", kit_lines.join("\n")));
    report.push_str(&format!("\n## Armes ({}, {})\n\n{}\n\nDotations manquantes et emplacements partagés :\n\n{}\n", crate::weapons::CALIB_MODEL, crate::weapons::SEEKER_MODEL,
        weapon_lines.join("\n"), store_lines.join("\n")));
    // Functional state of the compiled base: what the engine can actually use (goal: 100 %).
    let mut fun = String::from("\n## Fonctionnalité de la base compilée\n\nObjectif : 100 % sur chaque ligne (une ligne incomplète liste ce qui manque).\n\n| Élément | Fonctionnel | Total | Manque |\n|---|---|---|---|\n");
    let row = |label: &str, ok: Vec<&str>, ko: Vec<String>| format!("| {label} | {} | {} | {} |\n", ok.len(), ok.len() + ko.len(), if ko.is_empty() { "—".into() } else { ko.join(", ") });
    for (dom, label) in [(Domain::Air, "Aéronefs qui volent (performances)"), (Domain::Surface, "Navires propulsés"), (Domain::Subsurface, "Sous-marins propulsés")] {
        let (ok, ko): (Vec<&Platform>, Vec<&Platform>) = platforms.iter().filter(|p| p.domain == dom).partition(|p| p.propulsion.is_some());
        fun.push_str(&row(label, ok.iter().map(|p| p.name.as_str()).collect(), ko.iter().map(|p| p.name.clone()).collect()));
    }
    for (prefix, label) in [("dbs:munition:", "Munitions actives (portée, cinématique ou vitesse)"), ("dbs:weapon:", "Canons actifs (portée et vitesse initiale)")] {
        let decoy = |w: &WeaponPhysics| matches!(w.class, Some(WeaponClass::Chaff | WeaponClass::Flare | WeaponClass::AcousticDecoy));
        let list: Vec<(&String, &WeaponPhysics)> = weapon_physics.iter().filter(|(k, w)| k.starts_with(prefix) && !decoy(w)).collect();
        // Indirect fire flies its lob from the range alone (lot P10.64); a contact charge goes
        // where its carrier takes it (lot P10.103 ter).
        let active = |w: &WeaponPhysics| w.class == Some(WeaponClass::Contact)
            || (w.class.is_some() && w.range_max.as_ref().is_some_and(|r| r.value > 0.0) && (w.speed.is_some() || w.class == Some(WeaponClass::Indirect)));
        let (ok, ko): (Vec<_>, Vec<_>) = list.iter().partition(|(_, w)| active(w));
        fun.push_str(&row(label, ok.iter().map(|(k, _)| k.as_str()).collect(), ko.iter().map(|(k, _)| format!("`{k}`")).collect()));
        let (ok, ko): (Vec<_>, Vec<_>) = list.iter().partition(|(_, w)| w.explosive_mass.as_ref().is_some_and(|x| x.value > 0.0));
        fun.push_str(&row(&format!("{} avec explosif", if prefix.ends_with("munition:") { "Munitions" } else { "Canons" }),
                          ok.iter().map(|(k, _)| k.as_str()).collect(), ko.iter().map(|(k, _)| format!("`{k}`")).collect()));
    }
    let decoys: Vec<&String> = weapon_physics.iter().filter(|(_, w)| matches!(w.class, Some(WeaponClass::Chaff | WeaponClass::Flare | WeaponClass::AcousticDecoy))).map(|(k, _)| k).collect();
    let (ok, ko): (Vec<&Platform>, Vec<&Platform>) = platforms.iter().filter(|p| matches!(p.domain, Domain::Air | Domain::Surface) && p.crew.as_ref().is_none_or(|c| c.value > 0)).partition(|p| physics.get(&p.key).is_some_and(|ph| ph.stores.iter().any(|s| s.count.value > 0 && decoys.contains(&&s.weapon))));
    fun.push_str(&row("Avions habités et navires dotés de leurres", ok.iter().map(|p| p.name.as_str()).collect(), ko.iter().map(|p| p.name.clone()).collect()));
    let armed: Vec<&Platform> = platforms.iter().filter(|p| !p.weapons.is_empty()).collect();
    let (ok, ko): (Vec<&&Platform>, Vec<&&Platform>) = armed.iter().partition(|p| physics.get(&p.key).is_some_and(|ph| ph.stores.iter().any(|s| s.count.value > 0)));
    fun.push_str(&row("Plateformes armées par défaut (sans liste d'emports du scénario)", ok.iter().map(|p| p.name.as_str()).collect(), ko.iter().map(|p| p.name.clone()).collect()));
    report.push_str(&fun);
    let (satellites, sat_lines) = satellites(root)?;
    report.push_str(&format!("\n## Satellites (lot P11.2, hors règle du seuil P + C)\n\n{}\n", sat_lines.join("\n")));
    let base = Base { format: BASE_FORMAT, theatre: "storm-dbs".into(), year: 2026, platforms, sensors, weapons, formations, comms, physics, weapon_physics, satellites, texts: crate::i18n::texts(root)?, nation_limits, damage_control: damage_control(root)?, laser };
    Ok((base, report))
}

/// Damage-control quality of the navies (registry 26.79, base format 27): `countries/<code>.toml`,
/// `[damage_control]`, by ISO 3166 code (the key in capitals).
fn damage_control(root: &Path) -> Result<BTreeMap<String, Traced<f64>>, String> {
    let mut out = BTreeMap::new();
    let Ok(rd) = std::fs::read_dir(root.join("countries")) else { return Ok(out) };
    let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
    paths.sort();
    for p in paths {
        let t: Table = toml::from_str(&std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?).map_err(|e| format!("{}: {e}", p.display()))?;
        let key = t.get("key").and_then(Value::as_str).unwrap_or_default().to_ascii_uppercase();
        if let Some(v) = traced(&t, "damage_control") { out.insert(key, v); }
    }
    Ok(out)
}

/// Satellite systems (lot P11.2): `platforms/space/*.toml` with their reference orbit and, since
/// base format 26 (lot diffusion 2), their CelesTrak query (`[tle]` block). The public elements
/// are no longer compiled into the base: the user downloads them (orbit file, `storm_data::orbits`;
/// for the developer, `storm-tools dbs-orbits` writes it from `orbits/AAAA-MM-JJ/`). Every system
/// must therefore be able to fly its reference orbit.
fn satellites(root: &Path) -> Result<(Vec<SatelliteSystem>, Vec<String>), String> {
    let mut out = Vec::new();
    let mut lines = Vec::new();
    for t in read_folder(root, "platforms/space")? {
        let key = s(&t, "key").to_string();
        let full = format!("dbs:satellite:{key}");
        let num = |f: &str| val(&t, f);
        let text = |f: &str| t.get(f).and_then(|v| v.get("value").and_then(Value::as_str).or_else(|| v.as_str())).unwrap_or("").to_string();
        let tle = t.get("tle");
        let strings = |f: &str| tle.and_then(|x| x.get(f)).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
        let query = TleQuery {
            group: tle.and_then(|x| x.get("group")).and_then(Value::as_str).map(str::to_string),
            names: strings("names"),
            catnr: tle.and_then(|x| x.get("catnr")).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_integer).map(|n| n as u32).collect()).unwrap_or_default(),
        };
        let sys = SatelliteSystem {
            key: full.clone(), name: s(&t, "name").to_string(), category: s(&t, "category").to_string(), mission: text("mission"),
            nations: t.get("nations").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default(),
            count: num("count").unwrap_or(1.0).round() as u32,
            planes: num("planes").unwrap_or(1.0).round().max(1.0) as u32,
            perigee: num("perigee").unwrap_or(0.0), apogee: num("apogee").or(num("perigee")).unwrap_or(0.0), inclination: num("inclination").unwrap_or(0.0),
            resolution: num("resolution"), swath: num("swath"), night_resolution: num("night_resolution"), query,
        };
        if sys.perigee <= 0.0 { return Err(format!("{full} : pas de périgée (orbite de référence impossible sans fichier d'orbites)")); }
        if sys.inclination <= 0.0 && !sys.category.contains("early-warning") && !sys.category.contains("milsatcom") {
            return Err(format!("{full} : orbite de référence sans inclinaison"));
        }
        let q = &sys.query;
        let ask = if let Some(g) = &q.group { format!("GROUP={g}") }
            else if !q.names.is_empty() { format!("NAME={}", q.names.join(", ")) }
            else if !q.catnr.is_empty() { format!("CATNR={}", q.catnr.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")) }
            else { "aucune".into() };
        lines.push(format!("- `{full}` : {} satellite(s), requête CelesTrak {ask} ; orbite de référence sans fichier d'orbites", sys.count));
        out.push(sys);
    }
    out.sort_by(|a, b| a.key.cmp(&b.key));
    Ok((out, lines))
}

/// Firing arcs of a mount from its place on the hull (mount-arc-v1), as 16 sectors of 22.5°
/// clockwise from the bow: a mount on the forecastle fires over ±157.5° about the bow (the
/// superstructure masks the 45° astern), one on the quarterdeck over ±157.5° about the stern; a
/// mount on the centreline with a clear field (vertical launcher, mast top) all round.
pub fn mount_arcs(place: &str) -> u16 {
    match place {
        "bow" => !((1u16 << 7) | (1 << 8)),
        "stern" => !(1u16 | (1 << 15)),
        "port" => (8u16..16).fold(0, |m, i| m | 1 << i),
        "starboard" => (0u16..8).fold(0, |m, i| m | 1 << i),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    /// Registry 26.63: the reconnaissance jets derived from business jets or airliners average with
    /// the large airframes, a reconnaissance fighter (7 g or more) with the combat aircraft; drones
    /// take their published ferry range as their internal range.
    #[test]
    fn fuel_groups_of_reconnaissance_aircraft_and_drones() {
        assert_eq!(fuel_group("reconnaissance", None), 1);
        assert_eq!(fuel_group("reconnaissance", Some(2.5)), 1);
        assert_eq!(fuel_group("reconnaissance", Some(7.0)), 0);
        assert_eq!(fuel_group("tanker", None), 1);
        assert_eq!(fuel_group("fighter", None), 0);
        assert_eq!(fuel_group("male-drone", None), 0);
        assert!(no_external_tanks("male-drone", 0) && no_external_tanks("tactical-drone", 0));
        assert!(no_external_tanks("reconnaissance", fuel_group("reconnaissance", None)));
        assert!(!no_external_tanks("reconnaissance", fuel_group("reconnaissance", Some(7.0))));
        assert!(!no_external_tanks("fighter", 0) && !no_external_tanks("tanker", 1) && !no_external_tanks("aew", 1));
    }

    /// Lot P17, point 24.9: a battery drone radiates far less than a piston drone of the same
    /// power; a small drone is seen in the thermal band at least as far as by eye; jets keep
    /// ir-thrust-v1.
    #[test]
    fn propeller_drones_take_the_heat_and_airframe_infrared_model() {
        let band = mwir_share(ELECTRIC_TEMP) / mwir_share(EXHAUST_TEMP);
        assert!((band - 0.0657).abs() < 0.001, "{band}");
        fn tr<T>(v: T) -> Traced<T> { Traced::new(v, Source::Default, Confidence::Estimated) }
        let all = |v: f64| Aspects { front: v, side: v, rear: v, top: v };
        let row = |c: f64| Performance { alt_min: 0.0, alt_max: 3000.0, throttle: Throttle::Cruise, speed: 30.0, consumption: c };
        let plane = |key: &str, class: &str, kind: EngineKind, thrust: Option<f64>, sfc: Option<f64>, flow: f64, visual: Option<f64>| Platform {
            key: key.into(), name: key.into(), domain: Domain::Air, class: class.into(), nations: vec![], in_service: None, length: None, width: None, height: None,
            mass: Some(tr(10.0)), crew: None, max_speed: None, rcs: None, armour: Armour::default(), sensors: vec![], weapons: vec![],
            signatures: visual.map(|v| tr(Signatures { visual_detection: Some(all(v)), ..Default::default() })), ground: None, comms: vec![],
            propulsion: Some(tr(vec![Engine { key: "e".into(), name: "e".into(), kind, count: 1, thrust_military: thrust, thrust_afterburner: None, sfc_military: sfc, sfc_afterburner: None,
                performance: vec![row(flow), row(flow), row(flow)] }])), fuel: None };
        // Fighter: 76 kN x 2.2e-5 kg/(N s) x 43 MJ/kg = 72 MW at SEEKER_REF_IR. Piston drone: 4 kW of fuel
        // power (1.4 kW in the exhaust); electric drone: 1 kW electrical.
        let mut ps = vec![plane("f", "fighter", EngineKind::Turbofan, Some(76_000.0), Some(2.2e-5), 1.0, None),
            plane("p", "male-drone", EngineKind::Piston, Some(500.0), None, 4000.0 / FUEL_LHV, Some(1.0)),
            plane("e", "male-drone", EngineKind::Electric, Some(500.0), None, 1000.0, Some(1.0)),
            plane("s", "tactical-drone", EngineKind::Electric, Some(10.0), None, 100.0, Some(600.0)),
            plane("j", "male-drone", EngineKind::Turbofan, Some(30_000.0), Some(2.0e-5), 1.0, Some(5000.0))];
        // Lot M17: a drone with no engine in the base.
        let mut bare = plane("b", "fpv-drone", EngineKind::Electric, None, None, 1.0, Some(400.0));
        bare.propulsion = None;
        ps.push(bare);
        let none = BTreeSet::new();
        ir_signatures(&mut ps, &none, &BTreeMap::new());
        let jet = ps[4].signatures.as_ref().unwrap().value.ir_detection.unwrap();
        ir_propeller(&mut ps, &none);
        let ir = |i: usize| ps[i].signatures.as_ref().unwrap().value.ir_detection.unwrap();
        let q_ref = 76_000.0 * 2.2e-5 * FUEL_LHV;
        let rp = storm_core::engine::weapons::SEEKER_REF_IR * storm_core::math::sqrt(0.35 * 4000.0 / q_ref);
        assert!((ir(1).rear - rp).abs() < 1e-6 && (ir(1).front - rp * 50.0 / 90.0).abs() < 1e-6, "{:?}", ir(1));
        // Electric: 0.19 x 0.066 of 1 kW, a tenth of the piston range or less.
        assert!(ir(2).rear < 0.12 * ir(1).rear && ir(2).rear > 5.0, "{:?} vs {:?}", ir(2), ir(1));
        // Lot M17 (point 24.36): the stored range of a small electric drone is its heat alone
        // (what a seeker locks on), far below its airframe (visual 600 m), which the engine adds
        // for thermal imagers only.
        let small = storm_core::engine::weapons::SEEKER_REF_IR * storm_core::math::sqrt(ELECTRIC_LOSS_SHARE * 100.0 * band / q_ref);
        assert!((ir(3).rear - small).abs() < 1e-6 && ir(3).rear < 100.0, "{:?}", ir(3));
        assert!(ps[3].signatures.as_ref().unwrap().value.ir_classification.unwrap().rear < 100.0);
        // No engine in the base: the airframe stands in for the unknown heat.
        assert_eq!(ir(5), all(400.0));
        // The jet drone keeps ir-thrust-v1.
        assert_eq!(ir(4), jet);
        assert!(!ir_propeller_target(&ps[0], &none) && !ir_propeller_target(&ps[4], &none));
    }

    /// Lot M17, point 24.36 (b): a turboprop's infrared range comes from the heat its exhaust
    /// rejects (ir-turboprop-v1), not from its notional propeller thrust.
    #[test]
    fn turboprops_take_the_rejected_heat_infrared_model() {
        fn tr<T>(v: T) -> Traced<T> { Traced::new(v, Source::Default, Confidence::Estimated) }
        let row = |c: f64| Performance { alt_min: 0.0, alt_max: 9000.0, throttle: Throttle::Cruise, speed: 150.0, consumption: c };
        let plane = |key: &str, class: &str, kind: EngineKind, thrust: f64, sfc: Option<f64>| Platform {
            key: key.into(), name: key.into(), domain: Domain::Air, class: class.into(), nations: vec![], in_service: None, length: None, width: None, height: None,
            mass: Some(tr(10.0)), crew: None, max_speed: None, rcs: None, armour: Armour::default(), sensors: vec![], weapons: vec![],
            signatures: None, ground: None, comms: vec![],
            propulsion: Some(tr(vec![Engine { key: "e".into(), name: "e".into(), kind, count: 1, thrust_military: Some(thrust), thrust_afterburner: None, sfc_military: sfc, sfc_afterburner: None,
                performance: vec![row(1.0), row(1.0), row(1.0)] }])), fuel: None };
        // Fighter at 72 MW of fuel power; a four-engine transport of 4 x 3.46 MW on the shaft whose
        // notional propeller thrust (51 kN) would have given ir-thrust-v1.
        let mut ps = vec![plane("f", "fighter", EngineKind::Turbofan, 76_000.0, Some(2.2e-5)), plane("c130", "transport", EngineKind::Turboprop, 51_300.0, None)];
        let tp: BTreeMap<String, f64> = [("c130".to_string(), 4.0 * 3_460_000.0)].into_iter().collect();
        ir_signatures(&mut ps, &BTreeSet::new(), &tp);
        assert!(ps[1].signatures.is_none(), "ir-thrust-v1 leaves the turboprops alone");
        ir_turboprop(&mut ps, &tp, &BTreeSet::new());
        let ir = ps[1].signatures.as_ref().unwrap().value.ir_detection.unwrap();
        let q = 4.0 * 3_460_000.0 * (1.0 - 0.28) / 0.28 * 0.9;
        assert!((turboprop_exhaust_heat(4.0 * 3_460_000.0) - q).abs() < 1e-3);
        let rear = storm_core::engine::weapons::SEEKER_REF_IR * storm_core::math::sqrt(q / (76_000.0 * 2.2e-5 * FUEL_LHV));
        assert!((ir.rear - rear).abs() < 1e-6 && (ir.front - rear * 50.0 / 90.0).abs() < 1e-6, "{ir:?}");
        // About 32 MW in the exhaust: 13 km from the rear, under a fighter's 20 km.
        assert!(ir.rear > 12_000.0 && ir.rear < 14_000.0, "{ir:?}");
        let sig = ps[1].signatures.as_ref().unwrap();
        assert!(matches!(&sig.source, Source::Reconstructed { class: 'C', origin } if origin == IR_TURBOPROP_MODEL));
    }

    /// Lot M18, point 24.36 ter: a turboshaft helicopter takes ir-turboprop-v1 from its published
    /// shaft power, well under the engine's default (7 / 14 km) and under a C-130.
    #[test]
    fn turboshaft_helicopters_take_the_turboprop_infrared_model() {
        fn tr<T>(v: T) -> Traced<T> { Traced::new(v, Source::Default, Confidence::Estimated) }
        assert!(ir_shaft_engine("turboshaft") && ir_shaft_engine("turboprop"));
        assert!(!ir_shaft_engine("turbofan") && !ir_shaft_engine("piston") && !ir_shaft_engine("electric"));
        let row = |c: f64| Performance { alt_min: 0.0, alt_max: 6000.0, throttle: Throttle::Cruise, speed: 70.0, consumption: c };
        let craft = |key: &str, class: &str, kind: EngineKind, thrust: Option<f64>, sfc: Option<f64>| Platform {
            key: key.into(), name: key.into(), domain: Domain::Air, class: class.into(), nations: vec![], in_service: None, length: None, width: None, height: None,
            mass: Some(tr(10.0)), crew: None, max_speed: None, rcs: None, armour: Armour::default(), sensors: vec![], weapons: vec![],
            signatures: None, ground: None, comms: vec![],
            propulsion: Some(tr(vec![Engine { key: "e".into(), name: "e".into(), kind, count: 2, thrust_military: thrust, thrust_afterburner: None, sfc_military: sfc, sfc_afterburner: None,
                performance: vec![row(0.1), row(0.1), row(0.1)] }])), fuel: None };
        let mut ps = vec![craft("f", "fighter", EngineKind::Turbofan, Some(76_000.0), Some(2.2e-5)), craft("heli", "attack-helicopter", EngineKind::Turboshaft, None, None),
            craft("c130", "transport", EngineKind::Turboprop, Some(51_300.0), None)];
        // A twin-engine attack helicopter of 2 x 1.4 MW on the shaft, against 4 x 3.46 MW.
        let tp: BTreeMap<String, f64> = [("heli".to_string(), 2.0 * 1_400_000.0), ("c130".to_string(), 4.0 * 3_460_000.0)].into_iter().collect();
        ir_signatures(&mut ps, &BTreeSet::new(), &tp);
        let mut sup_ps = ps.clone();
        ir_turboprop(&mut ps, &tp, &BTreeSet::new());
        let ir = |i: usize| ps[i].signatures.as_ref().unwrap().value.ir_detection.unwrap();
        // Lot N4 (point 26.6): a published exhaust suppressor halves the heat, range / sqrt(2).
        ir_turboprop(&mut sup_ps, &tp, &["heli".to_string()].into_iter().collect());
        let sup = sup_ps[1].signatures.as_ref().unwrap().value.ir_detection.unwrap();
        assert!((sup.rear - ir(1).rear * storm_core::math::sqrt(IR_SUPPRESSOR_FACTOR)).abs() < 1e-6, "{sup:?}");
        assert!((sup_ps[2].signatures.as_ref().unwrap().value.ir_detection.unwrap().rear - ir(2).rear).abs() < 1e-9);
        let t = |src: &str| src.parse::<Table>().unwrap();
        assert!(ir_suppressor(&t("[ir_suppressor]\nvalue = \"fitted\"\nclass = \"P\"\nsource = \"s\"")));
        assert!(!ir_suppressor(&t("[ir_suppressor]\nclass = \"I\"")) && !ir_suppressor(&t("key = \"x\"")));
        let rear = storm_core::engine::weapons::SEEKER_REF_IR * storm_core::math::sqrt(turboprop_exhaust_heat(2.8e6) / (76_000.0 * 2.2e-5 * FUEL_LHV));
        assert!((ir(1).rear - rear).abs() < 1e-6, "{:?}", ir(1));
        // About 6.5 MW in the exhaust: some 6 km from the rear, half a C-130's, under the default.
        assert!(ir(1).rear > 5_000.0 && ir(1).rear < 7_000.0 && ir(1).rear < 0.5 * ir(2).rear + 1.0, "{:?}", ir(1));
        assert!(ir(1).front < 7_000.0 && ir(1).rear < 14_000.0);
        assert!(matches!(&ps[1].signatures.as_ref().unwrap().source, Source::Reconstructed { class: 'C', origin } if origin == IR_TURBOPROP_MODEL));
    }

    #[test]
    fn mount_arcs_mask_the_superstructure() {
        // Bow mount: blind over the two sectors either side of astern only.
        assert_eq!(super::mount_arcs("bow").count_ones(), 14);
        assert!(super::mount_arcs("bow") & 1 != 0 && super::mount_arcs("bow") & (1 << 8) == 0);
        assert!(super::mount_arcs("stern") & (1 << 8) != 0 && super::mount_arcs("stern") & 1 == 0);
        assert_eq!(super::mount_arcs("port") | super::mount_arcs("starboard"), u16::MAX);
        assert_eq!(super::mount_arcs("all"), 0);
    }

    use super::*;

    #[test]
    fn an_unmanned_underwater_vehicle_gets_a_battery_plant_from_its_energy() {
        let f = |k: &str, v: f64| format!("[{k}]\nvalue = {v}\nunit = \"x\"\nclass = \"P\"\nsource = \"x\"\n");
        let base = format!("key = \"u\"\ncategory = \"unmanned-underwater-vehicle\"\n{}{}{}{}{}", f("beam", 0.19), f("speed_max_submerged", 2.31),
            f("range_submerged", 67000.0), f("endurance", 36000.0), f("depth_operational", 100.0));
        // Without a battery energy (storm-dbs today): no plant, as before.
        let t: Table = base.parse().unwrap();
        assert!(sea_propulsion(&t, true).unwrap_err().contains("battery_energy"));
        // With it: one electric plant, one lithium-ion store, rows from the surface to 100 m.
        let t: Table = format!("{base}[battery_energy]\nvalue = 4.3e6\nunit = \"J\"\nclass = \"C\"\nmodel = \"uuv-battery-v1\"\n").parse().unwrap();
        let (engines, tanks, _) = sea_propulsion(&t, true).unwrap();
        assert_eq!((engines.len(), engines[0].kind, tanks.len(), tanks[0].kind), (1, EngineKind::Electric, 1, FuelKind::LithiumIon));
        assert!(tanks[0].capacity >= 4.3e6 && tanks[0].capacity < 4.3e6 * 1.05);
        assert!(engines[0].performance.iter().all(|r| r.alt_min == -100.0 && r.alt_max == 0.0 && r.consumption > 0.0));
        assert_eq!(engines[0].performance.last().map(|r| (r.speed, r.throttle)), Some((2.31, Throttle::Flank)));
        // The scenario's naval model keeps the published endurance at the published speed.
        let mut p = platform("subsurface", Domain::Subsurface, &t);
        p.propulsion = Some(Traced::new(engines, Source::Default, Confidence::Estimated));
        p.fuel = Some(Traced::new(tanks, Source::Default, Confidence::Estimated));
        let m = storm_scenario::models::sea_model(&p).unwrap();
        assert!(m.submarine && m.lithium && m.max_depth == -100.0);
        let v = 67000.0 / 36000.0;
        let mut s = storm_core::naval::SeaState { v, h: -50.0, hdg: 0.0, fuel: 0.0, battery: m.battery_max, aip: 0.0, vs: 0.0 };
        let c = storm_core::naval::SeaControl { speed: v, depth: -50.0, hdg: 0.0 };
        let mut secs = 0.0_f64;
        while s.battery > 0.0 && secs < 72.0 * 3600.0 { s = storm_core::naval::step(&m, &s, &c, 0.0, 1.0); secs += 1.0; }
        assert!((secs - 36000.0).abs() < 120.0, "{secs}");
    }

    #[test]
    fn an_aip_submarine_gets_an_air_independent_plant_and_a_battery_of_its_own() {
        // Registry 27.9: a Gotland-like boat, 14 days at 5 kn on AIP, 400 nm at 4 kn on battery.
        let f = |k: &str, v: f64| format!("[{k}]\nvalue = {v}\nunit = \"x\"\nclass = \"P\"\nsource = \"x\"\n");
        let kt = 0.514_444;
        let (power, vb, va, days) = (2.71e6, 20.0 * kt, 5.0 * kt, 14.0);
        let energy = power * storm_core::math::pow(va / vb, 3.0) * days * 86_400.0;
        let base = format!("key = \"g\"\ncategory = \"ssk\"\n{}{}{}{}{}{}{}{}{}",
            f("power", power), f("speed_max_submerged", vb), f("depth_operational", 150.0), f("range_submerged", 3.1e6), f("range_submerged_speed", va),
            f("range_snorkel", 1.0e7), f("range_snorkel_speed", 4.37), f("range_battery", 740_800.0), f("range_battery_speed", 4.0 * kt));
        // Without AIP data: the battery from range_battery, no AIP plant.
        let t: Table = base.parse().unwrap();
        let (engines, _, _) = sea_propulsion(&t, true).unwrap();
        assert!(!engines.iter().any(|e| e.kind == EngineKind::AirIndependent));
        // AIP type without its store: refused until dbs-compute has run.
        let typed = format!("{base}[aip_type]\nvalue = \"stirling\"\nclass = \"P\"\nsource = \"x\"\n{}", f("aip_speed", va));
        assert!(sea_propulsion(&typed.parse().unwrap(), true).unwrap_err().contains("aip_energy"));
        let t: Table = format!("{typed}{}", f("aip_energy", energy)).parse().unwrap();
        let (engines, tanks, line) = sea_propulsion(&t, true).unwrap();
        assert!(line.contains("AIP stirling"), "{line}");
        let aip = engines.iter().find(|e| e.kind == EngineKind::AirIndependent).unwrap();
        assert_eq!(aip.key, "sea-perf:aip:stirling");
        assert_eq!(aip.performance.last().map(|r| r.speed), Some(va));
        assert!(tanks.iter().any(|k| k.kind == FuelKind::AirIndependent && k.capacity == energy));
        // Battery: 400 nm at 4 kn, not the AIP range.
        let battery = tanks.iter().find(|k| k.kind == FuelKind::Battery).unwrap().capacity;
        assert!((battery - power * storm_core::math::pow(4.0 / 20.0, 3.0) * 740_800.0 / (4.0 * kt)).abs() < 1.0);
        // The naval model: 14 days at 5 kn on the AIP store, the battery untouched.
        let mut p = platform("subsurface", Domain::Subsurface, &t);
        p.propulsion = Some(Traced::new(engines, Source::Default, Confidence::Estimated));
        p.fuel = Some(Traced::new(tanks, Source::Default, Confidence::Estimated));
        let m = storm_scenario::models::sea_model(&p).unwrap();
        assert!(m.aip_max == energy && m.battery_max == battery);
        let mut s = storm_core::naval::SeaState { v: va, h: -100.0, hdg: 0.0, fuel: m.fuel_max, battery: m.battery_max, aip: m.aip_max, vs: 0.0 };
        let c = storm_core::naval::SeaControl { speed: va, depth: -100.0, hdg: 0.0 };
        let mut secs = 0.0_f64;
        while s.aip > 0.0 && secs < 30.0 * 86_400.0 { s = storm_core::naval::step(&m, &s, &c, 0.0, 60.0); secs += 60.0; }
        assert!((secs / 86_400.0 - days).abs() < 0.01 && s.battery == m.battery_max, "{} days", secs / 86_400.0);
        // A published AIP power raises the plant's top speed (cube law), never above the boat's.
        let t: Table = format!("{typed}{}{}", f("aip_energy", energy), f("aip_power", 150_000.0)).parse().unwrap();
        let (engines, _, _) = sea_propulsion(&t, true).unwrap();
        let top = engines.iter().find(|e| e.kind == EngineKind::AirIndependent).unwrap().performance.last().unwrap().speed;
        assert!((top - vb * storm_core::math::pow(150_000.0 / power, 1.0 / 3.0)).abs() < 1e-9 && top > va && top < vb);
    }

    #[test]
    fn a_nuclear_submarine_has_one_reactor_plant_and_no_store() {
        let f = |k: &str, v: f64| format!("[{k}]\nvalue = {v}\nunit = \"x\"\nclass = \"P\"\nsource = \"x\"\n");
        let t: Table = format!("key = \"n\"\ncategory = \"ssn\"\n{}{}{}", f("power", 2.0e7), f("speed_max_submerged", 12.86), f("depth_operational", 350.0)).parse().unwrap();
        let (engines, tanks, _) = sea_propulsion(&t, true).unwrap();
        assert_eq!(engines.len(), 1);
        assert_eq!(engines[0].kind, EngineKind::Nuclear);
        assert!(tanks.is_empty());
        assert!(engines[0].performance.iter().all(|r| r.alt_min == -350.0 && r.alt_max == 0.0));
        // A nuclear surface ship (propulsion "nuclear") needs no published range either.
        let c: Table = format!("key = \"c\"\ncategory = \"aircraft-carrier\"\n[propulsion]\nvalue = \"nuclear\"\nclass = \"P\"\nsource = \"x\"\n{}{}", f("power", 6.1e7), f("speed_max", 13.89)).parse().unwrap();
        let (engines, tanks, _) = sea_propulsion(&c, false).unwrap();
        assert_eq!(engines[0].kind, EngineKind::Nuclear);
        assert!(tanks.is_empty() && engines[0].performance.iter().all(|r| r.alt_min == 0.0));
    }

    #[test]
    fn sensor_kits_sonar_twin_irst_zoom_and_illumination() {
        let t: Table = "key = \"s\"\nname = \"S\"\nkind = \"sonar-bow\"\n[source_level]\nvalue = 235.0\nunit = \"dB\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        let (list, twins) = sensors_of(&t);
        assert_eq!(twins, vec!["dbs:sensor:s-passive".to_string()]);
        let d = &list[0].detail.as_ref().unwrap().value;
        assert_eq!((d.type_code, d.sonar.unwrap().source_level_db), (5003, 235.0));
        assert_eq!(list[1].detail.as_ref().unwrap().value.type_code, 5001);
        assert_eq!(list[0].range_max.as_ref().unwrap().value, SONAR_REACH_HULL);
        // Lot H1 (point 1.3): unpublished dipping sonar 18 dB under the SQS-53C, RWR sensitivity.
        let t: Table = "key = \"d\"\nname = \"D\"\nkind = \"sonar-dipping\"\n".parse().unwrap();
        assert_eq!(sensors_of(&t).0[0].detail.as_ref().unwrap().value.sonar.unwrap().source_level_db, 217.0);
        let t: Table = "key = \"e\"\nname = \"E\"\nkind = \"esm-airborne\"\n".parse().unwrap();
        assert_eq!(sensors_of(&t).0[0].detail.as_ref().unwrap().value.esm.unwrap().sensitivity_db, -65.0);
        let t: Table = "key = \"i\"\nname = \"I\"\nkind = \"irst\"\n[range_rear]\nvalue = 90000.0\nunit = \"m\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        let (list, _) = sensors_of(&t);
        let z = list[0].detail.as_ref().unwrap().value.ir_zoom.unwrap().0;
        assert!((z - 20.25).abs() < 1e-9, "{z}");
        let t: Table = "key = \"r\"\nname = \"R\"\nkind = \"radar-naval-multifunction\"\n[illumination_channels]\nvalue = 16\nunit = \"1\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        let (list, twins) = sensors_of(&t);
        assert!(list[0].detail.is_none(), "the radar itself keeps its physical model");
        assert_eq!((twins.len(), list[1].detail.as_ref().unwrap().value.max_contacts[3]), (1, 16));
    }

    #[test]
    fn jammers_carry_their_ecm_parameters() {
        let q = |f: &str, v: f64, u: &str| format!("[{f}]\nvalue = {v:e}\nunit = \"{u}\"\nclass = \"C\"\nmodel = \"ecm-v1\"\ninputs = []\n");
        let t: Table = format!("key = \"k\"\nname = \"K\"\nkind = \"radar-jammer\"\n{}{}{}{}{}", q("frequency_min", 8e9, "Hz"), q("frequency_max", 18e9, "Hz"),
            q("jam_peak_power", 1000.0, "W"), q("jam_gain", 10.0, "dB"), q("jam_bandwidth", 1e9, "Hz")).parse().unwrap();
        let s = &sensors_of(&t).0[0];
        let d = &s.detail.as_ref().unwrap().value;
        assert_eq!(d.type_code, ECM_CODE);
        assert_eq!(d.ecm, Some(EcmParams { gain_db: 10.0, peak_power: 1000.0, bandwidth: 1e6, targets: 1, pok_reduction: 0.0 }));
        assert_eq!(s.frequency.as_ref().unwrap().value, (8e9, 18e9));
        assert_eq!(s.detail.as_ref().unwrap().source, Source::Reconstructed { class: 'C', origin: "ecm-v1".into() });
        let t: Table = format!("key = \"b\"\nname = \"B\"\nkind = \"comms-jammer\"\n{}{}{}", q("frequency_min", 3e6, "Hz"), q("frequency_max", 3e9, "Hz"),
            q("jam_erp", 312.5, "W")).parse().unwrap();
        let s = &sensors_of(&t).0[0];
        let e = s.detail.as_ref().unwrap().value.ecm.unwrap();
        assert_eq!((e.peak_power, e.gain_db, e.bandwidth), (312.5, 0.0, (3e9 - 3e6) / 1e3));
        assert_eq!(s.frequency.as_ref().unwrap().value, (3e6, 3e9));
        // Without its jamming fields a jammer stays inert (no ecm), as before lot P24.
        let t: Table = format!("key = \"h\"\nname = \"H\"\nkind = \"hf-comms-jammer\"\n{}", q("frequency_max", 3e7, "Hz")).parse().unwrap();
        assert!(sensors_of(&t).0[0].detail.is_none());
    }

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
        let b = Base { format: BASE_FORMAT, theatre: "t".into(), year: 2026, platforms: vec![p], sensors: vec![], weapons: vec![], formations: vec![], comms: vec![], physics: Default::default(), weapon_physics: Default::default(), satellites: vec![], texts: Default::default(), nation_limits: Default::default(), damage_control: Default::default(), laser: Default::default() };
        assert_eq!(Base::from_bytes(&b.to_bytes()).unwrap(), b);
    }
}


#[cfg(test)]
mod laser_tests {
    use super::*;

    #[test]
    fn p37b_parses_traced_laser_flags_from_the_catalogue() {
        for field in ["laser_guided", "laser_designator"] {
            let table: Table = format!("[{field}]\nvalue = true\nclass = \"P\"").parse().unwrap();
            assert_eq!(laser_flag(&table, field).unwrap(), Some(true));
        }
        let table: Table = "[laser_guided]\nvalue = false\nclass = \"P\"".parse().unwrap();
        assert_eq!(laser_flag(&table, "laser_guided").unwrap(), Some(false));
        assert_eq!(laser_flag(&table, "laser_designator").unwrap(), None);
    }
}
