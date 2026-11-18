//! Class templates (lot P0, task P0.6, study E7 plan D2).
//!
//! Every empty field of a platform receives the median of the platforms of the same domain and
//! class that hold a real value (source other than a template): source `ClassTemplate`,
//! confidence `Estimated`. With fewer than `MIN_SAMPLES` such platforms, the median of the
//! class family (ground vehicles: tanks, tracked carriers, wheeled, air defence, anti-tank,
//! artillery) is used, still `Estimated`; failing that, the median of the whole domain:
//! source `Default`, confidence `Placeholder`, so it stays visible.
//! Medians are computed on sorted values: the result does not depend on platform order.

use std::collections::BTreeMap;
use storm_data::*;

/// Minimum number of real values for a class median to be trusted.
pub const MIN_SAMPLES: usize = 3;

/// Family of a ground vehicle class (WinSPMBT vocabulary, shared by DB3K after mapping).
pub fn family(class: &str) -> Option<&'static str> {
    Some(match class {
        "MBT" | "Medium Tank" | "CS MBT" | "Reserve Tank" | "Airborne Lt Tank" | "Close Support Tank" => "family:tank",
        "APC (Track)" | "Airborne APC" | "Heavy APC" | "MRV IFV" | "MRV APC" | "Heavy MRV APC" | "Gun APC (Tracked)"
            | "Light MRV APC" | "MRV Light IFV" | "Engineer Vehicle" => "family:tracked-carrier",
        "APC (Wheel)" | "APC" | "Light APC" | "Gun APC (Wheeled)" | "Scout Vehicle" | "Armoured Car" | "Heavy Armoured Car" => "family:wheeled",
        "SP SAM" | "Area SAM" | "SP Flak" => "family:air-defence",
        "SP ATGM" | "Wheeled SP-ATGM" | "Light SP ATGM" => "family:anti-tank",
        "SP Artillery" | "SP Howitzer" | "SP Rocket Launcher" | "SP Mortar" => "family:artillery",
        _ => return None,
    })
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() { return None; }
    v.sort_by(f64::total_cmp);
    let n = v.len();
    Some(if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 })
}

fn real<T>(t: &Option<Traced<T>>) -> bool {
    t.as_ref().is_some_and(|t| !matches!(t.source, Source::ClassTemplate { .. } | Source::Default))
}

/// Ground groups (CMO formations) carry no vehicle values and get no template; neither do
/// drones entered by hand (class "drone-…"): a median of crewed aircraft would be meaningless.
fn templated(p: &Platform) -> bool { !p.class.starts_with(crate::import::GROUP_CLASS) && !p.class.starts_with("drone-") }

type Get = fn(&Platform) -> Option<Vec<f64>>;
type Set = fn(&mut Platform, &[f64], Source, Confidence);

struct Field { name: &'static str, applies: fn(&Platform) -> bool, get: Get, set: Set }

fn one(t: &Option<Traced<f64>>) -> Option<Vec<f64>> { if real(t) { t.as_ref().map(|t| vec![t.value]) } else { None } }

const FIELDS: [Field; 7] = [
    Field { name: "length", applies: |_| true, get: |p| one(&p.length),
            set: |p, v, s, c| if p.length.is_none() { p.length = Some(Traced::new(v[0], s, c)) } },
    Field { name: "width", applies: |_| true, get: |p| one(&p.width),
            set: |p, v, s, c| if p.width.is_none() { p.width = Some(Traced::new(v[0], s, c)) } },
    Field { name: "mass", applies: |p| p.domain != Domain::Facility, get: |p| one(&p.mass),
            set: |p, v, s, c| if p.mass.is_none() { p.mass = Some(Traced::new(v[0], s, c)) } },
    Field { name: "max_speed", applies: |p| p.domain != Domain::Facility, get: |p| one(&p.max_speed),
            set: |p, v, s, c| if p.max_speed.is_none() { p.max_speed = Some(Traced::new(v[0], s, c)) } },
    Field { name: "crew", applies: |_| true,
            get: |p| if real(&p.crew) { p.crew.as_ref().map(|t| vec![t.value as f64]) } else { None },
            set: |p, v, s, c| if p.crew.is_none() { p.crew = Some(Traced::new(v[0].round().max(1.0) as u32, s, c)) } },
    Field { name: "rcs", applies: |_| true,
            get: |p| if real(&p.rcs) { p.rcs.as_ref().map(|t| vec![t.value.front, t.value.side, t.value.rear, t.value.top]) } else { None },
            set: |p, v, s, c| if p.rcs.is_none() { p.rcs = Some(Traced::new(Aspects { front: v[0], side: v[1], rear: v[2], top: v[3] }, s, c)) } },
    Field { name: "armour", applies: |p| p.domain == Domain::Ground && !crate::import::UNARMOURED.contains(&p.class.as_str()),
            get: |p| {
                let k: Vec<f64> = FACES.iter().filter_map(|f| p.armour.kinetic.get(f).filter(|t| real(&Some((*t).clone()))).map(|t| t.value)).collect();
                let c: Vec<f64> = FACES.iter().filter_map(|f| p.armour.shaped.get(f).filter(|t| real(&Some((*t).clone()))).map(|t| t.value)).collect();
                if k.len() == 7 && c.len() == 7 { Some([k, c].concat()) } else { None }
            },
            set: |p, v, s, c| if p.armour.kinetic.is_empty() {
                for (i, f) in FACES.iter().enumerate() {
                    p.armour.kinetic.insert(*f, Traced::new(v[i], s.clone(), c));
                    p.armour.shaped.insert(*f, Traced::new(v[7 + i], s.clone(), c));
                }
            } },
];

/// Fill empty fields; returns a French summary table for the report.
pub fn apply(platforms: &mut [Platform]) -> String {
    let mut lines = Vec::new();
    for f in &FIELDS {
        // Samples per (domain, class) and per domain; each sample is a vector (aspects, faces).
        let mut by_class: BTreeMap<(Domain, String), Vec<Vec<f64>>> = BTreeMap::new();
        let mut by_domain: BTreeMap<Domain, Vec<Vec<f64>>> = BTreeMap::new();
        let mut by_family: BTreeMap<&str, Vec<Vec<f64>>> = BTreeMap::new();
        for p in platforms.iter().filter(|p| templated(p) && (f.applies)(p)) {
            if let Some(v) = (f.get)(p) {
                if let Some(fam) = family(&p.class) { by_family.entry(fam).or_default().push(v.clone()); }
                by_class.entry((p.domain, p.class.clone())).or_default().push(v.clone());
                by_domain.entry(p.domain).or_default().push(v);
            }
        }
        let med = |s: &Vec<Vec<f64>>| -> Option<Vec<f64>> { (0..s[0].len()).map(|i| median(s.iter().map(|v| v[i]).collect())).collect() };
        let (mut n_class, mut n_family, mut n_domain) = (0, 0, 0);
        for p in platforms.iter_mut().filter(|p| templated(p) && (f.applies)(p)) {
            let before = (f.get)(p).is_some();
            if before { continue; }
            let class = by_class.get(&(p.domain, p.class.clone())).filter(|s| s.len() >= MIN_SAMPLES);
            if let Some(v) = class.and_then(med) {
                (f.set)(p, &v, Source::ClassTemplate { class: p.class.clone() }, Confidence::Estimated);
                n_class += 1;
            } else if let Some((fam, v)) = family(&p.class).and_then(|fam| by_family.get(fam).filter(|s| s.len() >= MIN_SAMPLES).and_then(med).map(|v| (fam, v))) {
                (f.set)(p, &v, Source::ClassTemplate { class: fam.to_string() }, Confidence::Estimated);
                n_family += 1;
            } else if let Some(v) = by_domain.get(&p.domain).and_then(med) {
                (f.set)(p, &v, Source::Default, Confidence::Placeholder);
                n_domain += 1;
            }
        }
        lines.push(format!("| {} | {n_class} | {n_family} | {n_domain} |", f.name));
    }
    format!("\n## Gabarits par classe\n\nValeurs ajoutées aux champs vides : médiane de la classe (au moins {MIN_SAMPLES} exemples), sinon de la famille (chars, chenillés, roues, sol-air, antichar, artillerie), toutes deux en confiance « estimated » ; à défaut, médiane du domaine (« placeholder »).\n\n| Champ | Classe | Famille | Domaine |\n|---|---|---|---|\n{}\n", lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(key: &str, class: &str, len: Option<f64>) -> Platform {
        Platform { key: key.into(), name: key.into(), domain: Domain::Surface, class: class.into(), nations: vec!["RU".into()],
            in_service: None, length: len.map(|v| Traced::new(v, Source::Db3k { table: "DataShip".into(), id: 1 }, Confidence::Manufacturer)),
            width: None, height: None, mass: None, crew: None, max_speed: None, rcs: None, armour: Armour::default(),
            sensors: vec![], weapons: vec![], merged_from: vec![], db3k_type: None }
    }

    #[test]
    fn class_median_then_domain_default() {
        let mut v = vec![p("a", "corvette", Some(90.0)), p("b", "corvette", Some(100.0)), p("c", "corvette", Some(130.0)),
                         p("d", "corvette", None), p("e", "tug", None)];
        apply(&mut v);
        let d = v[3].length.as_ref().unwrap();
        assert_eq!((d.value, d.confidence), (100.0, Confidence::Estimated));
        assert!(matches!(d.source, Source::ClassTemplate { .. }));
        let e = v[4].length.as_ref().unwrap();
        assert_eq!((e.value, e.confidence, e.source.clone()), (100.0, Confidence::Placeholder, Source::Default));
        // A second pass changes nothing: templates are never used as samples.
        let before = v.clone();
        apply(&mut v);
        assert_eq!(v, before);
    }
}
