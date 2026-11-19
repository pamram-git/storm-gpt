//! Manual re-calibration values (lot P0, task P0.7, study E7 plan D3).
//!
//! `data/recalage.toml` holds one entry per value, each with its reference. A manual value has the
//! highest merge rank (Manual > DB3K/CWDB > SPMBT > template > default) and replaces anything else.

use serde::Deserialize;
use std::path::Path;
use storm_data::*;

#[derive(Debug, Default, Deserialize)]
pub struct Recal { #[serde(default)] pub set: Vec<Set> }

/// One value: platform key, field, value in SI units (m, kg, m/s, persons; fuel = total kg), confidence, reference.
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

/// Platforms missing from every source (recent drones, F-152), entered by hand with sourced values.
#[derive(Debug, Default, Deserialize)]
pub struct Manual { #[serde(default)] pub platform: Vec<ManualPlatform> }

#[derive(Debug, Deserialize)]
pub struct ManualPlatform {
    pub key: String,
    pub name: String,
    /// "air", "surface", "subsurface", "ground" or "facility".
    pub domain: String,
    pub class: String,
    pub nations: Vec<String>,
    pub in_service_from: u16,
    pub reference: String,
    #[serde(default)]
    pub value: Vec<Value>,
}

#[derive(Debug, Deserialize)]
pub struct Value {
    pub field: String,
    pub value: f64,
    pub confidence: String,
    pub reference: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub note: String,
}

impl Manual {
    pub fn load(p: &Path) -> Result<Manual, String> {
        if !p.exists() { return Ok(Manual::default()); }
        let s = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        toml::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
    }

    /// Build the platforms; a key already used by a source record is an error.
    pub fn platforms(&self, existing: &[Platform]) -> Result<(Vec<Platform>, String), String> {
        let mut out = Vec::new();
        let mut lines = Vec::new();
        for m in &self.platform {
            if existing.iter().chain(out.iter()).any(|p: &Platform| p.key == m.key) { return Err(format!("plateformes.toml: duplicate key {}", m.key)); }
            let domain = match m.domain.as_str() {
                "air" => Domain::Air, "surface" => Domain::Surface, "subsurface" => Domain::Subsurface,
                "ground" => Domain::Ground, "facility" => Domain::Facility,
                d => return Err(format!("plateformes.toml: unknown domain {d}")),
            };
            let src = Source::Manual { reference: m.reference.clone() };
            let mut p = Platform { key: m.key.clone(), name: m.name.clone(), domain, class: m.class.clone(), nations: m.nations.clone(),
                in_service: Some(Traced::new((m.in_service_from, 0), src, Confidence::Estimated)),
                length: None, width: None, height: None, mass: None, crew: None, max_speed: None, rcs: None,
                armour: Armour::default(), sensors: vec![], weapons: vec![], merged_from: vec![], db3k_type: None, propulsion: None, fuel: None,
                signatures: None, running_gear: None, arms: None, protection: None };
            for v in &m.value { set(&mut p, &v.field, v.value, &v.confidence, &v.reference)?; }
            lines.push(format!("| {} | {} | {} | {} |", m.name, m.class, m.nations.join(", "), m.value.len()));
            out.push(p);
        }
        let n = out.len();
        Ok((out, format!("\n## Plateformes saisies à la main (P0.8)\n\n{} plateformes absentes des sources (drones récents), chaque valeur sourcée. Pas de gabarit pour les drones : une valeur inconnue reste manquante.\n\n| Plateforme | Classe | Pays | Valeurs |\n|---|---|---|---|\n{}\n", n, lines.join("\n"))))
    }
}

/// Set one field of a platform from a manual value (SI units); crew may be 0 (uncrewed).
fn set(p: &mut Platform, field: &str, value: f64, confidence: &str, reference: &str) -> Result<(), String> {
    let c = conf(confidence)?;
    let src = Source::Manual { reference: reference.to_string() };
    let ok = value.is_finite() && (value > 0.0 || (field == "crew" && value == 0.0));
    if !ok { return Err(format!("bad value for {} {field}", p.key)); }
    let t = Some(Traced::new(value, src.clone(), c));
    match field {
        "length" => p.length = t,
        "width" => p.width = t,
        "height" => p.height = t,
        "mass" => p.mass = t,
        "max_speed" => p.max_speed = t,
        "crew" => p.crew = Some(Traced::new(value.round() as u32, src, c)),
        // Total fuel mass (kg): the fuel tanks are scaled to it, the others (batteries) kept.
        "fuel" => {
            let mut tanks = p.fuel.as_ref().map(|t| t.value.clone()).unwrap_or_default();
            let total: f64 = tanks.iter().filter(|t| t.kind.is_mass()).map(|t| t.capacity).sum();
            if total <= 0.0 { return Err(format!("{}: no fuel tank to scale", p.key)); }
            for t in tanks.iter_mut().filter(|t| t.kind.is_mass()) { t.capacity *= value / total; }
            p.fuel = Some(Traced::new(tanks, src, c));
        }
        f => return Err(format!("field {f} not handled yet")),
    }
    Ok(())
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
        set(p, &s.field, s.value, &s.confidence, &s.reference).map_err(|e| format!("recalage.toml: {e}"))?;
        lines.push(format!("| {} | {} | {} | {} |", p.name, s.field, s.value, s.reference));
    }
    Ok(format!("\n## Recalage manuel (P0.7)\n\n{} valeurs saisies, chacune avec sa référence (priorité maximale).\n\n| Matériel | Champ | Valeur (SI) | Référence |\n|---|---|---|---|\n{}\n", lines.len(), lines.join("\n")))
}

/// Published radar detection ranges (decision 8 of lot P4, option c): `data/radars.toml`.
#[derive(Debug, Default, Deserialize)]
pub struct Radars { #[serde(default)] pub radar: Vec<RadarRef> }

/// One published figure: detection range (km) against a target of `rcs_m2`, head-on, at the
/// usual 50 % chance per scan; converted to the 5 m² reference by the fourth root of the RCS.
#[derive(Debug, Deserialize)]
pub struct RadarRef {
    /// DB3K sensor ids this figure applies to (variants of the same radar).
    pub db3k: Vec<i64>,
    pub name: String,
    pub range_km: f64,
    pub rcs_m2: f64,
    pub confidence: String,
    pub reference: String,
}

/// Sets the reference range of the radars listed in `radars.toml`; returns the report section.
pub fn radars(sensors: &mut [Sensor], path: &Path) -> Result<String, String> {
    if !path.exists() { return Ok(String::new()); }
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let r: Radars = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut lines = Vec::new();
    for x in &r.radar {
        if !(x.range_km > 0.0 && x.rcs_m2 > 0.0) { return Err(format!("radars.toml: bad values for {}", x.name)); }
        let r5 = x.range_km * 1000.0 * storm_core::math::pow(5.0 / x.rcs_m2, 0.25);
        let c = conf(&x.confidence)?;
        let mut n = 0;
        for id in &x.db3k {
            let key = format!("db3k:sensor:{id}");
            if let Some(s) = sensors.iter_mut().find(|s| s.key == key) {
                s.reference_range = Some(Traced::new(r5, Source::Manual { reference: x.reference.clone() }, c));
                n += 1;
            }
        }
        lines.push(format!("| {} | {:.0} km sur {} m² | {:.0} km | {} fiches | {} |", x.name, x.range_km, x.rcs_m2, r5 / 1000.0, n, x.reference));
    }
    Ok(format!("\n## Portées radar publiées (P4.3, décision 8)\n\nPortée de détection à 50 % par balayage, de face ; ramenée à 5 m² par la racine quatrième de la SER. Les autres radars : portée DB3K × facteur global.\n\n| Radar | Publié | Équivalent 5 m² | Fiches DB3K | Source |\n|---|---|---|---|---|\n{}\n", lines.join("\n")))
}
