//! Military symbols (lot P2.8): 15-character symbol identification codes, MIL-STD-2525C letter
//! form (the APP-6(B) family, read by milsymbol), chosen from the platform's domain and its class
//! (the storm-dbs category). Lot M28 (point 1b.2): the tables by imported type code went with the
//! type codes (always absent in the reconstructed base, which drew every aircraft and ship with a
//! generic symbol); the storm-dbs categories map to the same function codes.
//!
//! Code layout: scheme `S` | identity (`F` friend, `H` hostile) | dimension (`A` air,
//! `S` sea surface, `U` subsurface, `G` ground) | status `P` | six-letter function | `-----`.
//! Ground platforms are drawn as *equipment* (`E…`), imported ground formations and installations
//! as *units* (`U…`). Every code produced here is checked against milsymbol by
//! `app/ui/tools/check-sidc.mjs`.

use crate::{Domain, Platform};

/// Function code (6 letters, `-` padded) for a platform.
pub fn function(p: &Platform) -> &'static str {
    let c = p.class.as_str();
    if let Some(f) = by_category(p.domain, c) { return f; }
    match p.domain {
        Domain::Air => "MF----",
        Domain::Surface => "C-----",
        Domain::Subsurface => "S-----",
        Domain::Ground => ground(c),
        Domain::Facility => "U-----",
    }
}

/// Function code of a storm-dbs category (`taxonomy.toml`), by domain; `None` for a category
/// without a more precise symbol than the domain's.
fn by_category(d: Domain, c: &str) -> Option<&'static str> {
    Some(match (d, c) {
        (Domain::Air, "fighter") => "MFF---",
        (Domain::Air, "attack") => "MFA---",
        (Domain::Air, "bomber") => "MFB---",
        (Domain::Air, "electronic-warfare") => "MFJ---",
        (Domain::Air, "aew") => "MFD---",
        (Domain::Air, "maritime-patrol") => "MFP---",
        (Domain::Air, "transport") => "MFC---",
        (Domain::Air, "tanker") => "MFK---",
        (Domain::Air, "trainer") => "MFT---",
        (Domain::Air, "reconnaissance") => "MFR---",
        (Domain::Air, "tactical-drone" | "male-drone" | "interceptor-drone" | "fpv-drone" | "decoy-drone" | "multirotor-bomber" | "multirotor-interceptor-drone") => "MFQ---",
        (Domain::Air, "attack-helicopter") => "MHA---",
        (Domain::Air, "naval-helicopter") => "MHS---",
        (Domain::Air, "utility-helicopter") => "MHU---",
        (Domain::Surface, "aircraft-carrier") => "CLCV--",
        (Domain::Surface, "cruiser") => "CLCC--",
        (Domain::Surface, "destroyer") => "CLDD--",
        (Domain::Surface, "frigate") => "CLFF--",
        (Domain::Surface, "corvette") => "CLLL--",
        (Domain::Surface, "patrol-vessel" | "fast-attack-craft" | "fast-inshore-craft") => "CP----",
        (Domain::Surface, "amphibious" | "landing-craft") => "CA----",
        (Domain::Surface, "mine-warfare") => "CM----",
        (Domain::Surface, "auxiliary" | "replenishment" | "tanker") => "N-----",
        (Domain::Surface, "merchant" | "civilian" | "cargo") => "X-----",
        (Domain::Subsurface, "ssn") => "SNF---",
        (Domain::Subsurface, "ssbn") => "SNB---",
        (Domain::Subsurface, "ssgn") => "SNM---",
        (Domain::Subsurface, "ssk") => "SCF---",
        (Domain::Ground, "main-battle-tank") => "EVATH-",
        (Domain::Ground, "infantry-fighting-vehicle") => "EVAI--",
        (Domain::Ground, "armoured-personnel-carrier") => "EVAA--",
        (Domain::Ground, "reconnaissance-vehicle") => "EVAL--",
        (Domain::Ground, "tank-destroyer") => "EWMT--",
        (Domain::Ground, "short-range-air-defence" | "medium-range-air-defence" | "long-range-air-defence") => "EWMA--",
        (Domain::Ground, "self-propelled-artillery" | "towed-artillery") => "EWH---",
        (Domain::Ground, "rocket-artillery") => "EWRR--",
        (Domain::Ground, "mortar") => "EWO---",
        (Domain::Ground, "ground-radar") => "ESR---",
        (Domain::Ground, "logistics-vehicle" | "drone-launcher") => "EVU---",
        (Domain::Ground, "infantry-team" | "infantry-section") => "UCI---",
        (Domain::Ground, "coastal-defence" | "ballistic-missile") => "UCM---",
        (Domain::Ground, "ground-electronic-warfare") => "UUE---",
        (Domain::Facility, _) => "UH----",
        _ => return None,
    })
}

/// Dimension letter of a platform's symbol.
pub fn dimension(d: Domain) -> char {
    match d {
        Domain::Air => 'A',
        Domain::Surface => 'S',
        Domain::Subsurface => 'U',
        Domain::Ground | Domain::Facility => 'G',
    }
}

/// Full symbol code; `hostile` selects the hostile frame (red diamond) instead of friend.
pub fn sidc(p: &Platform, hostile: bool) -> String {
    format!("S{}{}P{}-----", if hostile { 'H' } else { 'F' }, dimension(p.domain), function(p))
}

/// Kind of platform, for the unit card (lot P6.10), from its symbol function: a dictionary key
/// (`cat.…`, `storm_scenario::i18n`).
pub fn category_key(p: &Platform) -> &'static str {
    let f = function(p);
    let starts = |x: &str| f.starts_with(x);
    match p.domain {
        Domain::Air if starts("MH") => match f { "MHA---" => "cat.attack_helicopter", "MHS---" => "cat.asw_helicopter", "MHC---" => "cat.transport_helicopter", "MHR---" => "cat.recon_helicopter", _ => "cat.helicopter" },
        Domain::Air => match f {
            "MFF---" => "cat.fighter", "MFA---" => "cat.attack_aircraft", "MFB---" => "cat.bomber", "MFJ---" => "cat.ew_aircraft",
            "MFD---" => "cat.aew_aircraft", "MFH---" => "cat.rescue_aircraft", "MFS---" => "cat.asw_aircraft",
            "MFP---" => "cat.mpa", "MFC---" => "cat.transport_aircraft", "MFU---" => "cat.utility_aircraft", "MFK---" => "cat.tanker",
            "MFT---" => "cat.trainer", "MFQ---" => "cat.drone", "ML----" => "cat.aerostat",
            _ if starts("MFR") => "cat.recon_aircraft", _ => "cat.aircraft",
        },
        Domain::Surface => match f {
            "CLCV--" => "cat.carrier", "CLBB--" => "cat.battleship", "CLCC--" => "cat.cruiser", "CLDD--" => "cat.destroyer", "CLFF--" => "cat.frigate", "CLLL--" => "cat.corvette",
            "CP----" => "cat.patrol_boat", "CA----" => "cat.amphibious", "CM----" => "cat.mine_warfare", "N-----" => "cat.support_ship",
            "X-----" | "XM----" => "cat.civilian_ship", _ => "cat.combatant",
        },
        Domain::Subsurface => match f {
            "SNB---" => "cat.ssbn", "SNM---" => "cat.ssgn", "SNF---" => "cat.ssn",
            "SCB---" => "cat.ssb", "SCM---" => "cat.ssg", _ => "cat.submarine",
        },
        Domain::Ground | Domain::Facility => match f {
            "EVATH-" => "cat.mbt", "EVATM-" => "cat.medium_tank", "EVATL-" => "cat.light_tank", "EVAI--" => "cat.ifv", "EVAA--" => "cat.apc",
            "EVAL--" => "cat.recon_vehicle", "EVE---" => "cat.engineer_vehicle", "EVU---" => "cat.utility_vehicle", "EV----" => "cat.vehicle",
            "EWMA--" => "cat.sp_sam", "EWA---" => "cat.spaag", "EWMT--" => "cat.at_vehicle", "EWRR--" => "cat.mlrs",
            "EWO---" => "cat.sp_mortar", "EWH---" => "cat.sp_artillery", "ESR---" => "cat.radar",
            "UCD---" | "UCDM--" => "cat.air_defence_unit", "UCF---" | "UCFR--" | "UCFM--" => "cat.artillery_unit", "UCA---" => "cat.armour_unit",
            "UCAA--" => "cat.at_unit", "UCI---" | "UCII--" | "UCIM--" => "cat.infantry_unit", "UCR---" => "cat.recon_unit", "UCE---" => "cat.engineer_unit",
            "UCM---" => "cat.missile_unit", "UUSR--" | "UUE---" => "cat.radar_ew_station", "USS---" => "cat.support_unit", "UH----" => "cat.facility",
            _ if p.domain == Domain::Facility => "cat.facility", _ => "cat.ground_unit",
        },
    }
}

/// Ground vehicle without a mapped category, by words of its class.
fn ground(class: &str) -> &'static str {
    let c = class.to_ascii_lowercase();
    let has = |w: &str| c.contains(w);
    if has("sam") {
        "EWMA--"
    } else if has("flak") {
        "EWA---"
    } else if has("atgm") {
        "EWMT--"
    } else if has("rocket") {
        "EWRR--"
    } else if has("mortar") {
        "EWO---"
    } else if has("artillery") || has("howitzer") {
        "EWH---"
    } else if has("light tank") || has("airborne lt tank") {
        "EVATL-"
    } else if has("tank") || c == "mbt" {
        // The imported source calls some nations' battle tanks "Medium Tank" (Leopard 2PL): heavy armour.
        "EVATH-"
    } else if has("ifv") {
        "EVAI--"
    } else if has("apc") {
        "EVAA--"
    } else if has("scout") || has("armoured car") {
        "EVAL--"
    } else if has("radar") {
        "ESR---"
    } else if has("engineer") {
        "EVE---"
    } else if has("truck") || has("drone") {
        "EVU---"
    } else {
        "EV----"
    }
}

/// Family of hull drawn in the compartment view of a ship's card (lot M14): "carrier", "lhd"
/// (amphibious ship with a flight deck), "frigate" (frigates, destroyers, cruisers, battleships,
/// other amphibious ships), "corvette", "patrol" (patrol vessels, mine warfare, surface drones),
/// "tanker" (auxiliaries and support ships), "cargo" (merchant and civilian ships), "submarine";
/// empty off the sea. From the base's class of the platform, then its flight deck (catapults or at
/// least 25 aircraft: a carrier), its APP-6 category and its length.
pub fn hull_kind(p: &Platform, deck: Option<&crate::FlightDeck>) -> &'static str {
    let len = p.length.as_ref().map_or(0.0, |l| l.value);
    match p.domain {
        Domain::Subsurface => return "submarine",
        Domain::Surface => {}
        _ => return "",
    }
    let by_class = match p.class.as_str() {
        "aircraft-carrier" => Some("carrier"),
        "amphibious" if deck.is_some() || len > 150.0 => Some("lhd"),
        "amphibious" | "frigate" | "destroyer" | "cruiser" | "battleship" => Some("frigate"),
        "corvette" => Some("corvette"),
        "patrol-vessel" | "mine-warfare" | "unmanned-surface-vessel" => Some("patrol"),
        "auxiliary" | "replenishment" | "tanker" => Some("tanker"),
        "merchant" | "civilian" | "cargo" => Some("cargo"),
        _ => None,
    };
    if let Some(k) = by_class { return k; }
    if let Some(d) = deck { return if d.catapults > 0 || d.aircraft_max >= 25 { "carrier" } else { "lhd" }; }
    match category_key(p) {
        "cat.carrier" => "carrier",
        "cat.amphibious" if len > 150.0 => "lhd",
        "cat.amphibious" | "cat.destroyer" | "cat.cruiser" | "cat.frigate" | "cat.battleship" => "frigate",
        "cat.corvette" => "corvette",
        "cat.patrol_boat" | "cat.mine_warfare" => "patrol",
        "cat.support_ship" => "tanker",
        "cat.civilian_ship" => "cargo",
        _ if len > 0.0 && len < 65.0 => "patrol",
        _ if len >= 115.0 => "frigate",
        _ => "corvette",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(domain: Domain, class: &str) -> Platform {
        Platform {
            key: "t".into(), name: "t".into(), domain, class: class.into(), nations: vec![], in_service: None,
            length: None, width: None, height: None, mass: None, crew: None, max_speed: None, rcs: None,
            armour: Default::default(), sensors: vec![], weapons: vec![], propulsion: None, fuel: None,
            signatures: None, ground: None, comms: vec![],
        }
    }

    #[test]
    fn examples() {
        assert_eq!(sidc(&p(Domain::Surface, "frigate"), false), "SFSPCLFF-------");
        assert_eq!(sidc(&p(Domain::Air, "fighter"), true), "SHAPMFF--------");
        assert_eq!(sidc(&p(Domain::Air, "attack-helicopter"), true), "SHAPMHA--------");
        assert_eq!(sidc(&p(Domain::Subsurface, "ssk"), false), "SFUPSCF--------");
        assert_eq!(sidc(&p(Domain::Ground, "main-battle-tank"), true), "SHGPEVATH------");
        assert_eq!(sidc(&p(Domain::Ground, "short-range-air-defence"), false), "SFGPEWMA-------");
        assert_eq!(sidc(&p(Domain::Ground, "SP SAM"), false), "SFGPEWMA-------");
        assert_eq!(sidc(&p(Domain::Ground, "infantry-team"), false), "SFGPUCI--------");
        assert_eq!(sidc(&p(Domain::Ground, "infantry-section"), false), "SFGPUCI--------");
        assert!(sidc(&p(Domain::Facility, "air-base"), false).len() == 15);
        assert_eq!(sidc(&p(Domain::Air, "unknown"), false), "SFAPMF---------");
        assert_eq!(category_key(&p(Domain::Ground, "main-battle-tank")), "cat.mbt");
        assert_eq!(category_key(&p(Domain::Surface, "frigate")), "cat.frigate");
        assert_eq!(category_key(&p(Domain::Air, "fighter")), "cat.fighter");
        assert_eq!(category_key(&p(Domain::Air, "male-drone")), "cat.drone");
        assert_eq!(category_key(&p(Domain::Subsurface, "ssn")), "cat.ssn");
        assert_eq!(hull_kind(&p(Domain::Surface, "frigate"), None), "frigate");
        assert_eq!(hull_kind(&p(Domain::Surface, "aircraft-carrier"), None), "carrier");
        assert_eq!(hull_kind(&p(Domain::Subsurface, "ssk"), None), "submarine");
        assert_eq!(hull_kind(&p(Domain::Ground, "main-battle-tank"), None), "");
        let deck = |catapults, aircraft_max| crate::FlightDeck { catapults, launch_interval: 30.0, aircraft_max, air_wing: vec![] };
        assert_eq!(hull_kind(&p(Domain::Surface, "unknown"), Some(&deck(2, 40))), "carrier");
        assert_eq!(hull_kind(&p(Domain::Surface, "unknown"), Some(&deck(0, 16))), "lhd");
        assert_eq!(hull_kind(&p(Domain::Surface, "mine-warfare"), None), "patrol");
        assert_eq!(hull_kind(&p(Domain::Surface, "auxiliary"), None), "tanker");
    }
}
