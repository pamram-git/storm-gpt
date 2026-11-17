//! `storm-tools` — data preparation chain (lot P0).
//!
//!   storm-tools build-base <db3k.db3> <spmbt.db3> <xref.db3> <corrections.toml> <out-dir>
//!                                                             import, merge, compile, report
//!   storm-tools report <base.bin>                             coverage report of a compiled base
//!
//! Source databases are never modified (opened read-only) and never stored in the repository.

mod import;
mod merge;
mod report;

use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let r = match args.get(1).map(String::as_str) {
        Some("build-base") if args.len() == 7 => import::build(Path::new(&args[2]), Path::new(&args[3]), Path::new(&args[4]), Path::new(&args[5]), Path::new(&args[6])),
        Some("report") if args.len() == 3 => storm_data::Base::load(Path::new(&args[2]))
            .map(|b| println!("{}", report::markdown(&b)))
            .map_err(|e| e.to_string()),
        _ => Err("usage: storm-tools build-base <db3k.db3> <spmbt.db3> <xref.db3> <corrections.toml> <out-dir> | report <base.bin>".into()),
    };
    if let Err(e) = r { eprintln!("error: {e}"); std::process::exit(1); }
}
