//! Diagnostic log (asked by P, 21/11/2026): what the application does, kept in a text file so that
//! a session can be followed afterwards and problems traced — start-up, scenarios, orders, time
//! control, saves, errors of the engine and of the windows, crashes, AI decisions, performance.
//!
//! It lives outside the simulated world: wall-clock times, nothing read back by the engine, so the
//! determinism of the simulation is untouched. One file per session in the log folder:
//! `STORM_LOGS`, else `STORM\journaux` next to the project folder on pCloud when it exists (so that
//! it can be read without asking), else `Documents\STORM\journaux`. Writing stops past 20 MB.

use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

struct Log { file: Option<std::fs::File>, path: PathBuf, written: u64 }

static LOG: Mutex<Option<Log>> = Mutex::new(None);
const MAX_BYTES: u64 = 20 * 1024 * 1024;

/// Folder of the session logs.
pub fn folder() -> PathBuf {
    if let Some(p) = std::env::var_os("STORM_LOGS") { return PathBuf::from(p); }
    let project = PathBuf::from(r"P:\Mes projets\claude\STORM");
    if project.is_dir() { return project.join("journaux"); }
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_default();
    home.join("Documents").join("STORM").join("journaux")
}

/// UTC date and time of the wall clock, "2026-11-21 13:42:07.123Z".
// The wall clock is fine here: the log is outside the simulated world (never read back).
#[allow(clippy::disallowed_methods)]
fn stamp() -> (String, String) {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let (secs, ms) = (d.as_secs() as i64, d.subsec_millis());
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let (h, m, s) = (tod / 3600, tod / 60 % 60, tod % 60);
    (format!("{year:04}-{month:02}-{day:02} {h:02}:{m:02}:{s:02}.{ms:03}Z"), format!("{year:04}{month:02}{day:02}-{h:02}{m:02}{s:02}"))
}

/// Opens the session file and records crashes. Called once at start-up.
pub fn start() {
    let dir = folder();
    let (_, file_stamp) = stamp();
    let path = dir.join(format!("storm-{file_stamp}.log"));
    let file = std::fs::create_dir_all(&dir).ok().and_then(|_| std::fs::File::create(&path).ok());
    if let Ok(mut g) = LOG.lock() { *g = Some(Log { file, path, written: 0 }); }
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let at = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let what = info.payload().downcast_ref::<&str>().map(|s| (*s).to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
        let thread = std::thread::current().name().unwrap_or("?").to_string();
        log("PANIC", &format!("thread {thread} at {at}: {what}"));
        previous(info);
    }));
    log("start", &format!("{} · {} {} · log {}", storm_core::version_string(), std::env::consts::OS, std::env::consts::ARCH, path_shown()));
}

/// Path of the session file, for the About box.
pub fn path_shown() -> String {
    LOG.lock().ok().and_then(|g| g.as_ref().map(|l| l.path.display().to_string())).unwrap_or_default()
}

/// One line: wall-clock time, category, text (new lines folded).
pub fn log(cat: &str, text: &str) {
    let Ok(mut g) = LOG.lock() else { return };
    let Some(l) = g.as_mut() else { return };
    if l.written > MAX_BYTES { return; }
    let (now, _) = stamp();
    let line = format!("{now} [{cat}] {}\n", text.replace('\n', " ⏎ "));
    l.written += line.len() as u64;
    if let Some(f) = l.file.as_mut() {
        let _ = f.write_all(line.as_bytes());
        if l.written > MAX_BYTES { let _ = f.write_all(b"--- log full (20 MB): nothing more is written this session ---\n"); }
        let _ = f.flush();
    }
}

/// From the windows: errors caught by the pages (`report`, uncaught exceptions) and notable
/// interface events.
#[tauri::command(async)]
pub fn ui_log(level: String, window: Option<String>, text: String) {
    let cat = match level.as_str() { "error" => "ui-error", "warn" => "ui-warn", _ => "ui" };
    let text: String = text.chars().take(2000).collect();
    log(cat, &format!("{} {text}", window.unwrap_or_else(|| "main".into())));
}

#[derive(serde::Serialize)]
pub struct LogInfo { folder: String, file: String }

/// Where the log is (Help menu).
#[tauri::command(async)]
pub fn log_info() -> LogInfo { LogInfo { folder: folder().display().to_string(), file: path_shown() } }

/// Help pages: Markdown compiled in, in the language of the interface (`lang`, "fr" or "en");
/// French when no page exists in that language.
#[tauri::command(async)]
pub fn help_text(topic: String, lang: Option<String>) -> Result<String, String> {
    let en = lang.as_deref() == Some("en");
    let page = match (topic.as_str(), en) {
        ("scenarios", true) => include_str!("../../../data/help/scenarios-en.md"),
        ("scenarios", false) => include_str!("../../../data/help/scenarios-fr.md"),
        ("espace", true) => include_str!("../../../data/help/espace-en.md"),
        ("espace", false) => include_str!("../../../data/help/espace-fr.md"),
        ("geopolitique", true) => include_str!("../../../data/help/geopolitique-en.md"),
        ("geopolitique", false) => include_str!("../../../data/help/geopolitique-fr.md"),
        ("fenetres", true) => include_str!("../../../data/help/fenetres-en.md"),
        ("fenetres", false) => include_str!("../../../data/help/fenetres-fr.md"),
        (t, _) => return Err(format!("no help page {t:?}")),
    };
    Ok(page.to_string())
}
