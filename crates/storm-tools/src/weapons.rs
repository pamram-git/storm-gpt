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
pub const SEEKER_MODEL: &str = "seeker-template-v1";

fn has(text: &str, keys: &[&str]) -> bool { let t = text.to_lowercase(); keys.iter().any(|k| t.contains(k)) }

/// Guidance from the published description, else the family's usual one.
pub fn guidance(kind: &str, text: Option<&str>) -> (Guidance, bool) {
    if let Some(t) = text {
        let g = if has(t, &["semi-active"]) { Guidance::SemiActive }
            else if has(t, &["active radar", "active-passive radar"]) { Guidance::ActiveRadar }
            else if has(t, &["infrared"]) { Guidance::Infrared }
            else if has(t, &["acoustic", "wake"]) { Guidance::Acoustic }
            else if has(t, &["passive radio"]) { Guidance::AntiRadiation }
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
pub fn seeker_range(g: Guidance, kind: &str, range: f64) -> Option<f64> {
    match g {
        Guidance::ActiveRadar if kind == "air-to-air-missile" => Some(15_000.0_f64.min(range)),
        Guidance::ActiveRadar => Some(20_000.0_f64.min(range)),
        Guidance::SemiActive | Guidance::Infrared | Guidance::AntiRadiation | Guidance::Optical => Some(range),
        Guidance::Acoustic => Some(2_000.0),
        _ => None,
    }
}

fn val(t: &Table, f: &str) -> Option<f64> {
    let q = t.get(f)?.as_table()?;
    if q.get("class").and_then(|c| c.as_str()) == Some("I") { return None; }
    match q.get("value")? { toml::Value::Float(x) => Some(*x), toml::Value::Integer(i) => Some(*i as f64), _ => None }
}

/// Reference launch and profile of the calibration by family.
fn reference(kind: &str, t: &Table) -> (Reference, Profile) {
    let flat = Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 };
    match kind {
        "air-to-air-missile" => (Reference { h_launch: 10_000.0, v_launch: 300.0, gamma0: 0.0, h_target: 10_000.0, v_target: 300.0 }, flat),
        "surface-to-air-missile" => (Reference { h_launch: 10.0, v_launch: 0.0, gamma0: 1.2, h_target: 5_000.0, v_target: 0.0 }, flat),
        _ => {
            let air = val(t, "launch_altitude_max").is_some() && val(t, "launch_altitude_min").is_some();
            let cruise = val(t, "cruise_altitude").or(val(t, "terminal_altitude")).unwrap_or(if kind == "land-attack-cruise-missile" { 50.0 } else { 15.0 });
            let term = val(t, "terminal_altitude").unwrap_or(cruise.min(10.0));
            let r = if air { Reference { h_launch: 5_000.0, v_launch: 250.0, gamma0: 0.0, h_target: 0.0, v_target: 0.0 } }
                else { Reference { h_launch: 10.0, v_launch: 0.0, gamma0: 0.2, h_target: 0.0, v_target: 0.0 } };
            (r, Profile { cruise_alt: cruise, terminal_alt: term, terminal_range: 10_000.0 })
        }
    }
}

/// Kinematics of a missile fitted on its published values; `None` when an input is missing.
pub fn kinematics(kind: &str, t: &Table) -> Option<Kinematics> {
    let mass0 = val(t, "mass")?;
    let range = val(t, "range_max")?;
    let speed = val(t, "speed_max").or(val(t, "speed_cruise"))?;
    let diameter = val(t, "diameter").unwrap_or(0.2 * storm_core::math::pow(mass0 / 150.0, 1.0 / 3.0));
    let prop = t.get("propulsion").and_then(|q| q.get("value")).and_then(|v| v.as_str()).unwrap_or("");
    let air_breathing = has(prop, &["ramjet", "turbojet", "turbofan"]) || (val(t, "speed_cruise").is_some() && val(t, "speed_max").is_none());
    let (r, profile) = reference(kind, t);
    let spec = Spec { mass0, diameter, motor: if air_breathing { Motor::AirBreathing } else { Motor::Rocket }, burn: None,
        table: vec![Band { alt_min: -100.0, alt_max: 30_000.0, speed }], target_range: range, reference: r, profile };
    let c = calibrate(&spec);
    let p = c.params;
    let (budget, table) = p.sustain.as_ref().map(|s| (s.budget, s.table.iter().map(|b| (b.alt_min, b.alt_max, b.speed)).collect())).unwrap_or((0.0, vec![]));
    Some(Kinematics { air_breathing, mass0: p.mass0, mass_bo: p.mass_bo, burn: p.burn, thrust: p.thrust, area: p.area, k_drag: p.k_drag,
        k_induced: p.k_induced, cn_max: p.cn_max, n_max: p.n_max, v_min: p.v_min, budget, table,
        cruise_alt: profile.cruise_alt, terminal_alt: profile.terminal_alt, terminal_range: profile.terminal_range,
        reference: (r.h_launch, r.v_launch, r.gamma0, r.h_target, r.v_target), target_range: range, published: true, achieved: c.achieved, burnout: c.burnout })
}

/// Physics of a munition (missile or torpedo) and a line for the report.
pub fn munition(t: &Table, traced: &dyn Fn(&str) -> Option<Traced<f64>>) -> (WeaponPhysics, String) {
    let kind = t.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    let text = t.get("guidance").and_then(|q| q.get("value")).and_then(|v| v.as_str());
    let (g, published) = guidance(kind, text);
    let class = match kind {
        "chaff" => WeaponClass::Chaff,
        "flare" => WeaponClass::Flare,
        "acoustic-decoy" => WeaponClass::AcousticDecoy,
        k if k.contains("torpedo") => WeaponClass::Torpedo,
        k if INDIRECT_MUNITIONS.contains(&k) => WeaponClass::Indirect,
        _ => WeaponClass::Missile,
    };
    if matches!(class, WeaponClass::Chaff | WeaponClass::Flare | WeaponClass::AcousticDecoy) {
        // Decoys: the engine gives them their bloom, life and strength by kind (lot P5.6).
        let w = WeaponPhysics { warhead_mass: None, explosive_mass: None, class: Some(class), guidance: None, targets: [false; 4],
            range_max: None, range_min: None, speed: None, rate_of_fire: traced("rate_of_fire"), kinematics: None, seeker_range: None, cep: None, mass: traced("mass") };
        return (w, "leurre (paramètres du moteur par type)".to_string());
    }
    let targets = match kind {
        "air-to-air-missile" | "surface-to-air-missile" => [true, false, false, false],
        "anti-ship-missile" => [false, true, false, false],
        "land-attack-cruise-missile" | "air-to-surface-missile" | "aircraft-rocket" => [false, true, true, false],
        k if k.contains("torpedo") => [false, true, false, true],
        k if INDIRECT_MUNITIONS.contains(&k) => [false, false, true, false],
        _ => [false; 4],
    };
    let range = val(t, "range_max").unwrap_or(0.0);
    let kin = if class == WeaponClass::Missile { kinematics(kind, t) } else { None };
    let c = |m: &str| storm_data::Source::Reconstructed { class: 'C', origin: m.into() };
    let mut line = format!("guidage {:?}{}", g, if published { "" } else { " (gabarit de la famille)" });
    if class == WeaponClass::Indirect {
        line.push_str(&format!(", tir indirect balistique, portée {:.0} km, ECP {}", range / 1000.0,
            traced("cep").map(|c| format!("{:.0} m", c.value)).unwrap_or_else(|| "inconnu (10 m par défaut)".into())));
    }
    if let Some(k) = &kin { line.push_str(&format!(", portée calée {:.0} km pour {:.0} km publiés", k.achieved / 1000.0, range / 1000.0)); }
    else if class == WeaponClass::Missile { line.push_str(", cinématique impossible (masse, vitesse ou portée manquante)"); }
    let w = WeaponPhysics {
        warhead_mass: traced("warhead_mass"), explosive_mass: tnt(traced("explosive_mass"), traced("tnt_factor")),
        class: Some(class), guidance: Some(g), targets,
        range_max: traced("range_max"), range_min: traced("range_min"),
        speed: traced("speed_max").or_else(|| traced("speed_cruise")), rate_of_fire: None,
        kinematics: kin.map(|k| Traced::new(k, c(CALIB_MODEL), storm_data::Confidence::Estimated)),
        // A published acquisition range comes first (lot P10.48), the template otherwise.
        seeker_range: if class == WeaponClass::Indirect { None } else { traced("seeker_range").or_else(|| seeker_range(g, kind, range).map(|r| Traced::new(r, c(SEEKER_MODEL), storm_data::Confidence::Estimated))) },
        cep: if class == WeaponClass::Indirect { traced("cep") } else { None },
        mass: traced("mass"),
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
        warhead_mass: None, explosive_mass: tnt(traced("shell_explosive_mass"), traced("tnt_factor")),
        class: Some(if indirect { WeaponClass::Indirect } else { WeaponClass::Gun }), guidance: Some(Guidance::Unguided),
        targets: if indirect { [false, false, true, false] } else { targets },
        range_max: traced("range_max").or_else(|| traced("range_effective")), range_min: traced("range_min").filter(|_| indirect),
        speed: traced("muzzle_velocity"), rate_of_fire: traced("rate_of_fire"), kinematics: None, seeker_range: None,
        cep: if indirect { traced("cep") } else { None },
        mass: None,
    }
}
