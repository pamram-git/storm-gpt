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
                signatures: None, running_gear: None, arms: None, protection: None, ground: None, comms: vec![] };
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

/// Armour and penetration re-calibration of the key vehicles and munitions (lot P6.1, decision 2):
/// `data/blindage.toml`. Armour is the base armour at normal incidence, without reactive armour
/// (its effect is applied by the engine from the ERA kind); penetrations are given at a stated range.
#[derive(Debug, Default, Deserialize)]
pub struct Blindage {
    #[serde(default)] pub armour: Vec<ArmourSet>,
    #[serde(default)] pub era: Vec<EraSet>,
    #[serde(default)] pub penetration: Vec<PenSet>,
    #[serde(default)] pub check: Vec<Check>,
    #[serde(default)] pub era_effect: Vec<EraEffect>,
}

/// Base armour of one face (m RHA): kinetic and/or shaped.
#[derive(Debug, Deserialize)]
pub struct ArmourSet {
    pub platform: String,
    pub face: String,
    pub kinetic: Option<f64>,
    pub shaped: Option<f64>,
    pub confidence: String,
    pub reference: String,
    #[serde(default)] #[allow(dead_code)] pub note: String,
}

/// Reactive armour family of a vehicle ("light", "heavy", "relikt" or "none").
#[derive(Debug, Deserialize)]
pub struct EraSet { pub platform: String, pub kind: String, pub confidence: String, pub reference: String }

/// Published penetration of a weapon: kinetic at `range` (m), shaped charge (range independent), warhead traits.
#[derive(Debug, Deserialize)]
pub struct PenSet {
    pub weapon: String,
    pub munition: String,
    pub kinetic: Option<f64>,
    #[serde(default)] pub range: f64,
    pub shaped: Option<f64>,
    #[serde(default)] pub tandem: bool,
    #[serde(default)] pub top_attack: bool,
    #[serde(default)] pub anti_era: bool,
    /// The weapon may be absent from the base (carried only by infantry, outside lot P6): reported, not an error.
    #[serde(default)] pub absent_ok: bool,
    pub confidence: String,
    pub reference: String,
    #[serde(default)] #[allow(dead_code)] pub note: String,
}

/// A WinSPMBT value checked against open sources and kept.
#[derive(Debug, Deserialize)]
pub struct Check { pub platform: String, pub value: String, pub reference: String }

/// Published effect of a reactive armour family (m RHA removed from the jet or rod), for the engine (P6.6).
#[derive(Debug, Deserialize)]
pub struct EraEffect { pub kind: String, pub kinetic: f64, pub shaped: f64, pub reference: String }

fn face(s: &str) -> Result<Face, String> {
    Ok(match s {
        "hull_front" => Face::HullFront, "hull_side" => Face::HullSide, "hull_rear" => Face::HullRear,
        "turret_front" => Face::TurretFront, "turret_side" => Face::TurretSide, "turret_rear" => Face::TurretRear, "top" => Face::Top,
        f => return Err(format!("blindage.toml: unknown face {f}")),
    })
}

impl Blindage {
    pub fn load(p: &Path) -> Result<Blindage, String> {
        if !p.exists() { return Ok(Blindage::default()); }
        let s = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        toml::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
    }

    /// Apply every value; an unknown platform, weapon or face is an error. Returns the report section.
    pub fn apply(&self, platforms: &mut [Platform], weapons: &mut [Weapon]) -> Result<String, String> {
        let mut o = String::from("\n## Recalage du blindage et des pénétrations (P6.1, décision 2)\n\n");
        o += "Blindage de base à incidence normale, sans le blindage réactif (son effet est appliqué par le moteur selon son type). Pénétrations à la distance publiée.\n\n";
        o += "| Matériel | Face | Flèche (mm) | Charge creuse (mm) | Référence |\n|---|---|---|---|---|\n";
        let find = |platforms: &mut [Platform], k: &str| -> Result<usize, String> {
            platforms.iter().position(|p| p.key == k).ok_or_else(|| format!("blindage.toml: no platform {k}"))
        };
        for a in &self.armour {
            let i = find(platforms, &a.platform)?;
            let f = face(&a.face)?;
            let c = conf(&a.confidence)?;
            let src = Source::Manual { reference: a.reference.clone() };
            let p = &mut platforms[i];
            for v in [a.kinetic, a.shaped].into_iter().flatten() {
                if !(v > 0.0 && v < 3.0) { return Err(format!("blindage.toml: bad armour for {} {}", a.platform, a.face)); }
            }
            if let Some(v) = a.kinetic { p.armour.kinetic.insert(f, Traced::new(v, src.clone(), c)); }
            if let Some(v) = a.shaped { p.armour.shaped.insert(f, Traced::new(v, src.clone(), c)); }
            let mm = |v: Option<f64>| v.map(|x| format!("{:.0}", x * 1000.0)).unwrap_or_else(|| "—".into());
            o += &format!("| {} | {} | {} | {} | {} |\n", p.name, a.face, mm(a.kinetic), mm(a.shaped), a.reference);
        }
        o += "\n| Matériel | Blindage réactif | Référence |\n|---|---|---|\n";
        for e in &self.era {
            let i = find(platforms, &e.platform)?;
            let kind = if e.kind == "none" { None } else { Some(EraKind::parse(&e.kind).ok_or_else(|| format!("blindage.toml: unknown ERA {}", e.kind))?) };
            let c = conf(&e.confidence)?;
            let p = &mut platforms[i];
            let g = p.ground.as_mut().ok_or_else(|| format!("blindage.toml: {} has no ground kit", e.platform))?;
            g.value.era_kind = kind;
            g.source = Source::Manual { reference: e.reference.clone() };
            g.confidence = c;
            p.armour.era = kind.map(|k| Traced::new(format!("{k:?}"), Source::Manual { reference: e.reference.clone() }, c));
            o += &format!("| {} | {} | {} |\n", p.name, e.kind, e.reference);
        }
        o += "\n| Arme | Munition | Flèche (mm) à distance | Charge creuse (mm) | Tandem / toit / anti-ERA | Référence |\n|---|---|---|---|---|---|\n";
        for x in &self.penetration {
            let Some(w) = weapons.iter_mut().find(|w| w.key == x.weapon) else {
                if x.absent_ok { o += &format!("| — | {} | — | — | absente de la base (infanterie, hors P6) | {} |\n", x.munition, x.reference); continue; }
                return Err(format!("blindage.toml: no weapon {}", x.weapon));
            };
            let c = conf(&x.confidence)?;
            let src = Source::Manual { reference: x.reference.clone() };
            for v in [x.kinetic, x.shaped].into_iter().flatten() {
                if !(v > 0.0 && v < 3.0) { return Err(format!("blindage.toml: bad penetration for {}", x.weapon)); }
            }
            if let Some(v) = x.kinetic { w.penetration_kinetic = Some(Traced::new(v, src.clone(), c)); }
            if let Some(v) = x.shaped { w.penetration_shaped = Some(Traced::new(v, src.clone(), c)); }
            let mut g = w.ground.as_ref().map(|g| g.value.clone()).unwrap_or_default();
            if x.kinetic.is_some() { g.kinetic_range = x.range; }
            g.tandem = x.tandem;
            g.top_attack = x.top_attack;
            g.anti_era = x.anti_era;
            w.ground = Some(Traced::new(g, src, c));
            let mm = |v: Option<f64>| v.map(|x| format!("{:.0}", x * 1000.0)).unwrap_or_else(|| "—".into());
            let flags = [(x.tandem, "tandem"), (x.top_attack, "toit"), (x.anti_era, "anti-ERA")].iter().filter(|f| f.0).map(|f| f.1).collect::<Vec<_>>().join(", ");
            o += &format!("| {} | {} | {}{} | {} | {} | {} |\n", w.name, x.munition, mm(x.kinetic),
                if x.kinetic.is_some() { format!(" à {:.0} km", x.range / 1000.0) } else { String::new() }, mm(x.shaped), flags, x.reference);
        }
        if !self.check.is_empty() {
            o += "\n**Valeurs WinSPMBT vérifiées et conservées**\n\n| Matériel | Valeur | Référence |\n|---|---|---|\n";
            for c in &self.check {
                let i = find(platforms, &c.platform)?;
                o += &format!("| {} | {} | {} |\n", platforms[i].name, c.value, c.reference);
            }
        }
        if !self.era_effect.is_empty() {
            o += "\n**Effet publié du blindage réactif (utilisé en P6.6)**\n\n| Type | Contre flèche (mm) | Contre charge creuse simple (mm) | Référence |\n|---|---|---|---|\n";
            for e in &self.era_effect {
                if EraKind::parse(&e.kind).is_none() { return Err(format!("blindage.toml: unknown ERA {}", e.kind)); }
                o += &format!("| {} | {:.0} | {:.0} | {} |\n", e.kind, e.kinetic * 1000.0, e.shaped * 1000.0, e.reference);
            }
        }
        Ok(o)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tank() -> Platform {
        let src = Source::Spmbt { nation: 11, slot: 37 };
        let kit = GroundKit { era_kind: Some(EraKind::Heavy), era: [15, 14, 0, 15, 14, 0, 14], aps: None, smoke: 4, rangefinder: Rangefinder::Laser,
            vision: 40, fire_control: 30, stabiliser: 1, size: 4, amphibious: false, ammo: vec![] };
        Platform { key: "t".into(), name: "T".into(), domain: Domain::Ground, class: "MBT".into(), nations: vec!["RU".into()], in_service: None,
            length: None, width: None, height: None, mass: None, crew: None, max_speed: None, rcs: None, armour: Armour::default(),
            sensors: vec![], weapons: vec![], merged_from: vec![], db3k_type: None, propulsion: None, fuel: None, signatures: None,
            running_gear: None, arms: None, protection: None, ground: Some(Traced::new(kit, src, Confidence::Estimated)), comms: vec![] }
    }

    fn gun() -> Weapon {
        Weapon { key: "g".into(), name: "G".into(), kind: "spmbt-gun_heavy".into(), range_air_max: None, range_surface_max: None, range_land_max: None,
            mass: None, penetration_kinetic: None, penetration_shaped: None, detail: None, published: None, ground: None, comms: vec![] }
    }

    #[test]
    fn armour_era_and_penetration_applied() {
        let b: Blindage = toml::from_str(r#"
            [[armour]]
            platform = "t"
            face = "turret_front"
            kinetic = 0.52
            confidence = "estimated"
            reference = "r"
            [[era]]
            platform = "t"
            kind = "relikt"
            confidence = "manufacturer"
            reference = "r"
            [[penetration]]
            weapon = "g"
            munition = "3BM60"
            kinetic = 0.60
            range = 2000
            anti_era = true
            confidence = "estimated"
            reference = "r"
            [[penetration]]
            weapon = "absent"
            munition = "Javelin"
            shaped = 0.8
            absent_ok = true
            confidence = "estimated"
            reference = "r"
        "#).unwrap();
        let (mut p, mut w) = (vec![tank()], vec![gun()]);
        b.apply(&mut p, &mut w).unwrap();
        assert_eq!(p[0].armour.kinetic[&Face::TurretFront].value, 0.52);
        assert!(!p[0].armour.shaped.contains_key(&Face::TurretFront));
        assert_eq!(p[0].ground.as_ref().unwrap().value.era_kind, Some(EraKind::Relikt));
        assert_eq!(w[0].penetration_kinetic.as_ref().unwrap().value, 0.60);
        let g = &w[0].ground.as_ref().unwrap().value;
        assert!(g.anti_era && !g.tandem && g.kinetic_range == 2000.0);
    }

    #[test]
    fn typos_are_errors() {
        let bad_face: Blindage = toml::from_str("[[armour]]\nplatform = \"t\"\nface = \"front\"\nkinetic = 0.5\nconfidence = \"estimated\"\nreference = \"r\"").unwrap();
        assert!(bad_face.apply(&mut [tank()], &mut []).is_err());
        let bad_key: Blindage = toml::from_str("[[penetration]]\nweapon = \"x\"\nmunition = \"m\"\nshaped = 0.5\nconfidence = \"estimated\"\nreference = \"r\"").unwrap();
        assert!(bad_key.apply(&mut [tank()], &mut [gun()]).is_err());
        let bad_value: Blindage = toml::from_str("[[armour]]\nplatform = \"t\"\nface = \"top\"\nkinetic = 5.0\nconfidence = \"estimated\"\nreference = \"r\"").unwrap();
        assert!(bad_value.apply(&mut [tank()], &mut []).is_err());
    }
}
