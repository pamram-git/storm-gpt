//! Reference scenario generated from the compiled equipment base (lot P1.8, decision of P,
//! 17/11/2026), until hand-written TOML scenarios exist.
//!
//! Real platforms of the base, Russia in the east (Kaliningrad, Baltic states border), the
//! eight riparian states in the west; every unit is ordered towards the other side's area.
//! Deterministic: platform choice and positions come from counter-based draws.

pub mod arms;
pub mod borders;
pub mod file;
pub mod orbits;
pub mod ground;
pub mod i18n;
pub mod log;
pub mod sound;
pub mod models;
pub mod space_view;
pub mod intel_view;
pub mod gnss_view;
pub mod geo_view;
pub mod weather_view;

use storm_core::engine::{Command, Engine, Motion, UnitId, UnitSpec};
use storm_core::math::DEG;
use storm_core::rng::{uniform, Stream};
use storm_data::{Base, Domain};

/// Share of units per domain: air 30 %, surface 19 %, subsurface 1 %, ground 50 % (as in E12).
const MIX: [(Domain, f64); 4] = [(Domain::Air, 0.30), (Domain::Surface, 0.19), (Domain::Subsurface, 0.01), (Domain::Ground, 0.50)];

fn area(red: bool) -> ((f64, f64), (f64, f64)) {
    // (lat range, lon range) in degrees.
    if red { ((54.3, 59.5), (20.5, 30.0)) } else { ((53.5, 59.5), (10.0, 19.0)) }
}

/// Build the engine with `n` units and their initial orders (applied at tick 1).
pub fn build(base: &Base, n: usize, seed: u64) -> Result<Engine, String> {
    let mut e = Engine::new(seed);
    let mut sensor_cache = std::collections::BTreeMap::new();
    // Candidate platforms per (side, domain), in base order (deterministic); ground groups excluded.
    let pick = |red: bool, d: Domain| -> Vec<(u32, f64)> {
        base.platforms.iter().enumerate()
            .filter(|(_, p)| p.domain == d && !p.class.starts_with("dbs-group-"))
            .filter(|(_, p)| p.nations.iter().any(|x| x == "RU") == red)
            .map(|(i, p)| (i as u32, p.max_speed.as_ref().map(|t| t.value).unwrap_or(10.0)))
            .collect()
    };
    let mut lists = Vec::new();
    for red in [false, true] { for (d, _) in MIX { lists.push(((red, d), pick(red, d))); } }
    let r = |i: usize, k: u64| uniform(seed, Stream::Setup, i as u64, k, 0);
    // One flight model per aircraft type in play, registered on first use (deterministic order).
    let mut air: std::collections::BTreeMap<u32, Option<(u32, f64)>> = std::collections::BTreeMap::new();
    let mut sea_models: std::collections::BTreeMap<u32, Option<(u32, f64)>> = std::collections::BTreeMap::new();
    let mut ground_models: std::collections::BTreeMap<u32, Option<(u32, f64)>> = std::collections::BTreeMap::new();
    for i in 0..n {
        let red = i % 2 == 1;
        let x = r(i, 1);
        let mut acc = 0.0;
        let d = MIX.iter().find(|(_, s)| { acc += s; x < acc }).map(|(d, _)| *d).unwrap_or(Domain::Ground);
        let cands = &lists.iter().find(|(k, _)| *k == (red, d)).ok_or("no candidate list")?.1;
        if cands.is_empty() { return Err(format!("no platform for side {red} domain {d:?}")); }
        let (platform, vmax) = cands[(r(i, 2) * cands.len() as f64) as usize % cands.len()];
        let ((la0, la1), (lo0, lo1)) = area(red);
        let lat = (la0 + r(i, 3) * (la1 - la0)) * DEG;
        let lon = (lo0 + r(i, 4) * (lo1 - lo0)) * DEG;
        let alt = if d == Domain::Air { 3000.0 + r(i, 5) * 9000.0 } else if d == Domain::Subsurface { -100.0 } else { 0.0 };
        let id = UnitId(i as u32 + 1);
        let model = if d == Domain::Air {
            *air.entry(platform).or_insert_with(|| models::air_model_with(&base.platforms[platform as usize], base.physics.get(&base.platforms[platform as usize].key)).map(|m| {
                let fuel = m.fuel_max;
                (e.add_air_model(m), fuel)
            }))
        } else { None };
        let sea = if matches!(d, Domain::Surface | Domain::Subsurface) {
            *sea_models.entry(platform).or_insert_with(|| models::add_sea_model(&mut e, &base.platforms[platform as usize]).map(|k| {
                let fuel = e.sea_model(k).expect("just added").fuel_max;
                (k, fuel)
            }))
        } else { None };
        let ground = if d == Domain::Ground {
            *ground_models.entry(platform).or_insert_with(|| models::ground_model(&base.platforms[platform as usize]).map(|m| {
                let fuel = m.fuel_max;
                let k = e.add_ground_model(m);
                if let Some(t) = &base.platforms[platform as usize].mass { e.set_ground_mass(k, t.value); }
                (k, fuel)
            }))
        } else { None };
        let (motion, spd, fuel, speed) = match (model, sea) {
            // Aircraft fly at the cruise speed of their tables, on full internal fuel.
            (Some((k, fuel)), _) => { let v = e.air_model(k).map(|m| m.v_cruise(alt)).unwrap_or(vmax); (Motion::Air(k), v, fuel, v) }
            // Ships and submarines sail at the second (cruise) row of the plant they use at that depth.
            (None, Some((k, fuel))) => {
                let v = e.sea_model(k).and_then(|m| {
                    let st = storm_core::naval::SeaState { v: 0.0, h: alt, hdg: 0.0, fuel: m.fuel_max, battery: m.battery_max, aip: m.aip_max, vs: 0.0 };
                    m.plant(&st).map(|p| { let r = &p.band(alt).rows; r[1.min(r.len() - 1)].0 })
                }).unwrap_or(vmax);
                (Motion::Sea(k), 0.0, fuel, v)
            }
            _ => match ground {
                // Vehicles drive at their road speed; the land slows them down.
                Some((k, fuel)) => (Motion::Ground(k), 0.0, fuel, vmax),
                None => (Motion::Kinematic, 0.0, 0.0, vmax),
            },
        };
        e.spawn(UnitSpec { id, side: red as u8, platform, lat, lon, alt, hdg: 0.0, max_speed: vmax, motion, spd, fuel, home: None })?;
        models::fit_sensors(&mut e, base, &mut sensor_cache, id, &base.platforms[platform as usize], None)?;
        arms::fit_weapons(&mut e, base, &mut sensor_cache, id, &base.platforms[platform as usize], None, None, None)?;
        models::place_sensors(&mut e, base, &sensor_cache, id, &base.platforms[platform as usize])?;
        let ((ta0, ta1), (to0, to1)) = area(!red);
        e.submit(Command::Goto { unit: id, lat: (ta0 + r(i, 6) * (ta1 - ta0)) * DEG, lon: (to0 + r(i, 7) * (to1 - to0)) * DEG, speed });
    }
    Ok(e)
}
