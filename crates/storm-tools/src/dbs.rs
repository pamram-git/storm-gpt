//! Checks and coverage report of the open-source equipment repository `storm-dbs` (lot P10.1).
//!
//! The repository holds one TOML file per object. Every quantity is a table carrying its class:
//! P (public: value, unit, source), C (computed: value, unit, model, inputs), E (estimate by
//! analogy: value, unit, like, why) or I (unknown: no value). This module checks the files
//! (keys, taxonomy, sources, classes, units) and counts the classes; it never reads any other
//! base.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use toml::{Table, Value};

/// Object folders and the key namespace of the objects they hold.
const FOLDERS: [(&str, &str); 14] = [
    ("platforms/air", "aircraft"), ("platforms/surface", "surface"), ("platforms/subsurface", "subsurface"),
    ("platforms/ground", "ground"), ("platforms/facility", "facility"), ("platforms/space", "satellite"), ("engines", "engine"), ("sensors", "sensor"),
    ("comms", "comm"), ("weapons", "weapon"), ("munitions", "munition"), ("orbats", "orbat"), ("sites", "site"),
    // Navies (registry 26.79): key = ISO 3166 code in lower case, damage-control quality.
    ("countries", "country"),
];
/// Taxonomy domain expected for each platform folder.
const DOMAINS: [(&str, &str); 6] = [
    ("platforms/air", "air"), ("platforms/surface", "surface"), ("platforms/subsurface", "subsurface"),
    ("platforms/ground", "ground"), ("platforms/facility", "facility"), ("platforms/space", "space"),
];
/// Folders outside the P + C threshold rule (95 % since 02/12/2026, 97 % before) (decision of P, 27/11/2026: space, lot P11): counted
/// apart in the coverage report.
pub const OUTSIDE_RULE: [&str; 1] = ["platforms/space"];
/// SI units (and SI-derived compounds) accepted for a quantity.
const UNITS: [&str; 23] = ["m", "m2", "m3", "kg", "s", "m/s", "m/s2", "rad", "rad/s", "N", "W", "J", "Hz", "K", "Pa",
    "kg/s", "kg/m", "kg/(N.s)", "dB", "dBsm", "1", "persons", "year"];
/// Kinds of a site (reserved format, `sites/`): the facility words of `taxonomy.toml`.
const SITE_KINDS: [&str; 4] = ["air-base", "naval-base", "port", "garrison"];
/// Control links a drone platform may declare (`control_link`, read by `compile.rs`).
const CONTROL_LINKS: [&str; 2] = ["radio", "fiber"];
const SOURCE_KINDS: [&str; 5] = ["official", "manufacturer", "publication", "encyclopedia", "press"];

/// Result of a check: errors (the repository is refused) and class counts.
#[derive(Default)]
pub struct Check {
    pub errors: Vec<String>,
    /// Coverage warnings: the repository is valid, but a value the engine needs is missing.
    pub warnings: Vec<String>,
    pub objects: usize,
    /// Class counts by folder: P, C, E, I.
    pub classes: BTreeMap<String, [usize; 4]>,
    /// Class counts of the platforms by taxonomy category (lot P10.9).
    pub categories: BTreeMap<String, [usize; 4]>,
    /// Platforms with a general information text, and all platforms, by folder (lot ML2).
    pub described: BTreeMap<String, [usize; 2]>,
    /// Translations of `i18n/` (lot ML1.2).
    pub translations: crate::i18n::Report,
}

fn is_key(s: &str) -> bool {
    !s.is_empty() && s.len() <= 48 && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !s.starts_with('-') && !s.ends_with('-')
}

fn read(path: &Path, errors: &mut Vec<String>) -> Option<Table> {
    match std::fs::read_to_string(path) {
        Ok(t) => match t.parse::<Table>() {
            Ok(v) => Some(v),
            Err(e) => { errors.push(format!("{}: invalid TOML: {e}", path.display())); None }
        },
        Err(e) => { errors.push(format!("{}: {e}", path.display())); None }
    }
}

/// Taxonomy codes with their domain (the root ancestor).
fn taxonomy(root: &Path, errors: &mut Vec<String>) -> BTreeMap<String, String> {
    let mut parent = BTreeMap::new();
    if let Some(t) = read(&root.join("taxonomy.toml"), errors) {
        for c in t.get("category").and_then(Value::as_array).into_iter().flatten() {
            let code = c.get("code").and_then(Value::as_str).unwrap_or_default().to_string();
            if !is_key(&code) { errors.push(format!("taxonomy: bad code {code:?}")); continue; }
            for f in ["fr", "en"] {
                if c.get(f).and_then(Value::as_str).is_none() { errors.push(format!("taxonomy: {code} has no {f} label")); }
            }
            let p = c.get("parent").and_then(Value::as_str).map(str::to_string);
            if parent.insert(code.clone(), p).is_some() { errors.push(format!("taxonomy: duplicate code {code}")); }
        }
    }
    let mut out = BTreeMap::new();
    for code in parent.keys() {
        let mut c = code.clone();
        let mut guard = 0;
        while let Some(Some(p)) = parent.get(&c) {
            if !parent.contains_key(p) { errors.push(format!("taxonomy: {c} has unknown parent {p}")); break; }
            c = p.clone();
            guard += 1;
            if guard > 16 { errors.push(format!("taxonomy: cycle at {code}")); break; }
        }
        out.insert(code.clone(), c);
    }
    out
}

/// Source identifiers of the register.
fn sources(root: &Path, errors: &mut Vec<String>) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    if let Some(t) = read(&root.join("sources/registre.toml"), errors) {
        for s in t.get("source").and_then(Value::as_array).into_iter().flatten() {
            let id = s.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
            if !is_key(&id) { errors.push(format!("sources: bad id {id:?}")); continue; }
            for f in ["title", "publisher", "url", "consulted"] {
                if s.get(f).and_then(Value::as_str).is_none() { errors.push(format!("sources: {id} has no {f}")); }
            }
            let kind = s.get("kind").and_then(Value::as_str).unwrap_or_default();
            if !SOURCE_KINDS.contains(&kind) { errors.push(format!("sources: {id} has kind {kind:?}, expected one of {SOURCE_KINDS:?}")); }
            let date = s.get("consulted").and_then(Value::as_str).unwrap_or_default();
            let ok = date.len() == 10 && date.as_bytes()[4] == b'-' && date.as_bytes()[7] == b'-'
                && date.bytes().enumerate().all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit());
            if !ok { errors.push(format!("sources: {id} consulted date {date:?} is not YYYY-MM-DD")); }
            if !ids.insert(id.clone()) { errors.push(format!("sources: duplicate id {id}")); }
        }
    }
    ids
}

/// Walk a table: every sub-table with a `class` is a traced quantity.
fn walk(t: &Table, at: &str, ctx: &mut Ctx, counts: &mut [usize; 4]) {
    for (k, v) in t {
        let here = format!("{at}.{k}");
        match v {
            Value::Table(sub) if sub.contains_key("class") => traced(sub, &here, ctx, counts),
            Value::Table(sub) => walk(sub, &here, ctx, counts),
            Value::Array(items) => for (i, x) in items.iter().enumerate() {
                if let Value::Table(sub) = x {
                    let h = format!("{here}[{i}]");
                    if sub.contains_key("class") { traced(sub, &h, ctx, counts) } else { walk(sub, &h, ctx, counts) }
                }
            },
            _ => {}
        }
    }
}

struct Ctx<'a> { sources: &'a BTreeSet<String>, keys: &'a BTreeSet<String>, errors: Vec<String>, likes: Vec<(String, String)> }

fn traced(t: &Table, at: &str, ctx: &mut Ctx, counts: &mut [usize; 4]) {
    let class = t.get("class").and_then(Value::as_str).unwrap_or_default();
    let need = |ctx: &mut Ctx, f: &str| if !t.contains_key(f) { ctx.errors.push(format!("{at}: class {class} needs `{f}`")); };
    let with_value = |ctx: &mut Ctx| {
        if !matches!(t.get("value"), Some(Value::Float(_) | Value::Integer(_) | Value::String(_) | Value::Array(_) | Value::Boolean(_))) {
            ctx.errors.push(format!("{at}: class {class} needs a `value`"));
        }
        match t.get("unit").and_then(Value::as_str) {
            Some(u) if UNITS.contains(&u) => {}
            Some(u) => ctx.errors.push(format!("{at}: unit {u:?} is not an accepted SI unit")),
            None if matches!(t.get("value"), Some(Value::String(_) | Value::Boolean(_))) => {}
            None => ctx.errors.push(format!("{at}: class {class} needs a `unit`")),
        }
    };
    match class {
        "P" => {
            counts[0] += 1;
            with_value(ctx);
            match t.get("source").and_then(Value::as_str) {
                Some(s) if ctx.sources.contains(s) => {}
                Some(s) => ctx.errors.push(format!("{at}: source {s:?} is not in sources/registre.toml")),
                None => ctx.errors.push(format!("{at}: class P needs a `source`")),
            }
        }
        "C" => {
            counts[1] += 1;
            with_value(ctx);
            need(ctx, "inputs");
            match t.get("model").and_then(Value::as_str) {
                Some(m) if crate::models::known(m) => {}
                Some(m) => ctx.errors.push(format!("{at}: model {m:?} is not a STORM model")),
                None => ctx.errors.push(format!("{at}: class C needs `model`")),
            }
        }
        "E" => {
            counts[2] += 1;
            with_value(ctx);
            need(ctx, "why");
            match t.get("like").and_then(Value::as_str) {
                Some(l) => ctx.likes.push((at.to_string(), l.to_string())),
                None => ctx.errors.push(format!("{at}: class E needs `like` (key of the comparable object)")),
            }
        }
        "I" => {
            counts[3] += 1;
            if t.contains_key("value") { ctx.errors.push(format!("{at}: class I carries no value")); }
        }
        other => ctx.errors.push(format!("{at}: class {other:?}, expected P, C, E or I")),
    }
    // Further sources of a value (`sources`, registry 26.79), all in the register.
    for s in t.get("sources").and_then(Value::as_array).into_iter().flatten() {
        match s.as_str() {
            Some(id) if ctx.sources.contains(id) => {}
            _ => ctx.errors.push(format!("{at}: source {s} is not in sources/registre.toml")),
        }
    }
    let _ = ctx.keys;
}

/// Jamming fields of a noise jammer (registry 44.1, lot P24, model ecm-v1), with their units: a
/// `radar-jammer` needs `jam_peak_power` (W), `jam_gain` (dB) and `jam_bandwidth` (Hz), a
/// `comms-jammer` or `hf-comms-jammer` needs `jam_erp` (W). A field in the wrong unit is an
/// error; a jammer lacking its fields compiles inert (no effect in simulation): a warning.
const JAM_FIELDS: [(&str, &str); 4] = [("jam_peak_power", "W"), ("jam_gain", "dB"), ("jam_bandwidth", "Hz"), ("jam_erp", "W")];

fn jammer(t: &Table, at: &str, errors: &mut Vec<String>, warnings: &mut Vec<String>) {
    for (f, unit) in JAM_FIELDS {
        if let Some(u) = t.get(f).and_then(|q| q.get("unit")).and_then(Value::as_str) && u != unit {
            errors.push(format!("{at}.{f}: unit {unit:?} expected, not {u:?}"));
        }
    }
    let need: &[&str] = match t.get("kind").and_then(Value::as_str) {
        Some("radar-jammer") => &["jam_peak_power", "jam_gain", "jam_bandwidth"],
        Some("comms-jammer" | "hf-comms-jammer") => &["jam_erp"],
        _ => return,
    };
    // A class I table carries no value: the jammer is as inert as without the field.
    let has = |f: &str| t.get(f).and_then(|q| q.get("value")).is_some_and(|v| v.is_float() || v.is_integer());
    let missing: Vec<&str> = need.iter().copied().filter(|f| !has(f)).collect();
    if !missing.is_empty() {
        warnings.push(format!("{at}: jammer without {} (ecm-v1): inert in simulation", missing.join(", ")));
    }
}

/// A navy (registry 26.79): its key is its ISO 3166 code in lower case; its damage-control quality,
/// when given, is a positive number without dimension.
fn country(t: &Table, at: &str, errors: &mut Vec<String>) {
    let key = t.get("key").and_then(Value::as_str).unwrap_or_default();
    if key.len() != 2 || !key.bytes().all(|b| b.is_ascii_lowercase()) { errors.push(format!("{at}: a country key is its ISO 3166 alpha-2 code in lower case")); }
    if let Some(dc) = t.get("damage_control").and_then(Value::as_table) {
        let v = dc.get("value").and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64)));
        if dc.get("class").and_then(Value::as_str) != Some("I") && !v.is_some_and(|v| v > 0.0) { errors.push(format!("{at}.damage_control: a positive multiplier is expected")); }
        if dc.get("unit").and_then(Value::as_str).is_some_and(|u| u != "1") { errors.push(format!("{at}.damage_control: unit \"1\" expected")); }
    }
}

/// A site of `sites/` (reserved format, not compiled): `name`, `kind` among `SITE_KINDS`,
/// `latitude` in [-90, 90] and `longitude` in [-180, 180] (plain numbers, decimal degrees), an
/// optional ISO 3166 `country` in capitals, and a `source` of the register.
fn site(t: &Table, at: &str, sources: &BTreeSet<String>, errors: &mut Vec<String>) {
    match t.get("kind").and_then(Value::as_str) {
        Some(k) if SITE_KINDS.contains(&k) => {}
        Some(k) => errors.push(format!("{at}: site kind {k:?} is not one of {}", SITE_KINDS.join(", "))),
        None => errors.push(format!("{at}: a site needs a `kind` ({})", SITE_KINDS.join(", "))),
    }
    for (field, lim) in [("latitude", 90.0), ("longitude", 180.0)] {
        match t.get(field).and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64))) {
            Some(x) if x.abs() <= lim => {}
            Some(x) => errors.push(format!("{at}: {field} {x} is outside [-{lim}, {lim}] degrees")),
            None => errors.push(format!("{at}: a site needs a numeric `{field}` in decimal degrees")),
        }
    }
    if let Some(c) = t.get("country") && !c.as_str().is_some_and(|s| s.len() == 2 && s.bytes().all(|b| b.is_ascii_uppercase())) {
        errors.push(format!("{at}: country {c} is not an ISO 3166 alpha-2 code"));
    }
    match t.get("source").and_then(Value::as_str) {
        Some(id) if sources.contains(id) => {}
        Some(id) => errors.push(format!("{at}: site source {id:?} is not in the register")),
        None => errors.push(format!("{at}: a site needs a `source` of the register")),
    }
}

/// `control_link` of a platform (simple text or traced text, as `compile.rs` reads it): `radio` or `fiber`.
fn control_link(t: &Table, at: &str, errors: &mut Vec<String>) {
    let Some(v) = t.get("control_link") else { return };
    let text = match v {
        Value::String(s) => Some(s.as_str()),
        Value::Table(q) => q.get("value").and_then(Value::as_str),
        _ => None,
    };
    match text {
        Some(k) if CONTROL_LINKS.contains(&k) => {}
        Some(k) => errors.push(format!("{at}: control_link {k:?} is not one of {}", CONTROL_LINKS.join(", "))),
        None => errors.push(format!("{at}: control_link must be a text ({})", CONTROL_LINKS.join(", "))),
    }
}

/// Check the repository at `root`.
pub fn check(root: &Path) -> Check {
    let mut out = Check::default();
    let tax = taxonomy(root, &mut out.errors);
    let srcs = sources(root, &mut out.errors);
    // First pass: every object file, its key.
    let mut files: Vec<(String, String, PathBuf, Table)> = Vec::new();
    let mut keys = BTreeSet::new();
    for (folder, ns) in FOLDERS {
        let dir = root.join(folder);
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut paths: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        paths.sort();
        for p in paths {
            let Some(t) = read(&p, &mut out.errors) else { continue };
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_string();
            match t.get("key").and_then(Value::as_str) {
                Some(k) if k == stem && is_key(k) => {}
                Some(k) => out.errors.push(format!("{}: key {k:?} must equal the file name and be short lowercase with dashes", p.display())),
                None => out.errors.push(format!("{}: no `key`", p.display())),
            }
            let full = format!("dbs:{ns}:{stem}");
            if !keys.insert(full.clone()) { out.errors.push(format!("duplicate key {full}")); }
            // A formation is named `dbs:formation:<key>` in the engine and in `like` (lot P16.6).
            if ns == "orbat" { keys.insert(format!("dbs:formation:{stem}")); }
            files.push((folder.to_string(), full, p, t));
        }
    }
    // Second pass: fields and traced values.
    let mut ctx = Ctx { sources: &srcs, keys: &keys, errors: Vec::new(), likes: Vec::new() };
    for (folder, full, p, t) in &files {
        out.objects += 1;
        let at = p.strip_prefix(root).unwrap_or(p).display().to_string();
        if t.get("name").and_then(Value::as_str).is_none() { ctx.errors.push(format!("{at}: no `name`")); }
        if let Some((_, dom)) = DOMAINS.iter().find(|(f, _)| f == folder) {
            match t.get("category").and_then(Value::as_str) {
                Some(c) => match tax.get(c) {
                    Some(d) if d == dom => {}
                    Some(d) => ctx.errors.push(format!("{at}: category {c} belongs to domain {d}, not {dom}")),
                    None => ctx.errors.push(format!("{at}: category {c:?} is not in taxonomy.toml")),
                },
                None => ctx.errors.push(format!("{at}: no `category`")),
            }
            for n in t.get("nations").and_then(Value::as_array).into_iter().flatten() {
                let ok = n.as_str().is_some_and(|s| s.len() == 2 && s.bytes().all(|b| b.is_ascii_uppercase()));
                if !ok { ctx.errors.push(format!("{at}: nation {n} is not an ISO 3166 alpha-2 code")); }
            }
        }
        if folder == "countries" { country(t, &at, &mut ctx.errors); }
        if folder == "sites" { site(t, &at, ctx.sources, &mut ctx.errors); }
        if folder == "sensors" { jammer(t, &at, &mut ctx.errors, &mut out.warnings); }
        control_link(t, &at, &mut ctx.errors);
        store_groups(t, &at, &mut ctx.errors);
        loadouts(t, &at, ctx.sources, &mut ctx.errors);
        nation_limits(t, &at, &mut ctx.errors);
        image(root, t, &at, &mut ctx.errors);
        hulls(t, &at, folder, ctx.sources, &mut ctx.errors);
        if folder.starts_with("platforms/") {
            let e = out.described.entry(folder.clone()).or_insert([0; 2]);
            e[1] += 1;
            if description(t, &at, ctx.sources, ctx.keys, &mut ctx.errors) { e[0] += 1; }
        }
        let mut counts = [0usize; 4];
        walk(t, &at, &mut ctx, &mut counts);
        let e = out.classes.entry(folder.clone()).or_insert([0; 4]);
        for i in 0..4 { e[i] += counts[i]; }
        if folder.starts_with("platforms/") && let Some(c) = t.get("category").and_then(Value::as_str) {
            let e = out.categories.entry(c.to_string()).or_insert([0; 4]);
            for i in 0..4 { e[i] += counts[i]; }
        }
        let _ = full;
    }
    formations(root, &files, &mut ctx.errors);
    for (at, like) in std::mem::take(&mut ctx.likes) {
        if !keys.contains(&like) { ctx.errors.push(format!("{at}: `like` {like:?} is not a known key")); }
    }
    out.errors.extend(ctx.errors);
    match crate::i18n::objects(root) {
        Ok(objs) => {
            out.translations = crate::i18n::check(root, &objs);
            out.errors.extend(out.translations.errors.iter().cloned());
        }
        Err(e) => out.errors.push(e),
    }
    out
}

/// Formations of `orbats/` (lot P16.6): a known echelon, ISO nations, and members each with a
/// `key`, a `role` and a whole `count` of at least one (never I). A member is a platform of the
/// base or, keyed `dbs:formation:<key>`, another formation (no cycle). A platform member must be
/// in service with one of the formation's nations, when the platform lists its nations. Domains
/// are not mixed: a squadron holds aircraft only, a naval group ships and submarines only, any
/// other formation neither aircraft nor ships (the scenario lays them out differently).
fn formations(root: &Path, files: &[(String, String, PathBuf, Table)], errors: &mut Vec<String>) {
    let by_key: BTreeMap<&str, (&str, &Table)> = files.iter().map(|(f, k, _, t)| (k.as_str(), (f.as_str(), t))).collect();
    let strs = |t: &Table, k: &str| -> Vec<String> { t.get(k).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect() };
    let mut subs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (folder, full, p, t) in files {
        if folder != "orbats" { continue; }
        let at = p.strip_prefix(root).unwrap_or(p).display().to_string();
        let echelon = t.get("echelon").and_then(Value::as_str).unwrap_or_default();
        if !crate::compile::ECHELONS.iter().any(|(e, _)| *e == echelon) {
            errors.push(format!("{at}: echelon {echelon:?} is not one of {:?}", crate::compile::ECHELONS.map(|(e, _)| e)));
        }
        let nations = strs(t, "nations");
        // A generic site (lot P10.91, keys `xx-…`) belongs to no nation.
        if nations.is_empty() && echelon != "site" { errors.push(format!("{at}: no `nations`")); }
        for n in &nations {
            if n.len() != 2 || !n.bytes().all(|b| b.is_ascii_uppercase()) { errors.push(format!("{at}: nation {n:?} is not an ISO 3166 alpha-2 code")); }
        }
        let Some(members) = t.get("member").and_then(Value::as_array).filter(|a| !a.is_empty()) else {
            errors.push(format!("{at}: no `member`")); continue
        };
        let mut domains = BTreeSet::new();
        let me = full.trim_start_matches("dbs:orbat:").to_string();
        for m in members {
            let Some(m) = m.as_table() else { errors.push(format!("{at}: `member` must be an array of tables")); continue };
            let key = m.get("key").and_then(Value::as_str).unwrap_or_default();
            let at = format!("{at}: member {key:?}");
            if m.get("role").and_then(Value::as_str).is_none_or(str::is_empty) { errors.push(format!("{at}: no `role`")); }
            let c = m.get("count").and_then(Value::as_table);
            let n = c.and_then(|c| c.get("value")).and_then(Value::as_integer);
            if c.and_then(|c| c.get("class")).and_then(Value::as_str) == Some("I") || n.is_none_or(|n| n < 1) {
                errors.push(format!("{at}: `count` must be a whole number of at least 1"));
            }
            if let Some(sub) = key.strip_prefix("dbs:formation:") {
                match by_key.get(format!("dbs:orbat:{sub}").as_str()) {
                    Some((_, st)) => {
                        subs.entry(me.clone()).or_default().push(sub.to_string());
                        let e = st.get("echelon").and_then(Value::as_str).unwrap_or_default();
                        domains.insert(match e { "squadron" => "air", "naval-group" => "sea", _ => "ground" });
                        if !strs(st, "nations").iter().any(|x| nations.contains(x)) { errors.push(format!("{at}: sub-formation of another nation")); }
                    }
                    None => errors.push(format!("{at}: no formation {sub:?} in orbats/")),
                }
                continue;
            }
            match by_key.get(key) {
                Some((f, pt)) if f.starts_with("platforms/") => {
                    domains.insert(match *f { "platforms/air" => "air", "platforms/surface" | "platforms/subsurface" => "sea", _ => "ground" });
                    let pn = strs(pt, "nations");
                    if !nations.is_empty() && !pn.is_empty() && !pn.iter().any(|x| nations.contains(x)) {
                        errors.push(format!("{at}: platform not in service with {nations:?} (its nations: {pn:?})"));
                    }
                }
                Some(_) => errors.push(format!("{at}: not a platform")),
                None => errors.push(format!("{at}: not a key of the base")),
            }
        }
        let want = match echelon { "squadron" => Some("air"), "naval-group" => Some("sea"), _ => None };
        match want {
            Some(d) if domains.iter().any(|x| *x != d) => errors.push(format!("{at}: a {echelon} holds {d} members only")),
            None if domains.iter().any(|x| *x != "ground") => errors.push(format!("{at}: a {echelon} holds neither aircraft nor ships (squadron, naval-group)")),
            _ => {}
        }
    }
    // No formation may contain itself.
    for start in subs.keys() {
        let mut stack: Vec<(String, usize)> = vec![(start.clone(), 0)];
        while let Some((k, d)) = stack.pop() {
            if d > 8 { errors.push(format!("orbats/{start}.toml: sub-formations nested deeper than 8")); break; }
            for c in subs.get(&k).into_iter().flatten() {
                if c == start { errors.push(format!("orbats/{start}.toml: contains itself through its sub-formations")); stack.clear(); break; }
                stack.push((c.clone(), d + 1));
            }
        }
    }
}

/// Picture of a platform (`[image]`, lot P10.107): a file of the repository, its author, a free
/// licence (public domain, CC0, CC BY, CC BY-SA, or the Commons "Attribution" licence — any use,
/// author credited — accepted by P on 27/11/2026 — or the UK Open Government Licence "OGL", author credited, accepted by P on 04/12/2026, or the French
/// Licence Ouverte (Etalab), source credited, accepted by P on 17/12/2026; never NC or ND) and the page it comes from.
fn image(root: &Path, t: &Table, at: &str, errors: &mut Vec<String>) {
    let Some(i) = t.get("image").and_then(Value::as_table) else { return };
    let f = |k: &str| i.get(k).and_then(Value::as_str).unwrap_or_default();
    if f("file").is_empty() || !root.join(f("file")).is_file() { errors.push(format!("{at}: image file {:?} not found", f("file"))); }
    for k in ["author", "license", "page"] { if f(k).is_empty() { errors.push(format!("{at}: image needs `{k}`")); } }
    let l = f("license");
    let free = l.contains("Public domain") || l.starts_with("PD") || l.starts_with("CC0") || l.starts_with("CC BY") || l.starts_with("Attribution") || l.starts_with("OGL")
        || l.starts_with("Licence Ouverte") || l.starts_with("Licence ouverte") || l.contains("Etalab");
    // NC and ND as licence clauses ("CC BY-NC", "CC BY-ND"), not inside a name ("…National Defence").
    let restricted = ["-NC", "-ND", " NC", " ND"].iter().any(|c| l.split(['(', ')']).next().unwrap_or("").contains(c));
    if !free || restricted { errors.push(format!("{at}: image licence {l:?} is not a free licence (public domain, CC0, CC BY, CC BY-SA, Attribution, OGL, Licence Ouverte)")); }
}

/// States a named hull can have in the base year (lot P16.7).
pub const HULL_STATUS: [&str; 4] = ["active", "refit", "reserve", "trials"];

/// Named ships and submarines of a class (`[[ship]]`, lot P16.7, request of P of 01/12/2026: to
/// place a given SSBN): ships and submarines only; each with a `name` (unique in the class),
/// a `pennant` (may be empty), a year of commissioning when published, a `status` and a `source`
/// of the register; an optional `note` in French.
fn hulls(t: &Table, at: &str, folder: &str, sources: &BTreeSet<String>, errors: &mut Vec<String>) {
    let Some(list) = t.get("ship") else { return };
    if folder != "platforms/surface" && folder != "platforms/subsurface" { errors.push(format!("{at}: `ship` is for ships and submarines only")); return; }
    let Some(list) = list.as_array() else { errors.push(format!("{at}: `ship` must be an array of tables ([[ship]])")); return; };
    let mut names = BTreeSet::new();
    for h in list {
        let Some(h) = h.as_table() else { errors.push(format!("{at}: `ship` must be an array of tables ([[ship]])")); continue };
        let name = h.get("name").and_then(Value::as_str).unwrap_or_default();
        if name.trim().is_empty() { errors.push(format!("{at}: ship needs a `name`")); continue; }
        let at = format!("{at}: ship {name:?}");
        if !names.insert(name.to_string()) { errors.push(format!("{at} is listed twice")); }
        for k in h.keys() {
            if !["name", "pennant", "commissioned", "status", "source", "note"].contains(&k.as_str()) { errors.push(format!("{at}: unknown field `{k}`")); }
        }
        if h.get("pennant").is_some_and(|v| v.as_str().is_none()) { errors.push(format!("{at}: `pennant` must be a string")); }
        match h.get("commissioned") {
            None => {}
            Some(v) if v.as_integer().is_some_and(|y| (1900..=2100).contains(&y)) => {}
            Some(_) => errors.push(format!("{at}: `commissioned` must be a year")),
        }
        let s = h.get("status").and_then(Value::as_str).unwrap_or_default();
        if !HULL_STATUS.contains(&s) { errors.push(format!("{at}: status {s:?} is not one of {HULL_STATUS:?}")); }
        match h.get("source").and_then(Value::as_str) {
            Some(src) if sources.contains(src) => {}
            Some(src) => errors.push(format!("{at}: source {src:?} is not in the register")),
            None => errors.push(format!("{at}: ship needs a `source`")),
        }
    }
}

/// Longest general information text, in characters, per language (decision of P, 27/11/2026).
pub const DESCRIPTION_MAX: usize = 2000;

/// General information of a platform (`[description]`, lot ML2): sources of the register, date
/// of the text, an English and a French text of at most 2,000 characters each; internal links
/// `[[dbs:<space>:<key>]]` or `[[dbs:<space>:<key>|label]]` must name an object of the base.
/// Returns whether the platform has one.
fn description(t: &Table, at: &str, sources: &BTreeSet<String>, keys: &BTreeSet<String>, errors: &mut Vec<String>) -> bool {
    let Some(d) = t.get("description").and_then(Value::as_table) else { return false };
    let srcs: Vec<&str> = d.get("sources").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
    if srcs.is_empty() { errors.push(format!("{at}: description needs `sources`")); }
    for s in srcs { if !sources.contains(s) { errors.push(format!("{at}: description source {s:?} is not in the register")); } }
    let date = d.get("updated").and_then(Value::as_str).unwrap_or_default();
    let ok_date = date.len() == 10 && date.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
    if !ok_date { errors.push(format!("{at}: description needs `updated` (YYYY-MM-DD)")); }
    for lang in ["en", "fr"] {
        match d.get(lang).and_then(Value::as_str).map(str::trim) {
            None | Some("") => errors.push(format!("{at}: description has no `{lang}` text")),
            Some(text) => {
                let n = text.chars().count();
                if n > DESCRIPTION_MAX { errors.push(format!("{at}: description `{lang}` has {n} characters (at most {DESCRIPTION_MAX})")); }
                let mut rest = text;
                while let Some(i) = rest.find("[[") {
                    let Some(j) = rest[i..].find("]]") else { errors.push(format!("{at}: description `{lang}` has an unclosed link")); break };
                    let link = &rest[i + 2..i + j];
                    let key = link.split('|').next().unwrap_or_default();
                    if !keys.contains(key) { errors.push(format!("{at}: description `{lang}` links to {key:?}, not in the base")); }
                    rest = &rest[i + j + 2..];
                }
            }
        }
    }
    true
}

/// Published configurations (`[[loadout]]`, lot P10.107): a key, a name, items that are stores of
/// the same object with a positive whole number, and a source of the register.
fn loadouts(t: &Table, at: &str, sources: &BTreeSet<String>, errors: &mut Vec<String>) {
    let tables = |k: &str| t.get(k).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table).collect::<Vec<_>>();
    let stores: Vec<&str> = tables("store").iter().filter_map(|s| s.get("key").and_then(Value::as_str)).collect();
    let mut seen = BTreeSet::new();
    for l in tables("loadout") {
        let lk = l.get("key").and_then(Value::as_str).unwrap_or_default();
        if !is_key(lk) { errors.push(format!("{at}: loadout key {lk:?} must be short lowercase with dashes")); }
        if !seen.insert(lk.to_string()) { errors.push(format!("{at}: loadout {lk} twice")); }
        if l.get("name").and_then(Value::as_str).is_none() { errors.push(format!("{at}: loadout {lk}: no `name`")); }
        match l.get("source").and_then(Value::as_str) {
            Some(src) if sources.contains(src) => {}
            Some(src) => errors.push(format!("{at}: loadout {lk}: source {src:?} is not in the register")),
            None => errors.push(format!("{at}: loadout {lk}: no `source` (a configuration is published or left out)")),
        }
        let items: Vec<&Table> = l.get("items").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table).collect();
        if items.is_empty() { errors.push(format!("{at}: loadout {lk}: no `items`")); }
        for i in items {
            let k = i.get("store").and_then(Value::as_str).unwrap_or_default();
            if !stores.contains(&k) { errors.push(format!("{at}: loadout {lk}: {k:?} is not a store of this object")); }
            if !i.get("count").and_then(Value::as_integer).is_some_and(|c| c >= 1) { errors.push(format!("{at}: loadout {lk}: {k}: `count` must be a whole number of 1 or more")); }
        }
    }
}

/// Stores and configurations used by some nations only (`nations = ["GB"]` on a `[[store]]`, a
/// `[[weapon]]` or a `[[loadout]]`, lot P16.8): codes among the platform's nations; a
/// configuration limited to some nations only holds stores those nations use.
fn nation_limits(t: &Table, at: &str, errors: &mut Vec<String>) {
    let tables = |k: &str| t.get(k).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table).collect::<Vec<_>>();
    let own: Vec<&str> = t.get("nations").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
    let mut limited: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for block in ["store", "weapon", "loadout"] {
        for b in tables(block) {
            let Some(v) = b.get("nations") else { continue };
            let k = b.get("key").and_then(Value::as_str).unwrap_or_default();
            let list: Vec<&str> = v.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            if list.is_empty() || v.as_array().is_none_or(|a| a.len() != list.len()) { errors.push(format!("{at}: {block} {k}: `nations` must be a non-empty list of codes")); continue; }
            for n in &list { if !own.contains(n) { errors.push(format!("{at}: {block} {k}: nation {n:?} is not a nation of the platform")); } }
            if block != "loadout" { limited.insert(k.to_string(), list.iter().map(|n| n.to_string()).collect()); }
        }
    }
    for l in tables("loadout") {
        let lk = l.get("key").and_then(Value::as_str).unwrap_or_default();
        let ln: Vec<&str> = l.get("nations").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
        let users: Vec<&str> = if ln.is_empty() { own.clone() } else { ln };
        for i in l.get("items").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table) {
            let k = i.get("store").and_then(Value::as_str).unwrap_or_default();
            if let Some(ok) = limited.get(k) && let Some(n) = users.iter().find(|n| !ok.iter().any(|o| o == *n)) {
                errors.push(format!("{at}: loadout {lk}: {k} is not used by {n} (give the loadout `nations`)"));
            }
        }
    }
}

/// Shared launchers or magazines (`[[store_group]]`): a key, a published capacity, members that
/// are stores of the same object pointing back to the group, and a default member. A store of a
/// group carries no `count` of its own: the split is chosen by the scenario.
fn store_groups(t: &Table, at: &str, errors: &mut Vec<String>) {
    let tables = |k: &str| t.get(k).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table).collect::<Vec<_>>();
    let groups = tables("store_group");
    let stores = tables("store");
    for g in &groups {
        let gk = g.get("key").and_then(Value::as_str).unwrap_or_default();
        if !is_key(gk) { errors.push(format!("{at}: store_group key {gk:?} must be short lowercase with dashes")); }
        if g.get("name").and_then(Value::as_str).is_none() { errors.push(format!("{at}: store_group {gk}: no `name`")); }
        if g.get("capacity").and_then(Value::as_table).and_then(|c| c.get("value")).is_none() { errors.push(format!("{at}: store_group {gk}: no published `capacity`")); }
        let members: Vec<&str> = g.get("members").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
        if members.len() < 2 { errors.push(format!("{at}: store_group {gk}: fewer than two members")); }
        for m in &members {
            match stores.iter().find(|s| s.get("key").and_then(Value::as_str) == Some(m)) {
                Some(s) if s.get("group").and_then(Value::as_str) == Some(gk) => {}
                Some(_) => errors.push(format!("{at}: store {m} is a member of {gk} but has no `group = \"{gk}\"`")),
                None => errors.push(format!("{at}: store_group {gk}: member {m} is not a store of this object")),
            }
        }
        match g.get("default").and_then(Value::as_str) {
            Some(d) if members.contains(&d) => {}
            _ => errors.push(format!("{at}: store_group {gk}: `default` must be one of its members")),
        }
    }
    for s in &stores {
        let Some(gk) = s.get("group").and_then(Value::as_str) else { continue };
        let sk = s.get("key").and_then(Value::as_str).unwrap_or_default();
        if !groups.iter().any(|g| g.get("key").and_then(Value::as_str) == Some(gk)) { errors.push(format!("{at}: store {sk}: unknown group {gk:?}")); }
        if s.get("count").is_some() { errors.push(format!("{at}: store {sk} belongs to group {gk} and carries no `count`")); }
    }
}

/// Coverage report in French (Markdown).
pub fn report(c: &Check) -> String {
    let mut o = String::from("# Couverture de la base DBS reconstruite\n\nClasses : P public, C calculé, E estimation, I inconnu. Seuil d'acceptation : P + C ≥ 95 % (abaissé de 97 % par P le 02/12/2026, à remonter plus tard).\n\n");
    o += &format!("{} objets.\n\n| Dossier | P | C | E | I | P + C |\n|---|---|---|---|---|---|\n", c.objects);
    let mut tot = [0usize; 4];
    let pct = |x: &[usize; 4]| { let n: usize = x.iter().sum(); if n == 0 { "—".to_string() } else { format!("{:.1} %", 100.0 * (x[0] + x[1]) as f64 / n as f64) } };
    for (f, x) in c.classes.iter().filter(|(f, _)| !OUTSIDE_RULE.contains(&f.as_str())) {
        o += &format!("| {f} | {} | {} | {} | {} | {} |\n", x[0], x[1], x[2], x[3], pct(x));
        for i in 0..4 { tot[i] += x[i]; }
    }
    o += &format!("| **Total** | {} | {} | {} | {} | **{}** |\n", tot[0], tot[1], tot[2], tot[3], pct(&tot));
    for (f, x) in c.classes.iter().filter(|(f, _)| OUTSIDE_RULE.contains(&f.as_str())) {
        o += &format!("| {f} (hors règle du seuil P + C) | {} | {} | {} | {} | {} |\n", x[0], x[1], x[2], x[3], pct(x));
    }
    if !c.categories.is_empty() {
        o += "\n## Plateformes par catégorie\n\n| Catégorie | P | C | E | I | P + C |\n|---|---|---|---|---|---|\n";
        for (k, x) in &c.categories { o += &format!("| {k} | {} | {} | {} | {} | {} |\n", x[0], x[1], x[2], x[3], pct(x)); }
    }
    if !c.described.is_empty() {
        // Two numbers per row only: the coverage table above is read by other tools.
        o += "\n## Informations générales (descriptions, lot ML2)\n\n| Dossier | Décrites / plateformes |\n|---|---|\n";
        let (mut d, mut n) = (0, 0);
        for (f, x) in &c.described { o += &format!("| {f} | {} / {} |\n", x[0], x[1]); d += x[0]; n += x[1]; }
        o += &format!("| **Total** | **{d} / {n}** |\n");
    }
    let t = &c.translations;
    if t.names_needed > 0 || t.notes_total > 0 {
        o += "\n## Traductions (lot ML1)\n\n| Langue | Noms français traduits | Notes et justifications traduites |\n|---|---|---|\n";
        for l in crate::i18n::LANGS.iter().filter(|l| **l != "fr") {
            let (n, m) = (t.names_done.get(*l).copied().unwrap_or(0), t.notes_done.get(*l).copied().unwrap_or(0));
            if n + m == 0 && *l != "en" { continue }
            o += &format!("| {l} | {n} / {} | {m} / {} |\n", t.names_needed, t.notes_total);
        }
        if !t.stale.is_empty() { o += &format!("\n{} traduction(s) de note périmée(s) (texte français modifié depuis) :\n\n{}\n", t.stale.len(), t.stale.iter().map(|s| format!("- {s}")).collect::<Vec<_>>().join("\n")); }
        if !t.untranslated.is_empty() { o += &format!("\n{} nom(s) d'allure française sans traduction anglaise :\n\n{}\n", t.untranslated.len(), t.untranslated.iter().map(|s| format!("- {s}")).collect::<Vec<_>>().join("\n")); }
    }
    if !c.warnings.is_empty() {
        o += &format!("\n## Avertissements\n\n{} avertissement(s) (base valide, valeur manquante pour le moteur) :\n\n{}\n", c.warnings.len(),
            c.warnings.iter().map(|w| format!("- {w}")).collect::<Vec<_>>().join("\n"));
    }
    if !c.errors.is_empty() { o += &format!("\n{} erreur(s) de contrôle : la base n'est pas valide.\n", c.errors.len()); }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, rel: &str, text: &str) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// A fictional repository: one aircraft with one value of each class.
    fn fixture(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("storm-dbs-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        write(&root, "taxonomy.toml", "[[category]]\ncode = \"air\"\nfr = \"Aéronefs\"\nen = \"Aircraft\"\n\n[[category]]\ncode = \"fighter\"\nparent = \"air\"\nfr = \"Chasseur\"\nen = \"Fighter\"\n");
        write(&root, "sources/registre.toml", "[[source]]\nid = \"maker-sheet\"\ntitle = \"Fiche\"\npublisher = \"Maker\"\nurl = \"https://example.org\"\nkind = \"manufacturer\"\nconsulted = \"2026-11-21\"\nlang = \"en\"\n");
        write(&root, "platforms/air/test-jet.toml", "key = \"test-jet\"\nname = \"Test jet\"\ncategory = \"fighter\"\nnations = [\"FR\"]\n\
            [length]\nvalue = 15.0\nunit = \"m\"\nclass = \"P\"\nsource = \"maker-sheet\"\n\
            [rcs_front]\nvalue = 2.0\nunit = \"m2\"\nclass = \"C\"\nmodel = \"radar-range-norm-v1\"\ninputs = [\"length\"]\n\
            [ceiling]\nvalue = 15000.0\nunit = \"m\"\nclass = \"E\"\nlike = \"dbs:aircraft:test-jet\"\nwhy = \"same airframe\"\n\
            [crew]\nclass = \"I\"\n");
        root
    }

    /// Lot P16.6: formations with sub-formations, nations, domains and cycles.
    #[test]
    fn formations_are_checked() {
        let root = fixture("orbat");
        let m = |k: &str, n: i64| format!("[[member]]\nkey = \"{k}\"\nrole = \"line\"\n[member.count]\nvalue = {n}\nunit = \"1\"\nclass = \"P\"\nsource = \"maker-sheet\"\n");
        write(&root, "orbats/fr-flight.toml", &format!("key = \"fr-flight\"\nname = \"Flight\"\nnations = [\"FR\"]\nechelon = \"squadron\"\n{}", m("dbs:aircraft:test-jet", 4)));
        write(&root, "orbats/fr-wing.toml", &format!("key = \"fr-wing\"\nname = \"Wing\"\nnations = [\"FR\"]\nechelon = \"squadron\"\n{}", m("dbs:formation:fr-flight", 2)));
        let c = check(&root);
        assert!(c.errors.is_empty(), "{:?}", c.errors);
        // Another nation, a missing sub-formation, a zero count, aircraft in a company, a cycle.
        write(&root, "orbats/de-flight.toml", &format!("key = \"de-flight\"\nname = \"Flight\"\nnations = [\"DE\"]\nechelon = \"squadron\"\n{}", m("dbs:aircraft:test-jet", 4)));
        write(&root, "orbats/fr-bad.toml", &format!("key = \"fr-bad\"\nname = \"Bad\"\nnations = [\"FR\"]\nechelon = \"company\"\n{}{}", m("dbs:formation:nowhere", 1), m("dbs:aircraft:test-jet", 0)));
        write(&root, "orbats/fr-loop-a.toml", &format!("key = \"fr-loop-a\"\nname = \"A\"\nnations = [\"FR\"]\nechelon = \"squadron\"\n{}", m("dbs:formation:fr-loop-b", 1)));
        write(&root, "orbats/fr-loop-b.toml", &format!("key = \"fr-loop-b\"\nname = \"B\"\nnations = [\"FR\"]\nechelon = \"squadron\"\n{}", m("dbs:formation:fr-loop-a", 1)));
        let e = check(&root).errors.join("\n");
        assert!(e.contains("de-flight.toml: member \"dbs:aircraft:test-jet\": platform not in service"), "{e}");
        assert!(e.contains("no formation \"nowhere\""), "{e}");
        assert!(e.contains("whole number of at least 1"), "{e}");
        assert!(e.contains("fr-bad.toml: a company holds neither aircraft nor ships"), "{e}");
        assert!(e.contains("contains itself"), "{e}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_valid_repository_is_counted() {
        let root = fixture("ok");
        let c = check(&root);
        assert!(c.errors.is_empty(), "{:?}", c.errors);
        assert_eq!(c.objects, 1);
        assert_eq!(c.classes["platforms/air"], [1, 1, 1, 1]);
        assert!(report(&c).contains("| **Total** | 1 | 1 | 1 | 1 | **50.0 %** |"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn store_groups_are_checked() {
        let root = fixture("groups");
        let ship = "key = \"test-ship\"\nname = \"Ship\"\ncategory = \"fighter\"\nnations = [\"FR\"]\n\
            [[store_group]]\nkey = \"vls\"\nname = \"Cells\"\nmembers = [\"dbs:munition:a\", \"dbs:munition:b\"]\ndefault = \"dbs:munition:a\"\n\
            [store_group.capacity]\nvalue = 8\nunit = \"1\"\nclass = \"P\"\nsource = \"maker-sheet\"\n\
            [[store]]\nkey = \"dbs:munition:a\"\ngroup = \"vls\"\n[[store]]\nkey = \"dbs:munition:b\"\ngroup = \"vls\"\n";
        write(&root, "platforms/air/test-ship.toml", ship);
        let c = check(&root);
        assert!(c.errors.is_empty(), "{:?}", c.errors);
        assert_eq!(c.classes["platforms/air"], [2, 1, 1, 1]);
        let bad = ship.replace("default = \"dbs:munition:a\"", "default = \"dbs:munition:c\"").replace("[[store]]\nkey = \"dbs:munition:b\"\ngroup = \"vls\"\n", "[[store]]\nkey = \"dbs:munition:b\"\ngroup = \"vls\"\n[store.count]\nclass = \"I\"\n");
        write(&root, "platforms/air/test-ship.toml", &bad);
        let all = check(&root).errors.join("\n");
        assert!(all.contains("`default` must be one of its members") && all.contains("carries no `count`"), "{all}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Lot P24 (registry 44.1): jamming fields of the jammers, model ecm-v1.
    #[test]
    fn jammers_are_checked() {
        let root = fixture("jam");
        let q = |f: &str, v: f64, u: &str| format!("[{f}]\nvalue = {v:e}\nunit = \"{u}\"\nclass = \"C\"\nmodel = \"ecm-v1\"\ninputs = []\n");
        let radar = format!("key = \"k\"\nname = \"K\"\nkind = \"radar-jammer\"\n{}{}{}", q("jam_peak_power", 1e3, "W"), q("jam_gain", 10.0, "dB"), q("jam_bandwidth", 1e9, "Hz"));
        write(&root, "sensors/k.toml", &radar);
        write(&root, "sensors/b.toml", &format!("key = \"b\"\nname = \"B\"\nkind = \"comms-jammer\"\n{}", q("jam_erp", 312.5, "W")));
        let c = check(&root);
        assert!(c.errors.is_empty() && c.warnings.is_empty(), "{:?} {:?}", c.errors, c.warnings);
        write(&root, "sensors/b.toml", "key = \"b\"\nname = \"B\"\nkind = \"hf-comms-jammer\"\n[jam_erp]\nclass = \"I\"\n");
        write(&root, "sensors/k.toml", &radar.replace("unit = \"Hz\"", "unit = \"W\""));
        let c = check(&root);
        assert!(c.errors.len() == 1 && c.errors[0].contains("jam_bandwidth: unit \"Hz\" expected"), "{:?}", c.errors);
        assert!(c.warnings.len() == 1 && c.warnings[0].contains("without jam_erp"), "{:?}", c.warnings);
        assert!(report(&c).contains("## Avertissements"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn descriptions_are_checked() {
        let root = fixture("desc");
        let jet = std::fs::read_to_string(root.join("platforms/air/test-jet.toml")).unwrap();
        let good = format!("{jet}\n[description]\nsources = [\"maker-sheet\"]\nupdated = \"2026-11-30\"\nen = \"A jet, like [[dbs:aircraft:test-jet|itself]].\"\nfr = \"Un avion.\"\n");
        write(&root, "platforms/air/test-jet.toml", &good);
        let c = check(&root);
        assert!(c.errors.is_empty(), "{:?}", c.errors);
        assert_eq!(c.described["platforms/air"], [1, 1]);
        assert!(report(&c).contains("| **Total** | **1 / 1** |"));
        let long = "x".repeat(DESCRIPTION_MAX + 1);
        let bad = format!("{jet}\n[description]\nsources = [\"nowhere\"]\nupdated = \"30/11/2026\"\nen = \"{long}\"\nfr = \"Voir [[dbs:aircraft:missing]].\"\n");
        write(&root, "platforms/air/test-jet.toml", &bad);
        let all = check(&root).errors.join("\n");
        for needle in ["not in the register", "YYYY-MM-DD", "at most 2000", "not in the base"] { assert!(all.contains(needle), "missing {needle:?} in\n{all}"); }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn ships_are_checked() {
        let root = fixture("ships");
        let jet = std::fs::read_to_string(root.join("platforms/air/test-jet.toml")).unwrap();
        // Lot P16.7: named hulls are for ships and submarines only.
        write(&root, "platforms/air/test-jet.toml", &format!("{jet}\n[[ship]]\nname = \"X\"\nstatus = \"active\"\nsource = \"maker-sheet\"\n"));
        assert!(check(&root).errors.join("\n").contains("ships and submarines only"));
        write(&root, "platforms/air/test-jet.toml", &jet);
        let tax = std::fs::read_to_string(root.join("taxonomy.toml")).unwrap();
        write(&root, "taxonomy.toml", &format!("{tax}\n[[category]]\ncode = \"surface\"\nfr = \"Navires\"\nen = \"Ships\"\n\n[[category]]\ncode = \"frigate\"\nparent = \"surface\"\nfr = \"Frégate\"\nen = \"Frigate\"\n"));
        let ok = "key = \"test-ship\"\nname = \"Test ship\"\ncategory = \"frigate\"\n\
            [[ship]]\nname = \"Le Terrible\"\npennant = \"S619\"\ncommissioned = 2010\nstatus = \"active\"\nsource = \"maker-sheet\"\n\
            [[ship]]\nname = \"Céphée\"\npennant = \"M651\"\nstatus = \"refit\"\nsource = \"maker-sheet\"\nnote = \"année non publiée\"\n";
        write(&root, "platforms/surface/test-ship.toml", ok);
        let c = check(&root);
        assert!(c.errors.is_empty(), "{:?}", c.errors);
        let bad = format!("{ok}[[ship]]\nname = \"Le Terrible\"\ncommissioned = 210\nstatus = \"sunk\"\nsource = \"nowhere\"\ncolour = \"grey\"\n");
        write(&root, "platforms/surface/test-ship.toml", &bad);
        let all = check(&root).errors.join("\n");
        for needle in ["listed twice", "must be a year", "is not one of", "not in the register", "unknown field `colour`"] { assert!(all.contains(needle), "missing {needle:?} in\n{all}"); }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Reserved format of `sites/`: a valid site is accepted; kind, bounds, country and source are checked.
    #[test]
    fn sites_are_checked() {
        let root = fixture("sites");
        let site = |kind: &str, lat: &str, lon: &str, extra: &str| format!("key = \"test-base\"\nname = \"Test base\"\nkind = \"{kind}\"\nlatitude = {lat}\nlongitude = {lon}\nsource = \"maker-sheet\"\n{extra}");
        write(&root, "sites/test-base.toml", &site("air-base", "43.65", "-1", "country = \"FR\"\n"));
        let c = check(&root);
        assert!(c.errors.is_empty(), "{:?}", c.errors);
        assert_eq!(c.objects, 2);
        write(&root, "sites/test-base.toml", &site("airfield", "91.0", "-181.5", "country = \"fra\"\n").replace("maker-sheet", "nowhere"));
        let all = check(&root).errors.join("\n");
        for needle in ["site kind \"airfield\"", "latitude 91", "longitude -181.5", "not an ISO 3166", "not in the register"] { assert!(all.contains(needle), "missing {needle:?} in\n{all}"); }
        write(&root, "sites/test-base.toml", "key = \"test-base\"\nname = \"Test base\"\n");
        let all = check(&root).errors.join("\n");
        for needle in ["needs a `kind`", "numeric `latitude`", "numeric `longitude`", "needs a `source`"] { assert!(all.contains(needle), "missing {needle:?} in\n{all}"); }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// `control_link` of a platform: `radio` or `fiber`, as simple text or traced text.
    #[test]
    fn control_links_are_checked() {
        let root = fixture("link");
        let jet = std::fs::read_to_string(root.join("platforms/air/test-jet.toml")).unwrap();
        let with = |line: &str| format!("{line}\n{jet}");
        write(&root, "platforms/air/test-jet.toml", &with("control_link = \"fiber\""));
        assert!(check(&root).errors.is_empty());
        let traced = |v: &str| format!("{jet}\n[control_link]\nvalue = \"{v}\"\nclass = \"P\"\nsource = \"maker-sheet\"\n");
        write(&root, "platforms/air/test-jet.toml", &traced("radio"));
        let c = check(&root);
        assert!(c.errors.is_empty(), "{:?}", c.errors);
        write(&root, "platforms/air/test-jet.toml", &with("control_link = \"wire\""));
        assert!(check(&root).errors.join("\n").contains("control_link \"wire\" is not one of radio, fiber"));
        write(&root, "platforms/air/test-jet.toml", &traced("satellite"));
        assert!(check(&root).errors.join("\n").contains("control_link \"satellite\""));
        write(&root, "platforms/air/test-jet.toml", &with("control_link = 3"));
        assert!(check(&root).errors.join("\n").contains("control_link must be a text"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn errors_are_reported() {
        let root = fixture("bad");
        write(&root, "platforms/air/bad.toml", "key = \"Bad\"\nname = \"x\"\ncategory = \"frigate\"\nnations = [\"fra\"]\n\
            [length]\nvalue = 3.0\nunit = \"ft\"\nclass = \"P\"\nsource = \"unknown\"\n[mass]\nclass = \"X\"\n[crew]\nclass = \"I\"\nvalue = 2\n");
        let c = check(&root);
        let all = c.errors.join("\n");
        for needle in ["must equal the file name", "not in taxonomy", "ISO 3166", "\"ft\"", "not in sources", "expected P, C, E or I", "class I carries no value"] {
            assert!(all.contains(needle), "missing {needle:?} in\n{all}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
