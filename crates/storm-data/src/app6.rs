//! Military symbols (lot P2.8): 15-character symbol identification codes, MIL-STD-2525C letter
//! form (the APP-6(B) family, read by milsymbol), chosen from the platform's domain, its imported
//! type code and its class.
//!
//! Code layout: scheme `S` | identity (`F` friend, `H` hostile) | dimension (`A` air,
//! `S` sea surface, `U` subsurface, `G` ground) | status `P` | six-letter function | `-----`.
//! Ground platforms are drawn as *equipment* (`E…`), imported ground formations and installations
//! as *units* (`U…`). Every code produced here is checked against milsymbol by
//! `app/ui/tools/check-sidc.mjs`.

use crate::{Domain, Platform};

/// Function code (6 letters, `-` padded) for a platform.
pub fn function(p: &Platform) -> &'static str {
    let t = p.type_code.unwrap_or(0);
    let c = p.class.as_str();
    match p.domain {
        Domain::Air => air(t, c),
        Domain::Surface => surface(t),
        Domain::Subsurface => subsurface(t),
        Domain::Ground if c.starts_with("dbs-group-") => formation(t),
        Domain::Ground => ground(c),
        Domain::Facility => formation(t),
    }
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

fn air(t: u32, class: &str) -> &'static str {
    let rotary = class == "dbs-category-2003";
    if class.starts_with("drone-") {
        return "MFQ---";
    }
    if rotary {
        return match t {
            3001 | 3401 => "MHA---",
            6001 | 6002 => "MHS---",
            4101 => "MHH---",
            7001..=7005 => "MHR---",
            7101 | 7201 => "MHC---",
            4201 => "MHM---",
            8201 | 8202 => "MFQ---",
            _ => "MHU---",
        };
    }
    match t {
        2001 | 2002 | 2101 => "MFF---",
        3001 | 3002 | 3401 => "MFA---",
        3101 => "MFB---",
        4001 => "MFJ---",
        4002 => "MFRW--",
        4003 => "MFD---",
        4101 => "MFH---",
        6001 => "MFS---",
        6002 => "MFP---",
        7001..=7003 => "MFR---",
        7004 | 7005 => "MFRZ--",
        7101 | 7201 | 7301 | 7302 => "MFC---",
        7401 | 7402 => "MFU---",
        8001 => "MFK---",
        8101..=8103 => "MFT---",
        8201 | 8202 => "MFQ---",
        8901..=8903 => "ML----",
        _ => "MF----",
    }
}

fn surface(t: u32) -> &'static str {
    match t {
        2001..=2012 => "CLCV--",
        3001..=3007 => "CLBB--",
        3101..=3114 => "CLCC--",
        3201..=3212 => "CLDD--",
        3301..=3303 => "CLFF--",
        3304 | 3306 => "CLLL--",
        3305 | 3307 | 3401..=3423 => "CP----",
        3308 => "C-----",
        4000..=4028 => "CA----",
        5001..=5108 => "N-----",
        6001..=6013 => "CM----",
        7001..=7003 => "N-----",
        9001 | 9003..=9011 => "X-----",
        9002 => "XM----",
        _ => "C-----",
    }
}

fn subsurface(t: u32) -> &'static str {
    match t {
        2010 => "SNF---",
        2007 => "SNM---",
        2005 => "SNB---",
        2003 | 2008 | 2009 => "SCF---",
        2006 => "SCM---",
        2004 => "SCB---",
        _ => "S-----",
    }
}

/// Imported formation or installation, by its facility type code.
fn formation(t: u32) -> &'static str {
    match t {
        2001 => "UUSR--",
        2101 => "UUE---",
        3001 => "UCDM--",
        4001 => "UCD---",
        5001 | 5011 | 5021 => "UCF---",
        5111 | 5121 => "UCFR--",
        5201 => "UCFM--",
        6001 => "UCM---",
        7001 => "UCA---",
        7500 => "UC----",
        8001 | 8011 | 8021 | 8031 | 8041 | 8101 => "UCI---",
        9001 | 9041 | 9501 => "UCII--",
        10001 => "UCIM--",
        11001..=13001 => "USS---",
        14001 | 14011 => "UCR---",
        16001 => "UCAA--",
        17001 => "UCE---",
        18000 => "UH----",
        _ => "U-----",
    }
}

/// Ground vehicle, by its imported class (or the imported ground class).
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

    fn p(domain: Domain, class: &str, t: Option<u32>) -> Platform {
        Platform {
            key: "t".into(), name: "t".into(), domain, class: class.into(), nations: vec![], in_service: None,
            length: None, width: None, height: None, mass: None, crew: None, max_speed: None, rcs: None,
            armour: Default::default(), sensors: vec![], weapons: vec![], type_code: t, propulsion: None, fuel: None,
            signatures: None, running_gear: None, arms: None, protection: None, ground: None, comms: vec![],
        }
    }

    #[test]
    fn examples() {
        assert_eq!(sidc(&p(Domain::Surface, "dbs-category-2002", Some(3303)), false), "SFSPCLFF-------");
        assert_eq!(sidc(&p(Domain::Air, "dbs-category-2001", Some(2002)), true), "SHAPMFF--------");
        assert_eq!(sidc(&p(Domain::Air, "dbs-category-2003", Some(3001)), true), "SHAPMHA--------");
        assert_eq!(sidc(&p(Domain::Subsurface, "dbs-category-2001", Some(2008)), false), "SFUPSCF--------");
        assert_eq!(sidc(&p(Domain::Ground, "MBT", None), true), "SHGPEVATH------");
        assert_eq!(sidc(&p(Domain::Ground, "SP SAM", None), false), "SFGPEWMA-------");
        assert_eq!(sidc(&p(Domain::Ground, "dbs-group-5001", Some(9001)), false), "SFGPUCII-------");
        assert!(sidc(&p(Domain::Facility, "dbs-category-3001", None), false).len() == 15);
        assert_eq!(category_key(&p(Domain::Ground, "MBT", None)), "cat.mbt");
        assert_eq!(category_key(&p(Domain::Surface, "dbs-category-2002", Some(3303))), "cat.frigate");
        assert_eq!(category_key(&p(Domain::Air, "dbs-category-2001", Some(2002))), "cat.fighter");
        assert_eq!(hull_kind(&p(Domain::Surface, "dbs-category-2002", Some(3303)), None), "frigate");
        assert_eq!(hull_kind(&p(Domain::Surface, "dbs-category-2002", Some(2001)), None), "carrier");
        assert_eq!(hull_kind(&p(Domain::Subsurface, "dbs-category-2001", Some(2008)), None), "submarine");
        assert_eq!(hull_kind(&p(Domain::Ground, "MBT", None), None), "");
        let deck = |catapults, aircraft_max| crate::FlightDeck { catapults, launch_interval: 30.0, aircraft_max, air_wing: vec![] };
        assert_eq!(hull_kind(&p(Domain::Surface, "dbs-category-2002", None), Some(&deck(2, 40))), "carrier");
        assert_eq!(hull_kind(&p(Domain::Surface, "dbs-category-2002", None), Some(&deck(0, 16))), "lhd");
        assert_eq!(hull_kind(&p(Domain::Surface, "aircraft-carrier", None), None), "carrier");
        assert_eq!(hull_kind(&p(Domain::Surface, "mine-warfare", None), None), "patrol");
        assert_eq!(hull_kind(&p(Domain::Surface, "auxiliary", None), None), "tanker");
    }
}
