//! Counter-based randomness (ADR-04, E12): every draw is a pure function of
//! (seed, stream, a, b, c). Independent of evaluation order and thread count.

/// SplitMix64 finaliser.
#[inline]
pub fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Uniform draw in [0, 1).
#[inline]
pub fn uniform(seed: u64, stream: Stream, a: u64, b: u64, c: u64) -> f64 {
    let h = mix(seed ^ mix(stream as u64 ^ mix(a ^ mix(b ^ mix(c)))));
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// One stream per subsystem, so a change in one model never shifts the draws of another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u64)]
pub enum Stream {
    Setup = 0,
    Detection = 1,
    Kill = 2,
    /// AI commanders: reaction delay of each new contact (point 7.8, argument a = 1).
    Ai = 3,
    /// Seeker acquisition draws (lot P5.4).
    Seeker = 4,
    /// Damage, fire and flooding draws (lot P5.8).
    Damage = 5,
    /// Countermeasure draws (lot P5.6).
    Decoy = 6,
    /// Direct fire: hits (lot P6.5).
    Direct = 7,
    /// What a hit does: face, reactive armour, active protection, damage (lot P6.6–P6.7).
    Effect = 8,
    /// Space: phase of the reference orbits of satellites without public elements (lot P11.2).
    Space = 9,
    /// GNSS: drift direction of inertial navigation, spoofing (lot P11.5).
    Gnss = 10,
    /// Cyber operations: success (lot P12.4).
    Cyber = 11,
    /// Weather: shower cells (lot P15).
    Weather = 12,
    /// Side-scan sonar of unmanned underwater vehicles: detection per pass (lot P17, 24.8).
    SideScan = 13,
    /// Radar seekers losing a target held in their Doppler notch (point 7.2).
    Notch = 14,
    /// Weapon-locating radars: error of the located firing point (lot M26).
    WeaponLocating = 15,
    /// Shoot and scoot of the artillery: distance and bearing of each displacement (lot M31d).
    /// (17, not 16: left to a parallel lot.)
    ShootScoot = 17,
    /// Scenario events: random offset of a time trigger (`jitter_min`, lot TA-07).
    Events = 18,
    /// P33: fighter bursts against slow air targets.
    AirBurst = 19,
    /// P34c (point 51.10): ground air-defence gun bursts against slow, low air targets.
    GroundAirBurst = 20,
    /// Registry 24.20: the FPV game action at arrival.
    Fpv = 21,
}

/// Order-independent hash accumulator for state fingerprints.
#[derive(Clone, Copy, Debug)]
pub struct Fingerprint(u64);
impl Default for Fingerprint {
    fn default() -> Self { Fingerprint(0xcbf2_9ce4_8422_2325) }
}
impl Fingerprint {
    pub fn add(&mut self, x: u64) { self.0 = mix(self.0 ^ x); }
    pub fn value(&self) -> u64 { self.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uniform_is_pure_and_in_range() {
        let a = uniform(42, Stream::Detection, 1, 2, 3);
        assert_eq!(a.to_bits(), uniform(42, Stream::Detection, 1, 2, 3).to_bits());
        assert!((0.0..1.0).contains(&a));
        assert_ne!(a.to_bits(), uniform(42, Stream::Kill, 1, 2, 3).to_bits());
    }
}
