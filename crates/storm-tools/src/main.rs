//! `storm-tools` — maintenance of the STORM equipment base (DBS, Database STORM).
//!
//! DBS is the master copy: it is edited in its JSON form, then compiled back to the binary
//! base that the engine loads. Values added by hand carry a `Manual` source with their reference.
//!
//!   storm-tools export-json <base.bin> <base.json>            JSON form of the base, for editing
//!   storm-tools import-json <base.json> <base.bin>            check the JSON and compile it to a binary base
//!   storm-tools export-sqlite <base.bin> <base.db3>           readable SQLite copy (one row per value)
//!   storm-tools check <base.bin>                              physical bound checks
//!   storm-tools report <base.bin>                             coverage report of a compiled base
//!   storm-tools show <base.bin> <name>                        full record(s) with source and confidence
//!   storm-tools symbols <base.bin>                            APP-6 / 2525C code of every platform (tab-separated)
//!   storm-tools missing <base.bin>                            platforms without propulsion or fuel (tab-separated)
//!   storm-tools no-comms <base.bin>                           platforms without any communication means (tab-separated)
//!   storm-tools dbs-check <storm-dbs>                         check the open-source repository (keys, taxonomy, sources, classes, units)
//!   storm-tools dbs-report <storm-dbs> [report.md]            coverage report by class P, C, E, I
//!   storm-tools dbs-compute <storm-dbs> [--all]               derive the class C values with the STORM models (P10.2); without
//!                                                             --all, only the files changed since the last commit are recomputed (49.1)
//!   storm-tools dbs-models                                    list the STORM calculation models
//!   storm-tools dbs-compile <storm-dbs> <out.bin> [gaps.md]   compile storm-dbs to an engine base (format 22) and list its gaps (P10.3)
//!   storm-tools dbs-orbits <storm-dbs> <AAAA-MM-JJ|latest> <out.tle>  orbit file of the developer from orbits/<date>/ (lot diffusion 2)
//!   storm-tools dbs-dashboard <storm-dbs> <out.html>          self-contained dashboard of the base (P10.106)
//!   storm-tools third-party-notices <storm> <out.txt>         licence notices of the shipped third-party components (lot diffusion 3)

mod dbs;
mod models;
mod compile;
mod perf;
mod weapons;
mod export;
mod report;
mod dashboard;
mod images;
mod i18n;
mod orbits;
mod notices;

use std::collections::BTreeSet;
use std::path::Path;
use storm_data::Base;

fn load(p: &str) -> Result<Base, String> { Base::load(Path::new(p)).map_err(|e| e.to_string()) }

/// Read a JSON base, check its format and key uniqueness, write it as a binary base.
fn import_json(src: &str, out: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(src).map_err(|e| format!("cannot read {src}: {e}"))?;
    let b: Base = serde_json::from_str(&text).map_err(|e| format!("invalid JSON base: {e}"))?;
    if b.format != storm_data::BASE_FORMAT {
        return Err(format!("base format {} not supported (expected {})", b.format, storm_data::BASE_FORMAT));
    }
    let mut seen = BTreeSet::new();
    let keys = b.platforms.iter().map(|p| &p.key).chain(b.sensors.iter().map(|s| &s.key)).chain(b.weapons.iter().map(|w| &w.key))
        .chain(b.formations.iter().map(|f| &f.key)).chain(b.comms.iter().map(|c| &c.key));
    for k in keys {
        if !seen.insert(k.clone()) { return Err(format!("duplicate key {k}")); }
    }
    std::fs::write(out, b.to_bytes()).map_err(|e| format!("cannot write {out}: {e}"))?;
    println!("{} platforms, {} sensors, {} weapons, {} formations, {} comms written to {out}",
        b.platforms.len(), b.sensors.len(), b.weapons.len(), b.formations.len(), b.comms.len());
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let r = match args.get(1).map(String::as_str) {
        Some("--version") | Some("-V") | Some("version") => { println!("storm-tools {}", storm_core::version_string()); Ok(()) }
        Some("export-json") if args.len() == 4 => load(&args[2]).and_then(|b| {
            let json = serde_json::to_string_pretty(&b).map_err(|e| e.to_string())?;
            std::fs::write(&args[3], json).map_err(|e| e.to_string())
        }),
        Some("import-json") if args.len() == 4 => import_json(&args[2], &args[3]),
        Some("export-sqlite") if args.len() == 4 => load(&args[2]).and_then(|b| export::sqlite(&b, Path::new(&args[3]))),
        Some("check") if args.len() == 3 => load(&args[2]).map(|b| {
            let (n, text) = export::checks(&b);
            print!("{text}");
            println!("{n} value(s) out of bounds");
        }),
        Some("report") if args.len() == 3 => load(&args[2]).map(|b| println!("{}", report::markdown(&b))),
        Some("show") if args.len() == 4 => load(&args[2]).map(|b| print!("{}", report::show(&b, &args[3]))),
        Some("symbols") if args.len() == 3 => load(&args[2]).map(|b| for p in &b.platforms {
            println!("{}\t{:?}\t{}\t{}\t{}", p.key, p.domain, p.class, storm_data::app6::sidc(p, false), p.name);
        }),
        Some("missing") if args.len() == 3 => load(&args[2]).map(|b| {
            for p in b.platforms.iter().filter(|p| p.domain != storm_data::Domain::Facility && (p.propulsion.is_none() || p.fuel.is_none())) {
                println!("{}\t{:?}\t{}\t{}\t{}\t{}", p.key, p.domain, p.class, p.propulsion.is_some(), p.fuel.is_some(), p.name);
            }
        }),
        Some("no-comms") if args.len() == 3 => load(&args[2]).map(|b| for p in b.platforms.iter().filter(|p| p.comms.is_empty()) {
            println!("{}\t{:?}\t{}\t{}\t{}", p.key, p.domain, p.nations.join(","), p.class, p.name);
        }),
        Some("dbs-check") if args.len() == 3 => {
            let c = dbs::check(Path::new(&args[2]));
            for e in &c.errors { eprintln!("{e}"); }
            for w in &c.warnings { eprintln!("warning: {w}"); }
            print!("{}", dbs::report(&c));
            if c.errors.is_empty() { Ok(()) } else { Err(format!("{} error(s)", c.errors.len())) }
        }
        Some("dbs-compile") if args.len() == 4 || args.len() == 5 => compile::compile(Path::new(&args[2])).and_then(|(base, report)| {
            std::fs::write(&args[3], base.to_bytes()).map_err(|e| format!("{}: {e}", args[3]))?;
            if let Some(r) = args.get(4) { std::fs::write(r, &report).map_err(|e| format!("{r}: {e}"))?; }
            println!("{}: {} platforms, {} sensors, {} weapons, {} comms, {} formations, {} satellite systems (elements not compiled: orbit file)", args[3],
                base.platforms.len(), base.sensors.len(), base.weapons.len(), base.comms.len(), base.formations.len(), base.satellites.len());
            Ok(())
        }),
        Some("dbs-orbits") if args.len() == 5 => orbits::write(Path::new(&args[2]), &args[3], Path::new(&args[4])).map(|(date, n, systems)| {
            println!("{}: {n} element set(s) of {systems} system(s), download of {date}", args[4]);
        }),
        Some("dbs-models") if args.len() == 2 => {
            for m in &models::MODELS { println!("{}\t{}", m.id, m.doc); }
            Ok(())
        }
        Some("dbs-compute") if args.len() == 3 || (args.len() == 4 && args[3] == "--all") => models::apply(Path::new(&args[2]), args.len() == 4).map(|(files, values)| {
            println!("{values} computed value(s), {files} file(s) changed");
        }),
        Some("dbs-report") if args.len() == 3 || args.len() == 4 => {
            let c = dbs::check(Path::new(&args[2]));
            let text = dbs::report(&c);
            match args.get(3) { Some(out) => std::fs::write(out, &text).map_err(|e| e.to_string()), None => { print!("{text}"); Ok(()) } }
        }
        Some("dbs-dashboard") if args.len() == 4 => dashboard::page(Path::new(&args[2])).and_then(|(html, raw, packed)| {
            std::fs::write(&args[3], &html).map_err(|e| format!("{}: {e}", args[3]))?;
            println!("{}: {} kB (data {} kB, compressed {} kB)", args[3], html.len() / 1000, raw / 1000, packed / 1000);
            Ok(())
        }),
        Some("dbs-credits") if args.len() == 3 || args.len() == 4 => images::credits(Path::new(&args[2])).and_then(|text| {
            match args.get(3) { Some(out) => std::fs::write(out, &text).map_err(|e| e.to_string()), None => { print!("{text}"); Ok(()) } }
        }),
        Some("dbs-images") if args.len() == 4 => images::export(Path::new(&args[2]), Path::new(&args[3])).map(|(n, b)| {
            println!("{}: {n} images, {} kB, index.json", args[3], b / 1000);
        }),
        Some("third-party-notices") if args.len() == 4 => notices::build(Path::new(&args[2])).and_then(|(text, s)| {
            std::fs::write(&args[3], text).map_err(|e| format!("cannot write {}: {e}", args[3]))?;
            println!("{}: {} Rust crates, {} JavaScript packages, {} fonts", args[3], s.crates, s.js, s.fonts);
            for (lic, n) in &s.by_license { println!("  {n:4}  {lic}"); }
            if s.flagged.is_empty() { println!("no copyleft or unknown licence"); }
            for f in &s.flagged { println!("CHECK: {f}"); }
            Ok(())
        }),
        _ => Err("usage: storm-tools export-json <base.bin> <base.json> | import-json <base.json> <base.bin> | export-sqlite <base.bin> <base.db3> \
                  | check <base.bin> | report <base.bin> | show <base.bin> <name> | symbols <base.bin> | missing <base.bin> | no-comms <base.bin> | dbs-check <storm-dbs> | dbs-report <storm-dbs> [report.md] | dbs-compute <storm-dbs> [--all] | dbs-compile <storm-dbs> <out.bin> [gaps.md] | dbs-dashboard <storm-dbs> <out.html> | dbs-credits <storm-dbs> [credits.md] | dbs-images <storm-dbs> <out-dir> | dbs-models | third-party-notices <storm> <out.txt>".into()),
    };
    if let Err(e) = r { eprintln!("error: {e}"); std::process::exit(1); }
}
