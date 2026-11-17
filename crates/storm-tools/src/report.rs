//! Coverage report of a compiled base (lot P0, task P0.10). Output in French (document for P).

use std::collections::BTreeMap;
use storm_data::*;

fn conf_counts<T>(v: &Option<Traced<T>>, acc: &mut BTreeMap<Confidence, usize>, missing: &mut usize) {
    match v { Some(t) => *acc.entry(t.confidence).or_default() += 1, None => *missing += 1 }
}

type FieldConfidence = fn(&Platform) -> Option<Confidence>;

pub fn markdown(b: &Base) -> String {
    let mut o = String::new();
    o += &format!("# Base STORM — {} ({})\n\n", b.theatre, b.year);
    o += &format!("{} plateformes, {} capteurs, {} armes (format {}).\n\n", b.platforms.len(), b.sensors.len(), b.weapons.len(), b.format);
    let mut by: BTreeMap<(Domain, String), usize> = BTreeMap::new();
    for p in &b.platforms { for n in &p.nations { *by.entry((p.domain, n.clone())).or_default() += 1; } }
    o += "## Plateformes par domaine et par pays\n\n| Domaine | Pays | Nombre |\n|---|---|---|\n";
    for ((d, n), c) in &by { o += &format!("| {d:?} | {n} | {c} |\n"); }
    o += "\n## Couverture des champs\n\n| Champ | Measured | Manufacturer | Estimated | Placeholder | Manquant |\n|---|---|---|---|---|---|\n";
    let fields: [(&str, FieldConfidence); 6] = [
        ("Longueur", |p| p.length.as_ref().map(|t| t.confidence)),
        ("Masse", |p| p.mass.as_ref().map(|t| t.confidence)),
        ("Équipage", |p| p.crew.as_ref().map(|t| t.confidence)),
        ("Vitesse max.", |p| p.max_speed.as_ref().map(|t| t.confidence)),
        ("SER radar", |p| p.rcs.as_ref().map(|t| t.confidence)),
        ("Blindage (terrestre)", |p| p.armour.kinetic.values().next().map(|t| t.confidence)),
    ];
    for (name, f) in fields {
        let mut acc = BTreeMap::new();
        let mut missing = 0;
        for p in &b.platforms { conf_counts(&f(p).map(|c| Traced::new((), Source::Default, c)), &mut acc, &mut missing); }
        let g = |c| acc.get(&c).copied().unwrap_or(0);
        o += &format!("| {name} | {} | {} | {} | {} | {} |\n", g(Confidence::Measured), g(Confidence::Manufacturer), g(Confidence::Estimated), g(Confidence::Placeholder), missing);
    }
    o += "\nLes champs manquants seront comblés par les gabarits par classe (tâche P0.6) puis par le recalage (P0.7).\n";
    o
}
