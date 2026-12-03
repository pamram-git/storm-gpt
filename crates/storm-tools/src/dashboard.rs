//! Dashboard of the open-source base (lot P10.106): one self-contained HTML page, after the
//! dashboard of the CMO database, built from the storm-dbs files (every value with its class and
//! provenance), the source register, the taxonomy, the STORM models and the compiled base.
//!
//! The data travel inside the page as JSON compressed with raw DEFLATE and encoded in base64; the
//! page inflates them with the browser's `DecompressionStream`. Nothing is fetched: the page works
//! offline, opened from the disk. No clock is read: the same files give the same page.
//! Style: the STORM graphite charter (graphite night, graphite day), with its fonts and logo embedded.

use serde_json::{json, Map, Value as Json};
use std::path::Path;
use toml::Table;

/// The page, with `__DB_BLOB__` where the data go.
const TEMPLATE: &str = include_str!("dashboard.html");
/// Fonts and logo of the STORM graphite charter, shared with the technical data sheet.
const FONT_PLEX_400: &[u8] = include_bytes!("../../../tools/datasheet/assets/fonts/IBMPlexSansCondensed-Regular.woff2");
const FONT_PLEX_600: &[u8] = include_bytes!("../../../tools/datasheet/assets/fonts/IBMPlexSansCondensed-SemiBold.woff2");
const FONT_MICHROMA: &[u8] = include_bytes!("../../../tools/datasheet/assets/fonts/michroma-400.woff2");
const LOGO_PATH: &str = include_str!("../../../tools/datasheet/assets/logo-path.txt");

/// Folders of storm-dbs shown, in order: (folder, kind of object).
pub const FOLDERS: [(&str, &str); 12] = [
    ("platforms/air", "platform"), ("platforms/surface", "platform"), ("platforms/subsurface", "platform"),
    ("platforms/ground", "platform"), ("platforms/facility", "platform"), ("platforms/space", "platform"),
    ("sensors", "sensor"), ("munitions", "munition"), ("weapons", "weapon"), ("engines", "engine"), ("comms", "comm"), ("orbats", "orbat"),
];

fn read_toml(path: &Path) -> Result<Table, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    text.parse::<Table>().map_err(|e| format!("{}: {e}", path.display()))
}

fn to_json(t: &Table) -> Result<Json, String> { serde_json::to_value(t).map_err(|e| e.to_string()) }

/// Commit of the storm-dbs checkout (loose or packed reference), if it can be read.
fn commit(root: &Path) -> Option<String> {
    let git = root.join(".git");
    let head = std::fs::read_to_string(git.join("HEAD")).ok()?;
    let head = head.trim();
    let Some(r) = head.strip_prefix("ref: ") else { return Some(head.chars().take(7).collect()) };
    let id = std::fs::read_to_string(git.join(r)).ok().or_else(|| {
        std::fs::read_to_string(git.join("packed-refs")).ok()?.lines().find(|l| l.ends_with(r)).map(|l| l.split(' ').next().unwrap_or("").to_string())
    })?;
    Some(id.trim().chars().take(7).collect())
}

/// The data of the page.
pub fn data(root: &Path) -> Result<Json, String> {
    let mut objects = Vec::new();
    for (folder, kind) in FOLDERS {
        let dir = root.join(folder);
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        paths.sort();
        for p in paths {
            let t = read_toml(&p)?;
            let mut o = Map::new();
            o.insert("folder".into(), json!(folder));
            o.insert("kind".into(), json!(kind));
            o.insert("file".into(), json!(format!("{folder}/{}", p.file_name().and_then(|f| f.to_str()).unwrap_or(""))));
            o.insert("data".into(), to_json(&t)?);
            objects.push(Json::Object(o));
        }
    }
    let reg = read_toml(&root.join("sources/registre.toml"))?;
    let taxonomy = read_toml(&root.join("taxonomy.toml"))?;
    let models: Vec<Json> = crate::models::MODELS.iter().map(|m| json!({ "id": m.id, "doc": m.doc })).collect();
    // The compiled base: what the engine reads, by key.
    let (base, _) = crate::compile::compile(root)?;
    let by_key = |items: Vec<(String, Json)>| Json::Object(items.into_iter().collect());
    let compiled = json!({
        "platforms": by_key(base.platforms.iter().map(|p| (p.key.clone(), ser(p))).collect()),
        "sensors": by_key(base.sensors.iter().map(|s| (s.key.clone(), ser(s))).collect()),
        "weapons": by_key(base.weapons.iter().map(|w| (w.key.clone(), ser(w))).collect()),
        "physics": serde_json::to_value(&base.physics).map_err(|e| e.to_string())?,
        "weapon_physics": serde_json::to_value(&base.weapon_physics).map_err(|e| e.to_string())?,
        "formations": by_key(base.formations.iter().map(|f| (f.key.clone(), ser(f))).collect()),
        "theatre": base.theatre, "year": base.year, "format": base.format,
    });
    Ok(json!({
        "meta": { "tools": env!("CARGO_PKG_VERSION"), "commit": commit(root), "objects": objects.len() },
        "en": english(root)?,
        "objects": objects,
        "sources": to_json(&reg)?.get("source").cloned().unwrap_or(Json::Array(Vec::new())),
        "taxonomy": to_json(&taxonomy)?.get("category").cloned().unwrap_or(Json::Array(Vec::new())),
        "models": models,
        "compiled": compiled,
    }))
}

/// English texts of the page (the dashboard is in English, request of P of 03/12/2026): names of
/// the objects and of their loadouts, and the translations of the notes and justifications whose
/// French text has not changed since (a stale translation is left out: the French text shows).
fn english(root: &Path) -> Result<Json, String> {
    let read = crate::i18n::read(root);
    let mut names = Map::new();
    for (key, langs) in &read.names {
        if let Some((n, _)) = langs.get("en") && !n.is_empty() { names.insert(key.clone(), json!(n)); }
    }
    let mut notes = Map::new();
    for o in crate::i18n::objects(root)? {
        let Some(paths) = read.notes.get(&o.key) else { continue };
        let mut fields = Vec::new();
        crate::i18n::traced(&o.table, "", &mut fields);
        crate::i18n::noted(&o.table, "", &mut fields);
        let mut m = Map::new();
        for (path, t) in fields {
            let Some(e) = paths.get(&path).and_then(|l| l.get("en")) else { continue };
            let fresh = |fr: &str, fp: &str, en: &str| !en.is_empty() && t.get(fr).and_then(toml::Value::as_str).is_some_and(|s| crate::i18n::fingerprint(s) == fp);
            let mut x = Map::new();
            if fresh("note", &e[1], &e[0]) { x.insert("note".into(), json!(e[0])); }
            if fresh("why", &e[3], &e[2]) { x.insert("why".into(), json!(e[2])); }
            if !x.is_empty() { m.insert(path, Json::Object(x)); }
        }
        if !m.is_empty() { notes.insert(o.key.clone(), Json::Object(m)); }
    }
    Ok(json!({ "names": names, "notes": notes }))
}

/// A compiled record as JSON.
fn ser<T: serde::Serialize>(v: &T) -> Json { serde_json::to_value(v).unwrap_or(Json::Null) }

/// Standard base64 (RFC 4648) with padding.
pub fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (u32::from(c[0]) << 16) | (u32::from(*c.get(1).unwrap_or(&0)) << 8) | u32::from(*c.get(2).unwrap_or(&0));
        out.push(A[(n >> 18) as usize & 63] as char);
        out.push(A[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { A[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { A[n as usize & 63] as char } else { '=' });
    }
    out
}

/// The page: data compressed (raw DEFLATE, level 9), base64, put into the template.
pub fn page(root: &Path) -> Result<(String, usize, usize), String> {
    let raw = serde_json::to_vec(&data(root)?).map_err(|e| e.to_string())?;
    let packed = miniz_oxide::deflate::compress_to_vec(&raw, 9);
    let html = TEMPLATE
        .replacen("__FONT_PLEX_400__", &base64(FONT_PLEX_400), 1)
        .replacen("__FONT_PLEX_600__", &base64(FONT_PLEX_600), 1)
        .replacen("__FONT_MICHROMA__", &base64(FONT_MICHROMA), 1)
        .replacen("__LOGO__", LOGO_PATH.trim(), 1)
        .replacen("__DB_BLOB__", &base64(&packed), 1);
    Ok((html, raw.len(), packed.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_encoding() {
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
    }

    #[test]
    fn the_blob_inflates_back() {
        let raw = r#"{"a":[1,2,3],"b":"Sébastopol"}"#.as_bytes();
        let packed = miniz_oxide::deflate::compress_to_vec(raw, 9);
        assert_eq!(miniz_oxide::inflate::decompress_to_vec(&packed).unwrap(), raw);
        assert!(TEMPLATE.contains("__DB_BLOB__") && TEMPLATE.contains("deflate-raw"));
        for k in ["__FONT_PLEX_400__", "__FONT_PLEX_600__", "__FONT_MICHROMA__", "__LOGO__"] { assert_eq!(TEMPLATE.matches(k).count(), 1, "{k}"); }
    }
}
