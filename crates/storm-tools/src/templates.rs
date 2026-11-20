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

/// Ground classes without an engine of their own (towed pieces, man-portable mortars).
pub const TOWED: [&str; 2] = ["Towed Artillery", "Mortar"];

/// Shape of a ground propulsion sample: fuel carried (kg), and per throttle setting the speed as
/// a fraction of the fastest row and the consumption per metre (kg/m).
struct GroundSample { fuel: f64, rows: BTreeMap<Throttle, (f64, f64)> }

/// Median shape: fuel (kg), then (throttle, speed fraction, kg/m) rows.
type Shape = (f64, Vec<(Throttle, f64, f64)>);

fn ground_sample(p: &Platform) -> Option<GroundSample> {
    if !real(&p.propulsion) || !real(&p.fuel) { return None; }
    // DB3K holds a few inconsistent ground records (e.g. 1 200 kg lasting 40 000 km): never a sample.
    let (lo, hi) = crate::export::range_bounds(Domain::Ground)?;
    if !p.range_estimate().is_some_and(|r| (lo..=hi).contains(&r)) { return None; }
    let tanks = &p.fuel.as_ref()?.value;
    for e in &p.propulsion.as_ref()?.value {
        let Some(kinds) = e.kind.fuel() else { continue };
        let fuel: f64 = tanks.iter().filter(|t| t.kind.is_mass() && kinds.contains(&t.kind)).map(|t| t.capacity).sum();
        let vmax = e.performance.iter().map(|r| r.speed).fold(0.0, f64::max);
        if fuel <= 0.0 || vmax <= 0.0 { continue; }
        let rows = e.performance.iter().filter(|r| r.consumption > 0.0).map(|r| (r.throttle, (r.speed / vmax, r.consumption / r.speed))).collect();
        return Some(GroundSample { fuel, rows });
    }
    None
}

/// Ground vehicles without DB3K propulsion (WinSPMBT origin, decision 5 of lot P3): a diesel engine
/// set and a fuel store estimated from the DB3K vehicles of the same class, then family, then
/// domain. Speeds scale with the vehicle's own maximum speed and consumption per metre keeps the
/// class median, so the range at each setting is the class median range. Returns a French summary.
pub fn ground_propulsion(platforms: &mut [Platform]) -> String {
    let eligible = |p: &Platform| p.domain == Domain::Ground && templated(p) && !TOWED.contains(&p.class.as_str());
    let mut by_class: BTreeMap<String, Vec<GroundSample>> = BTreeMap::new();
    let mut by_family: BTreeMap<&str, Vec<GroundSample>> = BTreeMap::new();
    let mut all: Vec<GroundSample> = Vec::new();
    for p in platforms.iter().filter(|p| eligible(p)) {
        let push = |v: &mut Vec<GroundSample>| if let Some(s) = ground_sample(p) { v.push(s) };
        push(by_class.entry(p.class.clone()).or_default());
        if let Some(f) = family(&p.class) { push(by_family.entry(f).or_default()); }
        push(&mut all);
    }
    // Median shape of a set of samples: fuel, then per throttle the median fraction and kg/m.
    let shape = |v: &[GroundSample]| -> Option<Shape> {
        let fuel = median(v.iter().map(|s| s.fuel).collect())?;
        let mut rows = Vec::new();
        for t in [Throttle::Loiter, Throttle::Cruise, Throttle::Full, Throttle::Flank] {
            let fr: Vec<f64> = v.iter().filter_map(|s| s.rows.get(&t).map(|r| r.0)).collect();
            let kg: Vec<f64> = v.iter().filter_map(|s| s.rows.get(&t).map(|r| r.1)).collect();
            if fr.len() * 2 >= v.len() && let (Some(a), Some(b)) = (median(fr), median(kg)) { rows.push((t, a, b)); }
        }
        Some((fuel, rows))
    };
    // DB3K records whose cruise range is outside the ground bounds (consumption about ten times too
    // low on many Russian vehicles): their engine and fuel give way to the class estimate, listed.
    let (lo, hi) = crate::export::range_bounds(Domain::Ground).unwrap_or((0.0, f64::MAX));
    let mut replaced = Vec::new();
    for p in platforms.iter_mut().filter(|p| eligible(p) && real(&p.propulsion)) {
        if let Some(r) = p.range_estimate().filter(|r| !(lo..=hi).contains(r)) {
            replaced.push(format!("| {} | {} | {:.0} km |", p.name, p.key, r / 1000.0));
            p.propulsion = None;
            p.fuel = None;
        }
    }
    let (mut n_class, mut n_family, mut n_domain, mut lines) = (0, 0, 0, Vec::new());
    for p in platforms.iter_mut().filter(|p| eligible(p) && p.propulsion.is_none()) {
        let class = by_class.get(&p.class).filter(|v| v.len() >= MIN_SAMPLES);
        let fam = family(&p.class).and_then(|f| by_family.get(f).filter(|v| v.len() >= MIN_SAMPLES).map(|v| (f, v)));
        let (label, src, conf, (fuel, rows)) = if let Some(s) = class.and_then(|v| shape(v)) {
            n_class += 1; (p.class.clone(), Source::ClassTemplate { class: p.class.clone() }, Confidence::Estimated, s)
        } else if let Some((f, s)) = fam.and_then(|(f, v)| shape(v).map(|s| (f, s))) {
            n_family += 1; (f.to_string(), Source::ClassTemplate { class: f.to_string() }, Confidence::Estimated, s)
        } else if let Some(s) = shape(&all) {
            n_domain += 1; ("ground".to_string(), Source::Default, Confidence::Placeholder, s)
        } else { continue };
        let Some(vmax) = p.max_speed.as_ref().map(|t| t.value) else { continue };
        let performance: Vec<Performance> = rows.iter().map(|&(throttle, fr, kg)| {
            let speed = fr * vmax;
            Performance { alt_min: 0.0, alt_max: 0.0, throttle, speed, consumption: kg * speed }
        }).collect();
        let engine = Engine { key: format!("template:{label}"), name: format!("estimated diesel ({label})"), kind: EngineKind::Diesel, count: 1,
            thrust_military: None, thrust_afterburner: None, sfc_military: None, sfc_afterburner: None, performance };
        p.propulsion = Some(Traced::new(vec![engine], src.clone(), conf));
        if p.fuel.is_none() { p.fuel = Some(Traced::new(vec![Tank { kind: FuelKind::Diesel, capacity: fuel }], src, conf)); }
        if lines.len() < 12 { lines.push(format!("| {} | {} | {:.0} km |", p.name, label, p.range_estimate().unwrap_or(0.0) / 1000.0)); }
    }
    format!("\n## Propulsion estimée des véhicules terrestres (P3.1)\n\nVéhicules sans propulsion DB3K (origine WinSPMBT pour l'essentiel), hors pièces tractées et mortiers : moteur diesel et carburant estimés sur les véhicules DB3K de la même classe ({n_class}), sinon de la famille ({n_family}), en confiance « estimated » ; à défaut, sur tout le domaine ({n_domain}, « placeholder »). Les vitesses suivent la vitesse maximale du véhicule ; la consommation au mètre et le carburant sont les médianes de la classe.\n\n| Véhicule (exemples) | Gabarit | Distance franchissable |\n|---|---|---|\n{}\n\n{} fiches DB3K dont la distance franchissable en croisière sort des bornes ({:.0} – {:.0} km) reçoivent aussi l'estimation de leur classe (moteur et carburant DB3K écartés) :\n\n| Véhicule | Clé | Distance DB3K |\n|---|---|---|\n{}\n", lines.join("\n"), replaced.len(), lo / 1000.0, hi / 1000.0, replaced.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(key: &str, class: &str, len: Option<f64>) -> Platform {
        Platform { key: key.into(), name: key.into(), domain: Domain::Surface, class: class.into(), nations: vec!["RU".into()],
            in_service: None, length: len.map(|v| Traced::new(v, Source::Db3k { table: "DataShip".into(), id: 1 }, Confidence::Manufacturer)),
            width: None, height: None, mass: None, crew: None, max_speed: None, rcs: None, armour: Armour::default(),
            sensors: vec![], weapons: vec![], merged_from: vec![], db3k_type: None, propulsion: None, fuel: None, signatures: None, running_gear: None, arms: None, protection: None, ground: None, comms: vec![] }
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

    #[test]
    fn ground_propulsion_from_class_samples() {
        let src = Source::Db3k { table: "DataGroundUnit".into(), id: 1 };
        let row = |t, kt: f64, kgmin: f64| Performance { alt_min: 0.0, alt_max: 0.0, throttle: t, speed: kt * 1852.0 / 3600.0, consumption: kgmin / 60.0 };
        let mk = |key: &str, real: bool, fuel: f64| {
            let mut x = p(key, "MBT", Some(9.0));
            x.domain = Domain::Ground;
            x.max_speed = Some(Traced::new(20.0, src.clone(), Confidence::Manufacturer));
            if real {
                x.propulsion = Some(Traced::new(vec![Engine { key: "e".into(), name: "e".into(), kind: EngineKind::Diesel, count: 1,
                    thrust_military: None, thrust_afterburner: None, sfc_military: None, sfc_afterburner: None,
                    performance: vec![row(Throttle::Cruise, 15.0, 0.92), row(Throttle::Flank, 32.0, 3.47)] }], src.clone(), Confidence::Manufacturer));
                x.fuel = Some(Traced::new(vec![Tank { kind: FuelKind::Diesel, capacity: fuel }], src.clone(), Confidence::Manufacturer));
            }
            x
        };
        // Three consistent samples and one DB3K outlier (range far above the ground bounds).
        let mut v = vec![mk("a", true, 1000.0), mk("b", true, 1100.0), mk("c", true, 1200.0), mk("d", false, 0.0), mk("e", true, 20000.0)];
        let log = ground_propulsion(&mut v);
        let d = &v[3];
        assert!(matches!(d.propulsion.as_ref().unwrap().source, Source::ClassTemplate { .. }));
        assert_eq!(d.fuel.as_ref().unwrap().value[0].capacity, 1100.0);
        // Same kg/m as the samples, speeds scaled to the vehicle's 20 m/s.
        let r = d.range_estimate().unwrap();
        let sample = v[1].range_estimate().unwrap();
        assert!((r - sample).abs() < 1.0, "{r} vs {sample}");
        assert_eq!(d.propulsion.as_ref().unwrap().value[0].performance.last().unwrap().speed, 20.0);
        assert!(matches!(v[4].propulsion.as_ref().unwrap().source, Source::ClassTemplate { .. }));
        assert!(log.contains("1 fiches DB3K"));
    }
}
