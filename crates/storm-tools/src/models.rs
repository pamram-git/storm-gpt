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

pub const MODELS: [Model; 8] = [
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
];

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

/// All the values the models derive for one object of a given folder.
pub fn compute_object(folder: &str, t: &Table) -> Vec<Computed> {
    let mut out = Vec::new();
    match folder {
        "sensors" => out.extend(radar_range_norm(t)),
        "platforms/air" => {
            out.extend(rcs_air(t));
            out.extend(fuel_per_distance(t));
            out.extend(visual_detection(t));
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
    let kept: Vec<String> = blocks.into_iter().filter(|b| !generated(b)).collect();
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
        for (p, (_, t)) in paths.iter().zip(&items) {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            let computed: Vec<Computed> = explosive_fill(t, &fr).into_iter().collect();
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
    fn no_reference_target_no_value() {
        let t: Table = "key = \"x\"\n[range_max]\nvalue = 1.0\nunit = \"m\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        assert!(compute_object("sensors", &t).is_empty());
    }
}
