//! Image folder shipped beside the application (lot P10.107): the platform pictures of
//! storm-dbs (`images/<domain>/<key>.webp`) and an `index.json` that gives, for each engine key,
//! the file and its credit (title, author, licence, source page), and the general information of
//! the platform by language (lot ML2). The pictures stay out of the
//! compiled base: the application shows one when the folder is there and nothing otherwise.

use std::collections::BTreeMap;
use std::path::Path;
use toml::{Table, Value};

/// Folder of the platform files and namespace of their engine key, as in the compiler.
const FOLDERS: [(&str, &str); 6] = [
    ("platforms/air", "aircraft"),
    ("platforms/surface", "surface"),
    ("platforms/subsurface", "subsurface"),
    ("platforms/ground", "ground"),
    ("platforms/facility", "facility"),
    ("platforms/space", "satellite"),
];

#[derive(serde::Serialize)]
struct Entry {
    /// Path inside the image folder ("air/ka-29.webp").
    file: String,
    title: String,
    author: String,
    license: String,
    license_url: String,
    page: String,
    /// A representative picture of a generic installation, not the object itself.
    illustration: bool,
    /// General information of the platform (`[description]`, lot ML2), by language ("en", "fr").
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    description: BTreeMap<String, String>,
}

/// Copies the pictures of `dbs` into `out` and writes `out/index.json`; returns the number of
/// pictures and their total size in bytes.
pub fn export(dbs: &Path, out: &Path) -> Result<(usize, u64), String> {
    let mut index = BTreeMap::new();
    let mut bytes = 0;
    for (folder, ns) in FOLDERS {
        let dir = dbs.join(folder);
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        paths.sort();
        for p in paths {
            let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            let t: Table = text.parse().map_err(|e| format!("{}: {e}", p.display()))?;
            let Some(i) = t.get("image").and_then(Value::as_table) else { continue };
            let s = |k: &str| i.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
            let key = t.get("key").and_then(Value::as_str).ok_or_else(|| format!("{}: no key", p.display()))?;
            let file = s("file");
            let rel = file.strip_prefix("images/").ok_or_else(|| format!("{}: image {file:?} is not under images/", p.display()))?.to_string();
            let dst = out.join(&rel);
            if let Some(d) = dst.parent() { std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?; }
            bytes += std::fs::copy(dbs.join(&file), &dst).map_err(|e| format!("{file}: {e}"))?;
            index.insert(format!("dbs:{ns}:{key}"), Entry {
                file: rel, title: s("title"), author: s("author"), license: s("license"), license_url: s("license_url"), page: s("page"),
                illustration: i.get("illustration").and_then(Value::as_bool).unwrap_or(false),
                description: descriptions(&t),
            });
        }
    }
    let json = serde_json::to_string_pretty(&index).map_err(|e| e.to_string())?;
    std::fs::write(out.join("index.json"), json).map_err(|e| format!("index.json: {e}"))?;
    Ok((index.len(), bytes))
}

/// The texts of `[description]` (lot ML2): one per language code of two letters.
fn descriptions(t: &Table) -> BTreeMap<String, String> {
    let Some(d) = t.get("description").and_then(Value::as_table) else { return BTreeMap::new() };
    d.iter().filter(|(k, _)| k.len() == 2).filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.trim().to_string()))).collect()
}

/// Credits page of storm-dbs (`reports/credits.md`, lot P10.10): one line per platform picture
/// (author, licence, source page) and the open sources of the register counted by kind and
/// publisher. Generated, so that it follows the data.
pub fn credits(dbs: &Path) -> Result<String, String> {
    let esc = |s: &str| s.replace('|', "\\|");
    let mut photos = Vec::new();
    for (folder, _) in FOLDERS {
        let Ok(rd) = std::fs::read_dir(dbs.join(folder)) else { continue };
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        paths.sort();
        for p in paths {
            let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            let t: Table = text.parse().map_err(|e| format!("{}: {e}", p.display()))?;
            let Some(i) = t.get("image").and_then(Value::as_table) else { continue };
            let s = |k: &str| i.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
            let name = t.get("name").and_then(Value::as_str).or_else(|| t.get("key").and_then(Value::as_str)).unwrap_or_default().to_string();
            let what = if i.get("illustration").and_then(Value::as_bool).unwrap_or(false) { " (illustration)" } else { "" };
            photos.push(format!("| {}{what} | {} | {} | [page]({}) |", esc(&name), esc(&s("author")), esc(&s("license")), s("page")));
        }
    }
    let reg = dbs.join("sources/registre.toml");
    let text = std::fs::read_to_string(&reg).map_err(|e| format!("{}: {e}", reg.display()))?;
    let t: Table = text.parse().map_err(|e| format!("{}: {e}", reg.display()))?;
    let sources = t.get("source").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    let mut publishers: BTreeMap<String, usize> = BTreeMap::new();
    for s in &sources {
        let f = |k: &str| s.get(k).and_then(Value::as_str).unwrap_or("?").to_string();
        *kinds.entry(f("kind")).or_default() += 1;
        *publishers.entry(f("publisher")).or_default() += 1;
    }
    let mut out = String::from("# Crédits de la base DBS\n\nPage générée par `storm-tools dbs-credits` ; ne pas modifier à la main.\n\n");
    out += "La base est développée et publiée par StormEngine (auteur : totobimbo), © 2026 StormEngine, tous droits réservés (voir `LICENSE`). Les photos restent sous la licence de leur auteur, indiquée ci-dessous ; les faits publics sont cités de leurs sources (registre `sources/registre.toml`).\n\n";
    out += &format!("## Sources ouvertes ({} au registre)\n\n| Nature | Sources |\n|---|---:|\n", sources.len());
    for (k, n) in &kinds { out += &format!("| {k} | {n} |\n"); }
    out += "\n| Éditeur | Sources |\n|---|---:|\n";
    for (p, n) in &publishers { out += &format!("| {} | {n} |\n", esc(p)); }
    out += &format!("\n## Photos des plateformes ({})\n\nPhotos libres de Wikimedia Commons.\n\n| Plateforme | Auteur | Licence | Source |\n|---|---|---|---|\n", photos.len());
    for l in &photos { out += l; out += "\n"; }
    Ok(out)
}
