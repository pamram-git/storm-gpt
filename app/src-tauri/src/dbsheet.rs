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
    if let Some(p) = base.platforms.iter().find(|p| p.key == key) {
        let mut keys: Vec<String> = p.sensors.clone();
        keys.extend(p.weapons.iter().cloned());
        if let Some(ph) = base.physics.get(&p.key) { keys.extend(ph.stores.iter().map(|s| s.weapon.clone())); }
        keys.extend(p.comms.iter().map(|c| c.comm.clone()));
        let mut seen = std::collections::BTreeSet::new();
        links = keys.into_iter().filter(|k| seen.insert(k.clone())).filter_map(|k| hit(&base, &k)).collect();
    } else {
        for p in &base.platforms {
            let carries = p.sensors.contains(&key) || p.weapons.contains(&key) || p.comms.iter().any(|c| c.comm == key)
                || base.physics.get(&p.key).is_some_and(|ph| ph.stores.iter().any(|s| s.weapon == key));
            if carries { used_by.push(hit_platform(p)); }
        }
        used_by.sort_by(|a, b| a.name.cmp(&b.name));
    }
    Ok(Sheet { key: h.key.clone(), name: h.name, group: h.group, detail: h.detail, fields: source_rows(&base, &key), links, used_by })
}
