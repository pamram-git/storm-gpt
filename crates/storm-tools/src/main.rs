//! `storm-tools` — data preparation chain (lot P0).
//!
//!   storm-tools build-base <db3k.db3> <spmbt.db3> <xref.db3> <corrections.toml> <out-dir>
//!                                                             import, merge, compile, report
//!   storm-tools report <base.bin>                             coverage report of a compiled base
//!   storm-tools show <base.bin> <name>                        full record(s) with source and confidence
//!   storm-tools symbols <base.bin>                            APP-6 / 2525C code of every platform (tab-separated)
//!   storm-tools missing <base.bin>                            platforms without propulsion or fuel (tab-separated)
//!   storm-tools no-comms <base.bin>                           platforms without any communication means (tab-separated)
//!
//! Source databases are never modified (opened read-only) and never stored in the repository.

mod armes;
mod comms;
mod export;
mod import;
mod kinematics;
mod merge;
mod recal;
mod report;
mod templates;

use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let r = match args.get(1).map(String::as_str) {
        Some("build-base") if args.len() == 7 => import::build(Path::new(&args[2]), Path::new(&args[3]), Path::new(&args[4]), Path::new(&args[5]), Path::new(&args[6])),
        Some("report") if args.len() == 3 => storm_data::Base::load(Path::new(&args[2]))
            .map(|b| println!("{}", report::markdown(&b)))
            .map_err(|e| e.to_string()),
        Some("show") if args.len() == 4 => storm_data::Base::load(Path::new(&args[2]))
            .map(|b| print!("{}", report::show(&b, &args[3])))
            .map_err(|e| e.to_string()),
        Some("symbols") if args.len() == 3 => storm_data::Base::load(Path::new(&args[2]))
            .map(|b| for p in &b.platforms {
                println!("{}\t{:?}\t{}\t{}\t{}\t{}", p.key, p.domain, p.class, p.db3k_type.unwrap_or(0), storm_data::app6::sidc(p, false), p.name);
            })
            .map_err(|e| e.to_string()),
        Some("missing") if args.len() == 3 => storm_data::Base::load(Path::new(&args[2]))
            .map(|b| for p in b.platforms.iter().filter(|p| p.domain != storm_data::Domain::Facility && (p.propulsion.is_none() || p.fuel.is_none())) {
                println!("{}\t{:?}\t{}\t{}\t{}\t{}", p.key, p.domain, p.class, p.propulsion.is_some(), p.fuel.is_some(), p.name);
            })
            .map_err(|e| e.to_string()),
        Some("no-comms") if args.len() == 3 => storm_data::Base::load(Path::new(&args[2]))
            .map(|b| for p in b.platforms.iter().filter(|p| p.comms.is_empty()) {
                println!("{}\t{:?}\t{}\t{}\t{}", p.key, p.domain, p.nations.join(","), p.class, p.name);
            })
            .map_err(|e| e.to_string()),
        _ => Err("usage: storm-tools build-base <db3k.db3> <spmbt.db3> <xref.db3> <corrections.toml> <out-dir> | report <base.bin> | show <base.bin> <name> | symbols <base.bin> | missing <base.bin> | no-comms <base.bin>".into()),
    };
    if let Err(e) = r { eprintln!("error: {e}"); std::process::exit(1); }
}
