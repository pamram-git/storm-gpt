//! Calculation models of STORM for the class C values of storm-dbs (lot P10.2).
//!
//! A class C value is never typed by hand: `storm-tools dbs-compute <storm-dbs>` derives it from
//! published values (class P, or E) of the same object with one of the models below, and writes it
//! back into the object file with the model identifier and the names of its inputs. Running the
//! command twice gives the same files (deterministic arithmetic through `storm_core::math`).

use std::path::Path;
use storm_core::math;
use toml::{Table, Value};

/// A model: identifier written in the files, and what it computes.
pub struct Model {
    pub id: &'static str,
    pub doc: &'static str,
}

pub const MODELS: [Model; 12] = [
    Model {
        id: "radar-range-norm-v1",
        doc: "Detection range of a radar against a 1 m2 target, from a published range against a reference \
              target of known radar cross-section: R(1 m2) = R(ref) * (1 / RCS(ref))^(1/4) (radar equation, \
              same radar and same conditions).",
    },
    Model {
        id: "rcs-ship-skolnik-v1",
        doc: "Median radar cross-section of a ship at grazing incidence, Skolnik's empirical formula \
              (NRL Memorandum Report 2548, 1973; IEEE Trans. AES, 1974): RCS = 52 * f^(1/2) * D^(3/2), \
              RCS in m2, f in MHz, D in kilotons; given at 3 GHz (S band). Fitted on conventional warships \
              of 2 to 17 kt; not applied to hulls designed for low radar signature.",
    },
    Model {
        id: "rcs-air-size-v1",
        doc: "Frontal radar cross-section of a conventional aircraft from its length, interpolated (log-log) \
              between published typical values (MIT Lincoln Laboratory, Introduction to Radar Systems, \
              'Examples of radar cross sections'): small single-engine aircraft 1 m2, four-passenger jet \
              2 m2, large fighter 6 m2, medium jet airliner 40 m2, jumbo jet 100 m2, placed at the length \
              of a representative type (8.3, 14.5, 19.4, 30.5 and 70.7 m); RCS proportional to the square \
              of the length outside that span. Version 1: size only, no shape, intakes or external stores.",
    },
    Model {
        id: "rcs-lo-v1",
        doc: "Low-observable platforms: conventional cross-section (rcs-air-size-v1 or rcs-ship-skolnik-v1) \
              reduced by a fixed amount per signature class: aircraft generation-5 -33 dB (calibrated on the \
              publicly quoted order of magnitude of -30 dBsm for the F-35), naval-stealth -20 dB (designer's \
              public claim of a 99 % reduction for the Visby).",
    },
    Model {
        id: "fuel-per-distance-v1",
        doc: "Average fuel burn per distance of an aircraft: internal fuel divided by the published range \
              flown on that fuel (ferry range if published, otherwise range at altitude or at sea level; never a \
              combat radius). Version 1: one average figure, no dependence on speed, \
              altitude or load.",
    },
    Model {
        id: "visual-johnson-v1",
        doc: "Maximum visual detection range in clear daylight and good contrast: R = D / theta, D the \
              critical (smallest presented) dimension, here the height, theta = 2 arcmin, one cycle at the \
              30 cycles per degree of normal visual acuity (20/20 vision resolves 1 arcmin), with the \
              Johnson criterion of about one cycle across the critical dimension for detection. Version 1: \
              no contrast, atmosphere, background or aspect.",
    },
    Model {
        id: "noise-ross-v1",
        doc: "Radiated noise spectrum level of a surface ship at 1 kHz and 10 knots, Ross's empirical model \
              (Mechanics of Underwater Noise, Pergamon, 1976, ch. 8, as restated in Chalmers report 232045): \
              S(f) = 154 - 20 log10 f + 60 log10(V / 10 kn) + 9 log10 DT, dB re 1 uPa^2/Hz at 1 m, f in Hz, \
              DT displacement in tonnes. Fitted on cavitating propellers at service speed, above 100 Hz. \
              Stored at the reference point (1 kHz, 10 kn); the engine scales with speed and frequency. \
              Not applied to submerged submarines.",
    },
    Model {
        id: "explosive-fraction-v1",
        doc: "Explosive fill of a munition whose fill is not published: warhead mass times the mean ratio \
              explosive / warhead of the munitions of the same family whose two masses are published (class P) \
              in storm-dbs. Families: torpedo (bulk charge), anti-air missile (air-to-air and surface-to-air, \
              fragmentation or rod), strike missile (anti-ship and land-attack, penetrating or blast). \
              The ratio is recomputed from the repository at each run, so a newly published fill refines it.",
    },
    Model {
        id: "warhead-fraction-v1",
        doc: "Warhead mass of a munition whose warhead is not published: launch mass times the mean ratio \
              warhead / launch mass of the munitions of the same family (as explosive-fraction-v1) whose two \
              masses are published in storm-dbs; recomputed at each run.",
    },
    Model {
        id: "torpedo-density-v1",
        doc: "Mass of a torpedo whose mass is not published: mean density of the torpedoes whose mass, \
              diameter and length are published in storm-dbs, times the volume of the cylinder of the same \
              diameter and length (a torpedo is a cylinder close to neutral buoyancy, about 1.3 t/m3).",
    },
    Model {
        id: "shell-fill-v1",
        doc: "Explosive fill of the high-explosive shell of a gun whose fill is not published: k d^3, d the \
              calibre, k the geometric mean of fill / d^3 over the guns whose HE fill is published in storm-dbs \
              (geometric similarity of shells: mass and fill grow as the cube of the calibre).",
    },
    Model {
        id: "load-factor-category-v1",
        doc: "Limit manoeuvring load factor of an aircraft built on an airliner or business-jet airframe \
              (categories aew, electronic-warfare, transport, tanker, maritime-patrol), from the transport \
              category rule (14 CFR 25.337(b), CS 25.337(b)): n = 2.1 + 24000 / (W + 10000), W the maximum \
              take-off weight in pounds, not less than 2.5 and not more than 3.8.",
    },
];

/// Platform categories built on transport-category airframes (load-factor-category-v1).
const TRANSPORT_AIRFRAMES: [&str; 5] = ["aew", "electronic-warfare", "transport", "tanker", "maritime-patrol"];

/// Representative lengths (m) and typical frontal cross-sections (m2) of rcs-air-size-v1.
const AIR_RCS_TABLE: [(f64, f64); 5] = [(8.3, 1.0), (14.5, 2.0), (19.4, 6.0), (30.5, 40.0), (70.7, 100.0)];

/// Reduction (dB) of rcs-lo-v1 by signature class.
fn lo_reduction_db(class: &str) -> Option<f64> {
    match class {
        "generation-5" => Some(33.0),
        "naval-stealth" => Some(20.0),
        _ => None,
    }
}

fn text<'a>(t: &'a Table, field: &str) -> Option<&'a str> {
    let q = t.get(field)?.as_table()?;
    if q.get("class")?.as_str()? != "P" { return None; }
    q.get("value")?.as_str()
}

fn db_factor(db: f64) -> f64 { math::pow(10.0, -db / 10.0) }

/// Reference frequency of the stored ship cross-sections (S band).
pub const SHIP_RCS_REF_MHZ: f64 = 3000.0;


pub fn known(id: &str) -> bool { MODELS.iter().any(|m| m.id == id) }

/// One computed value, ready to be written as a traced table.
#[derive(Debug, Clone, PartialEq)]
pub struct Computed {
    pub field: &'static str,
    pub value: f64,
    pub unit: &'static str,
    pub model: &'static str,
    pub inputs: Vec<&'static str>,
    pub note: String,
}

/// Value of a traced quantity usable as a model input: classes P, E and C.
fn num(t: &Table, field: &str) -> Option<f64> {
    let q = t.get(field)?.as_table()?;
    match q.get("class")?.as_str()? {
        "P" | "E" | "C" => {}
        _ => return None,
    }
    match q.get("value")? {
        Value::Float(f) => Some(*f),
        Value::Integer(i) => Some(*i as f64),
        _ => None,
    }
}

/// radar-range-norm-v1: range against 1 m2.
fn radar_range_norm(t: &Table) -> Option<Computed> {
    let r = num(t, "range_max")?;
    let rcs = num(t, "range_ref_rcs")?;
    if r <= 0.0 || rcs <= 0.0 { return None; }
    let v = r * math::pow(1.0 / rcs, 0.25);
    Some(Computed {
        field: "range_1m2",
        value: (v / 100.0).round() * 100.0,
        unit: "m",
        model: MODELS[0].id,
        inputs: vec!["range_max", "range_ref_rcs"],
        note: "portée contre 1 m2 déduite de la portée publiée et de sa cible de référence, arrondie à 100 m".into(),
    })
}

/// rcs-ship-skolnik-v1: median cross-section of a ship (surfaced submarine: surfaced displacement).
fn rcs_ship(t: &Table, field_disp: &'static str) -> Option<Computed> {
    let kt = num(t, field_disp)? / 1.0e6; // kg -> kilotons
    if kt <= 0.0 { return None; }
    let v = 52.0 * math::sqrt(SHIP_RCS_REF_MHZ) * math::pow(kt, 1.5);
    let mut note = "médiane à incidence rasante, à 3 GHz ; varie comme la racine de la fréquence".to_string();
    if !(2.0..=17.0).contains(&kt) { note.push_str(" ; déplacement hors du domaine d'ajustement (2 à 17 kt)"); }
    if field_disp == "displacement_surfaced" { note.push_str(" ; sous-marin en surface seulement"); }
    let (v, model, inputs) = match text(t, "low_observable").and_then(|c| lo_reduction_db(c).map(|d| (c, d))) {
        Some((c, d)) => {
            note.push_str(&format!(" ; réduite de {d} dB (classe de signature {c})"));
            (v * db_factor(d), MODELS[3].id, vec![field_disp, "low_observable"])
        }
        None => (v, MODELS[1].id, vec![field_disp]),
    };
    Some(Computed { field: "rcs_mean", value: round_sig(v), unit: "m2", model, inputs, note })
}

/// Round to 3 significant digits (cross-sections span ten orders of magnitude).
fn round_sig(v: f64) -> f64 {
    if v <= 0.0 { return 0.0; }
    let e = math::log10(v).floor() as i32 - 2;
    let scale = math::pow(10.0, e as f64);
    let r = (v / scale).round() * scale;
    // Re-parse through a short decimal to avoid binary noise in the files.
    format!("{r:.*}", (-e).max(0) as usize).parse().unwrap_or(r)
}

/// rcs-air-size-v1 (and rcs-lo-v1): frontal cross-section of an aircraft.
fn rcs_air(t: &Table) -> Option<Computed> {
    let l = num(t, "length")?;
    if l <= 0.0 { return None; }
    let ln = math::ln;
    let tab = AIR_RCS_TABLE;
    let v = if l <= tab[0].0 {
        tab[0].1 * math::sq(l / tab[0].0)
    } else if l >= tab[4].0 {
        tab[4].1 * math::sq(l / tab[4].0)
    } else {
        let i = (0..4).find(|&i| l <= tab[i + 1].0).unwrap_or(3);
        let (l0, s0) = tab[i];
        let (l1, s1) = tab[i + 1];
        let k = (ln(l) - ln(l0)) / (ln(l1) - ln(l0));
        math::exp(ln(s0) + k * (ln(s1) - ln(s0)))
    };
    let mut note = "SER frontale d'un aéronef classique d'après sa longueur (version 1 : taille seule)".to_string();
    let (v, model, inputs) = match text(t, "low_observable").and_then(|c| lo_reduction_db(c).map(|d| (c, d))) {
        Some((c, d)) => {
            note.push_str(&format!(" ; réduite de {d} dB (classe de signature {c})"));
            (v * db_factor(d), MODELS[3].id, vec!["length", "low_observable"])
        }
        None => (v, MODELS[2].id, vec!["length"]),
    };
    Some(Computed { field: "rcs_front", value: round_sig(v), unit: "m2", model, inputs, note })
}

/// fuel-per-distance-v1: average fuel burn per metre.
fn fuel_per_distance(t: &Table) -> Option<Computed> {
    let fuel = num(t, "fuel_internal")?;
    let (field, r) = ["range_ferry", "range_internal_altitude", "range_internal_sea_level"]
        .into_iter().find_map(|f| num(t, f).map(|r| (f, r)))?;
    if fuel <= 0.0 || r <= 0.0 { return None; }
    Some(Computed {
        field: "fuel_per_distance",
        value: round_sig(fuel / r),
        unit: "kg/m",
        model: MODELS[4].id,
        inputs: vec!["fuel_internal", field],
        note: format!("consommation moyenne sur {field}"),
    })
}

/// Angle of one resolvable cycle for the naked eye (2 arcmin), in radians.
const EYE_CYCLE_RAD: f64 = 2.0 / 60.0 * std::f64::consts::PI / 180.0;

/// visual-johnson-v1: visual detection range from the height.
fn visual_detection(t: &Table) -> Option<Computed> {
    let h = num(t, "height")?;
    if h <= 0.0 { return None; }
    Some(Computed {
        field: "visual_range",
        value: (h / EYE_CYCLE_RAD / 100.0).round() * 100.0,
        unit: "m",
        model: MODELS[5].id,
        inputs: vec!["height"],
        note: "portée maximale de détection à l'œil nu, temps clair et bon contraste, arrondie à 100 m".into(),
    })
}

/// noise-ross-v1: radiated noise spectrum level of a surface ship at 1 kHz, 10 knots.
fn noise_ross(t: &Table) -> Option<Computed> {
    let tonnes = num(t, "displacement_full")? / 1000.0;
    if tonnes <= 0.0 { return None; }
    let v = 154.0 - 20.0 * math::log10(1000.0) + 9.0 * math::log10(tonnes);
    Some(Computed {
        field: "noise_spectrum_1khz",
        value: (v * 10.0).round() / 10.0,
        unit: "dB",
        model: MODELS[6].id,
        inputs: vec!["displacement_full"],
        note: "niveau spectral re 1 µPa²/Hz à 1 m, à 1 kHz et 10 nœuds ; varie en +60 log(V/10 nœuds) et −20 log f ; hélice cavitante".into(),
    })
}

/// Family of a munition for explosive-fraction-v1, from its kind.
fn warhead_family(t: &Table) -> Option<&'static str> {
    let kind = t.get("kind")?.as_str()?;
    if kind.contains("torpedo") { return Some("torpedo"); }
    match kind {
        "air-to-air-missile" | "surface-to-air-missile" => Some("anti-air"),
        "anti-ship-missile" | "land-attack-cruise-missile" => Some("strike"),
        _ => None,
    }
}

/// Published fill ratio of a munition (both masses class P).
fn published_ratio(t: &Table) -> Option<f64> {
    let pub_num = |f: &str| -> Option<f64> {
        let q = t.get(f)?.as_table()?;
        if q.get("class")?.as_str()? != "P" { return None; }
        match q.get("value")? { Value::Float(x) => Some(*x), Value::Integer(i) => Some(*i as f64), _ => None }
    };
    let w = pub_num("warhead_mass")?;
    let e = pub_num("explosive_mass")?;
    (w > 0.0).then(|| e / w)
}

/// Reference ratios by family: (mean ratio, keys of the reference munitions), in key order.
pub type Fractions = std::collections::BTreeMap<&'static str, (f64, Vec<String>)>;

pub fn explosive_fractions(munitions: &[(String, Table)]) -> Fractions {
    let mut acc: std::collections::BTreeMap<&'static str, (f64, Vec<String>)> = Default::default();
    for (key, t) in munitions {
        if let (Some(f), Some(r)) = (warhead_family(t), published_ratio(t)) {
            let e = acc.entry(f).or_default();
            e.0 += r;
            e.1.push(key.clone());
        }
    }
    acc.into_iter().map(|(f, (sum, keys))| (f, (sum / keys.len() as f64, keys))).collect()
}

/// A value usable as a published reference: class P only.
fn pub_val(t: &Table, f: &str) -> Option<f64> {
    let q = t.get(f)?.as_table()?;
    if q.get("class")?.as_str()? != "P" { return None; }
    match q.get("value")? { Value::Float(x) => Some(*x), Value::Integer(i) => Some(*i as f64), _ => None }
}

/// True when the field may receive a computed value: absent, unknown (I) or already computed (C).
fn open_field(t: &Table, f: &str) -> bool {
    matches!(t.get(f).and_then(Value::as_table).and_then(|q| q.get("class")).and_then(Value::as_str), None | Some("I") | Some("C"))
}

/// Mean warhead / launch mass ratio by family, from the published pairs.
pub fn warhead_fractions(munitions: &[(String, Table)]) -> Fractions {
    let mut acc: std::collections::BTreeMap<&'static str, (f64, Vec<String>)> = Default::default();
    for (key, t) in munitions {
        if let (Some(f), Some(w), Some(m)) = (warhead_family(t), pub_val(t, "warhead_mass"), pub_val(t, "mass")) && m > 0.0 {
            let e = acc.entry(f).or_default();
            e.0 += w / m;
            e.1.push(key.clone());
        }
    }
    acc.into_iter().map(|(f, (sum, keys))| (f, (sum / keys.len() as f64, keys))).collect()
}

/// warhead-fraction-v1.
pub fn warhead_fill(t: &Table, fr: &Fractions) -> Option<Computed> {
    if !open_field(t, "warhead_mass") { return None; }
    let m = num(t, "mass")?;
    let (ratio, refs) = fr.get(warhead_family(t)?)?;
    if m <= 0.0 { return None; }
    let pct = (ratio * 1000.0).round() / 10.0;
    Some(Computed {
        field: "warhead_mass", value: round_sig(m * ratio), unit: "kg", model: MODELS[8].id, inputs: vec!["mass"],
        note: format!("{} % de la masse au lancement, moyenne des munitions de la même famille : {}", format!("{pct}").replace('.', ","), refs.join(", ")),
    })
}

fn cylinder(t: &Table, pubonly: bool) -> Option<f64> {
    let (d, l) = if pubonly { (pub_val(t, "diameter")?, pub_val(t, "length")?) } else { (num(t, "diameter")?, num(t, "length")?) };
    (d > 0.0 && l > 0.0).then(|| std::f64::consts::PI * d * d / 4.0 * l)
}

/// Mean density of the torpedoes with published mass and dimensions.
pub fn torpedo_density(munitions: &[(String, Table)]) -> Option<(f64, Vec<String>)> {
    let mut sum = 0.0;
    let mut keys = Vec::new();
    for (key, t) in munitions {
        if warhead_family(t) != Some("torpedo") { continue; }
        if let (Some(m), Some(v)) = (pub_val(t, "mass"), cylinder(t, true)) { sum += m / v; keys.push(key.clone()); }
    }
    (!keys.is_empty()).then(|| (sum / keys.len() as f64, keys))
}

/// torpedo-density-v1.
pub fn torpedo_mass(t: &Table, rho: &Option<(f64, Vec<String>)>) -> Option<Computed> {
    if warhead_family(t) != Some("torpedo") || !open_field(t, "mass") { return None; }
    let (rho, refs) = rho.as_ref()?;
    let v = cylinder(t, false)?;
    Some(Computed {
        field: "mass", value: round_sig(rho * v), unit: "kg", model: MODELS[9].id, inputs: vec!["diameter", "length"],
        note: format!("masse volumique moyenne {} kg/m³ des torpilles {}", rho.round(), refs.join(", ")),
    })
}

/// Geometric mean of HE fill / calibre^3 over the guns with a published fill.
pub fn shell_constant(guns: &[(String, Table)]) -> Option<(f64, Vec<String>)> {
    let mut logs = 0.0;
    let mut keys = Vec::new();
    for (key, t) in guns {
        if let (Some(e), Some(d)) = (pub_val(t, "shell_explosive_mass"), pub_val(t, "caliber")) && e > 0.0 && d > 0.0 {
            logs += math::log10(e / (d * d * d));
            keys.push(key.clone());
        }
    }
    (!keys.is_empty()).then(|| (math::pow(10.0, logs / keys.len() as f64), keys))
}

/// shell-fill-v1.
pub fn shell_fill(t: &Table, k: &Option<(f64, Vec<String>)>) -> Option<Computed> {
    if !open_field(t, "shell_explosive_mass") { return None; }
    let (k, refs) = k.as_ref()?;
    let d = num(t, "caliber")?;
    if d <= 0.0 { return None; }
    Some(Computed {
        field: "shell_explosive_mass", value: round_sig(k * d * d * d), unit: "kg", model: MODELS[10].id, inputs: vec!["caliber"],
        note: format!("obus explosif : k d³, k = {} kg/m³ tiré des charges publiées de {}", k.round(), refs.join(", ")),
    })
}

/// explosive-fraction-v1: explosive fill from the warhead mass and the family ratio.
pub fn explosive_fill(t: &Table, fr: &Fractions) -> Option<Computed> {
    if let Some(q) = t.get("explosive_mass").and_then(Value::as_table)
        && q.get("class").and_then(Value::as_str) != Some("C") { return None; }
    let w = num(t, "warhead_mass")?;
    let (ratio, refs) = fr.get(warhead_family(t)?)?;
    if w <= 0.0 { return None; }
    let pct = (ratio * 1000.0).round() / 10.0;
    Some(Computed {
        field: "explosive_mass",
        value: round_sig(w * ratio),
        unit: "kg",
        model: MODELS[7].id,
        inputs: vec!["warhead_mass"],
        note: format!("{} % de la charge, moyenne des charges publiées de la même famille : {}",
                      format!("{pct}").replace('.', ","), refs.join(", ")),
    })
}

/// load-factor-category-v1: limit load factor of a transport-category airframe.
fn load_factor_category(t: &Table) -> Option<Computed> {
    let cat = t.get("category")?.as_str()?;
    if !TRANSPORT_AIRFRAMES.contains(&cat) || !open_field(t, "load_factor_max") { return None; }
    let w_lb = pub_val(t, "mass_max")? / 0.453_592_37;
    let n = (2.1 + 24000.0 / (w_lb + 10000.0)).clamp(2.5, 3.8);
    Some(Computed {
        field: "load_factor_max",
        value: (n * 100.0).round() / 100.0,
        unit: "1",
        model: MODELS[11].id,
        inputs: vec!["category", "mass_max"],
        note: "facteur de charge limite de manœuvre de la catégorie transport (FAR/CS 25.337), cellule dérivée d'un avion de ligne ou d'affaires".into(),
    })
}

/// All the values the models derive for one object of a given folder.
pub fn compute_object(folder: &str, t: &Table) -> Vec<Computed> {
    let mut out = Vec::new();
    match folder {
        "sensors" => out.extend(radar_range_norm(t)),
        "platforms/air" => {
            out.extend(rcs_air(t));
            out.extend(fuel_per_distance(t));
            out.extend(visual_detection(t));
            out.extend(load_factor_category(t));
        }
        "platforms/ground" => out.extend(visual_detection(t)),
        "platforms/surface" => {
            out.extend(rcs_ship(t, "displacement_full"));
            out.extend(noise_ross(t));
        }
        "platforms/subsurface" => out.extend(rcs_ship(t, "displacement_surfaced")),
        _ => {}
    }
    out
}

fn fmt_value(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 { format!("{v:.1}") } else { format!("{v}") }
}

fn block(c: &Computed) -> String {
    let inputs: Vec<String> = c.inputs.iter().map(|i| format!("\"{i}\"")).collect();
    format!("[{}]\nvalue = {}\nunit = \"{}\"\nclass = \"C\"\nmodel = \"{}\"\ninputs = [{}]\nnote = \"{}\"\n",
            c.field, fmt_value(c.value), c.unit, c.model, inputs.join(", "), c.note)
}

/// Rewrite one object file: drop the class C tables written by a known model, then insert the
/// freshly computed ones before the first array of tables (or at the end). Returns the new text.
pub fn rewrite(text: &str, computed: &[Computed]) -> String {
    // Split into blocks, each starting at a line that opens a table.
    let mut blocks: Vec<String> = vec![String::new()];
    for line in text.split_inclusive('\n') {
        if line.starts_with('[') { blocks.push(String::new()); }
        blocks.last_mut().unwrap().push_str(line);
    }
    let generated = |b: &str| {
        b.starts_with('[') && !b.starts_with("[[") && b.contains("class = \"C\"")
            && b.lines().any(|l| l.strip_prefix("model = \"").and_then(|m| m.strip_suffix('"')).is_some_and(known))
    };
    // A computed value replaces the unknown (class I) table of the same field.
    let replaced = |b: &str| computed.iter().any(|c| b.starts_with(&format!("[{}]\n", c.field)) && b.contains("class = \"I\""));
    let kept: Vec<String> = blocks.into_iter().filter(|b| !generated(b) && !replaced(b)).collect();
    let mut out = String::new();
    let mut inserted = computed.is_empty();
    for b in kept {
        if !inserted && b.starts_with("[[") {
            for c in computed { out.push_str(&block(c)); out.push('\n'); }
            inserted = true;
        }
        out.push_str(&b);
    }
    if !inserted {
        if !out.ends_with("\n\n") { out.push('\n'); }
        for (i, c) in computed.iter().enumerate() {
            if i > 0 { out.push('\n'); }
            out.push_str(&block(c));
        }
    }
    // Tidy blank lines: at most one in a row, one final newline.
    let mut tidy = String::new();
    let mut blank = 0;
    for line in out.lines() {
        if line.trim().is_empty() { blank += 1; if blank > 1 { continue; } } else { blank = 0; }
        tidy.push_str(line);
        tidy.push('\n');
    }
    tidy.trim_end_matches('\n').to_string() + "\n"
}

/// Apply every model to the repository. Returns (files changed, values written).
pub fn apply(root: &Path) -> Result<(usize, usize), String> {
    let mut changed = 0;
    let mut values = 0;
    for folder in ["sensors", "platforms/air", "platforms/surface", "platforms/subsurface", "platforms/ground"] {
        let dir = root.join(folder);
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        paths.sort();
        for p in paths {
            let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            let t: Table = text.parse().map_err(|e| format!("{}: {e}", p.display()))?;
            let computed = compute_object(folder, &t);
            values += computed.len();
            let new = rewrite(&text, &computed);
            if new != text {
                std::fs::write(&p, &new).map_err(|e| format!("{}: {e}", p.display()))?;
                changed += 1;
            }
        }
    }
    // Munitions: two passes, the family ratios first (from the published fills), then the fills.
    let dir = root.join("munitions");
    if let Ok(rd) = std::fs::read_dir(&dir) {
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        paths.sort();
        let mut items = Vec::new();
        for p in &paths {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            let t: Table = text.parse().map_err(|e| format!("{}: {e}", p.display()))?;
            let key = t.get("key").and_then(Value::as_str).unwrap_or_default().to_string();
            items.push((key, t));
        }
        let fr = explosive_fractions(&items);
        let wf = warhead_fractions(&items);
        let rho = torpedo_density(&items);
        for (p, (_, t)) in paths.iter().zip(&items) {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            // Chain: launch mass (torpedoes), then warhead, then fill, each feeding the next.
            let mut t = t.clone();
            let mut computed: Vec<Computed> = Vec::new();
            for step in [0, 1, 2] {
                let c = match step { 0 => torpedo_mass(&t, &rho), 1 => warhead_fill(&t, &wf), _ => explosive_fill(&t, &fr) };
                if let Some(c) = c {
                    let mut q = Table::new();
                    q.insert("value".into(), Value::Float(c.value));
                    q.insert("class".into(), Value::String("C".into()));
                    t.insert(c.field.into(), Value::Table(q));
                    computed.push(c);
                }
            }
            values += computed.len();
            let new = rewrite(&text, &computed);
            if new != text {
                std::fs::write(p, &new).map_err(|e| format!("{}: {e}", p.display()))?;
                changed += 1;
            }
        }
    }
    // Guns: HE shell fill from the published fills.
    let dir = root.join("weapons");
    if let Ok(rd) = std::fs::read_dir(&dir) {
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        paths.sort();
        let mut items = Vec::new();
        for p in &paths {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            let t: Table = text.parse().map_err(|e| format!("{}: {e}", p.display()))?;
            let key = t.get("key").and_then(Value::as_str).unwrap_or_default().to_string();
            items.push((key, t));
        }
        let k = shell_constant(&items);
        for (p, (_, t)) in paths.iter().zip(&items) {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            let computed: Vec<Computed> = shell_fill(t, &k).into_iter().collect();
            values += computed.len();
            let new = rewrite(&text, &computed);
            if new != text {
                std::fs::write(p, &new).map_err(|e| format!("{}: {e}", p.display()))?;
                changed += 1;
            }
        }
    }
    Ok((changed, values))
}

#[cfg(test)]
mod tests {
    use super::*;

    const IRBIS: &str = "key = \"irbis-e\"\nname = \"N035 Irbis-E\"\n\n[range_ref_rcs]\nvalue = 3.0\nunit = \"m2\"\nclass = \"P\"\nsource = \"x\"\n\n[range_max]\nvalue = 350000.0\nunit = \"m\"\nclass = \"P\"\nsource = \"x\"\n";

    #[test]
    fn range_norm_follows_radar_equation() {
        let t: Table = IRBIS.parse().unwrap();
        let c = compute_object("sensors", &t);
        assert_eq!(c.len(), 1);
        // 350 km * 3^(-1/4) = 265.9 km
        assert_eq!(c[0].value, 265_900.0);
        assert_eq!(c[0].model, "radar-range-norm-v1");
    }

    #[test]
    fn load_factor_transport_category() {
        let heavy = "category = \"aew\"\n[mass_max]\nvalue = 147400.0\nunit = \"kg\"\nclass = \"P\"\n[load_factor_max]\nclass = \"I\"\n";
        let c = compute_object("platforms/air", &heavy.parse().unwrap());
        assert!(c.iter().any(|c| c.field == "load_factor_max" && c.value == 2.5));
        let light = heavy.replace("147400.0", "4535.9");
        let c = compute_object("platforms/air", &light.parse().unwrap());
        assert!(c.iter().any(|c| c.field == "load_factor_max" && c.value == 3.3));
        let fighter = heavy.replace("aew", "fighter");
        assert!(!compute_object("platforms/air", &fighter.parse().unwrap()).iter().any(|c| c.field == "load_factor_max"));
    }

    #[test]
    fn rewrite_is_idempotent_and_keeps_arrays_last() {
        let with_array = format!("{IRBIS}\n[[store]]\nkey = \"dbs:munition:x\"\nsource = \"x\"\n");
        let t: Table = with_array.parse().unwrap();
        let c = compute_object("sensors", &t);
        let once = rewrite(&with_array, &c);
        let twice = rewrite(&once, &compute_object("sensors", &once.parse().unwrap()));
        assert_eq!(once, twice);
        assert!(once.find("[range_1m2]").unwrap() < once.find("[[store]]").unwrap());
        assert!(once.parse::<Table>().is_ok());
    }

    #[test]
    fn ship_formula_matches_skolnik() {
        // 9 650 t destroyer at 3 GHz: 52 * sqrt(3000) * 9.65^1.5 = 85 400 m2 (about 49 dBsm)
        let t: Table = "key = \"ddg\"\n[displacement_full]\nvalue = 9650000.0\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        let c = compute_object("platforms/surface", &t);
        assert_eq!(c.len(), 2); // cross-section and radiated noise
        assert_eq!(c[0].value, 85_400.0);
        let v: Table = "key = \"visby\"\n[displacement_full]\nvalue = 650000.0\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n\
                        [low_observable]\nvalue = \"naval-stealth\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        let c = compute_object("platforms/surface", &v);
        assert_eq!(c[0].model, "rcs-lo-v1");
        assert_eq!(c[0].value, 14.9); // 1 490 m2 - 20 dB
    }

    #[test]
    fn aircraft_size_and_stealth() {
        let a = |l: f64, lo: &str| -> f64 {
            let mut src = format!("key = \"a\"\n[length]\nvalue = {l:?}\nunit = \"m\"\nclass = \"P\"\nsource = \"x\"\n");
            if !lo.is_empty() { src += &format!("[low_observable]\nvalue = \"{lo}\"\nclass = \"P\"\nsource = \"x\"\n"); }
            compute_object("platforms/air", &src.parse().unwrap())[0].value
        };
        assert_eq!(a(19.4, ""), 6.0);              // table point
        assert!(a(14.8, "") > 2.0 && a(14.8, "") < 2.3);
        assert_eq!(a(4.15, ""), 0.25);             // below the table: square of the length
        let f35 = a(15.7, "generation-5");
        assert!(f35 > 0.0010 && f35 < 0.0018, "{f35}"); // about -29 dBsm
    }

    #[test]
    fn fuel_and_visual() {
        let src = "key = \"a\"\n[fuel_internal]\nvalue = 3175.0\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n\
                   [range_ferry]\nvalue = 3222480.0\nunit = \"m\"\nclass = \"P\"\nsource = \"x\"\n\
                   [height]\nvalue = 4.8\nunit = \"m\"\nclass = \"P\"\nsource = \"x\"\n";
        let c = compute_object("platforms/air", &src.parse().unwrap());
        let fuel = c.iter().find(|c| c.field == "fuel_per_distance").unwrap();
        assert_eq!(fuel.value, 0.000985);
        let vis = c.iter().find(|c| c.field == "visual_range").unwrap();
        assert_eq!(vis.value, 8_300.0); // 4.8 m / 2 arcmin = 8.25 km
    }

    #[test]
    fn ross_noise_of_a_destroyer() {
        let t: Table = "key = \"x\"\n[displacement_full]\nvalue = 9650000.0\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        let c = noise_ross(&t).unwrap();
        // 94 + 9 log10(9650) = 129.86 dB
        assert_eq!(c.value, 129.9);
    }

    #[test]
    fn explosive_fill_from_family_ratio() {
        let m = |k: &str, kind: &str, w: f64, e: Option<f64>| -> (String, Table) {
            let mut src = format!("key = \"{k}\"\nkind = \"{kind}\"\n[warhead_mass]\nvalue = {w:?}\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n");
            if let Some(e) = e { src += &format!("[explosive_mass]\nvalue = {e:?}\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n"); }
            (k.to_string(), src.parse().unwrap())
        };
        let items = vec![m("a", "anti-ship-missile", 224.0, Some(97.5)), m("b", "anti-ship-missile", 145.0, None),
                         m("c", "heavyweight-torpedo", 300.0, Some(300.0)), m("d", "surface-to-air-missile", 70.0, None)];
        let fr = explosive_fractions(&items);
        let b = explosive_fill(&items[1].1, &fr).unwrap();
        assert_eq!(b.value, 63.1); // 145 * 97.5 / 224
        assert!(explosive_fill(&items[0].1, &fr).is_none()); // published fill kept
        assert!(explosive_fill(&items[3].1, &fr).is_none()); // no anti-air reference
    }

    #[test]
    fn warhead_torpedo_and_shell_models() {
        let tb = |src: &str| -> Table { src.parse().unwrap() };
        let pv = |f: &str, v: f64| format!("[{f}]\nvalue = {v:?}\nunit = \"x\"\nclass = \"P\"\nsource = \"x\"\n");
        let a = ("a".to_string(), tb(&format!("key = \"a\"\nkind = \"air-to-air-missile\"\n{}{}", pv("mass", 160.0), pv("warhead_mass", 20.0))));
        let b = ("b".to_string(), tb(&format!("key = \"b\"\nkind = \"air-to-air-missile\"\n{}[warhead_mass]\nclass = \"I\"\n", pv("mass", 190.0))));
        let w = warhead_fill(&b.1, &warhead_fractions(&[a, b.clone()])).unwrap();
        assert_eq!(w.value, 23.8); // 190 * 20 / 160
        assert!(!rewrite("key = \"b\"\n[warhead_mass]\nclass = \"I\"\n", &[w]).contains("class = \"I\""));
        let t1 = ("t1".to_string(), tb(&format!("key = \"t1\"\nkind = \"heavyweight-torpedo\"\n{}{}{}", pv("mass", 1663.0), pv("diameter", 0.533), pv("length", 5.79))));
        let t2 = tb(&format!("key = \"t2\"\nkind = \"heavyweight-torpedo\"\n{}{}", pv("diameter", 0.533), pv("length", 7.9)));
        let m = torpedo_mass(&t2, &torpedo_density(&[t1])).unwrap();
        assert!((m.value - 2270.0).abs() < 10.0, "{}", m.value);
        let g = ("g".to_string(), tb(&format!("key = \"g\"\n{}{}", pv("caliber", 0.1), pv("shell_explosive_mass", 1.5))));
        let h = tb(&format!("key = \"h\"\n{}", pv("caliber", 0.05)));
        assert_eq!(shell_fill(&h, &shell_constant(&[g])).unwrap().value, 0.187); // 1.5 / 8 = 0.1875, 3 significant digits
    }

    #[test]
    fn no_reference_target_no_value() {
        let t: Table = "key = \"x\"\n[range_max]\nvalue = 1.0\nunit = \"m\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        assert!(compute_object("sensors", &t).is_empty());
    }
}
