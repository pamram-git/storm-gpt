//! Merge of WinSPMBT ground vehicles into their DB3K counterparts (lot P0, task P0.5).
//!
//! Pairs come from the study's cross-reference (`xref_terrestre.db3`, built from normalised names),
//! restricted to high and medium confidence, then adjusted by `data/corrections.toml`
//! (forced pairs and rejected pairs). The DB3K record survives; WinSPMBT contributes what
//! DB3K lacks (armour) and every value keeps its source, so the merge rule of E7 §3 applies.

use rusqlite::Connection;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use storm_data::*;

#[derive(Debug, Default, Deserialize)]
pub struct Corrections {
    /// Pairs imposed by hand: WinSPMBT key `nation:slot` -> DB3K ground unit id.
    #[serde(default)]
    pub pair: Vec<Pair>,
    /// Pairs from the cross-reference that must not be merged.
    #[serde(default)]
    pub reject: Vec<Pair>,
    /// Enrichment imposed by hand: WinSPMBT record completed from a DB3K ground unit of a nation outside the theatre.
    #[serde(default)]
    pub enrich: Vec<Pair>,
    /// Equipment of a nation absent from WinSPMBT, attached to the record of another nation.
    #[serde(default)]
    pub attach: Vec<Attach>,
}

#[derive(Debug, Deserialize)]
pub struct Attach { pub nation: String, pub spmbt: String, pub reason: String }

#[derive(Debug, Deserialize)]
pub struct Pair {
    pub spmbt: String,
    pub db3k: i64,
    /// Why the pair is forced or rejected (kept for review, not used by the merge).
    #[serde(default)]
    #[allow(dead_code)]
    pub reason: String,
}

impl Corrections {
    pub fn load(p: &Path) -> Result<Corrections, String> {
        let s = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        toml::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
    }
}

/// WinSPMBT platform key -> DB3K platform key, one DB3K target per WinSPMBT record.
///
/// DB3K keeps one record per operating nation, and the cross-reference may point at another
/// nation's copy: the target is the DB3K record of the same name in the base, preferring one
/// operated by the same nation as the WinSPMBT record.
pub fn pairs(x: &Connection, platforms: &[Platform], c: &Corrections) -> Result<BTreeMap<String, String>, String> {
    let e = |x: rusqlite::Error| x.to_string();
    let spmbt: BTreeMap<&str, &Platform> = platforms.iter().filter(|p| p.key.starts_with("spmbt:")).map(|p| (p.key.as_str(), p)).collect();
    let mut by_name: BTreeMap<String, Vec<&Platform>> = BTreeMap::new();
    for p in platforms.iter().filter(|p| p.key.starts_with("db3k:groundunit:")) { by_name.entry(p.name.to_lowercase()).or_default().push(p); }
    let rejected: BTreeSet<(String, String)> = c.reject.iter().map(|r| (format!("spmbt:{}", r.spmbt), format!("db3k:groundunit:{}", r.db3k))).collect();
    let mut st = x.prepare(
        "select s.nation_id, s.unit_slot, x.source_name, x.score from equipment_spmbt_units s
           join xref x on x.equipment_id = s.equipment_id
          where x.source = 'DB3K' and x.confidence in ('high', 'medium') and x.source_id like 'GroundUnit:%'
          order by s.nation_id, s.unit_slot, x.score desc, x.source_name").map_err(e)?;
    let mut out = BTreeMap::new();
    let rows = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?, r.get::<_, f64>(3)?))).map_err(e)?;
    for row in rows {
        let (nation, slot, name, _score) = row.map_err(e)?;
        let s_key = format!("spmbt:{nation}:{slot}");
        let Some(s) = spmbt.get(s_key.as_str()) else { continue };
        if out.contains_key(&s_key) { continue; }
        let Some(cands) = by_name.get(&name.trim().to_lowercase()) else { continue };
        let target = cands.iter().find(|d| d.nations.iter().any(|n| s.nations.contains(n))).or(cands.first());
        let Some(d) = target else { continue };
        if rejected.contains(&(s_key.clone(), d.key.clone())) { continue; }
        out.insert(s_key, d.key.clone());
    }
    for p in &c.pair { out.insert(format!("spmbt:{}", p.spmbt), format!("db3k:groundunit:{}", p.db3k)); }
    Ok(out)
}

/// WinSPMBT records not merged, with the best DB3K record of the same equipment (any operator):
/// a ground unit (single vehicle) when there is one, otherwise a mobile facility (CMO group).
pub fn enrichment(x: &Connection, platforms: &[Platform], c: &Corrections) -> Result<Vec<(String, bool, i64)>, String> {
    let e = |x: rusqlite::Error| x.to_string();
    let mut st = x.prepare(
        "select x.source_id from equipment_spmbt_units s join xref x on x.equipment_id = s.equipment_id
          where s.nation_id = ?1 and s.unit_slot = ?2 and x.source = 'DB3K' and x.confidence in ('high', 'medium')
            and (x.source_id like 'GroundUnit:%' or x.source_id like 'Facility:%')
          order by x.source_id like 'Facility:%', x.score desc, x.source_id limit 1").map_err(e)?;
    let forced: BTreeMap<String, i64> = c.enrich.iter().map(|p| (format!("spmbt:{}", p.spmbt), p.db3k)).collect();
    let mut out = Vec::new();
    for p in platforms.iter().filter(|p| p.key.starts_with("spmbt:")) {
        if let Some(&id) = forced.get(&p.key) { out.push((p.key.clone(), false, id)); continue; }
        let mut it = p.key.split(':').skip(1).map(|v| v.parse::<i64>());
        let (Some(Ok(n)), Some(Ok(sl))) = (it.next(), it.next()) else { continue };
        if let Ok(sid) = st.query_row([n, sl], |r| r.get::<_, String>(0)) {
            let facility = sid.starts_with("Facility:");
            if let Some(Ok(id)) = sid.split(':').nth(1).map(|v| v.parse::<i64>()) { out.push((p.key.clone(), facility, id)); }
        }
    }
    Ok(out)
}

/// Complete `p` with the values of `other` by merge rank; service dates and nations of `p` are kept.
/// From a group (`kit_only`), only the sensor and weapon fit is taken: its physical values describe a formation.
pub fn enrich(p: &mut Platform, other: Platform, kit_only: bool) {
    for k in &other.sensors { if !p.sensors.contains(k) { p.sensors.push(k.clone()); } }
    for k in &other.weapons { if !p.weapons.contains(k) { p.weapons.push(k.clone()); } }
    p.merged_from.push(other.key);
    if p.arms.is_none() { p.arms = other.arms; }
    if kit_only { return; }
    if p.ground.is_none() { p.ground = other.ground; }
    if p.protection.is_none() { p.protection = other.protection; }
    p.length = merge(p.length.take(), other.length);
    p.width = merge(p.width.take(), other.width);
    p.height = merge(p.height.take(), other.height);
    p.mass = merge(p.mass.take(), other.mass);
    p.crew = merge(p.crew.take(), other.crew);
    p.max_speed = merge(p.max_speed.take(), other.max_speed);
    p.rcs = merge(p.rcs.take(), other.rcs);
    p.propulsion = merge(p.propulsion.take(), other.propulsion);
    p.fuel = merge(p.fuel.take(), other.fuel);
    if p.armour.kinetic.is_empty() { p.armour = other.armour; }
}

/// Fold each paired WinSPMBT record into its DB3K record; returns a French log for the report.
pub fn apply(platforms: &mut Vec<Platform>, pairs: &BTreeMap<String, String>) -> String {
    let index: BTreeMap<String, usize> = platforms.iter().enumerate().map(|(i, p)| (p.key.clone(), i)).collect();
    let mut drop = BTreeSet::new();
    let mut lines = Vec::new();
    for (s_key, d_key) in pairs {
        let (Some(&si), Some(&di)) = (index.get(s_key), index.get(d_key)) else { continue };
        let s = platforms[si].clone();
        let d = &mut platforms[di];
        d.crew = merge(d.crew.take(), s.crew);
        d.max_speed = merge(d.max_speed.take(), s.max_speed);
        d.in_service = merge(d.in_service.take(), s.in_service);
        d.propulsion = merge(d.propulsion.take(), s.propulsion);
        d.fuel = merge(d.fuel.take(), s.fuel);
        if d.armour.kinetic.is_empty() { d.armour = s.armour; }
        if d.ground.is_none() { d.ground = s.ground; }
        // WinSPMBT classes (MBT, APC (Track), SP SAM…) are finer than DB3K ground categories.
        d.class = s.class;
        for n in s.nations { if !d.nations.contains(&n) { d.nations.push(n); } }
        d.merged_from.push(s.key.clone());
        lines.push(format!("| {} | {} | {} |", s.name, d.name, s.key));
        drop.insert(si);
    }
    let mut i = 0;
    platforms.retain(|_| { let keep = !drop.contains(&i); i += 1; keep });
    let mut o = format!("\n## Fusion WinSPMBT → DB3K\n\n{} fiches WinSPMBT fusionnées dans leur fiche DB3K (DB3K prime, WinSPMBT apporte le blindage).\n\n", lines.len());
    o += "| WinSPMBT | DB3K | Clé |\n|---|---|---|\n";
    o += &lines.join("\n");
    o += "\n";
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(key: &str, nation: &str, speed: Option<(f64, Source)>, armour: bool) -> Platform {
        let mut a = Armour::default();
        if armour { a.kinetic.insert(Face::HullFront, Traced::new(0.5, Source::Spmbt { nation: 11, slot: 1 }, Confidence::Estimated)); }
        Platform { key: key.into(), name: key.into(), domain: Domain::Ground, class: "MBT".into(), nations: vec![nation.into()],
            in_service: None, length: None, width: None, height: None, mass: None, crew: None,
            max_speed: speed.map(|(v, s)| Traced::new(v, s, Confidence::Estimated)), rcs: None, armour: a,
            sensors: vec![], weapons: vec![], merged_from: vec![], db3k_type: None, propulsion: None, fuel: None, signatures: None, running_gear: None, arms: None, protection: None, ground: None, comms: vec![] }
    }

    #[test]
    fn db3k_wins_spmbt_brings_armour_and_nations() {
        let mut v = vec![
            p("db3k:groundunit:136", "RU", Some((16.5, Source::Db3k { table: "DataGroundUnit".into(), id: 136 })), false),
            p("spmbt:11:1", "PL", Some((18.0, Source::Spmbt { nation: 11, slot: 1 })), true),
        ];
        let pairs = BTreeMap::from([("spmbt:11:1".to_string(), "db3k:groundunit:136".to_string())]);
        apply(&mut v, &pairs);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].max_speed.as_ref().unwrap().value, 16.5);
        assert_eq!(v[0].armour.kinetic.len(), 1);
        assert_eq!(v[0].nations, vec!["RU", "PL"]);
        assert_eq!(v[0].merged_from, vec!["spmbt:11:1"]);
    }

    #[test]
    fn corrections_parse() {
        let c: Corrections = toml::from_str("[[pair]]\nspmbt = \"11:59\"\ndb3k = 136\nreason = \"same vehicle\"\n[[reject]]\nspmbt = \"2:10\"\ndb3k = 5\n").unwrap();
        assert_eq!((c.pair.len(), c.reject.len()), (1, 1));
    }
}
