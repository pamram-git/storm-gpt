//! Minimal scenario editor (lot P9.10, screen S-06): the scenario file as data for the editor
//! window, searches in the equipment base, checks and saves as TOML in the scenarios folder.
//! The engine is not touched: a saved scenario is played with « New simulation ».

use crate::names::tx;
use crate::sim::{scenarios_dir, Sim, BUILTIN};
use std::path::PathBuf;

/// An empty scenario: blue against red over the Baltic, now plus a year.
const BLANK: &str = r#"[scenario]
name = "Nouveau scénario"
description = ""
start = "2027-06-15T06:00:00Z"
seed = 1

[weather]
wind_from = 270
wind_kt = 10
cloud_cover = 0.3
visibility_km = 20
temperature_c = 15
"#;

#[derive(serde::Serialize)]
pub struct EditorDoc {
    /// Built-in id, file path, or empty for a new scenario.
    id: String,
    /// File name it will be saved under.
    file: String,
    data: serde_json::Value,
}

/// Opens a scenario in the editor: a built-in (a copy is saved), a file of the scenarios
/// folder, or a new one (`id` absent).
#[tauri::command(async)]
pub fn editor_open(id: Option<String>) -> Result<EditorDoc, String> {
    let (id, file, text) = match id.as_deref() {
        None | Some("") => (String::new(), "nouveau-scenario.toml".to_string(), BLANK.replace("Nouveau scénario", &crate::ui::t("ed.new", &[]).replace('"', "'"))),
        Some(k) => match BUILTIN.iter().find(|(b, _)| b == &k) {
            Some((b, t)) => (String::new(), format!("{b}-copie.toml"), (*t).to_string()),
            None => {
                let p = PathBuf::from(k);
                if p.parent() != Some(scenarios_dir().as_path()) { return Err("scenario outside the scenarios folder".into()); }
                let text = std::fs::read_to_string(&p).map_err(|e| format!("{k}: {e}"))?;
                (k.to_string(), p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default(), text)
            }
        },
    };
    let f = storm_scenario::file::parse(&text)?;
    Ok(EditorDoc { id, file, data: serde_json::to_value(&f).map_err(|e| e.to_string())? })
}

#[derive(serde::Serialize)]
pub struct Found {
    key: String,
    name: String,
    domain: String,
    detail: String,
    /// Lot P16.7: a named ship of the class matched by the search (the unit takes its name).
    #[serde(skip_serializing_if = "Option::is_none")]
    hull: Option<String>,
    /// Lot ED1: operating nations of a platform (ISO codes), for the catalogue's filter.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    nations: Vec<String>,
}

/// Platforms (by name or class), formations (by name or nation) or weapons (by name or kind, lot
/// P10.98) of the base, 60 at most (`limit`, up to 400, for the catalogue of lot ED1); platforms
/// of a `nation` only when one is given.
#[tauri::command(async)]
pub fn editor_search(sim: tauri::State<'_, Sim>, what: String, query: String, domain: Option<String>, nation: Option<String>, limit: Option<usize>) -> Result<Vec<Found>, String> {
    let cap = limit.unwrap_or(60).clamp(1, 400);
    let base = sim.base().ok_or("engine not running")?;
    let q = query.trim().to_lowercase();
    let mut out = Vec::new();
    if what == "weapon" {
        // Lot P10.98: munitions for the base stocks (reconstructed base: name or kind).
        for w in &base.weapons {
            if !q.is_empty() && !w.name.to_lowercase().contains(&q) && !tx(&w.name).to_lowercase().contains(&q) && !w.kind.to_lowercase().contains(&q) && !w.key.contains(&q) { continue; }
            let mass = base.weapon_physics.get(&w.key).and_then(|x| x.mass.as_ref()).map(|m| format!(" · {:.0} kg", m.value)).unwrap_or_default();
            out.push(Found { key: w.key.clone(), name: tx(&w.name), domain: "Weapon".into(), detail: format!("{}{mass}", w.kind), hull: None, nations: Vec::new() });
            if out.len() >= cap { break; }
        }
        return Ok(out);
    }
    if what == "formation" {
        for f in &base.formations {
            if !q.is_empty() && !f.name.to_lowercase().contains(&q) && !tx(&f.name).to_lowercase().contains(&q) && f.nation.to_lowercase() != q { continue; }
            out.push(Found { key: f.key.clone(), name: tx(&f.name), domain: "Ground".into(), detail: format!("{} · {}", f.nation, crate::ui::t("ed.vehicles", &[&f.members.len().to_string()])), hull: None, nations: Vec::new() });
            if out.len() >= cap { break; }
        }
    } else {
        for p in &base.platforms {
            let dom = format!("{:?}", p.domain);
            if domain.as_deref().is_some_and(|d| d != dom) { continue; }
            if nation.as_deref().is_some_and(|n| !p.nations.iter().any(|x| x == n)) { continue; }
            let hulls = base.texts.hulls.get(&p.key).map(Vec::as_slice).unwrap_or_default();
            let class_hit = q.is_empty() || p.name.to_lowercase().contains(&q) || tx(&p.name).to_lowercase().contains(&q) || p.class.to_lowercase().contains(&q);
            if class_hit {
                out.push(Found { key: p.key.clone(), name: tx(&p.name), domain: dom.clone(), detail: format!("{} · {}", p.class, p.nations.join(" ")), hull: None, nations: p.nations.clone() });
            }
            // Lot P16.7: the named ships of the class, by their name or pennant (searching
            // "Terrible" finds Le Terrible of the Triomphant class); all of them when the class
            // itself matches.
            if !q.is_empty() {
                for h in hulls {
                    if !class_hit && !h.name.to_lowercase().contains(&q) && !h.pennant.to_lowercase().contains(&q) { continue; }
                    let mut detail = format!("{} · {}", tx(&p.name), p.nations.join(" "));
                    if !h.pennant.is_empty() { detail = format!("{} · {detail}", h.pennant); }
                    out.push(Found { key: p.key.clone(), name: h.name.clone(), domain: dom.clone(), detail, hull: Some(h.name.clone()), nations: p.nations.clone() });
                    if out.len() >= cap { break; }
                }
            }
            if out.len() >= cap { break; }
        }
    }
    Ok(out)
}

/// Nations of the base's platforms with their number of platforms, most first (lot ED1: the
/// catalogue's nation filter).
#[tauri::command(async)]
pub fn editor_nations(sim: tauri::State<'_, Sim>) -> Result<Vec<(String, usize)>, String> {
    let base = sim.base().ok_or("engine not running")?;
    let mut n: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for p in &base.platforms { for c in &p.nations { *n.entry(c.clone()).or_default() += 1; } }
    let mut v: Vec<(String, usize)> = n.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    Ok(v)
}

/// Named ships and submarines of a class (lot P16.7): the editor offers them as unit names, to
/// place a given ship. Empty for a platform without named hulls.
#[tauri::command(async)]
pub fn editor_hulls(sim: tauri::State<'_, Sim>, platform: String) -> Result<Vec<storm_data::Hull>, String> {
    let base = sim.base().ok_or("engine not running")?;
    Ok(base.texts.hulls.get(&platform).cloned().unwrap_or_default())
}

#[derive(serde::Serialize)]
pub struct StoreChoice { key: String, name: String, default: u32, group: Option<String>, capacity: Option<u32> }

/// Stores the reconstructed base lists as compatible with a platform, with the base's default
/// number (0 when not published): the player's loadout is chosen among them (lot P10.3).
/// Empty for a platform of the old base, whose loadouts are named.
#[tauri::command(async)]
pub fn editor_stores(sim: tauri::State<'_, Sim>, platform: String) -> Result<Vec<StoreChoice>, String> {
    let base = sim.base().ok_or("engine not running")?;
    let Some(p) = base.platforms.iter().find(|p| p.key == platform) else { return Ok(Vec::new()) };
    if p.arms.is_some() { return Ok(Vec::new()); }
    let Some(ph) = base.physics.get(&p.key) else { return Ok(Vec::new()) };
    Ok(ph.stores.iter().map(|s| StoreChoice {
        key: s.weapon.clone(),
        name: base.weapons.iter().find(|w| w.key == s.weapon).map(|w| tx(&w.name)).unwrap_or_else(|| s.weapon.clone()),
        default: s.count.value,
        group: s.group.as_ref().and_then(|g| ph.store_groups.iter().find(|x| x.key == *g)).map(|g| tx(&g.name)),
        capacity: s.group.as_ref().and_then(|g| ph.store_groups.iter().find(|x| x.key == *g)).map(|g| g.capacity.value),
    }).collect())
}

#[derive(serde::Serialize)]
pub struct LoadoutChoice { key: String, name: String, items: Vec<(String, u32)>, source: String }

/// Configurations published for a platform (lot P10.107): the scenario names one by its key.
#[tauri::command(async)]
pub fn editor_loadouts(sim: tauri::State<'_, Sim>, platform: String) -> Result<Vec<LoadoutChoice>, String> {
    let base = sim.base().ok_or("engine not running")?;
    let Some(ph) = base.physics.get(&platform) else { return Ok(Vec::new()) };
    Ok(ph.loadouts.iter().map(|l| LoadoutChoice { key: l.key.clone(), name: tx(&l.name), items: l.items.clone(), source: l.source.clone() }).collect())
}

#[derive(serde::Serialize)]
pub struct Checked { ok: bool, message: String, units: u32, summary: Option<storm_scenario::file::Summary>, homeless: Vec<String> }

/// The scenario as TOML, once it reads back and builds a world with this base.
fn checked(sim: &Sim, data: serde_json::Value) -> Result<(String, Checked), String> {
    let base = sim.base().ok_or("engine not running")?;
    let f: storm_scenario::file::ScenarioFile = serde_json::from_value(data).map_err(|e| format!("scenario: {e}"))?;
    let text = storm_scenario::file::to_toml(&f)?;
    let c = match storm_scenario::file::load(&text, &base) {
        Ok(l) => {
            // Aircraft with no home base cannot return when their fuel runs low (P, 21/11/2026).
            let homeless = l.engine.units().iter().filter(|u| matches!(u.motion, storm_core::engine::Motion::Air(_)) && u.home.is_none())
                .map(|u| l.names.get(&u.id.0).cloned().unwrap_or_else(|| format!("#{}", u.id.0))).collect();
            Checked { ok: true, message: String::new(), units: l.engine.unit_count() as u32, summary: storm_scenario::file::summary(&text).ok(), homeless }
        }
        Err(e) => Checked { ok: false, message: e, units: 0, summary: None, homeless: Vec::new() },
    };
    Ok((text, c))
}

/// Checks the scenario: does it build a world?
#[tauri::command(async)]
pub fn editor_check(sim: tauri::State<'_, Sim>, data: serde_json::Value) -> Result<Checked, String> {
    Ok(checked(&sim, data)?.1)
}

#[derive(serde::Serialize)]
pub struct Saved { id: String, file: String, check: Checked }

/// Saves the scenario in the scenarios folder (even when it does not build yet, so that work is
/// not lost; the check says what is wrong). Returns its id for « New simulation ».
#[tauri::command(async)]
pub fn editor_save(sim: tauri::State<'_, Sim>, data: serde_json::Value, file: String) -> Result<Saved, String> {
    let mut name: String = file.trim().chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '-' }).collect();
    if name.is_empty() || name.starts_with('.') { return Err("invalid file name".into()); }
    if !name.to_lowercase().ends_with(".toml") { name.push_str(".toml"); }
    let (text, check) = checked(&sim, data)?;
    let dir = scenarios_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let path = dir.join(&name);
    let head = "# STORM scenario saved by the editor (lot P9.10).\n\n";
    std::fs::write(&path, format!("{head}{text}")).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Saved { id: path.display().to_string(), file: name, check })
}

#[cfg(test)]
mod weather_tests {
    /// Lot P15.3b: a front and an area made by the editor go through the file and into the engine.
    #[test]
    fn editor_fronts_and_areas_round_trip() {
        let data = serde_json::json!({
            "scenario": { "name": "test", "start": "2027-06-15T06:00:00Z", "seed": 1 },
            "weather": {
                "wind_kt": 8,
                "front": [{ "name": "Front", "kind": "cold", "line": [[54.0, 14.0], [57.0, 15.0]], "drift_to": 75, "drift_kt": 20,
                            "edge_km": 40, "showers": 0.6, "behind_km": null,
                            "step": [{ "at_min": 0, "precip": "rain", "precip_mm_h": 5, "wind_kt": 25, "visibility_km": 4, "temperature_c": null }] }],
                "zone": [{ "name": "Brouillard", "polygon": [[55.0, 18.0], [55.5, 18.0], [55.5, 19.0]], "edge_km": 20, "showers": 0,
                           "step": [{ "at_min": 0, "precip": "none", "precip_mm_h": 0, "visibility_km": 0.4, "cloud_cover": 1 }] }]
            }
        });
        let f: storm_scenario::file::ScenarioFile = serde_json::from_value(data).unwrap();
        let text = storm_scenario::file::to_toml(&f).unwrap();
        assert!(text.contains("[[weather.front]]") && text.contains("[[weather.zone]]"), "{text}");
        let back = storm_scenario::file::parse(&text).unwrap();
        let w = storm_scenario::file::weather(back.weather.as_ref().unwrap()).unwrap();
        assert_eq!(w.zones.len(), 2);
        assert!(w.zones.iter().any(|z| z.shape.front.is_some()));
        let fog = w.zones.iter().find(|z| z.name == "Brouillard").unwrap();
        assert_eq!(fog.shape.edge, 20_000.0);
    }
}
