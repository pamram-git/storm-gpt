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

pub const MODELS: [Model; 1] = [Model {
    id: "radar-range-norm-v1",
    doc: "Detection range of a radar against a 1 m2 target, from a published range against a reference \
          target of known radar cross-section: R(1 m2) = R(ref) * (1 / RCS(ref))^(1/4) (radar equation, \
          same radar and same conditions).",
}];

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

/// All the values the models derive for one object of a given folder.
pub fn compute_object(folder: &str, t: &Table) -> Vec<Computed> {
    let mut out = Vec::new();
    if folder == "sensors" {
        out.extend(radar_range_norm(t));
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
    for folder in ["sensors"] {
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
    fn no_reference_target_no_value() {
        let t: Table = "key = \"x\"\n[range_max]\nvalue = 1.0\nunit = \"m\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        assert!(compute_object("sensors", &t).is_empty());
    }
}
