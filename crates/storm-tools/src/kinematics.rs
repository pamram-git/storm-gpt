//! Missile kinematics calibrated when the base is built (lot P5.3, decision 1c of lot P5).
//!
//! For every guided missile with a DB3K speed table: motor family, profile and reference launch
//! by class, then `storm_core::missile::calibrate` on the published range (key weapons, P5.1)
//! or the DB3K range. The report lists the key weapons and the altitude check of the Kh-31A.

use storm_core::missile::{self, Band, Motor, Reference, Spec};
use storm_data::*;

/// Profile and reference launch of a missile by class (SI).
pub fn class_setup(x: &WeaponDetail, d: usize, air_launched: bool, launch_ref: Option<f64>, cruise_pub: Option<f64>, vmax: f64)
    -> (missile::Profile, Reference) {
    let sea_skimmer = x.cruise_agl > 0.0 && x.cruise_agl < 50.0;
    if d == 0 {
        // Air target: head-on at the same altitude (air-to-air) or climbing from the surface (surface-to-air).
        let profile = missile::Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 };
        let r = if air_launched {
            let h = launch_ref.unwrap_or(10_000.0);
            Reference { h_launch: h, v_launch: 250.0, gamma0: 0.0, h_target: h, v_target: 250.0 }
        } else {
            let h_t = if x.range[0].max > 40_000.0 { 8_000.0 } else { 3_000.0 };
            Reference { h_launch: 10.0, v_launch: 0.0, gamma0: 0.6, h_target: h_t, v_target: 250.0 }
        };
        return (profile, r);
    }
    // Surface or land target. Subsonic missiles cruise low (sea-skimming) all the way; supersonic
    // ones cruise high and make a low final run of 20 km.
    let h_launch = if air_launched { launch_ref.unwrap_or(5_000.0) } else { 10.0 };
    let terminal_alt = if sea_skimmer { x.cruise_agl } else { 10.0 };
    let (cruise, terminal_range) = if vmax < 400.0 {
        (if sea_skimmer { x.cruise_agl } else if x.cruise_asl > 0.0 { x.cruise_asl } else { h_launch.max(100.0) }, 8_000.0)
    } else {
        // Air-launched: cruise at the launch altitude (0); from the surface: the published or DB3K
        // cruise altitude, else 10 km.
        (if air_launched { 0.0 } else { cruise_pub.or((x.cruise_asl > 0.0).then_some(x.cruise_asl)).unwrap_or(10_000.0) }, 20_000.0)
    };
    let profile = missile::Profile { cruise_alt: cruise, terminal_alt, terminal_range };
    let r = Reference { h_launch, v_launch: if air_launched { 250.0 } else { 0.0 }, gamma0: if air_launched { 0.0 } else { 0.3 },
        h_target: if cruise > 0.0 { cruise } else { h_launch }, v_target: 0.0 };
    (profile, r)
}

/// Calibrate every guided missile; returns the French report section.
pub fn calibrate_all(weapons: &mut [Weapon], platforms: &[Platform]) -> String {
    let mut done = 0;
    let mut rows = Vec::new();
    for w in weapons.iter_mut() {
        let published = w.published.as_ref().map(|p| p.value.clone());
        let mass = published.as_ref().and_then(|p| p.mass).or(w.mass.as_ref().map(|m| m.value)).unwrap_or(0.0);
        let Some(det) = w.detail.as_mut() else { continue };
        let x = &mut det.value;
        if !matches!(x.type_code, 2001 | 2012 | 8001..=8003) || mass <= 0.0 { continue; }
        let table: Vec<Band> = x.propulsion.iter().flat_map(|e| e.performance.iter())
            .map(|r| Band { alt_min: r.alt_min.max(0.0), alt_max: r.alt_max, speed: r.speed }).filter(|b| b.speed > 0.0).collect();
        if table.is_empty() { continue; }
        let vmax = table.iter().map(|b| b.speed).fold(0.0, f64::max);
        let kind = x.propulsion.first().map(|e| e.kind);
        let motor = match kind {
            Some(EngineKind::Turbojet | EngineKind::Turbofan | EngineKind::Other(5005)) => Motor::AirBreathing,
            Some(EngineKind::Other(_)) if vmax >= 400.0 => Motor::Rocket,
            _ => if vmax < 400.0 { Motor::AirBreathing } else { Motor::Rocket },
        };
        let Some(d) = published.as_ref().map(|p| p.domain as usize).or_else(|| (0..4).find(|&d| x.range[d].max > 0.0)) else { continue };
        let pub_range = published.as_ref().filter(|p| p.domain as usize == d).map(|p| p.range);
        let target = pub_range.unwrap_or(x.range[d].max);
        if target <= 0.0 { continue; }
        let carriers: Vec<&Platform> = platforms.iter().filter(|p| p.weapons.contains(&w.key)).collect();
        // Launched from aircraft when most carriers fly (a carrier's aviation magazine holds air weapons too).
        let air = carriers.iter().filter(|p| p.domain == Domain::Air).count();
        let air_launched = air > 0 && 2 * air >= carriers.len();
        let launch_ref = published.as_ref().and_then(|p| p.launch_altitude_ref);
        let cruise_pub = published.as_ref().and_then(|p| p.cruise_altitude);
        let (profile, reference) = class_setup(x, d, air_launched, launch_ref, cruise_pub, vmax);
        let burn = published.as_ref().and_then(|p| p.burn_time).or(x.burnout_time);
        let diameter = if x.diameter > 0.0 { x.diameter } else { 0.2 };
        let spec = Spec { mass0: mass, diameter, motor, burn, table: table.clone(), target_range: target, reference,
            profile };
        let c = missile::calibrate(&spec);
        let p = &c.params;
        x.kinematics = Some(Kinematics { air_breathing: motor == Motor::AirBreathing, mass0: p.mass0, mass_bo: p.mass_bo, burn: p.burn, thrust: p.thrust,
            area: p.area, k_drag: p.k_drag, k_induced: p.k_induced, cn_max: p.cn_max, n_max: p.n_max, v_min: p.v_min,
            budget: p.sustain.as_ref().map(|s| s.budget).unwrap_or(0.0), table: table.iter().map(|b| (b.alt_min, b.alt_max, b.speed)).collect(),
            cruise_alt: profile.cruise_alt, terminal_alt: profile.terminal_alt, terminal_range: profile.terminal_range,
            reference: (reference.h_launch, reference.v_launch, reference.gamma0, reference.h_target, reference.v_target),
            target_range: target, published: pub_range.is_some(), achieved: c.achieved, burnout: c.burnout });
        done += 1;
        if pub_range.is_some() {
            rows.push(format!("| {} | {} | {:.0} | {:.0} | {:.0} / {:.0} | {:.2} | {:+.1} % |", w.name, if motor == Motor::Rocket { "fusée" } else { "aérobie" },
                reference.h_launch, target / 1000.0, c.burnout, c.burnout_target, p.k_drag, (c.achieved / target - 1.0) * 100.0));
        }
        // Altitude check of the Kh-31A (published 70 km at 15 km, 50 km at 10 km, 25 km below 6.5 km).
        if w.key == "db3k:weapon:1309" {
            let at = |h: f64| missile::reach(p, &Reference { h_launch: h, v_launch: 250.0, gamma0: 0.0, h_target: h, v_target: 0.0 }, &profile) / 1000.0;
            rows.push(format!("| ↳ Kh-31A tiré à 10 km / 5 km | | | 50 / 25 | | | {:.0} / {:.0} km |", at(10_000.0), at(5_000.0)));
        }
    }
    format!("\n## Cinématique des missiles (P5.3)\n\n{done} missiles calibrés (modèle d'énergie, décision 1c). Poussée de propulsion réglée pour que la vitesse en fin de combustion égale la table de vitesse DB3K à l'altitude de tir de référence ; traînée (fusées) ou budget d'impulsion (aérobies) réglés sur la portée publiée, sinon DB3K. Tir de référence : air-air à 10 km et 250 m/s contre une cible de face à 250 m/s ; sol-air depuis la surface vers une cible à 8 km (portée > 40 km) ou 3 km ; antinavire tiré d'avion à 5 km, de navire au ras de l'eau, profil bas pour les subsoniques, haut puis 20 km de vol final bas pour les supersoniques.\n\n| Arme clé | Moteur | Altitude de tir (m) | Portée cible (km) | Vitesse fin de combustion / table (m/s) | Facteur de traînée | Écart portée |\n|---|---|---|---|---|---|---|\n{}\n", rows.join("\n"))
}
