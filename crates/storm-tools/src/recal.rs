//! Manual re-calibration values (lot P0, task P0.7, study E7 plan D3).
//!
//! `data/recalage.toml` holds one entry per value, each with its reference. A manual value has the
//! highest merge rank (Manual > DB3K/CWDB > SPMBT > template > default) and replaces anything else.

use serde::Deserialize;
use std::path::Path;
use storm_data::*;

#[derive(Debug, Default, Deserialize)]
pub struct Recal { #[serde(default)] pub set: Vec<Set> }

/// One value: platform key, field, value in SI units (m, kg, m/s, persons), confidence, reference.
#[derive(Debug, Deserialize)]
pub struct Set {
    pub platform: String,
    pub field: String,
    pub value: f64,
    pub confidence: String,
    pub reference: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub note: String,
}

impl Recal {
    pub fn load(p: &Path) -> Result<Recal, String> {
        if !p.exists() { return Ok(Recal::default()); }
        let s = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        toml::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
    }
}

fn conf(s: &str) -> Result<Confidence, String> {
    match s {
        "measured" => Ok(Confidence::Measured),
        "manufacturer" => Ok(Confidence::Manufacturer),
        "estimated" => Ok(Confidence::Estimated),
        _ => Err(format!("recalage.toml: unknown confidence {s}")),
    }
}

/// Apply every value; unknown platform or field is an error (a typo must not pass silently).
pub fn apply(platforms: &mut [Platform], r: &Recal) -> Result<String, String> {
    let mut lines = Vec::new();
    for s in &r.set {
        let p = platforms.iter_mut().find(|p| p.key == s.platform)
            .ok_or_else(|| format!("recalage.toml: no platform {}", s.platform))?;
        let t = |v: f64| Some(Traced::new(v, Source::Manual { reference: s.reference.clone() }, conf(&s.confidence).unwrap_or(Confidence::Estimated)));
        conf(&s.confidence)?;
        if !s.value.is_finite() || s.value <= 0.0 { return Err(format!("recalage.toml: bad value for {} {}", s.platform, s.field)); }
        match s.field.as_str() {
            "length" => p.length = t(s.value),
            "width" => p.width = t(s.value),
            "height" => p.height = t(s.value),
            "mass" => p.mass = t(s.value),
            "max_speed" => p.max_speed = t(s.value),
            "crew" => p.crew = Some(Traced::new(s.value.round() as u32, Source::Manual { reference: s.reference.clone() }, conf(&s.confidence)?)),
            f => return Err(format!("recalage.toml: field {f} not handled yet")),
        }
        lines.push(format!("| {} | {} | {} | {} |", p.name, s.field, s.value, s.reference));
    }
    Ok(format!("\n## Recalage manuel (P0.7)\n\n{} valeurs saisies, chacune avec sa référence (priorité maximale).\n\n| Matériel | Champ | Valeur (SI) | Référence |\n|---|---|---|---|\n{}\n", lines.len(), lines.join("\n")))
}
