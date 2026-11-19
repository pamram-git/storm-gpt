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
pub mod roads;
pub mod time;
pub mod weather;

/// Engine version string shown by the UI and the CLI.
pub fn version_string() -> String {
    format!("storm-core {}", env!("CARGO_PKG_VERSION"))
}
