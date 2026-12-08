//! SQLite export of the compiled base (lot P0, task P0.9) and physical bound checks (P0.10).
//!
//! The SQLite file is the readable reference (encyclopedia, editor, ad-hoc queries): one row per
//! value with its unit, source and confidence. The binary base stays what the engine loads.

use rusqlite::{params, Connection};
use std::path::Path;
use storm_data::*;

fn src_text(s: &Source) -> (String, String) {
    match s {
        Source::Imported => ("Imported".into(), String::new()),
        Source::Manual { reference } => ("Manual".into(), reference.clone()),
        Source::ClassTemplate { class } => ("ClassTemplate".into(), class.clone()),
        Source::Default => ("Default".into(), String::new()),
        Source::Reconstructed { class, origin } => (format!("Reconstructed{class}"), origin.clone()),
    }
}

/// Write the base as SQLite; the file is recreated from scratch.
pub fn sqlite(b: &Base, path: &Path) -> Result<(), String> {
    let e = |x: rusqlite::Error| x.to_string();
    if path.exists() { std::fs::remove_file(path).map_err(|x| x.to_string())?; }
    let mut c = Connection::open(path).map_err(e)?;
    c.execute_batch("
        create table meta(key text primary key, value text);
        create table platform(key text primary key, name text, domain text, class text, nations text);
        create table platform_value(platform text, field text, aspect text, value real, unit text, source text, source_ref text, confidence text);
        create table sensor(key text primary key, name text, kind text, range_max_m real, peak_power_w real, freq_low real, freq_high real);
        create table weapon(key text primary key, name text, kind text, range_air_m real, range_surface_m real, range_land_m real, mass_kg real,
                            pen_kinetic_m real, pen_shaped_m real);
        create table platform_sensor(platform text, sensor text);
        create table platform_engine(platform text, engine text, name text, kind text, count integer, thrust_mil_n real, thrust_ab_n real,
                                     sfc_mil real, sfc_ab real, source text, source_ref text, confidence text);
        create table engine_performance(platform text, engine text, alt_min_m real, alt_max_m real, throttle text, speed_ms real, consumption_kgs real);
        create table platform_fuel(platform text, kind text, capacity real, unit text, source text, source_ref text, confidence text);
        create table platform_weapon(platform text, weapon text);
        create index pv_platform on platform_value(platform);").map_err(e)?;
    let t = c.transaction().map_err(e)?;
    {
        t.execute("insert into meta values ('format', ?1), ('theatre', ?2), ('year', ?3)", params![b.format, b.theatre, b.year]).map_err(e)?;
        let mut p_ins = t.prepare("insert into platform values (?1, ?2, ?3, ?4, ?5)").map_err(e)?;
        let mut v_ins = t.prepare("insert into platform_value values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)").map_err(e)?;
        let mut ps = t.prepare("insert into platform_sensor values (?1, ?2)").map_err(e)?;
        let mut pw = t.prepare("insert into platform_weapon values (?1, ?2)").map_err(e)?;
        let mut pe = t.prepare("insert into platform_engine values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)").map_err(e)?;
        let mut pp = t.prepare("insert into engine_performance values (?1, ?2, ?3, ?4, ?5, ?6, ?7)").map_err(e)?;
        let mut pf = t.prepare("insert into platform_fuel values (?1, ?2, ?3, ?4, ?5, ?6, ?7)").map_err(e)?;
        for p in &b.platforms {
            p_ins.execute(params![p.key, p.name, format!("{:?}", p.domain), p.class, p.nations.join(",")]).map_err(e)?;
            let mut val = |field: &str, aspect: &str, v: f64, unit: &str, s: &Source, cf: Confidence| -> Result<(), String> {
                let (src, r) = src_text(s);
                v_ins.execute(params![p.key, field, aspect, v, unit, src, r, format!("{cf:?}")]).map(|_| ()).map_err(e)
            };
            if let Some(t) = &p.in_service { val("in_service_from", "", t.value.0 as f64, "year", &t.source, t.confidence)?;
                                             if t.value.1 > 0 { val("in_service_to", "", t.value.1 as f64, "year", &t.source, t.confidence)?; } }
            for (f, t, u) in [("length", &p.length, "m"), ("width", &p.width, "m"), ("height", &p.height, "m"), ("mass", &p.mass, "kg"), ("max_speed", &p.max_speed, "m/s")] {
                if let Some(t) = t { val(f, "", t.value, u, &t.source, t.confidence)?; }
            }
            if let Some(t) = &p.crew { val("crew", "", t.value as f64, "persons", &t.source, t.confidence)?; }
            if let Some(t) = &p.rcs {
                for (a, v) in [("front", t.value.front), ("side", t.value.side), ("rear", t.value.rear), ("top", t.value.top)] { val("rcs", a, v, "m2", &t.source, t.confidence)?; }
            }
            for (f, m) in [("armour_kinetic", &p.armour.kinetic), ("armour_shaped", &p.armour.shaped)] {
                for (face, t) in m { val(f, &format!("{face:?}"), t.value, "m RHA", &t.source, t.confidence)?; }
            }
            if let Some(t) = &p.propulsion {
                let (src, r) = src_text(&t.source);
                for g in &t.value {
                    pe.execute(params![p.key, g.key, g.name, format!("{:?}", g.kind), g.count, g.thrust_military, g.thrust_afterburner,
                                       g.sfc_military, g.sfc_afterburner, src, r, format!("{:?}", t.confidence)]).map_err(e)?;
                    for x in &g.performance {
                        pp.execute(params![p.key, g.key, x.alt_min, x.alt_max, format!("{:?}", x.throttle), x.speed, x.consumption]).map_err(e)?;
                    }
                }
            }
            if let Some(t) = &p.fuel {
                let (src, r) = src_text(&t.source);
                for k in &t.value {
                    pf.execute(params![p.key, format!("{:?}", k.kind), k.capacity, if k.kind.is_mass() { "kg" } else { "imported energy unit" }, src, r, format!("{:?}", t.confidence)]).map_err(e)?;
                }
            }
            for s in &p.sensors { ps.execute(params![p.key, s]).map_err(e)?; }
            for w in &p.weapons { pw.execute(params![p.key, w]).map_err(e)?; }
        }
        let v = |t: &Option<Traced<f64>>| t.as_ref().map(|t| t.value);
        let mut s_ins = t.prepare("insert into sensor values (?1, ?2, ?3, ?4, ?5, ?6, ?7)").map_err(e)?;
        for s in &b.sensors {
            let (lo, hi) = s.frequency.as_ref().map(|t| (Some(t.value.0), Some(t.value.1))).unwrap_or((None, None));
            s_ins.execute(params![s.key, s.name, s.kind, v(&s.range_max), v(&s.peak_power), lo, hi]).map_err(e)?;
        }
        let mut w_ins = t.prepare("insert into weapon values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)").map_err(e)?;
        for w in &b.weapons {
            w_ins.execute(params![w.key, w.name, w.kind, v(&w.range_air_max), v(&w.range_surface_max), v(&w.range_land_max), v(&w.mass),
                                  v(&w.penetration_kinetic), v(&w.penetration_shaped)]).map_err(e)?;
        }
    }
    t.commit().map_err(e)
}

/// Physical bounds per domain (SI). A value outside is reported, never silently corrected.
fn bounds(d: Domain, field: &str) -> Option<(f64, f64)> {
    use Domain::*;
    Some(match (d, field) {
        (Air, "length") => (0.3, 90.0),          (Air, "mass") => (0.5, 700_000.0),       (Air, "max_speed") => (10.0, 1100.0),
        (Surface, "length") => (2.0, 350.0),     (Surface, "mass") => (500.0, 120_000_000.0), (Surface, "max_speed") => (1.0, 40.0),
        (Subsurface, "length") => (0.5, 180.0),  (Subsurface, "mass") => (10.0, 50_000_000.0), (Subsurface, "max_speed") => (0.5, 25.0),
        (Ground, "length") => (0.5, 20.0),       (Ground, "mass") => (20.0, 200_000.0),  (Ground, "max_speed") => (0.5, 42.0),
        (Facility, "length") => (0.5, 6000.0),   (Facility, "width") => (0.1, 6000.0),
        (_, "width") => (0.1, 120.0),
        (_, "crew") => (0.0, 5000.0),
        // Lot B5: an aircraft carrier or a large amphibious ship reaches 2·10^6 m2 by Skolnik's law.
        (Surface, "rcs") => (0.0, 5e6),
        (_, "rcs") => (0.0, 1e5),
        (Ground, "armour") => (0.0, 2.5),
        _ => return None,
    })
}

/// Plausible range on internal fuel at cruise (m), per domain: wider than any real platform of
/// the theatre, so that only data errors fall outside.
pub fn range_bounds(d: Domain) -> Option<(f64, f64)> {
    Some(match d {
        Domain::Air => (50e3, 30_000e3),
        Domain::Surface => (100e3, 60_000e3),
        Domain::Subsurface => (300e3, 40_000e3),
        Domain::Ground => (100e3, 1500e3),
        Domain::Facility => return None,
    })
}

/// Check every platform value against its physical bounds; returns (count, French report section).
pub fn checks(b: &Base) -> (usize, String) {
    let mut out = Vec::new();
    for p in &b.platforms {
        // Lot B5: an installation of the reconstructed base (dbs:facility:…) is compiled as a ground
        // unit; it keeps the bounds of the installations (a runway is 2 500 m long).
        let dom = if p.key.starts_with("dbs:facility:") { Domain::Facility } else { p.domain };
        let mut chk = |field: &str, v: f64, s: &Source| {
            // Lot V0c: a fixed ground station (Pole-21 jamming modules on masts) publishes a top speed
            // of exactly 0 (`speed_max_road`); that is a fact, not a data error.
            if dom == Domain::Ground && field == "max_speed" && v == 0.0 { return; }
            if let Some((lo, hi)) = bounds(dom, field).filter(|(lo, hi)| !(*lo..=*hi).contains(&v)) {
                let (src, r) = src_text(s);
                out.push(format!("| {} | {} | {field} | {v} | {lo} – {hi} | {src} {r} |", p.name, p.key));
            }
        };
        for (f, t) in [("length", &p.length), ("width", &p.width), ("mass", &p.mass), ("max_speed", &p.max_speed)] {
            if let Some(t) = t { chk(f, t.value, &t.source); }
        }
        if let Some(t) = &p.crew { chk("crew", t.value as f64, &t.source); }
        if let Some(t) = &p.rcs { for v in [t.value.front, t.value.side, t.value.rear, t.value.top] { chk("rcs", v, &t.source); } }
        for t in p.armour.kinetic.values().chain(p.armour.shaped.values()) { chk("armour", t.value, &t.source); }
        if let (Some(r), Some((lo, hi)), Some(t)) = (p.range_estimate(), range_bounds(p.domain), p.fuel.as_ref())
            && !(lo..=hi).contains(&r) {
            let (src, rf) = src_text(&t.source);
            out.push(format!("| {} | {} | range (cruise) | {:.0} km | {:.0} – {:.0} km | {src} {rf} |", p.name, p.key, r / 1000.0, lo / 1000.0, hi / 1000.0));
        }
        if let Some(t) = &p.propulsion {
            for e in &t.value {
                // Lot B5: a battery or reactor plant gives its consumption as a power (W), not a fuel
                // flow; an afterburning bomber burns up to about 80 kg/s (Tu-160, 4 x NK-32).
                // Registry 27.9: so does an air-independent plant (aip-reserve-v1 store in J, flows in W).
                if matches!(e.kind, EngineKind::Electric | EngineKind::Nuclear | EngineKind::AirIndependent) { continue; }
                let flow_max = if p.domain == Domain::Air { 6000.0 } else { 2000.0 };
                for r in &e.performance {
                    if r.speed > 1100.0 || r.consumption * 60.0 > flow_max {
                        let (src, rf) = src_text(&t.source);
                        out.push(format!("| {} | {} | performance {:?} | {:.1} m/s, {:.2} kg/min | ≤ 1100 m/s, ≤ {flow_max} kg/min | {src} {rf} |", p.name, p.key, r.throttle, r.speed, r.consumption * 60.0));
                    }
                }
            }
        }
        if let Some(t) = &p.fuel {
            for k in &t.value {
                if k.kind.is_mass() && k.capacity > 30e6 {
                    let (src, rf) = src_text(&t.source);
                    out.push(format!("| {} | {} | fuel {:?} | {:.0} kg | ≤ 30 000 t | {src} {rf} |", p.name, p.key, k.kind, k.capacity));
                }
            }
        }
    }
    let n = out.len();
    let mut o = format!("\n## Contrôles de bornes physiques (P0.10)\n\n{n} valeurs hors bornes (signalées, jamais corrigées automatiquement).\n");
    if n > 0 { o += &format!("\n| Plateforme | Clé | Champ | Valeur (SI) | Bornes | Source |\n|---|---|---|---|---|---|\n{}\n", out.join("\n")); }
    (n, o)
}
