//! The map search box (P, 14/12/2026), shared by STORM and STORM Editor: one text finds a place
//! of the installed map packs (`places`), a unit or a base of the scenario, or a position typed
//! as coordinates. Matching ignores case and accents; whole names, then name starts, word starts
//! and inner parts, then names within a few typing errors (Damerau-Levenshtein, optimal string
//! alignment: 1 error from 4 letters, 2 from 5). Equal matches rank the scenario's own units and
//! bases first, then places by kind and population.

use crate::places::Place;

/// Most hits returned.
pub const LIMIT: usize = 8;

/// The places with their names folded once for matching.
pub struct Prepared {
    pub places: Vec<Place>,
    /// Folded names of each place (local, English, French; without repeats).
    keys: Vec<Vec<String>>,
}

impl Prepared {
    pub fn new(places: Vec<Place>) -> Prepared {
        let keys = places.iter().map(|p| {
            let mut k = vec![fold(&p.name)];
            for n in [&p.en, &p.fr] {
                if n.is_empty() { continue; }
                let f = fold(n);
                if !k.contains(&f) { k.push(f); }
            }
            k
        }).collect();
        Prepared { places, keys }
    }
    pub fn len(&self) -> usize { self.places.len() }
    pub fn is_empty(&self) -> bool { self.places.is_empty() }
}

/// Something of the scenario the box can find (sent by the page).
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct Item {
    /// `unit`, `base`, `formation`…
    pub kind: String,
    pub name: String,
    /// Platform key (`dbs:surface:sachsen-f124`) of a unit: its pennant number is looked up in
    /// the base's named hulls.
    #[serde(default)]
    pub platform: String,
    /// Pennant or hull number, when the page knows it.
    #[serde(default)]
    pub pennant: String,
    /// Short text shown beside the name (platform, side…).
    #[serde(default)]
    pub detail: String,
    pub lat: f64,
    pub lon: f64,
    /// Returned as it is with the hit (unit id, index…).
    #[serde(default)]
    pub key: serde_json::Value,
}

/// One result.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Hit {
    /// `coord`, `unit`, `base`… for the scenario; `country`, `region`, `locality`, `aerodrome`…
    /// for a place.
    pub kind: String,
    /// Name in the interface's language.
    pub name: String,
    /// Local name when it differs from `name`.
    pub local: String,
    /// `city`, `town`, `village`… for a place; the item's detail; the pennant of a unit.
    pub detail: String,
    /// Country code of a place (ISO 3166-1 alpha-2), empty otherwise.
    pub cc: String,
    pub lat: f64,
    pub lon: f64,
    /// Zoom to show it at.
    pub zoom: f64,
    /// The item's key, for a unit or a base.
    pub key: serde_json::Value,
    /// 0 coordinates or whole name … 5 typing errors in the name's start (lower is better).
    pub quality: u8,
}

/// Lower case without accents, ligatures opened, punctuation as spaces, spaces single.
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        let r: &str = match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => "a",
            'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c",
            'ď' | 'đ' | 'ð' => "d",
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => "e",
            'ĝ' | 'ğ' | 'ġ' | 'ģ' => "g",
            'ĥ' | 'ħ' => "h",
            'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => "i",
            'ĵ' => "j",
            'ķ' => "k",
            'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => "l",
            'ñ' | 'ń' | 'ņ' | 'ň' => "n",
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => "o",
            'ŕ' | 'ŗ' | 'ř' => "r",
            'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => "s",
            'ţ' | 'ť' | 'ŧ' | 'ț' => "t",
            'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => "u",
            'ŵ' => "w",
            'ý' | 'ÿ' | 'ŷ' => "y",
            'ź' | 'ż' | 'ž' => "z",
            'ß' => "ss",
            'æ' => "ae",
            'œ' => "oe",
            'þ' => "th",
            'ё' => "е",
            '-' | '\'' | '’' | '‘' | '.' | ',' | '(' | ')' | '/' | '_' | '"' | '«' | '»' | '–' | '—' => " ",
            c if c.is_whitespace() => " ",
            c => { out.push(c); continue; }
        };
        out.push_str(r);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Optimal string alignment distance (Damerau-Levenshtein with adjacent transpositions), or None
/// beyond `max`.
pub fn osa<T: PartialEq>(a: &[T], b: &[T], max: usize) -> Option<usize> {
    osa_in(a, b, max, &mut Vec::new())
}

fn osa_in<T: PartialEq>(a: &[T], b: &[T], max: usize, d: &mut Vec<usize>) -> Option<usize> {
    if a.len().abs_diff(b.len()) > max { return None; }
    let w = b.len() + 1;
    d.clear();
    d.resize((a.len() + 1) * w, 0);
    for (j, x) in d.iter_mut().enumerate().take(w) { *x = j; }
    for i in 1..=a.len() {
        d[i * w] = i;
        let mut row_min = i;
        for j in 1..w {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (d[(i - 1) * w + j] + 1).min(d[i * w + j - 1] + 1).min(d[(i - 1) * w + j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] { v = v.min(d[(i - 2) * w + j - 2] + 1); }
            d[i * w + j] = v;
            row_min = row_min.min(v);
        }
        if row_min > max { return None; }
    }
    let r = d[a.len() * w + b.len()];
    (r <= max).then_some(r)
}

/// The folded query, ready for matching.
struct Query { s: String, chars: Vec<char>, ascii: bool }

/// Typing errors between the query and the whole name, else the name's start (still typing).
fn typo<T: PartialEq + Copy>(q: &[T], k: &[T], max: usize, buf: &mut Vec<usize>) -> Option<(u8, u8)> {
    if let Some(d) = osa_in(q, k, max, buf) { return Some((4, d as u8)); }
    let mut best: Option<usize> = None;
    for len in q.len().saturating_sub(1)..=q.len() + 1 {
        if len >= k.len() || len == 0 { continue; }
        if let Some(d) = osa_in(q, &k[..len], max, buf) { best = Some(best.map_or(d, |b: usize| b.min(d))); }
    }
    best.map(|d| (5, d as u8))
}

/// How well the query matches the folded name `k`: (level, errors), lower is better.
fn grade(q: &Query, k: &str, buf: &mut Vec<usize>) -> Option<(u8, u8)> {
    let qs = q.s.as_str();
    if k == qs { return Some((0, 0)); }
    if k.starts_with(qs) { return Some((1, 0)); }
    if k.split(' ').skip(1).any(|w| w.starts_with(qs)) { return Some((2, 0)); }
    if q.chars.len() >= 3 && k.contains(qs) { return Some((3, 0)); }
    let max = match q.chars.len() { 0..=3 => return None, 4 => 1, _ => 2 };
    if q.ascii && k.is_ascii() {
        if k.len() + max < q.chars.len() { return None; }
        return typo(qs.as_bytes(), k.as_bytes(), max, buf);
    }
    let kc: Vec<char> = k.chars().collect();
    typo(&q.chars, &kc, max, buf)
}

fn place_weight(p: &Place) -> i32 {
    match p.kind.as_str() {
        "country" => 40,
        "region" => 25,
        "locality" => i32::from(p.rank),
        "aerodrome" | "airfield" | "airport" | "naval_base" => 8,
        _ => 4,
    }
}

fn place_zoom(p: &Place) -> f64 {
    match (p.kind.as_str(), p.detail.as_str()) {
        ("country", _) => 5.0,
        ("region", _) => 7.0,
        ("locality", "city") => 10.5,
        ("locality", "town") => 11.5,
        ("locality", "village") => 12.5,
        ("locality", "hamlet" | "isolated_dwelling" | "farm") => 13.5,
        ("locality", _) => if p.rank >= 10 { 10.5 } else if p.rank >= 7 { 11.5 } else { 12.5 },
        _ => 13.0,
    }
}

/// Order of a hit: level, typing errors, minus weight, name length, order of input.
type Rank = (u8, u8, i32, usize, usize);
/// Numbers of a coordinate (value, has a decimal part, degree/minute/second mark) and hemisphere.
type Group = (Vec<(f64, bool, Option<u8>)>, Option<char>);

/// The results for `query`: coordinates first when it reads as such, then the best matches among
/// the scenario's `items` and the `places`, at most `limit`. `lang`: `fr` or `en` (names shown).
pub fn search(places: Option<&Prepared>, items: &[Item], query: &str, lang: &str, limit: usize) -> Vec<Hit> {
    let mut hits = Vec::new();
    if let Some((lat, lon)) = parse_coords(query) {
        hits.push(Hit { kind: "coord".into(), name: format_coords(lat, lon), local: String::new(), detail: String::new(), cc: String::new(),
            lat, lon, zoom: 11.0, key: serde_json::Value::Null, quality: 0 });
        return hits;
    }
    let q = fold(query);
    if q.is_empty() { return hits; }
    let q = Query { chars: q.chars().collect(), ascii: q.is_ascii(), s: q };
    let mut buf = Vec::new();
    // (level, errors, -weight, name length, order) → hit
    let mut ranked: Vec<(Rank, Hit)> = Vec::new();
    for (i, it) in items.iter().enumerate() {
        let pennant = fold(&it.pennant).replace(' ', "");
        let name_grade = grade(&q, &fold(&it.name), &mut buf);
        let pennant_grade = (!pennant.is_empty()).then(|| {
            let q2 = q.s.replace(' ', "");
            if pennant == q2 { Some((0, 0)) } else if pennant.starts_with(&q2) { Some((1, 0)) } else { None }
        }).flatten();
        let Some(g) = [name_grade, pennant_grade].into_iter().flatten().min() else { continue };
        let detail = [it.pennant.as_str(), it.detail.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ");
        ranked.push(((g.0, g.1, -1000, it.name.chars().count(), i), Hit { kind: it.kind.clone(), name: it.name.clone(), local: String::new(), detail, cc: String::new(),
            lat: it.lat, lon: it.lon, zoom: if it.kind == "unit" { 10.0 } else { 11.0 }, key: it.key.clone(), quality: g.0 }));
    }
    if let Some(pp) = places {
        for (i, (p, keys)) in pp.places.iter().zip(&pp.keys).enumerate() {
            let Some(g) = keys.iter().filter_map(|k| grade(&q, k, &mut buf)).min() else { continue };
            let shown = match lang { "fr" if !p.fr.is_empty() => &p.fr, "en" | "fr" if !p.en.is_empty() => &p.en, _ => &p.name };
            let local = if shown != &p.name { p.name.clone() } else { String::new() };
            ranked.push(((g.0, g.1, -place_weight(p), shown.chars().count(), items.len() + i), Hit { kind: p.kind.clone(), name: shown.clone(), local,
                detail: p.detail.clone(), cc: p.cc.clone(), lat: f64::from(p.lat), lon: f64::from(p.lon), zoom: place_zoom(p), key: serde_json::Value::Null, quality: g.0 }));
        }
    }
    ranked.sort_by_key(|r| r.0);
    hits.extend(ranked.into_iter().take(limit).map(|(_, h)| h));
    hits
}

/// What the search box gets back.
#[derive(serde::Serialize)]
pub struct Answer {
    /// Where the index of place names stands (`ready`, `building`, `nopack`, `failed`).
    pub status: crate::places::Status,
    /// Number of places indexed (0 while the first build runs).
    pub places: usize,
    pub hits: Vec<Hit>,
    /// Why the index could not be built, if it could not.
    pub error: Option<String>,
}

/// One search of the box, for the command of either application: the places of the
/// geographic folder `root` (index built in the background the first time), the scenario's
/// `items` (pennants filled from `base`), in the language `lang`.
pub fn answer(root: &std::path::Path, query: &str, mut items: Vec<Item>, lang: &str, base: Option<&storm_data::Base>) -> Answer {
    let svc = crate::places::service();
    let (status, prepared) = svc.get(root);
    if let Some(b) = base { fill_pennants(&mut items, b); }
    let hits = search(prepared.as_deref(), &items, query, lang, LIMIT);
    Answer { status, places: prepared.as_ref().map_or(0, |p| p.len()), hits, error: svc.error() }
}

/// The name of the town, village or airfield nearest to (lat, lon) within `max_km`, if the
/// index of place names is ready (a new air base of STORM Editor is named after it).
pub fn nearest(root: &std::path::Path, lat: f64, lon: f64, max_km: f64) -> Option<String> {
    let (_, prepared) = crate::places::service().get(root);
    nearest_in(prepared.as_deref()?, lat, lon, max_km, "en")
}

pub fn nearest_in(p: &Prepared, lat: f64, lon: f64, max_km: f64, lang: &str) -> Option<String> {
    let k = storm_core::math::cos(lat.to_radians());
    let mut best: Option<(f64, &Place)> = None;
    for pl in p.places.iter().filter(|x| matches!(x.kind.as_str(), "locality" | "aerodrome" | "airfield" | "airport" | "naval_base")) {
        let (dy, dx) = ((f64::from(pl.lat) - lat) * 111.2, (f64::from(pl.lon) - lon) * 111.2 * k);
        let d = storm_core::math::sqrt(dx * dx + dy * dy);
        if d <= max_km && best.is_none_or(|b| d < b.0) { best = Some((d, pl)); }
    }
    best.map(|(_, pl)| match lang { "fr" if !pl.fr.is_empty() => pl.fr.clone(), _ if !pl.en.is_empty() => pl.en.clone(), _ => pl.name.clone() })
}

/// Pennant numbers of units from the base's named hulls (unit named after a ship of its class).
pub fn fill_pennants(items: &mut [Item], base: &storm_data::Base) {
    for it in items.iter_mut().filter(|i| i.pennant.is_empty() && !i.platform.is_empty()) {
        if let Some(h) = base.texts.hulls.get(&it.platform).and_then(|hs| hs.iter().find(|h| h.name.eq_ignore_ascii_case(&it.name))) {
            it.pennant = h.pennant.clone();
        }
    }
}

/// `54°02.40′N 019°01.80′E`.
pub fn format_coords(lat: f64, lon: f64) -> String {
    let part = |v: f64, deg_width: usize, pos: char, neg: char| {
        let a = v.abs();
        let mut d = a.trunc();
        let mut m = ((a - d) * 60.0 * 100.0).round() / 100.0;
        if m >= 60.0 { d += 1.0; m = 0.0; }
        format!("{:0w$}°{:05.2}′{}", d as u32, m, if v < 0.0 { neg } else { pos }, w = deg_width)
    };
    format!("{} {}", part(lat, 2, 'N', 'S'), part(lon, 3, 'E', 'W'))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tok { Num(f64, bool), Mark(u8), Hemi(char) }

/// A position typed as coordinates, (lat, lon) in degrees: decimal degrees (`54.04 19.03`,
/// `54,04 19,03`, `-33.9, 151.2`), with hemispheres before or after (`54.04N 19.03E`,
/// `N54.04 E19.03`; W or O for west), or degrees, minutes and seconds (`54°02'N 19°02'E`,
/// `54 02 30 N 019 02 30 E`, `54°02.5′N`). Latitude first unless the hemispheres say otherwise.
pub fn parse_coords(s: &str) -> Option<(f64, f64)> {
    let s = s.trim();
    if s.is_empty() { return None; }
    let decimal_comma = !s.contains('.') && s.contains(|c: char| c.is_whitespace() || c == ';');
    let c: Vec<char> = s.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        let digit = |k: usize| c.get(k).is_some_and(|x| x.is_ascii_digit());
        if ch.is_ascii_digit() || ((ch == '-' || ch == '−' || ch == '+') && digit(i + 1)) || (ch == '.' && digit(i + 1)) {
            let neg = ch == '-' || ch == '−';
            if !ch.is_ascii_digit() && ch != '.' { i += 1; }
            let mut t = String::new();
            let mut frac = false;
            while i < c.len() {
                let x = c[i];
                if x.is_ascii_digit() { t.push(x); }
                else if (x == '.' || (x == ',' && decimal_comma)) && !frac && digit(i + 1) { t.push('.'); frac = true; }
                else { break; }
                i += 1;
            }
            let v: f64 = t.parse().ok()?;
            toks.push(Tok::Num(if neg { -v } else { v }, frac));
            continue;
        }
        match ch {
            '°' | 'º' => toks.push(Tok::Mark(0)),
            '\'' | '′' | '’' => toks.push(Tok::Mark(1)),
            '"' | '″' | '”' => toks.push(Tok::Mark(2)),
            'N' | 'n' | 'S' | 's' | 'E' | 'e' | 'W' | 'w' | 'O' | 'o' => toks.push(Tok::Hemi(ch.to_ascii_uppercase())),
            ',' | ';' | '/' => {}
            x if x.is_whitespace() => {}
            _ => return None,
        }
        i += 1;
    }
    // Groups of numbers (degrees, minutes, seconds) with their hemisphere.
    let hemis: Vec<usize> = toks.iter().enumerate().filter(|(_, t)| matches!(t, Tok::Hemi(_))).map(|(i, _)| i).collect();
    let mut groups: Vec<Group> = Vec::new();
    let nums = |ts: &[Tok]| -> Option<Vec<(f64, bool, Option<u8>)>> {
        let mut v: Vec<(f64, bool, Option<u8>)> = Vec::new();
        for t in ts {
            match *t {
                Tok::Num(x, f) => v.push((x, f, None)),
                Tok::Mark(m) => { let last = v.last_mut()?; if last.2.is_some() { return None; } last.2 = Some(m); }
                Tok::Hemi(_) => return None,
            }
        }
        Some(v)
    };
    if !hemis.is_empty() {
        if hemis.len() != 2 { return None; }
        let prefix = hemis[0] == 0;
        let bounds = if prefix { [(1, hemis[1]), (hemis[1] + 1, toks.len())] } else {
            if hemis[1] != toks.len() - 1 { return None; }
            [(0, hemis[0]), (hemis[0] + 1, hemis[1])]
        };
        for (k, (a, b)) in bounds.into_iter().enumerate() {
            let Tok::Hemi(h) = toks[hemis[k]] else { return None };
            groups.push((nums(toks.get(a..b)?)?, Some(h)));
        }
    } else {
        let all = nums(&toks)?;
        if all.iter().any(|n| n.2.is_some()) {
            // Marked: a number with a degree sign starts a group.
            for n in all {
                if n.2 == Some(0) || groups.is_empty() { groups.push((Vec::new(), None)); }
                groups.last_mut()?.0.push(n);
            }
        } else {
            let k = match all.len() { 2 => 1, 4 => 2, 6 => 3, _ => return None };
            groups = all.chunks(k).map(|c| (c.to_vec(), None)).collect();
        }
    }
    if groups.len() != 2 { return None; }
    let mut vals = [(0.0f64, None::<char>); 2];
    for (g, (parts, hemi)) in groups.iter().enumerate() {
        if parts.is_empty() || parts.len() > 3 { return None; }
        let neg = parts[0].0 < 0.0 || parts[0].0 == 0.0 && parts[0].0.is_sign_negative();
        let mut v = 0.0;
        for (j, (x, frac, mark)) in parts.iter().enumerate() {
            let unit = mark.map_or(j as u8, |m| m);
            if usize::from(unit) < j || (j > 0 && *x < 0.0) { return None; }
            if unit > 0 && x.abs() >= 60.0 { return None; }
            if *frac && j + 1 < parts.len() { return None; }
            v += x.abs() / [1.0, 60.0, 3600.0][usize::from(unit.min(2))];
        }
        if matches!(hemi, Some('S' | 'W' | 'O')) { if neg { return None; } v = -v; } else if neg { v = -v; }
        vals[g] = (v, *hemi);
    }
    let is_lat = |h: Option<char>| matches!(h, Some('N' | 'S'));
    let is_lon = |h: Option<char>| matches!(h, Some('E' | 'W' | 'O'));
    let (lat, lon) = match (vals[0].1, vals[1].1) {
        (None, None) => (vals[0].0, vals[1].0),
        (a, b) if is_lat(a) && is_lon(b) => (vals[0].0, vals[1].0),
        (a, b) if is_lon(a) && is_lat(b) => (vals[1].0, vals[0].0),
        _ => return None,
    };
    (lat.abs() <= 90.0 && lon.abs() <= 180.0).then_some((lat, lon))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(name: &str, en: &str, kind: &str, rank: u8, lat: f32, lon: f32) -> Place {
        Place { name: name.into(), en: en.into(), fr: String::new(), kind: kind.into(), detail: String::new(), rank, lat, lon, cc: "PL".into() }
    }
    fn sample() -> Prepared {
        Prepared::new(vec![
            place("Malbork", "", "locality", 9, 54.036, 19.038),
            place("Malborki", "", "locality", 2, 53.2, 20.1),
            place("Gdańsk", "Gdansk", "locality", 12, 54.352, 18.646),
            place("Gdynia", "", "locality", 11, 54.518, 18.531),
            place("Mielno", "", "locality", 4, 54.26, 16.06),
            place("Malbo", "", "locality", 1, 52.0, 18.0),
            place("Калининград", "Kaliningrad", "locality", 12, 54.71, 20.51),
            place("Lotnisko Malbork", "", "aerodrome", 0, 54.03, 19.13),
        ])
    }
    fn names(h: &[Hit]) -> Vec<&str> { h.iter().map(|x| x.name.as_str()).collect() }

    #[test]
    fn folding() {
        assert_eq!(fold("  Gdańsk "), "gdansk");
        assert_eq!(fold("ŁÓDŹ"), "lodz");
        assert_eq!(fold("Saint-Pétersbourg"), "saint petersbourg");
        assert_eq!(fold("Straße"), "strasse");
    }

    #[test]
    fn typing_error_finds_malbork_first() {
        let p = sample();
        let h = search(Some(&p), &[], "Malbrok", "fr", LIMIT);
        assert_eq!(h[0].name, "Malbork", "{:?}", names(&h));
        assert_eq!(h[0].quality, 4);
        assert_eq!(h[0].cc, "PL");
    }

    #[test]
    fn case_does_not_matter() {
        let p = sample();
        for q in ["malbork", "MALBORK", "Malbork", " malbork  "] {
            let h = search(Some(&p), &[], q, "fr", LIMIT);
            assert_eq!(h[0].name, "Malbork", "{q}");
            assert_eq!(h[0].quality, 0);
            // Malborki (prefix) and the airfield (word start) come next.
            assert_eq!(names(&h)[1..3], ["Malborki", "Lotnisko Malbork"]);
        }
    }

    #[test]
    fn accents_do_not_matter() {
        let p = sample();
        let h = search(Some(&p), &[], "gdansk", "fr", LIMIT);
        assert_eq!(h[0].name, "Gdansk");
        let h = search(Some(&p), &[], "Gdańsk", "fr", LIMIT);
        assert_eq!(h[0].lat as f32, 54.352);
        // Shown in English with the local name beside it.
        let h = search(Some(&p), &[], "kalin", "en", LIMIT);
        assert_eq!((h[0].name.as_str(), h[0].local.as_str()), ("Kaliningrad", "Калининград"));
    }

    #[test]
    fn prefix_ranks_by_population() {
        let p = sample();
        let h = search(Some(&p), &[], "Gd", "fr", LIMIT);
        assert_eq!(names(&h), ["Gdansk", "Gdynia"]);
    }

    #[test]
    fn short_queries_take_no_typing_error() {
        let p = sample();
        assert!(search(Some(&p), &[], "xyz", "fr", LIMIT).is_empty());
        assert_eq!(osa(&['a', 'b', 'c', 'd'], &['a', 'c', 'b', 'd'], 1), Some(1));
        assert_eq!(osa(&['a', 'b'], &['c', 'd', 'e', 'f'], 1), None);
    }

    #[test]
    fn units_and_bases() {
        let p = sample();
        let items = vec![
            Item { kind: "unit".into(), name: "Sachsen".into(), pennant: "F219".into(), lat: 55.55, lon: 17.3, key: serde_json::json!(3), ..Item::default() },
            Item { kind: "base".into(), name: "Malbork".into(), lat: 54.03, lon: 19.13, key: serde_json::json!(0), ..Item::default() },
        ];
        let h = search(Some(&p), &items, "sachsen", "fr", LIMIT);
        assert_eq!((h[0].kind.as_str(), h[0].key.clone(), h[0].detail.as_str()), ("unit", serde_json::json!(3), "F219"));
        let h = search(Some(&p), &items, "F 219", "fr", LIMIT);
        assert_eq!(h[0].name, "Sachsen");
        let h = search(Some(&p), &items, "Sacshen", "fr", LIMIT);
        assert_eq!(h[0].name, "Sachsen");
        // The scenario's base before the town of the same name.
        let h = search(Some(&p), &items, "malbork", "fr", LIMIT);
        assert_eq!((h[0].kind.as_str(), h[1].kind.as_str()), ("base", "locality"));
        // Without any map pack.
        assert_eq!(search(None, &items, "sach", "fr", LIMIT).len(), 1);
    }

    #[test]
    fn nearest_place_names_a_new_base() {
        let p = sample();
        assert_eq!(nearest_in(&p, 54.05, 19.05, 10.0, "en").as_deref(), Some("Malbork"));
        assert_eq!(nearest_in(&p, 56.0, 15.0, 10.0, "en"), None);
    }

    #[test]
    fn coordinates() {
        let near = |s: &str, lat: f64, lon: f64| {
            let (a, b) = parse_coords(s).unwrap_or_else(|| panic!("{s} not read"));
            assert!((a - lat).abs() < 1e-6 && (b - lon).abs() < 1e-6, "{s}: {a} {b}");
        };
        near("54.04 19.03", 54.04, 19.03);
        near("54.04, 19.03", 54.04, 19.03);
        near("54,04 19,03", 54.04, 19.03);
        near("54.04N 19.03E", 54.04, 19.03);
        near("54.04 N, 19.03 E", 54.04, 19.03);
        near("N54.04 E19.03", 54.04, 19.03);
        near("19.03E 54.04N", 54.04, 19.03);
        near("54°02'N 19°02'E", 54.0 + 2.0 / 60.0, 19.0 + 2.0 / 60.0);
        near("54°02′30″N 019°02′00″E", 54.0 + 2.5 / 60.0, 19.0 + 2.0 / 60.0);
        near("54 02 30 N 019 02 30 E", 54.0 + 2.5 / 60.0, 19.0 + 2.5 / 60.0);
        near("54°02.5'N 19°02.5'E", 54.0 + 2.5 / 60.0, 19.0 + 2.5 / 60.0);
        near("54°02' 19°02'", 54.0 + 2.0 / 60.0, 19.0 + 2.0 / 60.0);
        near("-33.9 151.2", -33.9, 151.2);
        near("33.9S 151.2E", -33.9, 151.2);
        near("40.7 -74.0", 40.7, -74.0);
        near("40°42'N 74°00'W", 40.7, -74.0);
        near("47°13'N 1°33'O", 47.0 + 13.0 / 60.0, -1.55);
        for bad in ["Malbork", "54.04", "95 10", "54 19 20", "54°70'N 19E", "54N 19N", "F219", "1 2 3 4 5"] {
            assert_eq!(parse_coords(bad), None, "{bad}");
        }
        let h = search(None, &[], "54.04N 19.03E", "fr", LIMIT);
        assert_eq!((h[0].kind.as_str(), h[0].name.as_str()), ("coord", "54°02.40′N 019°01.80′E"));
    }
}
