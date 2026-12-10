//! Translations of storm-dbs (lot ML1.2): names and notes in `i18n/<lang>/`, and the provenance
//! of every traced value, compiled into the display texts of the base (format 22).
//!
//! Layout of the repository:
//! - `i18n/<lang>/<domain>.toml` (`platforms`, `weapons`, `munitions`, `sensors`, `comms`,
//!   `engines`, `orbats`, `sites`): one table per object under its full key, with `name` and an
//!   optional `short_name`. Loadouts and store groups of a platform take the key of the platform
//!   followed by `#loadout:<key>` or `#group:<key>`.
//! - `i18n/<lang>/notes.toml`: translations of the notes and justifications, one table per
//!   object, then one per value path, with `note` and `why`, each with the fingerprint of the
//!   French text it translates (`note_fr`, `why_fr`). A French text changed since makes the
//!   translation stale: it is reported and not compiled.
//!
//! The French texts of the data files stay the reference (repository rule); `i18n/fr/` holds the
//! French names only when they differ from the reference name, or for completeness.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use storm_data::{FieldText, Texts};
use toml::{Table, Value};

/// Languages of the interface, in order of fallback after the chosen one.
pub const LANGS: [&str; 5] = ["en", "fr", "de", "it", "es"];

/// Object folders and their key namespace in the compiled base.
pub const FOLDERS: [(&str, &str); 14] = [
    ("platforms/air", "aircraft"), ("platforms/surface", "surface"), ("platforms/subsurface", "subsurface"),
    ("platforms/ground", "ground"), ("platforms/facility", "facility"), ("platforms/space", "satellite"), ("engines", "engine"),
    ("sensors", "sensor"), ("comms", "comm"), ("weapons", "weapon"), ("munitions", "munition"), ("orbats", "formation"), ("sites", "site"),
    ("countries", "country"),
];

/// Short fingerprint of a French text (FNV-1a 64 bits, hexadecimal), kept beside a translation.
pub fn fingerprint(s: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.trim().bytes() { h ^= u64::from(b); h = h.wrapping_mul(0x0000_0100_0000_01b3); }
    format!("{h:016x}")
}

/// One object of the repository: full key and table.
pub struct Object { pub key: String, pub table: Table }

/// Every object of the repository, in folder then file order.
pub fn objects(root: &Path) -> Result<Vec<Object>, String> {
    let mut out = Vec::new();
    for (folder, ns) in FOLDERS {
        let Ok(rd) = std::fs::read_dir(root.join(folder)) else { continue };
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        paths.sort();
        for p in paths {
            let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            let table: Table = text.parse().map_err(|e| format!("{}: {e}", p.display()))?;
            let k = table.get("key").and_then(Value::as_str).unwrap_or_default().to_string();
            out.push(Object { key: format!("dbs:{ns}:{k}"), table });
        }
    }
    Ok(out)
}

/// Named sub-objects of an object (loadouts, store groups) with their reference name.
pub fn sub_names(o: &Object) -> Vec<(String, String)> {
    let mut v = Vec::new();
    for (block, tag) in [("loadout", "loadout"), ("store_group", "group")] {
        for t in o.table.get(block).and_then(Value::as_array).into_iter().flatten() {
            let (Some(k), Some(n)) = (t.get("key").and_then(Value::as_str), t.get("name").and_then(Value::as_str)) else { continue };
            v.push((format!("{}#{tag}:{k}", o.key), n.to_string()));
        }
    }
    v
}

fn is_traced(t: &Table) -> bool { t.get("class").and_then(Value::as_str).is_some_and(|c| matches!(c, "P" | "C" | "E" | "I")) }

/// Traced values of a table with their paths, in file order. Arrays of tables are indexed by the
/// key of the element when it has one (`store[dbs:munition:mk-82].count`), else by position.
pub fn traced<'a>(t: &'a Table, prefix: &str, out: &mut Vec<(String, &'a Table)>) {
    for (k, v) in t {
        let path = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
        match v {
            Value::Table(sub) if is_traced(sub) => out.push((path, sub)),
            Value::Table(sub) if k != "description" && k != "image" => traced(sub, &path, out),
            Value::Array(a) => for (i, e) in a.iter().enumerate() {
                if let Value::Table(sub) = e {
                    let id = sub.get("key").and_then(Value::as_str).map_or_else(|| i.to_string(), str::to_string);
                    if is_traced(sub) { out.push((format!("{path}[{id}]"), sub)); } else { traced(sub, &format!("{path}[{id}]"), out); }
                }
            },
            _ => {}
        }
    }
}

/// Notes outside the traced values (request of P of 03/12/2026, "everything in English"): every
/// table of the object that is not a traced value and carries a `note` (equipment links, stores,
/// loadouts, named hulls, air wings, orbital elements), with the path syntax of `traced`; the
/// note of the object itself has the path `#`.
pub fn noted<'a>(t: &'a Table, prefix: &str, out: &mut Vec<(String, &'a Table)>) {
    if prefix.is_empty() && t.get("note").is_some_and(Value::is_str) { out.push(("#".into(), t)); }
    for (k, v) in t {
        let path = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
        match v {
            Value::Table(sub) if is_traced(sub) || k == "description" || k == "image" => {}
            Value::Table(sub) => {
                if sub.get("note").is_some_and(Value::is_str) { out.push((path.clone(), sub)); }
                noted(sub, &path, out);
            }
            Value::Array(a) => for (i, e) in a.iter().enumerate() {
                if let Value::Table(sub) = e && !is_traced(sub) {
                    let id = sub.get("key").and_then(Value::as_str).map_or_else(|| i.to_string(), str::to_string);
                    let p = format!("{path}[{id}]");
                    if sub.get("note").is_some_and(Value::is_str) { out.push((p.clone(), sub)); }
                    noted(sub, &p, out);
                }
            },
            _ => {}
        }
    }
}

fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Integer(i) => i.to_string(),
        Value::Float(f) => { let s = format!("{f}"); if s.contains('e') { format!("{f:e}") } else { s } }
        Value::Boolean(b) => b.to_string(),
        Value::Array(a) => a.iter().map(text).collect::<Vec<_>>().join(", "),
        _ => String::new(),
    }
}

fn str_of<'a>(t: &'a Table, k: &str) -> &'a str { t.get(k).and_then(Value::as_str).unwrap_or("") }

/// Translations read from `i18n/`.
#[derive(Default)]
pub struct Read {
    /// Full key → language → (name, short name).
    pub names: BTreeMap<String, BTreeMap<String, (String, String)>>,
    /// Full key → path → language → (note, note fingerprint, why, why fingerprint).
    pub notes: BTreeMap<String, BTreeMap<String, BTreeMap<String, [String; 4]>>>,
    pub errors: Vec<String>,
}

/// Reads `i18n/<lang>/*.toml`.
pub fn read(root: &Path) -> Read {
    let mut r = Read::default();
    for lang in LANGS {
        let dir = root.join("i18n").join(lang);
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        paths.sort();
        for p in paths {
            let name = format!("i18n/{lang}/{}", p.file_name().unwrap_or_default().to_string_lossy());
            let t: Table = match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|s| s.parse().map_err(|e: toml::de::Error| e.to_string())) {
                Ok(t) => t,
                Err(e) => { r.errors.push(format!("{name}: {e}")); continue }
            };
            let notes = p.file_stem().is_some_and(|s| s == "notes");
            for (key, v) in t {
                let Value::Table(o) = v else { r.errors.push(format!("{name}: {key} is not a table")); continue };
                if notes {
                    for (path, f) in o {
                        let Value::Table(f) = f else { r.errors.push(format!("{name}: {key} {path} is not a table")); continue };
                        let e = [str_of(&f, "note"), str_of(&f, "note_fr"), str_of(&f, "why"), str_of(&f, "why_fr")].map(str::to_string);
                        if e[0].is_empty() && e[2].is_empty() { r.errors.push(format!("{name}: {key} {path} has neither note nor why")); }
                        if (!e[0].is_empty() && e[1].is_empty()) || (!e[2].is_empty() && e[3].is_empty()) {
                            r.errors.push(format!("{name}: {key} {path}: a translation without the fingerprint of its French text (note_fr, why_fr)"));
                        }
                        r.notes.entry(key.clone()).or_default().entry(path).or_default().insert(lang.to_string(), e);
                    }
                } else {
                    let n = str_of(&o, "name").to_string();
                    if n.is_empty() { r.errors.push(format!("{name}: {key} has no name")); }
                    for k in o.keys() { if k != "name" && k != "short_name" { r.errors.push(format!("{name}: {key}: unknown field {k}")); } }
                    if r.names.entry(key.clone()).or_default().insert(lang.to_string(), (n, str_of(&o, "short_name").to_string())).is_some() {
                        r.errors.push(format!("{name}: {key} translated twice in {lang}"));
                    }
                }
            }
        }
    }
    r
}

/// Heuristic: a reference name that reads as French (accents, French words), so that it needs an
/// English translation.
pub fn looks_french(s: &str) -> bool {
    const WORDS: [&str; 21] = ["de", "du", "des", "la", "le", "les", "et", "avec", "pour", "sans", "modèle", "publié", "moyen", "moyenne",
        "générique", "compagnie", "bataillon", "lanceur", "obusier", "canon", "char"];
    s.chars().any(|c| "éèêàçùôîâœ".contains(c))
        || s.split(|c: char| !c.is_alphanumeric() && c != 'é').any(|w| WORDS.contains(&w.to_lowercase().as_str()))
}

/// Report of the translations: errors refuse the repository, the rest is information.
#[derive(Default)]
pub struct Report {
    pub errors: Vec<String>,
    /// Names: objects with a French-looking reference name, and those translated, by language.
    pub names_needed: usize,
    pub names_done: BTreeMap<String, usize>,
    /// French-looking names without an English translation.
    pub untranslated: Vec<String>,
    /// Notes and justifications in French, translated and up to date by language, and stale ones.
    pub notes_total: usize,
    pub notes_done: BTreeMap<String, usize>,
    pub stale: Vec<String>,
}

/// Checks `i18n/` against the objects: unknown keys and paths, French-looking names without an
/// English translation, stale note translations, translation rates.
pub fn check(root: &Path, objects: &[Object]) -> Report {
    let r = read(root);
    let mut rep = Report { errors: r.errors.clone(), ..Report::default() };
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    let mut fields: BTreeMap<String, BTreeMap<String, (String, String)>> = BTreeMap::new();
    for o in objects {
        names.insert(o.key.clone(), str_of(&o.table, "name").to_string());
        for (k, n) in sub_names(o) { names.insert(k, n); }
        let mut tr = Vec::new();
        traced(&o.table, "", &mut tr);
        noted(&o.table, "", &mut tr);
        let f = fields.entry(o.key.clone()).or_default();
        for (p, t) in tr {
            let (note, why) = (str_of(t, "note").to_string(), str_of(t, "why").to_string());
            f.insert(p, (note, why));
        }
    }
    // Count after deduplication: two entries of the same weapon share one translation path.
    rep.notes_total = fields.values().flat_map(|m| m.values())
        .map(|(n, w)| usize::from(!n.is_empty()) + usize::from(!w.is_empty())).sum();
    for (k, langs) in &r.names {
        if !names.contains_key(k) { rep.errors.push(format!("i18n: unknown key {k} ({})", langs.keys().cloned().collect::<Vec<_>>().join(", "))); }
    }
    for (k, langs) in &r.names {
        if langs.contains_key("en") && !langs.contains_key("fr") {
            rep.errors.push(format!("i18n: {k} has an English name but no French one (the French interface would fall back to English)"));
        }
    }
    for (k, n) in &names {
        let fr = looks_french(n);
        if fr { rep.names_needed += 1; }
        let langs = r.names.get(k);
        for l in LANGS { if fr && langs.is_some_and(|m| m.contains_key(l)) { *rep.names_done.entry(l.to_string()).or_default() += 1; } }
        if fr && !langs.is_some_and(|m| m.contains_key("en")) { rep.untranslated.push(format!("{k} « {n} »")); }
    }
    for (k, paths) in &r.notes {
        let Some(f) = fields.get(k) else { rep.errors.push(format!("i18n notes: unknown key {k}")); continue };
        for (p, langs) in paths {
            let Some((note, why)) = f.get(p) else { rep.errors.push(format!("i18n notes: {k}: unknown value {p}")); continue };
            for (l, e) in langs {
                for (tr, from, fr, what) in [(&e[0], &e[1], note, "note"), (&e[2], &e[3], why, "why")] {
                    if tr.is_empty() { continue }
                    if fr.is_empty() { rep.errors.push(format!("i18n notes: {k} {p}: {what} translated in {l} but empty in French")); continue }
                    if *from != fingerprint(fr) { rep.stale.push(format!("{l} {k} {p} ({what})")); } else { *rep.notes_done.entry(l.clone()).or_default() += 1; }
                }
            }
        }
    }
    rep
}

/// Display texts of the base: names from `i18n/`, provenance of the traced values with the up to
/// date note translations, and the registry entries they cite.
pub fn texts(root: &Path) -> Result<Texts, String> {
    let objects = objects(root)?;
    let r = read(root);
    if let Some(e) = r.errors.first() { return Err(e.clone()); }
    let mut out = Texts { names: r.names.clone(), ..Texts::default() };
    let mut cited = BTreeSet::new();
    for o in &objects {
        // Lot P16.7: named hulls of the ship classes, in file order.
        let hulls: Vec<storm_data::Hull> = o.table.get("ship").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table).map(|h| storm_data::Hull {
            name: str_of(h, "name").to_string(), pennant: str_of(h, "pennant").to_string(),
            commissioned: h.get("commissioned").and_then(Value::as_integer).and_then(|y| u16::try_from(y).ok()).unwrap_or(0),
            status: str_of(h, "status").to_string(),
        }).collect();
        for h in o.table.get("ship").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table) {
            let s = str_of(h, "source");
            if !s.is_empty() { cited.insert(s.to_string()); }
        }
        if !hulls.is_empty() { out.hulls.insert(o.key.clone(), hulls); }
        let mut tr = Vec::new();
        traced(&o.table, "", &mut tr);
        let tl = r.notes.get(&o.key);
        let mut rows = Vec::new();
        for (path, t) in tr {
            let class = str_of(t, "class").chars().next().unwrap_or('I');
            let value = t.get("value").map(|v| {
                let x = text(v);
                match str_of(t, "unit") { "" | "1" | "year" | "persons" => x, "m2" => format!("{x} m²"), "m3" => format!("{x} m³"), "m/s2" => format!("{x} m/s²"), u => format!("{x} {u}") }
            }).unwrap_or_default();
            let source = str_of(t, "source").to_string();
            if !source.is_empty() { cited.insert(source.clone()); }
            let mut f = FieldText { field: path.clone(), class, value, source, reference: str_of(t, "ref").to_string(),
                model: str_of(t, "model").to_string(), like: str_of(t, "like").to_string(), ..FieldText::default() };
            if let Some(i) = t.get("inputs").and_then(Value::as_array) {
                let inputs = i.iter().map(text).collect::<Vec<_>>().join(", ");
                if !inputs.is_empty() { f.model = format!("{} ({inputs})", f.model); }
            }
            for (fld, map, idx) in [("note", &mut f.note, 0usize), ("why", &mut f.why, 2usize)] {
                let fr = str_of(t, fld);
                if fr.is_empty() { continue }
                map.insert("fr".into(), fr.to_string());
                if let Some(langs) = tl.and_then(|m| m.get(&path)) {
                    for (l, e) in langs { if !e[idx].is_empty() && e[idx + 1] == fingerprint(fr) { map.insert(l.clone(), e[idx].clone()); } }
                }
            }
            rows.push(f);
        }
        if !rows.is_empty() { out.fields.insert(o.key.clone(), rows); }
    }
    if let Ok(reg) = std::fs::read_to_string(root.join("sources/registre.toml")).map_err(|e| e.to_string()).and_then(|s| s.parse::<Table>().map_err(|e| e.to_string())) {
        for s in reg.get("source").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table) {
            let id = str_of(s, "id");
            if cited.contains(id) { out.sources.insert(id.into(), (str_of(s, "title").into(), str_of(s, "publisher").into(), str_of(s, "url").into())); }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_of_traced_values() {
        let t: Table = r#"
key = "x"
[length]
value = 7.15
unit = "m"
class = "P"
source = "s"
[signature.rcs_front]
value = 3.0
unit = "m2"
class = "C"
model = "rcs"
[[store]]
key = "dbs:munition:mk-82"
[store.count]
value = 4
unit = "1"
class = "P"
source = "s"
"#.parse().unwrap();
        let mut v = Vec::new();
        traced(&t, "", &mut v);
        let p: Vec<&str> = v.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(p, ["length", "signature.rcs_front", "store[dbs:munition:mk-82].count"]);
    }

    #[test]
    fn note_translations_follow_their_french_text() {
        let root = std::env::temp_dir().join(format!("storm-i18n-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("weapons")).unwrap();
        std::fs::create_dir_all(root.join("i18n/en")).unwrap();
        std::fs::write(root.join("weapons/x.toml"), "key = \"x\"\nname = \"Canon de 30 mm\"\n[rate]\nvalue = 10.0\nunit = \"1\"\nclass = \"P\"\nsource = \"s\"\nnote = \"cadence élevée\"\n").unwrap();
        let notes = |fp: &str| format!("[\"dbs:weapon:x\"]\nrate = {{ note = \"high rate\", note_fr = \"{fp}\" }}\n");
        std::fs::write(root.join("i18n/en/notes.toml"), notes(&fingerprint("cadence élevée"))).unwrap();
        let o = objects(&root).unwrap();
        let r = check(&root, &o);
        assert!(r.errors.is_empty(), "{:?}", r.errors);
        assert_eq!((r.notes_total, r.notes_done.get("en").copied(), r.stale.len()), (1, Some(1), 0));
        assert_eq!(texts(&root).unwrap().fields["dbs:weapon:x"][0].note["en"], "high rate");
        // The French note changed since: the translation is stale and left out of the base.
        std::fs::write(root.join("i18n/en/notes.toml"), notes("0000000000000000")).unwrap();
        let r = check(&root, &o);
        assert_eq!((r.notes_done.get("en").copied(), r.stale.len()), (None, 1));
        assert!(!texts(&root).unwrap().fields["dbs:weapon:x"][0].note.contains_key("en"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn french_names_are_spotted() {
        assert!(looks_french("Mitrailleuse moyenne de 7,62 mm (modèle non publié)"));
        assert!(looks_french("Compagnie de chars T-72B3"));
        assert!(!looks_french("T-90M"));
        assert!(!looks_french("AN/ARC-210"));
        assert_eq!(fingerprint(" abc "), fingerprint("abc"));
    }
}
