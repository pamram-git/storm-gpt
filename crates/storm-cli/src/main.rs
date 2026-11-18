//! `storm` — headless mode. Usage:
//!   storm bench [units] [seconds] [calm]   reference scenario, prints compression and state hash
//!   storm base <storm-base.bin>            load a compiled equipment base and time it
//!   storm run <base.bin> [units] [minutes] [save.sav]   reference scenario from the base, optional final save
//!   storm demo <base.bin> [units] [minutes]          end-of-lot P1 demonstration: run, save at mid-course,
//!                                                    resume, replay; compares fingerprints and times each step
//!   storm range <base.bin> <name>                    ferry range of the matching aircraft (P3.2 flight model),
//!                                                    low level and at the best band, against data/validation-ranges.toml
//!   storm version

use storm_scenario as scenario;

use std::path::Path;
use storm_core::bench::{Bench, BenchConfig};
use storm_core::engine::save::Snapshot;
use storm_core::engine::Engine;
use storm_core::time::{Tick, TICK_S};

#[allow(clippy::disallowed_methods)] // wall clock is fine outside the simulation
fn now() -> std::time::Instant { std::time::Instant::now() }

fn load_base(p: &str) -> storm_data::Base {
    storm_data::Base::load(Path::new(p)).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) })
}

fn arg<T: std::str::FromStr>(args: &[String], i: usize, default: T) -> T { args.get(i).and_then(|s| s.parse().ok()).unwrap_or(default) }

/// Run to `end`, returning wall seconds.
fn timed_run(e: &mut Engine, end: Tick) -> f64 { let t0 = now(); e.run_until(end); t0.elapsed().as_secs_f64() }

fn run(args: &[String]) -> Result<(), String> {
    let base = load_base(&args[2]);
    let (units, minutes): (usize, f64) = (arg(args, 3, 2000), arg(args, 4, 60.0));
    let t0 = now();
    let mut e = scenario::build(&base, units, 0x5702_2026)?;
    let setup = t0.elapsed().as_secs_f64();
    let end = Tick((minutes * 60.0 / TICK_S) as u64);
    let wall = timed_run(&mut e, end);
    let st = e.stats();
    println!("units={units} simulated={minutes} min threads={} setup={setup:.3}s wall={wall:.2}s compression={:.1}x orders={} arrivals={}",
        rayon::current_num_threads(), minutes * 60.0 / wall, st.orders_applied, st.arrivals);
    println!("fingerprint={:016x}", e.fingerprint());
    if let Some(p) = args.get(5) {
        let bytes = e.snapshot().to_bytes();
        std::fs::write(p, &bytes).map_err(|x| x.to_string())?;
        println!("saved {} ({} KiB)", p, bytes.len() / 1024);
    }
    Ok(())
}

fn range(args: &[String]) -> Result<(), String> {
    let base = load_base(&args[2]);
    let needle = args[3].to_lowercase();
    for p in base.platforms.iter().filter(|p| p.name.to_lowercase().contains(&needle)) {
        let Some(m) = scenario::models::air_model(p) else { println!("{} [{}]: no flight model", p.name, p.key); continue };
        let (lo, tlo) = scenario::models::ferry_range(&m, 300.0);
        let best = m.bands.iter().map(|b| (b.mid.max(300.0), scenario::models::ferry_range(&m, b.mid.max(300.0))))
            .max_by(|a, b| a.1 .0.total_cmp(&b.1 .0)).expect("a model has bands");
        println!("{} [{}] {:?} fuel {:.0} kg dry {:.0} kg n {:.1} — low level {:.0} km ({:.1} h) — best {:.0} m: {:.0} km ({:.1} h)",
            p.name, p.key, m.wing, m.fuel_max, m.dry_mass, m.n_max, lo / 1000.0, tlo / 3600.0, best.0, best.1 .0 / 1000.0, best.1 .1 / 3600.0);
    }
    Ok(())
}

fn demo(args: &[String]) -> Result<(), String> {
    let base = load_base(&args[2]);
    let (units, minutes): (usize, f64) = (arg(args, 3, 2000), arg(args, 4, 60.0));
    let end = Tick((minutes * 60.0 / TICK_S) as u64);
    let mid = Tick(end.0 / 2);
    let seed = 0x5702_2026;
    println!("STORM P1 demonstration: {units} units from the base, {minutes} simulated minutes, {} threads", rayon::current_num_threads());

    // 1. Continuous run.
    let mut a = scenario::build(&base, units, seed)?;
    let initial = a.snapshot();
    let wall = timed_run(&mut a, end);
    let fa = a.fingerprint();
    println!("1. continuous run   : {wall:.2}s wall, compression {:.1}x, fingerprint {fa:016x}", minutes * 60.0 / wall);

    // 2. Run to mid-course, save (copy between two ticks + background-able serialisation/write), resume.
    let mut b = scenario::build(&base, units, seed)?;
    b.run_until(mid);
    let t0 = now();
    let snap = b.snapshot();
    let pause = t0.elapsed().as_secs_f64();
    let t1 = now();
    let bytes = snap.to_bytes();
    let path = std::env::temp_dir().join("storm-p1-demo.sav");
    std::fs::write(&path, &bytes).map_err(|x| x.to_string())?;
    let write = t1.elapsed().as_secs_f64();
    let t2 = now();
    let loaded = Snapshot::from_bytes(&std::fs::read(&path).map_err(|x| x.to_string())?).map_err(|x| x.to_string())?;
    let mut b = Engine::from_snapshot(&loaded)?;
    let load = t2.elapsed().as_secs_f64();
    b.run_until(end);
    let fb = b.fingerprint();
    println!("2. save at {:.0} min : game paused {:.1} ms, compress+write {:.1} ms ({} KiB), reload {:.1} ms; resumed fingerprint {fb:016x} {}",
        mid.seconds() / 60.0, pause * 1e3, write * 1e3, bytes.len() / 1024, load * 1e3, if fb == fa { "= continuous" } else { "DIFFERENT" });

    // 3. Replay from the initial image and the journal, with key frames.
    let t3 = now();
    let (r, c) = storm_core::engine::save::Replay::build(initial, a.journal().to_vec(), end)?;
    let replay = t3.elapsed().as_secs_f64();
    let fc = c.fingerprint();
    println!("3. replay           : {replay:.2}s, {} key frames, fingerprint {fc:016x} {}", r.keyframes().len(), if fc == fa { "= continuous" } else { "DIFFERENT" });
    let seek_at = Tick(end.0 * 3 / 4);
    let t4 = now();
    let s = r.seek(seek_at)?;
    println!("   seek to {:.0} min : {:.2}s (from the nearest key frame), tick {}", seek_at.seconds() / 60.0, t4.elapsed().as_secs_f64(), s.tick().0);
    let _ = std::fs::remove_file(&path);
    if fa == fb && fa == fc { println!("RESULT: identical bit for bit (continuous = resume = replay)"); Ok(()) }
    else { Err("fingerprints differ".into()) }
}

/// `storm terrain <dir> <lat> <lon>` or `storm terrain <dir> check <checkpoints.csv>`.
fn terrain(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let t = storm_geo::terrain::Terrain::open(&args[2], 2000)?;
    if args.get(3).map(String::as_str) == Some("check") {
        let csv = std::fs::read_to_string(args.get(4).ok_or("missing checkpoints.csv")?)?;
        let (mut n, mut worst, mut missing) = (0usize, 0.0f64, 0usize);
        let t0 = now();
        for line in csv.lines().skip(1) {
            let f: Vec<&str> = line.split(',').collect();
            let (level, lat, lon, want): (u8, f64, f64, f64) = (f[0].parse()?, f[1].parse()?, f[2].parse()?, f[3].parse()?);
            match t.height_at(level, lat, lon) {
                Some(h) => { worst = worst.max((h - want).abs()); n += 1; }
                None => missing += 1,
            }
        }
        let cold = t0.elapsed().as_secs_f64() * 1e6 / n.max(1) as f64;
        // Second pass: tiles already decoded, cost of the interpolation itself.
        let t1 = now();
        let mut sum = 0.0;
        for _ in 0..100 {
            for line in csv.lines().skip(1) {
                let f: Vec<&str> = line.split(',').collect();
                sum += t.height_at(f[0].parse()?, f[1].parse()?, f[2].parse()?).unwrap_or(0.0);
            }
        }
        let warm = t1.elapsed().as_secs_f64() * 1e6 / (100 * n.max(1)) as f64;
        println!("levels {:?}: {n} points checked, {missing} not covered, worst difference {worst:.6} m", t.levels());
        println!("cost per point: {cold:.1} µs cold (tile read + inflate), {warm:.2} µs warm incl. CSV parsing (checksum {sum:.0})");
        // Tolerance: the CSV rounds coordinates to 1e-9 degree (0.1 mm), heights to 1e-6 m.
        if worst > 1e-3 || missing > 0 { return Err("terrain check failed".into()); }
        println!("RESULT: Rust reader = Python reference");
        return Ok(());
    }
    let lat: f64 = args.get(3).ok_or("missing lat")?.parse()?;
    let lon: f64 = args.get(4).ok_or("missing lon")?.parse()?;
    for &l in t.levels() {
        match t.height_at(l, lat, lon) {
            Some(h) => println!("L{l}: {h:.2} m"),
            None => println!("L{l}: not covered"),
        }
    }
    println!("height: {:.2} m", t.height(lat, lon));
    Ok(())
}

/// `storm los <terrain> <lat1> <lon1> <agl1> <lat2> <lon2> <agl2> [k]`: heights above the visible surface.
fn los(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    use storm_geo::los::{above_surface, line_of_sight, lowest_visible_altitude, surface, LosParams};
    let t = storm_geo::terrain::Terrain::open(&args[2], 4000)?;
    let v: Vec<f64> = args[3..9].iter().map(|s| s.parse()).collect::<Result<_, _>>()?;
    let mut p = LosParams::default();
    if let Some(k) = args.get(9) { p.k = k.parse()?; }
    let a = above_surface(&t, v[0], v[1], v[2]);
    let b = above_surface(&t, v[3], v[4], v[5]);
    let t0 = now();
    let r = line_of_sight(&t, a, b, p);
    let first = t0.elapsed().as_secs_f64() * 1e3;
    let t1 = now();
    let need = lowest_visible_altitude(&t, a, b.lat, b.lon, p);
    let second = t1.elapsed().as_secs_f64() * 1e3;
    println!("A {:.5} {:.5}: surface {:.1} m, eye {:.1} m | B {:.5} {:.5}: surface {:.1} m, target {:.1} m | distance {:.2} km, k = {:.3}, step {} m",
        a.lat, a.lon, surface(&t, a.lat, a.lon), a.alt, b.lat, b.lon, surface(&t, b.lat, b.lon), b.alt, r.distance / 1000.0, p.k, p.step);
    match r.obstacle {
        Some(o) => println!("{}: clearance {:.1} m, limiting point at {:.2} km ({:.5} {:.5}, surface {:.1} m)",
            if r.visible { "VISIBLE" } else { "MASKED" }, r.clearance, o.distance / 1000.0, o.lat, o.lon, o.surface),
        None => println!("VISIBLE (shorter than one step)"),
    }
    println!("lowest visible altitude over B: {need:.1} m above sea level ({:.1} m above the surface)", need - surface(&t, b.lat, b.lon));
    println!("time: {first:.2} ms (cold), {second:.2} ms (warm)");
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("bench") => {
            let units = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2000);
            let seconds: f64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(600.0);
            let combat = args.get(4).map(String::as_str) != Some("calm");
            let mut b = Bench::new(BenchConfig { units, combat, ..Default::default() });
            let ticks = (seconds / TICK_S) as u64;
            let t0 = now();
            for _ in 0..ticks { b.step(); }
            let wall = t0.elapsed().as_secs_f64();
            let r = b.report();
            println!("units={units} seconds={seconds} combat={combat} threads={} wall={wall:.2}s compression={:.1}x launches={} hits={} detections={} alive={} in_flight={}",
                rayon::current_num_threads(), seconds / wall, r.launches, r.hits, r.detections, r.alive, r.missiles_in_flight);
            println!("hash={:016x}", r.hash);
        }
        Some("base") if args.len() == 3 => {
            let t0 = now();
            match storm_data::Base::load(std::path::Path::new(&args[2])) {
                Ok(b) => println!("base loaded in {:.3}s: {} platforms, {} sensors, {} weapons ({} {})",
                    t0.elapsed().as_secs_f64(), b.platforms.len(), b.sensors.len(), b.weapons.len(), b.theatre, b.year),
                Err(e) => { eprintln!("{e}"); std::process::exit(1); }
            }
        }
        Some("run") if args.len() >= 3 => if let Err(e) = run(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("demo") if args.len() >= 3 => if let Err(e) = demo(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("los") if args.len() >= 9 => if let Err(e) = los(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("terrain") if args.len() >= 4 => if let Err(e) = terrain(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("range") if args.len() >= 4 => if let Err(e) = range(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("version") | None => println!("{}", storm_core::version_string()),
        Some(other) => { eprintln!("unknown command: {other}"); std::process::exit(2); }
    }
}
