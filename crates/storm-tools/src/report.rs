//! Coverage report of a compiled base (lot P0, task P0.10). Output in French (document for P).

use std::collections::BTreeMap;
use storm_data::*;

/// Confidence of a field and whether it comes from a class template.
type FieldConfidence = fn(&Platform) -> Option<(Confidence, bool)>;
fn ct<T>(t: &Option<Traced<T>>) -> Option<(Confidence, bool)> { t.as_ref().map(|t| (t.confidence, matches!(t.source, Source::ClassTemplate { .. }))) }
type Applies = fn(&Platform) -> bool;

/// Ground classes without armour (towed pieces, mortars, trucks, radar vehicles).
const UNARMOURED: [&str; 4] = ["Towed Artillery", "Mortar", "Truck", "Radar Vehicle"];

/// Reporting category: ground groups (mobile installations) are kept apart from single vehicles.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Cat { D(Domain), Group }
fn cat(p: &Platform) -> Cat { if p.class.starts_with("dbs-group-") { Cat::Group } else { Cat::D(p.domain) } }
fn cat_fr(c: Cat) -> &'static str { match c { Cat::D(d) => domain_fr(d), Cat::Group => "Groupements terrestres" } }
fn vehicle(p: &Platform) -> bool { cat(p) != Cat::Group }

fn domain_fr(d: Domain) -> &'static str {
    match d { Domain::Air => "Aéronefs", Domain::Surface => "Navires", Domain::Subsurface => "Sous-marins", Domain::Ground => "Terrestre", Domain::Facility => "Installations" }
}

pub fn markdown(b: &Base) -> String {
    let mut o = String::new();
    o += &format!("# Base STORM — {} ({})\n\n", b.theatre, b.year);
    o += &format!("{} plateformes, {} capteurs, {} armes (format {}).\n\n", b.platforms.len(), b.sensors.len(), b.weapons.len(), b.format);
    o += &ground_section(b);

    // Unique records per domain and side; a platform used by several nations is counted once per side.
    let mut side: BTreeMap<Cat, (usize, usize, usize)> = BTreeMap::new();
    for p in &b.platforms {
        let e = side.entry(cat(p)).or_default();
        e.0 += 1;
        if p.nations.iter().any(|n| n == "RU") { e.1 += 1; }
        if p.nations.iter().any(|n| n != "RU") { e.2 += 1; }
    }
    o += "## Plateformes par domaine\n\n| Domaine | Fiches | Rouge (RU) | Bleu |\n|---|---|---|---|\n";
    for (c, (n, r, bl)) in &side { o += &format!("| {} | {n} | {r} | {bl} |\n", cat_fr(*c)); }
    let shared = b.platforms.iter().filter(|p| p.nations.len() > 1).count();
    o += &format!("\n{shared} fiches sont employées par plusieurs pays ; elles comptent une fois par pays dans le tableau suivant.\n\n");

    let mut by: BTreeMap<(Cat, String), usize> = BTreeMap::new();
    for p in &b.platforms { for n in &p.nations { *by.entry((cat(p), n.clone())).or_default() += 1; } }
    o += "## Plateformes par domaine et par pays\n\n| Domaine | Pays | Nombre |\n|---|---|---|\n";
    for ((c, n), k) in &by { o += &format!("| {} | {n} | {k} |\n", cat_fr(*c)); }

    o += "\n## Couverture des champs\n\nSeules les plateformes concernées sont comptées : pas de masse ni de vitesse pour une installation, blindage pour les véhicules terrestres blindés seulement (pas les pièces tractées, mortiers, camions, véhicules radar) ; les groupements ne comptent que pour la SER.\n\n";
    o += "| Champ | Concernées | Measured | Manufacturer | Estimated | dont gabarit | Placeholder | Manquant |\n|---|---|---|---|---|---|---|---|\n";
    let fields: [(&str, Applies, FieldConfidence); 8] = [
        ("Longueur", vehicle, |p| ct(&p.length)),
        ("Masse", |p| vehicle(p) && p.domain != Domain::Facility, |p| ct(&p.mass)),
        ("Équipage", vehicle, |p| ct(&p.crew)),
        ("Vitesse max.", |p| vehicle(p) && p.domain != Domain::Facility, |p| ct(&p.max_speed)),
        ("SER radar", |_| true, |p| ct(&p.rcs)),
        ("Propulsion", |p| vehicle(p) && p.domain != Domain::Facility, |p| ct(&p.propulsion)),
        ("Carburant", |p| vehicle(p) && p.domain != Domain::Facility, |p| ct(&p.fuel)),
        ("Blindage (terrestre)", |p| vehicle(p) && p.domain == Domain::Ground && !UNARMOURED.contains(&p.class.as_str()), |p| ct(&p.armour.kinetic.values().next().cloned())),
    ];
    for (name, applies, f) in fields {
        let mut acc: BTreeMap<Confidence, usize> = BTreeMap::new();
        let (mut total, mut missing, mut tpl) = (0, 0, 0);
        for p in b.platforms.iter().filter(|p| applies(p)) {
            total += 1;
            match f(p) {
                Some((c, t)) => { *acc.entry(c).or_default() += 1; if t { tpl += 1; } }
                None => missing += 1,
            }
        }
        let g = |c| acc.get(&c).copied().unwrap_or(0);
        o += &format!("| {name} | {total} | {} | {} | {} | {tpl} | {} | {missing} |\n", g(Confidence::Measured), g(Confidence::Manufacturer), g(Confidence::Estimated), g(Confidence::Placeholder));
    }
    let air: Vec<&Platform> = b.platforms.iter().filter(|p| p.domain == Domain::Air).collect();
    let armed = air.iter().filter(|p| !p.weapons.is_empty()).count();
    o += &format!("\nAéronefs avec au moins une arme (montages + configurations d'emport) : {armed} sur {}.\n", air.len());
    let gv: Vec<&Platform> = b.platforms.iter().filter(|p| vehicle(p) && p.domain == Domain::Ground).collect();
    let armed = gv.iter().filter(|p| !p.weapons.is_empty()).count();
    o += &format!("Véhicules terrestres avec au moins une arme : {armed} sur {}.\n", gv.len());
    // Classes holding placeholders: where re-calibration and class curation pay off first.
    let mut ph: BTreeMap<(String, String), usize> = BTreeMap::new();
    for p in &b.platforms {
        let n = [ct(&p.length), ct(&p.mass), ct(&p.max_speed), ct(&p.rcs), ct(&p.armour.kinetic.values().next().cloned())]
            .iter().filter(|c| matches!(c, Some((Confidence::Placeholder, _)))).count();
        if n > 0 { *ph.entry((cat_fr(cat(p)).to_string(), p.class.clone())).or_default() += 1; }
    }
    let mut ph: Vec<_> = ph.into_iter().collect();
    ph.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    o += "\n### Classes comptant des valeurs « placeholder » (15 premières)\n\n| Domaine | Classe | Fiches |\n|---|---|---|\n";
    for ((d, c), n) in ph.iter().take(15) { o += &format!("| {d} | {c} | {n} |\n"); }
    o += "\nLes valeurs « placeholder » et issues de gabarits seront remplacées en priorité par le recalage (P0.7).\n";
    o
}

fn src_fr(s: &Source) -> String {
    match s {
        Source::Imported => "source importée".into(),
        Source::Manual { reference } => format!("manuel : {reference}"),
        Source::ClassTemplate { class } => format!("gabarit {class}"),
        Source::Default => "défaut du domaine".into(),
        Source::Reconstructed { class, origin } => format!("reconstruit, classe {class} : {origin}"),
    }
}

fn line<T>(name: &str, t: &Option<Traced<T>>, fmt: impl Fn(&T) -> String) -> String {
    match t {
        Some(t) => format!("  {name:<22} {:<28} {:?}, {}\n", fmt(&t.value), t.confidence, src_fr(&t.source)),
        None => format!("  {name:<22} —\n"),
    }
}

/// Full record of every platform whose name contains `needle` (case-insensitive), in French.
pub fn show(b: &Base, needle: &str) -> String {
    let n = needle.to_lowercase();
    let mut o = String::new();
    for p in b.platforms.iter().filter(|p| p.name.to_lowercase().contains(&n)) {
        o += &format!("{} [{}] — {} — classe {} — pays {}\n", p.name, p.key, cat_fr(cat(p)), p.class, p.nations.join(", "));
        o += &line("en service", &p.in_service, |v| format!("{}–{}", v.0, if v.1 == 0 { "…".into() } else { v.1.to_string() }));
        o += &line("longueur", &p.length, |v| format!("{v:.2} m"));
        o += &line("largeur", &p.width, |v| format!("{v:.2} m"));
        o += &line("masse", &p.mass, |v| if *v < 1000.0 { format!("{v:.1} kg") } else { format!("{:.1} t", v / 1000.0) });
        o += &line("équipage", &p.crew, |v| v.to_string());
        o += &line("vitesse max.", &p.max_speed, |v| format!("{:.0} km/h ({:.0} nd)", v * 3.6, v * 3600.0 / 1852.0));
        o += &line("SER (av/fl/ar/dessus)", &p.rcs, |v| format!("{:.2}/{:.2}/{:.2}/{:.2} m²", v.front, v.side, v.rear, v.top));
        for (lab, map) in [("blindage EC", &p.armour.kinetic), ("blindage CC", &p.armour.shaped)] {
            if let (Some(f), Some(t)) = (map.get(&Face::HullFront), map.get(&Face::TurretFront)) {
                o += &format!("  {lab:<22} {:<28} {:?}, {}\n", format!("caisse {:.0} / tourelle {:.0} mm", f.value * 1000.0, t.value * 1000.0), f.confidence, src_fr(&f.source));
            }
        }
        if let Some(t) = &p.propulsion {
            for e in &t.value {
                let kn = |f: Option<f64>| f.map(|v| format!("{:.0} kN", v / 1000.0)).unwrap_or("—".into());
                o += &format!("  moteur : {} ×{} [{:?}] poussée mil. {}, PC {} — {:?}, {}\n", e.name, e.count, e.kind,
                    kn(e.thrust_military), kn(e.thrust_afterburner), t.confidence, src_fr(&t.source));
                for r in &e.performance {
                    o += &format!("    {:>7.0} – {:<7.0} m  {:<7} {:>5.0} nd  {:>8.2} kg/min\n", r.alt_min, r.alt_max, format!("{:?}", r.throttle),
                        r.speed * 3600.0 / 1852.0, r.consumption * 60.0);
                }
            }
        }
        if let Some(t) = &p.fuel {
            let v: Vec<String> = t.value.iter().map(|k| format!("{:?} {:.0}{}", k.kind, k.capacity, if k.kind.is_mass() { " kg" } else { " u." })).collect();
            o += &format!("  carburant : {} — {:?}, {}\n", v.join(", "), t.confidence, src_fr(&t.source));
        }
        if let Some(r) = p.range_estimate() { o += &format!("  distance franchissable (données, sans réserve) : {:.0} km ({:.0} nq)\n", r / 1000.0, r / 1852.0); }
        for k in &p.weapons {
            if let Some(w) = b.weapons.iter().find(|w| &w.key == k) {
                let km = |t: &Option<Traced<f64>>| t.as_ref().map(|t| format!("{:.1} km", t.value / 1000.0)).unwrap_or("—".into());
                let mm = |t: &Option<Traced<f64>>| t.as_ref().map(|t| format!("{:.0} mm", t.value * 1000.0)).unwrap_or("—".into());
                let g = w.ground.as_ref().map(|g| &g.value);
                let at = g.filter(|g| g.kinetic_range > 0.0 && w.penetration_kinetic.is_some()).map(|g| format!(" à {:.0} km", g.kinetic_range / 1000.0)).unwrap_or_default();
                let flags = g.map(|g| [(g.tandem, " tandem"), (g.top_attack, " toit"), (g.anti_era, " anti-ERA")].iter().filter(|f| f.0).map(|f| f.1).collect::<String>()).unwrap_or_default();
                o += &format!("  arme : {} [{}] portée sol {}, air {} ; pénétration EC {}{}, CC {}{}\n", w.name, w.kind,
                    km(&w.range_land_max), km(&w.range_air_max), mm(&w.penetration_kinetic), at, mm(&w.penetration_shaped), flags);
            }
        }
        if let Some(t) = b.physics.get(&p.key).and_then(|ph| ph.transport.as_ref()) {
            o += &format!("  chargement : {} personnes, {:.0} kg, {} véhicules — {:?}, {}\n", t.value.persons, t.value.mass_kg, t.value.vehicles, t.confidence, src_fr(&t.source));
        }
        if let Some(k) = &p.ground {
            let g = &k.value;
            let aps = g.aps.map(|a| format!("{:?} ×{}", a.kind, a.shots)).unwrap_or("aucune".into());
            o += &format!("  terrestre : réactif {} {:?} ; protection active {} ; fumigènes {} ; télémètre {:?} ; vision {} ; conduite de tir {} ; stabilisation {} ; taille {}{} — {:?}, {}\n",
                g.era_kind.map(|e| format!("{e:?}")).unwrap_or("aucun".into()), g.era, aps, g.smoke, g.rangefinder, g.vision, g.fire_control, g.stabiliser, g.size,
                if g.amphibious { format!(" ; amphibie ({:.1} km/h dans l'eau)", g.amphibious_speed * 3.6) } else { String::new() }, k.confidence, src_fr(&k.source));
            for a in &g.ammo {
                let name = b.weapons.iter().find(|w| w.key == a.weapon).map(|w| w.name.as_str()).unwrap_or(a.weapon.as_str());
                o += &format!("  dotation : monture {} — {} : explosif {}, perforant {}, charge creuse {}, flèche {}\n", a.mount, name, a.he, a.ap, a.heat, a.sabot);
            }
        }
        if let Some(sg) = &p.signatures {
            let km = |a: &Option<Aspects>| a.map(|a| format!("{:.1}/{:.1}/{:.1}/{:.1} km", a.front / 1000.0, a.side / 1000.0, a.rear / 1000.0, a.top / 1000.0)).unwrap_or("—".into());
            o += &format!("  signatures : visuel détection {} classif. {} ; IR détection {} classif. {}\n", km(&sg.value.visual_detection), km(&sg.value.visual_classification), km(&sg.value.ir_detection), km(&sg.value.ir_classification));
            if let Some(n) = &sg.value.noise { o += &format!("  bruit rayonné (dB, avant) : TBF {:.0}, BF {:.0}, MF {:.0}, HF {:.0}\n", n[0].front, n[1].front, n[2].front, n[3].front); }
        }
        for k in &p.sensors {
            let Some(c) = b.sensors.iter().find(|c| &c.key == k) else { continue };
            let Some(d) = &c.detail else { continue };
            let d = &d.value;
            let rng = c.range_max.as_ref().map(|r| format!("{:.0} km", r.value / 1000.0)).unwrap_or("—".into());
            let mut extra = String::new();
            if let Some(r) = &d.radar { extra += &format!(" ; radar {:.0} kW, {:.2} µs, PRF {:.0} Hz, faisceau {:.1}°×{:.1}°", r.peak_power / 1000.0, r.pulse_width * 1e6, r.prf, r.beam_h / storm_core::math::DEG, r.beam_v / storm_core::math::DEG); }
            if let Some(e) = &d.esm { extra += &format!(" ; ESM {:.0} dB, {} canaux", e.sensitivity_db, e.channels); }
            if let Some(sn) = &d.sonar { extra += &format!(" ; sonar SL {:.0} dB, DI {:.0} dB, RD {:.0}/{:.0} dB", sn.source_level_db, sn.directivity_db, sn.recognition_active_db, sn.recognition_passive_db); }
            o += &format!("  capteur : {} [type {}, rôle {}] portée {}, balayage {:.0} s{}\n", c.name, d.type_code, d.role, rng, d.scan_interval, extra);
        }
        o += &format!("  capteurs {}, armes {}\n\n", p.sensors.len(), p.weapons.len());
    }
    for w in b.weapons.iter().filter(|w| w.name.to_lowercase().contains(&n)) {
        o += &format!("{} [{}] — {} — {:.0} kg\n", w.name, w.key, w.kind, w.mass.as_ref().map(|m| m.value).unwrap_or(0.0));
        if let Some(x) = b.weapon_physics.get(&w.key) {
            o += &format!("  physique : {:?}, guidage {:?}, portée {}, vitesse {}, charge explosive {}\n", x.class, x.guidance,
                x.range_max.as_ref().map(|r| format!("{:.1} km", r.value / 1000.0)).unwrap_or("—".into()),
                x.speed.as_ref().map(|s| format!("{:.0} m/s", s.value)).unwrap_or("—".into()),
                x.explosive_mass.as_ref().map(|m| format!("{:.1} kg", m.value)).unwrap_or("—".into()));
        }
        if let Some(p) = &w.published {
            let v = &p.value;
            o += &format!("  publié : portée {:.0} km ({}){}{}, vitesse max. {}, combustion {}, masse {}, charge {} — {:?}, {}\n", v.range / 1000.0,
                TARGET_DOMAINS[v.domain as usize], v.low_range.map(|r| format!(", basse altitude {:.0} km", r / 1000.0)).unwrap_or_default(),
                v.launch_altitude_ref.map(|a| format!(" tiré à {a:.0} m")).unwrap_or_default(),
                v.max_speed.map(|s| format!("{s:.0} m/s")).unwrap_or("—".into()), v.burn_time.map(|s| format!("{s:.1} s")).unwrap_or("—".into()),
                v.mass.map(|m| format!("{m:.0} kg")).unwrap_or("—".into()), v.warhead_mass.map(|m| format!("{m:.0} kg")).unwrap_or("—".into()),
                p.confidence, crate::report::src_fr(&p.source));
        }
        o += "\n";
    }
    if o.is_empty() { o = format!("aucune plateforme ni arme ne contient « {needle} »\n"); }
    o
}

/// Ground combat data (format 8, lot P6.1): kits, armament, formations.
fn ground_section(b: &Base) -> String {
    let kits: Vec<&GroundKit> = b.platforms.iter().filter_map(|p| p.ground.as_ref().map(|g| &g.value)).collect();
    let n = |f: &dyn Fn(&GroundKit) -> bool| kits.iter().filter(|g| f(g)).count();
    let mut o = String::from("## Combat terrestre (format 8)\n\n");
    o += &format!("{} véhicules avec fiche terrestre : {} avec dotation, {} avec blindage réactif (léger {}, lourd {}, Relikt {}), {} avec protection active (destructive {}, brouillage {}), {} avec caméra thermique, {} avec télémètre laser, {} stabilisés.\n\n",
        kits.len(), n(&|g| !g.ammo.is_empty()), n(&|g| g.era_kind.is_some()),
        n(&|g| g.era_kind == Some(EraKind::Light)), n(&|g| g.era_kind == Some(EraKind::Heavy)), n(&|g| g.era_kind == Some(EraKind::Relikt)),
        n(&|g| g.aps.is_some()), n(&|g| matches!(g.aps, Some(Aps { kind: ApsKind::Hard, .. }))), n(&|g| matches!(g.aps, Some(Aps { kind: ApsKind::Soft, .. }))),
        n(&|g| g.vision >= 40), n(&|g| g.rangefinder == Rangefinder::Laser), n(&|g| g.stabiliser > 0));
    let mut by: BTreeMap<(String, FormationKind), usize> = BTreeMap::new();
    for f in &b.formations { *by.entry((f.nation.clone(), f.kind)).or_default() += 1; }
    o += &format!("{} formations.\n\n| Pays | Type | Formations |\n|---|---|---|\n", b.formations.len());
    for ((nat, k), c) in &by { o += &format!("| {nat} | {k:?} | {c} |\n"); }
    o += "\n";
    o
}
