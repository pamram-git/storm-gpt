//! Names of the base in a language (lot ML1.3; shared since lot P18.1): each object's reference
//! name with its translations, compiled from `storm-dbs/i18n/`. STORM keeps one table for the
//! running base; STORM Editor builds its own to show the catalogue in English.

use std::collections::BTreeMap;
use storm_data::Base;

/// Reference name → language → name.
pub type Table = BTreeMap<String, BTreeMap<String, String>>;

/// The table of base names: each object's reference name with its translations.
pub fn base_table(base: &Base) -> Table {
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
    t
}

/// A reference name in a language, as it is when the table has no translation.
pub fn lookup(t: &Table, s: &str, lang: &str) -> String {
    t.get(s).and_then(|m| m.get(lang)).cloned().unwrap_or_else(|| s.to_string())
}
