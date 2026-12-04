//! STORM core: deterministic simulation world, scheduler and physics models.
//!
//! Rules (study E11/E14): SI units, integer ticks, counter-based randomness,
//! pure-Rust `libm` for transcendental functions, no `HashMap`, no wall clock.

pub mod acoustic;
pub mod astro;
pub mod bench;
pub mod engine;
pub mod flight;
pub mod ground;
pub mod naval;
pub mod math;
pub mod missile;
pub mod rng;
pub mod sgp4;
pub mod roads;
pub mod time;
pub mod uuv;
pub mod weather;

/// Version string shown by the UI and the CLI: release number, then the Git commit it was built
/// from ("+modif" when the checkout had uncommitted changes) and that commit's date.
pub fn version_string() -> String {
    format!("STORM v{} ({} du {})", env!("CARGO_PKG_VERSION"), env!("STORM_COMMIT"), env!("STORM_COMMIT_DATE"))
}
