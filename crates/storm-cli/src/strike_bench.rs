//! Strike bench (lot P10.91): aircraft, drones and launchers firing their munitions at fixed sites,
//! troops, a tank company and a ship; hit and destruction statistics by munition family.
//!
//! Each case is played `trials` times with a different seed: the shooter starts at 45 % of the
//! reach of its munition (30 km at most), orbits there and fires its whole load, one round at a time, at the
//! first element of the target neither destroyed nor out of action (in a fixed order), at the contacts its side holds on them
//! (as in play, networks off): an MQ-9A of the same side, holding its fire, circles over the target at 3 000 m.
//! A target element without an identified contact after ten
//! minutes (the shooter is under tight rules) is aimed at directly (counted apart). The
//! targets hold their fire (the bench measures the munitions, not the defences); the shooter is
//! under tight rules, so that it fires only the rounds the bench orders.

use std::collections::BTreeMap;
use storm_core::engine::weapons::{Aim, Event, Outcome};
use storm_core::engine::{Command, UnitId};
use storm_scenario as scenario;

/// A shooter: platform, munition, rounds per sortie, altitude (m), speed (kt), family.
struct Shooter { platform: &'static str, munition: &'static str, rounds: u32, alt: f64, kt: f64, family: &'static str }

const SHOOTERS: &[Shooter] = &[
    Shooter { platform: "dbs:aircraft:f-16c-block-52", munition: "dbs:munition:gbu-31", rounds: 2, alt: 10000.0, kt: 420.0, family: "bombe guidée" },
    Shooter { platform: "dbs:aircraft:f-16c-block-52", munition: "dbs:munition:gbu-38", rounds: 4, alt: 10000.0, kt: 420.0, family: "bombe guidée" },
    Shooter { platform: "dbs:aircraft:f-16c-block-52", munition: "dbs:munition:gbu-39", rounds: 4, alt: 9000.0, kt: 450.0, family: "bombe planante" },
    Shooter { platform: "dbs:aircraft:su-34", munition: "dbs:munition:fab-500-umpk", rounds: 4, alt: 9000.0, kt: 450.0, family: "bombe planante" },
    Shooter { platform: "dbs:aircraft:su-34", munition: "dbs:munition:kab-500s-e", rounds: 4, alt: 5000.0, kt: 590.0, family: "bombe en chute libre" },
    Shooter { platform: "dbs:aircraft:su-34", munition: "dbs:munition:kh-31p", rounds: 2, alt: 5000.0, kt: 450.0, family: "missile antiradar" },
    Shooter { platform: "dbs:aircraft:mq-9a", munition: "dbs:munition:agm-114r", rounds: 4, alt: 5000.0, kt: 160.0, family: "missile air-sol" },
    Shooter { platform: "dbs:aircraft:bayraktar-tb2", munition: "dbs:munition:mam-l", rounds: 4, alt: 5000.0, kt: 70.0, family: "bombe planante" },
    Shooter { platform: "dbs:aircraft:f-16c-block-52", munition: "dbs:munition:jassm-er", rounds: 2, alt: 9000.0, kt: 450.0, family: "missile de croisière" },
    Shooter { platform: "dbs:aircraft:tu-95ms", munition: "dbs:munition:kh-101", rounds: 2, alt: 9000.0, kt: 380.0, family: "missile de croisière" },
    Shooter { platform: "dbs:ground:lancet-launcher", munition: "dbs:munition:lancet-3", rounds: 2, alt: 0.0, kt: 0.0, family: "munition rôdeuse" },
    Shooter { platform: "dbs:ground:geran-2-launcher", munition: "dbs:munition:geran-2", rounds: 2, alt: 0.0, kt: 0.0, family: "munition rôdeuse" },
];

/// A target: a base formation or a number of one platform, with a label.
enum Target { Formation(&'static str), Units(&'static str, u32) }

const TARGETS: &[(&str, Target)] = &[
    ("base aérienne", Target::Formation("dbs:formation:xx-air-base")),
    ("base terrestre", Target::Formation("dbs:formation:xx-army-base")),
    ("site industriel", Target::Formation("dbs:formation:xx-industrial-site")),
    ("batterie Patriot", Target::Formation("dbs:formation:us-patriot-battery")),
    ("bataillon S-400", Target::Formation("dbs:formation:ru-s-400-battalion")),
    ("batterie Iskander", Target::Formation("dbs:formation:ru-iskander-m-battery")),
    ("compagnie de T-72B3", Target::Formation("dbs:formation:ru-t-72b3-company")),
    ("troupes (4 équipes Kornet)", Target::Units("dbs:ground:kornet-team", 4)),
    ("navire (Karakurt désarmé)", Target::Units("dbs:surface:karakurt", 1)),
];

#[derive(Default, Clone, Copy)]
struct Tally { sorties: u32, fired: u32, hits: u32, destroyed: u32, elements: u32, blind: u32, damaged: u32, out: u32 }

/// Scenario text of one case.
fn scenario_text(sh: &Shooter, tg: &Target, dist_m: f64, seed: u64) -> String {
    let (lat0, lon0) = (54.5, 21.0);
    let lat_s = lat0 + dist_m / 111_320.0;
    let mut t = format!("[scenario]\nname = \"banc des frappes\"\ndescription = \"\"\nstart = \"2027-06-15T10:00:00Z\"\nseed = {seed}\n\n");
    match tg {
        Target::Formation(k) => t += &format!("[[formation]]\nname = \"Cible\"\nformation = \"{k}\"\nside = \"red\"\nlat = {lat0}\nlon = {lon0}\nroe = \"tenues\"\n\n"),
        Target::Units(k, n) => for i in 0..*n {
            let (dom_sea, la) = (k.contains(":surface:"), lat0 - 0.0005 * f64::from(i));
            // The ship is stripped of its weapons (lot P10.93): its close-in defence shot the bombs
            // down whatever its rules, and the bench measures the munitions.
            t += &format!("[[unit]]\nname = \"Cible {i}\"\nplatform = \"{k}\"\nside = \"red\"\nlat = {la}\nlon = {lon0}\nroe = \"tenues\"\n{}\n", if dom_sea { "speed_kt = 0\nstores = []\n" } else { "" });
        },
    }
    t += &format!("[[unit]]\nname = \"Observateur\"\nplatform = \"dbs:aircraft:mq-9a\"\nside = \"blue\"\nlat = {}\nlon = {lon0}\nalt_m = 3000\nspeed_kt = 90\ngoto = [{lat0}, {lon0}]\nroe = \"tenues\"\n\n", lat0 - 0.03);
    t += &format!("[[unit]]\nname = \"Tireur\"\nplatform = \"{}\"\nside = \"blue\"\nlat = {lat_s}\nlon = {lon0}\nroe = \"restreintes\"\nstores = [{{ weapon = \"{}\", count = {} }}]\n",
        sh.platform, sh.munition, sh.rounds);
    // The shooter orbits where it starts (lot P10.92): it flew on towards the target while waiting
    // for a contact and released its bombs right overhead.
    // A free-fall bomber flies on towards its target: the engine releases the bomb once its arc
    // reaches it (lot P10.93).
    let (glat, glon) = if sh.family == "bombe en chute libre" { (lat0, lon0) } else { (lat_s, lon0) };
    if sh.alt > 0.0 { t += &format!("alt_m = {}\nspeed_kt = {}\ngoto = [{glat}, {glon}]\n", sh.alt, sh.kt); }
    t
}

/// Play one sortie; returns (rounds fired, hits on target elements, elements destroyed, elements, rounds
/// fired without a contact, elements damaged, elements out of action).
type Outcome7 = (u32, u32, u32, u32, u32, u32, u32);
fn sortie(base: &storm_data::Base, sh: &Shooter, tg: &Target, seed: u64) -> Result<Outcome7, String> {
    // Reach of the munition on land (sea for the ship), from a first load.
    let name = base.weapons.iter().find(|w| w.key == sh.munition).map(|w| w.name.clone()).ok_or(format!("{}: not in the base", sh.munition))?;
    let probe = scenario::file::load(&scenario_text(sh, tg, 10_000.0, seed), base)?.engine;
    let shooter = probe.units().into_iter().filter(|u| u.side == 0).map(|u| u.id).max().ok_or("no shooter")?;
    let a = probe.arsenal(shooter).ok_or("shooter unarmed")?;
    let li = a.launchers.iter().position(|l| probe.weapon_model(l.weapon).is_some_and(|m| m.name == name)).ok_or(format!("{name}: no launcher"))?;
    let sea = matches!(tg, Target::Units(k, _) if k.contains(":surface:"));
    let reach = probe.weapon_model(a.launchers[li].weapon).map(|m| m.range_max[if sea { 1 } else { 2 }]).unwrap_or(0.0);
    if reach <= 0.0 { return Err(format!("{name}: no reach on this target")); }
    // Well within reach (lot P10.92): the published reach of a glide bomb is for a release at
    // 10 000 m, and the shooter orbits a few kilometres across.
    let dist = (0.45 * reach).min(30_000.0);
    if let Ok(path) = std::env::var("STORM_BENCH_DUMP") { let _ = std::fs::write(path, scenario_text(sh, tg, dist, seed)); }
    let mut e = scenario::file::load(&scenario_text(sh, tg, dist, seed), base)?.engine;
    // Networks off (lot P10.92): the bench measures the munitions, not the data links; with them on,
    // the observer, sharing no link with the shooter, kept its contacts to itself.
    e.set_net_mode(storm_core::engine::comms::NetMode::Off);
    let shooter = e.units().into_iter().filter(|u| u.side == 0).map(|u| u.id).max().ok_or("no shooter")?;
    let targets: Vec<UnitId> = { let mut v: Vec<UnitId> = e.units().into_iter().filter(|u| u.side == 1).map(|u| u.id).collect(); v.sort(); v };
    let mut fired = 0u32;
    let mut blind = 0u32;
    let speed = e.weapon_model(e.arsenal(shooter).map(|a| a.launchers[li].weapon).unwrap_or(0)).map(|m| m.speed).unwrap_or(100.0).max(20.0);
    let end = (dist / speed * 4.0 + 900.0) / storm_core::time::TICK_S;
    while (e.tick().0 as f64) < end {
        let idle = e.arsenal(shooter).is_some_and(|a| a.launchers[li].salvo.is_none() && a.launchers[li].ready > 0);
        if idle && fired < sh.rounds {
            // Lot P10.94: rounds go to the same element until it is destroyed or out of action, then
            // to the next one (a strike is tasked to neutralise its aim point, not to spread hits).
            use storm_core::engine::damage::Status;
            let alive: Vec<UnitId> = targets.iter().copied()
                .filter(|id| e.status(*id).is_some_and(|s| !matches!(s, Status::Destroyed | Status::OutOfAction { .. }))).collect();
            if alive.is_empty() { break; }
            let aim = alive[0];
            // The contact nearest the element, within 500 m (a tight group can be one contact).
            let pos = e.unit(aim).map(|u| (u.lat, u.lon)).unwrap_or_default();
            let track = e.picture(0).tracks.values().filter(|tr| tr.solved && tr.class == storm_core::engine::sense::Class::Identified)
                .map(|tr| (storm_core::engine::motion::distance(tr.lat, tr.lon, pos.0, pos.1), tr.contact))
                .filter(|(d, _)| *d <= 500.0).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|(_, c)| c);
            let waited = e.tick().0 as f64 * storm_core::time::TICK_S > 600.0;
            if std::env::var("STORM_BENCH_TRACE").is_ok_and(|v| sh.munition.contains(&v)) && waited && track.is_none() {
                let pic = e.picture(0);
                let dmin = pic.tracks.values().map(|tr| storm_core::engine::motion::distance(tr.lat, tr.lon, pos.0, pos.1)).fold(f64::INFINITY, f64::min);
                eprintln!("no contact: {} tracks, nearest {dmin:.0} m, units side0 {:?}", pic.tracks.len(), e.units().iter().filter(|u| u.side == 0).map(|u| (u.id.0, u.alt as i64)).collect::<Vec<_>>());
            }
            if std::env::var("STORM_BENCH_TRACE").is_ok_and(|v| sh.munition.contains(&v)) && let Some(c) = track {
                let tr = e.picture(0).tracks.values().find(|tr| tr.contact == c).cloned();
                if let Some(tr) = tr { eprintln!("fire at contact {c}: error {:.0} m, src {:?}, aim {:?}", storm_core::engine::motion::distance(tr.lat, tr.lon, pos.0, pos.1), tr.src, aim); }
            }
            if track.is_some() || waited {
                let a = match track { Some(c) => Aim::Contact(c), None => { blind += 1; Aim::Unit(aim) } };
                e.submit(Command::Fire { unit: shooter, launcher: li as u16, aim: a, salvo: 1 });
                fired += 1;
            }
        }
        e.step();
        if std::env::var("STORM_BENCH_TRACE").is_ok_and(|v| sh.munition.contains(&v)) && e.tick().0 % 100 == 0 {
            for m in e.munitions() {
                let d = targets.iter().filter_map(|id| e.unit(*id)).map(|u| storm_core::engine::motion::distance(m.lat, m.lon, u.lat, u.lon)).fold(f64::INFINITY, f64::min);
                eprintln!("  mun {} t={}s alt {:.0} spd {:.0} nearest target {d:.0} m domain {}", m.id, e.tick().0 / 100, m.alt, m.spd, m.domain);
            }
        }
        if std::env::var("STORM_BENCH_TRACE").is_ok_and(|v| sh.munition.contains(&v)) && e.tick().0 % 6000 == 0 {
            eprintln!("t={}s side0 tracks {} side1 tracks {}", e.tick().0 / 100, e.picture(0).tracks.len(), e.picture(1).tracks.len());
        }
        let launched = e.engagements().iter().filter(|ev| matches!(ev, Event::Launch { shooter: s, .. } if *s == shooter)).count();
        let ended = e.engagements().iter().filter(|ev| matches!(ev, Event::Arrival { .. } | Event::Lost { .. } | Event::Intercept { .. })).count();
        let in_flight = launched < fired as usize || launched > ended;
        if fired >= sh.rounds && !in_flight && e.tick().0 > 100 { break; }
    }
    if std::env::var("STORM_BENCH_TRACE").is_ok_and(|v| sh.munition.contains(&v)) {
        eprintln!("--- {} t={:.0}s fired {fired} blind {blind}", sh.munition, e.tick().0 as f64 * storm_core::time::TICK_S);
        for ev in e.engagements() { eprintln!("  {ev:?}"); }
    }
    // Rounds actually launched (an order can be refused, e.g. a contact no longer identified).
    let fired = e.engagements().iter().filter(|ev| matches!(ev, Event::Launch { shooter: s, .. } if *s == shooter)).count() as u32;
    let hits = e.engagements().iter().filter(|ev| matches!(ev, Event::Effect { target, outcome: Outcome::Impact | Outcome::Killed, .. } if targets.contains(target))).count() as u32;
    // State of each element at the end (lot P10.92): destroyed, out of action, damaged.
    use storm_core::engine::damage::Status;
    let count = |f: &dyn Fn(Status) -> bool| targets.iter().filter(|id| e.status(**id).is_some_and(f)).count() as u32;
    let destroyed = count(&|s| s == Status::Destroyed);
    let out = count(&|s| matches!(s, Status::OutOfAction { .. }));
    let damaged = count(&|s| s == Status::Damaged);
    Ok((fired, hits, destroyed, targets.len() as u32, blind, damaged, out))
}

/// Run the whole matrix and print the markdown report.
pub fn run(base: &storm_data::Base, trials: u32) {
    let mut rows: BTreeMap<(&str, &str, &str), Tally> = BTreeMap::new();
    let mut skipped: Vec<String> = Vec::new();
    // STORM_BENCH_ONLY="<munition part>[,<target part>]": play only the matching cases.
    let only = std::env::var("STORM_BENCH_ONLY").ok();
    let wanted = |m: &str, l: &str| only.as_deref().is_none_or(|o| { let mut it = o.split(','); it.next().is_none_or(|a| m.contains(a)) && it.next().is_none_or(|b| l.contains(b)) });
    for sh in SHOOTERS {
        for (label, tg) in TARGETS {
            if !wanted(sh.munition, label) { continue; }
            let mut t = Tally::default();
            for k in 0..trials {
                match sortie(base, sh, tg, 9100 + u64::from(k)) {
                    Ok((f, h, d, n, b, g, o)) => { t.sorties += 1; t.fired += f; t.hits += h; t.destroyed += d; t.elements += n; t.blind += b; t.damaged += g; t.out += o; }
                    Err(x) => { skipped.push(format!("{} → {label} : {x}", sh.munition)); break; }
                }
            }
            if t.sorties > 0 { rows.insert((sh.family, sh.munition, label), t); }
        }
    }
    println!("# Banc des frappes\n\n{trials} sorties par cas, cibles sans riposte, tir sur les contacts tenus par un MQ-9A observateur.\n");
    println!("État des éléments à la fin de la sortie : détruit, hors service (installation ou système qui a perdu sa fonction, réparable ; véhicule immobilisé ou privé de ses armes), endommagé. Une cible est neutralisée quand ses éléments sont détruits ou hors service.\n");
    println!("| Famille | Munition | Cible | Coups tirés | dont sans contact | Coups au but | Détruits par sortie | Hors service par sortie | Endommagés par sortie | Part de la cible neutralisée |\n|---|---|---|---|---|---|---|---|---|---|");
    let pct = |a: u32, b: u32| if b == 0 { 0.0 } else { 100.0 * f64::from(a) / f64::from(b) };
    for ((fam, mun, label), t) in &rows {
        let per = |x: u32| f64::from(x) / f64::from(t.sorties);
        println!("| {fam} | {} | {label} | {} | {} | {:.0} % | {:.2} | {:.2} | {:.2} | {:.0} % |", mun.trim_start_matches("dbs:munition:"), t.fired, t.blind,
            pct(t.hits, t.fired), per(t.destroyed), per(t.out), per(t.damaged), pct(t.destroyed + t.out, t.elements));
    }
    let mut fam: BTreeMap<&str, Tally> = BTreeMap::new();
    for ((f, _, _), t) in &rows { let x = fam.entry(f).or_default(); x.fired += t.fired; x.hits += t.hits; x.destroyed += t.destroyed; x.out += t.out; x.sorties += t.sorties; x.elements += t.elements; }
    println!("\n## Par famille\n\n| Famille | Coups tirés | Coups au but | Éléments détruits par coup | Éléments neutralisés par coup |\n|---|---|---|---|---|");
    for (f, t) in &fam {
        let per = |x: u32| if t.fired == 0 { 0.0 } else { f64::from(x) / f64::from(t.fired) };
        println!("| {f} | {} | {:.0} % | {:.2} | {:.2} |", t.fired, pct(t.hits, t.fired), per(t.destroyed), per(t.destroyed + t.out));
    }
    if !skipped.is_empty() { println!("\n## Cas non joués\n"); for s in skipped { println!("- {s}"); } }
}
