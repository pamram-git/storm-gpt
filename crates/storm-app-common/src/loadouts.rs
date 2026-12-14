//! Loadout templates (lot P18.2, decision of P of 13/12/2026): stores of an aircraft kept under a
//! name, in one file shared by STORM Editor and STORM's in-game editor,
//! `Documents/STORM/gabarits-emports.toml` (`STORM_LOADOUT_TEMPLATES` for another path), next to
//! the group templates. Applying a template writes the stores on the unit of the scenario
//! (`stores = [...]`, read by the engine): the scenario stays complete without this file.
//!
//! ```toml
//! [[template]]
//! name = "CAP 4 MICA"
//! platform = "dbs:aircraft:rafale-m"
//! stores = [{ weapon = "dbs:munition:mica-em", count = 4 }]
//! ```

use std::path::PathBuf;
use storm_scenario::file::StoreSpec;

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LoadoutTemplate {
    pub name: String,
    /// Platform key the stores fit (`dbs:aircraft:…`).
    pub platform: String,
    /// Kind of mission it is meant for (free text: CAP, Strike…), optional.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub role: String,
    pub stores: Vec<StoreSpec>,
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct File { #[serde(default)] template: Vec<LoadoutTemplate> }

/// The templates with the file they come from (for the editors).
#[derive(serde::Serialize, Debug)]
pub struct Templates { pub list: Vec<LoadoutTemplate>, pub path: String }

/// The shared file: `STORM_LOADOUT_TEMPLATES`, else `gabarits-emports.toml` in `Documents/STORM`.
pub fn path() -> PathBuf {
    if let Some(p) = std::env::var_os("STORM_LOADOUT_TEMPLATES").filter(|p| !p.is_empty()) { return PathBuf::from(p); }
    crate::paths::scenarios_dir().parent().map(|p| p.join("gabarits-emports.toml")).unwrap_or_else(|| PathBuf::from("gabarits-emports.toml"))
}

pub fn from_text(text: &str) -> Result<Vec<LoadoutTemplate>, String> {
    let f: File = toml::from_str(text).map_err(|e| e.to_string())?;
    Ok(f.template)
}

pub fn to_text(list: &[LoadoutTemplate]) -> Result<String, String> {
    let body = toml::to_string(&File { template: list.to_vec() }).map_err(|e| e.to_string())?;
    Ok(format!("# STORM — loadout templates, shared by STORM Editor and the in-game editor (lot P18.2).\n# Each [[template]]: name, platform key, stores (weapon key, count); role is optional.\n\n{body}"))
}

/// Templates of the file at `p` (none when the file does not exist yet).
pub fn read_at(p: &std::path::Path) -> Result<Vec<LoadoutTemplate>, String> {
    match std::fs::read_to_string(p) {
        Ok(t) => from_text(&t).map_err(|e| format!("{}: {e}", p.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{}: {e}", p.display())),
    }
}

/// A template added to the list, replacing the one of the same name for the same platform; stores
/// with no round are left out. Kept sorted by platform, then name.
pub fn upsert(list: &mut Vec<LoadoutTemplate>, mut t: LoadoutTemplate) -> Result<(), String> {
    t.name = t.name.trim().to_string();
    if t.name.is_empty() { return Err("a template needs a name".into()); }
    if t.platform.trim().is_empty() { return Err("a template needs a platform".into()); }
    t.stores.retain(|s| s.count > 0);
    list.retain(|x| !(x.platform == t.platform && x.name == t.name));
    list.push(t);
    list.sort_by(|a, b| a.platform.cmp(&b.platform).then_with(|| a.name.cmp(&b.name)));
    Ok(())
}

/// Adds or replaces a template in the file at `p`; returns the new list.
pub fn save_at(p: &std::path::Path, t: LoadoutTemplate) -> Result<Vec<LoadoutTemplate>, String> {
    let mut list = read_at(p)?;
    upsert(&mut list, t)?;
    if let Some(d) = p.parent().filter(|d| !d.as_os_str().is_empty()) { std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?; }
    std::fs::write(p, to_text(&list)?).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(list)
}

/// Removes the template `name` of `platform` from the file at `p`; returns the new list.
pub fn remove_at(p: &std::path::Path, platform: &str, name: &str) -> Result<Vec<LoadoutTemplate>, String> {
    let mut list = read_at(p)?;
    list.retain(|x| !(x.platform == platform && x.name == name));
    std::fs::write(p, to_text(&list)?).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(list)
}

/// The shared file's templates, with its path.
pub fn templates() -> Result<Templates, String> {
    let p = path();
    Ok(Templates { list: read_at(&p)?, path: p.display().to_string() })
}

/// Adds or replaces a template in the shared file.
pub fn save(t: LoadoutTemplate) -> Result<Templates, String> {
    let p = path();
    Ok(Templates { list: save_at(&p, t)?, path: p.display().to_string() })
}

/// Removes a template from the shared file.
pub fn remove(platform: &str, name: &str) -> Result<Templates, String> {
    let p = path();
    Ok(Templates { list: remove_at(&p, platform, name)?, path: p.display().to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> storm_data::Base { storm_data::Base::from_bytes(crate::BASE_OSINT).expect("built-in base") }

    /// An aircraft of the base with at least two compatible stores of known count.
    fn aircraft(b: &storm_data::Base) -> (String, Vec<String>) {
        b.platforms.iter().filter(|p| p.domain == storm_data::Domain::Air)
            .filter_map(|p| { let ph = b.physics.get(&p.key)?; (ph.stores.len() >= 2).then(|| (p.key.clone(), ph.stores.iter().map(|s| s.weapon.clone()).collect())) })
            .next().expect("an aircraft with stores")
    }

    #[test]
    fn file_round_trip_and_upsert() {
        let dir = std::env::temp_dir().join(format!("storm-p18-lo-{}", std::process::id()));
        let p = dir.join("gabarits-emports.toml");
        assert!(read_at(&p).unwrap().is_empty());
        let t = |name: &str, n: u32| LoadoutTemplate { name: name.into(), platform: "dbs:aircraft:x".into(), role: String::new(),
            stores: vec![StoreSpec { weapon: "dbs:munition:a".into(), count: n }, StoreSpec { weapon: "dbs:munition:b".into(), count: 0 }] };
        save_at(&p, t("CAP", 4)).unwrap();
        save_at(&p, t("Strike", 2)).unwrap();
        let l = save_at(&p, t(" CAP ", 6)).unwrap();
        assert_eq!(l.len(), 2);
        let cap = l.iter().find(|x| x.name == "CAP").unwrap();
        assert_eq!(cap.stores, vec![StoreSpec { weapon: "dbs:munition:a".into(), count: 6 }]);
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains("[[template]]") && text.contains("dbs:munition:a"), "{text}");
        assert_eq!(read_at(&p).unwrap(), l);
        assert!(save_at(&p, t("", 1)).is_err());
        assert_eq!(remove_at(&p, "dbs:aircraft:x", "CAP").unwrap().len(), 1);
        std::fs::write(&p, "[[template]]\nname = 1\n").unwrap();
        assert!(read_at(&p).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A template applied to a unit gives `stores` that the engine accepts; with a published
    /// configuration as well the scenario is refused (« loadout or stores, not both »).
    #[test]
    fn applied_template_builds() {
        let b = base();
        let (key, weapons) = aircraft(&b);
        let stores: Vec<serde_json::Value> = weapons.iter().take(2).map(|w| serde_json::json!({ "weapon": w, "count": 1 })).collect();
        let data = |extra: serde_json::Value| {
            let mut u = serde_json::json!({ "name": "Avion", "platform": key, "side": "blue", "count": 1, "lat": 55.0, "lon": 18.0, "alt_m": 6000, "stores": stores });
            u.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            serde_json::json!({ "scenario": { "name": "gabarit", "start": "2027-06-15T12:00:00Z", "seed": 1 }, "unit": [u] })
        };
        let (text, ok) = crate::editor::checked_with(&b, data(serde_json::json!({}))).unwrap();
        assert!(ok.ok, "{}\n{text}", ok.message);
        assert!(text.contains("stores"), "{text}");
        let (_, bad) = crate::editor::checked_with(&b, data(serde_json::json!({ "loadout": "x" }))).unwrap();
        assert!(!bad.ok && bad.message.contains("not both"), "{}", bad.message);
    }
}
