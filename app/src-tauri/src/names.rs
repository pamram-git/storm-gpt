//! Names in the language of the interface (lot ML1.3).
//!
//! The engine keeps the reference names of the base and of the scenario (French for most
//! descriptive names); this module translates them at display time only, so that the simulation
//! and its fingerprint never depend on the language. Two tables are consulted in order:
//! - the texts of the running scenario (`<scenario>.i18n.toml`, lot ML1.5): reference text →
//!   language → text;
//! - the names of the base (`texts.names`, compiled from `storm-dbs/i18n/`), indexed by the
//!   reference name of each object, its loadouts and its store groups.
//!
//! A text found in neither table is shown as it is.

use std::collections::BTreeMap;
use std::sync::RwLock;
use storm_data::Base;

type Table = BTreeMap<String, BTreeMap<String, String>>;

static BASE_NAMES: RwLock<Option<Table>> = RwLock::new(None);
static SCENARIO_TEXTS: RwLock<Option<Table>> = RwLock::new(None);

/// Builds the table of base names: each object's reference name with its translations.
pub fn install_base(base: &Base) {
    let mut by_key: BTreeMap<String, String> = BTreeMap::new();
    for p in &base.platforms { by_key.insert(p.key.clone(), p.name.clone()); }
    for s in &base.sensors { by_key.insert(s.key.clone(), s.name.clone()); }
    for w in &base.weapons { by_key.insert(w.key.clone(), w.name.clone()); }
    for c in &base.comms { by_key.insert(c.key.clone(), c.name.clone()); }
    for f in &base.formations { by_key.insert(f.key.clone(), f.name.clone()); }
    for s in &base.satellites { by_key.insert(s.key.clone(), s.name.clone()); }
    for (k, ph) in &base.physics {
        for l in &ph.loadouts { by_key.insert(format!("{k}#loadout:{}", l.key), l.name.clone()); }
        for g in &ph.store_groups { by_key.insert(format!("{k}#group:{}", g.key), g.name.clone()); }
    }
    let mut t = Table::new();
    for (key, langs) in &base.texts.names {
        let Some(reference) = by_key.get(key) else { continue };
        let e = t.entry(reference.clone()).or_default();
        for (l, (name, _)) in langs { if !name.is_empty() { e.entry(l.clone()).or_insert_with(|| name.clone()); } }
    }
    if let Ok(mut g) = BASE_NAMES.write() { *g = Some(t); }
}

/// Texts of the running scenario (reference text → language → text), or none.
pub fn install_scenario(texts: Option<Table>) {
    if let Ok(mut g) = SCENARIO_TEXTS.write() { *g = texts; }
}

fn lookup(table: &RwLock<Option<Table>>, s: &str, lang: &str) -> Option<String> {
    table.read().ok()?.as_ref()?.get(s)?.get(lang).cloned()
}

/// Names made by the engine itself (generic means it adds to the units), with their key in the
/// dictionary of the interface.
/// Point 16.2 (03/12/2026): also the lookouts the compiler adds to crewed aircraft and ships.
const ENGINE_NAMES: [(&str, &str); 7] = [
    ("Liaison de l'opérateur (drone)", "gen.operator_link"),
    ("Liaison radio FPV (drone)", "gen.fpv_radio_link"),
    ("Liaison par fibre optique (drone)", "gen.fiber_link"),
    ("Liaison satellite de l'opérateur (drone)", "gen.operator_satlink"),
    ("Liaison satellite militaire de l'opérateur (drone)", "gen.operator_milsatlink"),
    ("Œil nu (équipage)", "gen.naked_eye"),
    ("Jumelles 7×50 (veille)", "gen.binoculars"),
];

/// Suffix the compiler gives to the listening-only copy of a sensor (passive mode of an active one).
const LISTENING: &str = " (écoute)";

/// A reference name or text in the language of the interface.
pub fn tx(s: &str) -> String {
    if s.is_empty() { return String::new(); }
    let lang = crate::ui::lang().code();
    if let Some((_, k)) = ENGINE_NAMES.iter().find(|(n, _)| *n == s) { return crate::ui::t(k, &[]); }
    if let Some(base) = s.strip_suffix(LISTENING) { return crate::ui::t("gen.listening", &[&tx(base)]); }
    lookup(&SCENARIO_TEXTS, s, lang).or_else(|| lookup(&BASE_NAMES, s, lang)).unwrap_or_else(|| s.to_string())
}

/// Reads a scenario translation file: one table per language, reference text → text.
pub fn parse_scenario_texts(text: &str) -> Result<Table, String> {
    let t: toml::Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
    let mut out = Table::new();
    for (lang, v) in t {
        let toml::Value::Table(m) = v else { return Err(format!("{lang}: not a table")) };
        for (k, v) in m {
            let toml::Value::String(s) = v else { return Err(format!("{lang}: {k:?}: not a string")) };
            out.entry(k).or_default().insert(lang.clone(), s);
        }
    }
    Ok(out)
}

/// One traced value of a platform, for the panel « Source and justification » (lot ML1.3).
#[derive(serde::Serialize)]
pub struct SourceRow {
    /// Path in the data file and its label in the language of the interface.
    field: String,
    label: String,
    class: char,
    value: String,
    /// Class P: registry identifier, title and publisher of the source, and the page or section.
    source: String,
    title: String,
    publisher: String,
    reference: String,
    /// Class C: model and inputs; class E: name of the comparable object.
    model: String,
    like: String,
    /// Note and justification in the language of the interface, else in French (`french`).
    note: String,
    why: String,
    french: bool,
}

fn in_lang(m: &BTreeMap<String, String>, lang: &str) -> (String, bool) {
    match m.get(lang) {
        Some(t) => (t.clone(), false),
        None => m.get("fr").map_or((String::new(), false), |t| (t.clone(), lang != "fr")),
    }
}

/// Provenance of every traced value of a platform (`dbs:ground:t-90m`), in file order.
#[tauri::command(async)]
pub fn platform_sources(sim: tauri::State<'_, crate::sim::Sim>, key: String) -> Result<Vec<SourceRow>, String> {
    let base = sim.base().ok_or("engine not running")?;
    Ok(source_rows(&base, &key))
}

/// Provenance of every traced value of an object of the base (platform, sensor, weapon, comm),
/// in file order (lot ML1.3; any object since lot D1).
pub fn source_rows(base: &Base, key: &str) -> Vec<SourceRow> {
    let lang = crate::ui::lang().code();
    let name_of = |k: &str| -> String {
        let n = base.platforms.iter().find(|p| p.key == k).map(|p| p.name.clone())
            .or_else(|| base.weapons.iter().find(|w| w.key == k).map(|w| w.name.clone()))
            .or_else(|| base.sensors.iter().find(|x| x.key == k).map(|x| x.name.clone()))
            .unwrap_or_else(|| k.to_string());
        tx(&n)
    };
    let Some(rows) = base.texts.fields.get(key) else { return Vec::new() };
    rows.iter().map(|f| {
        let last = f.field.rsplit('.').next().unwrap_or(&f.field);
        let last = last.split('[').next().unwrap_or(last);
        let k = format!("fld.{last}");
        let label = crate::ui::t(&k, &[]);
        let label = if label == k { f.field.clone() } else if f.field.contains('.') || f.field.contains('[') { format!("{label} ({})", f.field) } else { label };
        let (title, publisher) = base.texts.sources.get(&f.source).map_or((String::new(), String::new()), |(t, p, _)| (t.clone(), p.clone()));
        let (note, n_fr) = in_lang(&f.note, lang);
        let (why, w_fr) = in_lang(&f.why, lang);
        SourceRow { field: f.field.clone(), label, class: f.class, value: f.value.clone(), source: f.source.clone(), title, publisher,
            reference: f.reference.clone(), model: f.model.clone(), like: if f.like.is_empty() { String::new() } else { name_of(&f.like) },
            note, why, french: n_fr || w_fr }
    }).collect()
}

/// Opens a source of the registry (by identifier) in the default browser: only addresses of the
/// compiled base are opened.
#[tauri::command]
pub fn open_reference(sim: tauri::State<'_, crate::sim::Sim>, id: String) -> Result<(), String> {
    let base = sim.base().ok_or("engine not running")?;
    let url = base.texts.sources.get(&id).map(|s| s.2.clone()).ok_or_else(|| format!("unknown source {id}"))?;
    if !(url.starts_with("https://") || url.starts_with("http://")) || url.chars().any(|c| c.is_whitespace() || c == '"' || c == '\\' || c.is_control()) {
        return Err(format!("not a web address: {url}"));
    }
    crate::images::launch(&url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenario_texts_are_read_by_language() {
        let t = parse_scenario_texts("[en]\n\"Bataillon près de Suwałki\" = \"Battalion near Suwałki\"\n").unwrap();
        assert_eq!(t["Bataillon près de Suwałki"]["en"], "Battalion near Suwałki");
        assert!(parse_scenario_texts("[en]\nx = 1\n").is_err());
    }

    /// Display texts of a scenario file: values of the keys that name or describe something.
    fn display_texts(text: &str) -> std::collections::BTreeSet<String> {
        fn walk(v: &toml::Value, key: &str, out: &mut std::collections::BTreeSet<String>) {
            match v {
                toml::Value::Table(t) => for (k, x) in t { walk(x, k, out) },
                toml::Value::Array(a) => for x in a { walk(x, key, out) },
                toml::Value::String(s) if ["name", "description", "message", "cp", "post", "lead"].contains(&key) => { out.insert(s.clone()); }
                _ => {}
            }
        }
        let mut out = std::collections::BTreeSet::new();
        walk(&toml::Value::Table(text.parse().unwrap()), "", &mut out);
        out
    }

    #[test]
    fn every_built_in_scenario_has_its_english_texts() {
        let ids: Vec<&str> = crate::sim::BUILTIN.iter().map(|(k, _)| *k).collect();
        let tr: Vec<&str> = crate::sim::BUILTIN_TEXTS.iter().map(|(k, _)| *k).collect();
        assert_eq!(ids, tr);
        for ((id, scenario), (_, texts)) in crate::sim::BUILTIN.iter().zip(crate::sim::BUILTIN_TEXTS.iter()) {
            let t = parse_scenario_texts(texts).unwrap_or_else(|e| panic!("{id}: {e}"));
            let shown = display_texts(scenario);
            for k in t.keys() { assert!(shown.contains(k), "{id}: translated text not in the scenario (stale?): {k}"); }
            let title = toml::from_str::<toml::Table>(scenario).unwrap()["scenario"]["name"].as_str().unwrap().to_string();
            assert!(t.get(&title).is_some_and(|m| m.contains_key("en")), "{id}: no English title");
        }
    }

    #[test]
    fn base_names_follow_the_language() {
        let base = storm_data::Base::from_bytes(crate::sim::BASE_OSINT).expect("built-in base");
        install_base(&base);
        let fr = "Mitrailleuse moyenne de 7,62 mm (modèle non publié)";
        assert_eq!(lookup(&BASE_NAMES, fr, "en").as_deref(), Some("Average 7.62 mm machine gun (model not published)"));
        assert_eq!(lookup(&BASE_NAMES, fr, "fr").as_deref(), Some(fr));
        assert_eq!(lookup(&BASE_NAMES, "T-90M Proryv", "en"), None);
        // Notes and justifications in both languages (lot ML1.6).
        let f = base.texts.fields["dbs:ground:2s19m2"].iter().find(|f| f.field == "in_service").unwrap();
        assert_eq!(f.note["fr"], "2S19 en 1989 ; 2S19M2 produit depuis 2013");
        assert_eq!(f.note["en"], "2S19 in 1989; 2S19M2 produced since 2013");
    }
}
