//! Deterministic math: every transcendental function goes through pure-Rust `libm`,
//! so results are bit-identical on every platform (ADR-04).

#[inline] pub fn sin(x: f64) -> f64 { libm::sin(x) }
#[inline] pub fn cos(x: f64) -> f64 { libm::cos(x) }
#[inline] pub fn tan(x: f64) -> f64 { libm::tan(x) }
#[inline] pub fn asin(x: f64) -> f64 { libm::asin(x) }
#[inline] pub fn acos(x: f64) -> f64 { libm::acos(x) }
#[inline] pub fn atan2(y: f64, x: f64) -> f64 { libm::atan2(y, x) }
#[inline] pub fn atan(x: f64) -> f64 { libm::atan(x) }
#[inline] pub fn sinh(x: f64) -> f64 { libm::sinh(x) }
#[inline] pub fn asinh(x: f64) -> f64 { libm::asinh(x) }
#[inline] pub fn exp(x: f64) -> f64 { libm::exp(x) }
#[inline] pub fn ln(x: f64) -> f64 { libm::log(x) }
#[inline] pub fn log10(x: f64) -> f64 { libm::log10(x) }
#[inline] pub fn pow(x: f64, y: f64) -> f64 { libm::pow(x, y) }
#[inline] pub fn fmod(x: f64, y: f64) -> f64 { libm::fmod(x, y) }
/// IEEE 754 square root is correctly rounded everywhere; kept here for uniformity.
#[inline] pub fn sqrt(x: f64) -> f64 { libm::sqrt(x) }
#[inline] pub fn erf(x: f64) -> f64 { libm::erf(x) }
#[inline] pub fn sq(x: f64) -> f64 { x * x }

/// `x` wrapped into [0, 2π): exact IEEE additions, much cheaper than `fmod` for angles that are
/// at most a few turns out of range (headings, bearings). Not a number gives 0.
#[inline]
pub fn wrap_tau(mut x: f64) -> f64 {
    if !x.is_finite() { return 0.0; }
    if x.abs() > 64.0 * TAU { x = fmod(x, TAU); }
    while x >= TAU { x -= TAU; }
    while x < 0.0 { x += TAU; }
    x
}
/// `x` wrapped into [−π, π).
#[inline]
pub fn wrap_pi(x: f64) -> f64 { wrap_tau(x + PI) - PI }

pub const PI: f64 = std::f64::consts::PI;
pub const SQRT_2: f64 = std::f64::consts::SQRT_2;
pub const TAU: f64 = std::f64::consts::TAU;
pub const DEG: f64 = PI / 180.0;
/// Mean Earth radius (m).
pub const R_EARTH: f64 = 6_371_000.0;
/// Effective Earth radius for standard refraction (k = 4/3).
pub const R_EFF: f64 = R_EARTH * 4.0 / 3.0;
