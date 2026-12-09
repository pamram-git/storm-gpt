//! Where the scenario loader finds the public orbital elements (lot diffusion 2). They are not in
//! the base nor in the executable: the user downloads them from CelesTrak into an orbit file
//! (format in `storm_data::orbits`). Source, in this order:
//!
//! 1. the path set by the caller with `set_orbit_path` (the application: the newest
//!    `gp-AAAA-MM-JJ.tle` of `Documents\STORM\orbites\`, see `latest_orbit_file`);
//!    `set_orbit_path(None)` means "no orbit file", whatever the environment says;
//! 2. else the environment variable `STORM_ORBITS` (path of an orbit file: command line,
//!    build.ps1 -Check, developer);
//! 3. else none: every satellite flies the reference orbit of its system.
//!
//! The file is read at each load of a scenario with space on; a save holds the orbit of each
//! satellite, so resuming or replaying a save never reads it.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
pub use storm_data::orbits::{latest_orbit_file, OrbitFile};

/// Path set by the caller: `None` not set (environment), `Some(None)` no file, `Some(Some(p))`.
static PATH: Mutex<Option<Option<PathBuf>>> = Mutex::new(None);

/// Environment variable naming an orbit file when the caller has set none.
pub const ENV: &str = "STORM_ORBITS";

/// Sets the orbit file of the next loads (`None`: no file, reference orbits for every satellite).
pub fn set_orbit_path(path: Option<PathBuf>) { *PATH.lock().unwrap_or_else(|e| e.into_inner()) = Some(path); }

/// Forgets the path set by `set_orbit_path`: the loads read `STORM_ORBITS` again.
pub fn clear_orbit_path() { *PATH.lock().unwrap_or_else(|e| e.into_inner()) = None; }

/// The orbit file the next load will read, if any (caller's path, else `STORM_ORBITS`).
pub fn orbit_path() -> Option<PathBuf> {
    if let Some(p) = PATH.lock().unwrap_or_else(|e| e.into_inner()).clone() { return p; }
    std::env::var_os(ENV).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// Reads the orbit file of the next load: `Ok(None)` when there is none, an error when it
/// cannot be read (the loader then flies the reference orbits and says so in the notes).
pub fn current() -> Result<Option<(OrbitFile, PathBuf)>, String> {
    match orbit_path() {
        None => Ok(None),
        Some(p) => OrbitFile::read(&p).map(|f| Some((f, p))),
    }
}

/// File name of a path, for the notes shown to the player (never the full path).
pub fn file_name(p: &Path) -> String { p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned()) }
