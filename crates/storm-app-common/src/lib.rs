//! Code shared by the STORM application (`storm-app`) and STORM Editor (`storm-editor`), lot
//! P18.1: the scenario editor's logic (open, search the base, checks, save, trial, group
//! templates), the folders of the computer, the geographic data and the platform pictures served
//! to the map, and the built-in scenarios and base. No Tauri here: the two applications wrap these
//! functions in their commands, and this crate builds and is tested with the engine.

pub mod editor;
pub mod geo;
pub mod images;
pub mod launch;
pub mod loadouts;
pub mod mapsearch;
pub mod missions;
pub mod names;
pub mod paths;
pub mod places;

/// Equipment base rebuilt from open sources (storm-dbs, lot P10), compiled and built into the
/// executables since the switch of lot P10.8: the default when no other base is given.
pub const BASE_OSINT: &[u8] = include_bytes!("../../../data/base/storm-base-osint.bin");

/// Scenarios built into the applications (lot P9.8): id, TOML text. The first is the default.
pub const BUILTIN: [(&str, &str); 14] = [
    ("suwalki", include_str!("../../../data/scenarios/suwalki-bataillon.toml")),
    ("ia", include_str!("../../../data/scenarios/ia-kaliningrad.toml")),
    ("raid", include_str!("../../../data/scenarios/raid-baltique.toml")),
    ("crepuscule", include_str!("../../../data/scenarios/crepuscule-baltique.toml")),
    ("reseaux", include_str!("../../../data/scenarios/reseaux-baltique.toml")),
    ("frappe-mixte", include_str!("../../../data/scenarios/frappe-mixte.toml")),
    ("frappe-antinavire", include_str!("../../../data/scenarios/frappe-antinavire.toml")),
    ("groupe-aeronaval", include_str!("../../../data/scenarios/groupe-aeronaval.toml")),
    ("test-ia-contre-ia", include_str!("../../../data/scenarios/test-ia-contre-ia.toml")),
    ("tempete-baltique", include_str!("../../../data/scenarios/tempete-baltique.toml")),
    ("espace-baltique", include_str!("../../../data/scenarios/espace-baltique.toml")),
    ("crise-baltique", include_str!("../../../data/scenarios/crise-baltique.toml")),
    ("raid-sebastopol", include_str!("../../../data/scenarios/raid-sebastopol.toml")),
    // Lot P19: first tutorial (T01).
    ("tuto-ta-01-police-du-ciel", include_str!("../../../data/scenarios/tuto-ta-01-police-du-ciel.toml")),
];

/// Words of the interface as the calling application gives them: names of the base in the
/// language of the interface, and texts of the dictionary (`data/i18n`). STORM follows the
/// player's language; STORM Editor is in English.
pub trait Words: Sync {
    /// A reference name of the base or of the scenario, translated (as it is when unknown).
    fn name(&self, s: &str) -> String;
    /// A dictionary key with its arguments.
    fn text(&self, key: &str, args: &[&str]) -> String;
}

/// Words without any translation: names as they are, the French dictionary (tests).
pub struct Plain;
impl Words for Plain {
    fn name(&self, s: &str) -> String { s.to_string() }
    fn text(&self, key: &str, args: &[&str]) -> String { storm_scenario::i18n::tr(storm_scenario::i18n::Lang::Fr, key, args) }
}
