//! STORM equipment base (study E7, ADR-05).
//!
//! Every value carries its source and a confidence level (criterion R7). The merged base
//! is built by `storm-tools` from DB3K, CWDB and WinSPMBT and compiled to a binary file
//! that the engine loads directly. All quantities are SI (m, kg, s, m/s, m²).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Base format version; bumped on every incompatible change of these types.
pub mod app6;

pub const BASE_FORMAT: u32 = 4;

/// How much a value can be trusted (study E7 §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Confidence { Placeholder, Estimated, Manufacturer, Measured }

/// Where a value comes from.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Source {
    /// DB3K record: table name and ID.
    Db3k { table: String, id: i64 },
    /// CWDB record: table name and ID.
    Cwdb { table: String, id: i64 },
    /// WinSPMBT unit: nation id and slot, after documented conversion rules.
    Spmbt { nation: u16, slot: u16 },
    /// Manual correction with a bibliographic reference.
    Manual { reference: String },
    /// Estimated from the average of comparable equipment of the same class.
    ClassTemplate { class: String },
    /// Class default, nothing better known.
    Default,
}

/// A value with its provenance. Merge priority (E7 §3): Manual > DB3K/CWDB > SPMBT > class > default.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Traced<T> { pub value: T, pub source: Source, pub confidence: Confidence }

impl<T> Traced<T> {
    pub fn new(value: T, source: Source, confidence: Confidence) -> Self { Traced { value, source, confidence } }
    /// Rank of the source in the merge rule (higher wins).
    pub fn rank(&self) -> u8 {
        match self.source {
            Source::Manual { .. } => 5,
            Source::Db3k { .. } | Source::Cwdb { .. } => 4,
            Source::Spmbt { .. } => 3,
            Source::ClassTemplate { .. } => 2,
            Source::Default => 1,
        }
    }
}

/// Keep the value with the higher merge rank; never let a lower rank overwrite a higher one.
pub fn merge<T>(current: Option<Traced<T>>, candidate: Option<Traced<T>>) -> Option<Traced<T>> {
    match (current, candidate) {
        (Some(a), Some(b)) => Some(if b.rank() > a.rank() { b } else { a }),
        (a, None) => a,
        (None, b) => b,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Domain { Air, Surface, Subsurface, Ground, Facility }

/// Seven armour faces of a ground vehicle (E7 §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Face { HullFront, HullSide, HullRear, TurretFront, TurretSide, TurretRear, Top }
pub const FACES: [Face; 7] = [Face::HullFront, Face::HullSide, Face::HullRear, Face::TurretFront, Face::TurretSide, Face::TurretRear, Face::Top];

/// Radar cross-section by aspect (m²).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Aspects { pub front: f64, pub side: f64, pub rear: f64, pub top: f64 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Armour {
    /// Equivalent RHA against kinetic penetrators (m), per face.
    pub kinetic: BTreeMap<Face, Traced<f64>>,
    /// Equivalent RHA against shaped charges (m), per face.
    pub shaped: BTreeMap<Face, Traced<f64>>,
    /// Explosive reactive armour type, if any.
    pub era: Option<Traced<String>>,
}

/// One platform (aircraft, ship, submarine, ground vehicle, facility).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Platform {
    /// Stable key, e.g. `db3k:aircraft:2689` or `spmbt:11:59`.
    pub key: String,
    pub name: String,
    pub domain: Domain,
    /// Class label (source vocabulary, normalised later).
    pub class: String,
    /// ISO 3166 alpha-2 codes of the operating nations in the theatre.
    pub nations: Vec<String>,
    pub in_service: Option<Traced<(u16, u16)>>,
    pub length: Option<Traced<f64>>,
    pub width: Option<Traced<f64>>,
    pub height: Option<Traced<f64>>,
    pub mass: Option<Traced<f64>>,
    pub crew: Option<Traced<u32>>,
    pub max_speed: Option<Traced<f64>>,
    pub rcs: Option<Traced<Aspects>>,
    pub armour: Armour,
    /// Keys of the sensors fitted.
    pub sensors: Vec<String>,
    /// Keys of the weapons carried (mounts and magazines in a later increment).
    pub weapons: Vec<String>,
    /// Keys of the source records merged into this platform (e.g. `spmbt:11:59` folded into a DB3K record).
    pub merged_from: Vec<String>,
    /// DB3K type code (EnumAircraftType, EnumShipType, EnumSubmarineType or EnumFacilityType,
    /// by domain), finer than the class; used for APP-6 symbols (format 4, lot P2.8).
    pub db3k_type: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sensor {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub range_max: Option<Traced<f64>>,
    pub peak_power: Option<Traced<f64>>,
    pub frequency: Option<Traced<(f64, f64)>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Weapon {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub range_air_max: Option<Traced<f64>>,
    pub range_surface_max: Option<Traced<f64>>,
    pub range_land_max: Option<Traced<f64>>,
    pub mass: Option<Traced<f64>>,
    /// Muzzle penetration of the kinetic round (m RHA), when the weapon has one.
    pub penetration_kinetic: Option<Traced<f64>>,
    /// Penetration of the shaped-charge round (m RHA), independent of range.
    pub penetration_shaped: Option<Traced<f64>>,
}

/// The compiled base.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Base {
    pub format: u32,
    pub theatre: String,
    pub year: u16,
    pub platforms: Vec<Platform>,
    pub sensors: Vec<Sensor>,
    pub weapons: Vec<Weapon>,
}

#[derive(Debug)]
pub enum BaseError { Io(std::io::Error), Decode(String), Format(u32) }
impl std::fmt::Display for BaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BaseError::Io(e) => write!(f, "cannot read base: {e}"),
            BaseError::Decode(e) => write!(f, "corrupt base: {e}"),
            BaseError::Format(v) => write!(f, "base format {v} not supported (expected {BASE_FORMAT})"),
        }
    }
}
impl std::error::Error for BaseError {}

impl Base {
    pub fn to_bytes(&self) -> Vec<u8> { bincode::serialize(self).expect("base serialisation cannot fail") }
    pub fn from_bytes(bytes: &[u8]) -> Result<Base, BaseError> {
        let b: Base = bincode::deserialize(bytes).map_err(|e| BaseError::Decode(e.to_string()))?;
        if b.format != BASE_FORMAT { return Err(BaseError::Format(b.format)); }
        Ok(b)
    }
    pub fn load(path: &std::path::Path) -> Result<Base, BaseError> {
        Base::from_bytes(&std::fs::read(path).map_err(BaseError::Io)?)
    }
    pub fn platform(&self, key: &str) -> Option<&Platform> { self.platforms.iter().find(|p| p.key == key) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(v: f64, s: Source) -> Option<Traced<f64>> { Some(Traced::new(v, s, Confidence::Estimated)) }

    #[test]
    fn merge_keeps_highest_rank() {
        let spmbt = t(65.0, Source::Spmbt { nation: 12, slot: 1 });
        let db3k = t(74.0, Source::Db3k { table: "DataGroundUnit".into(), id: 1 });
        assert_eq!(merge(spmbt.clone(), db3k.clone()).unwrap().value, 74.0);
        assert_eq!(merge(db3k, spmbt).unwrap().value, 74.0);
        let manual = t(67.0, Source::Manual { reference: "manufacturer sheet".into() });
        assert_eq!(merge(t(74.0, Source::Db3k { table: "x".into(), id: 1 }), manual).unwrap().value, 67.0);
    }

    #[test]
    fn round_trip_and_format_check() {
        let b = Base { format: BASE_FORMAT, theatre: "test".into(), year: 2026, platforms: vec![], sensors: vec![], weapons: vec![] };
        assert_eq!(Base::from_bytes(&b.to_bytes()).unwrap(), b);
        let mut old = b.clone();
        old.format = 0;
        assert!(matches!(Base::from_bytes(&old.to_bytes()), Err(BaseError::Format(0))));
    }
}
