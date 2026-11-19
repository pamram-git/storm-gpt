//! Published performance of the key weapons (lot P5.1, decision 4 of lot P5): `data/armes.toml`.
//!
//! The values sit beside the DB3K record (`Weapon::published`) as calibration targets for the
//! energy model of P5.3; the report compares them with DB3K.

use serde::Deserialize;
use std::path::Path;
use storm_data::*;

#[derive(Debug, Default, Deserialize)]
struct File { #[serde(default)] weapon: Vec<Entry> }

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    key: String,
    name: String,
    domain: String,
    range: f64,
    range_min: Option<f64>,
    low_range: Option<f64>,
    launch_altitude_ref: Option<f64>,
    launch_altitude_min: Option<f64>,
    launch_altitude_max: Option<f64>,
    launch_speed_min: Option<f64>,
    launch_speed_max: Option<f64>,
    target_altitude_min: Option<f64>,
    target_altitude_max: Option<f64>,
    cruise_altitude: Option<f64>,
    max_speed: Option<f64>,
    burn_time: Option<f64>,
    mass: Option<f64>,
    warhead_mass: Option<f64>,
    torpedo_cruise_speed: Option<f64>,
    torpedo_cruise_range: Option<f64>,
    torpedo_full_speed: Option<f64>,
    torpedo_full_range: Option<f64>,
    confidence: String,
    reference: String,
    #[serde(default)]
    note: String,
}

fn span(a: Option<f64>, b: Option<f64>) -> Option<Span> {
    (a.is_some() || b.is_some()).then(|| Span { min: a.unwrap_or(0.0), max: b.unwrap_or(0.0) })
}

/// Attach the published values to their weapons; returns the French report section.
pub fn apply(weapons: &mut [Weapon], path: &Path) -> Result<String, String> {
    let text = match std::fs::read_to_string(path) { Ok(t) => t, Err(_) => return Ok(String::new()) };
    let f: File = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut rows = Vec::new();
    for e in f.weapon {
        let Some(w) = weapons.iter_mut().find(|w| w.key == e.key) else { return Err(format!("armes.toml: no weapon {} ({})", e.key, e.name)) };
        let domain = TARGET_DOMAINS.iter().position(|d| *d == e.domain).ok_or_else(|| format!("armes.toml: {}: bad domain {}", e.key, e.domain))?;
        let confidence = match e.confidence.as_str() { "manufacturer" => Confidence::Manufacturer, "estimated" => Confidence::Estimated,
            c => return Err(format!("armes.toml: {}: bad confidence {c}", e.key)) };
        let torpedo = e.torpedo_cruise_speed.or(e.torpedo_full_speed).map(|_| TorpedoSpeeds {
            cruise_speed: e.torpedo_cruise_speed.unwrap_or(0.0), cruise_range: e.torpedo_cruise_range.unwrap_or(0.0),
            full_speed: e.torpedo_full_speed.unwrap_or(0.0), full_range: e.torpedo_full_range.unwrap_or(0.0) });
        let p = Published { domain: domain as u8, range: e.range, range_min: e.range_min, low_range: e.low_range,
            launch_altitude_ref: e.launch_altitude_ref, launch_altitude: span(e.launch_altitude_min, e.launch_altitude_max),
            launch_speed: span(e.launch_speed_min, e.launch_speed_max), target_altitude: span(e.target_altitude_min, e.target_altitude_max),
            cruise_altitude: e.cruise_altitude, max_speed: e.max_speed, burn_time: e.burn_time, mass: e.mass, warhead_mass: e.warhead_mass,
            torpedo, note: e.note };
        // Comparison with DB3K for the report.
        let x = w.detail.as_ref().map(|d| &d.value);
        let db_range = x.map(|x| x.range[domain].max).unwrap_or(0.0);
        let db_speed = x.and_then(|x| x.propulsion.iter().flat_map(|e| e.performance.iter()).map(|r| r.speed).max_by(f64::total_cmp));
        let db_wh: f64 = x.map(|x| x.warheads.iter().map(|h| h.explosive_mass).sum()).unwrap_or(0.0);
        let pct = |a: f64, b: f64| if b > 0.0 { format!("{:+.0} %", (a / b - 1.0) * 100.0) } else { "—".into() };
        let opt = |v: Option<f64>, k: f64| v.map(|v| format!("{:.0}", v * k)).unwrap_or("—".into());
        rows.push(format!("| {} | {} | {:.0} | {:.0} | {} | {} / {} | {} / {:.0} | {} / {} |", e.name, TARGET_DOMAINS[domain], e.range / 1000.0, db_range / 1000.0,
            pct(db_range, e.range), opt(e.max_speed, 1.0), opt(db_speed, 1.0), opt(e.warhead_mass, 1.0), db_wh,
            opt(e.mass, 1.0), opt(w.mass.as_ref().map(|m| m.value), 1.0)));
        w.published = Some(Traced::new(p, Source::Manual { reference: e.reference }, confidence));
    }
    Ok(format!("\n## Armes clés : valeurs publiées (P5.1, décision 4)\n\n{} armes recalées sur des sources ouvertes (`data/armes.toml`). Les valeurs publiées sont rangées à côté de la fiche DB3K et serviront de cibles au calage du modèle d'énergie (P5.3). Écart DB3K = portée DB3K rapportée à la portée publiée. Charge : masse totale publiée / masse d'explosif DB3K.\n\n| Arme | Domaine | Portée publiée (km) | Portée DB3K (km) | Écart DB3K | Vitesse max. publiée / DB3K (m/s) | Charge publiée / explosif DB3K (kg) | Masse publiée / DB3K (kg) |\n|---|---|---|---|---|---|---|---|\n{}\n", rows.len(), rows.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_key_weapon_file_parses_with_valid_domains() {
        let f: File = toml::from_str(include_str!("../../../data/armes.toml")).expect("armes.toml");
        assert!(f.weapon.len() >= 22);
        for e in &f.weapon {
            assert!(TARGET_DOMAINS.contains(&e.domain.as_str()), "{}", e.key);
            assert!(matches!(e.confidence.as_str(), "manufacturer" | "estimated"), "{}", e.key);
            assert!(e.range > 0.0 && !e.reference.is_empty(), "{}", e.key);
        }
    }
}
