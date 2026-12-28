//! `storm` — headless mode. Usage:
//!   storm bench [units] [seconds] [calm] [--seed <n>]   reference scenario, prints compression and state hash
//!   storm base <storm-base.bin>            load a compiled equipment base and time it
//!   storm run <base.bin> [units] [minutes] [save.sav] [--seed <n>]   reference scenario from the base, optional final save
//!                                                    (STORM_GEO=<theatre folder>: ground vehicles on real relief and land cover)
//!   storm demo <base.bin> [units] [minutes] [--seed <n>]   end-of-lot P1 demonstration: run, save at mid-course,
//!                                                    resume, replay; compares fingerprints and times each step
//!                                                    (bench, run, demo: --seed replaces the reference seed 0x57022026, F-172)
//!   storm range <base.bin> <name>                    ferry range of the matching aircraft (P3.2 flight model),
//!                                                    low level and at the best band, against data/validation-ranges.toml
//!   storm calibrate <base.bin> <validation-ranges.toml>  fuel flow factors fitted on the calibration
//!                                                    aircraft, and the check of every reference (markdown)
//!   storm endurance <base.bin> <validation-ships.toml>  ship and submarine endurance against published figures
//!   storm land <theatre> <lat> <lon> [...]          surface, bare earth, land cover and ground surface at points
//!   storm ocean <file.stoc> <month> <lat> <lon>      sound speed, temperature and salinity profile
//!   storm scenario <base.bin> <scenario.toml> [minutes] [--seed <n>]   run a TOML scenario headless and report (STORM_GEO for land data);
//!                                                    --seed replaces the scenario's seed (F-172)
//!   storm kinematics <base.bin>                      engine range of the key missiles against their published range (P5.3)
//!   storm roads-build <vector.pmtiles> <roads.bin> <lon0> <lat0> <lon1> <lat1>   road network of an area from the
//!                                                    Protomaps basemap (P6.2): extraction, statistics, file
//!   storm roads <roads.bin> <lat0> <lon0> <lat1> <lon1> [tracked|wheeled] [km/h] [tonnes]   fastest route between two points
//!   storm formations <base.bin> <text|nation>        imported formations of the base and their vehicles (P6.3)
//!   storm tl-build <theatre> <season 0-3|all> <lat0> <lon0> <lat1> <lon1> [max depth m, default 300]
//!                                                    precomputed sonar transmission-loss tables of an area
//!                                                    (decision of P, 21/11/2026), merged into ocean/<sea>-sound.stl
//!   storm strike-bench <base.bin> [trials]          strike bench: munition families against sites, troops, tanks, ship (P10.91)
//!   storm intel <base.bin> <scenario.toml> [hours] [priority] [json blue|red]   imaging requests of both sides over the other's units, products (P11.4)
//!   storm passes <base.bin> <scenario.toml> [hours] [csv|orbits|json [god|blue|red] [minutes]]   satellites of the scenario and their passes over the theatre (P11.2)
//!   storm weather <scenario.toml> <minutes> <lon0> <lat0> <lon1> <lat1> [nx ny bx by]   weather field of the scenario as JSON (P15)
//!   storm version

use storm_scenario as scenario;
mod strike_bench;
mod contacts;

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

/// Ocean climatologies of a data folder (`ocean/*-sound.stoc`: Baltic, Black Sea…), with their
/// precomputed transmission-loss tables (`ocean/*-sound.stl`) when present.
fn attach_ocean(e: &mut storm_core::engine::Engine, dir: &str) -> Result<bool, String> {
    if storm_geo::ocean::Oceans::files(dir, "stoc").is_empty() { return Ok(false); }
    let oceans = storm_geo::ocean::Oceans::open_dir(dir)?;
    println!("seas: {}", oceans.names().join(", "));
    e.set_ocean(std::sync::Arc::new(oceans));
    let mut tables = storm_geo::ocean::Oceans::files(dir, "stl");
    tables.sort();
    for tl in tables {
        if let Ok(b) = std::fs::read(&tl) {
            match e.acoustics().import(&b) { Ok(n) => println!("sonar tables: {n} precomputed ({})", tl.display()), Err(x) => eprintln!("{}: {x} (tables computed on demand)", tl.display()) }
        }
    }
    Ok(true)
}

/// storm tl-build: precomputes the transmission-loss tables of every sea cell of an area, for
/// the depths in 10 m steps down to the sea floor (or `max depth`), the seasons (winter, spring,
/// summer, autumn) and the three stored sea states; merges them into the tables of the sea that
/// covers the centre of the area (`ocean/baltic-sound.stl`, `ocean/black-sea-sound.stl`…).
fn tl_build(args: &[String]) -> Result<(), String> {
    use storm_core::engine::sense::{Acoustics, TL_CELL};
    use storm_core::math::DEG;
    let dir = &args[2];
    let seasons: Vec<u8> = if args[3] == "all" { (0..4).collect() } else { vec![args[3].parse::<u8>().ok().filter(|s| *s < 4).ok_or("season: 0 (winter) to 3 (autumn), or all")?] };
    let (la0, lo0, la1, lo1): (f64, f64, f64, f64) = (arg(args, 4, 54.0), arg(args, 5, 13.0), arg(args, 6, 60.0), arg(args, 7, 24.0));
    // Only the sea that covers the centre of the area: its own file, its own tables.
    let seas = storm_geo::ocean::Oceans::open_dir(dir)?;
    let (sea, _) = seas.sea_at((la0 + la1) / 2.0, (lo0 + lo1) / 2.0).ok_or("no sea climatology covers the centre of the area")?;
    let oc = std::path::Path::new(dir).join("ocean").join(format!("{sea}-sound.stoc"));
    println!("sea: {sea} ({})", oc.display());
    let ocean = std::sync::Arc::new(storm_geo::ocean::Ocean::open(&oc)?);
    let ac = Acoustics::new(ocean.clone());
    let out = oc.with_extension("stl");
    if let Ok(b) = std::fs::read(&out) { println!("existing tables: {}", ac.import(&b)?); }
    let zmax: f64 = arg(args, 8, 300.0);
    let cell = |deg: f64| (deg * DEG / TL_CELL).floor() as i32;
    let mut keys = Vec::new();
    let mut cells = 0usize;
    for &season in &seasons {
        for i in cell(la0.min(la1))..=cell(la0.max(la1)) {
            for j in cell(lo0.min(lo1))..=cell(lo0.max(lo1)) {
                let k = ac.cell_keys((i, j), season, zmax);
                if !k.is_empty() { cells += 1; }
                keys.extend(k);
            }
        }
    }
    keys.sort_unstable();
    keys.dedup();
    println!("{} distinct profiles for {cells} sea cells × seasons", ac.profiles());
    println!("{} tables wanted", keys.len());
    let t0 = now();
    let n = ac.precompute(&keys);
    let bytes = ac.export();
    let tmp = out.with_extension("stl.tmp");
    std::fs::write(&tmp, &bytes).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &out).map_err(|e| format!("{}: {e}", out.display()))?;
    println!("{n} tables computed in {:.1} s; {} tables in {} ({:.1} MB)", t0.elapsed().as_secs_f64(), ac.tables(), out.display(), bytes.len() as f64 / 1e6);
    Ok(())
}

/// Run to `end`, returning wall seconds.
fn timed_run(e: &mut Engine, end: Tick) -> f64 { let t0 = now(); e.run_until(end); t0.elapsed().as_secs_f64() }

/// Runs to `end` in 1 % slices and prints the progress on stderr (the fingerprint is unchanged:
/// `run_until` is a plain tick loop, so slicing it changes nothing). `label` names the phase.
fn run_with_progress(e: &mut Engine, end: Tick, label: &str) {
    use std::io::Write;
    let start = e.tick().0;
    let span = end.0.saturating_sub(start).max(1);
    let t0 = now();
    let mut last = 0u64;
    for k in 1..=100u64 {
        e.run_until(Tick(start + span * k / 100));
        let el = t0.elapsed().as_secs_f64();
        let pct = k as f64;
        // One line every 2 % (and the last), overwritten in place.
        if k - last >= 2 || k == 100 {
            last = k;
            let eta = el * (100.0 - pct) / pct;
            eprint!("\r   {label} : {pct:3.0} %  ({} / {} min simulated, {:.0} s elapsed, about {:.0} s left)   ",
                (e.tick().seconds() / 60.0).round(), (end.seconds() / 60.0).round(), el, eta);
            let _ = std::io::stderr().flush();
        }
    }
    eprintln!();
}

/// Road networks of the theatre folder (`roads/*.bin`, lots P6.2 and P10.114), when present.
fn load_roads(dir: &str) -> Result<Option<std::sync::Arc<storm_core::roads::RoadNet>>, String> {
    let t0 = now();
    let Some(d) = storm_geo::roads::load_dir(dir).map_err(|e| e.to_string())? else { return Ok(None) };
    let net = storm_core::roads::RoadNet::new(d);
    println!("roads: {}/roads ({} sections, {:.1} s)", dir, net.data.sections.len(), t0.elapsed().as_secs_f64());
    Ok(Some(std::sync::Arc::new(net)))
}

fn run(args: &[String]) -> Result<(), String> {
    let (args, seed) = split_seed(args)?;
    let args = &args[..];
    if args.len() < 3 { return Err("a base file is expected (storm run|demo <base.bin> …)".into()); }
    let base = load_base(&args[2]);
    let (units, minutes): (usize, f64) = (arg(args, 3, 2000), arg(args, 4, 60.0));
    let t0 = now();
    let seed = seed.unwrap_or(REFERENCE_SEED);
    println!("seed {seed}");
    let mut e = scenario::build(&base, units, seed)?;
    // Optional land data for ground vehicles: STORM_GEO = theatre folder (terrain/, bare/, landcover/).
    if let Ok(dir) = std::env::var("STORM_GEO") {
        let g = storm_geo::land::GeoLand::open(&dir, 2048).map_err(|e| format!("{dir}: {e}"))?;
        println!("land: {dir} (bare earth {}, land cover {})", g.has_bare(), g.has_cover());
        e.set_land(std::sync::Arc::new(g));
        e.settle_ground();
        if attach_ocean(&mut e, &dir)? { println!("ocean: {dir}/ocean"); }
        if let Some(r) = load_roads(&dir)? { e.set_roads(r); }
    }
    let setup = t0.elapsed().as_secs_f64();
    let end = Tick((minutes * 60.0 / TICK_S) as u64);
    let wall = timed_run(&mut e, end);
    let st = e.stats();
    println!("sonar tables: {}", e.sonar_tables());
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

#[derive(serde::Deserialize)]
struct Refs { reserve: f64, aircraft: Vec<RefAircraft> }
#[derive(serde::Deserialize)]
struct RefAircraft { key: String, name: String, role: String, high: f64, low: Option<f64>, source: String }

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n == 0 { f64::NAN } else if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

fn calibrate(args: &[String]) -> Result<(), String> {
    let base = load_base(&args[2]);
    let refs: Refs = toml::from_str(&std::fs::read_to_string(&args[3]).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let (mut hi, mut lo) = (Vec::new(), Vec::new());
    let mut rows = Vec::new();
    for r in &refs.aircraft {
        let p = base.platform(&r.key).ok_or(format!("{}: {} not in the base", r.name, r.key))?;
        let m = scenario::models::air_model_with(p, base.physics.get(&p.key)).ok_or(format!("{}: no flight model", r.name))?;
        let raw = storm_core::flight::AirModel { flow_factor: (1.0, 1.0), ..m.clone() };
        // Range scales as 1 / flow factor: the raw ratio is the factor that would fit this aircraft.
        let (_, raw_hi, _) = scenario::models::best_range(&raw, refs.reserve);
        let raw_lo = scenario::models::ferry_range(&raw, 300.0, refs.reserve).0;
        if r.role == "calibration" {
            hi.push(raw_hi / 1000.0 / r.high);
            if let Some(l) = r.low { lo.push(raw_lo / 1000.0 / l); }
        }
        let (_, d_hi, _) = scenario::models::best_range(&m, refs.reserve);
        let d_lo = scenario::models::ferry_range(&m, 300.0, refs.reserve).0;
        let pct = |d: f64, pub_km: f64| 100.0 * (d / 1000.0 / pub_km - 1.0);
        let lo_txt = r.low.map(|l| format!("{:.0} | {l:.0} | {:+.0} %", d_lo / 1000.0, pct(d_lo, l))).unwrap_or("— | — | —".into());
        rows.push(format!("| {} | {} | {:.0} | {:.0} | {:.0} | {:+.0} % | {lo_txt} | {} |", r.name, r.role, raw_hi / 1000.0, d_hi / 1000.0, r.high, pct(d_hi, r.high), r.source));
    }
    println!("Suggested jet fuel flow factors (median of the calibration aircraft): sea level {:.2}, high altitude {:.2}", median(lo), median(hi));
    println!("Factors in use: {:?}, reserve {:.0} %\n", scenario::models::JET_FLOW_FACTOR, refs.reserve * 100.0);
    println!("| Avion | Rôle | Brut haut (km) | STORM haut (km) | Publié (km) | Écart | STORM bas (km) | Publié bas (km) | Écart bas | Source |");
    println!("|---|---|---|---|---|---|---|---|---|---|");
    for r in rows { println!("{r}"); }
    Ok(())
}

#[derive(serde::Deserialize)]
struct ShipRefs { ship: Vec<ShipRef> }
#[derive(serde::Deserialize)]
struct ShipRef { key: String, name: String, speed: f64, depth: f64, distance: f64, source: String }

/// Radars whose name contains the needle: imported range, reference range used (published or
/// global factor) and ranges at 50 % per scan against 1, 5 and 100 m² (lot P4.3).
fn radar(args: &[String]) -> Result<(), String> {
    let base = load_base(&args[2]);
    let needle = args[3].to_lowercase();
    println!("| Radar | Clé | Base (km) | Référence | 1 m² | 5 m² | 100 m² |\n|---|---|---|---|---|---|---|");
    for s in base.sensors.iter().filter(|s| s.name.to_lowercase().contains(&needle)) {
        let Some(m) = scenario::models::sensor_model(s) else { continue };
        let Some(rp) = m.radar else { continue };
        let src = if s.reference_range.is_some() { "publiée" } else { "facteur global" };
        println!("| {} | {} | {:.0} | {} | {:.0} | {:.0} | {:.0} |", s.name, s.key, m.range_max / 1000.0, src,
            rp.range_at(0.5, 1.0) / 1000.0, rp.range_at(0.5, 5.0) / 1000.0, rp.range_at(0.5, 100.0) / 1000.0);
    }
    // Leave-one-out check of the global factor on the published radars.
    let refs: Vec<(String, f64, f64)> = base.sensors.iter().filter_map(|s| Some((s.name.clone(), s.reference_range.as_ref()?.value, s.range_max.as_ref()?.value))).collect();
    if refs.len() > 2 {
        println!("\nFacteur global, validation croisée (chaque radar prédit par la médiane des autres) :");
        for (i, (n, r5, rdb)) in refs.iter().enumerate() {
            let others: Vec<f64> = refs.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, x)| x.1 / x.2).collect();
            let f = median(others);
            println!("  {n}: prédit {:.0} km, publié {:.0} km ({:+.0} %)", f * rdb / 1000.0, r5 / 1000.0, 100.0 * (f * rdb / r5 - 1.0));
        }
    }
    Ok(())
}

/// Ground models of the platforms whose name contains the needle: fuel, table, road range.
fn ground(args: &[String]) -> Result<(), String> {
    let base = load_base(&args[2]);
    let needle = args[3].to_lowercase();
    for p in base.platforms.iter().filter(|p| p.name.to_lowercase().contains(&needle)) {
        let Some(m) = scenario::models::ground_model(p) else { continue };
        let rows: Vec<String> = m.rows.iter().map(|r| format!("{:.0} km/h {:.1} kg/h", r.0 * 3.6, r.1 * 3600.0)).collect();
        let v = m.road_speed * 0.7;
        let range = if m.flow(v) > 0.0 { m.fuel_max / m.flow(v) * v / 1000.0 } else { f64::INFINITY };
        println!("{} [{}] {} road {:.0} km/h fuel {:.0} kg — {} — range at {:.0} km/h: {:.0} km",
            p.name, p.key, if m.tracked { "tracked" } else { "wheeled" }, m.road_speed * 3.6, m.fuel_max, rows.join(", "), v * 3.6, range);
    }
    Ok(())
}

fn endurance(args: &[String]) -> Result<(), String> {
    let base = load_base(&args[2]);
    let refs: ShipRefs = toml::from_str(&std::fs::read_to_string(&args[3]).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    println!("| Navire | Vitesse (nd) | Immersion (m) | STORM (nq) | Publié (nq) | Écart | Source |\n|---|---|---|---|---|---|---|");
    for r in &refs.ship {
        let p = base.platform(&r.key).ok_or(format!("{}: {} not in the base", r.name, r.key))?;
        let m = scenario::models::sea_model(p).ok_or(format!("{}: no sea model", r.name))?;
        let kt = 1852.0 / 3600.0;
        match scenario::models::endurance(&m, r.speed * kt, r.depth) {
            Some(d) => println!("| {} | {} | {} | {:.1} | {} | {:+.0} % | {} |", r.name, r.speed, r.depth, d / 1852.0, r.distance, 100.0 * (d / 1852.0 / r.distance - 1.0), r.source),
            None => println!("| {} | {} | {} | vitesse hors table | {} | — | {} |", r.name, r.speed, r.depth, r.distance, r.source),
        }
    }
    Ok(())
}

/// Engine range of the key missiles (lot P5.3 acceptance): longest range at which a round fired in
/// the engine at the calibration reference still arrives, against the published range.
fn kinematics_check(base: &storm_data::Base) {
    use storm_core::engine::weapons::{Aim, Arsenal, Event, Launcher};
    use storm_core::engine::{motion, Command, Motion, UnitId, UnitSpec};
    println!("| Arme | Portée publiée (km) | Portée dans le moteur (km) | Écart |\n|---|---|---|---|");
    // Lot M28 (point 1b.2): the kinematics come from the physics of the reconstructed base.
    for w in base.weapons.iter().filter(|w| w.published.is_some()) {
        let Some(ph) = base.weapon_physics.get(&w.key) else { continue };
        let Some(k) = ph.kinematics.as_ref().map(|k| k.value.clone()) else { continue };
        let Some(m) = scenario::arms::weapon_model_phys(&w.name, ph) else { continue };
        let (h0, v0, g0, ht, vt) = k.reference;
        let d = w.published.as_ref().map(|p| p.value.domain).unwrap_or(0) as usize;
        let arrives = |range: f64| {
            let mut e = Engine::new(1);
            let wi = e.add_weapon_model(m.clone());
            let lat0 = 55.0 * storm_core::math::DEG;
            let shooter = UnitSpec { id: UnitId(1), side: 0, platform: 0, lat: lat0, lon: 0.3, alt: h0, hdg: 0.0, max_speed: v0.max(1.0),
                motion: Motion::Kinematic, spd: v0, fuel: 0.0, home: None };
            let (lt, _) = motion::destination(lat0, 0.3, 0.0, range);
            let target = UnitSpec { id: UnitId(2), side: 1, platform: 0, lat: lt, lon: 0.3, alt: if d == 0 { ht } else { 0.0 }, hdg: storm_core::math::PI,
                max_speed: vt.max(1.0), motion: Motion::Kinematic, spd: vt.max(0.0), fuel: 0.0, home: None };
            e.spawn(shooter).unwrap();
            e.spawn(target).unwrap();
            e.fit_weapons(UnitId(1), Arsenal { launchers: vec![Launcher { weapon: wi, ready: 1, capacity: 1, reserve: 0, cycle: 100, reload: 100, arcs: u16::MAX,
                next: Tick(0), loading: None, salvo: None }], stores: vec![], channels: 9 }).unwrap();
            let _ = g0;
            e.submit(Command::Fire { unit: UnitId(1), launcher: 0, aim: Aim::Unit(UnitId(2)), salvo: 1 });
            if std::env::var("STORM_TRACE").is_ok_and(|n| w.name.contains(&n)) {
                for k in 1..400 {
                    e.run_until(Tick(100 * 5 * k + 1));
                    let Some(m) = e.munitions().first().copied() else { break };
                    println!("   t {:>4} v {:>5.0} γ {:>6.3} h {:>6.0} impulse {:>9.0}", k * 5, m.spd, m.gamma, m.alt, m.impulse);
                }
                println!("   {:?}", e.engagements());
            }
            while e.tick() < Tick(100 * 4000) {
                e.run_until(Tick(e.tick().0 + 1000));
                if e.munitions().is_empty() { break; }
            }
            e.engagements().iter().any(|ev| matches!(ev, Event::Arrival { .. }))
        };
        if std::env::var("STORM_TRACE").is_ok_and(|n| w.name.contains(&n)) { arrives(0.6 * k.target_range); println!("budget {} terminal {} {} cruise {}", k.budget, k.terminal_alt, k.terminal_range, k.cruise_alt); continue; }
        let (mut lo, mut hi) = (0.0, 2.0 * k.target_range);
        for _ in 0..14 { let mid = 0.5 * (lo + hi); if arrives(mid) { lo = mid } else { hi = mid } }
        let pubr = w.published.as_ref().map(|p| p.value.range).unwrap_or(k.target_range);
        println!("| {} | {:.0} | {:.0} | {:+.0} % |", w.name, pubr / 1000.0, lo / 1000.0, (lo / pubr - 1.0) * 100.0);
    }
}

/// Published configurations of an aircraft (base key or part of its name), with their stores.
fn loadouts(base: &storm_data::Base, which: &str) {
    for p in base.platforms.iter().filter(|p| p.key == which || p.name.contains(which)) {
        println!("{} [{}]", p.name, p.key);
        let Some(ph) = base.physics.get(&p.key) else { continue };
        for l in &ph.loadouts {
            let w: Vec<String> = l.items.iter().filter(|(_, n)| *n > 0)
                .map(|(k, n)| format!("{}×{n}", base.weapons.iter().find(|w| w.key == *k).map(|w| w.name.as_str()).unwrap_or("?"))).collect();
            if !w.is_empty() { println!("  {} : {}", l.name, w.join(", ")); }
        }
    }
}

/// Satellites of a scenario and their passes over the theatre (lot P11.2), as a table or CSV
/// (`csv`: satellite;system;side;aos;los;max elevation, Unix seconds), with the time taken.
/// Lot P11.4: each side asks for a picture of the centre of the other side's units (radius
/// 15 km), the simulation runs, and the requests, shots and products are listed.
fn intel(args: &[String]) -> Result<(), String> {
    use storm_core::engine::intel::{ReqState, Sensor};
    use storm_core::engine::Command;
    use storm_core::math::DEG;
    let base = load_base(&args[2]);
    let text = std::fs::read_to_string(&args[3]).map_err(|e| format!("{}: {e}", args[3]))?;
    let hours: f64 = arg(args, 4, 6.0);
    let priority: u8 = arg(args, 5, 1);
    let mut e = scenario::file::load_with(&text, &base, scenario::file::LoadOptions { space: true, geopolitics: true })?.engine;
    if !e.space_enabled() { return Err("space is off in this scenario".into()); }
    // Option "no delay" (STORM_INTEL_NODELAY=1): products at the shot.
    if std::env::var("STORM_INTEL_NODELAY").is_ok_and(|v| v == "1") { e.set_intel_no_delay(true); }
    let hm = |u: f64| { let s = u.rem_euclid(86_400.0); format!("{:02}:{:02}:{:02}", (s / 3600.0) as u32, ((s % 3600.0) / 60.0) as u32, (s % 60.0) as u32) };
    for side in 0..2u8 {
        let other: Vec<_> = e.units().into_iter().filter(|u| u.side != side && u.alive).collect();
        if other.is_empty() || !e.side_can_image(side) { println!("side {side}: no target or no imaging satellite"); continue; }
        // The unit of the other side with the most others within 10 km: a cluster to look at.
        let near = |a: &storm_core::engine::Unit| other.iter().filter(|b| storm_core::engine::motion::distance(a.lat, a.lon, b.lat, b.lon) < 10_000.0).count();
        let c = other.iter().max_by_key(|u| (near(u), std::cmp::Reverse(u.id))).expect("units");
        let (lat, lon) = (c.lat, c.lon);
        let id = e.next_space_request_id(side);
        if std::env::var("STORM_LOOKS").is_ok() {
            let t0 = e.now_unix();
            for (k, s) in e.space().sats.iter().enumerate().filter(|(_, s)| s.side == Some(side) && s.family() == "isr") {
                let rec = storm_core::engine::space::satrec(&s.orbit)?;
                let l = storm_core::engine::intel::looks(&rec, lat, lon, t0, t0 + 86_400.0, 30.0 * DEG);
                println!("  {k} {} : {}", s.name, l.iter().map(|(t, el)| format!("{} {:.0}°", hm(*t), el / DEG)).collect::<Vec<_>>().join(", "));
            }
        }
        e.submit(Command::SpaceRequest { id, side, lat, lon, radius: 15_000.0, priority });
    }
    let t0 = now();
    for _ in 0..(hours * 3600.0 / TICK_S) as u64 { e.step(); }
    let run_s = t0.elapsed().as_secs_f64();
    let sp = e.space();
    for r in &e.space_intel().requests {
        let plan = r.plan.map(|p| format!("{} at {} elev {:.0}°{}", sp.sats[p.sat as usize].name, hm(p.t), p.elev / DEG, if p.night { " (night)" } else { "" })).unwrap_or_default();
        println!("request {} side {} priority {} : {:?} {plan} clouded {}", r.id & 0x00ff_ffff, r.side, r.priority, r.state, r.clouded);
        let _ = ReqState::Pending;
    }
    for p in &e.space_intel().products {
        let mut by = [0usize; 3];
        for o in &p.objects { by[o.class as usize] += 1; }
        println!("product {} side {} {} {:?} shot {} ready {} res {:.2} m radius {:.1} km cloud {:.2} {:?} : {} objects (detected {}, classified {}, identified {})",
            p.id, p.side, sp.sats[p.sat as usize].name, p.sensor, hm(p.shot), hm(p.ready), p.resolution, p.radius / 1000.0, p.cloud, p.outcome,
            p.objects.len(), by[0], by[1], by[2]);
        let _ = Sensor::Sigint;
    }
    println!("{hours} h simulated in {run_s:.1} s; fingerprint {:016x}", e.fingerprint());
    // `json blue|red`: the view of the application for that side (lot P11.4).
    if args.get(6).is_some_and(|a| a == "json") {
        let viewer = if args.get(7).is_some_and(|a| a == "red") { Some(1) } else { Some(0) };
        let v = storm_scenario::intel_view::view(&e, &base, viewer, 60, storm_scenario::i18n::Lang::Fr);
        println!("{}", serde_json::to_string(&v).map_err(|x| x.to_string())?);
    }
    Ok(())
}

/// `storm gnss <base> <scenario> [hours]` (lot P11.5.a): navigation satellites in view per side at
/// the reference point every 15 minutes, and the range over the grid, with the quality levels.
fn gnss(args: &[String]) -> Result<(), String> {
    let base = load_base(&args[2]);
    let text = std::fs::read_to_string(&args[3]).map_err(|e| format!("{}: {e}", args[3]))?;
    let hours: f64 = arg(args, 4, 24.0);
    let mut e = scenario::file::load_with(&text, &base, scenario::file::LoadOptions { space: true, geopolitics: true })?.engine;
    if !e.space_enabled() { return Err("space is off in this scenario".into()); }
    let (la, lo) = (e.space().lat, e.space().lon);
    let t0 = now();
    let steps = (hours * 4.0).round() as u64;
    let (mut worst, mut best) = ([u8::MAX; 2], [0u8; 2]);
    for k in 1..=steps {
        for _ in 0..(900.0 / TICK_S) as u64 { e.step(); }
        let g = e.gnss_grid();
        let mut line = format!("{:>6.2} h", k as f64 / 4.0);
        for side in 0..2u8 {
            let row = g.sats.get(&side).cloned().unwrap_or_default();
            let (mn, mx) = (row.iter().copied().min().unwrap_or(0), row.iter().copied().max().unwrap_or(0));
            worst[side as usize] = worst[side as usize].min(mn);
            best[side as usize] = best[side as usize].max(mx);
            // Communications satellites in view at the reference point and the share of the grid
            // covered (lot P11.6.b).
            let crow = g.comms.get(&side).cloned().unwrap_or_default();
            let cov = if crow.is_empty() { 0.0 } else { crow.iter().filter(|c| !c.is_empty()).count() as f64 * 100.0 / crow.len() as f64 };
            line += &format!("  {} {:>2} ({}) grid {:>2}-{:<2} satcom {:>2} {:>3.0}%", if side == 0 { "blue" } else { "red " }, e.gnss_sats_in_view(side, la, lo),
                e.gnss_quality(side, la, lo).label(), mn, mx, e.satcom_sats_in_view(side, la, lo), cov);
        }
        println!("{line}");
    }
    println!("range over {hours} h: blue {}-{}, red {}-{} satellites in view; {:.2} s", worst[0], best[0], worst[1], best[1], t0.elapsed().as_secs_f64());
    Ok(())
}

/// `storm satcom-demo <base>` (lot P11.6.i): three blue Magura V5 (Starlink, option on) and a
/// blue MQ-9A (military satellite) head for Sevastopol, where a red Tirada-2 stands; jammer off,
/// then on. Prints the satellite link events, the drones turned back, the satellite neutralised
/// and a fingerprint of the runs.
fn satcom_demo(args: &[String]) -> Result<(), String> {
    use storm_core::engine::{satcom::SatEventKind, Command, UnitId};
    use storm_core::math::DEG;
    let base = load_base(&args[2]);
    let t0 = now();
    let mut fp = storm_core::rng::Fingerprint::default();
    for jam in [false, true] {
        let mut text = String::from("[scenario]\nname = \"satcom demo\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = 4\n[space]\nstarlink = true\n\
            [[unit]]\nname = \"Tirada\"\nplatform = \"dbs:ground:tirada-2\"\nside = \"red\"\nlat = 44.60\nlon = 33.52\n\
            [[unit]]\nname = \"MQ-9A\"\nplatform = \"dbs:aircraft:mq-9a\"\nside = \"blue\"\nlat = 44.20\nlon = 32.90\nalt_m = 6000\nspeed_kt = 170\n\
            [[unit]]\nname = \"Frégate\"\nplatform = \"dbs:surface:fremm-aquitaine\"\nside = \"blue\"\nlat = 43.80\nlon = 32.20\n");
        for k in 0..3 { text += &format!("[[unit]]\nname = \"Magura {}\"\nplatform = \"dbs:surface:magura-v5\"\nside = \"blue\"\nlat = {:.2}\nlon = 33.30\n", k + 1, 44.10 - 0.05 * f64::from(k)); }
        let l = scenario::file::load_with(&text, &base, scenario::file::LoadOptions { space: true, geopolitics: true })?;
        let id = |n: &str| l.names.iter().find(|(_, v)| v.as_str() == n).map(|(k, _)| UnitId(*k)).ok_or(format!("{n} missing"));
        let names = l.names.clone();
        let tirada = id("Tirada")?;
        let mut e = l.engine;
        for n in ["MQ-9A", "Magura 1", "Magura 2", "Magura 3"] {
            let u = id(n)?;
            let speed = e.unit(u).map_or(10.0, |x| x.max_speed);
            e.submit(Command::Goto { unit: u, lat: 44.62 * DEG, lon: 33.50 * DEG, speed });
        }
        if jam { e.submit(Command::SetJamming { unit: tirada, on: true }); }
        e.run_until(Tick((3600.0 / TICK_S) as u64));
        println!("Tirada-2 {}", if jam { "on" } else { "off" });
        let sj = e.satcom_jam();
        for ev in &sj.events {
            let what = match ev.kind { SatEventKind::Lost => "link cut", SatEventKind::Returning => "returning", SatEventKind::Regained => "link back", SatEventKind::Abandoned => "gives up" };
            println!("  {:>5.1} min  {:<10} {}", ev.tick.0 as f64 * TICK_S / 60.0, names.get(&ev.unit.0).cloned().unwrap_or_default(), what);
        }
        let back = sj.returning.len();
        println!("  drones returning: {back}; satellites neutralised: {}; events: {}", sj.jammed.len(), sj.events.len());
        for n in ["MQ-9A", "Magura 1", "Magura 2", "Magura 3"] {
            let u = e.unit(id(n)?).ok_or("unit")?;
            let d = storm_core::engine::motion::distance(u.lat, u.lon, 44.62 * DEG, 33.50 * DEG) / 1000.0;
            println!("  {:<10} {:>6.1} km from Sevastopol", n, d);
        }
        fp.add(e.fingerprint());
    }
    println!("fingerprint {:016x}; {:.1} s", fp.value(), t0.elapsed().as_secs_f64());
    Ok(())
}

/// `storm gnss-demo <base> [seeds]` (lot P11.5.j): GBU-31 dropped by an F-16 and GMLRS fired
/// by a HIMARS at a bunker, inside the background jamming of Kaliningrad and far outside it
/// (Tallinn area), over several seeds; prints the mean miss and the share of hits (for GMLRS,
/// fired from 70 km, the share of salvos that harm the bunker), and a fingerprint of the run.
fn gnss_demo(args: &[String]) -> Result<(), String> {
    use storm_core::engine::{weapons::{Aim, Event, Outcome}, Command, UnitId};
    let base = load_base(&args[2]);
    let seeds: u64 = arg(args, 3, 8);
    let t0 = now();
    let mut fp = storm_core::rng::Fingerprint::default();
    println!("{:<8} {:<12} {:>6} {:>10} {:>8}", "weapon", "area", "rounds", "mean miss", "hits");
    for (wkey, wname) in [("gbu-31", "GBU-31"), ("m31-gmlrs", "GMLRS")] {
        for (area, la, lo, jam) in [("Kaliningrad", 54.71, 20.51, true), ("Tallinn", 59.30, 24.80, true), ("(no jam)", 54.71, 20.51, false)] {
            let (mut total, mut n, mut hits) = (0.0, 0u32, 0u32);
            for seed in 1..=seeds {
                let space = if jam { "[space]\ngnss_kaliningrad = true\n" } else { "" };
                let shooter = if wkey == "gbu-31" {
                    format!("[[unit]]\nname = \"Shooter\"\nplatform = \"dbs:aircraft:f-16c-block-52\"\nside = \"blue\"\nlat = {}\nlon = {lo}\nalt_m = 7000\nspeed_kt = 420\nroe = \"restreintes\"\nstores = [{{ weapon = \"dbs:munition:gbu-31\", count = 2 }}]\n", la + 0.11)
                } else {
                    format!("[[unit]]\nname = \"Shooter\"\nplatform = \"dbs:ground:m142-himars\"\nside = \"blue\"\nlat = {}\nlon = {lo}\nroe = \"restreintes\"\n", la - 0.63)
                };
                let text = format!("[scenario]\nname = \"gnss demo\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = {seed}\n{space}\
                    [[unit]]\nname = \"Bunker\"\nplatform = \"dbs:facility:command-bunker\"\nside = \"red\"\nlat = {la}\nlon = {lo}\n{shooter}");
                let l = scenario::file::load_with(&text, &base, scenario::file::LoadOptions { space: true, geopolitics: true })?;
                let id = |n: &str| l.names.iter().find(|(_, v)| v.as_str() == n).map(|(k, _)| UnitId(*k));
                let (Some(target), Some(sh)) = (id("Bunker"), id("Shooter")) else { return Err("units missing".into()) };
                let mut e = l.engine;
                let li = e.arsenal(sh).and_then(|a| a.launchers.iter().position(|x| e.weapon_model(x.weapon).is_some_and(|m| m.name.to_lowercase().contains(&wname.to_lowercase()))))
                    .ok_or(format!("{wname}: no launcher"))?;
                let aim = if wkey == "gbu-31" { Aim::Unit(target) } else { Aim::Point { lat: la * storm_core::math::DEG, lon: lo * storm_core::math::DEG, alt: 0.0 } };
                e.submit(Command::Fire { unit: sh, launcher: li as u16, aim, salvo: 2 });
                e.run_until(Tick((300.0 / TICK_S) as u64));
                for ev in e.engagements() {
                    if let Event::Effect { miss, outcome, .. } = ev { total += miss; n += 1; if *outcome != Outcome::Unharmed { hits += 1; } }
                }
                // Indirect fire bursts at its point: count the launches and the bunker's state.
                if wkey != "gbu-31" {
                    let fired = e.engagements().iter().filter(|ev| matches!(ev, Event::Launch { .. })).count() as u32;
                    let hurt = e.status(target).is_some_and(|s| s != storm_core::engine::damage::Status::Operational) || e.unit(target).is_some_and(|u| !u.alive);
                    n += fired; if hurt { hits += fired; }
                }
                fp.add(e.fingerprint());
            }
            // Indirect fire: no miss per round in the log; "hits" is the share of salvos that harm the bunker.
            let miss = if wkey == "gbu-31" { format!("{:>8.1} m", total / n.max(1) as f64) } else { format!("{:>10}", "-") };
            println!("{:<8} {:<12} {:>6} {} {:>7.0} %", wname, area, n, miss, 100.0 * hits as f64 / n.max(1) as f64);
        }
    }
    println!("fingerprint {:016x}; {:.1} s", fp.value(), t0.elapsed().as_secs_f64());
    Ok(())
}

/// `storm warning-demo <base> [seeds]` (lot P11.7): early warning of ballistic missile launches.
/// Two Iskander-M (red, Chernyakhovsk) fire at a Patriot battery near Białystok, and a HIMARS
/// (blue, Suwałki) fires an ATACMS at Chernyakhovsk, space on and off. Prints the warnings, the
/// error on the launch point, the first interceptor and the outcome (space on; off; on with the
/// battery's radar silent), then the coverage of the early-warning satellites over 24 h.
fn warning_demo(args: &[String]) -> Result<(), String> {
    use storm_core::engine::{weapons::{Aim, Event, Loss}, Command, UnitId};
    use storm_core::math::DEG;
    let base = load_base(&args[2]);
    let seeds: u64 = arg(args, 3, 4);
    let t0 = now();
    let mut fp = storm_core::rng::Fingerprint::default();
    let (rlat, rlon, plat, plon, hlat, hlon) = (54.63, 21.81, 53.13, 23.16, 54.10, 22.93);
    println!("{:<6} {:<5} {:>4} {:>9} {:>9} {:>10} {:>11} {:>12}", "space", "seed", "BM", "warned", "error km", "1st interc.", "intercepted", "ATACMS warn");
    for (mode, space, emcon) in [("on", true, ""), ("off", false, ""), ("quiet", true, "emcon = \"silence\"\n")] {
        for seed in 1..=seeds {
            let text = format!("[scenario]\nname = \"warning demo\"\nstart = \"2027-06-15T{:02}:00:00Z\"\nseed = {seed}\n\
                [[unit]]\nname = \"Iskander 1\"\nplatform = \"dbs:ground:9p78-1\"\nside = \"red\"\nlat = {rlat}\nlon = {rlon}\nroe = \"restreintes\"\n\
                [[unit]]\nname = \"Iskander 2\"\nplatform = \"dbs:ground:9p78-1\"\nside = \"red\"\nlat = {}\nlon = {}\nroe = \"restreintes\"\n\
                [[unit]]\nname = \"HIMARS\"\nplatform = \"dbs:ground:m142-himars\"\nside = \"blue\"\nlat = {hlat}\nlon = {hlon}\nroe = \"restreintes\"\n\
                [[formation]]\nname = \"Patriot\"\nformation = \"dbs:formation:us-patriot-battery\"\nside = \"blue\"\nlat = {plat}\nlon = {plon}\nheading = 0\n{emcon}",
                (seed * 5) % 24, rlat + 0.02, rlon + 0.03);
            let l = scenario::file::load_with(&text, &base, scenario::file::LoadOptions { space, geopolitics: true })?;
            let id = |n: &str| l.names.iter().find(|(_, v)| v.as_str() == n).map(|(k, _)| UnitId(*k));
            let (Some(i1), Some(i2), Some(hm)) = (id("Iskander 1"), id("Iskander 2"), id("HIMARS")) else { return Err("units missing".into()) };
            let mut e = l.engine;
            let launcher = |e: &storm_core::engine::Engine, u: UnitId, w: &str| e.arsenal(u).and_then(|a| a.launchers.iter().position(|x| e.weapon_model(x.weapon).is_some_and(|m| m.name.contains(w))));
            for (k, u) in [i1, i2].into_iter().enumerate() {
                let li = launcher(&e, u, "9M723").ok_or("no Iskander launcher")?;
                e.submit(Command::Fire { unit: u, launcher: li as u16, aim: Aim::Point { lat: (plat + 0.01 * k as f64) * DEG, lon: plon * DEG, alt: 0.0 }, salvo: 1 });
            }
            let li = launcher(&e, hm, "M57").or_else(|| launcher(&e, hm, "ATACMS")).ok_or("no ATACMS launcher")?;
            e.submit(Command::Fire { unit: hm, launcher: li as u16, aim: Aim::Point { lat: rlat * DEG, lon: rlon * DEG, alt: 0.0 }, salvo: 1 });
            e.run_until(Tick((600.0 / TICK_S) as u64));
            let ev = e.engagements();
            let bms: Vec<(u32, Tick)> = ev.iter().filter_map(|x| match x { Event::Launch { t, munition, shooter, .. } if *shooter == i1 || *shooter == i2 => Some((*munition, *t)), _ => None }).collect();
            let ew = e.early_warning();
            let warned: Vec<_> = ew.warnings.iter().filter(|w| w.side == 0).collect();
            let err = warned.iter().filter_map(|w| {
                let src = if bms.iter().any(|(m, _)| *m == w.munition) { e.unit(i1).filter(|_| true) } else { None }?;
                let s = if ev.iter().any(|x| matches!(x, Event::Launch { munition, shooter, .. } if *munition == w.munition && *shooter == i2)) { e.unit(i2)? } else { src };
                Some(storm_core::engine::motion::distance(w.lat, w.lon, s.lat, s.lon) / 1000.0)
            }).fold(0.0f64, f64::max);
            let first_bm = bms.iter().map(|(_, t)| t.0).min().unwrap_or(0);
            let interceptor = ev.iter().filter_map(|x| match x { Event::Launch { t, aim: Aim::Munition(m), .. } if bms.iter().any(|(b, _)| b == m) => Some(t.0), _ => None }).min();
            let killed = ev.iter().filter(|x| matches!(x, Event::Lost { munition, why: Loss::Intercepted, .. } if bms.iter().any(|(b, _)| b == munition))).count();
            let atacms_warned = ew.warnings.iter().any(|w| w.side == 1);
            println!("{:<6} {:<5} {:>4} {:>9} {:>9.1} {:>10} {:>11} {:>12}", mode, seed, bms.len(), warned.len(), err,
                interceptor.map(|t| format!("{:.0} s", (t - first_bm) as f64 * TICK_S)).unwrap_or_else(|| "-".into()), format!("{killed}/{}", bms.len()), if atacms_warned { "yes" } else { "no" });
            fp.add(e.fingerprint());
        }
    }
    // Coverage over 24 h: share of minutes with an early-warning satellite above 10°.
    let text = format!("[scenario]\nname = \"warning cover\"\nstart = \"2027-06-15T00:00:00Z\"\nseed = 1\n[[unit]]\nname = \"A\"\nplatform = \"dbs:ground:9p78-1\"\nside = \"red\"\nlat = {rlat}\nlon = {rlon}\n[[unit]]\nname = \"B\"\nplatform = \"dbs:ground:m142-himars\"\nside = \"blue\"\nlat = {hlat}\nlon = {hlon}\n");
    let mut e = scenario::file::load_with(&text, &base, scenario::file::LoadOptions { space: true, geopolitics: true })?.engine;
    let (mut blue, mut red, mut n) = (0u32, 0u32, 0u32);
    for _ in 0..(24 * 60) {
        if !e.warning_sats_in_view(0, rlat * DEG, rlon * DEG).is_empty() { blue += 1; }
        if !e.warning_sats_in_view(1, hlat * DEG, hlon * DEG).is_empty() { red += 1; }
        n += 1;
        e.run_until(Tick(e.tick().0 + (60.0 / TICK_S) as u64));
    }
    println!("coverage 24 h: blue (SBIRS) over Chernyakhovsk {:.0} %, red (EKS) over Suwałki {:.0} %", 100.0 * f64::from(blue) / f64::from(n), 100.0 * f64::from(red) / f64::from(n));
    println!("fingerprint {:016x}; {:.1} s", fp.value(), t0.elapsed().as_secs_f64());
    Ok(())
}

/// `storm counterspace-demo <base>` (lot P11.8): a Nudol, a Peresvet and a Tirada-2S (red) in
/// Kaliningrad, blue imaging requests over them for a day, with the rule "space weapons" at
/// forbidden, reversible only and everything (the Nudol then aims the lowest blue imaging
/// satellite). Prints the outcome of the shots and of the anti-satellite order.
fn counterspace_demo(args: &[String]) -> Result<(), String> {
    use storm_core::engine::{counterspace::AsatState, intel::Outcome, Command, UnitId};
    use storm_core::math::DEG;
    let base = load_base(&args[2]);
    let t0 = now();
    let mut fp = storm_core::rng::Fingerprint::default();
    let points = [(54.71, 20.51), (54.62, 20.98), (54.90, 20.30), (54.58, 21.05), (54.95, 21.00), (54.40, 20.60), (54.80, 20.70), (54.66, 20.90)];
    for roe in ["interdites", "reversibles", "tout"] {
        let text = format!("[scenario]\nname = \"counter-space demo\"\nstart = \"2027-06-15T06:00:00Z\"\nseed = 5\n[space]\nroe = {{ red = \"{roe}\" }}\n\
            [[unit]]\nname = \"Nudol\"\nplatform = \"dbs:ground:nudol\"\nside = \"red\"\nlat = 54.70\nlon = 20.50\n\
            [[unit]]\nname = \"Peresvet\"\nplatform = \"dbs:ground:peresvet\"\nside = \"red\"\nlat = 54.75\nlon = 20.60\n\
            [[unit]]\nname = \"Tirada\"\nplatform = \"dbs:ground:tirada-2\"\nside = \"red\"\nlat = 54.60\nlon = 21.00\n\
            [[unit]]\nname = \"Station\"\nplatform = \"dbs:facility:satellite-ground-station\"\nside = \"blue\"\nlat = 52.40\nlon = 16.90\n\
            [[unit]]\nname = \"Leopard\"\nplatform = \"dbs:ground:leopard-2a6\"\nside = \"blue\"\nlat = 54.20\nlon = 22.60\n");
        let l = scenario::file::load_with(&text, &base, scenario::file::LoadOptions { space: true, geopolitics: true })?;
        let id = |n: &str| l.names.iter().find(|(_, v)| v.as_str() == n).map(|(k, _)| UnitId(*k));
        let (Some(nudol), Some(tirada)) = (id("Nudol"), id("Tirada")) else { return Err("units missing".into()) };
        let mut e = l.engine;
        e.submit(Command::SetJamming { unit: tirada, on: true });
        for (lat, lon) in points {
            let rid = e.next_space_request_id(0);
            e.submit(Command::SpaceRequest { id: rid, side: 0, lat: lat * DEG, lon: lon * DEG, radius: 5_000.0, priority: 0 });
            e.run_until(Tick(e.tick().0 + 2));
        }
        // The lowest blue imaging satellite, for the Nudol.
        let t = e.now_unix();
        let target = e.space().sats.iter().enumerate().filter(|(_, s)| s.side == Some(0) && s.family() == "isr")
            .filter_map(|(i, _)| e.satellite_track(i, t, t + 6.0 * 3600.0, 600.0).iter().flatten().map(|p| p.alt).reduce(f64::min).map(|a| (i, a)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((sat, _)) = target { e.submit(Command::AsatTarget { unit: nudol, sat: sat as u32 }); }
        e.run_until(Tick((24.0 * 3600.0 / TICK_S) as u64));
        let si = e.space_intel();
        let count = |o: Outcome| si.products.iter().filter(|p| p.side == 0 && p.request.is_some() && p.outcome == o).count();
        let order = e.counter_space().orders.first().copied();
        let sat_name = order.map(|o| e.space().sats[o.sat as usize].name.clone()).unwrap_or_default();
        let fired = e.counter_space().events.iter().find(|ev| ev.kind == storm_core::engine::counterspace::CsKind::Fired).map(|ev| ev.tick.0 as f64 * TICK_S / 3600.0);
        println!("{roe:<12} shots ok {} clouds {} dazzled {} jammed {} | ASAT on {sat_name}: {} {}", count(Outcome::Ok), count(Outcome::Clouds), count(Outcome::Dazzled), count(Outcome::Jammed),
            match order.map(|o| o.state) { Some(AsatState::Waiting) => "waiting".to_string(), Some(AsatState::Hit) => "destroyed".into(), Some(AsatState::Missed) => "missed".into(), Some(x) => format!("{x:?}"), None => "-".into() },
            fired.map(|h| format!("(fired at {h:.1} h)")).unwrap_or_default());
        fp.add(e.fingerprint());
    }
    println!("fingerprint {:016x}; {:.1} s", fp.value(), t0.elapsed().as_secs_f64());
    Ok(())
}

/// `storm space-demo <base> [scenario]` (lot P11.10): the seven points of the end-of-lot
/// demonstration (fiche P11 §4) on `data/scenarios/espace-baltique.toml`, then the same run with
/// space off (cost of the space functions). Prints each point and a fingerprint.
/// End-of-lot demonstration of P12 (lot P12.8): « Crise sur la Baltique », 8 h. Blue (scripted
/// player) launches a cyber reconnaissance and a network cut, orders one attack in crisis (an
/// overstep) and asks to escalate twice; red is the opportunist expert AI. Prints the levels, gauges,
/// cyber operations, scenario events and the end, then a fingerprint.
fn geo_demo(args: &[String]) -> Result<(), String> {
    use storm_core::engine::geopol::GeoKind;
    use storm_core::engine::cyber::OpState;
    use storm_core::engine::Command;
    let base = load_base(&args[2]);
    let path = args.get(3).cloned().unwrap_or_else(|| "data/scenarios/crise-baltique.toml".into());
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let t0 = now();
    let l = scenario::file::load_with(&text, &base, scenario::file::LoadOptions { space: false, geopolitics: true })?;
    let mut e = l.engine;
    let tk = |t: Tick| { let s = (t.0 as f64 * TICK_S) as u64; format!("H+{}:{:02}", s / 3600, (s % 3600) / 60) };
    let at = |h: f64| Tick((h * 3600.0 / TICK_S) as u64);
    let reds = |e: &storm_core::engine::Engine| { let mut v: Vec<(u32, storm_core::engine::UnitId)> = e.picture(0).tracks.values().filter(|tr| e.unit(tr.src).is_some_and(|u| u.side == 1 && u.alive)).map(|tr| (tr.contact, tr.src)).collect(); v.sort(); v };
    // H+0:15: cyber reconnaissance and network cut on the first red contacts.
    e.run_until(at(0.25));
    let r = reds(&e);
    for (kind, c) in [(0u8, r.first()), (1u8, r.get(1))] { if let Some((c, _)) = c { e.submit(Command::CyberStart { side: 0, kind, contact: *c }); } }
    // H+0:20: an attack ordered in crisis (above the allowed level 1): an overstep.
    e.run_until(at(1.0 / 3.0));
    let mut attack = String::from("no red contact to attack");
    let r = reds(&e);
    'pick: for (c, _) in r.iter().rev() {
        let d = |u: &storm_core::engine::Unit| e.picture(0).tracks.get(c).map_or(f64::MAX, |tr| storm_core::engine::motion::distance(u.lat, u.lon, tr.lat, tr.lon));
        let mut own: Vec<_> = e.units().into_iter().filter(|u| u.side == 0 && u.alive && u.alt < 100.0 && e.can_attack(u.id, *c)).collect();
        own.sort_by(|a, b| d(a).total_cmp(&d(b)).then(a.id.cmp(&b.id)));
        if let Some(s) = own.first() { e.submit(Command::Attack { unit: s.id, contact: *c }); attack = format!("attack ordered in crisis on contact {c}"); break 'pick; }
    }
    // H+0:30 and H+2:00: escalation requests (each answered 1 h later).
    e.run_until(at(0.5));
    e.submit(Command::RequestEscalation { side: 0 });
    e.run_until(at(2.0));
    e.submit(Command::RequestEscalation { side: 0 });
    e.run_until(at(8.0));
    let g = e.geopolitics().clone();
    println!("Crise sur la Baltique, 8 h simulated, geopolitics on ({:.1} s)", t0.elapsed().as_secs_f64());
    let line = |side: u8| -> String {
        g.events.iter().filter(|ev| ev.side == side && matches!(ev.kind, GeoKind::Requested | GeoKind::Granted | GeoKind::Refused | GeoKind::Overstep | GeoKind::Reciprocal | GeoKind::Neutral))
            .map(|ev| format!("{} {:?} {}", tk(ev.tick), ev.kind, ev.level)).collect::<Vec<_>>().join(", ")
    };
    println!("1. Escalation, blue: {}", line(0));
    println!("   red (AI): {}", line(1));
    println!("   {attack}; levels now blue {} red {}; oversteps blue {} red {}", g.sides[0].allowed, g.sides[1].allowed, g.sides[0].oversteps, g.sides[1].oversteps);
    for (s, name) in [(0usize, "blue"), (1, "red")] {
        let v = g.sides[s].gauges;
        println!("2. Gauges {name}: legitimacy {:.1}, opinion {:.1}, cohesion {:.1} (political score {:.1})", v[0], v[1], v[2], g.sides[s].score());
    }
    let cy = e.cyber();
    for (s, name) in [(0u8, "blue"), (1, "red")] {
        let ops: Vec<String> = cy.ops.iter().filter(|o| o.side == s).map(|o| format!("{:?} {}{}{}", o.kind, match o.state { OpState::Active { .. } => "active", OpState::Failed => "failed", OpState::Ended => "ended", OpState::Preparing => "preparing", OpState::Cancelled => "cancelled", OpState::Void => "void" },
            if o.detected { " detected" } else { "" }, if o.attributed == Some(true) { " attributed" } else { "" })).collect();
        println!("3. Cyber {name} (posture {}): {}", cy.posture[s as usize], if ops.is_empty() { "none".into() } else { ops.join(", ") });
    }
    let fired: Vec<String> = g.scenario_events.iter().map(|ev| format!("{} {}", ev.name, ev.fired.map_or("—".to_string(), tk))).collect();
    println!("4. Scenario events: {}", fired.join(" ; "));
    println!("   Sweden {}", if g.territory[0].countries.iter().any(|c| c == "SE") { "joined blue" } else { "neutral" });
    println!("5. End: {}", e.ended().map_or("not reached".to_string(), |r| format!("{:?} at {}", r.reason, tk(r.tick))));
    println!("fingerprint {:016x}", e.fingerprint());
    Ok(())
}

fn space_demo(args: &[String]) -> Result<(), String> {
    use storm_core::engine::{counterspace::AsatState, intel::{Outcome, ReqState, Sensor}, satcom::SatEventKind, weapons::{Aim, Event, Loss}, Command, UnitId};
    use storm_core::math::DEG;
    let base = load_base(&args[2]);
    let path = args.get(3).cloned().unwrap_or_else(|| "data/scenarios/espace-baltique.toml".into());
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let hours = 24.0;
    let end = Tick((hours * 3600.0 / TICK_S) as u64);
    let mut fp = storm_core::rng::Fingerprint::default();
    let hm = |e: &storm_core::engine::Engine, t: f64| { let s = (t - e.start()).max(0.0) as u64; format!("H+{}:{:02}", s / 3600, (s % 3600) / 60) };
    let tk = |t: Tick| { let s = (t.0 as f64 * TICK_S) as u64; format!("H+{}:{:02}", s / 3600, (s % 3600) / 60) };

    // ---- Space on ----
    let t0 = now();
    let l = scenario::file::load_with(&text, &base, scenario::file::LoadOptions { space: true, geopolitics: true })?;
    let id = |n: &str| l.names.iter().find(|(_, v)| v.as_str() == n).map(|(k, _)| UnitId(*k));
    let need = |n: &str| id(n).ok_or_else(|| format!("unit {n} missing"));
    let (n1, n2, isk, himars, reaper, tirada, peresvet) = (need("Nudol 1")?, need("Nudol 2")?, need("Iskander")?, need("HIMARS")?, need("Reaper")?, need("Tirada")?, need("Peresvet")?);
    let column = need("Colonne T-72B3 1")?;
    let mut e = l.engine;
    // Blue picture requests: over the column (under the clouds), near the laser (clear sky, four
    // points within its 90 km) and over the jammer.
    let mut reqs = Vec::new();
    for (lat, lon) in [(54.62, 21.80), (54.78, 20.62), (54.95, 20.40), (54.50, 20.30), (54.90, 20.75)] {
        let rid = e.next_space_request_id(0);
        e.submit(Command::SpaceRequest { id: rid, side: 0, lat: lat * DEG, lon: lon * DEG, radius: 15_000.0, priority: 0 });
        e.run_until(Tick(e.tick().0 + 2));
        reqs.push(rid);
    }
    let mut column_reqs = vec![reqs[0]];
    let mut laser_reqs: Vec<u32> = reqs[1..5].to_vec();
    let mut last_optical: Option<u32> = None;
    // Both Nudol on the lowest blue radar satellite (decision of P: two launchers, 96 %).
    let t = e.now_unix();
    let target = e.space().sats.iter().enumerate().filter(|(_, s)| s.side == Some(0) && s.category == "imint-radar-satellite")
        .filter_map(|(i, _)| e.satellite_track(i, t, t + 6.0 * 3600.0, 300.0).iter().flatten().map(|p| p.alt).reduce(f64::min).map(|a| (i as u32, a)))
        .filter(|(_, a)| *a < 480_000.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i);
    if let Some(sat) = target { for u in [n1, n2] { e.submit(Command::AsatTarget { unit: u, sat }); } }
    e.submit(Command::SetJamming { unit: tirada, on: true });
    e.submit(Command::SetJamming { unit: peresvet, on: true });
    // The Iskander fires at the Patriot battery at H+0:10; blue answers the warning with the HIMARS.
    e.run_until(Tick((600.0 / TICK_S) as u64));
    let li = e.arsenal(isk).and_then(|a| a.launchers.iter().position(|x| e.weapon_model(x.weapon).is_some_and(|m| m.name.contains("9M723")))).ok_or("no Iskander launcher")?;
    e.submit(Command::Fire { unit: isk, launcher: li as u16, aim: Aim::Point { lat: 53.13 * DEG, lon: 23.16 * DEG, alt: 0.0 }, salvo: 1 });
    let mut cb = None;
    while e.tick() < end {
        let next = Tick((e.tick().0 + 100 * 60).min(end.0));
        e.run_until(next);
        // Requests timed on the passes (lot P11.10): when the next blue imaging pass is an optical
        // one, a request over the column (clouds) and one near the laser (dazzling), three each.
        let now_u = e.now_unix();
        let next_pass = e.known_passes(Some(0)).into_iter()
            .filter(|p| p.aos > now_u && e.space().sats.get(p.sat as usize).is_some_and(|x| x.side == Some(0) && matches!(x.category.as_str(), "imint-optical-satellite" | "imint-radar-satellite")))
            .min_by(|a, b| a.aos.total_cmp(&b.aos));
        if let Some(p) = next_pass && p.aos - now_u < 600.0 && e.space().sats[p.sat as usize].category == "imint-optical-satellite" && last_optical != Some(p.sat) {
            last_optical = Some(p.sat);
            let pending = |e: &storm_core::engine::Engine, rs: &[u32]| e.space_intel().requests.iter().any(|q| rs.contains(&q.id) && q.state == ReqState::Pending);
            if column_reqs.len() < 4 && !pending(&e, &column_reqs) {
                let (lat, lon) = e.unit(column).map_or((54.62 * DEG, 21.80 * DEG), |u| (u.lat, u.lon));
                let rid = e.next_space_request_id(0);
                e.submit(Command::SpaceRequest { id: rid, side: 0, lat, lon, radius: 15_000.0, priority: 0 });
                column_reqs.push(rid);
                e.run_until(Tick(e.tick().0 + 2));
            }
            if laser_reqs.len() < 7 && !pending(&e, &laser_reqs) {
                let rid = e.next_space_request_id(0);
                e.submit(Command::SpaceRequest { id: rid, side: 0, lat: 54.80 * DEG, lon: 20.70 * DEG, radius: 15_000.0, priority: 0 });
                laser_reqs.push(rid);
            }
        }
        if cb.is_none() && let Some(w) = e.early_warning().warnings.iter().find(|w| w.side == 0).copied() {
            e.submit(Command::Attack { unit: himars, contact: w.contact });
            cb = Some((e.tick(), w.contact));
        }
    }
    let wall_on = t0.elapsed().as_secs_f64();
    fp.add(e.fingerprint());

    println!("Espace sur la Baltique, {hours} h simulées, espace activé ({wall_on:.1} s)");
    // 1. Passes and discretion.
    let sp = e.space();
    let start = e.start();
    let first_blue = e.known_passes(Some(1)).into_iter().filter(|p| sp.sats.get(p.sat as usize).is_some_and(|s| s.family() == "isr" && s.side == Some(0)) && p.aos > start)
        .min_by(|a, b| a.aos.total_cmp(&b.aos));
    let hides: Vec<_> = e.decisions().iter().filter(|d| d.side == 1 && d.text.contains("ai.space_hide")).collect();
    println!("1. Passage : premier passage bleu {} ({}) ; l'IA rouge a caché ses unités {} fois, la première à {} ; colonne {}",
        first_blue.map(|p| hm(&e, p.aos)).unwrap_or_default(), first_blue.map(|p| sp.sats[p.sat as usize].name.clone()).unwrap_or_default(),
        hides.len(), hides.first().map(|d| tk(d.tick)).unwrap_or_else(|| "-".into()), e.unit(column).map_or("détruite".into(), |u| format!("{:?}", u.task).split(' ').next().unwrap_or("").to_string()));
    // 2. Clouds: the request over the column.
    let si = e.space_intel();
    let _outs = |r: u32| si.products.iter().filter(|p| p.request == Some(r)).map(|p| format!("{} {:?} ({})", match p.sensor { Sensor::Optical => "optique", Sensor::Radar => "radar", _ => "autre" }, p.outcome, p.objects.len())).collect::<Vec<_>>().join(", ");
    let state = |r: u32| si.requests.iter().find(|q| q.id == r).map(|q| match q.state { ReqState::Done { .. } => "servie", ReqState::Pending => "en attente", _ => "close" }).unwrap_or("-");
    let tally = |rs: &[u32]| {
        let mut m: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
        for p in si.products.iter().filter(|p| p.request.is_some_and(|r| rs.contains(&r))) {
            *m.entry(format!("{} {:?}", match p.sensor { Sensor::Optical => "optique", Sensor::Radar => "radar", _ => "autre" }, p.outcome)).or_default() += 1;
        }
        m.iter().map(|(k, v)| format!("{k} ×{v}")).collect::<Vec<_>>().join(", ")
    };
    let _ = state;
    println!("2. Nuages : {} demandes sur la colonne : {}", column_reqs.len(), tally(&column_reqs));
    // 3. GNSS: see `storm gnss-demo` (GMLRS and JDAM inside and outside the Kaliningrad zone).
    // 4. Early warning.
    let w = e.early_warning().warnings.iter().find(|w| w.side == 0).copied();
    let ev = e.engagements();
    let bm: Vec<u32> = ev.iter().filter_map(|x| match x { Event::Launch { munition, shooter, .. } if *shooter == isk => Some(*munition), _ => None }).collect();
    let killed = ev.iter().filter(|x| matches!(x, Event::Lost { munition, why: Loss::Intercepted, .. } if bm.contains(munition))).count();
    let hm_shots = ev.iter().filter(|x| matches!(x, Event::Launch { shooter, .. } if *shooter == himars)).count();
    let err = w.and_then(|w| e.unit(isk).map(|u| storm_core::engine::motion::distance(w.lat, w.lon, u.lat, u.lon) / 1000.0));
    println!("4. Alerte avancée : {} ; missiles interceptés {killed}/{} ; point de lancement à {} km ; contre-batterie du HIMARS {} ; Iskander {}",
        w.map(|w| format!("préavis à {}", tk(w.tick))).unwrap_or_else(|| "aucun préavis".into()), bm.len(),
        err.map(|x| format!("{x:.1}")).unwrap_or_else(|| "?".into()), cb.map(|(t, _)| format!("ordonnée à {} ({hm_shots} tirs)", tk(t))).unwrap_or_else(|| "non".into()),
        if e.unit(isk).is_some_and(|u| u.alive) { "intact" } else { "détruit" });
    // 5. Anti-satellite and laser.
    let cs = e.counter_space();
    let orders: Vec<String> = cs.orders.iter().map(|o| format!("{} {}", e.space().sats[o.sat as usize].name, match o.state { AsatState::Hit => "détruit".to_string(), AsatState::Missed => "manqué".into(), AsatState::Waiting => "en attente".into(), x => format!("{x:?}") })).collect();
    let fired: Vec<String> = cs.events.iter().filter(|x| x.kind == storm_core::engine::counterspace::CsKind::Fired).map(|x| tk(x.tick)).collect();
    let gone = target.map(|s| !e.space().passes.iter().any(|p| p.sat == s && p.aos > e.now_unix()));
    println!("5. Antisatellite : {} ; tirs à {} ; passages futurs supprimés : {} ; laser : {} demandes près du Peresvet : {}",
        orders.join(" ; "), fired.join(", "), gone.map_or("-", |g| if g { "oui" } else { "non" }), laser_reqs.len(), tally(&laser_reqs));
    // 6. Satellite communications.
    let sev: Vec<String> = e.satcom_jam().events.iter().filter(|x| x.unit == reaper).map(|x| format!("{} {}", tk(x.tick), match x.kind { SatEventKind::Lost => "coupé", SatEventKind::Returning => "rentre", SatEventKind::Regained => "liaison revenue", SatEventKind::Abandoned => "abandonne" })).collect();
    println!("6. SATCOM : MQ-9A : {}", if sev.is_empty() { "aucune coupure".into() } else { sev.join(", ") });
    let lost = si.products.iter().filter(|p| p.side == 0 && matches!(p.outcome, Outcome::Jammed)).count();
    println!("   prises de vue bleues perdues par brouillage : {lost} (le Tirada n'est allumé par l'IA rouge que face à une menace)");

    // ---- 7. Space off: the switch, and the cost of the space functions ----
    let t1 = now();
    let l = scenario::file::load_with(&text, &base, scenario::file::LoadOptions { space: false, geopolitics: true })?;
    let mut off = l.engine;
    off.run_until(end);
    let wall_off = t1.elapsed().as_secs_f64();
    fp.add(off.fingerprint());
    println!("7. Interrupteur : espace désactivé, {} satellites, aucun évènement spatial ({wall_off:.1} s) ; coût de l'espace sur ce scénario : {:+.0} % (empreinte de storm demo : contrôlée par build.ps1)",
        off.space().sats.len(), 100.0 * (wall_on - wall_off) / wall_off.max(1e-6));
    println!("fingerprint {:016x}", fp.value());
    Ok(())
}

fn passes(args: &[String]) -> Result<(), String> {
    let base = load_base(&args[2]);
    let text = std::fs::read_to_string(&args[3]).map_err(|e| format!("{}: {e}", args[3]))?;
    let hours: f64 = arg(args, 4, 24.0);
    let csv = args.get(5).is_some_and(|a| a == "csv");
    let orbits = args.get(5).is_some_and(|a| a == "orbits");
    // `json [god|blue|red] [minutes]`: the Space view of the application (lot P11.3), after a run.
    let json = args.get(5).is_some_and(|a| a == "json");
    let t0 = now();
    let l = scenario::file::load_with(&text, &base, scenario::file::LoadOptions { space: true, geopolitics: true })?;
    let load_s = t0.elapsed().as_secs_f64();
    let mut e = l.engine;
    if !e.space_enabled() { return Err("space is off in this scenario".into()); }
    let t1 = now();
    let to = e.start() + hours * 3600.0;
    e.space_extend_to(to);
    let ext_s = t1.elapsed().as_secs_f64();
    let sp = e.space();
    let side = |s: Option<u8>| match s { Some(0) => "blue", Some(1) => "red", _ => "-" };
    if json {
        let viewer = match args.get(6).map(String::as_str) { Some("blue") => Some(0), Some("red") => Some(1), _ => None };
        let minutes: f64 = arg(args, 7, 0.0);
        for _ in 0..(minutes * 60.0 / TICK_S) as u64 { e.step(); }
        let fams: Vec<String> = vec!["isr".into(), "warning".into()];
        let key = args.get(8).map(String::as_str).unwrap_or("dbs:satellite:cso");
        let sel = e.space().sats.iter().position(|s| s.system == key).map(|i| i as u32);
        if args.get(9).is_some_and(|a| a == "card") {
            let c = sel.and_then(|i| storm_scenario::space_view::card(&e, &base, viewer, i));
            println!("{}", serde_json::to_string(&c).map_err(|x| x.to_string())?);
            return Ok(());
        }
        let v = storm_scenario::space_view::view(&e, &base, viewer, &fams, true, sel);
        println!("{}", serde_json::to_string(&v).map_err(|x| x.to_string())?);
        return Ok(());
    }
    if orbits {
        // Orbits as flown, for an independent check (tools/space/storm-passages-reference.py).
        use storm_core::engine::space::Orbit;
        println!("#point;{:.12};{:.12};{:.3};{:.3}", sp.lat, sp.lon, e.start(), to);
        for s in &sp.sats {
            match &s.orbit {
                Orbit::Tle { line1, line2, no_drag } => {
                    let mut l1 = line1.clone();
                    if *no_drag && l1.len() >= 61 { l1.replace_range(53..61, " 00000-0"); }
                    println!("{};TLE;{};{}", s.name, l1, line2);
                }
                Orbit::Reference(r) => println!("{};REF;{:.6};{:.17e};{:.17e};{:.17e};{:.17e};{:.17e};{:.17e}", s.name, r.epoch_unix, r.ecc, r.incl, r.raan, r.argp, r.mean_anomaly, r.mean_motion),
            }
        }
        return Ok(());
    }
    if csv {
        println!("satellite;system;side;aos;los;max_elev_deg");
        for p in &sp.passes { let s = &sp.sats[p.sat as usize]; println!("{};{};{};{:.3};{:.3};{:.2}", s.name, s.system, side(s.side), p.aos, p.los, p.max_elev / storm_core::math::DEG); }
        return Ok(());
    }
    println!("{} — {} satellites (elements of {}), point {:.3}° {:.3}°, start {}", l.name, sp.sats.len(), sp.elements_date,
        sp.lat / storm_core::math::DEG, sp.lon / storm_core::math::DEG, e.start());
    for n in &sp.notes { println!("  {n}"); }
    let (mut blue, mut red) = (0, 0);
    for s in &sp.sats { match s.side { Some(0) => blue += 1, Some(1) => red += 1, _ => {} } }
    println!("  blue {blue}, red {red}, others {}", sp.sats.len() - blue - red);
    println!("{} passes; load with the first 24 h {load_s:.3} s, then {ext_s:.3} s", sp.passes.len());
    for p in sp.passes.iter().take(60) {
        let s = &sp.sats[p.sat as usize];
        println!("  T{:+8.1} min → T{:+8.1} min  max {:>5.1}°  {:<5} {}", (p.aos - e.start()) / 60.0, (p.los - e.start()) / 60.0, p.max_elev / storm_core::math::DEG, side(s.side), s.name);
    }
    Ok(())
}

/// Seed of the reference scenario of `run`, `demo` (and of the bench, `BenchConfig::default`).
const REFERENCE_SEED: u64 = 0x5702_2026;

/// Lot V0d (F-172): takes `--seed <n>` (or `--seed=n`) out of the arguments; the seed, if given.
fn split_seed(args: &[String]) -> Result<(Vec<String>, Option<u64>), String> {
    let (mut rest, mut seed) = (Vec::with_capacity(args.len()), None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let v = if a == "--seed" { Some(it.next().ok_or("--seed: a number is expected")?.as_str()) } else { a.strip_prefix("--seed=") };
        match v {
            Some(v) => seed = Some(parse_seed(v).ok_or_else(|| format!("--seed: {v:?} is not a number (decimal, or hexadecimal after 0x)"))?),
            None => rest.push(a.clone()),
        }
    }
    Ok((rest, seed))
}

/// A seed in decimal, or in hexadecimal after `0x`.
fn parse_seed(v: &str) -> Option<u64> {
    match v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) { Some(h) => u64::from_str_radix(h, 16).ok(), None => v.parse().ok() }
}

fn scenario_run(args: &[String]) -> Result<(), String> {
    use storm_core::engine::Task;
    let (args, seed) = split_seed(args)?;
    let args = &args[..];
    if args.len() < 4 { return Err("usage: storm scenario <base.bin> <scenario.toml> [minutes] [--seed <n>]".into()); }
    let base = load_base(&args[2]);
    let text = std::fs::read_to_string(&args[3]).map_err(|e| format!("{}: {e}", args[3]))?;
    // Space (lot P11.2): STORM_SPACE=1 switches it on, as the Options of the application.
    let space = std::env::var("STORM_SPACE").is_ok_and(|v| v == "1");
    let l = scenario::file::load_seeded(&text, &base, scenario::file::LoadOptions { space, geopolitics: true }, seed)?;
    let mut e = l.engine;
    // F-172: the seed of the random draws, to run the same simulation again (--seed).
    println!("seed {}{}", e.seed(), if seed.is_some() { " (given by --seed)" } else { "" });
    if e.space_enabled() {
        let sp = e.space();
        println!("space: {} satellites (elements of {}), {} passes in 24 h over {:.2}° {:.2}°", sp.sats.len(), sp.elements_date, sp.passes.len(),
            sp.lat / storm_core::math::DEG, sp.lon / storm_core::math::DEG);
        for n in &sp.notes { println!("  {n}"); }
    }
    // Realism of the networks (lot P9.9): STORM_NETS = full (default), simplified or off.
    match std::env::var("STORM_NETS").ok().as_deref() {
        Some("simplified") => e.set_net_mode(storm_core::engine::comms::NetMode::Simplified),
        Some("off") => e.set_net_mode(storm_core::engine::comms::NetMode::Off),
        _ => {}
    }
    if let Ok(dir) = std::env::var("STORM_GEO") {
        let g = storm_geo::land::GeoLand::open(&dir, 2048).map_err(|x| format!("{dir}: {x}"))?;
        e.set_land(std::sync::Arc::new(g));
        e.settle_ground();
        attach_ocean(&mut e, &dir)?;
        if let Some(r) = load_roads(&dir)? { e.set_roads(r); }
    }
    let minutes: f64 = arg(args, 4, 240.0);
    // Lot 131: safety end when the scenario sets none (STORM_MAX_HOURS, 96 by default, 0: none).
    e.default_end(std::env::var("STORM_MAX_HOURS").ok().and_then(|v| v.parse().ok()).unwrap_or(96.0));
    println!("{} — {} units, start {}", l.name, e.unit_count(), e.start());
    for u in e.units() {
        let Some(a) = e.arsenal(u.id) else { continue };
        let mut by: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
        for l in &a.launchers { *by.entry(l.weapon).or_default() += l.ready + l.reserve; }
        for s in &a.stores { *by.entry(s.weapon).or_default() += s.count; }
        let list: Vec<String> = by.iter().map(|(w, n)| format!("{} ×{n}", e.weapon_model(*w).map(|m| m.name.as_str()).unwrap_or("?"))).collect();
        println!("   arms {:>4} {:<24} channels {:>2}: {}", u.id.0, l.names.get(&u.id.0).map(String::as_str).unwrap_or(""), a.channels, list.join(", "));
    }
    let step = Tick((std::env::var("STORM_STEP_MIN").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(15.0) * 60.0 / TICK_S) as u64);
    let watch: Option<u32> = std::env::var("STORM_WATCH").ok().and_then(|v| v.parse().ok());
    let end = Tick((minutes * 60.0 / TICK_S) as u64);
    let wall = now();
    let trace_mun = std::env::var("STORM_MUN").ok();
    // TA-06 (28/12/2026): contact numbers per real object (STORM_CONTACTS=1, or 2 for each one).
    let mut tally = std::env::var("STORM_CONTACTS").is_ok_and(|v| v == "1" || v == "2").then(contacts::Tally::new);
    while e.tick() < end && e.ended().is_none() {
        if let Some(w) = &trace_mun {
            // Trace the munitions of one weapon model every second (debugging aid).
            let stop = Tick((e.tick().0 + step.0).min(end.0));
            while e.tick() < stop {
                e.run_until(Tick(e.tick().0 + 100));
                for m in e.munitions().iter().filter(|m| e.weapon_model(m.weapon).is_some_and(|x| x.name.contains(w.as_str()))) {
                    let (la, lo, al) = m.aim_point;
                    let d = storm_core::engine::motion::distance(m.lat, m.lon, la, lo);
                    let near = e.units().iter().filter(|u| u.alive && u.side != m.side).map(|u| (storm_core::engine::motion::distance(m.lat, m.lon, u.lat, u.lon), u.id.0)).fold((f64::INFINITY, 0), |a, b| if b.0 < a.0 { b } else { a });
                    println!("   mun {} t {:.0} alt {:.0} spd {:.0} hdg {:.0} to aim {:.0} m (aim alt {:.0}) lock {:?} nearest enemy {} at {:.0} m", m.id, m.t_flight, m.alt, m.spd, m.hdg / storm_core::math::DEG, d, al, m.lock, near.1, near.0);
                }
            }
            continue;
        }
        // Second by second, so that the run stops at the end of the scenario (lot 131).
        let stop = Tick((e.tick().0 + step.0).min(end.0));
        while e.tick() < stop && e.ended().is_none() {
            e.run_until(Tick((e.tick().0 + 100).min(stop.0)));
            if let Some(c) = tally.as_mut() { c.observe(&e); }
        }
        let units = e.units();
        let count = |f: &dyn Fn(&storm_core::engine::Unit) -> bool| units.iter().filter(|u| f(u)).count();
        let t = e.utc();
        let (sun, _, _) = {
            let u = &units[0];
            storm_core::astro::sun_moon_altitudes(u.lat, u.lon, t)
        };
        if let Some(w) = watch && let Some(u) = e.unit(storm_core::engine::UnitId(w)) {
            println!("   watch {w}: alt {:.0} spd {:.1} vs {:.1} fuel {:.0} alive {} {:?} roe {:?}", u.alt, u.spd, u.vs, u.fuel, u.alive, u.task, e.roe(u.id));
            if let Some(a) = e.arsenal(u.id) {
                for l in &a.launchers {
                    let m = e.weapon_model(l.weapon);
                    println!("      {} ready {} reserve {} arcs {:016b} salvo {:?} ranges {:?} seeker {:?} torpedo {:?}", m.map(|m| m.name.as_str()).unwrap_or("?"), l.ready, l.reserve, l.arcs, l.salvo, m.map(|m| m.range_max), m.and_then(|m| m.seeker), m.and_then(|m| m.torpedo));
                }
            }
            for t in e.picture(u.side).confirmed() {
                let (d, b) = storm_core::engine::motion::distance_bearing(u.lat, u.lon, t.lat, t.lon);
                let truth = e.unit(t.src).map(|x| storm_core::engine::motion::distance(x.lat, x.lon, t.lat, t.lon)).unwrap_or(-1.0);
                println!("      C{} dom {} solved {} class {:?} dist {:.0} brg {:.0} error {:.0} spd {:.1} hits {} off {:.0}", t.contact, t.domain, t.solved, t.class, d, b / storm_core::math::DEG, t.error, t.spd, t.hits, truth);
            }
        }
        let (b, r) = (e.picture(0), e.picture(1));
        let ident = |p: &storm_core::engine::sense::Picture| p.tracks.values().filter(|t| t.class == storm_core::engine::sense::Class::Identified).count();
        let passive = |p: &storm_core::engine::sense::Picture| p.tracks.values().filter(|t| !t.solved).count();
        // Lot P10.109: hostile by IFF (iff-v1), counted apart from the identified ones.
        let iff = |p: &storm_core::engine::sense::Picture| p.tracks.values().filter(|t| t.class != storm_core::engine::sense::Class::Identified && storm_core::engine::sense::iff_hostile(t, e.tick())).count();
        print!("tracks blue {:>2} ({:>2} id., {:>2} IFF, {:>2} bearing only) red {:>2} ({:>2} id., {:>2} IFF, {:>2} bearing only)  ", b.tracks.len(), ident(&b), iff(&b), passive(&b), r.tracks.len(), ident(&r), iff(&r), passive(&r));
        println!("T+{:>4.0} min  sun {:>5.1}°  patrol {:>2}  rtb {:>2}  grounded {:>2}  crashed {}  fuel min {:>4.0} kg",
            e.tick().0 as f64 * TICK_S / 60.0, sun / storm_core::math::DEG,
            count(&|u| matches!(u.task, Task::Patrol { .. })), count(&|u| u.task == Task::ReturnToBase),
            count(&|u| matches!(u.task, Task::Grounded { .. })), e.stats().crashes,
            units.iter().filter(|u| matches!(u.motion, storm_core::engine::Motion::Air(_))).map(|u| u.fuel).fold(f64::INFINITY, f64::min));
    }
    let secs = wall.elapsed().as_secs_f64();
    let minutes = e.tick().0 as f64 * TICK_S / 60.0;
    println!("simulated {minutes:.0} min in {secs:.1} s: {:.1}x real time (fingerprint {:016x})", minutes * 60.0 / secs.max(1e-9), e.fingerprint());
    if let Some(c) = &tally { c.report(); }
    // TA-09: launches by side and weapon, and how each ended (STORM_SHOTS=1).
    if std::env::var("STORM_SHOTS").is_ok_and(|v| v == "1") {
        use storm_core::engine::weapons::{Event, Outcome};
        let mut launched: std::collections::BTreeMap<u32, (u8, String)> = std::collections::BTreeMap::new();
        let mut tally: std::collections::BTreeMap<(u8, String), [u32; 5]> = std::collections::BTreeMap::new();
        for ev in e.engagements() {
            match ev {
                Event::Launch { munition, shooter, weapon, .. } => {
                    let side = e.unit(*shooter).map_or(9, |u| u.side);
                    let name = e.weapon_model(*weapon).map_or("?".to_string(), |w| w.name.clone());
                    tally.entry((side, name.clone())).or_default()[0] += 1;
                    launched.insert(*munition, (side, name));
                }
                Event::Effect { munition, outcome, .. } => if let Some(k) = launched.get(munition) {
                    let i = match outcome { Outcome::Killed => 1, Outcome::Damaged | Outcome::Impact => 2, _ => 3 };
                    tally.entry(k.clone()).or_default()[i] += 1;
                },
                Event::Intercept { munition, kill: true, .. } => if let Some(k) = launched.get(munition) { tally.entry(k.clone()).or_default()[4] += 1; },
                _ => {}
            }
        }
        for ((side, name), n) in &tally { println!("   shots side {side} {name:<40} fired {:>4} killed {:>3} hit {:>3} unharmed {:>3} intercepted-by-it {:>3}", n[0], n[1], n[2], n[3], n[4]); }
    }
    // Registry 50.4: the AI's operational decisions (STORM_AI=1), as the session log has them.
    if std::env::var("STORM_AI").is_ok_and(|v| v == "1") {
        for d in e.decisions().iter().filter(|d| matches!(d.level, storm_core::engine::ai::Level::Operational | storm_core::engine::ai::Level::Theatre)) {
            println!("   ai T+{:>4.0} min side {} {:?}: {}", d.tick.0 as f64 * TICK_S / 60.0, d.side, d.level, d.text);
        }
    }
    // Registry 26.37: STORM_DECISIONS=<text> lists the AI decisions containing that text
    // (STORM_DECISIONS=ai.attack for the attacks launched, deferred or aborted), for the campaigns.
    if let Ok(f) = std::env::var("STORM_DECISIONS") {
        for d in e.decisions().iter().filter(|d| d.text.contains(&f)) {
            println!("decision T+{:>4.0} min side {} {}", d.tick.0 as f64 * TICK_S / 60.0, d.side, d.text);
        }
    }
    if let Some(r) = e.ended() {
        let v = e.verdict();
        let side = |s: u8| if s == 0 { "blue" } else { "red" };
        println!("end at T+{:.0} min: {:?}; score blue {} red {}; losses blue {}/{} red {}/{}; verdict: {}", r.tick.0 as f64 * TICK_S / 60.0, r.reason,
            r.scores[0], r.scores[1], r.losses[0].0, r.losses[0].1, r.losses[1].0, r.losses[1].1,
            match v.winner { None => "draw".to_string(), Some(w) => format!("{} victory{}", side(w), if v.decisive { " (decisive)" } else { "" }) });
    }
    for u in e.units() {
        let n = l.names.get(&u.id.0).cloned().unwrap_or_default();
        // Registry 25.9d: the battery of a submarine or an underwater drone, when it has one.
        let bat = if u.battery > 0.0 { format!(" bat {:.1} kWh", u.battery / 3.6e6) } else { String::new() };
        println!("{:>3} {:<16} {:>8.4} {:>8.4} alt {:>6.0} spd {:>5.1} fuel {:>7.0}{bat} {:?}", u.id.0, n, u.lat / storm_core::math::DEG, u.lon / storm_core::math::DEG, u.alt, u.spd, u.fuel, u.task);
    }
    // Engagements (lot P5.10): the whole log in words (STORM_LOG=1), else a count by kind.
    let pname = |i: u32| base.platforms.get(i as usize).map(|p| p.name.clone()).unwrap_or_default();
    let lang = scenario::i18n::Lang::parse(&std::env::var("STORM_LANG").unwrap_or_default());
    let lines = scenario::log::lines(&e, &l.names, &pname, None, usize::MAX, lang);
    if std::env::var("STORM_LOG").is_ok() {
        for x in &lines { println!("  T+{:>6.1} min  {}", x.tick as f64 * TICK_S / 60.0, x.text); }
    }
    let mut by: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for x in &lines { *by.entry(x.kind).or_default() += 1; }
    println!("engagements: {by:?}");
    // P19 (recette des tutoriels) : les événements de scénario déclenchés, avec leur heure.
    if std::env::var("STORM_EVENTS").is_ok() {
        for ev in &e.scenario_events().events {
            println!("  event {:<28} {}", ev.name, ev.fired.map_or("—".to_string(), |t| format!("T+{:.1} min", t.0 as f64 * TICK_S / 60.0)));
        }
    }
    // AI decisions (lot P8): the whole log with STORM_AI_LOG=1, else a count.
    if !e.ai_sides().is_empty() {
        if std::env::var("STORM_AI_LOG").is_ok() {
            for d in e.decisions() {
                let side = if d.side == 0 { "bleu" } else { "rouge" };
                println!("  T+{:>6.1} min  IA {side} {:?}: {}", d.tick.0 as f64 * TICK_S / 60.0, d.level, scenario::i18n::msg(lang, &d.text));
            }
        }
        println!("AI decisions: {} ; orders lost (out of reach): {} ; missions: {}", e.decisions().len(), e.ai_orders_lost(),
                 e.missions().values().map(|m| format!("{} {:?}", m.name, m.state)).collect::<Vec<_>>().join(", "));
    }
    for u in e.units().iter().filter(|u| !u.alive) {
        println!("   lost: {:>3} {}", u.id.0, l.names.get(&u.id.0).cloned().unwrap_or_else(|| pname(u.platform)));
    }
    Ok(())
}

fn range(args: &[String]) -> Result<(), String> {
    let base = load_base(&args[2]);
    let needle = args[3].to_lowercase();
    for p in base.platforms.iter().filter(|p| p.name.to_lowercase().contains(&needle)) {
        let Some(m) = scenario::models::air_model_with(p, base.physics.get(&p.key)) else { println!("{} [{}]: no flight model", p.name, p.key); continue };
        let (lo, tlo) = scenario::models::ferry_range(&m, 300.0, 0.0);
        let (h, d, t) = scenario::models::best_range(&m, 0.0);
        println!("{} [{}] {:?} fuel {:.0} kg dry {:.0} kg n {:.1} flow factor {:?} — no reserve: low level {:.0} km ({:.1} h) — best {:.0} m: {:.0} km ({:.1} h)",
            p.name, p.key, m.wing, m.fuel_max, m.dry_mass, m.n_max, m.flow_factor, lo / 1000.0, tlo / 3600.0, h, d / 1000.0, t / 3600.0);
    }
    Ok(())
}

fn demo(args: &[String]) -> Result<(), String> {
    let (args, seed) = split_seed(args)?;
    let args = &args[..];
    if args.len() < 3 { return Err("a base file is expected (storm run|demo <base.bin> …)".into()); }
    let base = load_base(&args[2]);
    let (units, minutes): (usize, f64) = (arg(args, 3, 2000), arg(args, 4, 60.0));
    let end = Tick((minutes * 60.0 / TICK_S) as u64);
    let mid = Tick(end.0 / 2);
    let seed = seed.unwrap_or(REFERENCE_SEED);
    println!("STORM P1 demonstration: {units} units from the base, {minutes} simulated minutes, {} threads, seed {seed}", rayon::current_num_threads());

    // 1. Continuous run.
    let mut a = scenario::build(&base, units, seed)?;
    let initial = a.snapshot();
    let t0 = now();
    run_with_progress(&mut a, end, "step 1/3, continuous run");
    let wall = t0.elapsed().as_secs_f64();
    let fa = a.fingerprint();
    println!("1. continuous run   : {wall:.2}s wall, compression {:.1}x, fingerprint {fa:016x}", minutes * 60.0 / wall);

    // 2. Run to mid-course, save (copy between two ticks + background-able serialisation/write), resume.
    let mut b = scenario::build(&base, units, seed)?;
    run_with_progress(&mut b, mid, "step 2/3, run to the save");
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
    run_with_progress(&mut b, end, "step 2/3, resumed run");
    let fb = b.fingerprint();
    println!("2. save at {:.0} min : sim paused {:.1} ms, compress+write {:.1} ms ({} KiB), reload {:.1} ms; resumed fingerprint {fb:016x} {}",
        mid.seconds() / 60.0, pause * 1e3, write * 1e3, bytes.len() / 1024, load * 1e3, if fb == fa { "= continuous" } else { "DIFFERENT" });

    // 3. Replay from the initial image and the journal, with key frames.
    eprintln!("   step 3/3, replay from the journal (no progress bar, about as long as step 1)...");
    let t3 = now();
    let (r, c) = storm_core::engine::save::Replay::build(initial, a.journal().to_vec(), end, a.land(), a.roads())?;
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

/// Road network extraction (lot P6.2).
fn roads_build(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let f = |i: usize| args[i].parse::<f64>();
    let (lon0, lat0, lon1, lat1) = (f(4)?, f(5)?, f(6)?, f(7)?);
    let mut pm = storm_geo::vector::PmTiles::open(&args[2])?;
    let t0 = now();
    let (data, st) = storm_geo::roads::extract(&mut pm, lon0, lat0, lon1, lat1, |i, n| if i % 50 == 0 { eprintln!("row {i}/{n} ({:.0} s)", t0.elapsed().as_secs_f64()); })?;
    storm_geo::roads::save(&data, &args[3])?;
    println!("{} tiles, {} road lines, {} vertices ({} merged on tile edges)", st.tiles, st.lines, st.vertices, st.merged);
    println!("{} junctions, {} sections, {} intermediate points, {} bridges, {:.0} s", st.nodes, st.sections, st.points, st.bridges, t0.elapsed().as_secs_f64());
    for (c, (n, len)) in &st.by_class { println!("  {c:?}: {n} sections, {:.0} km", len / 1000.0); }
    println!("file: {} bytes", std::fs::metadata(&args[3])?.len());
    Ok(())
}

/// Fastest route between two points on a road file (lot P6.2).
fn roads_route(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let t0 = now();
    let net = storm_core::roads::RoadNet::new(storm_geo::roads::load(&args[2])?);
    println!("network loaded in {:.2} s: {} junctions, {} sections", t0.elapsed().as_secs_f64(), net.data.nodes.len(), net.data.sections.len());
    let mut sizes = net.comp_size.clone();
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    println!("{} components; largest {:?}; {} of under 200 junctions", sizes.len(), &sizes[..sizes.len().min(8)], sizes.iter().filter(|&&s| s < 200).count());
    let f = |i: usize| args[i].parse::<f64>().map(f64::to_radians);
    let (from, to) = ((f(3)?, f(4)?), (f(5)?, f(6)?));
    let tracked = args.get(7).map(String::as_str) != Some("wheeled");
    let v = args.get(8).and_then(|s| s.parse::<f64>().ok()).unwrap_or(60.0) / 3.6;
    let mass = args.get(9).and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0) * 1000.0;
    let t1 = now();
    let r = net.route(from, to, v, tracked, mass, &std::collections::BTreeSet::new());
    let ms = t1.elapsed().as_secs_f64() * 1000.0;
    match r {
        None => println!("no road route faster than driving straight ({ms:.1} ms)"),
        Some(w) => {
            let mut by: std::collections::BTreeMap<String, f64> = std::collections::BTreeMap::new();
            let (mut total, mut time) = (0.0, 0.0);
            for p in w.windows(2) {
                let d = storm_core::engine::motion::distance(p[0].lat, p[0].lon, p[1].lat, p[1].lon);
                total += d;
                let k = p[1].road.map(|c| c.factor(tracked)).unwrap_or(storm_core::roads::OFFROAD_PLAN);
                time += d / (v * k);
                *by.entry(p[1].road.map(|c| format!("{c:?}")).unwrap_or("off road".into())).or_default() += d;
            }
            println!("route: {} points, {:.1} km, about {:.0} min ({ms:.1} ms to compute)", w.len(), total / 1000.0, time / 60.0);
            for (k, d) in by { println!("  {k}: {:.1} km", d / 1000.0); }
            let direct = storm_core::engine::motion::distance(from.0, from.1, to.0, to.1);
            println!("straight line {:.1} km, about {:.0} min across country", direct / 1000.0, direct / (v * storm_core::roads::OFFROAD_PLAN) / 60.0);
        }
    }
    Ok(())
}

fn main() {
    storm_ai::install();
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--version") | Some("-V") => println!("{}", storm_core::version_string()),
        Some("bench") => {
            // F-172: `--seed <n>` replaces the reference seed (the expected hash holds for the default only).
            let (args, seed) = split_seed(&args).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
            let units = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2000);
            let seconds: f64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(600.0);
            let combat = args.get(4).map(String::as_str) != Some("calm");
            let mut cfg = BenchConfig { units, combat, ..Default::default() };
            if let Some(s) = seed { cfg.seed = s; println!("seed {s} (given by --seed)"); }
            let mut b = Bench::new(cfg);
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
        Some("formations") if args.len() >= 4 => {
            let base = load_base(&args[2]);
            let needle = args[3].to_lowercase();
            for f in base.formations.iter().filter(|f| f.name.to_lowercase().contains(&needle) || f.nation.to_lowercase() == needle) {
                let fs = scenario::file::FormationFileSpec { name: f.name.clone(), formation: f.key.clone(), nation: None, side: "blue".into(), lat: 0.0, lon: 0.0,
                    heading: 0.0, goto: None, speed_kt: None, delay_min: 0.0, roe: None, emcon: None, replace: vec![], base: None, ship: None, alt_m: None };
                let v = scenario::file::formation_vehicles(&base, &fs).unwrap_or_default();
                let mut by: std::collections::BTreeMap<&str, u32> = std::collections::BTreeMap::new();
                for (_, n) in &v { *by.entry(n.as_str()).or_default() += 1; }
                println!("{}\t{}\t{}\t{:?}\t{} vehicles {:?}", f.key, f.nation, f.name, f.kind, v.len(), by);
            }
        }
        Some("vehicles") if args.len() >= 4 => {
            // Combat vehicle of each ground platform matching a name, as the scenario builds it (lot P6.4).
            let base = load_base(&args[2]);
            let needle = args[3].to_lowercase();
            let mut e = storm_core::engine::Engine::new(0);
            let mut cache = std::collections::BTreeMap::new();
            for p in base.platforms.iter().filter(|p| p.name.to_lowercase().contains(&needle)) {
                let Some(kit) = p.ground.as_ref().map(|g| &g.value) else { continue };
                let v = scenario::ground::vehicle(&mut e, &base, &mut cache, p, kit);
                println!("{} [{}] {:?} — KE {:?} mm, CE {:?} mm, ERA {:?} {:?} (in armour {:?}), APS {} ×{}, smoke {}, rangefinder {}, FC {:.2}, stab {}, thermal {}, {:.1}×{:.1}+{:.1} m",
                    p.name, p.class, v.class, v.ke.map(|x| (x * 1e3) as i32), v.ce.map(|x| (x * 1e3) as i32), v.era, v.era_left, v.era_in_armour,
                    if v.aps_hard { "hard" } else { "soft" }, v.aps_shots, v.smoke, v.rangefinder, v.fire_control, v.stabilised, v.thermal, v.width, v.hull_h, v.turret_h);
                for g in &v.guns {
                    let m = e.direct_model(g.model).expect("model");
                    println!("    {} {:?} {:.1} km (practical {:.1} km) KE {:.0} mm @{:.1} km CE {:.0} mm{}{}{} — HE {} AP {} HEAT {} APFSDS {}", m.name, m.kind, m.range / 1e3,
                        storm_core::engine::combat::practical_range(&v, g, m) / 1e3,
                        m.pen_ke * 1e3, m.ke_range / 1e3, m.pen_ce * 1e3, if m.tandem { " tandem" } else { "" }, if m.top_attack { " top" } else { "" },
                        if m.anti_era { " anti-ERA" } else { "" }, g.he, g.ap, g.heat, g.sabot);
                }
            }
        }
        Some("ground-los") if args.len() >= 7 => {
            // Line of sight between two ground vehicles (lot P6.4): profile and masking.
            use storm_core::math::DEG;
            let g = storm_geo::land::GeoLand::open(&args[2], 64).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
            let v: Vec<f64> = args[3..7].iter().filter_map(|x| x.parse().ok()).collect();
            use storm_core::ground::Land;
            let mut e = storm_core::engine::Engine::new(0);
            for (i, (la, lo)) in [(v[0], v[1]), (v[2], v[3])].into_iter().enumerate() {
                e.spawn(storm_core::engine::UnitSpec { id: storm_core::engine::UnitId(i as u32), side: 0, platform: 0, lat: la * DEG, lon: lo * DEG,
                    alt: g.elevation(la * DEG, lo * DEG), hdg: 0.0, max_speed: 0.0, motion: storm_core::engine::Motion::Kinematic, spd: 0.0, fuel: 0.0, home: None }).expect("spawn");
            }
            let (a, b) = (e.unit(storm_core::engine::UnitId(0)).expect("a"), e.unit(storm_core::engine::UnitId(1)).expect("b"));
            let memo = storm_core::engine::sense::LosMemo::default();
            for k in 0..=10 {
                let f = f64::from(k) / 10.0;
                let (la, lo) = (a.lat + f * (b.lat - a.lat), a.lon + f * (b.lon - a.lon));
                println!("{:.0}% elevation {:.1} m, cover {:?} (+{:.0} m)", f * 100.0, g.elevation(la, lo), g.cover(la, lo), g.cover(la, lo).obstacle_height());
            }
            println!("masked at hull {} / full height {}", storm_core::engine::sense::ground_masked(&g, &memo, &a, &b, 2.5, 1.3),
                storm_core::engine::sense::ground_masked(&g, &memo, &a, &b, 2.5, 2.2));
        }
        Some("roads-build") if args.len() >= 8 => if let Err(e) = roads_build(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("roads") if args.len() >= 7 => if let Err(e) = roads_route(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("terrain") if args.len() >= 4 => if let Err(e) = terrain(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("range") if args.len() >= 4 => if let Err(e) = range(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("calibrate") if args.len() >= 4 => if let Err(e) = calibrate(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("radar") if args.len() >= 4 => if let Err(e) = radar(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("ground") if args.len() >= 4 => if let Err(e) = ground(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("endurance") if args.len() >= 4 => if let Err(e) = endurance(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("land") if args.len() >= 5 => {
            match storm_geo::land::GeoLand::open(&args[2], 64) {
                Ok(g) => for p in args[3..].chunks(2) {
                    let (Ok(la), Some(Ok(lo))) = (p[0].parse::<f64>(), p.get(1).map(|v| v.parse::<f64>())) else { continue };
                    println!("{la:.5} {lon:.5}: surface {:.1} m, bare {:.1} m, cover {:?}, ground surface {:.1} m",
                        g.surface().height(la, lo), g.bare_height(la, lo), g.cover_at(la, lo), g.ground_surface(la, lo), lon = lo);
                },
                Err(e) => { eprintln!("{e}"); std::process::exit(1); }
            }
        }
        // storm tl <stoc> <month> <lat> <lon> <zs> <zr> <f Hz> [sea state]: profile and STORM's
        // transmission loss every km (lot P4.6, comparison with a reference solution).
        Some("kinematics") if args.len() >= 3 => kinematics_check(&load_base(&args[2])),
        Some("loadouts") if args.len() >= 4 => loadouts(&load_base(&args[2]), &args[3]),
        Some("tl") if args.len() >= 9 => {
            let (m, la, lo): (u32, f64, f64) = (arg(&args, 3, 2), arg(&args, 4, 57.3), arg(&args, 5, 20.1));
            let (zs, zr, f, ss): (f64, f64, f64, f64) = (arg(&args, 6, 50.0), arg(&args, 7, 50.0), arg(&args, 8, 1000.0), arg(&args, 9, 0.0));
            // "-" instead of a climatology: a profile "z:c z:c …" on standard input (test cases).
            let p: Vec<(f64, f64)> = if args[2] == "-" {
                let mut s = String::new();
                std::io::Read::read_to_string(&mut std::io::stdin(), &mut s).ok();
                s.split_whitespace().filter_map(|t| { let (z, c) = t.split_once(':')?; Some((z.parse().ok()?, c.parse().ok()?)) }).collect()
            } else {
                let o = storm_geo::ocean::Ocean::open(&args[2]).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
                o.profile(storm_geo::ocean::Field::SoundSpeed, m, la, lo)
            };
            println!("profile {}", p.iter().map(|(z, c)| format!("{z:.1}:{c:.2}")).collect::<Vec<_>>().join(" "));
            let t = storm_core::acoustic::transmission_loss(&p, zs, zr, f, ss);
            println!("tl {}", (1..=40).map(|k| format!("{:.1}", storm_core::acoustic::tl_at(&t, k as f64 * 1000.0))).collect::<Vec<_>>().join(" "));
        }
        Some("tl-build") if args.len() >= 4 => if let Err(e) = tl_build(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("ocean") if args.len() >= 6 => {
            let o = storm_geo::ocean::Ocean::open(&args[2]).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
            let (m, la, lo): (u32, f64, f64) = (arg(&args, 3, 1), arg(&args, 4, 57.3), arg(&args, 5, 20.1));
            use storm_geo::ocean::Field;
            let (c, t, s) = (o.profile(Field::SoundSpeed, m, la, lo), o.profile(Field::Temperature, m, la, lo), o.profile(Field::Salinity, m, la, lo));
            println!("month {m}, {la} N {lo} E ({} years from {}):", o.years, o.first_year);
            for k in 0..c.len() { println!("{:6.1} m  c {:7.1} m/s  T {:5.2} °C  S {:5.2}", c[k].0, c[k].1, t[k].1, s[k].1); }
        }
        Some("scenario") if args.len() >= 4 => if let Err(e) = scenario_run(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("weather") if args.len() >= 8 => if let Err(e) = weather_cmd(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("passes") if args.len() >= 4 => if let Err(e) = passes(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("gnss-demo") if args.len() >= 3 => if let Err(e) = gnss_demo(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("geo-demo") if args.len() >= 3 => if let Err(e) = geo_demo(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("space-demo") if args.len() >= 3 => if let Err(e) = space_demo(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("counterspace-demo") if args.len() >= 3 => if let Err(e) = counterspace_demo(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("warning-demo") if args.len() >= 3 => if let Err(e) = warning_demo(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("satcom-demo") if args.len() >= 3 => if let Err(e) = satcom_demo(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("gnss") if args.len() >= 4 => if let Err(e) = gnss(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("intel") if args.len() >= 4 => if let Err(e) = intel(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("preview-bench") if args.len() >= 3 => if let Err(e) = preview_bench(&args) { eprintln!("{e}"); std::process::exit(1); },
        Some("strike-bench") if args.len() >= 3 => strike_bench::run(&load_base(&args[2]), arg(&args, 3, 10)),
        Some("version") | None => println!("{}", storm_core::version_string()),
        Some(other) => { eprintln!("unknown command: {other}"); std::process::exit(2); }
    }
}

/// Registry 48.7: cost of the preview of paused orders (`Engine::preview`, what the paused
/// interface shows), on the 2000-unit world built from the base and on each scenario given, with
/// `--orders` (50 by default) movement orders waiting for the next tick.
/// `--minutes` (1 by default) simulated first, so that tracks, missions and logs are filled.
/// Usage: storm preview-bench <base.bin> [scenario.toml …] [--orders <n>] [--units <n>] [--minutes <m>]
fn preview_bench(args: &[String]) -> Result<(), String> {
    let base = load_base(&args[2]);
    let (mut files, mut orders, mut units, mut minutes) = (Vec::new(), 50usize, 2000usize, 1.0f64);
    let mut i = 3;
    while i < args.len() {
        match args[i].as_str() {
            "--orders" => { orders = arg(args, i + 1, 50); i += 2; }
            "--units" => { units = arg(args, i + 1, 2000); i += 2; }
            "--minutes" => { minutes = arg(args, i + 1, 1.0); i += 2; }
            f => { files.push(f.to_string()); i += 1; }
        }
    }
    let mut worlds: Vec<(String, Engine)> = vec![(format!("{units}-unit world"), scenario::build(&base, units, REFERENCE_SEED)?)];
    for f in &files {
        let text = std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?;
        let l = scenario::file::load_seeded(&text, &base, scenario::file::LoadOptions { space: false, geopolitics: true }, Some(1))?;
        worlds.push((f.clone(), l.engine));
    }
    for (name, mut e) in worlds {
        e.run_until(Tick(e.tick().0 + (minutes * 60.0 / TICK_S) as u64));
        let ids: Vec<_> = e.units().iter().filter(|u| u.alive).map(|u| (u.id, u.lat, u.lon)).take(orders).collect();
        for &(id, lat, lon) in &ids { e.submit(storm_core::engine::Command::Goto { unit: id, lat: lat + 0.001, lon, speed: 10.0 }); }
        let before = e.fingerprint();
        let n = 5;
        let (mut snap, mut restore, mut total) = (0.0, 0.0, 0.0);
        for _ in 0..n {
            let t0 = now();
            let s = e.snapshot();
            snap += t0.elapsed().as_secs_f64();
            let t0 = now();
            let _ = Engine::from_snapshot(&s)?;
            restore += t0.elapsed().as_secs_f64();
            let t0 = now();
            let p = e.preview()?;
            total += t0.elapsed().as_secs_f64();
            drop(p);
        }
        if e.fingerprint() != before { return Err(format!("{name}: the preview changed the engine")); }
        let ms = |x: f64| x * 1000.0 / n as f64;
        println!("{name} after {minutes} min: {} units, {} orders due, journal {}; preview {:.1} ms (snapshot {:.1} ms, restore {:.1} ms; mean of {n})",
            e.unit_count(), ids.len(), e.journal().len(), ms(total), ms(snap), ms(restore));
    }
    Ok(())
}

/// Weather field of a scenario at a time, over a box, as JSON (lot P15): the same data the map draws.
fn weather_cmd(args: &[String]) -> Result<(), String> {
    let text = std::fs::read_to_string(&args[2]).map_err(|e| format!("{}: {e}", args[2]))?;
    let f: scenario::file::ScenarioFile = toml::from_str(&text).map_err(|e| e.to_string())?;
    let w = f.weather.as_ref().map(scenario::file::weather).transpose()?.unwrap_or_default();
    let n = |i: usize, d: f64| -> Result<f64, String> { args.get(i).map(|v| v.parse::<f64>().map_err(|_| format!("bad number {v:?}"))).unwrap_or(Ok(d)) };
    let t = storm_core::time::Tick((n(3, 0.0)?.max(0.0) * 60.0 / storm_core::time::TICK_S).round() as u64);
    let v = scenario::weather_view::field(&w, t, [n(4, 0.0)?, n(5, 0.0)?, n(6, 0.0)?, n(7, 0.0)?],
                                          (n(8, 160.0)? as usize, n(9, 100.0)? as usize), (n(10, 12.0)? as usize, n(11, 8.0)? as usize));
    println!("{}", serde_json::to_string(&v).map_err(|e| e.to_string())?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{parse_seed, split_seed};

    fn args(v: &[&str]) -> Vec<String> { v.iter().map(|s| s.to_string()).collect() }

    /// Lot V0d (F-172): `--seed <n>` and `--seed=n` are taken out of the arguments, anywhere.
    #[test]
    fn seed_option_is_taken_out_of_the_arguments() {
        let (rest, seed) = split_seed(&args(&["storm", "scenario", "b.bin", "s.toml", "5", "--seed", "42"])).unwrap();
        assert_eq!((rest, seed), (args(&["storm", "scenario", "b.bin", "s.toml", "5"]), Some(42)));
        let (rest, seed) = split_seed(&args(&["storm", "scenario", "--seed=0x5702", "b.bin", "s.toml"])).unwrap();
        assert_eq!((rest, seed), (args(&["storm", "scenario", "b.bin", "s.toml"]), Some(0x5702)));
        let (rest, seed) = split_seed(&args(&["storm", "scenario", "b.bin", "s.toml"])).unwrap();
        assert_eq!((rest.len(), seed), (4, None));
        assert!(split_seed(&args(&["storm", "scenario", "b.bin", "s.toml", "--seed"])).is_err());
        assert!(split_seed(&args(&["storm", "scenario", "--seed", "abc", "b.bin", "s.toml"])).is_err());
        assert_eq!(parse_seed("18446744073709551615"), Some(u64::MAX));
    }
}
