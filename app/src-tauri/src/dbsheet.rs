//! Sheets of the base (lot D1–D3, 02/12/2026): the full record of a platform, sensor, weapon or
//! means of communication, as the DBS dashboard shows it (every traced value with its class,
//! source, model or comparable object, note), opened from the unit card, from an identified
//! enemy contact on the map, or by a free search (Ctrl+I).

use crate::names::{source_rows, tx, SourceRow};
use storm_data::Base;

/// An object of the base found by the search, or linked from a sheet.
#[derive(serde::Serialize, Clone)]
pub struct Hit {
    key: String,
    name: String,
    /// "platform", "sensor", "weapon" or "comm".
    group: &'static str,
    /// Category, kind or role, and the nations of a platform.
    detail: String,
}

#[derive(serde::Serialize)]
pub struct Sheet {
    key: String,
    name: String,
    group: &'static str,
    detail: String,
    /// Every traced value, in file order.
    fields: Vec<SourceRow>,
    /// A platform: its sensors, weapons and means of communication.
    links: Vec<Hit>,
    /// A sensor, weapon or comm: the platforms that carry it.
    used_by: Vec<Hit>,
    /// Ranges drawn as concentric circles (request of P, 02/12/2026), largest first.
    rings: Vec<Ring>,
}

/// One range of the sheet: kind ("air", "surface", "land", "subsurface", "min", "sensor", "ref",
/// "comm"), the equipment it belongs to on a platform sheet (empty on an equipment sheet), metres.
#[derive(serde::Serialize, Clone)]
pub struct Ring {
    kind: &'static str,
    /// Other target domains of the same range.
    also: Vec<&'static str>,
    name: String,
    m: f64,
}

const DOMAINS: [&str; 4] = ["air", "surface", "land", "subsurface"];

/// Ranges of one weapon: the maximum range with the target domains it engages (weapon physics of
/// the base), else by domain from the imported record; the minimum range when known.
fn weapon_rings(base: &Base, w: &storm_data::Weapon) -> Vec<Ring> {
    let mut out = Vec::new();
    let ph = base.weapon_physics.get(&w.key);
    if let Some(m) = ph.and_then(|p| p.range_max.as_ref()).map(|r| r.value).filter(|m| *m > 0.0) {
        let doms: Vec<&'static str> = DOMAINS.iter().zip(ph.map(|p| p.targets).unwrap_or_default()).filter(|(_, on)| *on).map(|(d, _)| *d).collect();
        out.push(Ring { kind: doms.first().copied().unwrap_or("weapon"), also: doms.iter().skip(1).copied().collect(), name: String::new(), m });
    } else {
        let top = [&w.range_air_max, &w.range_surface_max, &w.range_land_max];
        for (d, kind) in DOMAINS.iter().enumerate() {
            let traced = top.get(d).and_then(|r| r.as_ref()).map(|r| r.value);
            let detail = w.detail.as_ref().map(|x| x.value.range[d].max);
            if let Some(m) = traced.filter(|m| *m > 0.0).or(detail.filter(|m| *m > 0.0)) { out.push(Ring { kind, also: Vec::new(), name: String::new(), m }); }
        }
        // Several domains at the same range: one ring.
        let mut merged: Vec<Ring> = Vec::new();
        for r in out {
            match merged.iter_mut().find(|x| x.m == r.m) { Some(x) => x.also.push(r.kind), None => merged.push(r) }
        }
        out = merged;
    }
    let min = ph.and_then(|p| p.range_min.as_ref()).map(|r| r.value)
        .or_else(|| w.published.as_ref().and_then(|p| p.value.range_min))
        .or_else(|| w.detail.as_ref().map(|x| x.value.range.iter().map(|s| s.min).fold(0.0, f64::max)));
    if let Some(m) = min.filter(|m| *m > 0.0) { out.push(Ring { kind: "min", also: Vec::new(), name: String::new(), m }); }
    out
}

fn sensor_rings(s: &storm_data::Sensor) -> Vec<Ring> {
    let mut out = Vec::new();
    if let Some(r) = s.range_max.as_ref().filter(|r| r.value > 0.0) { out.push(Ring { kind: "sensor", also: Vec::new(), name: String::new(), m: r.value }); }
    if let Some(r) = s.reference_range.as_ref().filter(|r| r.value > 0.0) { out.push(Ring { kind: "ref", also: Vec::new(), name: String::new(), m: r.value }); }
    if let Some(m) = s.detail.as_ref().map(|d| d.value.range_min).filter(|m| *m > 0.0) { out.push(Ring { kind: "min", also: Vec::new(), name: String::new(), m }); }
    out
}

fn sort_rings(mut v: Vec<Ring>) -> Vec<Ring> {
    v.sort_by(|a, b| b.m.total_cmp(&a.m).then(a.kind.cmp(b.kind)).then(a.name.cmp(&b.name)));
    v
}

/// Rings of a platform: the longest range of each of its weapons (with its domain) and of each
/// of its sensors; minimum ranges and comms left out to keep the drawing readable.
fn platform_rings(base: &Base, keys: &[String]) -> Vec<Ring> {
    let mut out = Vec::new();
    let longest = |v: Vec<Ring>| v.into_iter().filter(|r| r.kind != "min").max_by(|a, b| a.m.total_cmp(&b.m));
    for k in keys {
        let found = match base.weapons.iter().find(|w| &w.key == k) {
            Some(w) => longest(weapon_rings(base, w)).map(|r| Ring { name: tx(&w.name), ..r }),
            None => base.sensors.iter().find(|s| &s.key == k).and_then(|s| longest(sensor_rings(s)).map(|r| Ring { name: tx(&s.name), ..r })),
        };
        out.extend(found);
    }
    let mut seen = std::collections::BTreeSet::new();
    out.retain(|r| seen.insert(r.name.clone()));
    sort_rings(out)
}

fn hit_platform(p: &storm_data::Platform) -> Hit {
    Hit { key: p.key.clone(), name: tx(&p.name), group: "platform",
          detail: format!("{}{}", crate::ui::t(storm_data::app6::category_key(p), &[]), if p.nations.is_empty() { String::new() } else { format!(" · {}", p.nations.join(" ")) }) }
}

fn hit(base: &Base, key: &str) -> Option<Hit> {
    if let Some(p) = base.platforms.iter().find(|p| p.key == key) { return Some(hit_platform(p)); }
    if let Some(s) = base.sensors.iter().find(|s| s.key == key) { return Some(Hit { key: s.key.clone(), name: tx(&s.name), group: "sensor", detail: s.kind.clone() }); }
    if let Some(w) = base.weapons.iter().find(|w| w.key == key) { return Some(Hit { key: w.key.clone(), name: tx(&w.name), group: "weapon", detail: w.kind.clone() }); }
    if let Some(c) = base.comms.iter().find(|c| c.key == key) { return Some(Hit { key: c.key.clone(), name: tx(&c.name), group: "comm", detail: format!("{:?}", c.role) }); }
    None
}

/// Key of a sensor, weapon or comm of the base from the name the engine gives its model (the
/// reference name of the base); a suffix in brackets added by the engine is tried away.
pub fn key_by_name(base: &Base, group: &str, name: &str) -> String {
    let find = |n: &str| -> Option<String> {
        match group {
            "sensor" => base.sensors.iter().find(|s| s.name == n).map(|s| s.key.clone()),
            "weapon" => base.weapons.iter().find(|w| w.name == n).map(|w| w.key.clone()),
            _ => base.comms.iter().find(|c| c.name == n).map(|c| c.key.clone()),
        }
    };
    find(name).or_else(|| name.rfind(" (").and_then(|i| find(&name[..i]))).unwrap_or_default()
}

/// Letters and digits only, lower case: "F-16", "f16" and "F 16" meet.
fn norm(s: &str) -> String { s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() }

/// Free search in the base (lot D3): platforms first, then sensors, weapons and comms; a name
/// equal to the query, then starting with it, then containing it.
#[tauri::command(async)]
pub fn db_search(sim: tauri::State<'_, crate::sim::Sim>, query: String) -> Result<Vec<Hit>, String> {
    let base = sim.base().ok_or("engine not running")?;
    let q = norm(&query);
    if q.is_empty() { return Ok(Vec::new()); }
    let names = |key: &str, reference: &str| -> Vec<String> {
        let mut v = vec![norm(reference), norm(key.rsplit(':').next().unwrap_or(key))];
        if let Some(l) = base.texts.names.get(key) { for (n, s) in l.values() { v.push(norm(n)); if !s.is_empty() { v.push(norm(s)); } } }
        v
    };
    let score = |cands: &[String]| -> Option<u8> {
        cands.iter().filter_map(|c| if *c == q { Some(0) } else if c.starts_with(&q) { Some(1) } else if c.contains(&q) { Some(2) } else { None }).min()
    };
    let mut out: Vec<(u8, u8, Hit)> = Vec::new();
    for p in &base.platforms { if let Some(s) = score(&names(&p.key, &p.name)) { out.push((s, 0, hit_platform(p))); } }
    for x in &base.sensors { if let Some(s) = score(&names(&x.key, &x.name)) { out.push((s, 1, hit(&base, &x.key).expect("sensor"))); } }
    for x in &base.weapons { if let Some(s) = score(&names(&x.key, &x.name)) { out.push((s, 2, hit(&base, &x.key).expect("weapon"))); } }
    for x in &base.comms { if let Some(s) = score(&names(&x.key, &x.name)) { out.push((s, 3, hit(&base, &x.key).expect("comm"))); } }
    out.sort_by(|a, b| (a.0, a.1, a.2.name.len(), &a.2.name).cmp(&(b.0, b.1, b.2.name.len(), &b.2.name)));
    Ok(out.into_iter().take(40).map(|x| x.2).collect())
}

/// Full sheet of an object of the base (lot D1).
#[tauri::command(async)]
pub fn db_sheet(sim: tauri::State<'_, crate::sim::Sim>, key: String) -> Result<Sheet, String> {
    let base = sim.base().ok_or("engine not running")?;
    let h = hit(&base, &key).ok_or_else(|| format!("{key}: not in the base"))?;
    let mut links = Vec::new();
    let mut used_by = Vec::new();
    let mut rings = Vec::new();
    if let Some(p) = base.platforms.iter().find(|p| p.key == key) {
        let mut keys: Vec<String> = p.sensors.clone();
        keys.extend(p.weapons.iter().cloned());
        if let Some(ph) = base.physics.get(&p.key) { keys.extend(ph.stores.iter().map(|s| s.weapon.clone())); }
        keys.extend(p.comms.iter().map(|c| c.comm.clone()));
        let mut seen = std::collections::BTreeSet::new();
        let keys: Vec<String> = keys.into_iter().filter(|k| seen.insert(k.clone())).collect();
        rings = platform_rings(&base, &keys);
        links = keys.iter().filter_map(|k| hit(&base, k)).collect();
    } else {
        if let Some(w) = base.weapons.iter().find(|w| w.key == key) { rings = sort_rings(weapon_rings(&base, w)); }
        if let Some(x) = base.sensors.iter().find(|x| x.key == key) { rings = sort_rings(sensor_rings(x)); }
        if let Some(r) = base.comms.iter().find(|c| c.key == key).and_then(|c| c.range.as_ref()).filter(|r| r.value > 0.0) {
            rings = vec![Ring { kind: "comm", also: Vec::new(), name: String::new(), m: r.value }];
        }
        for p in &base.platforms {
            let carries = p.sensors.contains(&key) || p.weapons.contains(&key) || p.comms.iter().any(|c| c.comm == key)
                || base.physics.get(&p.key).is_some_and(|ph| ph.stores.iter().any(|s| s.weapon == key));
            if carries { used_by.push(hit_platform(p)); }
        }
        used_by.sort_by(|a, b| a.name.cmp(&b.name));
    }
    Ok(Sheet { key: h.key.clone(), name: h.name, group: h.group, detail: h.detail, fields: source_rows(&base, &key), links, used_by, rings })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rings_of_weapons_sensors_and_platforms() {
        let base = Base::from_bytes(crate::sim::BASE_OSINT).expect("base");
        let show = |k: &str| {
            let rings = if let Some(p) = base.platforms.iter().find(|p| p.key == k) {
                let mut keys = p.sensors.clone();
                keys.extend(p.weapons.iter().cloned());
                if let Some(ph) = base.physics.get(&p.key) { keys.extend(ph.stores.iter().map(|s| s.weapon.clone())); }
                platform_rings(&base, &keys)
            } else if let Some(w) = base.weapons.iter().find(|w| w.key == k) { sort_rings(weapon_rings(&base, w)) }
            else { sort_rings(sensor_rings(base.sensors.iter().find(|s| s.key == k).expect(k))) };
            for r in &rings { eprintln!("{k}: {} {:?} {} {:.0}", r.kind, r.also, r.name, r.m); }
            rings
        };
        let aster = base.weapons.iter().find(|w| w.name.contains("Aster 15")).expect("aster").key.clone();
        assert!(!show(&aster).is_empty());
        let fremm = base.platforms.iter().find(|p| p.name.contains("Aquitaine")).expect("fremm").key.clone();
        assert!(show(&fremm).len() >= 3);
        let f16 = base.platforms.iter().find(|p| p.name.contains("F-16")).expect("f16").key.clone();
        show(&f16);
        for k in ["dbs:munition:exocet-mm40-block-3", "dbs:munition:mu90-impact"] { if base.weapons.iter().any(|w| w.key == k) { show(k); } }
        let mut no_weapon = 0;
        for w in &base.weapons { if weapon_rings(&base, w).iter().all(|r| r.kind == "min") { no_weapon += 1; } }
        let mut no_sensor = 0;
        for s in &base.sensors { if sensor_rings(s).iter().all(|r| r.kind == "min") { no_sensor += 1; } }
        eprintln!("weapons without range {no_weapon}/{}, sensors {no_sensor}/{}", base.weapons.len(), base.sensors.len());
    }
}
