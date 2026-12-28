//! Contact-number statistics of a run (STORM_CONTACTS=1, TA-06, 28/12/2026): how many contact
//! numbers each side's picture showed (confirmed contacts) for how many real objects, and why a
//! known object came back under a new number. Observes the pictures once a second; changes nothing.

use std::collections::{BTreeMap, BTreeSet};
use storm_core::engine::sense::Picture;
use storm_core::engine::{Engine, UnitId};
use storm_core::time::TICK_S;

#[derive(Default)]
struct Side {
    /// Confirmed numbers seen: the objects they referred to.
    numbers: BTreeMap<u32, BTreeSet<UnitId>>,
    /// Objects referred to by a confirmed number, with the time (s) its last number was last seen.
    objects: BTreeMap<UnitId, f64>,
    /// Numbers seen in the previous second.
    shown: BTreeSet<u32>,
    /// Causes of the new numbers given to known objects.
    causes: BTreeMap<String, u32>,
    allocated: u32,
    /// Every number seen (tentative or not), and the causes of the numbers allocated.
    all: BTreeSet<u32>,
    alloc: BTreeMap<String, u32>,
    /// Ends of numbers: what happened to a number that disappeared.
    ends: BTreeMap<String, u32>,
    prev: BTreeMap<u32, (u32, bool, f64, UnitId)>,
}

#[derive(Default)]
pub struct Tally { sides: BTreeMap<u8, Side>, verbose: bool }

impl Tally {
    pub fn new() -> Tally { Tally { sides: BTreeMap::new(), verbose: std::env::var("STORM_CONTACTS").is_ok_and(|v| v == "2") } }

    pub fn observe(&mut self, e: &Engine) {
        let t = e.tick().0 as f64 * TICK_S;
        for side in [0u8, 1u8] {
            let pic: Picture = e.picture(side);
            let s = self.sides.entry(side).or_default();
            s.allocated = pic.next_contact;
            let mut now: BTreeSet<u32> = BTreeSet::new();
            if let Ok(w) = std::env::var("STORM_CONTACTS_DUMP") {
                // "side,from_min,to_min,lo_id,hi_id"
                let v: Vec<f64> = w.split(',').filter_map(|x| x.parse().ok()).collect();
                if v.len() == 5 && side as f64 == v[0] && t / 60.0 >= v[1] && t / 60.0 <= v[2] {
                    for tr in pic.tracks.values().filter(|tr| (tr.src.0 as f64) >= v[3] && (tr.src.0 as f64) <= v[4]) {
                        let truth = e.unit(tr.src).map(|u| storm_core::engine::motion::distance(u.lat, u.lon, tr.lat, tr.lon)).unwrap_or(-1.0);
                        println!("   dump T+{:.2} C{} src {} hits {} err {:.0} off {:.0} by {:#x} last {:.0}s ago solved {} cov {:?}", t / 60.0, tr.contact, tr.src.0, tr.hits, tr.error, truth, tr.by, t - tr.last.0 as f64 * TICK_S, tr.solved, tr.covered.iter().map(|x| x.0).collect::<Vec<_>>());
                    }
                }
            }
            let kind_of = |tr: &storm_core::engine::sense::Track| if tr.solved { if tr.fix.0 > 0 { "fix" } else { "tma" } } else { "bearing" };
            let dom = |d: u8| match d { 1 => "air", 2 => "surf", 4 => "sub", 8 => "land", _ => "?" };
            for tr in pic.tracks.values() {
                if s.all.insert(tr.contact) {
                    let other = pic.tracks.values().filter(|o| o.contact != tr.contact && (o.src == tr.src || o.covered.contains(&tr.src))).min_by_key(|o| o.contact);
                    let cause = match other {
                        Some(o) => format!("alloc {} {} beside {} {}{}{} hits{} unseen {}", dom(tr.sensed), kind_of(tr), if o.hits >= 3 { "conf" } else { "tent" }, kind_of(o),
                            if o.error > 10_000.0 { " wide" } else { "" }, if o.sensed != tr.sensed { " otherdom" } else { "" }, if o.hits >= 3 { "" } else { "<3" }, bucket(t - o.last.0 as f64 * TICK_S)),
                        None => format!("alloc {} {} alone", dom(tr.sensed), kind_of(tr)),
                    };
                    if self.verbose { println!("   contacts side {side} T+{:.1} C{} ({:?}) {cause} err {:.0} by {:#x} hits {}", t / 60.0, tr.contact, tr.src, tr.error, tr.by, tr.hits); }
                    *s.alloc.entry(cause).or_default() += 1;
                }
            }
            for (c, (hits, solved, last, src)) in &s.prev {
                if pic.tracks.contains_key(c) { continue; }
                let into = pic.tracks.values().find(|o| o.src == *src || o.covered.contains(src));
                let end = match into {
                    Some(o) => format!("end {} {} into {}", if *hits >= 3 { "conf" } else { "tent" }, if *solved { "solved" } else { "bearing" }, if o.contact < *c { "older" } else { "newer" }),
                    None => format!("end {} {} unseen {}", if *hits >= 3 { "conf" } else { "tent" }, if *solved { "solved" } else { "bearing" }, bucket(t - last)),
                };
                let end = if e.unit(*src).is_some_and(|u| u.alive) { end } else { format!("{end} (object dead)") };
                *s.ends.entry(end).or_default() += 1;
            }
            s.prev = pic.tracks.values().map(|tr| (tr.contact, (tr.hits, tr.solved, tr.last.0 as f64 * TICK_S, tr.src))).collect();
            for tr in pic.confirmed() {
                now.insert(tr.contact);
                let fresh = !s.numbers.contains_key(&tr.contact);
                if fresh {
                    // A new number: is its object already known?
                    let mut objs: BTreeSet<UnitId> = tr.covered.clone();
                    objs.insert(tr.src);
                    let known: Vec<(UnitId, f64)> = objs.iter().filter_map(|id| s.objects.get(id).map(|t0| (*id, *t0))).collect();
                    if let Some(&(id, last)) = known.first() {
                        // Another confirmed number on the same object now?
                        let other = pic.confirmed().find(|o| o.contact != tr.contact && (o.src == id || o.covered.contains(&id)));
                        let kind = if tr.solved { if tr.fix.0 > 0 { "fix" } else { "tma" } } else { "bearing" };
                        let cause = match other {
                            Some(o) => {
                                let age = t - o.last.0 as f64 * TICK_S;
                                let okind = if o.solved { if o.fix.0 > 0 { "fix" } else { "tma" } } else { "bearing" };
                                format!("duplicate: new {kind} beside old {okind}{} (old unseen {})", if o.error > 10_000.0 { " wide" } else { "" }, bucket(age))
                            }
                            None => format!("reborn: new {kind}, old gone {} ago", bucket(t - last)),
                        };
                        if self.verbose { println!("   contacts side {side} T+{:.0} C{} on {:?}: {cause}", t / 60.0, tr.contact, id); }
                        *s.causes.entry(cause).or_default() += 1;
                    } else {
                        *s.causes.entry("new object".into()).or_default() += 1;
                    }
                }
                let e = s.numbers.entry(tr.contact).or_default();
                e.insert(tr.src);
                s.objects.insert(tr.src, t);
                for id in &tr.covered { s.objects.insert(*id, t); }
            }
            s.shown = now;
        }
    }

    pub fn report(&self) {
        for (side, s) in &self.sides {
            println!("contacts side {side}: {} numbers allocated, {} confirmed numbers shown, {} real objects", s.allocated, s.numbers.len(), s.objects.len());
            let mut v: Vec<_> = s.causes.iter().collect();
            v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
            for (c, n) in v { println!("   {n:>5}  {c}"); }
            for m in [&s.alloc, &s.ends] {
                let mut v: Vec<_> = m.iter().collect();
                v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
                for (c, n) in v { println!("   {n:>5}  {c}"); }
            }
        }
    }
}

fn bucket(s: f64) -> &'static str {
    if s < 5.0 { "<5 s" } else if s < 60.0 { "5-60 s" } else if s < 300.0 { "1-5 min" } else if s < 1800.0 { "5-30 min" } else { ">30 min" }
}
