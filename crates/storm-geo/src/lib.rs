//! STORM geography: geodesy, terrain, line of sight (study E8). Filled in lot P2.

pub mod land;
pub mod los;
pub mod ocean;
pub mod roads;
pub mod sight;
pub mod terrain;
pub mod vector;

use storm_core::math::{self, R_EARTH, R_EFF};

/// WGS84-sphere ECEF position (m) from latitude/longitude (rad) and altitude (m).
pub fn ecef(lat: f64, lon: f64, alt: f64) -> [f64; 3] {
    let r = R_EARTH + alt;
    let cl = math::cos(lat);
    [r * cl * math::cos(lon), r * cl * math::sin(lon), r * math::sin(lat)]
}

/// Geometric horizon distance (m) between two heights over a smooth Earth, k = 4/3.
pub fn horizon(h1: f64, h2: f64) -> f64 {
    math::sqrt(2.0 * R_EFF * h1.max(0.0)) + math::sqrt(2.0 * R_EFF * h2.max(0.0))
}

#[cfg(test)]
mod tests {
    #[test]
    fn horizon_reference_case() {
        // E5 §11 / E12 T5: 20 m antenna vs 0.5 m target ≈ 21.35 km.
        let d = super::horizon(20.0, 0.5) / 1000.0;
        assert!((d - 21.35).abs() < 0.05, "{d}");
    }
}
