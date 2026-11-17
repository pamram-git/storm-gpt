//! Coverage report of a compiled base (lot P0, task P0.10). Output in French (document for P).

use std::collections::BTreeMap;
use storm_data::*;

type FieldConfidence = fn(&Platform) -> Option<Confidence>;
type Applies = fn(Domain) -> bool;

fn domain_fr(d: Domain) -> &'static str {
    match d { Domain::Air => "Aéronefs", Domain::Surface => "Navires", Domain::Subsurface => "Sous-marins", Domain::Ground => "Terrestre", Domain::Facility => "Installations" }
}

pub fn markdown(b: &Base) -> String {
    let mut o = String::new();
    o += &format!("# Base STORM — {} ({})\n\n", b.theatre, b.year);
    o += &format!("{} plateformes, {} capteurs, {} armes (format {}).\n\n", b.platforms.len(), b.sensors.len(), b.weapons.len(), b.format);

    // Unique records per domain and side; a platform used by several nations is counted once per side.
    let mut side: BTreeMap<Domain, (usize, usize, usize)> = BTreeMap::new();
    for p in &b.platforms {
        let e = side.entry(p.domain).or_default();
        e.0 += 1;
        if p.nations.iter().any(|n| n == "RU") { e.1 += 1; }
        if p.nations.iter().any(|n| n != "RU") { e.2 += 1; }
    }
    o += "## Plateformes par domaine\n\n| Domaine | Fiches | Rouge (RU) | Bleu |\n|---|---|---|---|\n";
    for (d, (n, r, bl)) in &side { o += &format!("| {} | {n} | {r} | {bl} |\n", domain_fr(*d)); }
    let shared = b.platforms.iter().filter(|p| p.nations.len() > 1).count();
    o += &format!("\n{shared} fiches sont employées par plusieurs pays ; elles comptent une fois par pays dans le tableau suivant.\n\n");

    let mut by: BTreeMap<(Domain, String), usize> = BTreeMap::new();
    for p in &b.platforms { for n in &p.nations { *by.entry((p.domain, n.clone())).or_default() += 1; } }
    o += "## Plateformes par domaine et par pays\n\n| Domaine | Pays | Nombre |\n|---|---|---|\n";
    for ((d, n), c) in &by { o += &format!("| {} | {n} | {c} |\n", domain_fr(*d)); }

    o += "\n## Couverture des champs\n\nSeules les plateformes concernées sont comptées (pas de vitesse pour une installation, blindage pour le terrestre seulement).\n\n";
    o += "| Champ | Concernées | Measured | Manufacturer | Estimated | Placeholder | Manquant |\n|---|---|---|---|---|---|---|\n";
    let fields: [(&str, Applies, FieldConfidence); 6] = [
        ("Longueur", |_| true, |p| p.length.as_ref().map(|t| t.confidence)),
        ("Masse", |d| d != Domain::Facility, |p| p.mass.as_ref().map(|t| t.confidence)),
        ("Équipage", |_| true, |p| p.crew.as_ref().map(|t| t.confidence)),
        ("Vitesse max.", |d| d != Domain::Facility, |p| p.max_speed.as_ref().map(|t| t.confidence)),
        ("SER radar", |_| true, |p| p.rcs.as_ref().map(|t| t.confidence)),
        ("Blindage (terrestre)", |d| d == Domain::Ground, |p| p.armour.kinetic.values().next().map(|t| t.confidence)),
    ];
    for (name, applies, f) in fields {
        let mut acc: BTreeMap<Confidence, usize> = BTreeMap::new();
        let (mut total, mut missing) = (0, 0);
        for p in b.platforms.iter().filter(|p| applies(p.domain)) {
            total += 1;
            match f(p) { Some(c) => *acc.entry(c).or_default() += 1, None => missing += 1 }
        }
        let g = |c| acc.get(&c).copied().unwrap_or(0);
        o += &format!("| {name} | {total} | {} | {} | {} | {} | {missing} |\n", g(Confidence::Measured), g(Confidence::Manufacturer), g(Confidence::Estimated), g(Confidence::Placeholder));
    }
    let air: Vec<&Platform> = b.platforms.iter().filter(|p| p.domain == Domain::Air).collect();
    let armed = air.iter().filter(|p| !p.weapons.is_empty()).count();
    o += &format!("\nAéronefs avec au moins une arme (montages + configurations d'emport) : {armed} sur {}.\n", air.len());
    o += "\nLes champs manquants seront comblés par les gabarits par classe (tâche P0.6) puis par le recalage (P0.7).\n";
    o
}
