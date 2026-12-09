//! Download of the public orbits (lot diffusion 2, part 2). The executable holds no CelesTrak data:
//! the player downloads the two-line element sets of the satellite systems of the base from
//! CelesTrak's public GP service into `Documents\STORM\orbites\gp-AAAA-MM-JJ.tle` (format in
//! `storm_data::orbits`). Without a file every satellite flies the reference orbit of its system.
//!
//! - One request per kind of query of each system (`group`, each `names` entry with CelesTrak's
//!   `NAME=` search, each `catnr`), HTTPS only, at most one request per second, a clear user agent,
//!   a timeout. Each set is checked by SGP4 (`Satrec::from_tle`); invalid sets, rocket bodies and
//!   debris are dropped; a satellite returned by two queries of a system is kept once.
//! - CelesTrak asks users not to download the same data more than once every two hours: a new
//!   download is refused until two hours after the previous one (time kept in the options file,
//!   else the date of the newest orbit file).
//! - Written beside then renamed; older files are kept. A partial result (at least one system)
//!   is written, the missing systems are listed in the file and in the result.
//! - The newest file becomes the orbit file of the next scenarios loaded (`set_orbit_path`); a
//!   scenario already loaded keeps its orbits (they are in its saves).

use crate::paths;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use storm_data::orbits::{catnr, latest_orbit_file, OrbitFile, OrbitSet};
use storm_data::{SatelliteSystem, Tle};
use tauri::{AppHandle, Emitter, Manager};

/// CelesTrak's GP service; the query and `&FORMAT=tle` follow.
pub const GP_URL: &str = "https://celestrak.org/NORAD/elements/gp.php?";
/// Least time between two downloads (CelesTrak's policy: data updated every two hours at most).
pub const MIN_INTERVAL_S: u64 = 2 * 3600;
/// Least time between two requests.
const REQUEST_GAP: Duration = Duration::from_millis(1000);
/// Timeout of one request.
const TIMEOUT: Duration = Duration::from_secs(30);
/// Keys of the options file.
const KEY_LAST: &str = "orbits_last_download";
const KEY_PROMPTED: &str = "orbits_prompted";

static BUSY: AtomicBool = AtomicBool::new(false);

/// `Documents\STORM\orbites`.
pub fn dir() -> PathBuf { paths::documents().join("orbites") }

/// Gives the newest orbit file to the scenario loader (none: reference orbits). Called at start-up
/// before the first scenario loads, and after each download.
pub fn install() {
    let latest = latest_orbit_file(&dir());
    match &latest {
        Some(p) => crate::diag::log("orbits", &format!("orbit file {}", p.display())),
        None => crate::diag::log("orbits", &format!("no orbit file in {}: reference orbits", dir().display())),
    }
    storm_scenario::orbits::set_orbit_path(latest);
}

/// One request: the system it serves (index in the base) and its URL.
#[derive(Clone, Debug, PartialEq)]
pub struct Request { pub system: usize, pub url: String }

/// Percent-encoding of a query value (RFC 3986 unreserved characters kept).
fn encode(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') { o.push(b as char); } else { o += &format!("%{b:02X}"); }
    }
    o
}

/// The requests of the systems of a base, in base order: for each system its group, then one per
/// name, then one per catalogue number (every kind present is asked).
pub fn requests(systems: &[SatelliteSystem]) -> Vec<Request> {
    let mut v = Vec::new();
    for (i, s) in systems.iter().enumerate() {
        let q = &s.query;
        let mut add = |query: String| v.push(Request { system: i, url: format!("{GP_URL}{query}&FORMAT=tle") });
        if let Some(g) = q.group.as_deref().map(str::trim).filter(|g| !g.is_empty()) { add(format!("GROUP={}", encode(g))); }
        for n in q.names.iter().map(|n| n.trim()).filter(|n| !n.is_empty()) { add(format!("NAME={}", encode(n))); }
        for n in &q.catnr { add(format!("CATNR={n}")); }
    }
    v
}

/// The valid element sets of a CelesTrak answer (`FORMAT=tle`): an empty list for « No GP data
/// found » or an empty answer, an error for anything else that is not element sets (an HTML
/// page). Rocket bodies and debris are left out, and sets that SGP4 refuses.
pub fn parse_answer(text: &str) -> Result<Vec<Tle>, String> {
    let t = text.trim();
    if t.is_empty() || t.contains("No GP data found") { return Ok(Vec::new()); }
    let f = OrbitFile::parse(t).map_err(|e| format!("unexpected answer ({e})"))?;
    Ok(f.sets.into_iter().map(|s| s.tle)
        .filter(|t| !(t.name.contains("R/B") || t.name.contains(" DEB")))
        .filter(|t| storm_core::sgp4::Satrec::from_tle(&t.line1, &t.line2).is_ok())
        .collect())
}

/// Adds `new` to `sets`, each satellite (catalogue number, else line 1) once.
pub fn merge(sets: &mut Vec<Tle>, new: Vec<Tle>) {
    for t in new {
        let id = |x: &Tle| catnr(&x.line1).map_or_else(|| x.line1.get(2..7).unwrap_or("").to_string(), |n| n.to_string());
        let k = id(&t);
        if !sets.iter().any(|s| id(s) == k) { sets.push(t); }
    }
}

/// Seconds to wait before a new download (0: allowed), from the time of the previous one.
pub fn wait_s(last: Option<u64>, now: u64) -> u64 {
    match last { Some(l) if now < l + MIN_INTERVAL_S => l + MIN_INTERVAL_S - now.max(l), _ => 0 }
}

// The wall clock is fine here: the download is outside the simulated world.
#[allow(clippy::disallowed_methods)]
fn now_s() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }

fn mtime_s(p: &Path) -> Option<u64> {
    std::fs::metadata(p).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs())
}

fn options() -> toml::Table {
    std::fs::read_to_string(paths::options_file()).ok().and_then(|s| toml::from_str(&s).ok()).unwrap_or_default()
}

fn set_option(key: &str, v: toml::Value) -> Result<(), String> {
    let file = paths::options_file();
    let mut t = options();
    t.insert(key.into(), v);
    if let Some(d) = file.parent() { std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?; }
    std::fs::write(&file, toml::to_string(&t).map_err(|e| e.to_string())?).map_err(|e| format!("{}: {e}", file.display()))
}

/// Time of the previous download: the options file, else the newest orbit file's date.
fn last_download(dir: &Path) -> Option<u64> {
    let opt = options().get(KEY_LAST).and_then(|v| v.as_integer()).and_then(|v| u64::try_from(v).ok());
    let file = latest_orbit_file(dir).and_then(|p| mtime_s(&p));
    opt.max(file)
}

/// UTC date « AAAA-MM-JJ » of a Unix time (Howard Hinnant's civil date).
pub fn utc_date(secs: u64) -> String {
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The orbit file of a download: the sets of each system under its `# system` header.
pub fn build_file(date: &str, systems: &[SatelliteSystem], got: &[Vec<Tle>]) -> OrbitFile {
    let mut f = OrbitFile { date: date.to_string(), source: "CelesTrak GP".into(), sets: Vec::new() };
    for (s, sets) in systems.iter().zip(got) {
        f.sets.extend(sets.iter().map(|t| OrbitSet { system: Some(s.key.clone()), tle: t.clone() }));
    }
    f
}

/// Writes the text beside then renames it over `gp-<date>.tle` (a download of the same day
/// replaces the earlier one; other files are kept).
pub fn write_file(dir: &Path, date: &str, text: &str) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let path = dir.join(format!("gp-{date}.tle"));
    let tmp = dir.join(format!("gp-{date}.tle.part"));
    std::fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &path).map_err(|e| { let _ = std::fs::remove_file(&tmp); format!("{}: {e}", path.display()) })?;
    Ok(path)
}

/// Date of an orbit file: its `# date` header, else the date in its name.
fn file_date(p: &Path) -> String {
    let head = std::fs::read_to_string(p).ok().and_then(|t| t.lines().take(8).find_map(|l| l.trim().strip_prefix("# date").map(|d| d.trim().to_string())));
    head.filter(|d| !d.is_empty()).unwrap_or_else(|| {
        p.file_name().map(|n| n.to_string_lossy().trim_start_matches("gp-").trim_end_matches(".tle").to_string()).unwrap_or_default()
    })
}

#[derive(Serialize)]
pub struct OrbitsInfo {
    /// Newest orbit file (name only), if any, and its date « AAAA-MM-JJ ».
    file: Option<String>,
    date: String,
    /// Folder of the orbit files.
    dir: String,
    /// Ask the player at start-up: no file and never answered.
    prompt: bool,
    /// A download is running.
    busy: bool,
    /// Minutes before a new download is allowed (0: now).
    wait_min: u64,
}

/// State of the orbits for the options window and the start-up question.
#[tauri::command]
pub fn orbits_info() -> OrbitsInfo {
    let d = dir();
    let latest = latest_orbit_file(&d);
    let prompted = options().get(KEY_PROMPTED).and_then(|v| v.as_bool()).unwrap_or(false);
    let wait = wait_s(last_download(&d), now_s());
    OrbitsInfo {
        file: latest.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()),
        date: latest.as_deref().map(file_date).unwrap_or_default(),
        dir: d.display().to_string(),
        prompt: latest.is_none() && !prompted,
        busy: BUSY.load(Ordering::Relaxed),
        wait_min: wait.div_ceil(60),
    }
}

/// The player answered the start-up question (download or later): it is not asked again.
#[tauri::command]
pub fn orbits_prompted() -> Result<(), String> { set_option(KEY_PROMPTED, toml::Value::Boolean(true)) }

#[derive(Clone, Serialize)]
struct Progress { done: usize, total: usize, system: String }

#[derive(Clone, Serialize, Default)]
struct Done {
    ok: bool,
    /// File written (name only) and its date.
    file: String,
    date: String,
    /// Element sets kept, systems with sets, systems asked.
    sets: usize,
    systems: usize,
    total: usize,
    /// Names of the systems without any set (network error or nothing found).
    missing: Vec<String>,
    /// Error when nothing was written.
    error: String,
}

/// Starts a download of the orbits of the loaded base on its own thread: events `orbits_progress`
/// (systems done / total) and `orbits_done`. Refused (error code) while another runs (`busy`),
/// before the base is loaded (`nobase`) or less than two hours after the previous download
/// (`wait:<minutes>`).
#[tauri::command]
pub fn orbits_download(app: AppHandle) -> Result<(), String> {
    let d = dir();
    let wait = wait_s(last_download(&d), now_s());
    if wait > 0 {
        crate::diag::log("orbits", &format!("download refused: previous one less than 2 h ago ({} min left)", wait.div_ceil(60)));
        return Err(format!("wait:{}", wait.div_ceil(60)));
    }
    let base = app.try_state::<crate::sim::Sim>().and_then(|s| s.base()).ok_or_else(|| "nobase".to_string())?;
    if BUSY.swap(true, Ordering::SeqCst) { return Err("busy".into()); }
    let _ = set_orbit_prompted_quietly();
    std::thread::Builder::new().name("storm-orbits".into()).spawn(move || {
        let done = run(&app, &base.satellites, &d);
        BUSY.store(false, Ordering::SeqCst);
        let _ = app.emit("orbits_done", done);
    }).map_err(|e| { BUSY.store(false, Ordering::SeqCst); e.to_string() })?;
    Ok(())
}

fn set_orbit_prompted_quietly() -> Result<(), String> {
    if options().get(KEY_PROMPTED).and_then(|v| v.as_bool()) == Some(true) { return Ok(()); }
    set_option(KEY_PROMPTED, toml::Value::Boolean(true))
}

fn client() -> Result<reqwest::blocking::Client, String> {
    // The TLS of the application uses ring (as the updater); installed once per process.
    let _ = rustls::crypto::ring::default_provider().install_default();
    reqwest::blocking::Client::builder()
        .user_agent(format!("STORM/{}", env!("CARGO_PKG_VERSION")))
        .timeout(TIMEOUT)
        .https_only(true)
        .build()
        .map_err(|e| e.to_string())
}

fn fetch(c: &reqwest::blocking::Client, url: &str) -> Result<String, String> {
    let r = c.get(url).send().map_err(|e| e.to_string())?;
    let status = r.status();
    // CelesTrak answers 404 when a query finds nothing.
    if status.as_u16() == 404 { return Ok(String::new()); }
    if !status.is_success() { return Err(format!("HTTP {status}")); }
    r.text().map_err(|e| e.to_string())
}

// The wall clock paces the requests (one per second): outside the simulated world.
#[allow(clippy::disallowed_methods)]
fn run(app: &AppHandle, systems: &[SatelliteSystem], dir: &Path) -> Done {
    let reqs = requests(systems);
    let asked: Vec<usize> = { let mut v: Vec<usize> = reqs.iter().map(|r| r.system).collect(); v.dedup(); v };
    crate::diag::log("orbits", &format!("download: {} systems, {} requests to {GP_URL}", asked.len(), reqs.len()));
    let c = match client() {
        Ok(c) => c,
        Err(e) => { crate::diag::log("orbits", &format!("HTTP client: {e}")); return Done { error: e, total: asked.len(), ..Default::default() }; }
    };
    let mut got: Vec<Vec<Tle>> = vec![Vec::new(); systems.len()];
    let mut answered = false;
    let mut last: Option<std::time::Instant> = None;
    let mut done_systems = 0usize;
    let _ = app.emit("orbits_progress", Progress { done: 0, total: asked.len(), system: String::new() });
    for (k, r) in reqs.iter().enumerate() {
        if let Some(t) = last { let e = t.elapsed(); if e < REQUEST_GAP { std::thread::sleep(REQUEST_GAP - e); } }
        last = Some(std::time::Instant::now());
        match fetch(&c, &r.url).and_then(|t| parse_answer(&t)) {
            Ok(sets) => {
                answered = true;
                crate::diag::log("orbits", &format!("{} → {} set(s)", r.url, sets.len()));
                merge(&mut got[r.system], sets);
            }
            Err(e) => crate::diag::log("orbits", &format!("{} → error: {e}", r.url)),
        }
        if reqs.get(k + 1).is_none_or(|n| n.system != r.system) {
            done_systems += 1;
            let _ = app.emit("orbits_progress", Progress { done: done_systems, total: asked.len(), system: systems[r.system].name.clone() });
        }
    }
    let missing: Vec<String> = asked.iter().filter(|i| got[**i].is_empty()).map(|i| systems[*i].name.clone()).collect();
    let with = asked.len() - missing.len();
    let sets: usize = got.iter().map(Vec::len).sum();
    let now = now_s();
    // A download that reached CelesTrak counts for the two-hour rule, even if nothing was usable.
    if answered && let Err(e) = set_option(KEY_LAST, toml::Value::Integer(now as i64)) { crate::diag::log("orbits", &format!("options: {e}")); }
    if with == 0 {
        // Codes put into words by the interface (`unreachable`, `empty`).
        let error = if answered { "empty".to_string() } else { "unreachable".to_string() };
        crate::diag::log("orbits", &format!("nothing written: {error}; previous files kept"));
        return Done { error, total: asked.len(), missing, ..Default::default() };
    }
    let date = utc_date(now);
    let mut text = build_file(&date, systems, &got).to_text();
    if !missing.is_empty() {
        let keys: Vec<&str> = asked.iter().filter(|i| got[**i].is_empty()).map(|i| systems[*i].key.as_str()).collect();
        // A comment after the first line; the reader ignores it.
        let at = text.find('\n').map_or(0, |i| i + 1);
        text.insert_str(at, &format!("# missing {}\n", keys.join(" ")));
    }
    match write_file(dir, &date, &text) {
        Ok(p) => {
            crate::diag::log("orbits", &format!("{sets} set(s) kept for {with}/{} systems, file written {}{}", asked.len(), p.display(),
                if missing.is_empty() { String::new() } else { format!("; missing: {}", missing.join(", ")) }));
            install();
            let file = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            Done { ok: true, file, date, sets, systems: with, total: asked.len(), missing, error: String::new() }
        }
        Err(e) => {
            crate::diag::log("orbits", &format!("write failed: {e}"));
            Done { error: e, total: asked.len(), missing, ..Default::default() }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use storm_data::TleQuery;

    const ANSWER: &str = include_str!("../tests/data/celestrak-gp-sample.tle");

    fn sys(key: &str, group: Option<&str>, names: &[&str], catnr: &[u32]) -> SatelliteSystem {
        SatelliteSystem { key: key.into(), name: key.into(), query: TleQuery { group: group.map(str::to_string), names: names.iter().map(|s| s.to_string()).collect(), catnr: catnr.to_vec() }, ..Default::default() }
    }

    #[test]
    fn urls_ask_every_kind_of_query() {
        let s = [sys("a", Some("gps-ops"), &["CSO-1", "COSMOS 2503"], &[43866]), sys("b", None, &[], &[]), sys("c", None, &[], &[25544, 1])];
        let r = requests(&s);
        let urls: Vec<&str> = r.iter().map(|x| x.url.as_str()).collect();
        assert_eq!(urls, [
            "https://celestrak.org/NORAD/elements/gp.php?GROUP=gps-ops&FORMAT=tle",
            "https://celestrak.org/NORAD/elements/gp.php?NAME=CSO-1&FORMAT=tle",
            "https://celestrak.org/NORAD/elements/gp.php?NAME=COSMOS%202503&FORMAT=tle",
            "https://celestrak.org/NORAD/elements/gp.php?CATNR=43866&FORMAT=tle",
            "https://celestrak.org/NORAD/elements/gp.php?CATNR=25544&FORMAT=tle",
            "https://celestrak.org/NORAD/elements/gp.php?CATNR=1&FORMAT=tle",
        ]);
        assert_eq!(r.iter().map(|x| x.system).collect::<Vec<_>>(), [0, 0, 0, 0, 2, 2]);
        assert!(r.iter().all(|x| x.url.starts_with("https://")));
    }

    #[test]
    fn answer_keeps_valid_sets_only() {
        // Fixture: two valid sets, a rocket body, a set with a bad checksum.
        let v = parse_answer(ANSWER).unwrap();
        let names: Vec<&str> = v.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["ISS (ZARYA)", "CSO-1"]);
        assert!(parse_answer("No GP data found").unwrap().is_empty());
        assert!(parse_answer("").unwrap().is_empty());
        assert!(parse_answer("<html><body>Error</body></html>").is_err());
    }

    #[test]
    fn merge_keeps_each_satellite_once() {
        let v = parse_answer(ANSWER).unwrap();
        let mut sets = Vec::new();
        merge(&mut sets, v.clone());
        merge(&mut sets, v.clone());
        merge(&mut sets, vec![v[1].clone()]);
        assert_eq!(sets.len(), 2);
    }

    #[test]
    fn two_hour_guard() {
        assert_eq!(wait_s(None, 10_000), 0);
        assert_eq!(wait_s(Some(10_000), 10_000 + MIN_INTERVAL_S), 0);
        assert_eq!(wait_s(Some(10_000), 10_000 + 60), MIN_INTERVAL_S - 60);
        // A clock set back does not lock the download for more than two hours.
        assert_eq!(wait_s(Some(10_000), 5_000), MIN_INTERVAL_S);
    }

    #[test]
    fn file_written_read_back_and_picked() {
        let d = std::env::temp_dir().join(format!("storm-orbits-app-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let s = [sys("dbs:satellite:iss", None, &["ISS"], &[]), sys("dbs:satellite:cso", None, &["CSO-"], &[])];
        let v = parse_answer(ANSWER).unwrap();
        let got = vec![vec![v[0].clone()], vec![v[1].clone()]];
        let f = build_file("2026-12-09", &s, &got);
        write_file(&d, "2026-11-30", "# date 2026-11-30\n").unwrap();
        let p = write_file(&d, "2026-12-09", &f.to_text()).unwrap();
        assert_eq!(latest_orbit_file(&d), Some(p.clone()));
        assert!(!d.join("gp-2026-12-09.tle.part").exists());
        assert!(d.join("gp-2026-11-30.tle").exists());
        let back = OrbitFile::read(&p).unwrap();
        assert_eq!(back, f);
        let a = back.assign(&s);
        assert_eq!((a[0].len(), a[1].len()), (1, 1));
        assert_eq!(file_date(&p), "2026-12-09");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn dates() {
        assert_eq!(utc_date(0), "1970-01-01");
        assert_eq!(utc_date(1_796_774_400), "2026-12-09");
    }
}
