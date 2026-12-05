//! Weapons of the units, built from the compiled equipment base (lot P5.2).
//!
//! Each imported mount fitted to the platform becomes one launcher per weapon type it holds by
//! default (rounds ready, rounds in the mount's reserve, cycle and reload times, arcs);
//! magazines become stores; an aircraft carries one loadout (named in the scenario, otherwise
//! the one with the most guided weapons: provisional until the missions of P8 and P9 choose).

use std::collections::BTreeMap;
use storm_core::engine::weapons::{Arsenal, DecoyKind, Launcher, Seeker, SeekerKind, Store, TorpedoRun, WeaponKind, WeaponModel};
use storm_core::engine::{Engine, UnitId};
use storm_core::time::Tick;
use storm_core::missile::{Band, Params, Profile, Sustain};
use storm_data::{Base, Load, Platform, Weapon};

/// Engine weapon type from a base weapon; `None` when it can engage nothing.
pub fn weapon_model(w: &Weapon, base: &Base) -> Option<WeaponModel> {
    let x = &w.detail.as_ref()?.value;
    let kind = match x.type_code {
        2001 | 2012 | 2014 | 8001..=8003 => WeaponKind::Missile,
        2004 | 2013 => WeaponKind::Gun,
        2002 => WeaponKind::Rocket,
        2003 => WeaponKind::Bomb,
        4001 | 4012 => WeaponKind::Torpedo,
        2005..=2007 => WeaponKind::Decoy,
        _ => WeaponKind::Other,
    };
    let decoy = if kind == WeaponKind::Decoy { decoy_kind(&w.name, x.type_code, x.generation) } else { None };
    let mut range_max = [x.range[0].max, x.range[1].max, x.range[2].max, x.range[3].max];
    // A published range (key weapons, P5.1) sets the launch envelope of its domain.
    if let Some(p) = &w.published { range_max[p.value.domain as usize % 4] = p.value.range; }
    if range_max.iter().all(|r| *r <= 0.0) && decoy.is_none() { return None; }
    let table = x.propulsion.iter().flat_map(|e| e.performance.iter()).map(|r| r.speed).fold(0.0_f64, f64::max);
    // Placeholder speed until the energy model of P5.3: fastest row of the speed table, torpedo
    // speeds, else a figure by family.
    let speed = match (kind, x.torpedo) {
        (WeaponKind::Torpedo, Some(t)) => t.full_speed.max(t.cruise_speed),
        _ if table > 0.0 => table,
        (WeaponKind::Gun, _) => 900.0,
        (WeaponKind::Bomb, _) => 250.0,
        (WeaponKind::Rocket, _) => 600.0,
        _ => 300.0,
    };
    Some(WeaponModel {
        name: w.name.clone(), kind,
        range_min: [x.range[0].min, x.range[1].min, x.range[2].min, x.range[3].min], range_max, speed,
        explosive: x.warheads.iter().map(|h| h.explosive_mass * h.count as f64).sum(), pok: [0.0; 4],
        needs_channel: x.codes.iter().any(|c| matches!(c, 1001 | 1002)),
        kin: x.kinematics.as_ref().map(params),
        profile: x.kinematics.as_ref().map(|k| Profile { cruise_alt: k.cruise_alt, terminal_alt: k.terminal_alt, terminal_range: k.terminal_range })
            .unwrap_or(Profile { cruise_alt: 0.0, terminal_alt: 0.0, terminal_range: 0.0 }),
        stage: None,
        seeker: x.seekers.first().and_then(|sk| seeker(sk, base)),
        lethal_radius: storm_core::engine::weapons::lethal_radius(x.warheads.iter().map(|h| h.explosive_mass * h.count as f64).sum::<f64>()
            * if x.warheads.iter().any(|h| h.type_code == 2008) { 1.5 } else { 1.0 }),
        decoy,
        cep: [x.cep_land, x.cep_surface],
        rounds: rounds_in(&w.name),
        torpedo: x.torpedo.filter(|_| kind == WeaponKind::Torpedo).map(|t| TorpedoRun { cruise_speed: t.cruise_speed, cruise_range: t.cruise_range, full_speed: t.full_speed, full_range: t.full_range }),
        // Weapon code 2025 "launcher occupied during guidance": a wire-guided torpedo. Modern
        // heavyweight torpedoes (150 kg of explosive or more, a run of 15 km or more: UGST,
        // DM2A4, Mk 48, Tp 62) are wire-guided even when the imported source omits the code.
        wire: kind == WeaponKind::Torpedo && (x.codes.contains(&2025)
            || (x.warheads.iter().map(|h| h.explosive_mass * h.count.max(1) as f64).sum::<f64>() >= 150.0
                && x.torpedo.is_some_and(|t| t.full_range.max(t.cruise_range) >= 15_000.0))),
        // Damage points of the warheads (a warhead that releases a stage carries none).
        damage: x.warheads.iter().filter(|h| h.payload.is_none()).map(|h| h.damage_points * h.count.max(1) as f64).sum(),
        rcs: x.rcs.map(|a| a.front).unwrap_or(0.0),
    })
}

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
    };
    let is_decoy = matches!(w.class?, WeaponClass::Chaff | WeaponClass::Flare | WeaponClass::AcousticDecoy);
    // A decoy is released at the dispensing unit: no envelope.
    // A contact charge reaches what its carrier touches (lot P10.103 ter).
    let range = if is_decoy { 1.0 } else if kind == WeaponKind::Contact { storm_core::engine::weapons::RAM_RADIUS }
        else { w.range_max.as_ref().map(|r| r.value).filter(|r| *r > 0.0)? };
    let rmin = w.range_min.as_ref().map(|r| r.value).unwrap_or(0.0);
    let pick = |on: bool, v: f64| if on { v } else { 0.0 };
    let mut range_max = [pick(w.targets[0], range), pick(w.targets[1], range), pick(w.targets[2], range), pick(w.targets[3], range)];
    let mut range_min = [pick(w.targets[0], rmin), pick(w.targets[1], rmin), pick(w.targets[2], rmin), pick(w.targets[3], rmin)];
    // Lot M11: a mine engages nothing by fire; its laying depths ride in `range_min` (see WeaponKind::Mine).
    if kind == WeaponKind::Mine { range_max = [0.0; 4]; range_min = [rmin, range, 0.0, 0.0]; }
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
        needs_channel: matches!(w.guidance, Some(Guidance::SemiActive | Guidance::Command)) && kind == WeaponKind::Missile,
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
        let idx = weapon_index(e, base, cache, weapon);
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

/// Rounds in an imported gun burst, from its name ("… Burst [30 rnds]"); 1 otherwise.
pub fn rounds_in(name: &str) -> u32 {
    let n = name.to_lowercase();
    n.find(" rnds").and_then(|i| n[..i].rsplit(|c: char| !c.is_ascii_digit()).next()?.parse().ok()).unwrap_or(1)
}

/// Kind of an imported decoy (lot P5.6), from its type (2005 expendable, 2006 towed), generation
/// (3001/3002 infrared decoys) and name; `None` for what P5 does not model (smoke, towed
/// targets, decoy vehicles).
pub fn decoy_kind(name: &str, type_code: u32, generation: u32) -> Option<DecoyKind> {
    let n = name.to_lowercase();
    let has = |keys: &[&str]| keys.iter().any(|k| n.contains(k));
    if has(&["smoke", "towed target", "practice"]) { return None; }
    match type_code {
        2006 if has(&["torpedo", "nixie", "slq", "fanfare", "acoustic", "maareech", "sentor", "type 182", "g738", "gi738", "bat-", "atc-"]) => Some(DecoyKind::Acoustic),
        2006 => Some(DecoyKind::Towed),
        // A combined chaff and flare round counts as chaff (the radar threat comes first).
        2005 if has(&["chaff"]) => Some(DecoyKind::Chaff),
        2005 if generation == 3001 || generation == 3002 || has(&["flare"]) => Some(DecoyKind::Flare),
        2005 if has(&[ "rboc", "dlf", "rubber duck", "nulka", "rf decoy", "brite cloud", "gen-x", "ale-", "siren", "floating decoy", "fds-3", "c-gem", "electric jammer", "j/alq"]) => Some(DecoyKind::Chaff),
        2005 => Some(DecoyKind::Acoustic),
        _ => None,
    }
}

/// Engine seeker from an imported seeker sensor: kind by sensor type, range, field of view from its arcs.
fn seeker(sk: &storm_data::Seeker, base: &Base) -> Option<Seeker> {
    let s = base.sensors.iter().find(|x| x.key == sk.sensor)?;
    let code = s.detail.as_ref().map(|d| d.value.type_code).unwrap_or(0);
    let kind = match code {
        2001 => SeekerKind::ActiveRadar, 2002 => SeekerKind::SemiActive, 2004 => SeekerKind::Infrared,
        2003 | 4003 => SeekerKind::Optical, 3001 => SeekerKind::AntiRadiation, 5001..=5099 => SeekerKind::Acoustic,
        _ => return None,
    };
    let range = s.range_max.as_ref().map(|r| r.value).filter(|r| *r > 0.0)?;
    let bits = sk.arcs.count_ones();
    let half_fov = if bits == 0 || bits == 16 { 45.0 } else { (bits as f64 * 22.5 / 2.0).clamp(15.0, 60.0) } * storm_core::math::DEG;
    Some(Seeker { kind, range, half_fov })
}

/// Engine kinematics from the calibrated values of the base.
fn params(k: &storm_data::Kinematics) -> Params {
    Params { mass0: k.mass0, mass_bo: k.mass_bo, burn: k.burn, thrust: k.thrust, area: k.area, k_drag: k.k_drag, k_induced: k.k_induced,
        cn_max: k.cn_max, n_max: k.n_max, v_min: k.v_min,
        sustain: k.air_breathing.then(|| Sustain { budget: k.budget, table: k.table.iter().map(|&(a, b, v)| Band { alt_min: a, alt_max: b, speed: v }).collect() }) }
}

fn ticks(s: f64) -> u64 { (s.max(0.0) * 100.0).round() as u64 }

/// Model index of a weapon, added once per scenario.
fn model_of(e: &mut Engine, base: &Base, cache: &mut BTreeMap<String, Option<u32>>, key: &str) -> Option<u32> {
    let ck = format!("wpn:{key}");
    if let Some(i) = cache.get(&ck) { return *i; }
    let Some(w) = base.weapons.iter().find(|w| w.key == key) else { cache.insert(ck, None); return None };
    let Some(mut m) = weapon_model(w, base) else { cache.insert(ck, None); return None };
    // A warhead that releases another weapon (terminal stage) makes a two-stage missile.
    let payload = w.detail.as_ref().and_then(|d| d.value.warheads.iter().find_map(|h| h.payload.clone()));
    if let Some(pk) = payload.filter(|k| k.starts_with("dbs:weapon:") && k.as_str() != key) {
        let release = base.weapons.iter().find(|x| x.key == pk).and_then(|x| x.detail.as_ref())
            .map(|d| d.value.kinematics.as_ref().map(|k| k.achieved).unwrap_or(d.value.range[1].max) * 0.6).unwrap_or(0.0);
        if let Some(si) = model_of(e, base, cache, &pk) && release > 0.0 { m.stage = Some((si, release)); }
    }
    let missile = m.kind == WeaponKind::Missile && m.kin.is_some();
    let idx = e.add_weapon_model(m);
    // Lot P7.4: the command datalink of a guided missile (its longest), or none.
    if missile {
        let link = w.comms.iter().filter_map(|k| base.comm(k)).filter(|c| c.role == storm_data::CommRole::WeaponLink)
            .filter_map(|c| c.range.as_ref().map(|r| r.value)).fold(0.0, f64::max);
        e.set_weapon_link(idx, link);
    }
    let i = Some(idx);
    cache.insert(ck, i);
    i
}

/// Guided rounds of a loadout (for the default choice).
fn guided(base: &Base, l: &[Load]) -> u32 {
    l.iter().filter(|x| base.weapons.iter().any(|w| w.key == x.weapon && w.detail.as_ref().is_some_and(|d| d.value.type_code == 2001))).map(|x| x.default).sum()
}

/// Fit the weapons of a platform to a unit; `loadout` names an aircraft loadout (part of its name).
#[allow(clippy::too_many_arguments)]
pub fn fit_weapons(e: &mut Engine, base: &Base, cache: &mut BTreeMap<String, Option<u32>>, unit: UnitId, p: &Platform, loadout: Option<&str>,
                   stores: Option<&[crate::file::StoreSpec]>, nation: Option<&str>) -> Result<(), String> {
    let Some(arms) = p.arms.as_ref().map(|a| &a.value) else {
        let ph = base.physics.get(&p.key);
        // Lot P16.8: stores and configurations used by other nations are left out.
        let ok_store = |w: &str| base.store_allowed(&p.key, w, nation);
        // Lot P10.107: a published configuration named by its key or part of its name.
        let from_loadout: Option<Vec<crate::file::StoreSpec>> = match (stores, loadout) {
            (None, Some(n)) => {
                let all: Vec<&storm_data::LoadoutConfig> = ph.map(|ph| ph.loadouts.iter().filter(|l| base.loadout_allowed(&p.key, &l.key, nation)).collect()).unwrap_or_default();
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
                // Decoys are not part of the loadout: the base load stays unless the list names them.
                let decoy = |k: &str| base.weapon_physics.get(k).is_some_and(|w| matches!(w.class, Some(storm_data::WeaponClass::Chaff | storm_data::WeaponClass::Flare | storm_data::WeaponClass::AcousticDecoy)));
                for s in ph.map(|ph| ph.stores.as_slice()).unwrap_or_default() {
                    if decoy(&s.weapon) && ok_store(&s.weapon) && !list.iter().any(|x| x.weapon == s.weapon) { fits.push((s.weapon.clone(), s.count.value)); }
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
                if a.heat > 0 { a.heat = n; } else if a.he + a.ap > 0 { a.he = n; a.ap = 0; }
            }
            let v = crate::ground::vehicle(e, base, cache, p, &kit);
            e.set_vehicle(unit, v)?;
        }
        return fit_weapons_phys(e, base, cache, unit, p, &fits);
    };
    if stores.is_some() { return Err(format!("{}: stores are chosen only on the reconstructed base", p.name)); }
    let mut a = Arsenal::default();
    let mut directors: Vec<&str> = Vec::new();
    for m in &arms.mounts {
        for l in m.weapons.iter().filter(|l| l.default > 0) {
            let Some(w) = model_of(e, base, cache, &l.weapon) else { continue };
            let reserve = m.reserve_weapons.iter().filter(|r| r.weapon == l.weapon).map(|r| r.default).sum();
            let cycle = if l.cycle > 0.0 { l.cycle } else { m.cycle };
            a.launchers.push(Launcher { weapon: w, ready: l.default, capacity: l.default, reserve, cycle: ticks(cycle).max(1),
                reload: ticks(if m.reload > 0.0 { m.reload } else { cycle }).max(1), arcs: if m.arcs == 0 { u16::MAX } else { m.arcs },
                next: Tick(0), loading: None, salvo: None });
            directors.extend(m.directors.iter().map(String::as_str));
        }
    }
    if !arms.loadouts.is_empty() {
        let chosen = match loadout {
            Some(n) => Some(arms.loadouts.iter().find(|l| l.name.to_lowercase().contains(&n.to_lowercase()))
                .ok_or_else(|| format!("{}: no loadout matching {n:?}", p.name))?),
            None => arms.loadouts.iter().max_by_key(|l| (guided(base, &l.weapons), std::cmp::Reverse(l.key.clone()))),
        };
        for l in chosen.into_iter().flat_map(|o| o.weapons.iter()).filter(|l| l.default > 0) {
            let Some(w) = model_of(e, base, cache, &l.weapon) else { continue };
            a.launchers.push(Launcher { weapon: w, ready: l.default, capacity: l.default, reserve: 0, cycle: ticks(if l.cycle > 0.0 { l.cycle } else { 1.0 }).max(1),
                reload: 100, arcs: u16::MAX, next: Tick(0), loading: None, salvo: None });
        }
    }
    for g in &arms.magazines {
        for l in g.weapons.iter().filter(|l| l.default > 0) {
            let Some(w) = model_of(e, base, cache, &l.weapon) else { continue };
            a.stores.push(Store { weapon: w, count: l.default, cycle: ticks(if l.cycle > 0.0 { l.cycle } else { g.cycle }).max(1) });
        }
    }
    if a.launchers.is_empty() && a.stores.is_empty() { return Ok(()); }
    // Fire-control channels: illumination channels of the platform's sensors that can direct its
    // mounts; at least one per director carried when a weapon needs a channel.
    directors.sort_unstable();
    directors.dedup();
    let carried: Vec<&storm_data::Sensor> = directors.iter().filter(|d| p.sensors.iter().any(|s| s == *d))
        .filter_map(|d| base.sensors.iter().find(|s| s.key == *d)).collect();
    a.channels = carried.iter().map(|s| s.detail.as_ref().map(|x| x.value.max_contacts[3]).unwrap_or(0).max(1)).sum();
    let needs = a.launchers.iter().any(|l| e.weapon_model(l.weapon).is_some_and(|m| m.needs_channel));
    if needs && a.channels == 0 { a.channels = 1; }
    e.fit_weapons(unit, a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn burst_sizes_and_decoy_kinds_from_names() {
        assert_eq!(rounds_in("20mm/100 Mk15 Phalanx Blk 1B Burst [300 rnds]"), 300);
        assert_eq!(rounds_in("76mm/62 Super Rapido HE Burst [2 rnds]"), 2);
        assert_eq!(rounds_in("76mm/50 Mk22 Bofors HE"), 1);
        assert_eq!(decoy_kind("Mk182 SRBOC Chaff [Seduction]", 2005, 1002), Some(DecoyKind::Chaff));
        assert_eq!(decoy_kind("Generic Flare Salvo [4x Cartridges, Single Spectral]", 2005, 3001), Some(DecoyKind::Flare));
        assert_eq!(decoy_kind("AN/ALE-50 [RT-1646/ALE]", 2006, 2010), Some(DecoyKind::Towed));
        assert_eq!(decoy_kind("AN/SLQ-25A Nixie", 2006, 2008), Some(DecoyKind::Acoustic));
        assert_eq!(decoy_kind("MG-74", 2005, 2007), Some(DecoyKind::Acoustic));
        assert_eq!(decoy_kind("Smoke Grenade", 2005, 1002), None);
    }
}
