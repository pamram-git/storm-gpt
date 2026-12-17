//! Weapons of the reconstructed base for the engine (lot P10.3): family, guidance, envelope and
//! missile kinematics from published values, without the imported weapon records.
//!
//! - family and target domains from the STORM category (air-to-air and surface-to-air: air;
//!   anti-ship: surface; land-attack cruise: land and surface; torpedoes: surface and
//!   subsurface); guns from the domains of the platforms that carry them;
//! - guidance from the published description (keywords); when none is published, the family's
//!   usual guidance (template, reported);
//! - missile kinematics fitted by the engine's own calibration (`storm_core::missile::calibrate`)
//!   on the published mass, diameter, top or cruise speed and range, at a reference launch by
//!   family (missile-calib-v1);
//! - seeker acquisition ranges: STORM templates by guidance (seeker-template-v1), to be sourced.

use storm_core::missile::{calibrate, Band, Motor, Profile, Reference, Spec};
use storm_data::{Guidance, Kinematics, Traced, WeaponClass, WeaponPhysics};
use toml::Table;

pub const CALIB_MODEL: &str = "missile-calib-v1";
/// Range of a guided free-fall bomb: its ballistic arc from the published release (lot P10.87 bis).
pub const FALL_MODEL: &str = "bomb-fall-v1";
pub const SEEKER_MODEL: &str = "seeker-template-v1";

fn has(text: &str, keys: &[&str]) -> bool { let t = text.to_lowercase(); keys.iter().any(|k| t.contains(k)) }

/// Guidance from the published description, else the family's usual one.
pub fn guidance(kind: &str, text: Option<&str>) -> (Guidance, bool) {
    if let Some(t) = text {
        let g = if has(t, &["hit-to-kill"]) { Guidance::HitToKill }
            else if has(t, &["semi-active"]) { Guidance::SemiActive }
            else if has(t, &["active radar", "active-passive radar"]) { Guidance::ActiveRadar }
            else if has(t, &["infrared"]) { Guidance::Infrared }
            else if has(t, &["acoustic", "wake"]) { Guidance::Acoustic }
            else if has(t, &["passive radio", "passive radar"]) { Guidance::AntiRadiation }
            else if has(t, &["laser", "television"]) { Guidance::Optical }
            else { Guidance::Command };
        return (g, true);
    }
    let g = match kind {
        "surface-to-air-missile" => Guidance::SemiActive,
        "air-to-air-missile" | "anti-ship-missile" | "land-attack-cruise-missile" => Guidance::ActiveRadar,
        k if k.contains("torpedo") => Guidance::Acoustic,
        _ => Guidance::Unguided,
    };
    (g, false)
}

/// Seeker acquisition range (m) by guidance (templates; semi-active, infrared and anti-radiation
/// seekers are given the whole range: they lock on before launch or follow the illumination).
pub fn seeker_range(g: Guidance, kind: &str, range: f64, tpl: &Templates) -> Option<f64> {
    match g {
        Guidance::ActiveRadar if kind == "air-to-air-missile" => Some(tpl.seeker_air.min(range)),
        // Lot M11: the Ka-band seeker of a hit-to-kill interceptor, the air template.
        Guidance::HitToKill => Some(tpl.seeker_air.min(range)),
        Guidance::ActiveRadar => Some(tpl.seeker_surface.min(range)),
        Guidance::SemiActive | Guidance::Infrared | Guidance::AntiRadiation | Guidance::Optical => Some(range),
        Guidance::Acoustic => Some(tpl.seeker_acoustic),
        _ => None,
    }
}

/// Missile templates read from `templates.toml` at the root of storm-dbs (lot P10.77): the
/// reference launches of missile-calib-v1, the acquisition ranges of seeker-template-v1 and the
/// default flight profile.
#[derive(Clone, Debug)]
pub struct Templates {
    pub seeker_air: f64,
    pub seeker_surface: f64,
    pub seeker_acoustic: f64,
    pub air_to_air: Reference,
    pub surface_to_air: Reference,
    pub air_launched: Reference,
    pub surface_launched: Reference,
    pub guided_bomb: Reference,
    pub free_fall_bomb: Reference,
    pub cruise_land_attack: f64,
    pub cruise_sea_skimming: f64,
    pub terminal_max: f64,
    pub terminal_range: f64,
}

impl Templates {
    /// Read and check the file; every value is required.
    pub fn load(root: &std::path::Path) -> Result<Templates, String> {
        let path = root.join("templates.toml");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let t: Table = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let get = |sec: &str, k: &str| -> Result<f64, String> {
            let mut q = &t;
            for part in sec.split('.') { q = q.get(part).and_then(toml::Value::as_table).ok_or_else(|| format!("templates.toml: missing [{sec}]"))?; }
            match q.get(k) { Some(toml::Value::Float(x)) => Ok(*x), Some(toml::Value::Integer(i)) => Ok(*i as f64), _ => Err(format!("templates.toml: missing {sec}.{k}")) }
        };
        let r = |sec: &str| -> Result<Reference, String> {
            let s = format!("reference.{sec}");
            Ok(Reference { h_launch: get(&s, "h_launch")?, v_launch: get(&s, "v_launch")?, gamma0: get(&s, "gamma0")?, h_target: get(&s, "h_target")?, v_target: get(&s, "v_target")? })
        };
        Ok(Templates {
            seeker_air: get("seeker", "active_radar_air")?, seeker_surface: get("seeker", "active_radar_surface")?, seeker_acoustic: get("seeker", "acoustic")?,
            air_to_air: r("air-to-air-missile")?, surface_to_air: r("surface-to-air-missile")?, air_launched: r("air-launched")?, surface_launched: r("surface-launched")?, guided_bomb: r("guided-bomb")?, free_fall_bomb: r("free-fall-bomb")?,
            cruise_land_attack: get("profile", "cruise_land_attack")?, cruise_sea_skimming: get("profile", "cruise_sea_skimming")?,
            terminal_max: get("profile", "terminal_max")?, terminal_range: get("profile", "terminal_range")?,
        })
    }
}

fn val(t: &Table, f: &str) -> Option<f64> {
    let q = t.get(f)?.as_table()?;
    if q.get("class").and_then(|c| c.as_str()) == Some("I") { return None; }
    match q.get("value")? { toml::Value::Float(x) => Some(*x), toml::Value::Integer(i) => Some(*i as f64), _ => None }
}

/// Reference launch and profile of the calibration by family.
fn reference(kind: &str, t: &Table, tpl: &Templates) -> (Reference, Profile) {
    let flat = Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 };
    match kind {
        "air-to-air-missile" => (tpl.air_to_air, flat),
        "surface-to-air-missile" => (tpl.surface_to_air, flat),
        // A glide bomb (lot P10.87): released at its published altitude if any, else the template's.
        "guided-bomb" => (Reference { h_launch: val(t, "launch_altitude_max").unwrap_or(tpl.guided_bomb.h_launch), ..tpl.guided_bomb }, flat),
        // A guided free-fall bomb (lot P10.87 bis): its highest and fastest published release.
        "free-fall-bomb" => (Reference { h_launch: val(t, "launch_altitude_max").unwrap_or(tpl.free_fall_bomb.h_launch),
            v_launch: val(t, "launch_speed_max").unwrap_or(tpl.free_fall_bomb.v_launch), ..tpl.free_fall_bomb }, flat),
        _ => {
            let air = val(t, "launch_altitude_max").is_some() && val(t, "launch_altitude_min").is_some();
            let cruise = val(t, "cruise_altitude").or(val(t, "terminal_altitude")).unwrap_or(if matches!(kind, "land-attack-cruise-missile" | "loitering-munition") { tpl.cruise_land_attack } else { tpl.cruise_sea_skimming });
            let term = val(t, "terminal_altitude").unwrap_or(cruise.min(tpl.terminal_max));
            let r = if air { tpl.air_launched } else { tpl.surface_launched };
            (r, Profile { cruise_alt: cruise, terminal_alt: term, terminal_range: tpl.terminal_range })
        }
    }
}

/// Kinematics of a missile fitted on its published values; `None` when an input is missing.
pub fn kinematics(kind: &str, t: &Table, tpl: &Templates) -> Option<Kinematics> {
    let mass0 = val(t, "mass")?;
    let fall = kind == "free-fall-bomb";
    let range = if fall { 0.0 } else { val(t, "range_max")? };
    let glide = kind == "guided-bomb";
    let (r, profile) = reference(kind, t, tpl);
    let speed = if glide || fall { r.v_launch } else { val(t, "speed_max").or(val(t, "speed_cruise"))? };
    let diameter = val(t, "diameter").unwrap_or(0.2 * storm_core::math::pow(mass0 / 150.0, 1.0 / 3.0));
    let prop = t.get("propulsion").and_then(|q| q.get("value")).and_then(|v| v.as_str()).unwrap_or("");
    // Lot P10.88 bis: the piston engine or electric motor of a loitering munition holds its speed too.
    let air_breathing = has(prop, &["ramjet", "turbojet", "turbofan", "piston", "electric"]) || (val(t, "speed_cruise").is_some() && val(t, "speed_max").is_none());
    let spec = Spec { mass0, diameter, motor: if fall { Motor::Fall } else if glide { Motor::Glide } else if air_breathing { Motor::AirBreathing } else { Motor::Rocket }, burn: None,
        table: vec![Band { alt_min: -100.0, alt_max: 30_000.0, speed }], target_range: range, reference: r, profile };
    let c = calibrate(&spec);
    let p = c.params;
    let (budget, table) = p.sustain.as_ref().map(|s| (s.budget, s.table.iter().map(|b| (b.alt_min, b.alt_max, b.speed)).collect())).unwrap_or((0.0, vec![]));
    Some(Kinematics { air_breathing, mass0: p.mass0, mass_bo: p.mass_bo, burn: p.burn, thrust: p.thrust, area: p.area, k_drag: p.k_drag,
        k_induced: p.k_induced, cn_max: p.cn_max, n_max: p.n_max, v_min: p.v_min, budget, table,
        cruise_alt: profile.cruise_alt, terminal_alt: profile.terminal_alt, terminal_range: profile.terminal_range,
        reference: (r.h_launch, r.v_launch, r.gamma0, r.h_target, r.v_target), target_range: if fall { c.achieved } else { range }, published: !fall, achieved: c.achieved, burnout: c.burnout })
}

/// Physics of a munition (missile or torpedo) and a line for the report.
pub fn munition(t: &Table, traced: &dyn Fn(&str) -> Option<Traced<f64>>, tpl: &Templates) -> (WeaponPhysics, String) {
    let kind = t.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    let text = t.get("guidance").and_then(|q| q.get("value")).and_then(|v| v.as_str());
    let (g, published) = guidance(kind, text);
    let class = match kind {
        "chaff" => WeaponClass::Chaff,
        "flare" => WeaponClass::Flare,
        "acoustic-decoy" => WeaponClass::AcousticDecoy,
        "contact-charge" => WeaponClass::Contact,
        // Lot M11 (point 2.1): rocket-thrown depth charges (RBU-6000).
        "anti-submarine-rocket" => WeaponClass::Rocket,
        k if k.contains("torpedo") => WeaponClass::Torpedo,
        k if INDIRECT_MUNITIONS.contains(&k) => WeaponClass::Indirect,
        _ => WeaponClass::Missile,
    };
    // Lot P10.123 bis: naval mines are recorded in the base (published fits) but the engine does
    // not model mine laying or mine fields yet: no class, no target, not fired.
    // Lot M11: a mine with a published charge is laid and fired by the engine.
    if kind == "naval-mine" && traced("explosive_mass").is_some() {
        let w = WeaponPhysics { warhead_mass: traced("warhead_mass"), explosive_mass: tnt(traced("explosive_mass"), traced("tnt_factor")), class: Some(WeaponClass::Mine),
            guidance: Some(g), targets: [false, true, false, true], range_max: traced("depth_max"), range_min: traced("depth_min"), speed: traced("lay_speed_ship"),
            rate_of_fire: None, kinematics: None, seeker_range: None, cep: traced("lay_speed_submarine"), mass: traced("mass"), endurance: None, single_shot_pk: None };
        let line = format!("mine de fond à influences, fonds de {} à {} m, charge {} kg TNT",
            traced("depth_min").map(|d| format!("{:.0}", d.value)).unwrap_or_else(|| "?".into()), traced("depth_max").map(|d| format!("{:.0}", d.value)).unwrap_or_else(|| "?".into()),
            w.explosive_mass.as_ref().map(|e| format!("{:.0}", e.value)).unwrap_or_else(|| "?".into()));
        return (w, line);
    }
    // Registry 46.1: a drop tank carries fuel on a pylon and is never fired: its fuel rides in
    // `range_max` (kg) and its mass full (empty plus fuel) in `mass` (see `WeaponClass::DropTank`).
    if kind == "drop-tank" {
        let fuel = traced("fuel_capacity");
        let empty = traced("mass");
        let full = match (&fuel, &empty) {
            (Some(f), Some(m)) => Some(Traced::new(f.value + m.value, storm_data::Source::Reconstructed { class: 'C', origin: "drop-tank-fuel-v1".into() },
                if matches!(m.confidence, storm_data::Confidence::Estimated) || matches!(f.confidence, storm_data::Confidence::Estimated) { storm_data::Confidence::Estimated } else { m.confidence })),
            _ => None,
        };
        let line = format!("réservoir largable : {} kg de carburant, {} kg à vide",
            fuel.as_ref().map(|f| format!("{:.0}", f.value)).unwrap_or_else(|| "?".into()), empty.as_ref().map(|m| format!("{:.0}", m.value)).unwrap_or_else(|| "?".into()));
        let w = WeaponPhysics { warhead_mass: None, explosive_mass: None, class: fuel.as_ref().map(|_| WeaponClass::DropTank), guidance: None, targets: [false; 4],
            range_max: fuel, range_min: None, speed: None, rate_of_fire: None, kinematics: None, seeker_range: None, cep: None, mass: full, endurance: None, single_shot_pk: None };
        return (w, line);
    }
    if kind == "naval-mine" {
        let w = WeaponPhysics { warhead_mass: traced("warhead_mass"), explosive_mass: None, class: None, guidance: None, targets: [false; 4],
            range_max: None, range_min: None, speed: None, rate_of_fire: None, kinematics: None, seeker_range: None, cep: None, mass: traced("mass"), endurance: None, single_shot_pk: None };
        return (w, "mine (non modélisée par le moteur)".to_string());
    }
    if matches!(class, WeaponClass::Chaff | WeaponClass::Flare | WeaponClass::AcousticDecoy) {
        // Decoys: the engine gives them their bloom, life and strength by kind (lot P5.6).
        let w = WeaponPhysics { warhead_mass: None, explosive_mass: None, class: Some(class), guidance: None, targets: [false; 4],
            range_max: None, range_min: None, speed: None, rate_of_fire: traced("rate_of_fire"), kinematics: None, seeker_range: None, cep: None, mass: traced("mass"), endurance: None, single_shot_pk: None };
        return (w, "leurre (paramètres du moteur par type)".to_string());
    }
    let targets = match kind {
        "air-to-air-missile" | "surface-to-air-missile" => [true, false, false, false],
        "anti-ship-missile" => [false, true, false, false],
        "land-attack-cruise-missile" | "air-to-surface-missile" | "aircraft-rocket" | "guided-bomb" | "free-fall-bomb" | "loitering-munition" | "anti-tank-missile" => [false, true, true, false],
        k if k.contains("torpedo") => [false, true, false, true],
        "contact-charge" => [false, true, false, false],
        "anti-submarine-rocket" => [false, false, false, true],
        k if INDIRECT_MUNITIONS.contains(&k) => [false, false, true, false],
        _ => [false; 4],
    };
    let range = val(t, "range_max").unwrap_or(0.0);
    let kin = if class == WeaponClass::Missile { kinematics(kind, t, tpl) } else { None };
    let c = |m: &str| storm_data::Source::Reconstructed { class: 'C', origin: m.into() };
    let mut line = format!("guidage {:?}{}", g, if published { "" } else { " (gabarit de la famille)" });
    if class == WeaponClass::Indirect {
        line.push_str(&format!(", tir indirect balistique, portée {:.0} km, ECP {}", range / 1000.0,
            traced("cep").map(|c| format!("{:.0} m", c.value)).unwrap_or_else(|| "inconnu (10 m par défaut)".into())));
    }
    if let Some(k) = kin.as_ref().filter(|_| kind == "free-fall-bomb") {
        line.push_str(&format!(", chute libre : portée {:.1} km largée à {:.0} m et {:.0} m/s ({FALL_MODEL})", k.achieved / 1000.0, k.reference.0, k.reference.1));
    } else if let Some(k) = &kin { line.push_str(&format!(", portée calée {:.0} km pour {:.0} km publiés", k.achieved / 1000.0, range / 1000.0)); }
    else if class == WeaponClass::Missile { line.push_str(", cinématique impossible (masse, vitesse ou portée manquante)"); }
    if kind == "anti-submarine-rocket" { line = format!("grenade anti-sous-marine non guidée, portée {:.1} km, profondeur {}", range / 1000.0,
        traced("depth_max").map(|d| format!("jusqu'à {:.0} m", d.value)).unwrap_or_else(|| "non publiée".into())); }
    if class == WeaponClass::Contact { line = "charge de contact : le porteur l'emmène contre sa cible et explose à son contact".to_string(); }
    if let Some(e) = traced("endurance").filter(|_| kind == "loitering-munition") { line.push_str(&format!(", rôde {:.0} min", e.value / 60.0)); }
    let w = WeaponPhysics {
        warhead_mass: traced("warhead_mass"), explosive_mass: tnt(traced("explosive_mass"), traced("tnt_factor")),
        class: Some(class), guidance: Some(g), targets,
        range_max: traced("range_max").or_else(|| kin.as_ref().filter(|_| kind == "free-fall-bomb").map(|k| Traced::new(k.achieved, c(FALL_MODEL), storm_data::Confidence::Estimated))),
        range_min: traced("range_min"),
        // A glide bomb has no speed of its own: its release speed (template) stands for it (lot P10.87).
        speed: traced("speed_max").or_else(|| traced("speed_cruise"))
            .or_else(|| (kind == "guided-bomb").then(|| Traced::new(tpl.guided_bomb.v_launch, c(CALIB_MODEL), storm_data::Confidence::Estimated)))
            .or_else(|| kin.as_ref().filter(|_| kind == "free-fall-bomb").map(|k| Traced::new(k.reference.1, c(FALL_MODEL), storm_data::Confidence::Estimated))),
        // Lot P10.115: the published interval between two launches of a missile from its launcher.
        rate_of_fire: traced("launch_interval").filter(|t| t.value > 0.0).map(|t| Traced { value: 1.0 / t.value, ..t }),
        kinematics: kin.map(|k| Traced::new(k, c(CALIB_MODEL), storm_data::Confidence::Estimated)),
        // A published acquisition range comes first (lot P10.48), the template otherwise.
        seeker_range: if class == WeaponClass::Indirect { None } else { traced("seeker_range").or_else(|| seeker_range(g, kind, range, tpl).map(|r| Traced::new(r, c(SEEKER_MODEL), storm_data::Confidence::Estimated))) },
        // Lot P10.90: the published CEP of a guided munition too (strikes on land contacts).
        cep: traced("cep"),
        mass: traced("mass"),
        // Lot P10.96: a loitering munition searches its zone for its published endurance.
        endurance: traced("endurance").filter(|_| kind == "loitering-munition"),
        // Lot P10.109: the published single-shot kill probability of a command-guided missile.
        single_shot_pk: traced("single_shot_pk").filter(|_| g == Guidance::Command),
    };
    (w, line)
}

/// Explosive mass as TNT equivalent (tnt-equivalence-v1): the engine reads TNT.
fn tnt(mass: Option<Traced<f64>>, factor: Option<Traced<f64>>) -> Option<Traced<f64>> {
    let m = mass?;
    match factor {
        Some(f) => Some(Traced::new(m.value * f.value, storm_data::Source::Reconstructed { class: 'C', origin: "tnt-equivalence-v1".into() }, storm_data::Confidence::Estimated)),
        None => Some(m),
    }
}

/// Munition kinds fired indirectly on a ballistic trajectory at a point on the ground (lot P10.64).
pub const INDIRECT_MUNITIONS: [&str; 3] = ["ballistic-missile", "guided-rocket", "artillery-rocket"];

/// Physics of a gun; `targets` from the domains of its carriers. A howitzer (kind `howitzer`)
/// fires indirectly at the ground (lot P10.64), with the dispersion of its unguided shells.
pub fn gun(kind: &str, traced: &dyn Fn(&str) -> Option<Traced<f64>>, targets: [bool; 4]) -> WeaponPhysics {
    let indirect = kind == "howitzer";
    WeaponPhysics {
        // A machine gun's ball round counts its muzzle energy (small-arms-kinetic-v1, lot P10.106).
        warhead_mass: None, explosive_mass: tnt(traced("shell_explosive_mass"), traced("tnt_factor")).or_else(|| traced("round_energy_tnt")),
        class: Some(if indirect { WeaponClass::Indirect } else { WeaponClass::Gun }), guidance: Some(Guidance::Unguided),
        targets: if indirect { [false, false, true, false] } else { targets },
        // Lot P10.107: a direct-fire gun opens fire at its published effective range when there
        // is one; beyond it the dispersion wastes the rounds (the Visby's 57 mm drum emptied at
        // 14 km for 4 hits). A howitzer keeps its maximum range.
        range_max: if indirect { traced("range_max").or_else(|| traced("range_effective")) } else { traced("range_effective").or_else(|| traced("range_max")) },
        range_min: traced("range_min").filter(|_| indirect),
        speed: traced("muzzle_velocity"), rate_of_fire: traced("rate_of_fire"), kinematics: None, seeker_range: None,
        cep: if indirect { traced("cep") } else { None },
        mass: None,
        endurance: None,
        single_shot_pk: None,
    }
}
