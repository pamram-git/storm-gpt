//! Military symbols (lot P2.8): 15-character symbol identification codes, MIL-STD-2525C letter
//! form (the APP-6(B) family, read by milsymbol), chosen from the platform's domain, its DB3K
//! type code and its class.
//!
//! Code layout: scheme `S` | identity (`F` friend, `H` hostile) | dimension (`A` air,
//! `S` sea surface, `U` subsurface, `G` ground) | status `P` | six-letter function | `-----`.
//! Ground platforms are drawn as *equipment* (`E…`), DB3K ground formations and installations
//! as *units* (`U…`). Every code produced here is checked against milsymbol by
//! `app/ui/tools/check-sidc.mjs`.

use crate::{Domain, Platform};

/// Function code (6 letters, `-` padded) for a platform.
pub fn function(p: &Platform) -> &'static str {
    let t = p.db3k_type.unwrap_or(0);
    let c = p.class.as_str();
    match p.domain {
        Domain::Air => air(t, c),
        Domain::Surface => surface(t),
        Domain::Subsurface => subsurface(t),
        Domain::Ground if c.starts_with("db3k-group-") => formation(t),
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

/// Kind of platform in French words, for the unit card (lot P6.10), from its symbol function.
pub fn label_fr(p: &Platform) -> &'static str {
    let f = function(p);
    let starts = |x: &str| f.starts_with(x);
    match p.domain {
        Domain::Air if starts("MH") => match f { "MHA---" => "hélicoptère d'attaque", "MHS---" => "hélicoptère de lutte anti-sous-marine", "MHC---" => "hélicoptère de transport", "MHR---" => "hélicoptère de reconnaissance", _ => "hélicoptère" },
        Domain::Air => match f {
            "MFF---" => "avion de chasse", "MFA---" => "avion d'attaque", "MFB---" => "bombardier", "MFJ---" => "avion de guerre électronique",
            "MFD---" => "avion de détection aérienne", "MFH---" => "avion de sauvetage", "MFS---" => "avion de lutte anti-sous-marine",
            "MFP---" => "avion de patrouille maritime", "MFC---" => "avion de transport", "MFU---" => "avion utilitaire", "MFK---" => "avion ravitailleur",
            "MFT---" => "avion d'entraînement", "MFQ---" => "drone", "ML----" => "aérostat",
            _ if starts("MFR") => "avion de reconnaissance", _ => "aéronef",
        },
        Domain::Surface => match f {
            "CLCV--" => "porte-avions", "CLBB--" => "cuirassé", "CLCC--" => "croiseur", "CLDD--" => "destroyer", "CLFF--" => "frégate", "CLLL--" => "corvette",
            "CP----" => "patrouilleur", "CA----" => "bâtiment amphibie", "CM----" => "bâtiment de guerre des mines", "N-----" => "bâtiment de soutien",
            "X-----" | "XM----" => "navire civil", _ => "bâtiment de combat",
        },
        Domain::Subsurface => match f {
            "SNB---" => "sous-marin nucléaire lanceur d'engins", "SNM---" => "sous-marin nucléaire lance-missiles", "SNF---" => "sous-marin nucléaire d'attaque",
            "SCB---" => "sous-marin lanceur d'engins", "SCM---" => "sous-marin lance-missiles", _ => "sous-marin",
        },
        Domain::Ground | Domain::Facility => match f {
            "EVATH-" => "char de bataille", "EVATM-" => "char moyen", "EVATL-" => "char léger", "EVAI--" => "véhicule de combat d'infanterie", "EVAA--" => "transport de troupes blindé",
            "EVAL--" => "véhicule de reconnaissance", "EVE---" => "véhicule du génie", "EVU---" => "véhicule utilitaire", "EV----" => "véhicule",
            "EWMA--" => "système sol-air automoteur", "EWA---" => "canon antiaérien automoteur", "EWMT--" => "véhicule antichar", "EWRR--" => "lance-roquettes multiple",
            "EWO---" => "mortier automoteur", "EWH---" => "artillerie automotrice", "ESR---" => "radar",
            "UCD---" | "UCDM--" => "unité de défense sol-air", "UCF---" | "UCFR--" | "UCFM--" => "unité d'artillerie", "UCA---" => "unité blindée",
            "UCAA--" => "unité antichar", "UCI---" | "UCII--" | "UCIM--" => "unité d'infanterie", "UCR---" => "unité de reconnaissance", "UCE---" => "unité du génie",
            "UCM---" => "unité de missiles", "UUSR--" | "UUE---" => "station radar ou de guerre électronique", "USS---" => "unité de soutien", "UH----" => "installation",
            _ if p.domain == Domain::Facility => "installation", _ => "unité terrestre",
        },
    }
}

fn air(t: u32, class: &str) -> &'static str {
    let rotary = class == "db3k-category-2003";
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

/// DB3K formation or installation, by its EnumFacilityType.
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

/// Ground vehicle, by its WinSPMBT class (or the DB3K ground class).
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
        // WinSPMBT calls some nations' battle tanks "Medium Tank" (Leopard 2PL): heavy armour.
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

#[cfg(test)]
mod tests {
    use super::*;

    fn p(domain: Domain, class: &str, t: Option<u32>) -> Platform {
        Platform {
            key: "t".into(), name: "t".into(), domain, class: class.into(), nations: vec![], in_service: None,
            length: None, width: None, height: None, mass: None, crew: None, max_speed: None, rcs: None,
            armour: Default::default(), sensors: vec![], weapons: vec![], merged_from: vec![], db3k_type: t, propulsion: None, fuel: None,
            signatures: None, running_gear: None, arms: None, protection: None, ground: None, comms: vec![],
        }
    }

    #[test]
    fn examples() {
        assert_eq!(sidc(&p(Domain::Surface, "db3k-category-2002", Some(3303)), false), "SFSPCLFF-------");
        assert_eq!(sidc(&p(Domain::Air, "db3k-category-2001", Some(2002)), true), "SHAPMFF--------");
        assert_eq!(sidc(&p(Domain::Air, "db3k-category-2003", Some(3001)), true), "SHAPMHA--------");
        assert_eq!(sidc(&p(Domain::Subsurface, "db3k-category-2001", Some(2008)), false), "SFUPSCF--------");
        assert_eq!(sidc(&p(Domain::Ground, "MBT", None), true), "SHGPEVATH------");
        assert_eq!(sidc(&p(Domain::Ground, "SP SAM", None), false), "SFGPEWMA-------");
        assert_eq!(sidc(&p(Domain::Ground, "db3k-group-5001", Some(9001)), false), "SFGPUCII-------");
        assert!(sidc(&p(Domain::Facility, "db3k-category-3001", None), false).len() == 15);
        assert_eq!(label_fr(&p(Domain::Ground, "MBT", None)), "char de bataille");
        assert_eq!(label_fr(&p(Domain::Surface, "db3k-category-2002", Some(3303))), "frégate");
        assert_eq!(label_fr(&p(Domain::Air, "db3k-category-2001", Some(2002))), "avion de chasse");
    }
}
