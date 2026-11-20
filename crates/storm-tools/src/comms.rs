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

/// `n` appears in `name` (lower case) at the start of a word: "A-50" matches "A-50U Mainstay"
/// but not "Ka-50 Hokum", "T-14" not "AT-14 Spriggan".
fn has_word(name: &str, n: &str) -> bool {
    let n = n.to_lowercase();
    name.match_indices(&n).any(|(i, _)| name[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric()))
}

// ---- Class templates for the gaps (decision 4 of P7, data/liaisons.toml) -----------------------

#[derive(Debug, serde::Deserialize)]
struct Template {
    key: String, name: String, role: CommRole, range_nm: Option<f64>, #[serde(default)] channels: u32,
    quality: CommQuality, latency: CommLatency, #[serde(default)] secure: bool, #[serde(default)] broadcast: bool,
    #[serde(default)] line_of_sight: bool, #[serde(default)] jam_resistant: bool, #[serde(default)] lpi: bool,
    #[serde(default)] bands: Vec<CommBand>, reference: String,
}

#[derive(Debug, serde::Deserialize)]
struct Fit {
    rule: String, comm: String, reference: String,
    #[serde(default)] nations: Vec<String>, domain: Option<storm_data::Domain>, key_prefix: Option<String>,
    #[serde(default)] groups: bool, #[serde(default)] no_groups: bool, #[serde(default)] names: Vec<String>, #[serde(default)] exclude: Vec<String>,
    #[serde(default)] without_comms: bool, #[serde(default)] unless_link: bool, #[serde(default)] relay: bool,
}

/// The template file: means absent from DB3K and the fits to add.
#[derive(Debug, Default, serde::Deserialize)]
pub struct Templates { #[serde(default)] template: Vec<Template>, #[serde(default)] fit: Vec<Fit> }

impl Templates {
    pub fn load(p: &std::path::Path) -> Result<Templates, String> {
        if !p.is_file() { return Ok(Templates::default()); }
        let s = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        toml::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
    }
    /// DB3K records the fits need, to load with the others.
    pub fn db3k_ids(&self, ids: &mut BTreeMap<i64, ()>) {
        for f in &self.fit { if let Some(Ok(id)) = f.comm.strip_prefix("db3k:comm:").map(|v| v.parse::<i64>()) { ids.insert(id, ()); } }
    }
    /// Adds the template means to `comms` and the fits to the platforms; returns the report section.
    /// `group_class`: class prefix of the DB3K groups. Conditions are evaluated on the DB3K fits,
    /// before any template, so the order of the rules does not matter.
    pub fn apply(&self, platforms: &mut [Platform], comms: &mut Vec<Comm>, group_class: &str) -> Result<String, String> {
        for t in &self.template {
            let src = Source::Manual { reference: t.reference.clone() };
            let caps = CommCaps { secure: t.secure, broadcast: t.broadcast, line_of_sight: t.line_of_sight, jam_resistant: t.jam_resistant,
                                  lpi: t.lpi, bands: t.bands.clone(), ..CommCaps::default() };
            comms.push(Comm { key: t.key.clone(), name: t.name.clone(), db3k_type: 0, role: t.role,
                range: t.range_nm.map(|r| Traced::new(r * NM, src.clone(), Confidence::Estimated)), channels: t.channels,
                quality: Traced::new(t.quality, src.clone(), Confidence::Estimated), latency: Traced::new(t.latency, src.clone(), Confidence::Estimated), caps });
        }
        let by_key: BTreeMap<String, Comm> = comms.iter().map(|c| (c.key.clone(), c.clone())).collect();
        let linked = |p: &Platform| p.comms.iter().any(|f| by_key.get(&f.comm).is_some_and(|c| c.role == CommRole::TacticalLink && c.quality.value >= CommQuality::TacticalPicture));
        // "Without comms": no radio, data link or satellite means (a weapon link alone does not count).
        let talks = |p: &Platform| p.comms.iter().any(|f| by_key.get(&f.comm).is_some_and(|c| matches!(c.role, CommRole::Voice | CommRole::TacticalLink | CommRole::Satcom)));
        let before: Vec<(bool, bool)> = platforms.iter().map(|p| (!talks(p), linked(p))).collect();
        let mut o = String::from("\n## Gabarits de communication (décision 4 de P7, data/liaisons.toml)\n\n| Règle | Moyen ajouté | Plateformes | Exemples | Référence |\n|---|---|---|---|---|\n");
        for f in &self.fit {
            let Some(c) = by_key.get(&f.comm) else { return Err(format!("liaisons.toml: unknown comm {}", f.comm)) };
            let mut hit = Vec::new();
            for (p, &(empty, has_link)) in platforms.iter_mut().zip(&before) {
                let name = p.name.to_lowercase();
                let ok = (f.nations.is_empty() || p.nations.iter().any(|n| f.nations.contains(n)))
                    && f.domain.is_none_or(|d| p.domain == d)
                    && f.key_prefix.as_deref().is_none_or(|k| p.key.starts_with(k))
                    && (!f.groups || p.domain == storm_data::Domain::Facility || p.class.starts_with(group_class))
                    && (!f.no_groups || !(p.domain == storm_data::Domain::Facility || p.class.starts_with(group_class)))
                    && (f.names.is_empty() || f.names.iter().any(|n| has_word(&name, n)))
                    && !f.exclude.iter().any(|n| has_word(&name, n))
                    && (!f.without_comms || empty) && (!f.unless_link || !has_link)
                    && !p.comms.iter().any(|x| x.comm == f.comm);
                if !ok { continue; }
                p.comms.push(CommFit { comm: f.comm.clone(), relay: f.relay, source: Source::ClassTemplate { class: f.rule.clone() }, confidence: Confidence::Estimated });
                hit.push(p.name.clone());
            }
            hit.sort(); hit.dedup();
            let ex: Vec<&str> = hit.iter().take(6).map(String::as_str).collect();
            o += &format!("| {} | {} | {} | {} | {} |\n", f.rule, c.name, hit.len(), ex.join(", "), f.reference);
        }
        Ok(o)
    }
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
        assert!(has_word("a-50u mainstay a", "A-50") && !has_word("ka-50 hokum a", "A-50"));
        assert!(has_word("armored plt (t-14 armata mbt x 3)", "T-14") && !has_word("ssm plt (at-14 spriggan)", "T-14"));
    }

    #[test]
    fn templates_fill_only_the_gaps() {
        use storm_data::{Armour, Domain};
        let plat = |key: &str, name: &str, dom: Domain, nat: &str, comms: Vec<&str>| Platform {
            key: key.into(), name: name.into(), domain: dom, class: "c".into(), nations: vec![nat.into()], in_service: None, length: None,
            width: None, height: None, mass: None, crew: None, max_speed: None, rcs: None, armour: Armour::default(), sensors: vec![],
            weapons: vec![], merged_from: vec![], db3k_type: None, propulsion: None, fuel: None, signatures: None, running_gear: None,
            arms: None, protection: None, ground: None,
            comms: comms.into_iter().map(|c| CommFit { comm: c.into(), relay: false, source: Source::Default, confidence: Confidence::Manufacturer }).collect() };
        let comm = |key: &str, role: CommRole, q: CommQuality| Comm { key: key.into(), name: key.into(), db3k_type: 0, role, range: None, channels: 0,
            quality: Traced::new(q, Source::Default, Confidence::Manufacturer), latency: Traced::new(CommLatency::Fast, Source::Default, Confidence::Manufacturer),
            caps: CommCaps::default() };
        let mut comms = vec![comm("db3k:comm:517", CommRole::TacticalLink, CommQuality::TacticalPicture), comm("db3k:comm:473", CommRole::TacticalLink, CommQuality::TacticalPicture),
                             comm("db3k:comm:209", CommRole::Voice, CommQuality::GeneralLocation), comm("db3k:comm:9", CommRole::WeaponLink, CommQuality::OffboardAaw)];
        let mut ps = vec![
            plat("a", "Su-35S Flanker M", Domain::Air, "RU", vec![]),
            plat("b", "Su-30SM2 Flanker G", Domain::Air, "RU", vec!["db3k:comm:473"]),   // OSNOD already: skipped
            plat("c", "Ka-50 Hokum A", Domain::Air, "RU", vec![]),                         // not "A-50"
            plat("d", "T-72B3", Domain::Ground, "RU", vec!["db3k:comm:9"]),                // weapon link alone: gets a radio
            plat("e", "BMP-3", Domain::Ground, "RU", vec!["db3k:comm:209"]),               // has a radio already
        ];
        let t: Templates = toml::from_str(r#"
            [[fit]]
            rule = "G1"
            nations = ["RU"]
            domain = "Air"
            names = ["Su-30", "Su-35S", "A-50"]
            unless_link = true
            comm = "db3k:comm:517"
            reference = "test"
            [[fit]]
            rule = "G6"
            domain = "Ground"
            no_groups = true
            without_comms = true
            comm = "db3k:comm:209"
            reference = "test"
        "#).unwrap();
        t.apply(&mut ps, &mut comms, "db3k-group-").unwrap();
        let n = |i: usize| ps[i].comms.len();
        assert_eq!((n(0), n(1), n(2), n(3), n(4)), (1, 1, 0, 2, 1));
        assert_eq!(ps[0].comms[0].source, Source::ClassTemplate { class: "G1".into() });
    }
}
