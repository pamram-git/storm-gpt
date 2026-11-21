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
        explosive: x.warheads.iter().map(|h| h.explosive_mass * h.count as f64).sum(), pok: x.pok,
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
pub fn fit_weapons(e: &mut Engine, base: &Base, cache: &mut BTreeMap<String, Option<u32>>, unit: UnitId, p: &Platform, loadout: Option<&str>) -> Result<(), String> {
    let Some(arms) = p.arms.as_ref().map(|a| &a.value) else { return Ok(()) };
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
