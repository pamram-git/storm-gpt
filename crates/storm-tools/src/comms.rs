//! Communication means (format 9, lot P7.1): DB3K `DataComm` records, their capabilities, and the
//! fits of platforms, mounts and weapons. Class templates for the gaps (decision 4 of P7) come in
//! a second step, once P has validated the list.

use rusqlite::Connection;
use std::collections::BTreeMap;
use storm_data::{Comm, CommBand, CommCaps, CommFit, CommLatency, CommQuality, CommRole, Confidence, Platform, Source, Traced, Weapon};

const NM: f64 = 1852.0;

fn db3k(table: &str, id: i64) -> Source { Source::Db3k { table: table.into(), id } }

/// Communication means of one DB3K record (`link`: DataAircraftComms, DataMountComms…), in the
/// DB3K order; `ids` collects the comm records to load.
pub fn fits(d: &Connection, link: &str, id: i64, ids: &mut BTreeMap<i64, ()>) -> Result<Vec<CommFit>, String> {
    let e = |x: rusqlite::Error| x.to_string();
    let mut q = d.prepare(&format!("select ComponentID, IsRelay from {link} where ID = ?1 order by ComponentNumber, ComponentID")).map_err(e)?;
    let rows = q.query_map([id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<i64>>(1)?.unwrap_or(0) != 0))).map_err(e)?;
    let mut out = Vec::new();
    for r in rows {
        let (cid, relay) = r.map_err(e)?;
        ids.insert(cid, ());
        out.push(CommFit { comm: format!("db3k:comm:{cid}"), relay, source: db3k(link, id), confidence: Confidence::Manufacturer });
    }
    Ok(out)
}

/// Communication means of the mounts fitted to a platform (`mounts`: DataAircraftMounts…): a SAM
/// launcher carries its weapon link, for instance. Added after the platform's own, without duplicates.
pub fn mount_fits(d: &Connection, mounts: &str, id: i64, ids: &mut BTreeMap<i64, ()>, out: &mut Vec<CommFit>) -> Result<(), String> {
    let e = |x: rusqlite::Error| x.to_string();
    let mut q = d.prepare(&format!("select ComponentID from {mounts} where ID = ?1 order by ComponentNumber, ComponentID")).map_err(e)?;
    let mids: Vec<i64> = q.query_map([id], |r| r.get(0)).map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
    for mid in mids {
        for f in fits(d, "DataMountComms", mid, ids)? {
            if !out.iter().any(|x| x.comm == f.comm) { out.push(f); }
        }
    }
    Ok(())
}

/// Communication means of a weapon (its datalink receiver or guidance wire).
pub fn weapon_links(d: &Connection, id: i64, ids: &mut BTreeMap<i64, ()>) -> Result<Vec<String>, String> {
    Ok(fits(d, "DataWeaponComms", id, ids)?.into_iter().map(|f| f.comm).collect())
}

fn band(code: i64) -> Option<CommBand> {
    Some(match code {
        3001 => CommBand::Elf, 3002 => CommBand::Slf, 3003 => CommBand::Ulf, 3004 => CommBand::Vlf, 3005 => CommBand::Lf,
        3006 => CommBand::Mf, 3007 => CommBand::Hf, 3008 => CommBand::Vhf, 3009 => CommBand::Uhf, 3010 => CommBand::Shf,
        3011 => CommBand::Ehf, 3100 => CommBand::SatLeo, 3110 => CommBand::SatMeo, 3201..=3203 => CommBand::Acoustic,
        _ => return None,
    })
}

/// Role from the DB3K type, the name and the grades. DB3K types above 10087 have no description:
/// the name tells weapon links ("Command Datalink", "Guidance Unit", "Wire") from the others.
pub fn role(kind: i64, name: &str, quality: i64, bands: &[CommBand]) -> CommRole {
    let n = name.to_lowercase();
    let weapon = ["command datalink", "guidance unit", "command wire", "missile datalink", "weapon datalink", "wire control", "weapon wire"];
    if (10001..=10087).contains(&kind) || kind == 8002 || weapon.iter().any(|w| n.contains(w)) { return CommRole::WeaponLink; }
    if matches!(kind, 9001 | 9002 | 10163) || n.contains("sonobuoy") { return CommRole::Sonobuoy; }
    if (2001..=2010).contains(&kind) || n.contains("satcom") || n.contains("satellite") || bands.iter().any(|b| matches!(b, CommBand::SatLeo | CommBand::SatMeo)) {
        return CommRole::Satcom;
    }
    if (4001..=4022).contains(&kind) || matches!(kind, 5004 | 5006) { return CommRole::TacticalLink; }
    if n.contains("uav") || kind == 3003 { return CommRole::Other; }
    // Data links without a described type (APD-518, AK-RLDN, OSNOD, terminals): the name or the grade tells them;
    // their DB3K quality grade is kept (AK-RLDN passes a general location only).
    if quality >= 2000 || n.contains("datalink") || n.contains("terminal") { return CommRole::TacticalLink; }
    if kind == 7001 || n.contains("radio") || n.contains("communications") || quality == 1000 { return CommRole::Voice; }
    CommRole::Other
}

fn quality(g: i64) -> CommQuality {
    match g { 1000 => CommQuality::GeneralLocation, 2000 => CommQuality::TacticalPicture, 3000 => CommQuality::OffboardAaw,
              4000 => CommQuality::RemoteBmd, 5000 => CommQuality::Video, _ => CommQuality::None }
}
fn latency(g: i64) -> CommLatency {
    match g { 1000 => CommLatency::Slow, 2000 => CommLatency::Normal, 3000 => CommLatency::Fast, 4000 => CommLatency::Instant,
              5000 => CommLatency::Bmd, _ => CommLatency::None }
}

/// Grades used when DB3K leaves them at 0 (328 records of 563, mostly weapon links): by role.
pub fn default_grades(role: CommRole) -> (CommQuality, CommLatency) {
    match role {
        CommRole::Voice => (CommQuality::GeneralLocation, CommLatency::Normal),
        CommRole::TacticalLink => (CommQuality::TacticalPicture, CommLatency::Fast),
        CommRole::Satcom => (CommQuality::GeneralLocation, CommLatency::Normal),
        CommRole::WeaponLink => (CommQuality::OffboardAaw, CommLatency::Instant),
        CommRole::Sonobuoy => (CommQuality::TacticalPicture, CommLatency::Fast),
        CommRole::Other => (CommQuality::GeneralLocation, CommLatency::Normal),
    }
}

/// The comm records referenced, in SI. A range of 0 means no distance limit for a satellite link,
/// and an unknown range otherwise (both stored as `None`).
pub fn load(d: &Connection, ids: &BTreeMap<i64, ()>) -> Result<Vec<Comm>, String> {
    let e = |x: rusqlite::Error| x.to_string();
    let mut st = d.prepare("select Name, Type, Range, Channels, QualityGrade, RefreshRateGrade from DataComm where ID = ?1").map_err(e)?;
    let mut caps_q = d.prepare("select CodeID from DataCommCapabilities where ID = ?1 order by CodeID").map_err(e)?;
    let mut out = Vec::new();
    for &id in ids.keys() {
        let Ok((name, kind, range, channels, qg, rg)) = st.query_row([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<i64>>(1)?.unwrap_or(0),
            r.get::<_, Option<f64>>(2)?.unwrap_or(0.0), r.get::<_, Option<i64>>(3)?.unwrap_or(0),
            r.get::<_, Option<i64>>(4)?.unwrap_or(0), r.get::<_, Option<i64>>(5)?.unwrap_or(0)))) else { continue };
        let codes: Vec<i64> = caps_q.query_map([id], |r| r.get(0)).map_err(e)?.collect::<Result<_, _>>().map_err(e)?;
        let mut caps = CommCaps::default();
        for &c in &codes {
            match c {
                1200 => caps.send_only = true, 1201 => caps.receive_only = true, 1300 => caps.line_of_sight = true,
                1310 => caps.degrades_with_range = true, 1401 => caps.secure = true, 1402 => caps.broadcast = true,
                1450 => caps.lpi = true, 1500 => caps.jam_resistant = true, 4000 => caps.daisy_chain = true,
                _ => if let Some(b) = band(c) && !caps.bands.contains(&b) { caps.bands.push(b); },
            }
        }
        let src = db3k("DataComm", id);
        let role = role(kind, &name, qg, &caps.bands);
        let (dq, dl) = default_grades(role);
        let q = if qg > 0 { Traced::new(quality(qg), src.clone(), Confidence::Manufacturer) } else { Traced::new(dq, Source::ClassTemplate { class: format!("{role:?}") }, Confidence::Placeholder) };
        let l = if rg > 0 { Traced::new(latency(rg), src.clone(), Confidence::Manufacturer) } else { Traced::new(dl, Source::ClassTemplate { class: format!("{role:?}") }, Confidence::Placeholder) };
        out.push(Comm {
            key: format!("db3k:comm:{id}"), name: name.trim().into(), db3k_type: kind.max(0) as u32, role,
            range: (range > 0.0).then(|| Traced::new(range * NM, src.clone(), Confidence::Estimated)),
            channels: channels.max(0) as u32, quality: q, latency: l, caps,
        });
    }
    Ok(out)
}

/// Report section: what the comm records and fits cover.
pub fn coverage(comms: &[Comm], platforms: &[Platform], weapons: &[Weapon]) -> String {
    let by_key: BTreeMap<&str, &Comm> = comms.iter().map(|c| (c.key.as_str(), c)).collect();
    let mut roles: BTreeMap<CommRole, usize> = BTreeMap::new();
    for c in comms { *roles.entry(c.role).or_default() += 1; }
    let placeholder = comms.iter().filter(|c| c.quality.confidence == Confidence::Placeholder).count();
    let mut o = format!("\n## Communications (format 9, lot P7.1)\n\n{} moyens de communication référencés ; {} sans qualité ni latence dans DB3K (valeurs par rôle).\n\n| Rôle | Moyens |\n|---|---|\n",
        comms.len(), placeholder);
    for (r, n) in &roles { o += &format!("| {r:?} | {n} |\n"); }
    // Platforms by domain and nation: with a tactical link, voice or satellite only, nothing.
    let mut rows: BTreeMap<(String, String), [usize; 4]> = BTreeMap::new();
    for p in platforms {
        let has = |r: CommRole| p.comms.iter().any(|f| by_key.get(f.comm.as_str()).is_some_and(|c| c.role == r));
        let col = if has(CommRole::TacticalLink) { 0 } else if has(CommRole::Voice) || has(CommRole::Satcom) { 1 } else if !p.comms.is_empty() { 2 } else { 3 };
        let nat = p.nations.first().cloned().unwrap_or_default();
        rows.entry((format!("{:?}", p.domain), nat)).or_default()[col] += 1;
    }
    o += "\n| Domaine | Pays | Liaison tactique | Radio ou satellite seulement | Autre seulement | Aucun moyen |\n|---|---|---|---|---|---|\n";
    for ((dom, nat), c) in &rows { o += &format!("| {dom} | {nat} | {} | {} | {} | {} |\n", c[0], c[1], c[2], c[3]); }
    let linked = weapons.iter().filter(|w| !w.comms.is_empty()).count();
    o += &format!("\n{linked} armes portent un moyen de communication (liaison de commande, fil).\n");
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_from_type_and_name() {
        assert_eq!(role(4004, "Link 16 JTIDS/MIDS", 2000, &[CommBand::Uhf]), CommRole::TacticalLink);
        assert_eq!(role(7001, "VHF Radio [Secure]", 1000, &[CommBand::Vhf]), CommRole::Voice);
        assert_eq!(role(10095, "AT-10/11/12/16 Command Datalink", 0, &[]), CommRole::WeaponLink);
        assert_eq!(role(10054, "AA-10 Command Datalink", 0, &[]), CommRole::WeaponLink);
        assert_eq!(role(2010, "Generic Military SATCOM", 1000, &[CommBand::SatMeo]), CommRole::Satcom);
        // Russian links without a described type: the grades tell them.
        assert_eq!(role(10117, "OSNOD", 2000, &[CommBand::Uhf]), CommRole::TacticalLink);
        assert_eq!(role(10091, "AK-RLDN Airborne Datalink", 1000, &[CommBand::Hf]), CommRole::TacticalLink);
        assert_eq!(role(9002, "Generic Sonobuoy Receiver [38 Channels]", 2000, &[]), CommRole::Sonobuoy);
        assert_eq!(default_grades(CommRole::WeaponLink), (CommQuality::OffboardAaw, CommLatency::Instant));
    }
}
