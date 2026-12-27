//! Weapons of the units, built from the compiled equipment base (lot P5.2).
//!
//! P28 (H): an aircraft configuration replaces external stores. Fixed mounts and
//! countermeasures retain the platform inventory unless the list explicitly names them.
//!
//! One launcher per weapon type carried, with its published number (lot P10.3); an aircraft carries
//! the stores named by the scenario or one of its published configurations (lot P10.107). The
//! path of the imported base (mounts, magazines and loadouts of the detailed weapon and platform
//! sheets) was removed with base format 25 (lot M28, point 1b.2).

use std::collections::BTreeMap;
use storm_core::engine::weapons::{Arsenal, DecoyKind, Launcher, Seeker, SeekerKind, TorpedoRun, WeaponKind, WeaponModel};
use storm_core::engine::{Engine, UnitId};
use storm_core::time::Tick;
use storm_core::missile::{Band, Params, Profile, Sustain};
use storm_data::{Base, Platform};

/// TA-09 (H): beyond this range (m) a command-guided missile unable to engage aircraft flies on its
/// own navigation and holds no fire-control channel.
pub const COMMAND_CHANNEL_REACH: f64 = 100_000.0;

/// Engine weapon type from the physics of the reconstructed base (format 11, lot P10.3), without
/// any imported record: family, envelope by target domain, calibrated kinematics, seeker from
/// the guidance (half field of view 30°, template), lethal radius from the explosive mass.
/// The explosive fill comes from storm-dbs: published (class P) or derived by explosive-fraction-v1
/// (class C); a munition without one does no blast damage and is listed in the compilation report.
pub fn weapon_model_phys(name: &str, w: &storm_data::WeaponPhysics) -> Option<WeaponModel> {
    use storm_data::{Guidance, WeaponClass};
    let kind = match w.class? {
        WeaponClass::Missile => WeaponKind::Missile, WeaponClass::Gun => WeaponKind::Gun, WeaponClass::Rocket => WeaponKind::Rocket,
        WeaponClass::Bomb => WeaponKind::Bomb, WeaponClass::Torpedo => WeaponKind::Torpedo,
        WeaponClass::Chaff | WeaponClass::Flare | WeaponClass::AcousticDecoy => WeaponKind::Decoy,
        WeaponClass::Indirect => WeaponKind::Indirect,
        WeaponClass::Contact => WeaponKind::Contact,
        WeaponClass::Mine => WeaponKind::Mine,
        WeaponClass::DropTank => WeaponKind::DropTank,
    };
    let is_decoy = matches!(w.class?, WeaponClass::Chaff | WeaponClass::Flare | WeaponClass::AcousticDecoy);
    // A decoy is released at the dispensing unit: no envelope.
    // A contact charge reaches what its carrier touches (lot P10.103 ter).
    let range = if is_decoy || kind == WeaponKind::DropTank { 1.0 } else if kind == WeaponKind::Contact { storm_core::engine::weapons::RAM_RADIUS }
        // P28 (H): a fixed gun with no published range remains in inventory only.
        else if kind == WeaponKind::Gun && w.range_max.is_none() { 0.0 }
        else { w.range_max.as_ref().map(|r| r.value).filter(|r| *r > 0.0)? };
    let rmin = w.range_min.as_ref().map(|r| r.value).unwrap_or(0.0);
    let pick = |on: bool, v: f64| if on { v } else { 0.0 };
    let mut range_max = [pick(w.targets[0], range), pick(w.targets[1], range), pick(w.targets[2], range), pick(w.targets[3], range)];
    let mut range_min = [pick(w.targets[0], rmin), pick(w.targets[1], rmin), pick(w.targets[2], rmin), pick(w.targets[3], rmin)];
    // Lot M11: a mine engages nothing by fire; its laying depths ride in `range_min` (see WeaponKind::Mine).
    if kind == WeaponKind::Mine { range_max = [0.0; 4]; range_min = [rmin, range, 0.0, 0.0]; }
    // Registry 46.1: a drop tank engages nothing; its fuel and empty mass ride in `cep`.
    let tank = (kind == WeaponKind::DropTank).then(|| {
        let fuel = w.range_max.as_ref().map(|r| r.value).unwrap_or(0.0).max(0.0);
        [fuel, (w.mass.as_ref().map(|m| m.value).unwrap_or(fuel) - fuel).max(0.0)]
    });
    if tank.is_some() { range_max = [0.0; 4]; range_min = [0.0; 4]; }
    let speed = w.speed.as_ref().map(|v| v.value).unwrap_or(300.0);
    let explosive = w.explosive_mass.as_ref().map(|x| x.value).unwrap_or(0.0);
    let seeker = w.seeker_range.as_ref().and_then(|r| {
        let k = match w.guidance? {
            Guidance::ActiveRadar => SeekerKind::ActiveRadar, Guidance::SemiActive => SeekerKind::SemiActive, Guidance::Infrared => SeekerKind::Infrared,
            Guidance::Optical => SeekerKind::Optical, Guidance::AntiRadiation => SeekerKind::AntiRadiation, Guidance::Acoustic => SeekerKind::Acoustic,
            Guidance::HitToKill => SeekerKind::HitToKill,
            _ => return None,
        };
        Some(Seeker { kind: k, range: r.value, half_fov: 30.0 * storm_core::math::DEG })
    });
    let kin = w.kinematics.as_ref().map(|k| params(&k.value));
    let profile = w.kinematics.as_ref().map(|k| Profile { cruise_alt: k.value.cruise_alt, terminal_alt: k.value.terminal_alt, terminal_range: k.value.terminal_range })
        .unwrap_or(Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 });
    let diameter_area = w.kinematics.as_ref().map(|k| k.value.area).unwrap_or(0.0);
    Some(WeaponModel {
        // Lot P10.109: the published single-shot kill probability of a command-guided missile sets
        // its guidance error (command-noise-v1, in the engine's endgame).
        name: name.to_string(), kind, range_min, range_max, speed, explosive, pok: [w.single_shot_pk.as_ref().map(|p| p.value.clamp(0.0, 0.99)).unwrap_or(0.0), 0.0, 0.0, 0.0],
        // TA-09 (25/12/2026): a guidance the compiler reads as « command » also covers inertial and
        // satellite navigation (Kh-101, Kh-555, Geran-2, Iskander): such a missile, unable to engage
        // aircraft and flying far beyond any fire-control radar, needs no channel (a Tu-95MS could
        // not fire its Kh-101 at all).
        needs_channel: kind == WeaponKind::Missile && match w.guidance {
            Some(Guidance::SemiActive) => true,
            Some(Guidance::Command) => w.targets[0] || range < COMMAND_CHANNEL_REACH,
            _ => false,
        },
        kin, profile, stage: None, seeker,
        // Lot M11: a hit-to-kill interceptor kills by striking the target body.
        lethal_radius: if w.guidance == Some(Guidance::HitToKill) { storm_core::engine::weapons::HTK_LETHAL } else { storm_core::engine::weapons::lethal_radius(explosive) },
        decoy: match w.class? { WeaponClass::Chaff => Some(DecoyKind::Chaff), WeaponClass::Flare => Some(DecoyKind::Flare), WeaponClass::AcousticDecoy => Some(DecoyKind::Acoustic), _ => None },
        // Indirect fire (lot P10.64): the CEP at maximum range, constant for a guided round,
        // proportional to the range for an unguided one; 0.64 % of the range when none is given.
        cep: if kind == WeaponKind::Indirect {
            let at_max = w.cep.as_ref().map(|c| c.value).filter(|c| *c > 0.0);
            if matches!(w.guidance, Some(Guidance::Unguided) | None) { [0.0, at_max.map(|c| c / range).unwrap_or(0.0064)] } else { [at_max.unwrap_or(10.0), 0.0] }
        } else if kind == WeaponKind::Missile {
            // A guided munition's published CEP on a land target (lot P10.90).
            [w.cep.as_ref().map(|c| c.value).filter(|c| *c > 0.0).unwrap_or(0.0), 0.0]
        } else if let Some(t) = tank { t
        } else if kind == WeaponKind::Mine {
            // Lot M11: top laying speed of a submarine (m/s).
            [w.cep.as_ref().map(|c| c.value).filter(|c| *c > 0.0).unwrap_or(speed), 0.0]
        } else { [0.0, 0.0] },
        rounds: 1,
        torpedo: (kind == WeaponKind::Torpedo).then_some(TorpedoRun { cruise_speed: speed, cruise_range: range, full_speed: speed, full_range: range }),
        wire: kind == WeaponKind::Torpedo && explosive >= 150.0,
        // Explosive mass as damage (kg TNT), the unit of the staying power of reconstructed ships.
        damage: explosive,
        // Radar cross-section of the munition from ahead: its body cross-section (optical region).
        rcs: diameter_area,
    })
}

/// Fit the weapons of a platform of the reconstructed base: one launcher per weapon type with
/// its published number, all ready; missiles every 2 s, guns at their rate of fire (templates).
/// Stores of a unit's loadout, checked against the stores the base lists for its platform.
pub fn loadout_stores(p: &Platform, ph: Option<&storm_data::PlatformPhysics>, list: &[crate::file::StoreSpec]) -> Result<Vec<(String, u32)>, String> {
    loadout_stores_of(p, ph, list, |_| true, None)
}

/// Same, the stores limited to other nations being refused (lot P16.8).
pub fn loadout_stores_of(p: &Platform, ph: Option<&storm_data::PlatformPhysics>, list: &[crate::file::StoreSpec], allowed: impl Fn(&str) -> bool,
                         nation: Option<&str>) -> Result<Vec<(String, u32)>, String> {
    let compatible: Vec<&str> = ph.map(|ph| ph.stores.iter().map(|s| s.weapon.as_str()).collect()).unwrap_or_default();
    let mut out: Vec<(String, u32)> = Vec::new();
    for s in list {
        if compatible.contains(&s.weapon.as_str()) && !allowed(&s.weapon) {
            return Err(format!("{}: store {:?} not used by {}", p.name, s.weapon, nation.unwrap_or("this nation")));
        }
        if !compatible.contains(&s.weapon.as_str()) {
            return Err(format!("{}: store {:?} not compatible (compatible: {})", p.name, s.weapon,
                               if compatible.is_empty() { "none".to_string() } else { compatible.join(", ") }));
        }
        match out.iter_mut().find(|(w, _)| *w == s.weapon) {
            Some(x) => x.1 += s.count,
            None => out.push((s.weapon.clone(), s.count)),
        }
    }
    // Shared launchers or magazines: the chosen split must fit the published capacity.
    for g in ph.map(|ph| ph.store_groups.as_slice()).unwrap_or_default() {
        let used: u32 = out.iter().filter(|(w, _)| g.members.contains(w)).map(|(_, n)| n).sum();
        if used > g.capacity.value {
            return Err(format!("{}: {used} stores in {:?}, which holds {} ({})", p.name, g.name, g.capacity.value, g.members.join(", ")));
        }
    }
    Ok(out)
}

/// Mass of a loadout against the aircraft's payload (lot P10.76): an error naming both when the
/// stores weigh more than the platform can carry. Decoys and stores of unknown mass are not counted.
pub fn check_payload(p: &Platform, base: &Base, fits: &[(String, u32)]) -> Result<(), String> {
    let Some(max) = base.physics.get(&p.key).and_then(|ph| ph.payload_max.as_ref()).map(|m| m.value) else { return Ok(()) };
    let decoy = |w: &storm_data::WeaponPhysics| matches!(w.class, Some(storm_data::WeaponClass::Chaff | storm_data::WeaponClass::Flare | storm_data::WeaponClass::AcousticDecoy));
    let mass: f64 = fits.iter().filter_map(|(k, n)| base.weapon_physics.get(k).filter(|w| !decoy(w)).and_then(|w| w.mass.as_ref()).map(|m| m.value * f64::from(*n))).sum();
    if mass > max { return Err(format!("{}: stores of {mass:.0} kg, over the payload of {max:.0} kg", p.name)); }
    Ok(())
}

/// Weapon model of a weapon of the reconstructed base, added once (cache key `wpn:<key>`).
pub fn weapon_index(e: &mut Engine, base: &Base, cache: &mut BTreeMap<String, Option<u32>>, weapon: &str) -> Option<u32> {
    let ck = format!("wpn:{weapon}");
    if let Some(i) = cache.get(&ck) { return *i; }
    let name = base.weapons.iter().find(|w| w.key == weapon).map(|w| w.name.clone()).unwrap_or_else(|| weapon.to_string());
    let i = base.weapon_physics.get(weapon).and_then(|w| weapon_model_phys(&name, w)).map(|m| e.add_weapon_model(m));
    if let (Some(i), Some(&flag)) = (i, base.laser.guided.get(weapon)) {
        e.set_weapon_laser_guided(i, flag);
    }
    // Lot P10.96: a loitering munition searches a zone for its published endurance.
    if let (Some(i), Some(en)) = (i, base.weapon_physics.get(weapon).and_then(|w| w.endurance.as_ref())) { e.set_loiter(i, en.value); }
    // Lot P11.5.e: satellite-guided weapons ("-gnss<r>" in the kind compiled by storm-tools).
    if let Some(i) = i
        && let Some(r) = base.weapons.iter().find(|w| w.key == weapon).and_then(|w| w.kind.rsplit("-gnss").next().filter(|_| w.kind.contains("-gnss")))
            .and_then(|r| r.parse::<u8>().ok()) { e.set_gnss_guided(i, r); }
    // Lot P11.7: a ballistic missile is seen by the early-warning satellites.
    if let Some(i) = i && base.weapons.iter().any(|w| w.key == weapon && w.kind.starts_with("ballistic-missile")) { e.set_ballistic(i); }
    // Lot P10.98: its launch mass, for the cargo of transport aircraft.
    if let (Some(i), Some(m)) = (i, base.weapon_physics.get(weapon).and_then(|w| w.mass.as_ref())) { e.set_weapon_mass(i, m.value); }
    cache.insert(ck, i);
    i
}

fn fit_weapons_phys(e: &mut Engine, base: &Base, cache: &mut BTreeMap<String, Option<u32>>, unit: UnitId, p: &Platform, fits: &[(String, u32)]) -> Result<(), String> {
    let mut a = Arsenal::default();
    // The direct-fire weapons of a ground combat vehicle fight through its ground kit (lot P10.42).
    let direct: Vec<&str> = p.ground.as_ref().map(|g| g.value.ammo.iter().map(|x| x.weapon.as_str()).collect()).unwrap_or_default();
    for (weapon, count) in fits.iter().filter(|(w, n)| *n > 0 && !direct.contains(&w.as_str())) {
        // Hypothesis H, lot P28: the attack role unlocks ground bursts.
        // Keep a separate model so a shared gun never changes another role.
        let idx = if p.class == "attack" && p.domain == storm_data::Domain::Air
            && base.weapon_physics.get(weapon).is_some_and(|w| w.class == Some(storm_data::WeaponClass::Gun)) {
            let key = format!("attack:{weapon}");
            if let Some(i) = cache.get(&key) { *i } else {
                let i = weapon_index(e, base, cache, weapon).and_then(|i| e.weapon_model(i).cloned()).map(|mut m| {
                    m.range_max[2] = m.range_max[0];
                    let model = e.add_weapon_model(m);
                    if let Some(&flag) = base.laser.guided.get(weapon) {
                        e.set_weapon_laser_guided(model, flag);
                    }
                    model
                });
                cache.insert(key, i);
                i
            }
        } else { weapon_index(e, base, cache, weapon) };
        let Some(w) = idx else { continue };
        let rof = base.weapon_physics.get(weapon).and_then(|x| x.rate_of_fire.as_ref()).map(|r| r.value).filter(|r| *r > 0.0);
        let cycle = rof.map(|r| 1.0 / r).unwrap_or(2.0);
        // Firing arcs of the mount (lot P10.76), all round when the base gives none.
        let arcs = base.physics.get(&p.key).and_then(|ph| ph.stores.iter().find(|s| s.weapon == *weapon)).map(|s| s.arcs).filter(|a| *a != 0).unwrap_or(u16::MAX);
        a.launchers.push(Launcher { weapon: w, ready: *count, capacity: *count, reserve: 0, cycle: ticks(cycle).max(1),
            reload: ticks(cycle).max(1), arcs, next: Tick(0), loading: None, salvo: None });
    }
    // Lot B5 ter: the heavy machine gun of a ground vehicle (12 to 15 mm) also fires at low air
    // targets (helicopters, drones) through the launchers, with an air-only model; its rounds serve
    // both its ground fire (kit) and this anti-aircraft fire (hypothesis H of version 1: the load
    // is not shared out between the two).
    let kit_ammo: Vec<(String, u32)> = p.ground.as_ref().map(|g| g.value.ammo.iter().map(|a| (a.weapon.clone(), a.he + a.ap)).collect()).unwrap_or_default();
    for (weapon, bursts) in kit_ammo.iter().filter(|(_, n)| *n > 0) {
        if heavy_mg_calibre(base, weapon).is_none() { continue; }
        let Some(w) = aa_mg_index(e, base, cache, weapon) else { continue };
        // A burst about every second; the bursts of its ground fire (mg-burst-v1).
        let cycle = 1.0;
        let bursts = *bursts;
        a.launchers.push(Launcher { weapon: w, ready: bursts, capacity: bursts, reserve: 0, cycle: ticks(cycle).max(1),
            reload: ticks(cycle).max(1), arcs: u16::MAX, next: Tick(0), loading: None, salvo: None });
    }
    if p.class == "fpv-drone" {
        // Hypothesis H, lot blocages 1: reuse the existing RPG-7 damage equivalent at arrival.
        // The zero envelope keeps this game action out of the automatic-fire and launch paths.
        let key = "fpv:impact";
        let impact = match cache.get(key) {
            Some(known) => *known,
            None => {
                let built = base.weapon_physics.get("dbs:munition:rpg-7")
                    .and_then(|w| weapon_model_phys("FPV", w))
                    .map(|mut model| {
                        model.kind = WeaponKind::Fpv;
                        model.range_min = [0.0; 4];
                        model.range_max = [0.0; 4];
                        model.needs_channel = false;
                        e.add_weapon_model(model)
                    });
                // Against armour: the same RPG-7 as a direct-fire round (unguided once it has arrived).
                if built.is_some() && let Some(mut m) = base.weapons.iter().find(|w| w.key == "dbs:munition:rpg-7").and_then(crate::ground::direct_model) {
                    m.name = storm_core::engine::fpv::ARMOUR_MODEL.into();
                    m.kind = storm_core::engine::combat::DKind::Rocket;
                    e.add_direct_model(m);
                }
                cache.insert(key.to_string(), built);
                built
            }
        };
        if let Some(weapon) = impact {
            a.launchers.push(Launcher { weapon, ready: 1, capacity: 1, reserve: 0, cycle: 1,
                reload: 1, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None });
        }
    }
    if a.launchers.is_empty() { return Ok(()); }
    let needs = a.launchers.iter().any(|l| e.weapon_model(l.weapon).is_some_and(|m| m.needs_channel));
    // Fire-control channels: illumination channels of the sensors carried (one entry per set
    // fitted, lot P10.40); two by default when none is published.
    let published: u32 = p.sensors.iter().filter_map(|k| base.sensors.iter().find(|s| s.key == *k))
        .filter_map(|s| s.detail.as_ref().map(|d| d.value.max_contacts[3])).sum();
    if needs { a.channels = if published > 0 { published } else { 2 }; }
    e.fit_weapons(unit, a)
}

/// Published configurations of an aircraft (lot P10.107) as launchers, for the choice of the
/// loadout at rearming (point 7.4, IA2.4): one launcher per store, cycle and arcs as
/// `fit_weapons_phys`; decoys left out (they stay on the aircraft whatever its configuration).
pub fn loadout_catalog(e: &mut Engine, base: &Base, cache: &mut BTreeMap<String, Option<u32>>, p: &Platform) -> Vec<storm_core::engine::airlog::LoadoutDef> {
    let Some(ph) = base.physics.get(&p.key) else { return Vec::new() };
    let decoy = |k: &str| base.weapon_physics.get(k).is_some_and(|w| matches!(w.class, Some(storm_data::WeaponClass::Chaff | storm_data::WeaponClass::Flare | storm_data::WeaponClass::AcousticDecoy)));
    ph.loadouts.iter().map(|l| {
        let launchers = l.items.iter().filter(|(w, n)| *n > 0 && !decoy(w)).filter_map(|(weapon, count)| {
            let w = weapon_index(e, base, cache, weapon)?;
            let rof = base.weapon_physics.get(weapon).and_then(|x| x.rate_of_fire.as_ref()).map(|r| r.value).filter(|r| *r > 0.0);
            let cycle = rof.map(|r| 1.0 / r).unwrap_or(2.0);
            let arcs = ph.stores.iter().find(|s| s.weapon == *weapon).map(|s| s.arcs).filter(|a| *a != 0).unwrap_or(u16::MAX);
            Some(Launcher { weapon: w, ready: *count, capacity: *count, reserve: 0, cycle: ticks(cycle).max(1), reload: ticks(cycle).max(1), arcs, next: Tick(0), loading: None, salvo: None })
        }).collect();
        storm_core::engine::airlog::LoadoutDef { key: l.key.clone(), name: l.name.clone(), launchers }
    }).collect()
}

/// Lot P18.2b: loadout templates of the shared file (name, platform key, stores) added to the
/// catalogs of the aircraft of a loaded scenario, after their published configurations, for the
/// player to order at a rearming (keys `airlog::TEMPLATE_KEY` + name). A template whose stores do
/// not fit its platform or weigh more than its payload is left out (the reason is returned); one
/// with a store limited to other nations is barred to the aircraft of the other nations.
pub fn add_loadout_templates(l: &mut crate::file::Loaded, base: &Base, list: &[(String, String, Vec<crate::file::StoreSpec>)]) -> Vec<String> {
    use storm_core::engine::airlog::{LoadoutDef, TEMPLATE_KEY};
    let mut notes = Vec::new();
    let air: BTreeMap<u32, Vec<UnitId>> = l.engine.units().iter().filter(|u| matches!(u.motion, storm_core::engine::Motion::Air(_)))
        .fold(BTreeMap::new(), |mut m, u| { m.entry(u.platform).or_insert_with(Vec::new).push(u.id); m });
    for (idx, units) in air {
        let Some(p) = base.platforms.get(idx as usize) else { continue };
        let ph = base.physics.get(&p.key);
        let decoy = |k: &str| base.weapon_physics.get(k).is_some_and(|w| matches!(w.class, Some(storm_data::WeaponClass::Chaff | storm_data::WeaponClass::Flare | storm_data::WeaponClass::AcousticDecoy)));
        let first = l.engine.loadout_catalog(idx).len();
        let mut defs: Vec<LoadoutDef> = Vec::new();
        let mut stores_of: Vec<Vec<String>> = Vec::new();
        for (name, _, stores) in list.iter().filter(|(_, k, _)| *k == p.key) {
            let fits = match loadout_stores(p, ph, stores).and_then(|f| check_payload(p, base, &f).map(|_| f)) {
                Ok(f) => f,
                Err(e) => { notes.push(format!("template {name:?}: {e}")); continue }
            };
            let launchers: Vec<Launcher> = fits.iter().filter(|(w, n)| *n > 0 && !decoy(w)).filter_map(|(weapon, count)| {
                let w = weapon_index(&mut l.engine, base, &mut l.models, weapon)?;
                let rof = base.weapon_physics.get(weapon).and_then(|x| x.rate_of_fire.as_ref()).map(|r| r.value).filter(|r| *r > 0.0);
                let cycle = rof.map(|r| 1.0 / r).unwrap_or(2.0);
                let arcs = ph.and_then(|ph| ph.stores.iter().find(|s| s.weapon == *weapon)).map(|s| s.arcs).filter(|a| *a != 0).unwrap_or(u16::MAX);
                Some(Launcher { weapon: w, ready: *count, capacity: *count, reserve: 0, cycle: ticks(cycle).max(1), reload: ticks(cycle).max(1), arcs, next: Tick(0), loading: None, salvo: None })
            }).collect();
            if launchers.is_empty() { notes.push(format!("template {name:?}: no store")); continue }
            stores_of.push(fits.iter().map(|(w, _)| w.clone()).collect());
            defs.push(LoadoutDef { key: format!("{TEMPLATE_KEY}{name}"), name: name.clone(), launchers });
        }
        if defs.is_empty() { continue }
        l.engine.add_loadout_templates(idx, defs);
        for id in units {
            let nation = l.unit_nations.get(&id.0).map(String::as_str);
            let barred: Vec<u16> = stores_of.iter().enumerate().filter(|(_, ws)| ws.iter().any(|w| !base.store_allowed(&p.key, w, nation)))
                .map(|(i, _)| (first + i) as u16).collect();
            l.engine.bar_loadouts(id, barred);
        }
    }
    notes
}

/// Calibre (mm) of a heavy machine gun of the reconstructed base (12 to 15 mm, a gun), else None.
pub fn heavy_mg_calibre(base: &Base, weapon: &str) -> Option<f64> {
    let w = base.weapons.iter().find(|w| w.key == weapon)?;
    let cal = f64::from(w.ground.as_ref()?.value.warhead);
    let gun = base.weapon_physics.get(weapon).is_some_and(|p| p.class == Some(storm_data::WeaponClass::Gun));
    (gun && (12.0..=15.0).contains(&cal)).then_some(cal)
}

/// Air-only weapon model of a vehicle's heavy machine gun (lot B5 ter), added once (cache key `aa:<key>`).
pub fn aa_mg_index(e: &mut Engine, base: &Base, cache: &mut BTreeMap<String, Option<u32>>, weapon: &str) -> Option<u32> {
    let ck = format!("aa:{weapon}");
    if let Some(i) = cache.get(&ck) { return *i; }
    let name = base.weapons.iter().find(|w| w.key == weapon).map(|w| w.name.clone()).unwrap_or_else(|| weapon.to_string());
    let i = base.weapon_physics.get(weapon).and_then(|w| {
        let mut p = w.clone();
        p.targets = [true, false, false, false];
        // One shot is a burst of 10 rounds (mg-burst-v1): ten times the energy of a ball round.
        if let Some(x) = p.explosive_mass.as_mut() { x.value *= 10.0; }
        weapon_model_phys(&name, &p).map(|mut m| { m.rounds = 10; m })
    }).map(|m| e.add_weapon_model(m));
    cache.insert(ck, i);
    i
}

/// Engine kinematics from the calibrated values of the base.
fn params(k: &storm_data::Kinematics) -> Params {
    Params { mass0: k.mass0, mass_bo: k.mass_bo, burn: k.burn, thrust: k.thrust, area: k.area, k_drag: k.k_drag, k_induced: k.k_induced,
        cn_max: k.cn_max, n_max: k.n_max, v_min: k.v_min,
        sustain: k.air_breathing.then(|| Sustain { budget: k.budget, table: k.table.iter().map(|&(a, b, v)| Band { alt_min: a, alt_max: b, speed: v }).collect() }) }
}

fn ticks(s: f64) -> u64 { (s.max(0.0) * 100.0).round() as u64 }

/// Fit the weapons of a platform to a unit; `loadout` names an aircraft loadout (part of its name).
#[allow(clippy::too_many_arguments)]
pub fn fit_weapons(e: &mut Engine, base: &Base, cache: &mut BTreeMap<String, Option<u32>>, unit: UnitId, p: &Platform, loadout: Option<&str>,
                   stores: Option<&[crate::file::StoreSpec]>, nation: Option<&str>) -> Result<(), String> {
    let ph = base.physics.get(&p.key);
    // Lot P16.8: stores and configurations used by other nations are left out.
    let ok_store = |w: &str| base.store_allowed(&p.key, w, nation);
    // Lot P10.107: a published configuration named by its key or part of its name.
    let from_loadout: Option<Vec<crate::file::StoreSpec>> = match (stores, loadout) {
        (None, Some(n)) => {
            let all: Vec<&storm_data::LoadoutConfig> = ph.map(|ph| ph.loadouts.iter().filter(|l| base.loadout_usable(&p.key, l, nation)).collect()).unwrap_or_default();
            let low = n.to_lowercase();
            let l = all.iter().find(|l| l.key == n).or_else(|| all.iter().find(|l| l.name.to_lowercase().contains(&low)))
                .ok_or_else(|| format!("{}: no published configuration matching {n:?} ({})", p.name,
                    if all.is_empty() { "none".to_string() } else { all.iter().map(|l| format!("{} « {} »", l.key, l.name)).collect::<Vec<_>>().join(", ") }))?;
            Some(l.items.iter().map(|(w, c)| crate::file::StoreSpec { weapon: w.clone(), count: *c }).collect())
        }
        _ => None,
    };
    let stores = stores.or(from_loadout.as_deref());
    let fits = match stores {
        Some(list) => {
            let mut fits = loadout_stores_of(p, ph, list, ok_store, nation)?;
            check_payload(p, base, &fits)?;
            // Built-in equipment is not part of the payload selected above.
            let decoy = |k: &str| base.weapon_physics.get(k).is_some_and(|w| matches!(w.class, Some(storm_data::WeaponClass::Chaff | storm_data::WeaponClass::Flare | storm_data::WeaponClass::AcousticDecoy)));
            for s in ph.map(|ph| ph.stores.as_slice()).unwrap_or_default() {
                let fixed = p.domain == storm_data::Domain::Air && s.weapon.starts_with("dbs:weapon:");
                if (fixed || decoy(&s.weapon)) && ok_store(&s.weapon) && !list.iter().any(|x| x.weapon == s.weapon) {
                    fits.push((s.weapon.clone(), s.count.value));
                    if fixed && s.count.value > 0 && let Some(w) = base.weapons.iter().find(|w| w.key == s.weapon) {
                        e.note_fixed_mount(unit, &w.name, s.count.value);
                    }
                }
            }
            fits
        }
        None => ph.map(|ph| ph.stores.iter().filter(|s| ok_store(&s.weapon)).map(|s| (s.weapon.clone(), s.count.value)).collect()).unwrap_or_default(),
    };
    // Lot P10.107: the direct-fire weapons of an attack helicopter's kit follow the chosen stores.
    if stores.is_some() && let Some(kit) = p.ground.as_ref().map(|g| &g.value) && e.vehicle(unit).is_some() {
        let mut kit = kit.clone();
        for a in &mut kit.ammo {
            let n = fits.iter().find(|(w, _)| *w == a.weapon).map_or(0, |(_, n)| *n);
            // Preserve the published split for an inherited fixed mount.
            if a.weapon.starts_with("dbs:weapon:") && n == a.he + a.ap + a.heat + a.sabot { continue; }
            if a.heat > 0 { a.heat = n; } else if a.he + a.ap > 0 { a.he = n; a.ap = 0; }
        }
        let v = crate::ground::vehicle(e, base, cache, p, &kit);
        e.set_vehicle(unit, v)?;
    }
    fit_weapons_phys(e, base, cache, unit, p, &fits)
}
