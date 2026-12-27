//! Scenario editor logic (lot P9.10, screen S-06; shared since lot P18.1): the scenario file as
//! data for an editor, searches in the equipment base, checks, saves as TOML, ten-minute trial,
//! group templates. Used by the in-game editor of STORM and by STORM Editor; the engine is not
//! touched: a saved scenario is played with « New simulation » or « Play in STORM ».

use crate::Words;
use std::path::{Path, PathBuf};
use storm_data::Base;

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

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct EditorDoc {
    /// Built-in id, file path, or empty for a new scenario.
    pub id: String,
    /// File name it will be saved under.
    pub file: String,
    pub data: serde_json::Value,
}

/// The empty scenario, named in the language of the interface.
pub fn blank(words: &dyn Words) -> String {
    BLANK.replace("Nouveau scénario", &words.text("ed.new", &[]).replace('"', "'"))
}

/// A scenario text as editor data.
pub fn doc_from_text(id: String, file: String, text: &str) -> Result<EditorDoc, String> {
    let f = storm_scenario::file::parse(text)?;
    Ok(EditorDoc { id, file, data: serde_json::to_value(&f).map_err(|e| e.to_string())? })
}

/// Opens a scenario in the editor: a built-in (a copy is saved), a file, or a new one (`id`
/// absent). With `folder`, a file must be in that folder (the in-game editor keeps to the
/// scenarios folder); STORM Editor opens any file the player chose.
pub fn open(id: Option<&str>, words: &dyn Words, folder: Option<&Path>) -> Result<EditorDoc, String> {
    let (id, file, text) = match id {
        None | Some("") => (String::new(), "nouveau-scenario.toml".to_string(), blank(words)),
        Some(k) => match crate::BUILTIN.iter().find(|(b, _)| b == &k) {
            Some((b, t)) => (String::new(), format!("{b}-copie.toml"), (*t).to_string()),
            None => {
                let p = PathBuf::from(k);
                if let Some(dir) = folder && p.parent() != Some(dir) { return Err("scenario outside the scenarios folder".into()); }
                let text = std::fs::read_to_string(&p).map_err(|e| format!("{k}: {e}"))?;
                (k.to_string(), p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default(), text)
            }
        },
    };
    doc_from_text(id, file, &text)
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

/// Vehicles of a base formation, sub-formations expanded (lot P16.6), and its domain: `Air` for
/// a squadron, `Surface` for a naval group, else `Ground` (the editor shows the base and the
/// altitude of a squadron).
pub fn formation_vehicles(base: &storm_data::Base, key: &str) -> (usize, &'static str) {
    let (mut n, mut air, mut sea) = (0usize, false, false);
    let mut stack = vec![(key.to_string(), 0usize)];
    while let Some((k, depth)) = stack.pop() {
        let Some(f) = base.formations.iter().find(|f| f.key == k) else { continue };
        for m in &f.members {
            match m {
                storm_data::Member::Platform(p) => {
                    n += 1;
                    match base.platform(p).map(|p| p.domain) {
                        Some(storm_data::Domain::Air) => air = true,
                        Some(storm_data::Domain::Surface | storm_data::Domain::Subsurface) => sea = true,
                        _ => {}
                    }
                }
                storm_data::Member::Formation(s) if depth < 8 => stack.push((s.clone(), depth + 1)),
                _ => {}
            }
        }
    }
    (n, if air { "Air" } else if sea { "Surface" } else { "Ground" })
}

/// One line of a formation's composition (point 21.1): a platform or a sub-formation, how many,
/// and for a sub-formation its own lines.
#[derive(serde::Serialize)]
pub struct TreeLine { key: String, name: String, count: usize, sub: bool, lines: Vec<TreeLine> }

pub fn formation_lines(base: &storm_data::Base, words: &dyn Words, key: &str, depth: usize) -> Vec<TreeLine> {
    let Some(f) = base.formations.iter().find(|f| f.key == key) else { return Vec::new() };
    let mut out: Vec<TreeLine> = Vec::new();
    for m in &f.members {
        let (k, sub) = match m { storm_data::Member::Platform(p) => (p.clone(), false), storm_data::Member::Formation(s) => (s.clone(), true), storm_data::Member::Other(_) => continue };
        // Members come one per element: the same key in a row is counted.
        if let Some(last) = out.last_mut().filter(|l| l.key == k && l.sub == sub) { last.count += 1; continue; }
        let name = if sub { base.formations.iter().find(|x| x.key == k).map(|x| words.name(&x.name)).unwrap_or_else(|| k.clone()) }
            else { base.platform(&k).map(|p| words.name(&p.name)).unwrap_or_else(|| k.clone()) };
        let lines = if sub && depth < 8 { formation_lines(base, words, &k, depth + 1) } else { Vec::new() };
        out.push(TreeLine { key: k, name, count: 1, sub, lines });
    }
    out
}

/// Domain of a platform as the editors' catalogue filters and shows it: the engine's domain, except
/// for the fixed installations (`dbs:facility:*`), compiled as ground units but listed apart as
/// "Facility" (filter « Installations » of both editors).
pub fn domain_name(p: &storm_data::Platform) -> String {
    if p.key.starts_with("dbs:facility:") { "Facility".into() } else { format!("{:?}", p.domain) }
}

/// Platforms (by name or class), formations (by name or nation) or weapons (by name or kind, lot
/// P10.98) of the base, 60 at most (`limit`, up to 400, for the catalogue of lot ED1); platforms
/// of a `nation` only when one is given.
pub fn search(base: &Base, words: &dyn Words, what: &str, query: &str, domain: Option<&str>, nation: Option<&str>, limit: Option<usize>) -> Vec<Found> {
    let cap = limit.unwrap_or(60).clamp(1, 400);
    let q = query.trim().to_lowercase();
    let mut out = Vec::new();
    if what == "weapon" {
        // Lot P10.98: munitions for the base stocks (reconstructed base: name or kind).
        for w in &base.weapons {
            if !q.is_empty() && !w.name.to_lowercase().contains(&q) && !words.name(&w.name).to_lowercase().contains(&q) && !w.kind.to_lowercase().contains(&q) && !w.key.contains(&q) { continue; }
            let mass = base.weapon_physics.get(&w.key).and_then(|x| x.mass.as_ref()).map(|m| format!(" · {:.0} kg", m.value)).unwrap_or_default();
            out.push(Found { key: w.key.clone(), name: words.name(&w.name), domain: "Weapon".into(), detail: format!("{}{mass}", w.kind), hull: None, nations: Vec::new() });
            if out.len() >= cap { break; }
        }
        return out;
    }
    if what == "formation" {
        for f in &base.formations {
            if !q.is_empty() && !f.name.to_lowercase().contains(&q) && !words.name(&f.name).to_lowercase().contains(&q) && f.nation.to_lowercase() != q && f.key != q { continue; }
            let (n, dom) = formation_vehicles(base, &f.key);
            out.push(Found { key: f.key.clone(), name: words.name(&f.name), domain: dom.into(), detail: format!("{} · {}", f.nation, words.text("ed.vehicles", &[&n.to_string()])), hull: None, nations: Vec::new() });
            if out.len() >= cap { break; }
        }
    } else {
        for p in &base.platforms {
            let dom = domain_name(p);
            if domain.is_some_and(|d| d != dom) { continue; }
            if nation.is_some_and(|n| !p.nations.iter().any(|x| x == n)) { continue; }
            let hulls = base.texts.hulls.get(&p.key).map(Vec::as_slice).unwrap_or_default();
            let class_hit = q.is_empty() || p.name.to_lowercase().contains(&q) || words.name(&p.name).to_lowercase().contains(&q) || p.class.to_lowercase().contains(&q);
            if class_hit {
                out.push(Found { key: p.key.clone(), name: words.name(&p.name), domain: dom.clone(), detail: format!("{} · {}", p.class, p.nations.join(" ")), hull: None, nations: p.nations.clone() });
            }
            // Lot P16.7: the named ships of the class, by their name or pennant (searching
            // "Terrible" finds Le Terrible of the Triomphant class); all of them when the class
            // itself matches. Point 16.3 (03/12/2026): also with the nation or domain filters alone
            // and no search, so that a class can be unfolded without naming its ships; the ships
            // then do not count against the limit, which bounds the classes.
            let filtered = domain.is_some() || nation.is_some();
            if !q.is_empty() || filtered {
                for h in hulls {
                    if !class_hit && !h.name.to_lowercase().contains(&q) && !h.pennant.to_lowercase().contains(&q) { continue; }
                    let mut detail = format!("{} · {}", words.name(&p.name), p.nations.join(" "));
                    if !h.pennant.is_empty() { detail = format!("{} · {detail}", h.pennant); }
                    out.push(Found { key: p.key.clone(), name: h.name.clone(), domain: dom.clone(), detail, hull: Some(h.name.clone()), nations: p.nations.clone() });
                    if !q.is_empty() && out.len() >= cap { break; }
                }
            }
            if out.iter().filter(|f| !q.is_empty() || f.hull.is_none()).count() >= cap { break; }
        }
    }
    out
}

/// Nations of the base's platforms with their number of platforms, most first (lot ED1: the
/// catalogue's nation filter).
pub fn nations(base: &Base) -> Vec<(String, usize)> {
    let mut n: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for p in &base.platforms { for c in &p.nations { *n.entry(c.clone()).or_default() += 1; } }
    let mut v: Vec<(String, usize)> = n.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v
}

/// Named ships and submarines of a class (lot P16.7).
pub fn hulls(base: &Base, platform: &str) -> Vec<storm_data::Hull> {
    base.texts.hulls.get(platform).cloned().unwrap_or_default()
}

#[derive(serde::Serialize, Debug)]
pub struct StoreChoice { pub key: String, pub name: String, pub default: u32, pub group: Option<String>, pub capacity: Option<u32>, pub nations: Vec<String>,
    /// Lot P18.2: mass of one store (kg), when the base gives it, for the loadout's mass check.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mass_kg: Option<f64> }

/// Stores the reconstructed base lists as compatible with a platform, with the base's default
/// number (0 when not published): the player's loadout is chosen among them (lot P10.3).
pub fn stores(base: &Base, words: &dyn Words, platform: &str) -> Vec<StoreChoice> {
    let Some(p) = base.platforms.iter().find(|p| p.key == platform) else { return Vec::new() };
    let Some(ph) = base.physics.get(&p.key) else { return Vec::new() };
    ph.stores.iter().map(|s| StoreChoice {
        key: s.weapon.clone(),
        name: base.weapons.iter().find(|x| x.key == s.weapon).map(|x| words.name(&x.name)).unwrap_or_else(|| s.weapon.clone()),
        default: s.count.value,
        group: s.group.as_ref().and_then(|g| ph.store_groups.iter().find(|x| x.key == *g)).map(|g| words.name(&g.name)),
        capacity: s.group.as_ref().and_then(|g| ph.store_groups.iter().find(|x| x.key == *g)).map(|g| g.capacity.value),
        nations: base.nation_limits.get(&p.key).and_then(|l| l.stores.get(&s.weapon)).cloned().unwrap_or_default(),
        mass_kg: base.weapon_physics.get(&s.weapon).and_then(|x| x.mass.as_ref()).map(|m| m.value),
    }).collect()
}

#[derive(serde::Serialize, Debug)]
pub struct LoadoutChoice { pub key: String, pub name: String, pub items: Vec<(String, u32)>, pub source: String, pub nations: Vec<String> }

/// Configurations published for a platform (lot P10.107): the scenario names one by its key.
pub fn loadouts(base: &Base, words: &dyn Words, platform: &str) -> Vec<LoadoutChoice> {
    let Some(ph) = base.physics.get(platform) else { return Vec::new() };
    let lim = base.nation_limits.get(platform);
    ph.loadouts.iter().map(|l| LoadoutChoice { key: l.key.clone(), name: words.name(&l.name), items: l.items.clone(), source: l.source.clone(),
        nations: lim.and_then(|m| m.loadouts.get(&l.key)).cloned().unwrap_or_default() }).collect()
}

/// Nations operating a platform (lot P16.8).
pub fn platform_nations(base: &Base, platform: &str) -> Vec<String> {
    base.platforms.iter().find(|p| p.key == platform).map(|p| p.nations.clone()).unwrap_or_default()
}

/// Point 26.16: nation of each unit line of the scenario being edited, as the load computes it.
/// Empty when the scenario does not load.
pub fn unit_nations(base: &Base, data: serde_json::Value) -> Result<std::collections::BTreeMap<String, String>, String> {
    let f: storm_scenario::file::ScenarioFile = serde_json::from_value(data).map_err(|e| format!("scenario: {e}"))?;
    let text = storm_scenario::file::to_toml(&f)?;
    Ok(storm_scenario::file::load(&text, base).map(|l| l.nations).unwrap_or_default())
}

#[derive(serde::Serialize, Debug)]
pub struct Checked { pub ok: bool, pub message: String, units: u32, summary: Option<storm_scenario::file::Summary>, homeless: Vec<String>,
    /// Point 25.6: what the load corrected rather than refused (engine messages `@key|arg…`).
    warnings: Vec<String> }

/// Options of the editor's checks: every optional section is read (point 27.31).
const CHECK_OPTS: storm_scenario::file::LoadOptions = storm_scenario::file::LoadOptions { space: true, geopolitics: true };

/// The scenario as TOML, and what the check of its load with this base says.
pub fn checked_with(base: &storm_data::Base, data: serde_json::Value) -> Result<(String, Checked), String> {
    let f: storm_scenario::file::ScenarioFile = serde_json::from_value(data).map_err(|e| format!("scenario: {e}"))?;
    let text = storm_scenario::file::to_toml(&f)?;
    // Point 27.31: checked with space and geopolitics on, so that errors in `[space]` or
    // `[geopolitics]` show here and not only at the trial or at the start.
    let c = match storm_scenario::file::load_with(&text, base, CHECK_OPTS) {
        Ok(l) => {
            // Aircraft with no home base cannot return when their fuel runs low (P, 21/11/2026).
            let homeless = l.engine.units().iter().filter(|u| matches!(u.motion, storm_core::engine::Motion::Air(_)) && u.home.is_none())
                .map(|u| l.names.get(&u.id.0).cloned().unwrap_or_else(|| format!("#{}", u.id.0))).collect();
            Checked { ok: true, message: String::new(), units: l.engine.unit_count() as u32, summary: storm_scenario::file::summary(&text).ok(), homeless, warnings: l.warnings }
        }
        Err(e) => Checked { ok: false, message: e, units: 0, summary: None, homeless: Vec::new(), warnings: Vec::new() },
    };
    Ok((text, c))
}

#[derive(serde::Serialize, Debug)]
pub struct Saved { pub id: String, pub file: String, pub check: Checked }

/// A file name made safe (letters, digits, `-`, `_`, `.`), ending with `.toml`.
pub fn safe_file_name(file: &str) -> Result<String, String> {
    let mut name: String = file.trim().chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '-' }).collect();
    if name.is_empty() || name.starts_with('.') { return Err("invalid file name".into()); }
    if !name.to_lowercase().ends_with(".toml") { name.push_str(".toml"); }
    Ok(name)
}

/// Saves the scenario as TOML at `path` (even when it does not build yet, so that work is not
/// lost; the check says what is wrong).
pub fn save_to(base: &Base, data: serde_json::Value, path: &Path) -> Result<Saved, String> {
    let (text, check) = checked_with(base, data)?;
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) { std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?; }
    let head = "# STORM scenario saved by the editor.\n\n";
    std::fs::write(path, format!("{head}{text}")).map_err(|e| format!("{}: {e}", path.display()))?;
    let file = path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(Saved { id: path.display().to_string(), file, check })
}

/// Registry 15.10: folder of the scenario templates (`modeles` in the scenarios folder: not
/// listed among the scenarios to play).
pub fn scenario_templates_dir() -> PathBuf { crate::paths::scenarios_dir().join("modeles") }

/// Registry 15.10: saves the scenario as a template (flag `template` in `[scenario]`), in the
/// templates folder. Returns its path.
pub fn template_save(base: &Base, mut data: serde_json::Value, file: &str) -> Result<Saved, String> {
    let name = safe_file_name(file)?;
    if let Some(h) = data.get_mut("scenario").and_then(|h| h.as_object_mut()) { h.insert("template".into(), serde_json::Value::Bool(true)); }
    let (text, check) = checked_with(base, data)?;
    let dir = scenario_templates_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let path = dir.join(&name);
    std::fs::write(&path, format!("# STORM scenario template saved by the editor.\n\n{text}")).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Saved { id: path.display().to_string(), file: name, check })
}

/// Registry 15.10: a scenario template of the folder (id: its path).
#[derive(serde::Serialize)]
pub struct TemplateRow { pub id: String, pub file: String, pub name: String, pub description: String }

/// Registry 15.10: the scenario templates of the folder, by file name (files that do not parse
/// are left out).
pub fn template_list() -> Vec<TemplateRow> {
    let dir = scenario_templates_dir();
    let Ok(rd) = std::fs::read_dir(&dir) else { return Vec::new() };
    let mut paths: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("toml"))).collect();
    paths.sort();
    paths.into_iter().filter_map(|p| {
        let f = storm_scenario::file::parse(&std::fs::read_to_string(&p).ok()?).ok()?;
        Some(TemplateRow { id: p.display().to_string(), file: p.file_name()?.to_string_lossy().into_owned(), name: f.scenario.name, description: f.scenario.description })
    }).collect()
}

/// Registry 15.10: a new scenario from a template: its contents, unflagged, to be saved under a
/// new file name (the template stays as it is).
pub fn template_open(id: &str) -> Result<EditorDoc, String> {
    let p = PathBuf::from(id);
    if p.parent() != Some(scenario_templates_dir().as_path()) { return Err("template outside the templates folder".into()); }
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{id}: {e}"))?;
    let mut f = storm_scenario::file::parse(&text)?;
    f.scenario.template = false;
    let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "scenario".into());
    Ok(EditorDoc { id: String::new(), file: format!("{stem}-scenario.toml"), data: serde_json::to_value(&f).map_err(|e| e.to_string())? })
}


/// Lot P18.1: what STORM Editor shows of a platform when it is dropped or selected: domain,
/// nations, top speed and the most stores it carries (for the loadout's mass check).
#[derive(serde::Serialize, Debug)]
pub struct PlatformInfo { pub key: String, pub name: String, pub domain: String, pub nations: Vec<String>,
    pub max_speed_ms: Option<f64>, pub payload_max_kg: Option<f64>,
    /// Class of the platform in the base (lot P18.3: a tanker dropped on a mission is offered that role).
    pub class: String }

pub fn platform_info(base: &Base, platform: &str) -> Result<PlatformInfo, String> {
    let p = base.platforms.iter().find(|p| p.key == platform).ok_or_else(|| format!("{platform}: not in the base"))?;
    Ok(PlatformInfo { key: p.key.clone(), name: p.name.clone(), domain: domain_name(p), nations: p.nations.clone(),
        max_speed_ms: p.max_speed.as_ref().map(|x| x.value),
        payload_max_kg: base.physics.get(&p.key).and_then(|ph| ph.payload_max.as_ref()).map(|x| x.value), class: p.class.clone() })
}

/// Lot P18.1: the file where STORM Editor keeps its own data beside a scenario (view, step,
/// design notes): `<scenario>.editor.json`. STORM does not read it.
pub fn side_path(scenario: &Path) -> PathBuf {
    let mut name = scenario.file_stem().map(|s| s.to_os_string()).unwrap_or_default();
    name.push(".editor.json");
    scenario.with_file_name(name)
}

/// The editor's data beside a scenario, when there is any that reads.
pub fn side_read(scenario: &Path) -> Option<serde_json::Value> {
    serde_json::from_str(&std::fs::read_to_string(side_path(scenario)).ok()?).ok()
}

/// Writes the editor's data beside a scenario.
pub fn side_write(scenario: &Path, data: &serde_json::Value) -> Result<(), String> {
    let p = side_path(scenario);
    let text = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))
}

/// Lot ED3: detection and weapon reach of a platform, for the range circles of the editor (km):
/// the farthest sensor that locates (radar, sonar, sight, infrared; not the ESM, which only gives
/// a bearing) and the farthest weapon (launchers, stores, direct fire; not the decoys).
#[derive(serde::Serialize, Default)]
pub struct Reach {
    pub sensor_km: f64,
    pub weapon_km: f64,
    /// Point 15.8 (03/12/2026): weapon reach by target domain (air, surface, land, subsurface).
    pub weapon_dom_km: [f64; 4],
}

pub fn reach(base: &storm_data::Base, platform: &str) -> Result<Reach, String> {
    let key = platform.replace('"', "");
    let text = format!("[scenario]\nname = \"reach\"\nstart = \"2027-06-15T12:00:00Z\"\nseed = 1\n\n[[unit]]\nname = \"U\"\nplatform = \"{key}\"\nside = \"blue\"\nlat = 55.0\nlon = 18.0\nalt_m = 6000\ndepth_m = 50\n");
    let l = storm_scenario::file::load(&text, base)?;
    let e = &l.engine;
    let mut r = Reach::default();
    for u in e.units() {
        use storm_core::engine::sense::SensorKind as S;
        for f in e.fits(u.id) {
            if let Some(m) = e.sensor_model(f.model) && !matches!(m.kind, S::Esm | S::MineHunting | S::SideScan) { r.sensor_km = r.sensor_km.max(m.range_max / 1000.0); }
        }
        if let Some(a) = e.arsenal(u.id) {
            let ids = a.launchers.iter().map(|x| x.weapon).chain(a.stores.iter().map(|x| x.weapon));
            for w in ids {
                if let Some(m) = e.weapon_model(w) && m.kind != storm_core::engine::weapons::WeaponKind::Decoy {
                    r.weapon_km = r.weapon_km.max(m.range_max.iter().copied().fold(0.0, f64::max) / 1000.0);
                    for (d, x) in m.range_max.iter().enumerate() { r.weapon_dom_km[d] = r.weapon_dom_km[d].max(x / 1000.0); }
                }
            }
        }
        if let Some(v) = e.vehicle(u.id) {
            // Direct fire of a land vehicle: counted against land targets.
            for g in &v.guns { if let Some(m) = e.direct_model(g.model) { r.weapon_km = r.weapon_km.max(m.range / 1000.0); r.weapon_dom_km[2] = r.weapon_dom_km[2].max(m.range / 1000.0); } }
        }
    }
    Ok(r)
}

/// What ten minutes (or `minutes`) of the scenario showed (lot ED3): losses, shots, aircraft lost
/// without a shot, units given a destination that did not move, and the tracks of every unit.
/// Lot M15 (point 15.9): the details are those of the scenario's own seed; with several runs,
/// `runs` sums up every seed's losses and shots.
#[derive(serde::Serialize, Default)]
pub struct Trial {
    pub minutes: f64,
    /// Wall time of the trial (s), set by the caller.
    pub wall_s: f64,
    pub units: [u32; 2],
    pub alive: [u32; 2],
    pub launches: [u32; 2],
    refused: u32,
    crashes: u64,
    lost: Vec<TrialLoss>,
    stuck: Vec<String>,
    ended: Option<String>,
    tracks: Vec<TrialTrack>,
    /// Lot M15: the player's side was played by the AI (veteran), with the doctrine and profile
    /// chosen in the panel (point 25.8; "otan" and "prudent" by default).
    ai_player: bool,
    /// Lot M15: runs asked for, when the size of the scenario allowed fewer (`UNIT_RUNS`).
    runs_capped: Option<u32>,
    runs: Option<TrialRuns>,
}
#[derive(serde::Serialize)]
pub struct TrialLoss { name: String, side: u8, minute: f64 }
#[derive(serde::Serialize)]
pub struct TrialTrack { name: String, side: u8, alive: bool, pts: Vec<[f64; 2]> }

/// Lot M15 (point 15.9): losses and shots of several runs of the trial, one seed each (the
/// scenario's seed, then the next ones), by side (blue, red).
#[derive(serde::Serialize, Default, Debug)]
pub struct TrialRuns {
    seeds: Vec<u64>,
    /// Units lost and shots fired in each run, in the order of `seeds`.
    lost: Vec<[u32; 2]>,
    shots: Vec<[u32; 2]>,
    lost_mean: [f64; 2],
    /// Standard deviation of the losses over the runs (population).
    lost_sd: [f64; 2],
    lost_min: [u32; 2],
    lost_max: [u32; 2],
    shots_mean: [f64; 2],
    /// Units lost in at least one run, most often first: name, side, number of runs.
    often: Vec<(String, u8, u32)>,
}

/// Most runs of one trial (point 15.9): five by default in the editor.
const MAX_RUNS: u32 = 8;
/// Budget of a trial in unit-runs (units at the start × runs): ten minutes of a 2,100-unit
/// scenario take about a minute on a 2-core machine, so a large scenario gets fewer runs.
const UNIT_RUNS: u32 = 2500;

/// Lot M15 (point 15.9): `runs` trials of the scenario, each with its own seed (the scenario's,
/// then the next ones), run side by side on the machine's cores; the player's side given to the
/// AI when `ai_player` is given (doctrine, profile), unless the scenario already gives it. The details (tracks, losses, units
/// that did not move) are those of the first run, the scenario's own seed.
pub fn trials(base: &storm_data::Base, data: serde_json::Value, minutes: Option<f64>, runs: u32, ai_player: Option<(&str, &str)>, dress: &(dyn Fn(&mut storm_core::engine::Engine) + Sync)) -> Result<Trial, String> {
    let mut data = data;
    if let Some((doctrine, profile)) = ai_player { give_player_side_to_ai(&mut data, doctrine, profile); }
    let asked = runs.clamp(1, MAX_RUNS);
    let seed0 = data.get("scenario").and_then(|x| x.get("seed")).and_then(|x| x.as_u64()).unwrap_or(0);
    let with_seed = |k: u64| {
        let mut d = data.clone();
        if let Some(h) = d.get_mut("scenario").and_then(|x| x.as_object_mut()) { h.insert("seed".into(), seed0.wrapping_add(k).into()); }
        d
    };
    // The scenario's own seed first: its details are shown, and its size sets how many more runs
    // the budget allows.
    let mut first = trial(base, with_seed(0), minutes, |e| dress(e))?;
    first.ai_player = ai_player.is_some();
    let units = first.units[0] + first.units[1];
    let runs = asked.min((UNIT_RUNS / units.max(1)).max(1));
    if runs < asked { first.runs_capped = Some(asked); }
    if runs == 1 { return Ok(first); }
    // The other seeds, one run per core at a time; the results kept in the order of the seeds.
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get()).max(1);
    let ks: Vec<u64> = (1..u64::from(runs)).collect();
    let mut rest: Vec<Trial> = Vec::with_capacity(ks.len());
    for chunk in ks.chunks(cores) {
        let part: Vec<Result<Trial, String>> = std::thread::scope(|sc| {
            let hs: Vec<_> = chunk.iter().map(|&k| { let d = with_seed(k); sc.spawn(move || trial(base, d, minutes, |e| dress(e))) }).collect();
            hs.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("trial: run failed".into()))).collect()
        });
        for r in part { rest.push(r?); }
    }
    let seeds: Vec<u64> = (0..u64::from(runs)).map(|k| seed0.wrapping_add(k)).collect();
    let all: Vec<&Trial> = std::iter::once(&first).chain(rest.iter()).collect();
    let sum = sum_up(&seeds, &all);
    first.runs = Some(sum);
    Ok(first)
}

/// Lot M15 (point 15.9): the player's side (blue) given to the AI for the trial, unless the
/// scenario already gives it; with the doctrine and profile chosen in the panel (point 25.8).
pub fn give_player_side_to_ai(data: &mut serde_json::Value, doctrine: &str, profile: &str) {
    let Some(o) = data.as_object_mut() else { return };
    let ai = o.entry("ai").or_insert_with(|| serde_json::Value::Array(Vec::new()));
    let Some(list) = ai.as_array_mut() else { return };
    if list.iter().any(|a| matches!(a.get("side").and_then(|x| x.as_str()), Some("blue" | "bleu"))) { return; }
    list.push(serde_json::json!({ "side": "blue", "doctrine": doctrine, "profile": profile, "difficulty": "veteran" }));
}

/// Doctrine and profile of the AI playing the player's side in the trial (point 25.8): those of
/// the editor's AI panel, "otan" and "prudent" for anything else.
pub fn player_ai(doctrine: Option<&str>, profile: Option<&str>) -> (&'static str, &'static str) {
    let doctrine = match doctrine { Some("russie") => "russie", _ => "otan" };
    let profile = match profile { Some("agressif") => "agressif", Some("methodique") => "methodique", Some("opportuniste") => "opportuniste", _ => "prudent" };
    (doctrine, profile)
}

/// Means, spread and extremes of the losses and shots of the runs (point 15.9).
fn sum_up(seeds: &[u64], all: &[&Trial]) -> TrialRuns {
    let n = all.len().max(1) as f64;
    let mut r = TrialRuns { seeds: seeds.to_vec(), lost_min: [u32::MAX; 2], ..Default::default() };
    let mut often: std::collections::BTreeMap<(String, u8), u32> = std::collections::BTreeMap::new();
    for t in all {
        let lost = [t.units[0] - t.alive[0].min(t.units[0]), t.units[1] - t.alive[1].min(t.units[1])];
        for (s, &l) in lost.iter().enumerate() {
            r.lost_mean[s] += f64::from(l) / n;
            r.shots_mean[s] += f64::from(t.launches[s]) / n;
            r.lost_min[s] = r.lost_min[s].min(l);
            r.lost_max[s] = r.lost_max[s].max(l);
        }
        r.lost.push(lost);
        r.shots.push(t.launches);
        let names: std::collections::BTreeSet<(String, u8)> = t.lost.iter().map(|x| (x.name.clone(), x.side)).collect();
        for k in names { *often.entry(k).or_default() += 1; }
    }
    for s in 0..2 {
        let var = r.lost.iter().map(|l| { let d = f64::from(l[s]) - r.lost_mean[s]; d * d }).sum::<f64>() / n;
        r.lost_sd[s] = storm_core::math::sqrt(var);
    }
    let mut often: Vec<(String, u8, u32)> = often.into_iter().map(|((name, side), k)| (name, side, k)).collect();
    often.sort_by(|a, b| b.2.cmp(&a.2).then(a.1.cmp(&b.1)).then(a.0.cmp(&b.0)));
    r.often = often;
    r
}

pub fn trial(base: &storm_data::Base, data: serde_json::Value, minutes: Option<f64>, dress: impl FnOnce(&mut storm_core::engine::Engine)) -> Result<Trial, String> {
    use storm_core::engine::{weapons::Event, Motion, Task};
    use storm_core::math::DEG;
    use storm_core::time::{Tick, TICK_S};
    let space = data.get("space").and_then(|x| x.get("enabled")).and_then(|x| x.as_bool()).unwrap_or(false);
    let f: storm_scenario::file::ScenarioFile = serde_json::from_value(data).map_err(|e| format!("scenario: {e}"))?;
    let text = storm_scenario::file::to_toml(&f)?;
    let l = storm_scenario::file::load_with(&text, base, storm_scenario::file::LoadOptions { space, geopolitics: true })?;
    let mut e = l.engine;
    e.default_end(96.0);
    dress(&mut e);
    let minutes = minutes.unwrap_or(10.0).clamp(1.0, 60.0);
    let name = |id: u32| l.names.get(&id).cloned().unwrap_or_else(|| format!("#{id}"));
    let start = e.units();
    let mut out = Trial::default();
    // Point 26.33: the neutrals count on neither side.
    for u in start.iter().filter(|u| !u.neutral()) { out.units[u.side as usize] += 1; }
    // Units sent somewhere at the start, to tell later which of them did not move.
    let moving: std::collections::BTreeSet<u32> = start.iter().filter(|u| matches!(u.task, Task::Goto { .. } | Task::Drive { .. }) && !matches!(u.motion, Motion::Air(_))).map(|u| u.id.0).collect();
    let mut tracks: std::collections::BTreeMap<u32, TrialTrack> = start.iter().map(|u| (u.id.0, TrialTrack { name: name(u.id.0), side: u.side, alive: u.alive, pts: vec![[u.lat / DEG, u.lon / DEG]] })).collect();
    let step = (60.0 / TICK_S) as u64;
    let end = Tick((minutes * 60.0 / TICK_S) as u64);
    // One sample a minute: tracks, and the minute a unit was lost.
    while e.tick() < end && e.ended().is_none() {
        let stop = Tick((e.tick().0 + step).min(end.0));
        while e.tick() < stop && e.ended().is_none() { e.run_until(Tick((e.tick().0 + 100).min(stop.0))); }
        let m = e.tick().0 as f64 * TICK_S / 60.0;
        for u in e.units() {
            let Some(t) = tracks.get_mut(&u.id.0) else { continue };
            if t.alive && !u.alive { out.lost.push(TrialLoss { name: t.name.clone(), side: u.side, minute: m.round() }); }
            t.alive = u.alive;
            let p = [u.lat / DEG, u.lon / DEG];
            if t.pts.last().is_none_or(|q| (q[0] - p[0]).abs() > 1e-5 || (q[1] - p[1]).abs() > 1e-5) { t.pts.push(p); }
        }
    }
    out.minutes = e.tick().0 as f64 * TICK_S / 60.0;
    for u in e.units() { if u.alive && !u.neutral() { out.alive[u.side as usize] += 1; } }
    for ev in e.engagements() {
        match ev {
            Event::Launch { shooter, .. } | Event::DirectShot { shooter, .. } => { if let Some(u) = e.unit(*shooter) { out.launches[u.side.min(1) as usize] += 1; } }
            Event::Refused { .. } => out.refused += 1,
            _ => {}
        }
    }
    out.crashes = e.stats().crashes;
    for id in &moving {
        if let (Some(u), Some(t)) = (e.unit(storm_core::engine::UnitId(*id)), tracks.get(id)) {
            let p0 = t.pts[0];
            if u.alive && storm_core::engine::motion::distance(p0[0] * DEG, p0[1] * DEG, u.lat, u.lon) < 100.0 { out.stuck.push(t.name.clone()); }
        }
    }
    out.ended = e.ended().map(|r| format!("{:?}", r.reason));
    out.tracks = tracks.into_values().collect();
    Ok(out)
}

/// Lot ED3: group templates of the editor, in a file the player can save, copy or carry to
/// another computer (Windows to Mac, P 01/12/2026): `Documents/STORM/modeles-groupes.toml`, next
/// to the scenarios folder (`STORM_TEMPLATES` overrides it).
pub fn templates_path() -> PathBuf {
    if let Some(p) = std::env::var_os("STORM_TEMPLATES") { return PathBuf::from(p); }
    let s = crate::paths::scenarios_dir();
    s.parent().map(|p| p.join("modeles-groupes.toml")).unwrap_or_else(|| PathBuf::from("modeles-groupes.toml"))
}

/// Removes the nulls (TOML has none) and empty objects left by them.
pub fn no_nulls(v: serde_json::Value) -> Option<serde_json::Value> {
    use serde_json::Value as V;
    match v {
        V::Null => None,
        V::Array(a) => Some(V::Array(a.into_iter().filter_map(no_nulls).collect())),
        V::Object(o) => Some(V::Object(o.into_iter().filter_map(|(k, x)| no_nulls(x).map(|x| (k, x))).collect())),
        x => Some(x),
    }
}

/// Point 27.48: sections of the scenario the editor has no fields for, edited as TOML text in
/// the File tab (« Advanced sections »). Each is a top-level key of the scenario file.
/// fire_reserve and ammo_economy added on 27/12/2026 (request of P).
const SECTIONS: [&str; 15] = ["battery", "planned_target", "mine_channel", "weapon_doctrine", "fire_reserve", "ammo_economy", "air_tactics", "sub_reflex", "roe_zone", "geopolitics", "space", "weather", "command", "ai", "event"];

pub fn section_text(key: &str, value: serde_json::Value) -> Result<String, String> {
    if !SECTIONS.contains(&key) { return Err(format!("section {key:?}")); }
    let Some(v) = no_nulls(value) else { return Ok(String::new()) };
    if v.as_array().is_some_and(|a| a.is_empty()) { return Ok(String::new()); }
    let mut m = serde_json::Map::new();
    m.insert(key.to_string(), v);
    toml::to_string(&serde_json::Value::Object(m)).map_err(|e| e.to_string())
}

pub fn section_value(key: &str, text: &str) -> Result<serde_json::Value, String> {
    if !SECTIONS.contains(&key) { return Err(format!("section {key:?}")); }
    let t: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
    let mut v = serde_json::to_value(&t).map_err(|e| e.to_string())?;
    if let Some(other) = t.keys().find(|k| k.as_str() != key) { return Err(format!("{other:?}: only [{key}] here")); }
    Ok(v.get_mut(key).map(serde_json::Value::take).unwrap_or(serde_json::Value::Null))
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct TemplatesFile { #[serde(default)] template: Vec<serde_json::Value> }

pub fn templates_from(text: &str) -> Result<Vec<serde_json::Value>, String> {
    let f: TemplatesFile = toml::from_str(text).map_err(|e| format!("{}: {e}", templates_path().display()))?;
    Ok(f.template)
}

pub fn templates_text(list: Vec<serde_json::Value>) -> Result<String, String> {
    let f = TemplatesFile { template: list.into_iter().filter_map(no_nulls).collect() };
    let body = toml::to_string(&f).map_err(|e| e.to_string())?;
    Ok(format!("# STORM — group templates of the scenario editor (lot ED3). Each [[template]] has a name\n# and its units ([[template.units]]); dlat and dlon place a unit from the group's centre (degrees).\n\n{body}"))
}

/// The templates of the file (an empty list when there is none yet).
pub fn templates() -> Result<Vec<serde_json::Value>, String> {
    let p = templates_path();
    match std::fs::read_to_string(&p) {
        Ok(t) => templates_from(&t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{}: {e}", p.display())),
    }
}

/// Writes the templates to the file; returns its path.
pub fn templates_save(list: Vec<serde_json::Value>) -> Result<String, String> {
    let p = templates_path();
    if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?; }
    std::fs::write(&p, templates_text(list)?).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(p.display().to_string())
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

#[cfg(test)]
mod trial_tests {
    /// Lot ED3: templates go through their TOML file, nulls dropped.
    #[test]
    fn templates_round_trip() {
        let list = vec![serde_json::json!({ "name": "Groupe", "units": [
            { "name": "Rafale M", "platform": "dbs:aircraft:rafale-m", "side": "blue", "count": 2, "dlat": 0.1, "dlon": -0.2, "loadout": null },
            { "name": "Le Terrible", "platform": "dbs:subsurface:triomphant", "side": "blue", "count": 1, "dlat": 0.0, "dlon": 0.0 } ] })];
        let text = super::templates_text(list).unwrap();
        assert!(text.contains("[[template]]") && !text.contains("loadout"), "{text}");
        let back = super::templates_from(&text).unwrap();
        assert_eq!(back[0]["units"][1]["name"], "Le Terrible");
        assert_eq!(back[0]["units"][0]["count"], 2);
    }

    fn base() -> storm_data::Base { storm_data::Base::from_bytes(crate::BASE_OSINT).expect("built-in base") }

    /// Lot ED4: what the assistant makes builds a world; lot ED3 bis: a polygon zone and a route
    /// followed by a ship go through the file.
    #[test]
    fn assistant_and_shapes_build() {
        let data = serde_json::json!({"scenario":{"name":"Assistant","description":"","start":"2027-12-01T06:00:00Z","seed":5892},
            "weather":{"wind_from":250,"wind_kt":12,"cloud_cover":0.5,"visibility_km":20,"temperature_c":12},
            "ai":[{"side":"red","doctrine":"russie","profile":"prudent","difficulty":"veteran","intel":[]}],
            "route":[{"name":"Couloir","points":[[55.0,17.3],[55.1,17.45]]}],
            "unit":[{"name":"F","platform":"dbs:surface:fremm-aquitaine","side":"blue","count":1,"lat":54.95,"lon":17.2,"delay_min":0,"route":"Couloir"}],
            "objective":[{"side":"blue","name":"Tenir","kind":"tenir","zone":{"lat":55.5,"lon":19.5,"radius_km":30,"polygon":[[55.4,19.4],[55.6,19.4],[55.5,19.7]]},"domains":[],"platforms":[],"units":[],"value":1,"phase":1},
                         {"side":"red","name":"Prendre","kind":"prendre","zone":{"lat":55.5,"lon":19.5,"radius_km":30},"domains":[],"platforms":[],"units":[],"value":1,"phase":1}],
            "end":{"hours":12,"objectives":"any"}});
        let f: storm_scenario::file::ScenarioFile = serde_json::from_value(data.clone()).unwrap();
        let text = storm_scenario::file::to_toml(&f).unwrap();
        assert!(text.contains("polygon") && text.contains("route = \"Couloir\""), "{text}");
        let l = storm_scenario::file::load(&text, &base()).unwrap();
        assert_eq!(l.engine.shapes().objectives.len(), 1);
        assert_eq!(l.engine.shapes().itineraries.len(), 1);
        let t = super::trial(&base(), data, Some(10.0), |_| {}).unwrap();
        assert!(t.tracks[0].pts.len() > 3, "{:?}", t.tracks[0].pts);
    }

    /// Point 7.4: the link keys of the missions go from the editor's data to the file and back
    /// unchanged, build a world (the chained mission waits), and a loop is refused with its reason.
    #[test]
    fn mission_links_round_trip() {
        let mission = |name: &str, extra: serde_json::Value| {
            let mut m = serde_json::json!({ "side": "blue", "name": name, "kind": "patrouille-navale", "zone": { "lat": 55.2, "lon": 18.3, "radius_km": 20 }, "units": [], "domains": [] });
            m.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            m
        };
        let data = |b_extra: serde_json::Value| serde_json::json!({
            "scenario": { "name": "liens", "start": "2027-06-15T12:00:00Z", "seed": 3 },
            "unit": [{ "name": "Frégate", "platform": "dbs:surface:fremm-aquitaine", "side": "blue", "count": 1, "lat": 55.0, "lon": 18.0 },
                     { "name": "Corvette", "platform": "dbs:surface:fremm-aquitaine", "side": "blue", "count": 1, "lat": 55.1, "lon": 18.1 }],
            "mission": [mission("A", serde_json::json!({ "units": ["Frégate"], "coord": "alpha" })),
                        mission("B", b_extra)]
        });
        let b = serde_json::json!({ "units": ["Corvette"], "delay_min": 5, "after": "A", "after_on": "ended", "after_delay_min": 10, "take_units": true, "cancel_with": "A", "coord": "alpha" });
        let f: storm_scenario::file::ScenarioFile = serde_json::from_value(data(b)).unwrap();
        let text = storm_scenario::file::to_toml(&f).unwrap();
        for k in ["delay_min = 5", "after = \"A\"", "after_on = \"ended\"", "after_delay_min = 10", "take_units = true", "cancel_with = \"A\"", "coord = \"alpha\""] {
            assert!(text.contains(k), "{k} missing in\n{text}");
        }
        let back = storm_scenario::file::parse(&text).unwrap();
        assert_eq!(storm_scenario::file::to_toml(&back).unwrap(), text);
        assert_eq!(serde_json::to_value(&back).unwrap()["mission"][1], serde_json::to_value(&f).unwrap()["mission"][1]);
        let l = storm_scenario::file::load(&text, &base()).unwrap();
        let states: Vec<_> = l.engine.missions().values().map(|m| m.state).collect();
        assert!(states.contains(&storm_core::engine::missions::MissionState::Waiting), "{states:?}");
        // A loop (A after B, B after A) is refused, with the reason the editor shows.
        let mut d = data(serde_json::json!({ "after": "A" }));
        d["mission"][0]["after"] = "B".into();
        let f: storm_scenario::file::ScenarioFile = serde_json::from_value(d).unwrap();
        let err = storm_scenario::file::load(&storm_scenario::file::to_toml(&f).unwrap(), &base()).err().expect("loop refused");
        assert!(err.contains("loop"), "{err}");
    }

    /// Series 1: the planning keys of a mission (flight_size, min_launch, tot_min) and the
    /// coordination groups with a chosen time on target go from the editor's data to the file and
    /// back unchanged, and build a world with that planning; a time on target on a patrol is refused.
    #[test]
    fn strike_planning_round_trip() {
        let data = |kind: &str| serde_json::json!({
            "scenario": { "name": "frappe", "start": "2027-06-15T12:00:00Z", "seed": 3 },
            "unit": [{ "name": "Frégate", "platform": "dbs:surface:fremm-aquitaine", "side": "blue", "count": 1, "lat": 55.0, "lon": 18.0 }],
            "mission": [{ "side": "blue", "name": "S-1", "kind": kind, "zone": { "lat": 55.2, "lon": 18.9, "radius_km": 20 }, "units": ["Frégate"], "domains": ["terre"],
                          "flight_size": 2, "min_launch": 4, "tot_min": 90.0, "coord": "alpha" }],
            "coord_group": [{ "side": "blue", "name": "alpha", "tot_min": 95.0 }]
        });
        let f: storm_scenario::file::ScenarioFile = serde_json::from_value(data("frappe")).unwrap();
        let text = storm_scenario::file::to_toml(&f).unwrap();
        for k in ["flight_size = 2", "min_launch = 4", "tot_min = 90", "[[coord_group]]", "tot_min = 95"] {
            assert!(text.contains(k), "{k} missing in\n{text}");
        }
        let back = storm_scenario::file::parse(&text).unwrap();
        assert_eq!(storm_scenario::file::to_toml(&back).unwrap(), text);
        assert_eq!(serde_json::to_value(&back).unwrap()["coord_group"], serde_json::to_value(&f).unwrap()["coord_group"]);
        let l = storm_scenario::file::load(&text, &base()).unwrap();
        let id = *l.engine.missions().keys().next().unwrap();
        let p = l.engine.strike_plan(id);
        assert_eq!((p.flight_size, p.min_launch), (2, 4));
        // The group's time on target overrides the mission's own (95 min, not 90).
        assert_eq!(l.engine.chosen_tot(id).map(|x| x.0), Some(95 * 6000));
        let f: storm_scenario::file::ScenarioFile = serde_json::from_value(data("patrouille-navale")).unwrap();
        assert!(storm_scenario::file::load(&storm_scenario::file::to_toml(&f).unwrap(), &base()).is_err());
    }

    /// Lot P42: the settings the built-in editor got fields for (briefings, troops aboard and
    /// their set-down point, ground alert, aircraft on station, axis of an electronic support,
    /// strict release line of a strike, fuel stock of a base) go from the editor's data to the
    /// file and back unchanged, and the editor's check builds the world with them.
    #[test]
    fn p42_fields_round_trip() {
        let data = serde_json::json!({
            "scenario": { "name": "p42", "start": "2027-06-15T12:00:00Z", "seed": 3 },
            "briefing": { "blue": { "fr": "Tenez **l'axe**.", "en": "Hold **the axis**." }, "red": { "fr": "Percez." } },
            "base": [{ "name": "Powidz", "lat": 52.379, "lon": 17.854, "elevation_m": 0, "fuel_kg": 250000.0 }],
            "route": [{ "name": "Axe Nord", "points": [[54.10, 22.90], [54.18, 23.05], [54.25, 23.20]] }],
            "unit": [
                { "name": "Stryker 1", "platform": "dbs:ground:stryker-m1126", "side": "blue", "count": 1, "lat": 54.10, "lon": 22.90, "route": "Axe Nord", "disembark_at": [54.18, 23.05] },
                { "name": "Javelin 1", "platform": "dbs:ground:javelin-team", "side": "blue", "count": 1, "lat": 54.10, "lon": 22.90, "embarked_in": "Stryker 1" },
                { "name": "Hawk", "platform": "dbs:aircraft:eurofighter-typhoon", "side": "blue", "count": 4, "base": "Powidz", "nation": "GB", "alert": true },
                { "name": "Axis", "platform": "dbs:aircraft:ea-37b", "side": "blue", "count": 1, "base": "Powidz", "nation": "US" }
            ],
            "mission": [
                { "side": "blue", "name": "CAP", "kind": "patrouille-aerienne", "zone": { "lat": 54.0, "lon": 19.0, "radius_km": 30 }, "units": ["Hawk 1", "Hawk 2"], "domains": [], "on_station": 2 },
                { "side": "blue", "name": "Brouillage", "kind": "soutien-electronique", "axis": [[54.0, 19.5], [54.3, 19.9]], "units": ["Axis"], "domains": [] },
                { "side": "blue", "name": "Frappe", "kind": "frappe", "zone": { "lat": 54.93, "lon": 20.47, "radius_km": 3 }, "units": ["Hawk 3", "Hawk 4"], "domains": ["terre"],
                  "standoff": true, "release_distance_km": 65.0, "release_policy": "strict", "munition_transit_min": 5.0 }
            ]
        });
        let f: storm_scenario::file::ScenarioFile = serde_json::from_value(data.clone()).unwrap();
        let text = storm_scenario::file::to_toml(&f).unwrap();
        for k in ["[briefing.blue]", "[briefing.red]", "fuel_kg = 250000", "embarked_in = \"Stryker 1\"", "disembark_at = [", "alert = true", "on_station = 2",
                  "axis = [", "standoff = true", "release_distance_km = 65", "release_policy = \"strict\"", "munition_transit_min = 5"] {
            assert!(text.contains(k), "{k} missing in\n{text}");
        }
        let back = storm_scenario::file::parse(&text).unwrap();
        assert_eq!(storm_scenario::file::to_toml(&back).unwrap(), text);
        let v = serde_json::to_value(&back).unwrap();
        for k in ["briefing", "base", "unit", "mission"] { assert_eq!(v[k], serde_json::to_value(&f).unwrap()[k], "{k}"); }
        let (_, c) = super::checked_with(&base(), data.clone()).unwrap();
        assert!(c.ok, "{}", c.message);
        // What the editor writes on a wrong value comes back from the check with the loader's reason.
        let mut bad = data.clone();
        bad["mission"][2].as_object_mut().unwrap().remove("release_distance_km");
        let (_, c) = super::checked_with(&base(), bad).unwrap();
        assert!(!c.ok && c.message.contains("release_distance_km"), "{}", c.message);
        let mut bad = data;
        bad["unit"][0]["airdrop_at"] = serde_json::json!([54.2, 23.1]);
        let (_, c) = super::checked_with(&base(), bad).unwrap();
        assert!(!c.ok && c.message.contains("not both"), "{}", c.message);
    }

    /// Point 27.31: the editor's check reads `[space]` and `[geopolitics]`, so that their errors
    /// show before the trial or the start.
    #[test]
    fn check_reads_space_and_geopolitics() {
        let data = |space: serde_json::Value| serde_json::json!({
            "scenario": { "name": "espace", "start": "2027-06-15T12:00:00Z", "seed": 3 },
            "unit": [{ "name": "Frégate", "platform": "dbs:surface:fremm-aquitaine", "side": "blue", "count": 1, "lat": 55.0, "lon": 18.0 }],
            "space": space
        });
        let (_, ok) = super::checked_with(&base(), data(serde_json::json!({ "enabled": true }))).unwrap();
        assert!(ok.ok, "{}", ok.message);
        let (_, bad) = super::checked_with(&base(), data(serde_json::json!({ "enabled": true, "roe": { "green": "tout" } }))).unwrap();
        assert!(!bad.ok && bad.message.contains("roe"), "{}", bad.message);
    }

    /// Point 27.48: a section edited as TOML text goes to the editor's data and back unchanged;
    /// another table in the text is refused.
    #[test]
    fn sections_as_text() {
        let v = serde_json::json!([{ "name": "SA-21", "cp": "PC", "members": ["S-400 1", "S-400 2"] }]);
        let text = super::section_text("battery", v.clone()).unwrap();
        assert!(text.contains("[[battery]]") && text.contains("members"), "{text}");
        assert_eq!(super::section_value("battery", &text).unwrap(), v);
        assert!(super::section_value("battery", "[[unit]]\nname = \"x\"\n").is_err());
        assert!(super::section_value("unit", "").is_err());
        assert_eq!(super::section_value("space", "").unwrap(), serde_json::Value::Null);
        let g = serde_json::json!({ "enabled": true, "area": [54.5, 20.0] });
        assert_eq!(super::section_value("space", &super::section_text("space", g.clone()).unwrap()).unwrap(), g);
        // 27/12/2026: fire reserve and ammunition economy are advanced sections too.
        for (k, v) in [("fire_reserve", serde_json::json!([{ "units": ["Reaper 1"], "pct": 20 }])),
                       ("ammo_economy", serde_json::json!([{ "side": "blue", "on": true }, { "side": "blue", "unit": "Grom 1", "on": false }]))] {
            let text = super::section_text(k, v.clone()).unwrap();
            assert!(text.contains(&format!("[[{k}]]")), "{text}");
            assert_eq!(super::section_value(k, &text).unwrap(), v);
        }
    }

    /// Lot ED3: a frigate's reach comes from its sensors and weapons.
    #[test]
    fn reach_of_a_frigate() {
        let r = super::reach(&base(), "dbs:surface:fremm-aquitaine").unwrap();
        assert!(r.sensor_km > 50.0 && r.weapon_km > 50.0, "{} {}", r.sensor_km, r.weapon_km);
    }

    /// Lot M15 (point 15.9): several runs, one seed each, summed up; the player's side given to
    /// the AI once (not twice when the scenario already gives it); the same call gives the same result.
    #[test]
    fn several_runs_and_ai_player() {
        let data = serde_json::json!({
            "scenario": { "name": "trial", "start": "2027-06-15T12:00:00Z", "seed": 3 },
            "ai": [{ "side": "red", "doctrine": "russie", "profile": "agressif", "difficulty": "veteran" }],
            "unit": [
                { "name": "Frégate", "platform": "dbs:surface:fremm-aquitaine", "side": "blue", "count": 1, "lat": 55.0, "lon": 18.0 },
                { "name": "Corvette", "platform": "dbs:surface:fremm-aquitaine", "side": "red", "count": 1, "lat": 55.2, "lon": 18.3 }
            ]
        });
        let mut d = data.clone();
        super::give_player_side_to_ai(&mut d, "otan", "prudent");
        super::give_player_side_to_ai(&mut d, "russie", "agressif");
        let ai = d["ai"].as_array().unwrap();
        assert_eq!((ai.len(), ai[1]["side"].as_str(), ai[1]["doctrine"].as_str()), (2, Some("blue"), Some("otan")));
        // Point 25.8: the doctrine and profile chosen in the panel; unknown words fall back.
        let mut d2 = data.clone();
        let (doc, prof) = super::player_ai(Some("russie"), Some("methodique"));
        super::give_player_side_to_ai(&mut d2, doc, prof);
        assert_eq!((d2["ai"][1]["doctrine"].as_str(), d2["ai"][1]["profile"].as_str()), (Some("russie"), Some("methodique")));
        assert_eq!(super::player_ai(Some("x"), None), ("otan", "prudent"));
        let t = super::trials(&base(), data.clone(), Some(2.0), 3, Some(("otan", "prudent")), &|_| {}).unwrap();
        assert!(t.ai_player);
        let r = t.runs.as_ref().expect("three runs summed up");
        assert_eq!(r.seeds, vec![3, 4, 5]);
        assert_eq!((r.lost.len(), r.shots.len()), (3, 3));
        for s in 0..2 {
            assert!(f64::from(r.lost_min[s]) <= r.lost_mean[s] && r.lost_mean[s] <= f64::from(r.lost_max[s]), "{r:?}");
            assert!(r.lost_sd[s] >= 0.0 && r.lost_max[s] <= 1);
        }
        // The first run is the scenario's own seed, as a single trial.
        let one = super::trials(&base(), data.clone(), Some(2.0), 1, Some(("otan", "prudent")), &|_| {}).unwrap();
        assert!(one.runs.is_none());
        assert_eq!((one.alive, one.launches), (t.alive, t.launches));
        let again = super::trials(&base(), data.clone(), Some(2.0), 3, Some(("otan", "prudent")), &|_| {}).unwrap();
        let r2 = again.runs.unwrap();
        assert_eq!((r2.lost, r2.shots), (r.lost.clone(), r.shots.clone()));
        // A large scenario gets fewer runs: 1,000 frigates allow two.
        let mut big = data;
        big["unit"][0]["count"] = 999.into();
        let t = super::trials(&base(), big, Some(0.1), 5, None, &|_| {}).unwrap();
        assert_eq!((t.runs.map(|r| r.seeds.len()), t.runs_capped), (Some(2), Some(5)));
    }

    /// Lot ED3: ten minutes of a small scenario: tracks, the unit sent away moves, the counts add up.
    #[test]
    fn ten_minutes() {
        let data = serde_json::json!({
            "scenario": { "name": "trial", "start": "2027-06-15T12:00:00Z", "seed": 3 },
            "unit": [
                { "name": "Frégate", "platform": "dbs:surface:fremm-aquitaine", "side": "blue", "count": 1, "lat": 55.0, "lon": 18.0, "goto": [55.2, 18.3], "speed_kt": 18, "delay_min": 0 },
                { "name": "Corvette", "platform": "dbs:surface:fremm-aquitaine", "side": "red", "count": 1, "lat": 55.6, "lon": 19.5, "delay_min": 0 }
            ]
        });
        let t = super::trial(&base(), data, Some(10.0), |_| {}).unwrap();
        assert_eq!(t.units, [1, 1]);
        assert!((t.minutes - 10.0).abs() < 1e-6, "{}", t.minutes);
        assert_eq!(t.tracks.len(), 2);
        let f = t.tracks.iter().find(|x| x.name == "Frégate").unwrap();
        assert!(f.pts.len() > 5, "{:?}", f.pts);
        assert!(t.stuck.is_empty(), "{:?}", t.stuck);
    }
}

#[cfg(test)]
mod p18_tests {
    fn base() -> storm_data::Base { storm_data::Base::from_bytes(crate::BASE_OSINT).expect("built-in base") }

    /// Fixed installations (compiled as ground units) are found by the catalogue's « Facility »
    /// filter, and only there.
    #[test]
    fn facilities_listed_under_their_own_domain() {
        let b = base();
        let f = super::search(&b, &crate::Plain, "platform", "", Some("Facility"), None, Some(400));
        assert!(!f.is_empty(), "no facility found");
        assert!(f.iter().all(|x| x.key.starts_with("dbs:facility:") && x.domain == "Facility"));
        let g = super::search(&b, &crate::Plain, "platform", "", Some("Ground"), None, Some(400));
        assert!(!g.is_empty() && g.iter().all(|x| !x.key.starts_with("dbs:facility:")));
        assert_eq!(super::platform_info(&b, &f[0].key).map(|i| i.domain).ok(), Some("Facility".to_string()));
    }

    /// Lot P18.1: a scenario saved anywhere reads back unchanged, its editor data beside it.
    #[test]
    fn save_anywhere_with_editor_data() {
        let dir = std::env::temp_dir().join(format!("storm-p18-save-{}", std::process::id()));
        let path = dir.join("essai.toml");
        let doc = super::open(None, &crate::Plain, None).unwrap();
        let mut data = doc.data.clone();
        data["unit"] = serde_json::json!([{ "name": "Frégate", "platform": "dbs:surface:fremm-aquitaine", "side": "blue", "count": 1, "lat": 55.0, "lon": 18.0 }]);
        let saved = super::save_to(&base(), data.clone(), &path).unwrap();
        assert!(saved.check.ok, "{}", saved.check.message);
        assert_eq!(saved.file, "essai.toml");
        super::side_write(&path, &serde_json::json!({ "view": [55.0, 18.0, 6.0], "notes": "à revoir" })).unwrap();
        assert_eq!(super::side_path(&path), dir.join("essai.editor.json"));
        let back = super::open(Some(&path.display().to_string()), &crate::Plain, None).unwrap();
        assert_eq!(back.data["unit"][0]["name"], "Frégate");
        assert_eq!(super::side_read(&path).unwrap()["notes"], "à revoir");
        // The in-game editor keeps to its folder.
        assert!(super::open(Some(&path.display().to_string()), &crate::Plain, Some(std::path::Path::new("/elsewhere"))).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Lot P18.1: the shared search, nations and platform facts the catalogue and inspector use.
    #[test]
    fn catalogue_and_platform_facts() {
        let b = base();
        let n = super::nations(&b);
        assert!(n.len() > 5 && n.windows(2).all(|w| w[0].1 >= w[1].1), "{n:?}");
        let fr = super::search(&b, &crate::Plain, "platform", "", Some("Air"), Some("FR"), Some(400));
        assert!(!fr.is_empty() && fr.iter().all(|f| f.domain == "Air" && f.nations.iter().any(|x| x == "FR")));
        let rafale = fr.iter().find(|f| f.key.contains("rafale")).expect("a Rafale");
        let info = super::platform_info(&b, &rafale.key).unwrap();
        assert_eq!(info.domain, "Air");
        assert!(info.payload_max_kg.unwrap_or(0.0) > 1000.0, "{info:?}");
        assert!(super::platform_info(&b, "dbs:aircraft:nothing").is_err());
        assert_eq!(super::safe_file_name("Mon scénario").unwrap(), "Mon-scénario.toml");
        assert!(super::safe_file_name(" ").is_err());
    }
}
