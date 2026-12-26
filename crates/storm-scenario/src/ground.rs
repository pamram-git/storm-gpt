//! Ground combat kit of a vehicle (lot P6.4): its sights, its signature from its size, its
//! protection and its direct-fire weapons, from the base (format 8).
//!
//! - Sights: every crew sees with the naked eye (6 km instrumented); a vehicle with a gun or a
//!   missile has a day sight (×8 for detection, ×12 for identification, 8 km); a thermal sight
//!   when the imported source gives night vision 40 or more, sharper by generation (40–44: ×6/×10,
//!   45–49: ×8/×14, 50 and above: ×10/×18), 10 km.
//! - Signature: the imported visual ranges of ground vehicles (about 1 km for a tank) are far below
//!   what crews report; the naked-eye detection range is taken as 600 m per imported size class
//!   (tank, size 4: 2.4 km; ×√8 with a day sight: 6.8 km), identification at 30 % of it;
//!   infrared ×1.3.
//! - Protection: armour by face, reactive armour (the face counts it already when its value comes
//!   from the imported source and was not recalibrated by hand), active protection, smoke salvos.
//! - Weapons: each mount of the loadout whose weapon has a direct-fire role.

use std::collections::BTreeMap;
use storm_core::engine::combat::{DKind, DirectModel, Era, Gun, VClass, VDamage, Vehicle};
use storm_core::engine::sense::{Fit, Signature, SensorKind, SensorModel, AIR, LAND, SURFACE};
use storm_core::engine::{Engine, UnitId};
use storm_core::time::Tick;
use storm_data::{ApsKind, Base, EraKind, GroundKit, Platform, Rangefinder, Source, Weapon, FACES};

/// Naked-eye detection range per size class (m), identification share, infrared factor.
pub const SIZE_RANGE: f64 = 600.0;
pub const CLASS_SHARE: f64 = 0.3;
pub const IR_FACTOR: f64 = 1.3;

fn optic(name: &str, kind: SensorKind, zoom: (f64, f64), range: f64, accuracy: f64) -> SensorModel {
    SensorModel {
        name: name.into(), kind, domains: AIR | LAND | SURFACE, range_max: range, scan: 2.0, accuracy_range: accuracy, accuracy_angle: 0.002,
        emitter: None, esm_dbm: 0.0, precise_id: false, zoom, radar: None, sonar: None,
    }
}

/// Sights of a ground vehicle (their French names, shown in the unit card, are also the keys of
/// the cache).
pub fn sights(kit: &GroundKit, armed: bool) -> Vec<SensorModel> {
    let laser = kit.rangefinder == Rangefinder::Laser;
    let mut v = vec![optic("œil nu", SensorKind::Visual, (1.0, 1.0), 6e3, 200.0)];
    if armed { v.push(optic(if laser { "viseur de jour (laser)" } else { "viseur de jour" }, SensorKind::Visual, (8.0, 12.0), 8e3, if laser { 5.0 } else { 100.0 })); }
    if kit.vision >= 40 {
        let (zoom, g) = match kit.vision { 40..=44 => ((6.0, 10.0), 1), 45..=49 => ((8.0, 14.0), 2), _ => ((10.0, 18.0), 3) };
        v.push(optic(&format!("caméra thermique gén. {g}{}", if laser { " (laser)" } else { "" }), SensorKind::Infrared, zoom, 10e3, if laser { 5.0 } else { 100.0 }));
    }
    v
}

/// Signature of a ground vehicle from its size class (see the module notes).
pub fn ground_signature(mut s: Signature, kit: &GroundKit) -> Signature {
    let det = SIZE_RANGE * f64::from(kit.size.max(1));
    s.visual = [det; 4];
    s.visual_class = [det * CLASS_SHARE; 4];
    for i in 0..4 { s.ir[i] = s.ir[i].max(det * IR_FACTOR); s.ir_class[i] = s.ir_class[i].max(det * IR_FACTOR * CLASS_SHARE); }
    s
}

/// Anti-tank missiles that guide themselves after launch (the others are guided by the gunner
/// to the end: wire, radio command or laser beam).
pub const FIRE_AND_FORGET: [&str; 6] = ["Javelin", "Spike", "MMP", "Akeron", "NLAW", "Brimstone"];

/// Calibre (mm) at the head of a weapon name ("125mm Gun 00", "7.62mm PKT"), 0 if none.
fn calibre(name: &str) -> f64 {
    let head: String = name.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    let rest = &name[head.len()..];
    if rest.starts_with("mm") || rest.starts_with(' ') { head.parse().unwrap_or(0.0) } else { 0.0 }
}

/// Direct-fire model of a weapon, if it has a direct-fire role against vehicles.
pub fn direct_model(w: &Weapon) -> Option<DirectModel> {
    let g = w.ground.as_ref().map(|g| g.value.clone()).unwrap_or_default();
    let cat = w.kind.strip_prefix("dbs-").unwrap_or(&w.kind);
    // Reconstructed base (lot P10.42): the calibre is published (mm, in `warhead`), not in the name.
    let cal = if g.class == "dbs" { f64::from(g.warhead) } else { calibre(&w.name) };
    let gun_name = w.name.contains("Gun") && !w.name.contains("MG") && cal >= 60.0;
    let kind = if cat.starts_with("atgm") {
        DKind::Atgm { command: !FIRE_AND_FORGET.iter().any(|n| w.name.contains(n)) }
    } else if cat.starts_with("rocket") {
        DKind::Rocket
    } else if cat.starts_with("gun") || gun_name {
        DKind::Gun
    } else if matches!(cat, "autocannon_ground" | "autocannon_aa" | "aaa" | "crew_served") {
        if cal >= 20.0 { DKind::Autocannon } else { DKind::MachineGun }
    } else {
        return None;
    };
    let range = w.range_land_max.as_ref().map(|r| r.value)?;
    if range <= 0.0 { return None; }
    let speed = match kind {
        DKind::Gun => 1500.0,
        DKind::Autocannon => 1100.0,
        DKind::MachineGun => 800.0,
        DKind::Atgm { .. } => w.published.as_ref().and_then(|p| p.value.max_speed).map_or(200.0, |v| 0.8 * v),
        DKind::Rocket => w.published.as_ref().and_then(|p| p.value.max_speed).map_or(600.0, |v| 0.8 * v),
    };
    // Machine guns carry no penetration in the base: armour-piercing ball, about 0.14·calibre² mm
    // (7.62 mm: 8 mm, 12.7 mm: 23 mm, 14.5 mm: 29 mm at short range); 20 mm when the calibre is unknown.
    let pen_ke = w.penetration_kinetic.as_ref().map_or(0.0, |p| p.value);
    let pen_ke = if kind == DKind::MachineGun && pen_ke <= 0.0 { if cal > 0.0 { 0.14e-3 * cal * cal } else { 0.02 } } else { pen_ke };
    // A rocket pod ripples its rockets (one every half second).
    let cycle = match kind { DKind::Gun => 7.0, DKind::Autocannon => 2.0, DKind::MachineGun => 1.0, DKind::Atgm { .. } => 15.0, DKind::Rocket => 0.5 };
    Some(DirectModel {
        name: w.name.clone(), kind, range,
        pen_ke, ke_range: g.kinetic_range,
        // High explosive against armour: about 0.4·calibre for a gun, 0.35·calibre for a cannon;
        // the ball of a machine gun.
        pen_he: match kind { DKind::Gun => 0.4e-3 * cal, DKind::Autocannon => 0.35e-3 * cal, DKind::MachineGun => pen_ke, DKind::Atgm { .. } => 0.0, DKind::Rocket => 0.4e-3 * cal },
        pen_ce: w.penetration_shaped.as_ref().map_or(0.0, |p| p.value),
        tandem: g.tandem, top_attack: g.top_attack, anti_era: g.anti_era, speed, cycle,
    })
}

/// Vehicle class for the effects of a hit, from the base class and the name.
pub fn vclass(p: &Platform) -> VClass {
    let c = p.class.to_ascii_lowercase().replace('-', " ");
    if c.contains("mbt") || c.contains("tank") && !c.contains("destroyer") && !c.contains("anti") {
        let carousel = ["T-64", "T-72", "T-80", "T-90"].iter().any(|t| p.name.starts_with(t));
        VClass::Tank { carousel }
    } else if ["ifv", "apc", "carrier", "armoured", "armored", "infantry fighting", "recon", "scout"].iter().any(|k| c.contains(k)) {
        VClass::Carrier
    } else {
        VClass::Light
    }
}

/// Published height of a ground platform (m), kept within the span of real vehicles (1 to 6 m:
/// a wrong unit or a raised mast would hide or show it from too far).
pub fn published_height(p: &Platform) -> Option<f64> {
    p.height.as_ref().map(|h| h.value).filter(|h| (1.0..=6.0).contains(h))
}

/// Hull and turret heights scaled to a published overall height, the turret keeping its share.
pub fn scale_height(hull_h: f64, turret_h: f64, height: Option<f64>) -> (f64, f64) {
    match height {
        Some(h) if hull_h + turret_h > 0.0 => { let k = h / (hull_h + turret_h); (hull_h * k, turret_h * k) }
        _ => (hull_h, turret_h),
    }
}

/// Combat vehicle of a platform, registering the direct-fire models it needs (cache by weapon key).
pub fn vehicle(e: &mut Engine, base: &Base, cache: &mut BTreeMap<String, Option<u32>>, p: &Platform, kit: &GroundKit) -> Vehicle {
    let face = |m: &BTreeMap<storm_data::Face, storm_data::Traced<f64>>| -> [f64; 7] { std::array::from_fn(|i| m.get(&FACES[i]).map_or(0.0, |t| t.value)) };
    let ke = face(&p.armour.kinetic);
    // No shaped-charge value for a face: the kinetic one (plain steel or aluminium resists both alike).
    let ce = { let c = face(&p.armour.shaped); std::array::from_fn(|i| if c[i] > 0.0 { c[i] } else { ke[i] }) };
    let era = kit.era_kind.map(|k| match k { EraKind::Light => Era::Light, EraKind::Heavy => Era::Heavy, EraKind::Relikt => Era::Relikt });
    // A face whose value was recalibrated by hand is bare armour; imported values count the bricks.
    let era_in_armour = std::array::from_fn(|i| era.is_some() && !p.armour.kinetic.get(&FACES[i]).is_some_and(|t| matches!(t.source, Source::Manual { .. })));
    let mut guns = Vec::new();
    for a in &kit.ammo {
        let Some(w) = base.weapons.iter().find(|w| w.key == a.weapon) else { continue };
        let key = format!("dm:{}", w.key);
        let model = match cache.get(&key) {
            Some(m) => *m,
            None => {
                let model = direct_model(w).map(|m| e.add_direct_model(m));
                if let (Some(id), Some(&flag)) = (model, base.laser.guided.get(&w.key)) {
                    e.set_direct_laser_guided(id, flag);
                }
                cache.insert(key, model);
                model
            }
        };
        if let Some(model) = model { guns.push(Gun { model, he: a.he, ap: a.ap, heat: a.heat, sabot: a.sabot, next: Tick(0) }); }
    }
    let class = vclass(p);
    let width = p.width.as_ref().map_or(1.0 + 0.6 * f64::from(kit.size), |w| w.value);
    let has_turret = guns.iter().any(|g| e.direct_model(g.model).is_some_and(|m| matches!(m.kind, DKind::Gun | DKind::Autocannon)));
    let (hull_h, turret_h) = match class {
        VClass::Tank { .. } => (1.6, 0.7),
        VClass::Carrier => (1.9, if has_turret { 0.5 } else { 0.0 }),
        VClass::Light => (2.2, 0.0),
    };
    // Point 24.31: the published height, when there is one, sets the silhouette (lines of sight
    // between ground units, hull-down), shared between hull and turret as in the defaults.
    let (hull_h, turret_h) = scale_height(hull_h, turret_h, published_height(p));
    Vehicle {
        ke, ce, era, era_left: kit.era, era_in_armour,
        aps_hard: kit.aps.is_some_and(|a| a.kind == ApsKind::Hard), aps_shots: kit.aps.map_or(0, |a| a.shots),
        smoke: kit.smoke,
        rangefinder: match kit.rangefinder { Rangefinder::None => 0, Rangefinder::Simple => 1, Rangefinder::Optical => 2, Rangefinder::Laser => 3 },
        fire_control: (f64::from(kit.fire_control) / 99.0).clamp(0.0, 1.0), stabilised: kit.stabiliser >= 2, thermal: kit.vision >= 40,
        length: p.length.as_ref().map_or(1.9 * width, |l| l.value), width, hull_h, turret_h, class, crew: p.crew.as_ref().map_or(3, |c| c.value.min(255) as u8), guns, damage: VDamage::default(), shots: 0,
    }
}

/// A soft vehicle (radar, launcher, truck) for a ground unit without an imported sheet: 15 mm of
/// steel, the size of a large truck, no direct-fire weapon.
pub fn soft_vehicle(p: &Platform) -> Vehicle {
    Vehicle {
        ke: [0.015; 7], ce: [0.015; 7], era: None, era_left: [0; 7], era_in_armour: [false; 7], aps_hard: false, aps_shots: 0, smoke: 0,
        rangefinder: 0, fire_control: 0.0, stabilised: false, thermal: false,
        length: p.length.as_ref().map(|l| l.value).filter(|v| (2.0..30.0).contains(v)).unwrap_or(9.0),
        width: p.width.as_ref().map(|w| w.value).filter(|v| (1.5..6.0).contains(v)).unwrap_or(2.8), hull_h: published_height(p).unwrap_or(3.0), turret_h: 0.0,
        class: VClass::Light, crew: p.crew.as_ref().map_or(3, |c| c.value.clamp(1, 255) as u8), guns: vec![], damage: VDamage::default(), shots: 0,
    }
}

/// Fit the ground kit to a unit: sights added to the sensors already fitted, combat vehicle.
pub fn fit_ground(e: &mut Engine, base: &Base, cache: &mut BTreeMap<String, Option<u32>>, unit: UnitId, p: &Platform) -> Result<(), String> {
    let Some(kit) = p.ground.as_ref().map(|g| &g.value) else {
        // Ground units without an imported sheet (imported batteries, radars, sites): soft targets
        // for direct fire, with the crews' eyes (lot P6.10).
        // An installation (lot P10.92) is a structure, not a vehicle: it takes its damage on its footprint.
        let installation = base.physics.get(&p.key).and_then(|x| x.structure.as_ref()).is_some_and(|s| s.value.function != storm_data::StructureFn::GroundSystem);
        if p.domain == storm_data::Domain::Ground && !installation {
            let eye = optic("œil nu", SensorKind::Visual, (1.0, 1.0), 6e3, 200.0);
            let model = match cache.get("sight:œil nu") { Some(Some(i)) => *i, _ => { let i = e.add_sensor_model(eye); cache.insert("sight:œil nu".into(), Some(i)); i } };
            let mut fits: Vec<Fit> = e.fits(unit).to_vec();
            fits.push(Fit { model, on: true });
            e.fit_sensors(unit, fits)?;
            e.set_vehicle(unit, soft_vehicle(p))?;
        }
        return Ok(());
    };
    let v = vehicle(e, base, cache, p, kit);
    let mut fits: Vec<Fit> = e.fits(unit).to_vec();
    for (slot, m) in sights(kit, !v.guns.is_empty()).into_iter().enumerate() {
        let key = format!("sight:{}", m.name);
        let model = match cache.get(&key) { Some(Some(i)) => *i, _ => { let i = e.add_sensor_model(m); cache.insert(key, Some(i)); i } };
        if slot != 0 && kit.rangefinder == Rangefinder::Laser {
            e.set_laser_designator(model, true);
        }
        fits.push(Fit { model, on: true });
    }
    e.fit_sensors(unit, fits)?;
    e.set_vehicle(unit, v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calibre_and_signature() {
        assert_eq!(calibre("125mm Gun 00"), 125.0);
        assert_eq!(calibre("7.62mm PKT CMG"), 7.62);
        assert_eq!(calibre("9M119M Invar"), 0.0);
        assert_eq!(calibre("12.7 NSVT AAMG"), 12.7);
        let kit = GroundKit { era_kind: None, era: [0; 7], aps: None, smoke: 2, rangefinder: Rangefinder::Laser, vision: 47, fire_control: 50, stabiliser: 4, size: 4, amphibious: false, ammo: vec![], amphibious_speed: 0.0 };
        let s = ground_signature(Signature::default(), &kit);
        assert_eq!(s.visual[0], 2400.0);
        assert!((s.visual_class[1] - 720.0).abs() < 1e-9 && (s.ir[3] - 3120.0).abs() < 1e-9);
        let names: Vec<String> = sights(&kit, true).into_iter().map(|m| m.name).collect();
        assert_eq!(names, ["œil nu", "viseur de jour (laser)", "caméra thermique gén. 2 (laser)"]);
        assert_eq!(sights(&kit, false).len(), 2);
    }

    #[test]
    fn published_height_sets_the_silhouette() {
        // Point 24.31: a 2.4 m tank keeps the 1.6 / 0.7 split of the default, scaled.
        let (h, t) = scale_height(1.6, 0.7, Some(2.4));
        assert!((h + t - 2.4).abs() < 1e-12 && (t / (h + t) - 0.7 / 2.3).abs() < 1e-12);
        assert_eq!(scale_height(1.6, 0.7, None), (1.6, 0.7));
        assert_eq!(scale_height(2.2, 0.0, Some(3.4)), (3.4, 0.0));
    }
}
