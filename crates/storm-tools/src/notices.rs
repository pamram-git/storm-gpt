//! `storm-tools third-party-notices <storm> <out.txt>` (lot diffusion 3): the licence notices of
//! every third-party component shipped with STORM, regenerated at each release by build.ps1.
//!
//! - Rust crates: the dependency set of the shipped executables (storm-app with its `updater`
//!   feature, storm, storm-tools) for Windows x64, from `cargo metadata --filter-platform`,
//!   following normal dependencies only (build scripts and dev dependencies are not shipped);
//!   licence files read from each crate's own folder (LICENSE*, LICENCE*, COPYING*, NOTICE*, ...).
//! - JavaScript libraries copied into the interface by app/ui/build.mjs, with their dependencies
//!   (bundled into their distributed files), from app/ui/node_modules (after `npm ci`).
//! - Fonts embedded in the interface, with their OFL texts.
//! - The standard SPDX text of every licence named, once each (src/licenses/), so that a crate
//!   that ships no licence file is still covered.
//!
//! No network access: `cargo metadata` only reads the registry already downloaded by the build.
//! Copyleft licences (GPL, LGPL, AGPL) and unknown licences are listed on the standard output.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Packages of the workspace whose executables are shipped (installer: storm-app and, since lot
/// P18.1, storm-editor; archive: all four).
const SHIPPED: &[&str] = &["storm-app", "storm-editor", "storm-cli", "storm-tools"];
/// JavaScript packages copied into ui/dist by app/ui/build.mjs (esbuild is a build tool only;
/// @fontsource/* are listed with the fonts).
const JS_SHIPPED: &[&str] = &["@protomaps/basemaps", "@tauri-apps/api", "htm", "maplibre-gl", "milsymbol", "pmtiles", "preact"];

/// Standard licence texts (SPDX licence list), by identifier.
const STANDARD: &[(&str, &str)] = &[
    ("0BSD", include_str!("licenses/0BSD.txt")),
    ("Apache-2.0", include_str!("licenses/Apache-2.0.txt")),
    ("BSD-2-Clause", include_str!("licenses/BSD-2-Clause.txt")),
    ("BSD-3-Clause", include_str!("licenses/BSD-3-Clause.txt")),
    ("BSL-1.0", include_str!("licenses/BSL-1.0.txt")),
    ("CC0-1.0", include_str!("licenses/CC0-1.0.txt")),
    ("ISC", include_str!("licenses/ISC.txt")),
    ("MIT", include_str!("licenses/MIT.txt")),
    ("MIT-0", include_str!("licenses/MIT-0.txt")),
    ("MPL-2.0", include_str!("licenses/MPL-2.0.txt")),
    ("OFL-1.1", include_str!("licenses/OFL-1.1.txt")),
    ("Unicode-3.0", include_str!("licenses/Unicode-3.0.txt")),
    ("Unicode-DFS-2016", include_str!("licenses/Unicode-DFS-2016.txt")),
    ("Unlicense", include_str!("licenses/Unlicense.txt")),
    ("Zlib", include_str!("licenses/Zlib.txt")),
];

/// One third-party component and the licence files found in its folder.
struct Component {
    name: String,
    version: String,
    license: String,
    url: String,
    /// Authors as the package declares them (copyright holders of the standard texts).
    authors: String,
    files: Vec<(String, String)>,
}

/// Summary printed by the command: counts and the components to look at.
pub struct Summary {
    pub crates: usize,
    pub js: usize,
    pub fonts: usize,
    pub by_license: BTreeMap<String, usize>,
    pub flagged: Vec<String>,
}

/// SPDX identifiers of a licence expression ("MIT OR Apache-2.0", "(MIT OR Apache-2.0) AND Unicode-3.0",
/// the old "MIT/Apache-2.0"), exceptions after WITH included.
fn ids(expr: &str) -> Vec<String> {
    expr.split(|c: char| c.is_whitespace() || c == '(' || c == ')' || c == '/')
        .filter(|t| !t.is_empty() && !matches!(*t, "OR" | "AND" | "WITH" | "or" | "and"))
        .map(|t| t.trim_end_matches('+').to_string())
        .collect()
}

fn copyleft(id: &str) -> bool { id.contains("GPL") }

/// Why a component needs a look (copyleft or unknown licence), or None.
fn flag(c: &Component) -> Option<String> {
    let list = ids(&c.license);
    if list.is_empty() { return Some(format!("{} {}: licence inconnue / unknown licence", c.name, c.version)); }
    let unknown: Vec<&String> = list.iter().filter(|i| !copyleft(i) && !STANDARD.iter().any(|(s, _)| s == *i) && !i.contains("exception")).collect();
    let gpl: Vec<&String> = list.iter().filter(|i| copyleft(i)).collect();
    let mut why = Vec::new();
    if !gpl.is_empty() {
        // A copyleft licence offered as one alternative of an OR is not imposed.
        let only = c.license.split(" OR ").all(|alt| ids(alt).iter().any(|i| copyleft(i)));
        why.push(if only { "copyleft".to_string() } else { "copyleft en alternative (OR) / copyleft as an alternative".to_string() });
    }
    if !unknown.is_empty() { why.push(format!("identifiant non reconnu / unrecognised identifier {}", unknown.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "))); }
    if why.is_empty() { None } else { Some(format!("{} {} ({}): {}", c.name, c.version, c.license, why.join("; "))) }
}

/// Licence-like files of a package folder, sorted by name.
fn license_files(dir: &Path, declared: Option<&str>) -> Vec<(String, String)> {
    let mut out = BTreeMap::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            let up = name.to_uppercase();
            let wanted = ["LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE", "OFL"].iter().any(|p| up.starts_with(p));
            if wanted && e.path().is_file() && let Ok(b) = std::fs::read(e.path()) {
                out.insert(name, String::from_utf8_lossy(&b).to_string());
            }
        }
    }
    if let Some(f) = declared {
        let p = dir.join(f);
        let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if let std::collections::btree_map::Entry::Vacant(slot) = out.entry(name) && let Ok(b) = std::fs::read(&p) {
            slot.insert(String::from_utf8_lossy(&b).to_string());
        }
    }
    out.into_iter().collect()
}

/// The Rust crates compiled into the shipped executables for Windows x64.
fn rust_crates(root: &Path) -> Result<Vec<Component>, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = std::process::Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--filter-platform", "x86_64-pc-windows-msvc", "--features", "storm-app/updater", "--locked"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("cargo metadata: {e}"))?;
    if !out.status.success() { return Err(format!("cargo metadata: {}", String::from_utf8_lossy(&out.stderr))); }
    let m: Value = serde_json::from_slice(&out.stdout).map_err(|e| format!("cargo metadata: {e}"))?;
    let members: BTreeSet<&str> = m["workspace_members"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let packages: BTreeMap<&str, &Value> = m["packages"].as_array().into_iter().flatten().filter_map(|p| Some((p["id"].as_str()?, p))).collect();
    let nodes: BTreeMap<&str, &Value> = m["resolve"]["nodes"].as_array().into_iter().flatten().filter_map(|n| Some((n["id"].as_str()?, n))).collect();
    let mut todo: Vec<&str> = packages.iter().filter(|(id, p)| members.contains(*id) && SHIPPED.contains(&p["name"].as_str().unwrap_or(""))).map(|(id, _)| *id).collect();
    if todo.len() != SHIPPED.len() { return Err(format!("shipped packages not all found in the workspace: {SHIPPED:?}")); }
    let mut seen = BTreeSet::new();
    while let Some(id) = todo.pop() {
        if !seen.insert(id) { continue; }
        for d in nodes.get(id).and_then(|n| n["deps"].as_array()).into_iter().flatten() {
            // Normal dependencies only (kind null): build and dev dependencies are not in the executables.
            let normal = d["dep_kinds"].as_array().into_iter().flatten().any(|k| k["kind"].is_null());
            if let (true, Some(pkg)) = (normal, d["pkg"].as_str()) { todo.push(pkg); }
        }
    }
    let mut list = Vec::new();
    for id in seen.iter().filter(|id| !members.contains(**id)) {
        let p = packages.get(id).ok_or_else(|| format!("package {id} missing from cargo metadata"))?;
        let s = |k: &str| p[k].as_str().unwrap_or("").to_string();
        let dir = Path::new(p["manifest_path"].as_str().unwrap_or("")).parent().map(Path::to_path_buf).unwrap_or_default();
        let url = if p["repository"].is_string() { s("repository") } else { format!("https://crates.io/crates/{}", s("name")) };
        let authors = p["authors"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(", ");
        list.push(Component { name: s("name"), version: s("version"), license: s("license"), url, authors, files: license_files(&dir, p["license_file"].as_str()) });
    }
    list.sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
    Ok(list)
}

/// A package of node_modules: its package.json and folder.
fn js_package(nm: &Path, name: &str) -> Result<(Value, PathBuf), String> {
    let dir = nm.join(name);
    let text = std::fs::read_to_string(dir.join("package.json")).map_err(|e| format!("{}: {e} (run npm ci in app/ui)", dir.display()))?;
    Ok((serde_json::from_str(&text).map_err(|e| format!("{name}/package.json: {e}"))?, dir))
}

fn js_component(json: &Value, dir: &Path) -> Component {
    let s = |k: &str| json[k].as_str().unwrap_or("").to_string();
    let license = match &json["license"] { Value::String(l) => l.clone(), Value::Object(o) => o.get("type").and_then(Value::as_str).unwrap_or("").to_string(), _ => String::new() };
    let url = match &json["repository"] { Value::String(r) => r.clone(), Value::Object(o) => o.get("url").and_then(Value::as_str).unwrap_or("").to_string(), _ => String::new() };
    let url = if url.is_empty() { format!("https://www.npmjs.com/package/{}", s("name")) } else { url.trim_start_matches("git+").to_string() };
    let person = |v: &Value| match v { Value::String(a) => a.clone(), Value::Object(o) => o.get("name").and_then(Value::as_str).unwrap_or("").to_string(), _ => String::new() };
    let mut authors: Vec<String> = std::iter::once(person(&json["author"])).chain(json["contributors"].as_array().into_iter().flatten().map(person)).filter(|a| !a.is_empty()).collect();
    authors.dedup();
    Component { name: s("name"), version: s("version"), license, url, authors: authors.join(", "), files: license_files(dir, None) }
}

/// The JavaScript libraries of the interface and their dependencies (flat node_modules of npm).
fn js_libraries(ui: &Path) -> Result<Vec<Component>, String> {
    let nm = ui.join("node_modules");
    let mut todo: Vec<String> = JS_SHIPPED.iter().map(|s| s.to_string()).collect();
    let mut seen = BTreeMap::new();
    while let Some(name) = todo.pop() {
        if seen.contains_key(&name) { continue; }
        let (json, dir) = js_package(&nm, &name)?;
        for d in json["dependencies"].as_object().into_iter().flatten().map(|(k, _)| k.clone()) { todo.push(d); }
        seen.insert(name, js_component(&json, &dir));
    }
    Ok(seen.into_values().collect())
}

/// Fonts embedded in the interface: IBM Plex Sans Condensed (npm package) and the Noto Sans map glyphs (vendor/fonts).
fn fonts(ui: &Path) -> Result<Vec<Component>, String> {
    let (json, dir) = js_package(&ui.join("node_modules"), "@fontsource/ibm-plex-sans-condensed")?;
    let mut plex = js_component(&json, &dir);
    plex.name = format!("IBM Plex Sans Condensed ({})", plex.name);
    let vendor = ui.join("vendor").join("fonts");
    let noto = Component {
        name: "Noto Sans (glyphes de la carte / map glyphs, Protomaps basemaps-assets)".into(),
        version: "-".into(),
        license: "OFL-1.1".into(),
        url: "https://github.com/protomaps/basemaps-assets".into(),
        authors: "Google LLC".into(),
        files: license_files(&vendor, None),
    };
    if noto.files.is_empty() { return Err(format!("{}: OFL.txt missing", vendor.display())); }
    Ok(vec![plex, noto])
}

/// Whitespace-insensitive key used to print identical licence texts once.
fn key(text: &str) -> String { text.split_whitespace().collect::<Vec<_>>().join(" ") }

/// Builds the notices file of the repository `root`; returns its text and a summary.
pub fn build(root: &Path) -> Result<(String, Summary), String> {
    let crates = rust_crates(root)?;
    let ui = root.join("app").join("ui");
    let js = js_libraries(&ui)?;
    let fonts = fonts(&ui)?;

    // Licence texts shipped by the components, numbered T1, T2... in order of first use.
    let mut texts: Vec<(String, Vec<String>)> = Vec::new();
    let mut index: BTreeMap<String, usize> = BTreeMap::new();
    let mut refs: BTreeMap<(usize, usize), Vec<String>> = BTreeMap::new();
    for (g, group) in [&crates, &js, &fonts].iter().enumerate() {
        for (i, c) in group.iter().enumerate() {
            for (file, text) in &c.files {
                let k = key(text);
                if k.is_empty() { continue; }
                let n = *index.entry(k).or_insert_with(|| { texts.push((text.clone(), Vec::new())); texts.len() });
                texts[n - 1].1.push(format!("{} {}", c.name, c.version));
                refs.entry((g, i)).or_default().push(format!("[T{n}] {file}"));
            }
        }
    }

    let mut by_license: BTreeMap<String, usize> = BTreeMap::new();
    let mut named: BTreeSet<String> = BTreeSet::new();
    let mut flagged = Vec::new();
    for c in crates.iter().chain(&js).chain(&fonts) {
        *by_license.entry(if c.license.is_empty() { "(aucune / none)".into() } else { c.license.clone() }).or_default() += 1;
        named.extend(ids(&c.license));
        if let Some(f) = flag(c) { flagged.push(f); }
    }
    // The Rust standard library is compiled into every executable.
    named.extend(["MIT".to_string(), "Apache-2.0".to_string()]);

    let mut o = String::new();
    let rule = "=".repeat(78);
    let _ = writeln!(o, "STORM — Licences des composants tiers / Third-party software notices\n{rule}\n");
    o += "STORM est © 2026 StormEngine, tous droits réservés (voir LICENSE.txt). STORM contient les\n\
          composants de tiers ci-dessous, chacun sous sa propre licence, dont le texte complet suit.\n\
          Les données géographiques, les photos et la symbologie sont créditées dans CREDITS.md et\n\
          dans l'écran « À propos de STORM ».\n\n\
          STORM is © 2026 StormEngine, all rights reserved (see LICENSE.txt). STORM contains the\n\
          third-party components below, each under its own licence, whose full text follows.\n\
          Geographic data, photos and symbology are credited in CREDITS.md and in the \"About STORM\"\n\
          screen.\n\n\
          Fichier généré par / generated by: storm-tools third-party-notices.\n\n";
    let section = |o: &mut String, title: &str, group: usize, list: &[Component]| {
        let _ = writeln!(o, "{rule}\n{title} ({})\n{rule}\n", list.len());
        for (i, c) in list.iter().enumerate() {
            let lic = if c.license.is_empty() { "(non déclarée / not declared)" } else { &c.license };
            let _ = writeln!(o, "{} {} — {lic}\n  {}", c.name, c.version, c.url);
            if !c.authors.is_empty() { let _ = writeln!(o, "  Auteurs / authors: {}", c.authors); }
            match refs.get(&(group, i)) {
                Some(r) => { let _ = writeln!(o, "  Textes / texts: {}", r.join(", ")); }
                None => { let _ = writeln!(o, "  Textes / texts: texte standard en annexe B / standard text in appendix B ({}); copyright : les auteurs ci-dessus / the authors above", ids(&c.license).join(", ")); }
            }
            o.push('\n');
        }
    };
    o += &format!("{rule}\nBibliothèque standard de Rust / Rust standard library\n{rule}\n\n\
                   Rust (std, core, alloc), The Rust Project Developers — MIT OR Apache-2.0\n  https://github.com/rust-lang/rust\n  \
                   Textes / texts: texte standard en annexe B / standard text in appendix B (MIT, Apache-2.0)\n\n");
    section(&mut o, "Crates Rust / Rust crates", 0, &crates);
    section(&mut o, "Bibliothèques JavaScript de l'interface / JavaScript libraries of the interface", 1, &js);
    section(&mut o, "Polices / Fonts", 2, &fonts);
    let _ = writeln!(o, "{rule}\nDonnées / Data\n{rule}\n\n\
        Données géographiques (OpenStreetMap, Protomaps, Copernicus, EMODnet, GEBCO, ESA WorldCover,\n\
        Natural Earth...), icônes de la carte, photos des matériels (Wikimedia Commons) et symbologie :\n\
        voir CREDITS.md et l'écran « À propos de STORM ».\n\
        Geographic data, map icons, equipment photos (Wikimedia Commons) and symbology: see\n\
        CREDITS.md and the \"About STORM\" screen.\n");
    let _ = writeln!(o, "{rule}\nAnnexe A — Textes de licence fournis par les composants\nAppendix A — Licence texts shipped by the components\n{rule}\n");
    for (n, (text, users)) in texts.iter().enumerate() {
        let _ = writeln!(o, "{}\n[T{}] {}\n{}\n", "-".repeat(78), n + 1, users.join(", "), "-".repeat(78));
        o += text.trim_end();
        o += "\n\n";
    }
    let _ = writeln!(o, "{rule}\nAnnexe B — Textes standard des licences citées (liste SPDX)\nAppendix B — Standard texts of the licences named (SPDX list)\n{rule}\n");
    for (id, text) in STANDARD.iter().filter(|(id, _)| named.contains(*id)) {
        let _ = writeln!(o, "{}\n{id}\n{}\n", "-".repeat(78), "-".repeat(78));
        o += text.trim_end();
        o += "\n\n";
    }
    let summary = Summary { crates: crates.len(), js: js.len(), fonts: fonts.len(), by_license, flagged };
    Ok((o, summary))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expressions_give_their_identifiers() {
        assert_eq!(ids("(MIT OR Apache-2.0) AND Unicode-3.0"), ["MIT", "Apache-2.0", "Unicode-3.0"]);
        assert_eq!(ids("MIT/Apache-2.0"), ["MIT", "Apache-2.0"]);
        assert_eq!(ids("Apache-2.0 WITH LLVM-exception OR MIT"), ["Apache-2.0", "LLVM-exception", "MIT"]);
    }

    #[test]
    fn copyleft_and_unknown_licences_are_flagged() {
        let c = |l: &str| Component { name: "x".into(), version: "1".into(), license: l.into(), url: String::new(), authors: String::new(), files: vec![] };
        assert!(flag(&c("MIT OR Apache-2.0")).is_none());
        assert!(flag(&c("Apache-2.0 WITH LLVM-exception OR MIT")).is_none());
        assert!(flag(&c("GPL-3.0-only")).unwrap().contains("copyleft"));
        assert!(flag(&c("MIT OR LGPL-2.1")).unwrap().contains("alternative"));
        assert!(flag(&c("")).unwrap().contains("unknown"));
        assert!(flag(&c("LicenseRef-Foo")).unwrap().contains("unrecognised"));
    }
}
