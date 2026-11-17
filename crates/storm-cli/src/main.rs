//! `storm` — headless mode. Usage:
//!   storm bench [units] [seconds] [calm]   reference scenario, prints compression and state hash
//!   storm base <storm-base.bin>            load a compiled equipment base and time it
//!   storm version

use storm_core::bench::{Bench, BenchConfig};
use storm_core::time::TICK_S;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("bench") => {
            let units = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2000);
            let seconds: f64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(600.0);
            let combat = args.get(4).map(String::as_str) != Some("calm");
            let mut b = Bench::new(BenchConfig { units, combat, ..Default::default() });
            let ticks = (seconds / TICK_S) as u64;
            #[allow(clippy::disallowed_methods)] // wall clock is fine outside the simulation
            let t0 = std::time::Instant::now();
            for _ in 0..ticks { b.step(); }
            let wall = t0.elapsed().as_secs_f64();
            let r = b.report();
            println!("units={units} seconds={seconds} combat={combat} threads={} wall={wall:.2}s compression={:.1}x launches={} hits={} detections={} alive={} in_flight={}",
                rayon::current_num_threads(), seconds / wall, r.launches, r.hits, r.detections, r.alive, r.missiles_in_flight);
            println!("hash={:016x}", r.hash);
        }
        Some("base") if args.len() == 3 => {
            #[allow(clippy::disallowed_methods)] // wall clock is fine outside the simulation
            let t0 = std::time::Instant::now();
            match storm_data::Base::load(std::path::Path::new(&args[2])) {
                Ok(b) => println!("base loaded in {:.3}s: {} platforms, {} sensors, {} weapons ({} {})",
                    t0.elapsed().as_secs_f64(), b.platforms.len(), b.sensors.len(), b.weapons.len(), b.theatre, b.year),
                Err(e) => { eprintln!("{e}"); std::process::exit(1); }
            }
        }
        Some("version") | None => println!("{}", storm_core::version_string()),
        Some(other) => { eprintln!("unknown command: {other}"); std::process::exit(2); }
    }
}
