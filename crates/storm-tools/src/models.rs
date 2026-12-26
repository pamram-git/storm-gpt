//! Calculation models of STORM for the class C values of storm-dbs (lot P10.2).
//!
//! A class C value is never typed by hand: `storm-tools dbs-compute <storm-dbs>` derives it from
//! published values (class P, or E) of the same object with one of the models below, and writes it
//! back into the object file with the model identifier and the names of its inputs. Running the
//! command twice gives the same files (deterministic arithmetic through `storm_core::math`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use storm_core::math;
use toml::{Table, Value};

/// A model: identifier written in the files, and what it computes.
pub struct Model {
    pub id: &'static str,
    pub doc: &'static str,
}

pub const MODELS: [Model; 71] = [
    Model {
        id: "radar-range-norm-v1",
        doc: "Detection range of a radar against a 1 m2 target, from a published range against a reference \
              target of known radar cross-section: R(1 m2) = R(ref) * (1 / RCS(ref))^(1/4) (radar equation, \
              same radar and same conditions).",
    },
    Model {
        id: "rcs-ship-skolnik-v1",
        doc: "Median radar cross-section of a ship at grazing incidence, Skolnik's empirical formula \
              (NRL Memorandum Report 2548, 1973; IEEE Trans. AES, 1974): RCS = 52 * f^(1/2) * D^(3/2), \
              RCS in m2, f in MHz, D in kilotons; given at 3 GHz (S band). Fitted on conventional warships \
              of 2 to 17 kt; not applied to hulls designed for low radar signature.",
    },
    Model {
        id: "rcs-air-size-v1",
        doc: "Frontal radar cross-section of a conventional aircraft from its length, interpolated (log-log) \
              between published typical values (MIT Lincoln Laboratory, Introduction to Radar Systems, \
              'Examples of radar cross sections'): small single-engine aircraft 1 m2, four-passenger jet \
              2 m2, large fighter 6 m2, medium jet airliner 40 m2, jumbo jet 100 m2, placed at the length \
              of a representative type (8.3, 14.5, 19.4, 30.5 and 70.7 m); RCS proportional to the square \
              of the length outside that span. Version 1: size only, no shape, intakes or external stores. \
              Since lot M28 the size table of rcs-air-shape-v1, which adds the shape and the aspect.",
    },
    Model {
        id: "rcs-lo-v1",
        doc: "Low-observable platforms (ships since lot M28, aircraft in rcs-air-shape-v1): conventional cross-section (rcs-air-size-v1 or rcs-ship-skolnik-v1) \
              reduced by a fixed amount per signature class: aircraft generation-5 -33 dB (calibrated on the \
              publicly quoted order of magnitude of -30 dBsm for the F-35), naval-stealth -20 dB (designer's \
              public claim of a 99 % reduction for the Visby).",
    },
    Model {
        id: "fuel-per-distance-v1",
        doc: "Average fuel burn per distance of an aircraft: internal fuel divided by the published range \
              flown on that fuel (ferry range if published, otherwise range at altitude or at sea level; never a \
              combat radius). Version 1: one average figure, no dependence on speed, \
              altitude or load.",
    },
    Model {
        id: "visual-johnson-v1",
        doc: "Maximum visual detection range in clear daylight and good contrast: R = D / theta, D the \
              critical (smallest presented) dimension, here the height, theta = 2 arcmin, one cycle at the \
              30 cycles per degree of normal visual acuity (20/20 vision resolves 1 arcmin), with the \
              Johnson criterion of about one cycle across the critical dimension for detection. Version 1: \
              no contrast, atmosphere, background or aspect.",
    },
    Model {
        id: "noise-ross-v1",
        doc: "Radiated noise spectrum level of a surface ship at 1 kHz and 10 knots, Ross's empirical model \
              (Mechanics of Underwater Noise, Pergamon, 1976, ch. 8, as restated in Chalmers report 232045): \
              S(f) = 154 - 20 log10 f + 60 log10(V / 10 kn) + 9 log10 DT, dB re 1 uPa^2/Hz at 1 m, f in Hz, \
              DT displacement in tonnes. Fitted on cavitating propellers at service speed, above 100 Hz. \
              Stored at the reference point (1 kHz, 10 kn); the engine scales with speed and frequency. \
              Not applied to submerged submarines.",
    },
    Model {
        id: "explosive-fraction-v1",
        doc: "Explosive fill of a munition whose fill is not published: warhead mass times the mean ratio \
              explosive / warhead of the munitions of the same family whose two masses are published (class P) \
              in storm-dbs. Families: torpedo (bulk charge), anti-air missile (air-to-air and surface-to-air, \
              fragmentation or rod), strike missile (anti-ship, land-attack and air-to-surface, penetrating or blast; \
              ballistic missiles and artillery rockets since lot P10.64). \
              The ratio is recomputed from the repository at each run, so a newly published fill refines it.",
    },
    Model {
        id: "warhead-fraction-v1",
        doc: "Warhead mass of a munition whose warhead is not published: launch mass times the mean ratio \
              warhead / launch mass of the munitions of the same family (as explosive-fraction-v1) whose two \
              masses are published in storm-dbs; recomputed at each run.",
    },
    Model {
        id: "torpedo-density-v1",
        doc: "Mass of a torpedo whose mass is not published: mean density of the torpedoes whose mass, \
              diameter and length are published in storm-dbs, times the volume of the cylinder of the same \
              diameter and length (a torpedo is a cylinder close to neutral buoyancy, about 1.3 t/m3).",
    },
    Model {
        id: "shell-fill-v1",
        doc: "Explosive fill of the high-explosive shell of a gun whose fill is not published: k d^3, d the \
              calibre, k the geometric mean of fill / d^3 over the guns whose HE fill is published in storm-dbs \
              (geometric similarity of shells: mass and fill grow as the cube of the calibre).",
    },
    Model {
        id: "load-factor-category-v1",
        doc: "Limit manoeuvring load factor of an aircraft built on an airliner or business-jet airframe \
              (categories aew, electronic-warfare, transport, tanker, maritime-patrol), from the transport \
              category rule (14 CFR 25.337(b), CS 25.337(b)): n = 2.1 + 24000 / (W + 10000), W the maximum \
              take-off weight in pounds, not less than 2.5 and not more than 3.8.",
    },
    Model {
        id: "crew-category-v1",
        doc: "Crew of a ground vehicle whose crew is not published: median of the published crews of the \
              storm-dbs ground vehicles of the same category (same role, same workstations).",
    },
    Model {
        id: "gm-chassis-v1",
        doc: "Ground vehicle built on a tracked chassis of the GM series (Mytishchi, Buk family): combat mass \
              = chassis mass + rated payload of the series, 24 000 + 11 500 kg (Wikipedia, GM chassis, GM-569 \
              data), an upper bound reached by a fully equipped vehicle; road speed = published road speed of \
              another storm-dbs vehicle on a GM chassis, otherwise the 65 km/h of the series.",
    },
    Model {
        id: "same-airframe-v1",
        doc: "Variant of an airframe with new engines (field `airframe`: the storm-dbs key of the original): \
              range on internal fuel at altitude = range of the original x (dry specific fuel consumption of \
              the original's engine / that of the variant's engine), Breguet range equation with the same \
              airframe, aerodynamics and internal fuel.",
    },
    Model {
        id: "airframe-family-speed-v1",
        doc: "Maximum speed at sea level of a fighter whose value is not published: geometric mean of the \
              published sea-level speeds of the storm-dbs fighters of the same NATO family (part of the \
              reporting name before the dash, e.g. Flanker). At sea level the speed of a fighter is set by \
              the dynamic-pressure limit of its structure, shared by an airframe family, not by its thrust.",
    },
    Model {
        id: "radar-family-v1",
        doc: "Airborne fire-control radar whose range is classified or not published: range against a 1 m2 \
              target = geometric mean of the ranges against 1 m2 of the storm-dbs airborne fire-control \
              radars that have one (radar-range-norm-v1 on published figures); band = most frequent \
              published band of those radars. Version 1: no dependence on aperture, power or technology.",
    },
    Model {
        id: "fuel-useful-load-v1",
        doc: "Internal fuel of a small drone whose tank is not published: maximum take-off mass minus empty \
              mass, the whole useful load, as in the ferry configuration (no payload) behind a published \
              ferry range.",
    },
    Model {
        id: "turbofan-family-v1",
        doc: "Afterburning turbofan whose figure is not published: dry and afterburning specific fuel \
              consumption = geometric mean of the published values of the storm-dbs afterburning turbofans; \
              dry thrust = afterburning thrust x geometric mean of the published dry / afterburning thrust \
              ratios of the same engines. Replaces an analogy with a single engine by the family average. A turbofan \
              without afterburner (lot P10.98) takes the geometric mean of the published dry consumptions of its own kind.",
    },
    Model {
        id: "variant-structure-v1",
        doc: "Variant of a platform whose structure is published as unchanged (field `airframe` for an \
              aircraft, `hull` for a vehicle: storm-dbs key of the original, with its source): the \
              structural quantities are those of the original. Aircraft: empty mass, internal fuel. Vehicle: \
              length, width, height, combat mass, engine power, road and water speed and range, and the armour plates \
              (steel and aluminium thickness of each face), the hull and turret being the original's.",
    },
    Model {
        id: "sonar-ts-v1",
        doc: "Active sonar target strength of a submarine: 25 dB, the typical beam-aspect value of a \
              submarine (Discovery of Sound in the Sea, University of Rhode Island, 'Sonar equation \
              example: active sonar'). Version 1: one value for every aspect and size.",
    },
    Model {
        id: "rcs-ground-size-v1",
        doc: "Radar cross-section of a ground vehicle from its length: 100 m2 for an automobile (MIT Lincoln \
              Laboratory, Introduction to Radar Systems, 'Examples of radar cross sections'), placed at a \
              representative length of 4.5 m, proportional to the square of the length. Version 1: size \
              only, no shape, armour slope or band.",
    },
    Model {
        id: "tnt-equivalence-v1",
        doc: "TNT equivalence factor of an explosive fill (the engine reads explosive masses as TNT): \
              relative effectiveness of the published fill (field `explosive_type`) from the table of \
              Wikipedia, TNT equivalent (TNT 1.00, Composition B 1.33, RDX 1.60, HMX 1.70, Octol 1.54, \
              Tritonal 1.05, PBXN-109 1.17, Torpex / HBX 1.30, Composition A-5 1.60, C-4 1.34); otherwise \
              the usual fill of the family: torpedoes 1.30 (aluminised Torpex / HBX type), missiles 1.17 \
              (RDX and aluminium polymer-bonded, PBXN-109 type), gun shells 1.33 (Composition B), bombs and contact \
              charges of explosive surface drones 1.00 (counted as TNT, lot P10.112).",
    },
    Model {
        id: "height-length-v1",
        doc: "Height of an aircraft or a ship whose height is not published: length x median of the published \
              height / length ratios of the storm-dbs platforms of the same domain (aircraft: overall height; \
              ships: highest point above the waterline; unmanned boats apart from crewed ships, lot P10.103 ter). \
              Version 1: no other shape or type.",
    },
    Model {
        id: "decoy-load-v1",
        doc: "Decoy load of a platform whose load is not published. Crewed aircraft: four dispensers of 30 \
              cartridges (capacity of one AN/ALE-47 dispenser, Wikipedia), half chaff and half flares, 60 + 60. \
              Ships: the smallest standard fit of the Mk 36 SRBOC family (Wikipedia: two launchers on a small \
              combatant, 12 rounds; four launchers, 24 rounds) by full-load displacement, under 2 000 t: 12, \
              otherwise 24. Not applied when the platform lists a decoy store.",
    },
    Model {
        id: "obliquity-v1",
        doc: "Penetration of an armour-piercing round under normal incidence from a published penetration \
              at an angle: line-of-sight thickness, P(0°) = P(θ) / cos θ (no ricochet, no slope effect).",
    },
    Model {
        id: "aluminium-rha-v1",
        doc: "Rolled homogeneous armour equivalent of a published aluminium alloy plate: equal mass \
              efficiency against small and medium calibre armour-piercing rounds, so thickness x density \
              ratio 2.7 / 7.85 = 0.344; a steel plate in front, or a steel plate alone, counts at its thickness.",
    },
    Model {
        id: "threat-rha-v1",
        doc: "Rolled homogeneous armour equivalent of a face whose protection is published as the threat it \
              stops (STANAG 4569 level, a calibre at a range): the penetration of that threat at that range, \
              taken from a published penetration of the round (interpolated linearly between two published \
              ranges).",
    },
    Model {
        id: "side-category-v1",
        doc: "Hull side armour (RHA equivalent) of a vehicle whose side protection is not published: median of \
              the published side protections of the storm-dbs vehicles of the same category (steel plate, \
              aluminium plate x 0.344, or published threat stopped / cos(angle)). Version 1: no size, era or \
              add-on armour.",
    },
    Model {
        id: "admiralty-power-v1",
        doc: "Propulsion power of a submarine whose power is not published, by the Admiralty coefficient \
              C = D^(2/3) v^3 / P (D submerged displacement in tonnes, v maximum submerged speed, P power): \
              P = D^(2/3) v^3 / C, C the geometric mean over the storm-dbs submarines whose three values are \
              published. Version 1: no hull form or propeller efficiency term.",
    },
    Model {
        id: "snorkel-range-v1",
        doc: "Snorkelling range of a submarine whose range is not published: submerged displacement times the \
              geometric mean range per tonne of the storm-dbs submarines whose snorkelling range and submerged \
              displacement are published (fuel load roughly proportional to displacement); speed the mean of the \
              published snorkelling speeds. Version 1: a coarse family value, to replace by a published range.",
    },
    Model {
        id: "artillery-dispersion-v1",
        doc: "Circular error probable at maximum range of an unguided howitzer: 0.64 % of the range, the \
              CEP of the 155 mm M107 shell at 15 km (95.9 m, aiming and ballistic errors together, \
              unadjusted fire) computed by the U.S. Naval Postgraduate School (Lim, 2016, table 13); the \
              engine keeps it proportional to the range. Version 1: one ratio for every calibre and charge.",
    },
    Model {
        id: "shaped-charge-calibre-v1",
        doc: "Shaped-charge penetration of an anti-tank missile (air-to-surface missile of 100 kg or less) \
              whose penetration is not published: its diameter times the geometric mean penetration / \
              diameter of the anti-tank missiles of storm-dbs whose two values are published (munitions by \
              diameter, gun-launched missiles by the calibre of their gun). Version 1: no stand-off, liner \
              or tandem term.",
    },
    Model {
        id: "cnr-range-power-v1",
        doc: "Planning range of a vehicle combat net radio (VHF) whose range is not published: two-ray \
              (plane earth) propagation, where the received power falls as P h1^2 h2^2 / d^4, so that at a \
              fixed receiver threshold and similar antennas the range grows as P^(1/4): d = k P^(1/4), k the \
              geometric mean of d / P^(1/4) over the storm-dbs combat net radios whose power and range are \
              both published. Version 1: no antenna height, terrain or frequency term.",
    },
    Model {
        id: "cnr-average-v1",
        doc: "Average vehicle combat net radio, fitted to the vehicles whose radio is not published in an \
              accepted source (decision of P, 22/11/2026): band from the medians of the published lower and \
              upper frequencies, power the geometric mean of the published powers, range from that power by \
              cnr-range-power-v1, data mode when most published radios have one. Version 1: one radio for \
              every army.",
    },
    Model {
        id: "turbojet-family-v1",
        doc: "Dry specific fuel consumption of a turbojet whose figure is not published: geometric mean of the \
              published dry consumptions of the storm-dbs turbojets (afterburning or not). The flow is then \
              recalibrated on the published range by perf-aircraft-v1, so the value sets the shape of the \
              performance table rather than the range. Version 1: no pressure-ratio term.",
    },
    Model {
        id: "payload-useful-load-v1",
        doc: "Maximum weapon load of an armed aircraft whose figure is not published: (maximum take-off mass - \
              empty mass) x median of the published payload / (maximum take-off mass - empty mass) ratios of \
              the storm-dbs aircraft. Used as an upper bound of the stores a scenario may hang on the \
              aircraft. Version 1: one ratio for every type (jets, helicopters, patrol aircraft).",
    },
    Model {
        id: "fuel-volume-v1",
        doc: "Internal fuel mass from the published tank volume: volume x usual density of the published fuel \
              type, 0.72 kg/L for gasoline and aviation gasoline, 0.80 kg/L for kerosene (Jet A-1 and JP-8 lie \
              between 0.775 and 0.840 kg/L at 15 degrees C). Lot P10.88.",
    },
    Model {
        id: "pod-zoom-v1",
        doc: "Zoom of a targeting pod channel (day television, thermal): it tells a target as far as its narrow \
              field resolves it as finely as the naked eye at its own range (Johnson criteria, same number of \
              resolved cycles). Range factor = eye acuity (1 arc minute) / (narrow field / pixels across); stored \
              squared, the engine stretching ranges by the square root of the zoom. Scan every 10 s, looking down \
              only, 40 km of slant range. Lot P10.97.",
    },
    Model {
        id: "endurance-range-v1",
        doc: "Ferry range of a drone that publishes its endurance and cruise speed but no range (its published \
              range is that of its data link): endurance x cruise speed, the distance flown at that speed until \
              the fuel is gone. Version 1: no allowance for the climb or reserves. Lot P10.88.",
    },
    Model {
        id: "facility-template-v1",
        doc: "Generic installation of the game (runway, hardened shelter, hangar, fuel tank, warehouse, \
              industrial building, barracks, command bunker): footprint from [facility.<template>] of \
              templates.toml; composition of the generic sites (air base, army base, industrial site). \
              Game templates, not real installations. Lot P10.91.",
    },
    Model {
        id: "facility-dp-v1",
        doc: "Staying power of an installation (kg of TNT that puts it out of action, as for ships): \
              footprint x figure of its construction class in [facility-damage] of templates.toml. Game \
              hypothesis, tuned with the strike bench. Lot P10.91.",
    },
    Model {
        id: "out-of-action-v1",
        doc: "Out-of-action rule of an installation or a soft ground system: put out of action at the share               `threshold` of its staying power lost (function lost, still a target), back into action after a               fixed delay by type `repair_h`, destroyed only when all of it is lost; [out-of-action.<type>] of               templates.toml. Game hypotheses. Lot P10.92.",
    },
    Model {
        id: "endurance-from-range-v1",
        doc: "Endurance of a turboprop transport (or bomber) that publishes its ferry range and cruise speed but no endurance: \
              ferry range / cruise speed, the time flown at that speed until the fuel is gone (the loiter flow taken \
              as the cruise flow, a cautious approximation). Inverse of endurance-range-v1. Lot P10.98; turboprop \
              bombers too (Tu-95MS, lot P10.113), the value being read by the propeller model only.",
    },
    Model {
        id: "rocket-dispersion-v1",
        doc: "Circular error probable at maximum range of an unguided artillery rocket that publishes its \
              probable deviations in range and direction as fractions of the range (Soviet practice, 1/n): \
              each probable deviation E becomes a standard deviation sigma = E / 0.6745, and the CEP is \
              0.5887 (sigma_range + sigma_direction) (Grubbs approximation, good while the two deviations \
              stay within a factor two). Lot P10.103 bis.",
    },
    Model {
        id: "small-arms-kinetic-v1",
        doc: "Damage of a machine-gun bullet (calibre under 20 mm, no explosive fill): its muzzle energy \
              1/2 m v^2, m the published bullet mass, v the muzzle velocity, counted in kg of TNT \
              (4.184 MJ/kg), the unit of the staying power. A hypothesis of the engine: a ball round does \
              its harm by penetration, which the TNT-equivalent damage points stand for. Lot P10.106.",
    },
    Model {
        id: "staying-power-small-craft-v1",
        doc: "Staying power of a craft under 100 t (kg of TNT): proportional to the displacement, joined to \
              Beall's fit at 100 t (0.070 x 100^(1/3) x 299.4 kg = 97.3 kg). Beall's cube-root law was fitted \
              on compartmented warships; a small open or single-compartment hull has no reserve of buoyancy \
              to share, so its resistance grows with its size like its mass. Lot P10.106.",
    },
    Model {
        id: "radar-gain-v1",
        doc: "Range of a radar upgrade from the published range of its baseline and the published gain of the \
              upgrade (range = baseline range x gain), when the upgrade itself publishes no range. Lot P10.115.",
    },
    Model {
        id: "radar-aperture-v1",
        doc: "Range against 1 m2 of an active array (AESA) airborne fire-control radar whose range is not published, \
              from its published number of transmit-receive modules N (radar equation: R^4 ~ P_avg x G x A_e; with \
              modules of comparable power and a half-wavelength spacing, power and aperture both grow like N, so \
              R ~ N^(3/4)). R = K x N^(3/4), K = geometric mean of R(1 m2) / N^(3/4) over the AESA radars of the \
              base that publish both their module count and a range with its reference target. Version 1: module \
              power and processing taken alike across makers and generations. Lot P10.115. Lot H1 (point 1.2): the \
              power of a module is published by no maker (classified, Aviation Week); the AN/APG-81 (published \
              range of more than 150 km, taken against 1 m2) joins the calibration set, so that K averages the \
              Russian export figures (Zhuk-AE) and a US one instead of giving every radar the Russian modules.",
    },
    Model {
        id: "seeker-aperture-v1",
        doc: "Acquisition range of an active radar seeker that publishes none, from its missile's published \
              diameter d (the antenna fills the body): radar equation with a transmitter of comparable power, \
              gain and capture area both growing like d^2, so R^4 ~ d^4 and R ~ d. R = K x d, K = geometric mean of \
              R / d over the missiles of the same target family (air-to-air against aircraft, the others against \
              ships) that publish both. Capped at the missile's range. Lot P10.115.",
    },
    Model {
        id: "thermal-era-v1",
        doc: "Generation (1 to 3) of a thermal imager published without its generation: median of the \
              published generations of the storm-dbs platforms (ground and air) that entered service in the \
              same decade, a half rounded down (the older generation). Only platforms whose thermal channel is \
              published are counted (a published 0, no thermal imager, is not a generation). Lot B3.",
    },
    Model {
        id: "fuel-fraction-rotorcraft-v1",
        doc: "Internal fuel of a helicopter that publishes none and has no published sibling of the same \
              family (same key prefix, e.g. ka-27pl for ka-29, whose analogy is kept): maximum take-off mass \
              times the median fuel / maximum mass ratio of the storm-dbs helicopters that publish both, \
              rounded to 10 kg. Lot B3.",
    },
    Model {
        id: "radio-average-v1",
        doc: "Average radio of a kind other than the vehicle combat net radio (lot B5, 27/11/2026): the \
              airborne and naval V/UHF radio (kind vuhf-radio, line of sight) and the HF radio (kind \
              hf-radio, beyond the line of sight), fitted to the aircraft, ships and submarines whose radio \
              is not published in an accepted source. Band from the medians of the published lower and upper \
              frequencies of the same kind, power the geometric mean of the published powers, data mode when \
              most published radios of the kind have one. No range: a V/UHF radio is limited by the radio \
              horizon, an HF radio reaches the side through a hub (engine, lot P7.2). Fit rule: every crewed \
              aircraft and every ship carries the V/UHF radio; ships, submarines and long-range aircraft \
              (transport, maritime patrol, airborne early warning, electronic warfare, bombers) also the HF \
              radio. Version 1: one radio of each kind for every country.",
    },
    Model {
        id: "milsatcom-fit-v1",
        doc: "Fit rule of the generic military satellite terminal (lot P11.6.c, decision of P, 28/11/2026): \
              every aircraft carrier, amphibious ship, destroyer and frigate, every command post and every \
              medium-altitude long-endurance drone carries one X-band military satellite terminal (SHF), \
              whose terminal model is rarely published. Corvettes, patrol vessels, submarines, land \
              vehicles and tactical drones carry none in version 1. The terminal reaches its side only \
              under the coverage of a communications satellite of the side (engine, lot P11.6.b).",
    },
    Model {
        id: "mg-average-v1",
        doc: "Average machine gun of a calibre (lot B5 quater, decision of P, 27/11/2026), fitted to the \
              vehicles whose source gives the calibre of a machine gun but not its model (\"7.62 mm \
              coaxial machine gun\"): rate of fire, muzzle velocity, effective range, bullet mass and \
              mass are the medians of the published machine guns of the same calibre (within 0.6 mm) in \
              storm-dbs. The template file gives its calibre (`template_caliber`). Version 1: one \
              average per calibre, whatever the cartridge.",
    },
    Model {
        id: "main-gun-bow-v1",
        doc: "Mounting arc of the single main gun of a warship when its place is not published: on the \
              forecastle, firing over the bow sectors (rule of STORM, validated by P on 23/11/2026 and \
              reclassified as a model on 26/11/2026: the usual layout of frigates, destroyers and corvettes, \
              as the published Mk 45 of the Arleigh Burke). Version 1: no superstructure masking.",
    },
    Model {
        id: "orbit-period-kepler-v1",
        doc: "Orbital period of a satellite that publishes its perigee and apogee altitudes but not its \
              period (lot P11.1): third law of Kepler, T = 2 pi sqrt(a^3 / mu), semi-major axis \
              a = R + (perigee + apogee) / 2, with the WGS84 equatorial radius R = 6 378 137 m and \
              mu = 3.986004418e14 m3/s2 (IERS). Rounded to the second. Version 1: no J2 or drag.",
    },
    Model {
        id: "optical-swath-detector-v1",
        doc: "Scene width of an optical imaging satellite that publishes its resolution but not its \
              swath (lot P11.4): a push-broom camera images about 45 000 pixels across, so the swath \
              is 45 000 times the ground resolution, rounded to the 100 m. Calibrated on published \
              very-high-resolution cameras: Pleiades Neo 0.30 m and 14 km (46 700 pixels), WorldView-3 \
              0.31 m and 13.1 km (42 300 pixels). Version 1: nadir; the swath widens off-nadir.",
    },
    Model {
        id: "ir-night-resolution-v1",
        doc: "Ground resolution at night of an optical satellite with an infrared channel (lot P11.4): \
              the same telescope is limited by diffraction, which scales with the wavelength, so the \
              daylight resolution (panchromatic, 0.65 um) is multiplied by 4.0 / 0.65 for a \
              mid-wave infrared channel (3 to 5 um, centre 4 um), rounded to the 0.1 m. Version 1: \
              the infrared detector pitch is taken as matched to the optics.",
    },
    Model {
        id: "asm-min-range-v1",
        doc: "Minimum range of an anti-ship missile that publishes none (point 3.19, Test 1 Naval, 02/12/2026: \
              Harpoons fired at 1 to 3 km could not acquire their target): median of the published minimum \
              ranges of the storm-dbs anti-ship missiles (booster burn, descent to the sea-skimming height and \
              seeker search before the target). The engine refuses a shot under it.",
    },
    Model {
        id: "uuv-battery-v1",
        doc: "Battery energy of an unmanned underwater vehicle that publishes none (lot P17, point 24.8), \
              storm_core::uuv: electrical power P(v) = P_hotel + D v^3 / (eta_prop eta_motor), D = 1/2 rho C_D A, \
              A the frontal area of the published beam (diameter), C_D = 0.27 (axial drag of the REMUS Myring hull, \
              Prestero, MIT/WHOI thesis, 2001), eta_prop = 0.5 and eta_motor = 0.85 (hypotheses), rho = 1025 kg/m3. \
              The published run (at its published speed, else range over endurance; endurance alone is taken at two \
              thirds of the top speed) sets E = endurance x P(v_ref), the hotel load being taken equal to the propulsion power at \
              that speed (hypothesis; 1.2 kWh for the REMUS 100, 1 kWh quoted). A published energy replaces it.",
    },
    Model {
        id: "uuv-target-strength-v1",
        doc: "Active sonar target strength of an unmanned underwater vehicle (lot P17, point 24.8): the beam-aspect \
              echo of a cylinder grows as a L^2 (Urick, Principles of Underwater Sound, cylinder at normal \
              incidence, same frequency), a the radius (half the published beam) and L the length; anchored on the \
              25 dB of sonar-ts-v1 for the typical storm-dbs submarine (geometric mean of a L^2 over the manned \
              submarines with published length and beam): TS = 25 + 10 log10(a L^2 / mean). Same value for every \
              aspect (version 1).",
    },
    Model {
        id: "rcs-small-uav-v1",
        doc: "Radar cross-section of a small drone (lot P17, point 24.21), from X-band measurements of small \
              drones instead of the manned-aircraft table of rcs-air-size-v1 (which gives 0.001 m2 for a 0.28 m \
              quadcopter, ten times below the measurements). Mean over azimuth at 9 GHz, taken as the frontal value \
              (version 1). Multirotor (categories fpv-drone and multirotor-bomber, `length` = diagonal between \
              opposite motors): RCS = 0.18 L^2, the coefficient fitted in log with the exponent 2 on Sedivy and \
              Nemec (RETIA), Drone RCS Statistical Behaviour, NATO STO-MP-MSG-SET-183 paper 4: Yuneec Mantis \
              0.19 m 0.006 m2, DJI Phantom 4 0.35 m 0.03 m2, Robodrone Hornet 0.44 m 0.03 m2, DJI F550 0.55 m \
              0.05 m2, Tarot 680 Pro 0.70 m 0.09 m2; same order as Ezuma, Anjinappa, Funderburk and Guvenc \
              (arXiv 2102.11954, 2021, 15 GHz: DJI Mavic Pro -17 dBsm, Phantom 4 Pro -15 dBsm, Matrice 100 \
              -14.7 dBsm). Fixed wing (tactical-drone and interceptor-drone of at most 25 kg, the upper bound of \
              groups 1 and 2 of the US DoD classification, with a published `span`): RCS = 0.0045 b^2, b the span, \
              anchored on the Pelikan Gama 2100 (2.1 m span, mean 0.02 m2, same paper); the simulated Euclid of \
              Kapoulas et al. (Drones 7(1) 39, 2023: 2 m span, -17.6 dBsm) agrees. A fixed-wing drone without a \
              published span keeps rcs-air-size-v1, which agrees with these values below 2 m of length.",
    },
    Model {
        id: "air-battery-v1",
        doc: "Battery energy of an electric aircraft that publishes none (lot P17, point 24.7; platform field \
              `propulsion` = electric): E = endurance x P(v_l), P(v_l) = m g v_l / (L/D x eta), m the maximum \
              take-off mass, v_l = 0.45 v_max the loiter speed of perf-propeller-v1 (the row the endurance is \
              flown at), L/D = 10 (hypothesis: small fixed-wing drone at the speed of minimum power; 4 for a \
              multirotor, `category` fpv-drone or multirotor-bomber, point 26.64: equivalent ratio weight x speed / \
              power of rotors carrying the weight in forward flight, hypothesis), \
              eta = 0.7 (propeller, as perf-propeller-v1) x 0.85 (motor and controller, hypothesis); payload and \
              avionics consumption left out (version 1). Refused when the battery it implies, at 250 Wh/kg \
              (lithium-ion cells, hypothesis), would weigh more than half the take-off mass: such an endurance is \
              not that of a battery aircraft. A published energy replaces it.",
    },
    Model {
        id: "rcs-air-shape-v1",
        doc: "Radar cross-section of an aircraft by aspect, from its size and its shape (lot M28, point 1.5; \
              replaces rcs-air-size-v1 and rcs-lo-v1 for the aircraft, small drones keep rcs-small-uav-v1). \
              Conventional frontal value: the size table of rcs-air-size-v1 (length) times a shape factor of the \
              family; the other aspects: that conventional frontal value times an aspect factor of the family \
              (beam, tail, top). Families from the category: combat jet (fighter, attack, trainer, reconnaissance; \
              shape 1, beam 5, tail 1.5, top 6), bomber (1.5, 4, 1.5, 5: large intakes and nacelles, about the \
              100 m2 publicly quoted for a B-52), transport-category airframe (aew, electronic-warfare, transport, \
              tanker, maritime-patrol; 1, 3, 1.2, 4: the table's airliners already), helicopter (1, 2, 1.2, 3; \
              attack helicopter shape 0.5: narrow tandem fuselage), drone above the small drones (1, 4, 1.5, 5). \
              Low-observable platforms (`low_observable`): generation-5 reduced by 33 dB from the front (the \
              order of magnitude of -30 dBsm publicly quoted for the F-35), 25 dB on the beam and from above, \
              20 dB from the tail (shaping optimised for the frontal sector). The aspect factors follow the \
              order of magnitude of measured aspect patterns (Skolnik, Introduction to Radar Systems, 3rd ed., \
              2001, section 2.7: broadside and planform lobes 5 to 10 dB above the nose); every factor is a \
              hypothesis H to be validated by P.",
    },
    Model {
        id: "rcs-aspect-v1",
        doc: "Radar cross-section of a ship, a surfaced submarine or a ground vehicle by aspect (lot M28, point \
              1.5), from its size-based value (rcs-ship-skolnik-v1 median, rcs-lo-v1 for a stealth hull; \
              rcs-ground-size-v1 frontal value) times an aspect factor. Ships and surfaced submarines (median at \
              grazing incidence): bow 0.5, beam 2, stern 0.6, from above 1 (the flat sides and superstructure \
              give the broadside lobe; bow and stern present sloped, narrower faces). Ground vehicles (frontal \
              value): front 1, side 1.5, rear 1, top 1.5 (longer flat sides, roof seen by an airborne radar). \
              Factors are hypotheses H to be validated by P (order of magnitude of measured aspect patterns, \
              Skolnik, Introduction to Radar Systems, 3rd ed., 2001, section 2.7).",
    },
    Model {
        id: "aip-reserve-v1",
        doc: "Store of the air-independent plant of a conventional submarine (registry 27.9), in joules: the \
              power drawn at the published AIP patrol speed times the published submerged endurance on AIP, \
              E = P (v_aip / v_max)^3 x t_aip, P the propulsion power at the top submerged speed v_max (the \
              Admiralty cube law of sea-perf-v1, the law the naval engine burns the store with). The published \
              endurance at the published speed is thereby kept; the figure is a model store, not the energy of \
              the oxygen and fuel carried (hotel load and plant efficiency are not modelled apart).",
    },
    Model {
        id: "rcs-sub-surfaced-v1",
        doc: "Median radar cross-section of a surfaced submarine (lot V0c, recalibrated by point 26.62): \
              Skolnik's ship formula (rcs-ship-skolnik-v1, RCS = 52 * f^(1/2) * D^(3/2) at 3 GHz) applied to the \
              emerged volume only, D = submerged - surfaced displacement (the reserve buoyancy, i.e. the hull \
              volume above the waterline), times 0.08 (-11 dB). A surfaced submarine shows only its sail and a \
              low deck awash; applying the formula to the whole surfaced displacement treated it as a ship of 7 \
              to 14 kt. The emerged volumes lie below the 2-17 kt fitting domain of the formula, and the formula \
              alone gave broadside values of 1 440 m2 (Astute) to 14 700 m2 (Vanguard): ten times too much \
              against the only published measurement found, an airborne one by the Naval Research Laboratory \
              (May-June 1966, four-frequency radar in P, L, C and X bands, 10-15 degrees elevation) of a \
              surfaced submarine of 306 x 27.5 ft: median about 23 dBsm (200 m2) at broadside, 10 to 20 dBsm \
              towards bow and stern (Corriher, Pyron, Wetherington and Abeling, Radar Reflectivity of Sea \
              Targets, vol. I, Georgia Institute of Technology for the Office of Naval Research, 1967, DTIC \
              AD0829538, section 3-3). The factor 0.08 makes the broadside value (twice the median, \
              rcs-aspect-v1) 200 m2 for a reserve buoyancy of 0.59 kt, that of a modernised US fleet submarine \
              (GUPPY, 1 850 t surfaced, 2 440 t submerged), whose dimensions the measured boat has (hypothesis: \
              the report does not name it). Gives Gotland about 16 m2, Astute about 115 m2, an SSBN about \
              1 000 m2 at broadside.",
    },
    Model {
        id: "drop-tank-fuel-v1",
        doc: "Fuel mass a drop tank holds (registry 46.1): published volume x 0.80 kg/l, the usual density \
              of jet fuel (JP-8, F-34, Jet A-1, 0.775 to 0.840 kg/l at 15 °C). Version 1: no temperature.",
    },
    Model {
        id: "drop-tank-mass-v1",
        doc: "Mass empty of a drop tank whose mass is not published (registry 46.1, hypothesis H): 12 % of \
              the fuel it holds, the ratio of the published 370 US gal tank of the F-16 (about 136 kg empty \
              for 1 140 kg of fuel). Version 1: one ratio for every tank.",
    },
    Model {
        id: "ecm-v1",
        doc: "Jamming parameters of a dedicated noise jammer (registry 44.1, lot P24), declared in the sensor \
              file by class of jammer because transmitter powers are almost never published (hypotheses H, \
              validated by P): a radar jammer (kind radar-jammer) gives its peak power jam_peak_power (W), its \
              antenna gain jam_gain (dB) and its noise bandwidth jam_bandwidth (Hz); the engine spreads the \
              radiated power P x 10^(G/10) over that bandwidth and a radar receiver (1 MHz) takes its share. A \
              communications jammer (kinds comms-jammer, hf-comms-jammer) gives its effective radiated power \
              jam_erp (W) over its band frequency_min to frequency_max. A rule of STORM applied by declaration: \
              dbs-compute keeps these values as written.",
    },
];

/// Drone categories of endurance-range-v1 (lot P10.88).
const DRONE_CATEGORIES: [&str; 2] = ["tactical-drone", "male-drone"];

/// Platform categories built on transport-category airframes (load-factor-category-v1).
const TRANSPORT_AIRFRAMES: [&str; 5] = ["aew", "electronic-warfare", "transport", "tanker", "maritime-patrol"];

/// Representative lengths (m) and typical frontal cross-sections (m2) of rcs-air-size-v1.
const AIR_RCS_TABLE: [(f64, f64); 5] = [(8.3, 1.0), (14.5, 2.0), (19.4, 6.0), (30.5, 40.0), (70.7, 100.0)];

/// Reduction (dB) of rcs-lo-v1 by signature class.
fn lo_reduction_db(class: &str) -> Option<f64> {
    match class {
        "generation-5" => Some(33.0),
        "naval-stealth" => Some(20.0),
        _ => None,
    }
}

fn text<'a>(t: &'a Table, field: &str) -> Option<&'a str> {
    let q = t.get(field)?.as_table()?;
    if q.get("class")?.as_str()? != "P" { return None; }
    q.get("value")?.as_str()
}

fn db_factor(db: f64) -> f64 { math::pow(10.0, -db / 10.0) }

/// Reference frequency of the stored ship cross-sections (S band).
pub const SHIP_RCS_REF_MHZ: f64 = 3000.0;


pub fn known(id: &str) -> bool { MODELS.iter().any(|m| m.id == id) }

/// Models that are rules of STORM applied in the object files by declaration, not derived by
/// `dbs-compute` from other values: their class C tables are kept as written (lot 128 bis).
pub const RULES: [&str; 2] = ["main-gun-bow-v1", "ecm-v1"];

/// One computed value, ready to be written as a traced table.
#[derive(Debug, Clone, PartialEq)]
pub struct Computed {
    /// Text value (a band, a code) instead of a number; `value` and `unit` are then unused.
    pub text: Option<String>,
    pub field: &'static str,
    pub value: f64,
    pub unit: &'static str,
    pub model: &'static str,
    pub inputs: Vec<&'static str>,
    pub note: String,
}

/// Value of a traced quantity usable as a model input: classes P, E and C.
fn num(t: &Table, field: &str) -> Option<f64> {
    let q = t.get(field)?.as_table()?;
    match q.get("class")?.as_str()? {
        "P" | "E" | "C" => {}
        _ => return None,
    }
    match q.get("value")? {
        Value::Float(f) => Some(*f),
        Value::Integer(i) => Some(*i as f64),
        _ => None,
    }
}

/// radar-range-norm-v1: range against 1 m2.
fn radar_range_norm(t: &Table) -> Option<Computed> {
    let r = num(t, "range_max")?;
    let rcs = num(t, "range_ref_rcs")?;
    if r <= 0.0 || rcs <= 0.0 { return None; }
    let v = r * math::pow(1.0 / rcs, 0.25);
    Some(Computed { text: None,
        field: "range_1m2",
        value: (v / 100.0).round() * 100.0,
        unit: "m",
        model: MODELS[0].id,
        inputs: vec!["range_max", "range_ref_rcs"],
        note: "portée contre 1 m2 déduite de la portée publiée et de sa cible de référence, arrondie à 100 m".into(),
    })
}

/// rcs-ship-skolnik-v1 (rcs-lo-v1 for a stealth hull) median cross-section of a ship, then its
/// values by aspect (rcs-aspect-v1, lot M28). Surfaced submarines: rcs_sub (lot V0c).
fn rcs_ship(t: &Table, field_disp: &'static str) -> Vec<Computed> {
    let Some(m) = rcs_ship_median(t, field_disp) else { return Vec::new() };
    let v = m.value;
    let mut out = vec![m];
    out.extend(rcs_aspects(t, v, "rcs_mean", &SHIP_ASPECT, "SER médiane", false));
    out
}

/// Calibration factor of rcs-sub-surfaced-v1 (point 26.62, -11 dB): NRL airborne measurement of
/// a surfaced submarine, 23 dBsm at broadside (DTIC AD0829538, section 3-3).
pub const SUB_SURFACED_FACTOR: f64 = 0.08;

/// rcs-sub-surfaced-v1 median cross-section of a surfaced submarine (Skolnik on the emerged volume,
/// submerged minus surfaced displacement), then its values by aspect (rcs-aspect-v1).
fn rcs_sub(t: &Table) -> Vec<Computed> {
    let (Some(sub), Some(surf)) = (num(t, "displacement_submerged"), num(t, "displacement_surfaced")) else { return Vec::new() };
    let kt = (sub - surf) / 1.0e6; // kg -> kilotons
    if kt <= 0.0 { return Vec::new(); }
    let v = round_sig(SUB_SURFACED_FACTOR * 52.0 * math::sqrt(SHIP_RCS_REF_MHZ) * math::pow(kt, 1.5));
    let note = format!("médiane à incidence rasante, à 3 GHz, sous-marin en surface : formule de Skolnik appliquée au volume émergé \
                        (déplacement en plongée − en surface = {:.0} t), × 0,08 (recalage sur la mesure NRL de 1966, DTIC AD0829538 : \
                        23 dBsm par le travers) ; varie comme la racine de la fréquence", kt * 1000.0);
    let mut out = vec![Computed { text: None, field: "rcs_mean", value: v, unit: "m2", model: MODELS[67].id,
        inputs: vec!["displacement_submerged", "displacement_surfaced"], note }];
    out.extend(rcs_aspects(t, v, "rcs_mean", &SHIP_ASPECT, "SER médiane", false));
    out
}

fn rcs_ship_median(t: &Table, field_disp: &'static str) -> Option<Computed> {
    let kt = num(t, field_disp)? / 1.0e6; // kg -> kilotons
    if kt <= 0.0 { return None; }
    let v = 52.0 * math::sqrt(SHIP_RCS_REF_MHZ) * math::pow(kt, 1.5);
    let mut note = "médiane à incidence rasante, à 3 GHz ; varie comme la racine de la fréquence".to_string();
    if !(2.0..=17.0).contains(&kt) { note.push_str(" ; déplacement hors du domaine d'ajustement (2 à 17 kt)"); }
    if field_disp == "displacement_surfaced" { note.push_str(" ; sous-marin en surface seulement"); }
    let (v, model, inputs) = match text(t, "low_observable").and_then(|c| lo_reduction_db(c).map(|d| (c, d))) {
        Some((c, d)) => {
            note.push_str(&format!(" ; réduite de {d} dB (classe de signature {c})"));
            (v * db_factor(d), MODELS[3].id, vec![field_disp, "low_observable"])
        }
        None => (v, MODELS[1].id, vec![field_disp]),
    };
    Some(Computed { text: None, field: "rcs_mean", value: round_sig(v), unit: "m2", model, inputs, note })
}

/// Round to 3 significant digits (cross-sections span ten orders of magnitude).
fn round_sig(v: f64) -> f64 {
    if v <= 0.0 { return 0.0; }
    let e = math::log10(v).floor() as i32 - 2;
    let scale = math::pow(10.0, e as f64);
    let r = (v / scale).round() * scale;
    // Re-parse through a short decimal to avoid binary noise in the files.
    format!("{r:.*}", (-e).max(0) as usize).parse().unwrap_or(r)
}

/// Conventional frontal cross-section of an aircraft from its length (table of rcs-air-size-v1).
fn air_size_rcs(l: f64) -> f64 {
    let ln = math::ln;
    let tab = AIR_RCS_TABLE;
    if l <= tab[0].0 {
        tab[0].1 * math::sq(l / tab[0].0)
    } else if l >= tab[4].0 {
        tab[4].1 * math::sq(l / tab[4].0)
    } else {
        let i = (0..4).find(|&i| l <= tab[i + 1].0).unwrap_or(3);
        let (l0, s0) = tab[i];
        let (l1, s1) = tab[i + 1];
        let k = (ln(l) - ln(l0)) / (ln(l1) - ln(l0));
        math::exp(ln(s0) + k * (ln(s1) - ln(s0)))
    }
}

/// Aspects of the cross-section fields, in the engine's order (front, beam, tail, top).
pub const RCS_ASPECTS: [&str; 4] = ["rcs_front", "rcs_side", "rcs_rear", "rcs_top"];
/// French names of the aspects, for the notes.
const ASPECT_FR: [&str; 4] = ["de face", "par le travers", "par l'arrière", "par le dessus"];

/// rcs-air-shape-v1 family of an aircraft: French name, shape factor of the frontal value, aspect
/// factors (front 1, beam, tail, top), all hypotheses H.
fn air_rcs_family(t: &Table) -> (&'static str, f64, [f64; 4]) {
    let cat = t.get("category").and_then(Value::as_str).unwrap_or("");
    match cat {
        "bomber" => ("bombardier", 1.5, [1.0, 4.0, 1.5, 5.0]),
        c if TRANSPORT_AIRFRAMES.contains(&c) => ("cellule de type transport", 1.0, [1.0, 3.0, 1.2, 4.0]),
        "attack-helicopter" => ("hélicoptère d'attaque", 0.5, [1.0, 2.0, 1.2, 3.0]),
        "utility-helicopter" | "naval-helicopter" => ("hélicoptère", 1.0, [1.0, 2.0, 1.2, 3.0]),
        c if c.ends_with("-drone") || c == "multirotor-bomber" => ("drone", 1.0, [1.0, 4.0, 1.5, 5.0]),
        _ => ("avion de combat", 1.0, [1.0, 5.0, 1.5, 6.0]),
    }
}

/// rcs-air-shape-v1 reductions (dB) of a low-observable class by aspect (front, beam, tail, top).
fn lo_reduction_aspects(class: &str) -> Option<[f64; 4]> {
    match class {
        "generation-5" => Some([33.0, 25.0, 20.0, 25.0]),
        _ => None,
    }
}

/// A factor written the French way in a note (decimal comma).
fn fr_num(x: f64) -> String { format!("{x}").replace('.', ",") }

/// rcs-air-shape-v1: cross-section of an aircraft by aspect (lot M28, point 1.5).
fn rcs_air(t: &Table) -> Vec<Computed> {
    let Some(l) = num(t, "length").filter(|l| *l > 0.0) else { return Vec::new() };
    let (fam, shape, k) = air_rcs_family(t);
    let conv = air_size_rcs(l) * shape;
    let lo = text(t, "low_observable").and_then(|c| lo_reduction_aspects(c).map(|d| (c, d)));
    let mut inputs = vec!["length", "category"];
    if lo.is_some() { inputs.push("low_observable"); }
    let mut out = Vec::new();
    for (i, field) in RCS_ASPECTS.iter().enumerate() {
        if !open_field(t, field) { continue; }
        let mut v = conv * k[i];
        let mut note = if i == 0 {
            format!("SER de face d'après la longueur et la forme de la famille {fam} (facteur de forme {})", fr_num(shape))
        } else {
            format!("SER {} : SER de face classique × {} (famille {fam})", ASPECT_FR[i], fr_num(k[i]))
        };
        if let Some((c, d)) = lo {
            v *= db_factor(d[i]);
            note.push_str(&format!(" ; réduite de {} dB (classe de signature {c})", d[i]));
        }
        out.push(Computed { text: None, field, value: round_sig(v), unit: "m2", model: MODELS[64].id, inputs: inputs.clone(), note });
    }
    out
}

/// rcs-aspect-v1 factors of ships and surfaced submarines (on the median) and of ground vehicles (on
/// the frontal value), front, beam, tail, top: hypotheses H.
const SHIP_ASPECT: [f64; 4] = [0.5, 2.0, 0.6, 1.0];
const GROUND_ASPECT: [f64; 4] = [1.0, 1.5, 1.0, 1.5];

/// rcs-aspect-v1: the aspect values from a size-based cross-section `v` of field `from`.
fn rcs_aspects(t: &Table, v: f64, from: &'static str, k: &[f64; 4], what: &str, skip_front: bool) -> Vec<Computed> {
    RCS_ASPECTS.iter().enumerate().filter(|(i, f)| !(skip_front && *i == 0) && open_field(t, f)).map(|(i, field)| Computed {
        text: None, field, value: round_sig(v * k[i]), unit: "m2", model: MODELS[65].id, inputs: vec![from],
        note: format!("SER {} : {what} × {}", ASPECT_FR[i], fr_num(k[i])),
    }).collect()
}

/// fuel-per-distance-v1: average fuel burn per metre.
fn fuel_per_distance(t: &Table) -> Option<Computed> {
    let fuel = num(t, "fuel_internal")?;
    let (field, r) = ["range_ferry", "range_internal_altitude", "range_internal_sea_level"]
        .into_iter().find_map(|f| num(t, f).map(|r| (f, r)))?;
    if fuel <= 0.0 || r <= 0.0 { return None; }
    Some(Computed { text: None,
        field: "fuel_per_distance",
        value: round_sig(fuel / r),
        unit: "kg/m",
        model: MODELS[4].id,
        inputs: vec!["fuel_internal", field],
        note: format!("consommation moyenne sur {field}"),
    })
}

/// Angle of one resolvable cycle for the naked eye (2 arcmin), in radians.
pub(crate) const EYE_CYCLE_RAD: f64 = 2.0 / 60.0 * std::f64::consts::PI / 180.0;

/// visual-johnson-v1: visual detection range from the height.
fn visual_detection(t: &Table) -> Option<Computed> {
    let h = num(t, "height")?;
    if h <= 0.0 { return None; }
    Some(Computed { text: None,
        field: "visual_range",
        value: (h / EYE_CYCLE_RAD / 100.0).round() * 100.0,
        unit: "m",
        model: MODELS[5].id,
        inputs: vec!["height"],
        note: "portée maximale de détection à l'œil nu, temps clair et bon contraste, arrondie à 100 m".into(),
    })
}

/// orbit-period-kepler-v1 (lot P11.1): period from the perigee and apogee altitudes.
fn orbit_period(t: &Table) -> Option<Computed> {
    if t.get("period").and_then(Value::as_table).and_then(|q| q.get("class")).and_then(Value::as_str).is_some_and(|c| c == "P" || c == "E") { return None; }
    let (hp, ha) = (num(t, "perigee")?, num(t, "apogee")?);
    let a = 6_378_137.0 + (hp + ha) / 2.0;
    if a <= 6_378_137.0 { return None; }
    let period = 2.0 * std::f64::consts::PI * math::sqrt(a * a * a / 3.986_004_418e14);
    Some(Computed { text: None,
        field: "period",
        value: period.round(),
        unit: "s",
        model: "orbit-period-kepler-v1",
        inputs: vec!["perigee", "apogee"],
        note: "troisième loi de Kepler, sans J2 ni freinage".into(),
    })
}

/// Class of a traced field, if any.
fn class_of<'a>(t: &'a Table, field: &str) -> Option<&'a str> { t.get(field)?.as_table()?.get("class")?.as_str() }

/// optical-swath-detector-v1 (lot P11.4): swath of an optical satellite from its resolution.
fn optical_swath(t: &Table) -> Option<Computed> {
    if class_of(t, "swath").is_some_and(|c| c != "C") { return None; }
    let mission = t.get("mission")?.as_table()?.get("value")?.as_str()?;
    if mission != "optical" { return None; }
    let r = num(t, "resolution")?;
    if r <= 0.0 { return None; }
    Some(Computed { text: None, field: "swath", value: (45_000.0 * r / 100.0).round() * 100.0, unit: "m",
        model: "optical-swath-detector-v1", inputs: vec!["resolution"],
        note: "45 000 pixels en travers de la fauchée (Pléiades Neo, WorldView-3), au nadir".into() })
}

/// ir-night-resolution-v1 (lot P11.4): night resolution of an optical satellite with an infrared
/// channel (`night_imaging` = "infrared").
fn ir_night_resolution(t: &Table) -> Option<Computed> {
    if class_of(t, "night_resolution").is_some_and(|c| c != "C") { return None; }
    let night = t.get("night_imaging")?.as_table()?;
    if !matches!(night.get("class")?.as_str()?, "P" | "E") || night.get("value")?.as_str()? != "infrared" { return None; }
    let r = num(t, "resolution")?;
    if r <= 0.0 { return None; }
    Some(Computed { text: None, field: "night_resolution", value: (r * 4.0 / 0.65 * 10.0).round() / 10.0, unit: "m",
        model: "ir-night-resolution-v1", inputs: vec!["resolution", "night_imaging"],
        note: "diffraction : résolution de jour × 4,0 µm / 0,65 µm (infrarouge moyen)".into() })
}

/// noise-ross-v1: radiated noise spectrum level of a surface ship at 1 kHz, 10 knots.
fn noise_ross(t: &Table) -> Option<Computed> {
    let tonnes = num(t, "displacement_full")? / 1000.0;
    if tonnes <= 0.0 { return None; }
    let v = 154.0 - 20.0 * math::log10(1000.0) + 9.0 * math::log10(tonnes);
    Some(Computed { text: None,
        field: "noise_spectrum_1khz",
        value: (v * 10.0).round() / 10.0,
        unit: "dB",
        model: MODELS[6].id,
        inputs: vec!["displacement_full"],
        note: "niveau spectral re 1 µPa²/Hz à 1 m, à 1 kHz et 10 nœuds ; varie en +60 log(V/10 nœuds) et −20 log f ; hélice cavitante".into(),
    })
}

/// Family of a munition for explosive-fraction-v1, from its kind.
fn warhead_family(t: &Table) -> Option<&'static str> {
    let kind = t.get("kind")?.as_str()?;
    if kind.contains("torpedo") { return Some("torpedo"); }
    match kind {
        "air-to-air-missile" | "surface-to-air-missile" => Some("anti-air"),
        "anti-ship-missile" | "land-attack-cruise-missile" | "air-to-surface-missile" | "loitering-munition" | "anti-tank-missile" => Some("strike"),
        // Indirect fire (lot P10.64): blast-fragmentation warheads against ground targets.
        "ballistic-missile" | "guided-rocket" | "artillery-rocket" => Some("strike"),
        // Guided bombs (lot P10.88): their own family, bomb bodies being far fuller than warheads.
        "guided-bomb" | "free-fall-bomb" => Some("bomb"),
        _ => None,
    }
}

/// Published fill ratio of a munition (both masses class P).
fn published_ratio(t: &Table) -> Option<f64> {
    let pub_num = |f: &str| -> Option<f64> {
        let q = t.get(f)?.as_table()?;
        if q.get("class")?.as_str()? != "P" { return None; }
        match q.get("value")? { Value::Float(x) => Some(*x), Value::Integer(i) => Some(*i as f64), _ => None }
    };
    let w = pub_num("warhead_mass")?;
    let e = pub_num("explosive_mass")?;
    (w > 0.0).then(|| e / w)
}

/// Reference ratios by family: (mean ratio, keys of the reference munitions), in key order.
pub type Fractions = std::collections::BTreeMap<&'static str, (f64, Vec<String>)>;

pub fn explosive_fractions(munitions: &[(String, Table)]) -> Fractions {
    let mut acc: std::collections::BTreeMap<&'static str, (f64, Vec<String>)> = Default::default();
    for (key, t) in munitions {
        if let (Some(f), Some(r)) = (warhead_family(t), published_ratio(t)) {
            let e = acc.entry(f).or_default();
            e.0 += r;
            e.1.push(key.clone());
        }
    }
    acc.into_iter().map(|(f, (sum, keys))| (f, (sum / keys.len() as f64, keys))).collect()
}

/// A value usable as a published reference: class P only.
fn pub_val(t: &Table, f: &str) -> Option<f64> {
    let q = t.get(f)?.as_table()?;
    if q.get("class")?.as_str()? != "P" { return None; }
    match q.get("value")? { Value::Float(x) => Some(*x), Value::Integer(i) => Some(*i as f64), _ => None }
}

/// True when the field may receive a computed value: absent, unknown (I) or already computed (C).
fn open_field(t: &Table, f: &str) -> bool {
    matches!(t.get(f).and_then(Value::as_table).and_then(|q| q.get("class")).and_then(Value::as_str), None | Some("I") | Some("C"))
}

/// Mean warhead / launch mass ratio by family, from the published pairs.
pub fn warhead_fractions(munitions: &[(String, Table)]) -> Fractions {
    let mut acc: std::collections::BTreeMap<&'static str, (f64, Vec<String>)> = Default::default();
    for (key, t) in munitions {
        if let (Some(f), Some(w), Some(m)) = (warhead_family(t), pub_val(t, "warhead_mass"), pub_val(t, "mass")) && m > 0.0 {
            let e = acc.entry(f).or_default();
            e.0 += w / m;
            e.1.push(key.clone());
        }
    }
    acc.into_iter().map(|(f, (sum, keys))| (f, (sum / keys.len() as f64, keys))).collect()
}

/// warhead-fraction-v1.
pub fn warhead_fill(t: &Table, fr: &Fractions) -> Option<Computed> {
    if !open_field(t, "warhead_mass") { return None; }
    let m = num(t, "mass")?;
    let (ratio, refs) = fr.get(warhead_family(t)?)?;
    if m <= 0.0 { return None; }
    let pct = (ratio * 1000.0).round() / 10.0;
    Some(Computed { text: None,
        field: "warhead_mass", value: round_sig(m * ratio), unit: "kg", model: MODELS[8].id, inputs: vec!["mass"],
        note: format!("{} % de la masse au lancement, moyenne des munitions de la même famille : {}", format!("{pct}").replace('.', ","), refs.join(", ")),
    })
}

fn cylinder(t: &Table, pubonly: bool) -> Option<f64> {
    let (d, l) = if pubonly { (pub_val(t, "diameter")?, pub_val(t, "length")?) } else { (num(t, "diameter")?, num(t, "length")?) };
    (d > 0.0 && l > 0.0).then(|| std::f64::consts::PI * d * d / 4.0 * l)
}

/// Mean density of the torpedoes with published mass and dimensions.
pub fn torpedo_density(munitions: &[(String, Table)]) -> Option<(f64, Vec<String>)> {
    let mut sum = 0.0;
    let mut keys = Vec::new();
    for (key, t) in munitions {
        if warhead_family(t) != Some("torpedo") { continue; }
        if let (Some(m), Some(v)) = (pub_val(t, "mass"), cylinder(t, true)) { sum += m / v; keys.push(key.clone()); }
    }
    (!keys.is_empty()).then(|| (sum / keys.len() as f64, keys))
}

/// torpedo-density-v1.
pub fn torpedo_mass(t: &Table, rho: &Option<(f64, Vec<String>)>) -> Option<Computed> {
    if warhead_family(t) != Some("torpedo") || !open_field(t, "mass") { return None; }
    let (rho, refs) = rho.as_ref()?;
    let v = cylinder(t, false)?;
    Some(Computed { text: None,
        field: "mass", value: round_sig(rho * v), unit: "kg", model: MODELS[9].id, inputs: vec!["diameter", "length"],
        note: format!("masse volumique moyenne {} kg/m³ des torpilles {}", rho.round(), refs.join(", ")),
    })
}

/// Geometric mean of HE fill / calibre^3 over the guns with a published fill.
pub fn shell_constant(guns: &[(String, Table)]) -> Option<(f64, Vec<String>)> {
    let mut logs = 0.0;
    let mut keys = Vec::new();
    for (key, t) in guns {
        if let (Some(e), Some(d)) = (pub_val(t, "shell_explosive_mass"), pub_val(t, "caliber")) && e > 0.0 && d > 0.0 {
            logs += math::log10(e / (d * d * d));
            keys.push(key.clone());
        }
    }
    (!keys.is_empty()).then(|| (math::pow(10.0, logs / keys.len() as f64), keys))
}

/// Calibre (m) under which a gun fires ball rounds without explosive (lot P10.106).
pub const SMALL_ARMS_CALIBER: f64 = 0.020;

/// small-arms-kinetic-v1: muzzle energy of a bullet in kg of TNT.
pub fn small_arms_energy(t: &Table) -> Option<Computed> {
    if !open_field(t, "round_energy_tnt") { return None; }
    let d = num(t, "caliber")?;
    if d >= SMALL_ARMS_CALIBER { return None; }
    let (m, v) = (num(t, "bullet_mass")?, num(t, "muzzle_velocity")?);
    let e = 0.5 * m * v * v;
    Some(Computed { text: None, field: "round_energy_tnt", value: round_sig(e / 4.184e6), unit: "kg", model: MODELS[45].id,
        inputs: vec!["bullet_mass", "muzzle_velocity"],
        note: format!("balle sans charge : énergie à la bouche {} kJ comptée en équivalent TNT (4,184 MJ/kg)", format!("{:.1}", e / 1000.0).replace('.', ",")) })
}

/// mg-average-v1: the template machine gun of a calibre (`template = "average"`, `template_caliber`).
pub fn mg_average(t: &Table, items: &[(String, Table)]) -> Vec<Computed> {
    let mut out = Vec::new();
    if t.get("template").and_then(Value::as_str) != Some("average") { return out; }
    let Some(cal) = t.get("template_caliber").and_then(Value::as_float) else { return out };
    let id = MODELS.iter().find(|m| m.id == "mg-average-v1").map(|m| m.id).unwrap_or("mg-average-v1");
    let pubs: Vec<&(String, Table)> = items.iter().filter(|(_, o)| o.get("template").is_none()
        && pub_val(o, "caliber").is_some_and(|c| (c - cal).abs() < 0.0006)).collect();
    if pubs.is_empty() { return out; }
    let list = pubs.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>().join(", ");
    if open_field(t, "caliber") {
        out.push(Computed { text: None, field: "caliber", value: cal, unit: "m", model: id, inputs: vec![], note: "calibre du gabarit".into() });
    }
    for (f, unit) in [("rate_of_fire", "Hz"), ("muzzle_velocity", "m/s"), ("range_max", "m"), ("bullet_mass", "kg"), ("mass", "kg"), ("ready_rounds", "1")] {
        let col: Vec<f64> = pubs.iter().filter_map(|(_, o)| pub_val(o, f)).collect();
        let n = col.len();
        if let Some(v) = median(col) && open_field(t, f) {
            let v = if f == "ready_rounds" { v.round() } else { round_sig(v) };
            out.push(Computed { text: None, field: f, value: v, unit, model: id, inputs: vec![], note: format!("médiane de {n} mitrailleuse(s) publiée(s) du calibre : {list}") });
        }
    }
    out
}

/// shell-fill-v1.
pub fn shell_fill(t: &Table, k: &Option<(f64, Vec<String>)>) -> Option<Computed> {
    if !open_field(t, "shell_explosive_mass") { return None; }
    let (k, refs) = k.as_ref()?;
    let d = num(t, "caliber")?;
    // A machine gun fires ball rounds, not shells (lot P10.106): small-arms-kinetic-v1.
    if d <= 0.0 || d < SMALL_ARMS_CALIBER { return None; }
    Some(Computed { text: None,
        field: "shell_explosive_mass", value: round_sig(k * d * d * d), unit: "kg", model: MODELS[10].id, inputs: vec!["caliber"],
        note: format!("obus explosif : k d³, k = {} kg/m³ tiré des charges publiées de {}", k.round(), refs.join(", ")),
    })
}

/// explosive-fraction-v1: explosive fill from the warhead mass and the family ratio.
pub fn explosive_fill(t: &Table, fr: &Fractions) -> Option<Computed> {
    if let Some(q) = t.get("explosive_mass").and_then(Value::as_table)
        && q.get("class").and_then(Value::as_str) != Some("C") { return None; }
    let w = num(t, "warhead_mass")?;
    let (ratio, refs) = fr.get(warhead_family(t)?)?;
    if w <= 0.0 { return None; }
    let pct = (ratio * 1000.0).round() / 10.0;
    Some(Computed { text: None,
        field: "explosive_mass",
        value: round_sig(w * ratio),
        unit: "kg",
        model: MODELS[7].id,
        inputs: vec!["warhead_mass"],
        note: format!("{} % de la charge, moyenne des charges publiées de la même famille : {}",
                      format!("{pct}").replace('.', ","), refs.join(", ")),
    })
}

/// tnt-equivalence-v1: factor of a munition (`gun` true for a gun's shell).
const RE_TABLE: [(&str, f64); 10] = [("TNT", 1.00), ("Composition B", 1.33), ("RDX", 1.60), ("HMX", 1.70), ("Octol", 1.54), ("Tritonal", 1.05),
    ("PBXN-109", 1.17), ("Torpex", 1.30), ("Composition A-5", 1.60), ("C-4", 1.34)];
pub fn tnt_factor(t: &Table, gun: bool) -> Option<Computed> {
    if !open_field(t, "tnt_factor") { return None; }
    if let Some((name, f)) = text(t, "explosive_type").and_then(|e| RE_TABLE.iter().find(|(n, _)| e.eq_ignore_ascii_case(n))) {
        return Some(Computed { text: None, field: "tnt_factor", value: *f, unit: "1", model: MODELS[22].id, inputs: vec!["explosive_type"],
            note: format!("efficacité relative publiée de l'explosif ({name})") });
    }
    let (f, why) = if gun {
        num(t, "shell_explosive_mass")?;
        return Some(Computed { text: None, field: "tnt_factor", value: 1.33, unit: "1", model: MODELS[22].id, inputs: vec!["shell_explosive_mass"],
            note: "obus explosif : chargement usuel en composition B".into() });
    } else {
        // Lot P10.112: a contact charge (explosive surface drone) carries an unpublished explosive.
        if t.get("kind").and_then(Value::as_str) == Some("contact-charge") {
            return Some(Computed { text: None, field: "tnt_factor", value: 1.0, unit: "1", model: MODELS[22].id, inputs: vec!["kind"],
                note: "charge de contact : explosif non publié, compté comme du TNT".into() });
        }
        match warhead_family(t)? {
            "torpedo" => (1.30, "torpille : explosif aluminisé usuel (type Torpex, HBX)"),
            "bomb" => (1.00, "bombe : charge comptée comme du TNT faute de type d'explosif publié"),
            _ => (1.17, "missile : explosif à liant polymère RDX et aluminium usuel (type PBXN-109)"),
        }
    };
    Some(Computed { text: None, field: "tnt_factor", value: f, unit: "1", model: MODELS[22].id, inputs: vec!["kind"], note: why.into() })
}

/// Registry 46.1, drop-tank-fuel-v1: fuel of a drop tank from its published volume (m3).
pub fn drop_tank_fuel(t: &Table) -> Option<Computed> {
    if t.get("kind").and_then(Value::as_str) != Some("drop-tank") || !open_field(t, "fuel_capacity") { return None; }
    let v = num(t, "fuel_volume")?;
    Some(Computed { text: None, field: "fuel_capacity", value: round_sig(v * 800.0), unit: "kg", model: "drop-tank-fuel-v1", inputs: vec!["fuel_volume"],
        note: format!("{:.0} l × 0,80 kg/l (carburéacteur)", v * 1000.0) })
}

/// Registry 46.1, drop-tank-mass-v1: mass empty of a drop tank from the fuel it holds.
pub fn drop_tank_mass(t: &Table) -> Option<Computed> {
    if t.get("kind").and_then(Value::as_str) != Some("drop-tank") || !open_field(t, "mass") { return None; }
    let f = num(t, "fuel_capacity")?;
    Some(Computed { text: None, field: "mass", value: round_sig(f * 0.12), unit: "kg", model: "drop-tank-mass-v1", inputs: vec!["fuel_capacity"],
        note: "12 % du carburant contenu (rapport du réservoir de 370 gallons du F-16)".into() })
}

/// sonar-ts-v1: target strength of a submarine.
fn sonar_ts(t: &Table) -> Option<Computed> {
    if !open_field(t, "target_strength") { return None; }
    Some(Computed { text: None, field: "target_strength", value: 25.0, unit: "dB", model: MODELS[20].id, inputs: vec!["category"],
        note: "indice de cible typique d'un sous-marin par le travers, même valeur pour tous les aspects (version 1)".into() })
}

/// rcs-ground-size-v1: cross-section of a ground vehicle.
const CAR_LENGTH: f64 = 4.5;
const CAR_RCS: f64 = 100.0;
fn rcs_ground(t: &Table) -> Vec<Computed> {
    if !open_field(t, "rcs_front") { return Vec::new(); }
    let Some(l) = num(t, "length").filter(|l| *l > 0.0) else { return Vec::new() };
    let v = round_sig(CAR_RCS * (l / CAR_LENGTH) * (l / CAR_LENGTH));
    let mut out = vec![Computed { text: None, field: "rcs_front", value: v, unit: "m2", model: MODELS[21].id,
        inputs: vec!["length"], note: "SER de face d'un véhicule terrestre d'après sa longueur (automobile : 100 m2 pour 4,5 m)".into() }];
    // Lot M28 (point 1.5): the other aspects (rcs-aspect-v1).
    out.extend(rcs_aspects(t, v, "rcs_front", &GROUND_ASPECT, "SER de face", true));
    out
}

/// fuel-useful-load-v1: internal fuel of a small drone.
fn fuel_useful_load(t: &Table) -> Option<Computed> {
    if t.get("category").and_then(Value::as_str) != Some("tactical-drone") || !open_field(t, "fuel_internal") { return None; }
    // A published tank volume is better evidence: fuel-volume-v1 takes precedence.
    if pub_val(t, "fuel_volume").is_some() && text(t, "fuel_type").is_some() { return None; }
    let f = pub_val(t, "mass_max")? - pub_val(t, "mass_empty")?;
    if f <= 0.0 { return None; }
    Some(Computed { text: None, field: "fuel_internal", value: round_sig(f), unit: "kg", model: MODELS[17].id, inputs: vec!["mass_max", "mass_empty"],
        note: "charge utile entière, configuration de convoyage sans charge".into() })
}

/// fuel-volume-v1: internal fuel from the published tank volume and fuel type (lot P10.88).
fn fuel_volume(t: &Table) -> Option<Computed> {
    if !open_field(t, "fuel_internal") { return None; }
    let v = pub_val(t, "fuel_volume")?;
    let ft = text(t, "fuel_type")?;
    let (rho, name) = if ft.contains("gasoline") || ft.contains("avgas") { (720.0, "essence, 0,72 kg/L") }
        else if ft.contains("kerosene") || ft.contains("jet") { (800.0, "kérosène, 0,80 kg/L") } else { return None };
    Some(Computed { text: None, field: "fuel_internal", value: round_sig(v * rho), unit: "kg", model: "fuel-volume-v1", inputs: vec!["fuel_volume", "fuel_type"],
        note: format!("volume publié × masse volumique usuelle ({name})") })
}

/// endurance-from-range-v1: endurance of a turboprop transport from its ferry range and cruise
/// speed (lot P10.98).
fn endurance_from_range(t: &Table) -> Option<Computed> {
    if !matches!(t.get("category")?.as_str()?, "transport" | "bomber") || !open_field(t, "endurance") { return None; }
    let e = pub_val(t, "range_ferry")? / pub_val(t, "speed_cruise")?;
    Some(Computed { text: None, field: "endurance", value: round_sig(e), unit: "s", model: "endurance-from-range-v1", inputs: vec!["range_ferry", "speed_cruise"],
        note: "distance de convoyage / vitesse de croisière (débit d attente pris égal au débit de croisière)".into() })
}

/// endurance-range-v1: ferry range of a drone from its endurance and cruise speed (lot P10.88).
fn endurance_range(t: &Table) -> Option<Computed> {
    let cat = t.get("category")?.as_str()?;
    if !DRONE_CATEGORIES.contains(&cat) || !open_field(t, "range_ferry") { return None; }
    let d = pub_val(t, "endurance")? * pub_val(t, "speed_cruise")?;
    Some(Computed { text: None, field: "range_ferry", value: round_sig(d), unit: "m", model: "endurance-range-v1", inputs: vec!["endurance", "speed_cruise"],
        note: "endurance × vitesse de croisière publiées, sans montée ni réserve".into() })
}

/// load-factor-category-v1: limit load factor of a transport-category airframe.
fn load_factor_category(t: &Table) -> Option<Computed> {
    let cat = t.get("category")?.as_str()?;
    if !TRANSPORT_AIRFRAMES.contains(&cat) || !open_field(t, "load_factor_max") { return None; }
    let w_lb = pub_val(t, "mass_max")? / 0.453_592_37;
    let n = (2.1 + 24000.0 / (w_lb + 10000.0)).clamp(2.5, 3.8);
    Some(Computed { text: None,
        field: "load_factor_max",
        value: (n * 100.0).round() / 100.0,
        unit: "1",
        model: MODELS[11].id,
        inputs: vec!["category", "mass_max"],
        note: "facteur de charge limite de manœuvre de la catégorie transport (FAR/CS 25.337), cellule dérivée d'un avion de ligne ou d'affaires".into(),
    })
}

/// What the cross-object models read from the other files of the repository.
#[derive(Default)]
pub struct Context {
    /// Platforms by full key (`dbs:<ns>:<key>`), with their folder.
    pub platforms: std::collections::BTreeMap<String, (String, Table)>,
    /// Engines by full key.
    pub engines: std::collections::BTreeMap<String, Table>,
    /// Sensors.
    pub sensors: Vec<Table>,
    /// Full keys of the decoy munitions (kinds chaff, flare, acoustic-decoy).
    pub decoys: std::collections::BTreeSet<String>,
    /// Munitions (lot P10.115: published seeker ranges).
    pub munitions: Vec<Table>,
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() { return None; }
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    Some(if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 })
}

fn geo_mean(v: &[f64]) -> Option<f64> {
    if v.is_empty() { return None; }
    Some(math::exp(v.iter().map(|x| math::ln(*x)).sum::<f64>() / v.len() as f64))
}

/// Plain or traced text field (a traced one must be published).
fn label<'a>(t: &'a Table, field: &str) -> Option<&'a str> {
    match t.get(field)? { Value::String(s) => Some(s), Value::Table(_) => text(t, field), _ => None }
}

/// Published hull side protection of a vehicle, RHA equivalent (steel, aluminium, or threat stopped).
fn side_rha(o: &Table) -> Option<f64> {
    if let Some(p) = pub_val(o, "threat_hull_side") {
        return Some(p / math::cos(pub_val(o, "threat_angle_hull_side").unwrap_or(0.0)));
    }
    let s = pub_val(o, "steel_hull_side");
    let a = pub_val(o, "aluminium_hull_side");
    if s.is_none() && a.is_none() { return pub_val(o, "armour_hull_side"); }
    Some(s.unwrap_or(0.0) + 0.344 * a.unwrap_or(0.0))
}

/// side-category-v1.
fn side_category(t: &Table, ctx: &Context) -> Option<Computed> {
    if !open_field(t, "armour_hull_side") { return None; }
    if ["steel_hull_side", "aluminium_hull_side", "threat_hull_side"].iter().any(|f| t.contains_key(*f)) { return None; }
    let cat = t.get("category")?.as_str()?;
    if !matches!(cat, "main-battle-tank" | "infantry-fighting-vehicle" | "armoured-personnel-carrier" | "self-propelled-artillery") { return None; }
    let me = t.get("key")?.as_str()?;
    let sides: Vec<f64> = ctx.platforms.values().filter(|(f, o)| f == "platforms/ground" && o.get("category").and_then(Value::as_str) == Some(cat)
        && o.get("key").and_then(Value::as_str) != Some(me)).filter_map(|(_, o)| side_rha(o)).collect();
    let n = sides.len();
    let v = median(sides)?;
    Some(Computed { text: None, field: "armour_hull_side", value: (v * 1e4).round() / 1e4, unit: "m", model: MODELS[28].id, inputs: vec!["category"],
        note: format!("médiane des protections latérales publiées de {n} véhicule(s) de la même catégorie") })
}

/// Other submarines of the repository with published values for all the given fields.
fn other_subs<'a>(t: &Table, ctx: &'a Context, fields: &[&str]) -> Vec<&'a Table> {
    let me = t.get("key").and_then(Value::as_str);
    ctx.platforms.values().filter(|(f, o)| f == "platforms/subsurface" && o.get("key").and_then(Value::as_str) != me
        && fields.iter().all(|x| pub_val(o, x).is_some())).map(|(_, o)| o).collect()
}

/// Category of the unmanned underwater vehicles (lot P17).
pub const UUV_CATEGORY: &str = "unmanned-underwater-vehicle";
fn is_uuv(t: &Table) -> bool { t.get("category").and_then(Value::as_str) == Some(UUV_CATEGORY) }

/// Multirotor categories of rcs-small-uav-v1 (`length` is the motor-to-motor diagonal).
pub const MULTIROTOR_CATEGORIES: [&str; 3] = ["fpv-drone", "multirotor-bomber", "multirotor-interceptor-drone"];
/// Fixed-wing categories of rcs-small-uav-v1, up to SMALL_UAV_MASS.
const SMALL_FIXED_WING_CATEGORIES: [&str; 2] = ["tactical-drone", "interceptor-drone"];
/// Upper mass (kg) of a small drone: 55 lb, upper bound of groups 1 and 2 of the US DoD classification.
pub const SMALL_UAV_MASS: f64 = 25.0;
/// rcs-small-uav-v1 coefficients (m2 per m2 of length or span).
const RCS_MULTIROTOR_K: f64 = 0.18;
const RCS_FIXED_WING_K: f64 = 0.0045;

fn category(t: &Table) -> &str { t.get("category").and_then(Value::as_str).unwrap_or("") }

/// rcs-small-uav-v1 (lot P17, point 24.21): `None` when the platform is not a small drone (or lacks
/// its input), rcs-air-size-v1 then applies.
fn rcs_small_uav(t: &Table) -> Option<Computed> {
    let cat = category(t);
    let (v, input, note) = if MULTIROTOR_CATEGORIES.contains(&cat) {
        let l = num(t, "length").filter(|l| *l > 0.0)?;
        (RCS_MULTIROTOR_K * math::sq(l), "length", "multirotor : 0,18 × diagonale², moyenne sur l'azimut mesurée en bande X (Sedivy et Nemec, OTAN STO-MP-MSG-SET-183)")
    } else if SMALL_FIXED_WING_CATEGORIES.contains(&cat) && num(t, "mass_max").is_some_and(|m| m <= SMALL_UAV_MASS) {
        let b = num(t, "span").filter(|b| *b > 0.0)?;
        (RCS_FIXED_WING_K * math::sq(b), "span", "voilure fixe de 25 kg au plus : 0,0045 × envergure², calée sur le Pelikan Gama 2100 mesuré en bande X (Sedivy et Nemec, OTAN STO-MP-MSG-SET-183)")
    } else { return None };
    let inputs = if input == "span" { vec!["span", "mass_max"] } else { vec!["length"] };
    Some(Computed { text: None, field: "rcs_front", value: round_sig(v), unit: "m2", model: MODELS[62].id, inputs, note: note.into() })
}

/// The platform declares a battery-electric propulsion (`propulsion = "electric"`, simple text or
/// a traced text value).
pub fn is_electric(t: &Table) -> bool {
    match t.get("propulsion") {
        Some(Value::String(s)) => s == "electric",
        Some(Value::Table(q)) => q.get("value").and_then(Value::as_str) == Some("electric"),
        _ => false,
    }
}

/// air-battery-v1 hypotheses: lift-to-drag ratio, propeller and motor efficiencies, cell energy (J/kg).
pub const AIR_LD: f64 = 10.0;
/// Equivalent lift-to-drag ratio (weight x speed / power) of a multirotor in forward flight
/// (point 26.64): its rotors carry the weight, at a figure of merit far below a wing's finesse.
pub const AIR_LD_MULTIROTOR: f64 = 4.0;

/// Lift-to-drag ratio of air-battery-v1 for this platform: multirotor or fixed wing.
fn air_ld(t: &Table) -> f64 { if MULTIROTOR_CATEGORIES.contains(&category(t)) { AIR_LD_MULTIROTOR } else { AIR_LD } }
pub const AIR_ETA_PROP: f64 = 0.7;
pub const AIR_ETA_MOTOR: f64 = 0.85;
pub const AIR_CELL_J_PER_KG: f64 = 250.0 * 3600.0;
/// Loiter speed share of perf-propeller-v1 (and of perf-electric-v1).
pub const LOITER_SHARE: f64 = 0.45;

/// air-battery-v1 (lot P17, point 24.7).
fn air_battery(t: &Table) -> Option<Computed> {
    if !is_electric(t) || !open_field(t, "battery_energy") { return None; }
    let (m, vmax, e) = (num(t, "mass_max")?, num(t, "speed_max")?, num(t, "endurance")?);
    if m <= 0.0 || vmax <= 0.0 || e <= 0.0 { return None; }
    let vl = LOITER_SHARE * vmax;
    let ld = air_ld(t);
    let p = m * storm_core::flight::G * vl / (ld * AIR_ETA_PROP * AIR_ETA_MOTOR);
    let energy = e * p;
    let cells = energy / AIR_CELL_J_PER_KG;
    if cells > 0.5 * m { return None; }
    Some(Computed { text: None, field: "battery_energy", value: round_sig(energy), unit: "J", model: MODELS[63].id, inputs: vec!["mass_max", "speed_max", "endurance"],
        note: format!("{:.0} Wh : {:.0} W à la vitesse d'attente de {:.0} km/h pendant l'endurance publiée ({}, rendement 0,7 × 0,85), soit {} kg d'éléments à 250 Wh/kg ({:.0} % de la masse au décollage)",
            energy / 3600.0, p, vl * 3.6, if ld == AIR_LD { "finesse 10" } else { "multirotor, finesse équivalente 4" }, format!("{cells:.1}").replace('.', ","), 100.0 * cells / m) })
}

/// Electric aircraft whose published endurance a battery cannot give (air-battery-v1 refuses them):
/// (mass of cells needed, kg), for the reports.
pub fn air_battery_refused(t: &Table) -> Option<f64> {
    if !is_electric(t) || !open_field(t, "battery_energy") { return None; }
    let (m, vmax, e) = (num(t, "mass_max")?, num(t, "speed_max")?, num(t, "endurance")?);
    let cells = e * m * storm_core::flight::G * LOITER_SHARE * vmax / (air_ld(t) * AIR_ETA_PROP * AIR_ETA_MOTOR) / AIR_CELL_J_PER_KG;
    (cells > 0.5 * m).then_some(cells)
}

/// uuv-battery-v1 (lot P17, point 24.8).
fn uuv_battery(t: &Table) -> Option<Computed> {
    if !open_field(t, "battery_energy") { return None; }
    let i = storm_core::uuv::UuvInputs { diameter: pub_val(t, "beam")?, v_max: pub_val(t, "speed_max_submerged")?,
        range: pub_val(t, "range_submerged"), endurance: pub_val(t, "endurance"), speed: pub_val(t, "range_submerged_speed"), energy: None };
    let p = storm_core::uuv::UuvPlant::fit(&i).ok()?;
    let mut inputs = vec!["beam", "speed_max_submerged"];
    if i.range.is_some() { inputs.push("range_submerged"); }
    if i.endurance.is_some() { inputs.push("endurance"); }
    if i.speed.is_some() { inputs.push("range_submerged_speed"); }
    let kn = |v: f64| v / 0.514_444;
    let run = if i.speed.is_some() { format!("course publiée à {:.1} nœuds", kn(p.v_ref)) }
        else if i.range.is_some() && i.endurance.is_some() { format!("course publiée à {:.1} nœuds (distance / endurance)", kn(p.v_ref)) }
        else { format!("vitesse de la course supposée aux deux tiers de la vitesse maximale ({:.1} nœuds)", kn(p.v_ref)) };
    Some(Computed { text: None, field: "battery_energy", value: round_sig(p.energy), unit: "J", model: MODELS[60].id, inputs,
        note: format!("{:.2} kWh : {run}, propulsion {:.0} W et charge de servitude {:.0} W ; vitesse économique {:.1} nœuds",
            p.energy / 3.6e6, p.propulsion(p.v_ref), p.hotel, kn(p.v_eco())) })
}

/// uuv-target-strength-v1 (lot P17, point 24.8).
fn uuv_target_strength(t: &Table, ctx: &Context) -> Option<Computed> {
    if !open_field(t, "target_strength") { return None; }
    let size = |o: &Table| -> Option<f64> { let (l, b) = (pub_val(o, "length")?, pub_val(o, "beam")?); (l > 0.0 && b > 0.0).then_some(0.5 * b * l * l) };
    let mine = size(t)?;
    let refs: Vec<&Table> = other_subs(t, ctx, &["length", "beam"]).into_iter().filter(|o| !is_uuv(o)).collect();
    let mean = geo_mean(&refs.iter().filter_map(|o| size(o)).collect::<Vec<_>>())?;
    let ts = 25.0 + 10.0 * math::log10(mine / mean);
    Some(Computed { text: None, field: "target_strength", value: (ts * 10.0).round() / 10.0, unit: "dB", model: MODELS[61].id, inputs: vec!["length", "beam"],
        note: format!("écho par le travers d'un cylindre (a L²), rapporté aux 25 dB du sous-marin type ({} sous-marins habités, a L² moyen {:.0} m³)", refs.len(), mean) })
}

/// admiralty-power-v1.
fn admiralty_power(t: &Table, ctx: &Context) -> Option<Computed> {
    if !open_field(t, "power") { return None; }
    let (d, v) = (pub_val(t, "displacement_submerged")? / 1000.0, pub_val(t, "speed_max_submerged")?);
    let coef = |o: &Table| -> Option<f64> {
        let (d, v, p) = (pub_val(o, "displacement_submerged")? / 1000.0, pub_val(o, "speed_max_submerged")?, pub_val(o, "power")?);
        (p > 0.0).then(|| math::pow(d, 2.0 / 3.0) * v * v * v / p)
    };
    let refs = other_subs(t, ctx, &["displacement_submerged", "speed_max_submerged", "power"]);
    let cs: Vec<f64> = refs.iter().filter_map(|o| coef(o)).collect();
    let c = geo_mean(&cs)?;
    let names: Vec<&str> = refs.iter().filter_map(|o| o.get("key").and_then(Value::as_str)).collect();
    Some(Computed { text: None, field: "power", value: round_sig(math::pow(d, 2.0 / 3.0) * v * v * v / c), unit: "W", model: MODELS[29].id,
        inputs: vec!["displacement_submerged", "speed_max_submerged"],
        note: format!("coefficient de l'Amirauté, moyenne géométrique des sous-marins {}", names.join(", ")) })
}

/// aip-reserve-v1 (registry 27.9): store of the air-independent plant.
fn aip_reserve(t: &Table) -> Option<Computed> {
    if !open_field(t, "aip_energy") || !t.contains_key("aip_type") { return None; }
    let (p, vmax, va, te) = (num(t, "power")?, num(t, "speed_max_submerged")?, num(t, "aip_speed")?, num(t, "aip_endurance")?);
    if p <= 0.0 || vmax <= 0.0 || va <= 0.0 || te <= 0.0 { return None; }
    let w = p * math::pow(va / vmax, 3.0);
    Some(Computed { text: None, field: "aip_energy", value: round_sig(w * te), unit: "J", model: MODELS[66].id,
        inputs: vec!["power", "speed_max_submerged", "aip_speed", "aip_endurance"],
        note: format!("puissance de propulsion à la vitesse sous AIP par la loi du cube ({:.0} kW) × endurance sous AIP ({} jours) ; réserve du modèle, pas l'énergie de l'oxygène et du combustible emportés",
            w / 1000.0, format!("{:.1}", te / 86_400.0).replace('.', ",")) })
}

/// snorkel-range-v1.
fn snorkel_range(t: &Table, ctx: &Context) -> Vec<Computed> {
    let mut out = Vec::new();
    // Registry 30.2: a nuclear submarine (category ssn or ssbn, or propulsion "nuclear") has one
    // reactor plant in the engine; a snorkel range would never be read.
    let nuclear = matches!(t.get("category").and_then(Value::as_str), Some("ssn" | "ssbn"))
        || t.get("propulsion").and_then(|q| q.get("value")).and_then(Value::as_str) == Some("nuclear");
    if nuclear { return out; }
    if open_field(t, "range_snorkel") && let Some(d) = pub_val(t, "displacement_submerged") {
        let refs = other_subs(t, ctx, &["range_snorkel", "displacement_submerged"]);
        let per: Vec<f64> = refs.iter().filter_map(|o| Some(pub_val(o, "range_snorkel")? / pub_val(o, "displacement_submerged")?)).collect();
        let names: Vec<&str> = refs.iter().filter_map(|o| o.get("key").and_then(Value::as_str)).collect();
        if let Some(k) = geo_mean(&per) {
            out.push(Computed { text: None, field: "range_snorkel", value: round_sig(k * d), unit: "m", model: MODELS[30].id, inputs: vec!["displacement_submerged"],
                note: format!("distance par tonne de déplacement en plongée, moyenne géométrique des sous-marins {}", names.join(", ")) });
        }
    }
    if open_field(t, "range_snorkel_speed") && !t.contains_key("speed_snorkel") {
        let refs = other_subs(t, ctx, &["range_snorkel_speed"]);
        let v: Vec<f64> = refs.iter().filter_map(|o| pub_val(o, "range_snorkel_speed")).collect();
        if !v.is_empty() {
            let names: Vec<&str> = refs.iter().filter_map(|o| o.get("key").and_then(Value::as_str)).collect();
            out.push(Computed { text: None, field: "range_snorkel_speed", value: (v.iter().sum::<f64>() / v.len() as f64 * 100.0).round() / 100.0, unit: "m/s",
                model: MODELS[30].id, inputs: vec![], note: format!("moyenne des vitesses au schnorchel publiées de {}", names.join(", ")) });
        }
    }
    out
}

/// crew-category-v1.
fn crew_category(t: &Table, ctx: &Context) -> Option<Computed> {
    if !open_field(t, "crew") { return None; }
    let cat = t.get("category")?.as_str()?;
    let me = t.get("key")?.as_str()?;
    let crews: Vec<f64> = ctx.platforms.values().filter(|(f, o)| f == "platforms/ground" && o.get("category").and_then(Value::as_str) == Some(cat)
        && o.get("key").and_then(Value::as_str) != Some(me)).filter_map(|(_, o)| pub_val(o, "crew")).collect();
    let n = crews.len();
    Some(Computed { text: None, field: "crew", value: median(crews)?.round(), unit: "persons", model: MODELS[12].id, inputs: vec!["category"],
        note: format!("médiane des équipages publiés de {n} véhicule(s) de la même catégorie") })
}

/// Chassis of the GM series (gm-chassis-v1): mass and road speed.
const GM_CHASSIS_KG: f64 = 24000.0;
const GM_PAYLOAD_KG: f64 = 11500.0;
const GM_SPEED: f64 = 65.0 / 3.6;
fn gm_chassis(t: &Table, ctx: &Context) -> Vec<Computed> {
    let mut out = Vec::new();
    let Some(ch) = label(t, "chassis").filter(|c| c.starts_with("GM-")) else { return out };
    let me = t.get("key").and_then(Value::as_str).unwrap_or_default();
    if open_field(t, "mass_combat") {
        out.push(Computed { text: None, field: "mass_combat", value: GM_CHASSIS_KG + GM_PAYLOAD_KG, unit: "kg", model: MODELS[13].id, inputs: vec!["chassis"],
            note: format!("châssis {ch} de la série GM : masse du châssis et charge utile nominale, borne haute d'un véhicule entièrement équipé") });
    }
    if open_field(t, "speed_max_road") {
        let same: Vec<f64> = ctx.platforms.values().filter(|(_, o)| o.get("key").and_then(Value::as_str) != Some(me)
            && label(o, "chassis").is_some_and(|c| c.starts_with("GM-"))).filter_map(|(_, o)| pub_val(o, "speed_max_road")).collect();
        let (v, note) = match geo_mean(&same) {
            Some(v) => (v, format!("vitesse sur route publiée de {} autre(s) véhicule(s) sur châssis GM", same.len())),
            None => (GM_SPEED, "vitesse maximale de la série GM, 65 km/h".to_string()),
        };
        out.push(Computed { text: None, field: "speed_max_road", value: (v * 100.0).round() / 100.0, unit: "m/s", model: MODELS[13].id, inputs: vec!["chassis"], note });
    }
    out
}

fn first_engine(t: &Table) -> Option<&str> {
    t.get("engine")?.as_array()?.first()?.as_table()?.get("key")?.as_str()
}

/// same-airframe-v1: range of a re-engined variant.
fn same_airframe(t: &Table, ctx: &Context) -> Option<Computed> {
    if !open_field(t, "range_internal_altitude") { return None; }
    let refk = label(t, "airframe")?;
    let (_, r) = ctx.platforms.get(refk)?;
    let range = pub_val(r, "range_internal_altitude")?;
    let sfc_ref = num(ctx.engines.get(first_engine(r)?)?, "sfc_dry")?;
    let sfc = num(ctx.engines.get(first_engine(t)?)?, "sfc_dry")?;
    if sfc <= 0.0 { return None; }
    let v = range * sfc_ref / sfc;
    Some(Computed { text: None, field: "range_internal_altitude", value: (v / 1000.0).round() * 1000.0, unit: "m", model: MODELS[14].id,
        inputs: vec!["airframe", "engine"], note: format!("distance publiée de {refk} corrigée du rapport des consommations spécifiques à sec, arrondie au km") })
}

/// airframe-family-speed-v1.
fn family_speed(t: &Table, ctx: &Context) -> Option<Computed> {
    if !open_field(t, "speed_max_sea_level") || t.get("category").and_then(Value::as_str) != Some("fighter") { return None; }
    let fam = t.get("nato")?.as_str()?.split('-').next()?;
    let me = t.get("key")?.as_str()?;
    let v: Vec<f64> = ctx.platforms.values().filter(|(f, o)| f == "platforms/air" && o.get("category").and_then(Value::as_str) == Some("fighter")
        && o.get("key").and_then(Value::as_str) != Some(me)
        && o.get("nato").and_then(Value::as_str).and_then(|n| n.split('-').next()) == Some(fam)).filter_map(|(_, o)| pub_val(o, "speed_max_sea_level")).collect();
    let n = v.len();
    Some(Computed { text: None, field: "speed_max_sea_level", value: (geo_mean(&v)? * 100.0).round() / 100.0, unit: "m/s", model: MODELS[15].id,
        inputs: vec!["nato", "category"], note: format!("moyenne des vitesses au niveau de la mer publiées de {n} chasseur(s) de la famille {fam}") })
}

/// radar-family-v1: range and band of an airborne fire-control radar.
const FIRE_CONTROL: &str = "radar-airborne-fire-control";
fn radar_family(t: &Table, ctx: &Context) -> Vec<Computed> {
    let mut out = Vec::new();
    if t.get("kind").and_then(Value::as_str) != Some(FIRE_CONTROL) { return out; }
    let peers: Vec<&Table> = ctx.sensors.iter().filter(|o| o.get("kind").and_then(Value::as_str) == Some(FIRE_CONTROL)).collect();
    if open_field(t, "range_max") && !t.contains_key("range_ref_rcs") {
        let r: Vec<f64> = peers.iter().filter_map(|o| num(o, "range_1m2")).collect();
        if let Some(v) = geo_mean(&r) {
            let v = (v / 1000.0).round() * 1000.0;
            let note = format!("moyenne des portées contre 1 m2 de {} radars de conduite de tir aéroportés, arrondie au km", r.len());
            out.push(Computed { text: None, field: "range_max", value: v, unit: "m", model: MODELS[16].id, inputs: vec!["kind"], note: format!("{note} ; cible de 1 m2") });
            out.push(Computed { text: None, field: "range_1m2", value: v, unit: "m", model: MODELS[16].id, inputs: vec!["kind"], note });
        }
    }
    if open_field(t, "band") {
        let mut counts: std::collections::BTreeMap<&str, usize> = Default::default();
        for b in peers.iter().filter_map(|o| text(o, "band")) { *counts.entry(b).or_default() += 1; }
        if let Some((b, n)) = counts.iter().max_by_key(|(b, n)| (**n, std::cmp::Reverse(**b))) {
            out.push(Computed { text: Some(b.to_string()), field: "band", value: 0.0, unit: "", model: MODELS[16].id, inputs: vec!["kind"],
                note: format!("bande publiée la plus fréquente ({n} sur {}) des radars de conduite de tir aéroportés", counts.values().sum::<usize>()) });
        }
    }
    out
}

/// radar-gain-v1: range of an upgrade from its baseline and published gain.
fn radar_gain(t: &Table) -> Option<Computed> {
    if !open_field(t, "range_max") { return None; }
    let (b, g) = (pub_val(t, "range_max_baseline")?, pub_val(t, "range_gain")?);
    Some(Computed { text: None, field: "range_max", value: (b * g / 100.0).round() * 100.0, unit: "m", model: MODELS[47].id,
        inputs: vec!["range_max_baseline", "range_gain"], note: format!("portée de la version de base ({:.0} km) × gain publié de la version ({g})", b / 1000.0) })
}

fn is_aesa(t: &Table) -> bool { text(t, "technology").is_some_and(|x| x.contains("AESA")) }

/// radar-aperture-v1: range of an AESA fire-control radar from its module count.
fn radar_aperture(t: &Table, ctx: &Context) -> Vec<Computed> {
    let mut out = Vec::new();
    if t.get("kind").and_then(Value::as_str) != Some(FIRE_CONTROL) || !is_aesa(t) || !open_field(t, "range_max") || t.contains_key("range_ref_rcs") { return out; }
    let Some(n) = pub_val(t, "radiating_elements") else { return out };
    let peers: Vec<(String, f64)> = ctx.sensors.iter().filter(|o| o.get("kind").and_then(Value::as_str) == Some(FIRE_CONTROL) && is_aesa(o)
            && o.get("range_ref_rcs").is_some() && !open_field(o, "range_max"))
        .filter_map(|o| Some((o.get("key")?.as_str()?.to_string(), num(o, "range_1m2")? / math::pow(pub_val(o, "radiating_elements")?, 0.75)))).collect();
    let k: Vec<f64> = peers.iter().map(|p| p.1).collect();
    let Some(k) = geo_mean(&k) else { return out };
    let v = (k * math::pow(n, 0.75) / 1000.0).round() * 1000.0;
    let names: Vec<&str> = peers.iter().map(|p| p.0.as_str()).collect();
    let note = format!("{n:.0} modules ; K = {:.3} m par module^(3/4), moyenne de {} radar(s) AESA publiés ({}) ; arrondie au km", k, peers.len(), names.join(", "));
    out.push(Computed { text: None, field: "range_max", value: v, unit: "m", model: MODELS[48].id, inputs: vec!["radiating_elements", "technology"], note: format!("{note} ; cible de 1 m2") });
    out.push(Computed { text: None, field: "range_1m2", value: v, unit: "m", model: MODELS[48].id, inputs: vec!["radiating_elements", "technology"], note });
    out
}

/// Target family of an active radar seeker: aircraft for air-to-air missiles, ships for the others.
fn seeker_family(t: &Table) -> Option<bool> {
    let kind = t.get("kind")?.as_str()?;
    let (g, _) = crate::weapons::guidance(kind, text(t, "guidance"));
    (g == storm_data::Guidance::ActiveRadar).then_some(kind == "air-to-air-missile")
}

/// seeker-aperture-v1: acquisition range of an active radar seeker from the missile's diameter.
fn seeker_aperture(t: &Table, ctx: &Context) -> Option<Computed> {
    if !open_field(t, "seeker_range") { return None; }
    let air = seeker_family(t)?;
    let d = pub_val(t, "diameter")?;
    let peers: Vec<(String, f64)> = ctx.munitions.iter().filter(|o| seeker_family(o) == Some(air))
        .filter_map(|o| Some((o.get("key")?.as_str()?.to_string(), pub_val(o, "seeker_range")? / pub_val(o, "diameter")?))).collect();
    let k: Vec<f64> = peers.iter().map(|p| p.1).collect();
    let k = geo_mean(&k)?;
    let mut v = (k * d / 100.0).round() * 100.0;
    let cap = num(t, "range_max").unwrap_or(f64::INFINITY);
    let capped = v > cap;
    if capped { v = cap; }
    let names: Vec<&str> = peers.iter().map(|p| p.0.as_str()).collect();
    Some(Computed { text: None, field: "seeker_range", value: v, unit: "m", model: MODELS[49].id, inputs: vec!["diameter", "guidance"],
        note: format!("diamètre {:.0} mm × {:.1} km par mètre, moyenne des autodirecteurs radar actifs publiés ({}) contre {}{}", d * 1000.0, k / 1000.0,
            names.join(", "), if air { "un aéronef" } else { "un navire" }, if capped { " ; bornée à la portée du missile" } else { "" }) })
}

/// asm-min-range-v1: minimum range of an anti-ship missile from the published ones.
fn asm_min_range(t: &Table, ctx: &Context) -> Option<Computed> {
    if t.get("kind").and_then(Value::as_str) != Some("anti-ship-missile") || !open_field(t, "range_min") { return None; }
    let peers: Vec<(String, f64)> = ctx.munitions.iter().filter(|o| o.get("kind").and_then(Value::as_str) == Some("anti-ship-missile"))
        .filter_map(|o| Some((o.get("key")?.as_str()?.to_string(), pub_val(o, "range_min")?))).collect();
    let v = median(peers.iter().map(|p| p.1).collect())?;
    let v = (v / 100.0).round() * 100.0;
    let names: Vec<&str> = peers.iter().map(|p| p.0.as_str()).collect();
    Some(Computed { text: None, field: "range_min", value: v, unit: "m", model: MODELS[59].id, inputs: vec!["kind"],
        note: format!("médiane des portées minimales publiées de {} missile(s) antinavire(s) ({})", peers.len(), names.join(", ")) })
}

/// True when the field may receive a computed value, an analogy (E) included.
fn replaceable(t: &Table, f: &str) -> bool {
    open_field(t, f) || t.get(f).and_then(Value::as_table).and_then(|q| q.get("class")).and_then(Value::as_str) == Some("E")
}

/// turbofan-family-v1.
const AB_TURBOFAN: &str = "turbofan-afterburning";
fn turbofan_family(t: &Table, ctx: &Context) -> Vec<Computed> {
    let mut out = Vec::new();
    // Lot P10.98: a turbofan without afterburner takes the dry consumption of its own family.
    if t.get("kind").and_then(Value::as_str) == Some("turbofan") {
        if replaceable(t, "sfc_dry") {
            let peers: Vec<f64> = ctx.engines.values().filter(|e| e.get("kind").and_then(Value::as_str) == Some("turbofan")).filter_map(|e| pub_val(e, "sfc_dry")).collect();
            if let Some(m) = geo_mean(&peers) {
                out.push(Computed { text: None, field: "sfc_dry", value: round_sig(m), unit: "kg/(N.s)", model: MODELS[18].id, inputs: vec!["kind"],
                    note: format!("moyenne géométrique des consommations spécifiques à sec publiées de {} turbofans sans postcombustion", peers.len()) });
            }
        }
        return out;
    }
    if t.get("kind").and_then(Value::as_str) != Some(AB_TURBOFAN) { return out; }
    let peers: Vec<&Table> = ctx.engines.values().filter(|e| e.get("kind").and_then(Value::as_str) == Some(AB_TURBOFAN)).collect();
    for (field, label) in [("sfc_dry", "à sec"), ("sfc_afterburner", "avec postcombustion")] {
        if !replaceable(t, field) { continue; }
        let v: Vec<f64> = peers.iter().filter_map(|e| pub_val(e, field)).collect();
        if let Some(m) = geo_mean(&v) {
            out.push(Computed { text: None, field, value: round_sig(m), unit: "kg/(N.s)", model: MODELS[18].id, inputs: vec!["kind"],
                note: format!("moyenne des consommations spécifiques {label} publiées de {} turbofans à postcombustion", v.len()) });
        }
    }
    if replaceable(t, "thrust_dry") && let Some(ab) = pub_val(t, "thrust_afterburner") {
        let r: Vec<f64> = peers.iter().filter_map(|e| Some(pub_val(e, "thrust_dry")? / pub_val(e, "thrust_afterburner")?)).collect();
        if let Some(m) = geo_mean(&r) {
            out.push(Computed { text: None, field: "thrust_dry", value: round_sig(ab * m), unit: "N", model: MODELS[18].id, inputs: vec!["kind", "thrust_afterburner"],
                note: format!("poussée avec postcombustion × rapport moyen sec / postcombustion ({m:.3}) de {} turbofans publiés", r.len()) });
        }
    }
    out
}

/// turbojet-family-v1.
fn turbojet_family(t: &Table, ctx: &Context) -> Option<Computed> {
    let jet = |e: &Table| e.get("kind").and_then(Value::as_str).is_some_and(|k| k.starts_with("turbojet"));
    if !jet(t) || !replaceable(t, "sfc_dry") { return None; }
    let v: Vec<f64> = ctx.engines.values().filter(|e| jet(e)).filter_map(|e| pub_val(e, "sfc_dry")).collect();
    let m = geo_mean(&v)?;
    Some(Computed { text: None, field: "sfc_dry", value: round_sig(m), unit: "kg/(N.s)", model: MODELS[35].id, inputs: vec!["kind"],
        note: format!("moyenne des consommations spécifiques à sec publiées de {} turboréacteur(s)", v.len()) })
}

/// variant-structure-v1.
fn variant_structure(t: &Table, ctx: &Context, link: &str, fields: &[(&'static str, &'static str)]) -> Vec<Computed> {
    let mut out = Vec::new();
    let Some(refk) = label(t, link) else { return out };
    let Some((_, r)) = ctx.platforms.get(refk) else { return out };
    for &(field, unit) in fields {
        if !replaceable(t, field) { continue; }
        if let Some(v) = pub_val(r, field) {
            out.push(Computed { text: None, field, value: v, unit, model: MODELS[19].id, inputs: vec![if link == "hull" { "hull" } else { "airframe" }],
                note: format!("structure inchangée par rapport à {refk} : valeur publiée de l'original") });
        }
    }
    out
}

/// decoy-load-v1: chaff and flare loads of an aircraft or a ship without a published decoy store.
fn decoy_load(t: &Table, ctx: &Context, folder: &str) -> Vec<Computed> {
    let mut out = Vec::new();
    let has_decoy = t.get("store").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_table)
        .filter_map(|b| b.get("key").and_then(Value::as_str))
        .any(|k| ctx.decoys.contains(k));
    if has_decoy { return out; }
    match folder {
        "platforms/air" => {
            if t.get("crew").and_then(Value::as_table).and_then(|q| q.get("value")).and_then(Value::as_integer).unwrap_or(1) == 0 { return out; }
            for f in ["chaff_load", "flare_load"] {
                if open_field(t, f) {
                    out.push(Computed { text: None, field: f, value: 60.0, unit: "1", model: MODELS[24].id, inputs: vec!["crew"],
                        note: "avion habité : quatre distributeurs de 30 cartouches, moitié paillettes et moitié leurres infrarouges".into() });
                }
            }
        }
        "platforms/surface" => {
            // An unmanned boat carries no decoy launcher (lot P10.103 ter).
            if !open_field(t, "chaff_load") || t.get("crew").and_then(Value::as_table).and_then(|q| q.get("value")).and_then(Value::as_integer) == Some(0) { return out; }
            let Some(d) = num(t, "displacement_full") else { return out };
            let (n, why) = if d < 2.0e6 { (12.0, "navire de moins de 2 000 t : deux lanceurs, 12 munitions") } else { (24.0, "navire de 2 000 t ou plus : quatre lanceurs, 24 munitions") };
            out.push(Computed { text: None, field: "chaff_load", value: n, unit: "1", model: MODELS[24].id, inputs: vec!["displacement_full"], note: why.into() });
        }
        _ => {}
    }
    out
}

/// height-length-v1.
fn height_length(t: &Table, ctx: &Context, folder: &str) -> Option<Computed> {
    if !open_field(t, "height") { return None; }
    let l = num(t, "length")?;
    // Lot P10.103 ter: an unmanned boat (a low hull with no superstructure) is not a peer of crewed ships.
    let usv = |o: &Table| o.get("category").and_then(Value::as_str) == Some("unmanned-surface-vessel");
    let r: Vec<f64> = ctx.platforms.values().filter(|(f, o)| f == folder && usv(o) == usv(t)).filter_map(|(_, o)| Some(pub_val(o, "height")? / pub_val(o, "length")?)).collect();
    let n = r.len();
    let m = median(r)?;
    Some(Computed { text: None, field: "height", value: (l * m * 100.0).round() / 100.0, unit: "m", model: MODELS[23].id, inputs: vec!["length"],
        note: format!("longueur × rapport hauteur / longueur médian ({m:.3}) de {n} plateforme(s) du même milieu") })
}

/// payload-useful-load-v1.
fn payload_useful_load(t: &Table, ctx: &Context, folder: &str) -> Option<Computed> {
    if !open_field(t, "payload_max") { return None; }
    if t.get("store").and_then(Value::as_array).is_none_or(|a| a.is_empty()) { return None; }
    let (mm, me) = (num(t, "mass_max")?, num(t, "mass_empty")?);
    if mm <= me { return None; }
    let r: Vec<f64> = ctx.platforms.values().filter(|(f, _)| f == folder)
        .filter_map(|(_, o)| { let (p, a, b) = (pub_val(o, "payload_max")?, num(o, "mass_max")?, num(o, "mass_empty")?); (a > b).then(|| p / (a - b)) }).collect();
    let n = r.len();
    let m = median(r)?;
    Some(Computed { text: None, field: "payload_max", value: ((mm - me) * m).round(), unit: "kg", model: MODELS[36].id, inputs: vec!["mass_max", "mass_empty"],
        note: format!("(masse maximale − masse à vide) × rapport charge / charge utile médian ({m:.3}) de {n} aéronef(s) publiés ; borne des emports du scénario") })
}

/// The field holds an analogy (class E) or a value of the given model that replaced one (class C).
fn estimated(t: &Table, f: &str, model: &str) -> bool {
    let q = t.get(f).and_then(Value::as_table);
    match q.and_then(|q| q.get("class")).and_then(Value::as_str) {
        Some("E") => true,
        Some("C") => q.and_then(|q| q.get("model")).and_then(Value::as_str) == Some(model),
        _ => false,
    }
}

/// thermal-era-v1.
fn thermal_era(t: &Table, ctx: &Context) -> Option<Computed> {
    // Only a thermal channel published without its generation (an analogy, class E, or a value of
    // this model): a platform with no thermal field has no thermal imager.
    if !estimated(t, "thermal_generation", MODELS[50].id) { return None; }
    let year = num(t, "in_service")?;
    let decade = (year / 10.0).floor();
    let me = t.get("key")?.as_str()?;
    let mut v: Vec<f64> = Vec::new();
    for (f, o) in ctx.platforms.values() {
        if !(f == "platforms/ground" || f == "platforms/air") || o.get("key").and_then(Value::as_str) == Some(me) { continue; }
        let (Some(g), Some(y)) = (pub_val(o, "thermal_generation"), pub_val(o, "in_service")) else { continue };
        if g > 0.0 && (y / 10.0).floor() == decade { v.push(g); }
    }
    let n = v.len();
    let g = median(v)?.floor();
    Some(Computed { text: None, field: "thermal_generation", value: g, unit: "1", model: MODELS[50].id, inputs: vec!["in_service"],
        note: format!("médiane des générations publiées de {n} plateforme(s) entrée(s) en service dans les années {}", decade * 10.0) })
}

/// fuel-fraction-rotorcraft-v1.
fn fuel_fraction_rotorcraft(t: &Table, ctx: &Context) -> Option<Computed> {
    if !estimated(t, "fuel_internal", MODELS[51].id) { return None; }
    let heli = |o: &Table| o.get("category").and_then(Value::as_str).is_some_and(|c| c.ends_with("-helicopter"));
    if !heli(t) { return None; }
    let mm = num(t, "mass_max")?;
    let me = t.get("key")?.as_str()?;
    let prefix = |k: &str| k.split('-').next().unwrap_or(k).to_string();
    let mine = prefix(me);
    let mut r: Vec<f64> = Vec::new();
    for (f, o) in ctx.platforms.values() {
        if f != "platforms/air" || !heli(o) { continue; }
        let k = o.get("key").and_then(Value::as_str).unwrap_or_default();
        if k == me { continue; }
        let (Some(fu), Some(m)) = (pub_val(o, "fuel_internal"), pub_val(o, "mass_max")) else { continue };
        if prefix(k) == mine { return None; }
        if m > 0.0 { r.push(fu / m); }
    }
    let n = r.len();
    let k = median(r)?;
    Some(Computed { text: None, field: "fuel_internal", value: (mm * k / 10.0).round() * 10.0, unit: "kg", model: MODELS[51].id, inputs: vec!["mass_max"],
        note: format!("masse maximale × rapport carburant / masse maximale médian ({k:.3}) de {n} hélicoptère(s) publiés") })
}

/// Values the cross-object models derive for one object.
pub fn cross_object(folder: &str, t: &Table, ctx: &Context) -> Vec<Computed> {
    let mut out = Vec::new();
    match folder {
        "sensors" => {
            // Lot P10.115: an AESA with a published module count gets the radar equation; the
            // family mean only fills what is left (band, ranges of the others).
            let a = radar_aperture(t, ctx);
            let fam = radar_family(t, ctx);
            let taken = !a.is_empty();
            out.extend(a);
            out.extend(fam.into_iter().filter(|c| !taken || c.field == "band"));
        }
        "engines" => { out.extend(turbofan_family(t, ctx)); out.extend(turbojet_family(t, ctx)); }
        "platforms/surface" => {
            out.extend(height_length(t, ctx, folder));
            out.extend(decoy_load(t, ctx, folder));
        }
        "platforms/air" => {
            out.extend(height_length(t, ctx, folder));
            out.extend(decoy_load(t, ctx, folder));
            out.extend(same_airframe(t, ctx));
            out.extend(payload_useful_load(t, ctx, folder));
            out.extend(family_speed(t, ctx));
            out.extend(variant_structure(t, ctx, "airframe", &[("mass_empty", "kg"), ("fuel_internal", "kg")]));
            out.extend(thermal_era(t, ctx));
            if !out.iter().any(|c| c.field == "fuel_internal") { out.extend(fuel_fraction_rotorcraft(t, ctx)); }
        }
        "platforms/subsurface" => {
            // An unmanned underwater vehicle is battery-powered and has no snorkel: the
            // submarine models (Admiralty coefficient, snorkel range) do not apply to it; its own
            // echo is scaled from the manned submarines (lot P17, point 24.8).
            if is_uuv(t) {
                out.extend(uuv_target_strength(t, ctx));
            } else {
                out.extend(admiralty_power(t, ctx));
                out.extend(snorkel_range(t, ctx));
            }
        }
        "platforms/ground" => {
            out.extend(crew_category(t, ctx));
            out.extend(thermal_era(t, ctx));
            out.extend(side_category(t, ctx));
            out.extend(gm_chassis(t, ctx));
            out.extend(variant_structure(t, ctx, "hull", &[("length", "m"), ("width", "m"), ("height", "m"), ("mass_combat", "kg"),
                ("power", "W"), ("speed_max_road", "m/s"), ("speed_max_water", "m/s"), ("range_road", "m"),
                ("steel_hull_front", "m"), ("aluminium_hull_front", "m"), ("steel_turret_front", "m"), ("aluminium_turret_front", "m"),
                ("steel_hull_side", "m"), ("aluminium_hull_side", "m"), ("steel_top", "m"), ("aluminium_top", "m")]));
        }
        _ => {}
    }
    out
}

/// All the values the models derive for one object of a given folder.
pub fn compute_object(folder: &str, t: &Table) -> Vec<Computed> {
    let mut out = Vec::new();
    match folder {
        "sensors" => { out.extend(radar_gain(t)); out.extend(radar_range_norm(t)); }
        "platforms/air" => {
            // Small drones: measured cross-sections (rcs-small-uav-v1, one value for all aspects); the
            // other aircraft by size, shape and aspect (rcs-air-shape-v1, lot M28).
            match rcs_small_uav(t) { Some(c) => out.push(c), None => out.extend(rcs_air(t)) }
            out.extend(air_battery(t));
            out.extend(fuel_per_distance(t));
            out.extend(visual_detection(t));
            out.extend(load_factor_category(t));
            out.extend(fuel_useful_load(t));
            out.extend(fuel_volume(t));
            out.extend(endurance_range(t));
            out.extend(endurance_from_range(t));
        }
        "platforms/ground" => {
            out.extend(visual_detection(t));
            out.extend(rcs_ground(t));
            out.extend(ground_armour(t));
        }
        "platforms/surface" => {
            out.extend(visual_detection(t));
            out.extend(rcs_ship(t, "displacement_full"));
            out.extend(noise_ross(t));
        }
        "platforms/subsurface" => {
            out.extend(rcs_sub(t));
            // The typical-submarine target strength does not describe an unmanned underwater vehicle:
            // uuv-target-strength-v1 (cross-object) gives it; its battery comes from uuv-battery-v1.
            if is_uuv(t) { out.extend(uuv_battery(t)); } else { out.extend(sonar_ts(t)); out.extend(aip_reserve(t)); }
        }
        "platforms/space" => { out.extend(orbit_period(t)); out.extend(optical_swath(t)); out.extend(ir_night_resolution(t)); }
        _ => {}
    }
    out
}

/// cnr-range-power-v1: (k, reference keys) from the published radios.
fn cnr_constant(items: &[(String, Table)]) -> Option<(f64, Vec<String>)> {
    let mut v = Vec::new();
    let mut keys = Vec::new();
    for (k, t) in items {
        if t.get("kind").and_then(Value::as_str) != Some("combat-net-radio") || t.contains_key("template") { continue; }
        if let (Some(p), Some(d)) = (pub_val(t, "power"), pub_val(t, "range_max")) && p > 0.0 {
            v.push(d / math::pow(p, 0.25));
            keys.push(k.clone());
        }
    }
    Some((geo_mean(&v)?, keys))
}

/// Model of the average airborne and naval radios.
const RADIO_AVERAGE: &str = "radio-average-v1";

/// cnr-average-v1 (vehicle combat net radio) and radio-average-v1 (V/UHF and HF radios): the
/// template radio (`template = "average"`) of its kind.
fn cnr_average(t: &Table, items: &[(String, Table)], k: &Option<(f64, Vec<String>)>) -> Vec<Computed> {
    let mut out = Vec::new();
    if t.get("template").and_then(Value::as_str) != Some("average") { return out; }
    let kind = t.get("kind").and_then(Value::as_str).unwrap_or("combat-net-radio");
    let cnr = kind == "combat-net-radio";
    let model = if cnr { MODELS[34].id } else { RADIO_AVERAGE };
    let pubs: Vec<&(String, Table)> = items.iter().filter(|(_, o)| o.get("kind").and_then(Value::as_str) == Some(kind)
        && o.get("template").is_none()).collect();
    let names: Vec<&str> = pubs.iter().map(|(k, _)| k.as_str()).collect();
    let list = names.join(", ");
    let col = |f: &str| -> Vec<f64> { pubs.iter().filter_map(|(_, o)| pub_val(o, f)).collect() };
    for (f, v) in [("frequency_min", median(col("frequency_min"))), ("frequency_max", median(col("frequency_max")))] {
        if let Some(v) = v && open_field(t, f) {
            out.push(Computed { text: None, field: f, value: v, unit: "Hz", model, inputs: vec![],
                note: format!("médiane des radios publiées {list}") });
        }
    }
    let power = geo_mean(&col("power"));
    if let Some(p) = power && open_field(t, "power") {
        out.push(Computed { text: None, field: "power", value: round_sig(p), unit: "W", model, inputs: vec![],
            note: format!("moyenne géométrique des puissances publiées de {list}") });
        if cnr && let Some((k, _)) = k && open_field(t, "range_max") {
            out.push(Computed { text: None, field: "range_max", value: round_sig(k * math::pow(round_sig(p), 0.25)), unit: "m", model,
                inputs: vec!["power"], note: "portée par cnr-range-power-v1 à partir de la puissance moyenne".into() });
        }
    }
    let data = pubs.iter().filter(|(_, o)| o.contains_key("data_rate")).count();
    if 2 * data > pubs.len() && open_field(t, "data_rate") {
        out.push(Computed { text: Some(format!("voix et données ({data} radios publiées sur {} en mode données)", pubs.len())), field: "data_rate",
            value: 0.0, unit: "", model, inputs: vec![], note: format!("radios publiées : {list}") });
    }
    out
}

/// cnr-range-power-v1.
fn cnr_range(t: &Table, k: &Option<(f64, Vec<String>)>) -> Option<Computed> {
    if t.get("kind").and_then(Value::as_str) != Some("combat-net-radio") || !open_field(t, "range_max") { return None; }
    let p = pub_val(t, "power")?;
    let (k, keys) = k.as_ref()?;
    let me = t.get("key").and_then(Value::as_str).unwrap_or_default();
    let refs: Vec<&str> = keys.iter().map(String::as_str).filter(|x| *x != me).collect();
    Some(Computed { text: None, field: "range_max", value: round_sig(k * math::pow(p, 0.25)), unit: "m", model: MODELS[33].id, inputs: vec!["power"],
        note: format!("portée ∝ puissance^1/4 (propagation à deux rayons), coefficient moyen des radios {}", refs.join(", ")) })
}

/// Geometric mean of penetration / diameter of the published anti-tank missiles (shaped-charge-calibre-v1).
fn shaped_ratio(root: &std::path::Path, munitions: &[(String, Table)]) -> Option<(f64, Vec<String>)> {
    let mut v = Vec::new();
    let mut keys = Vec::new();
    for (k, t) in munitions {
        if let (Some(p), Some(d)) = (pub_val(t, "penetration_shaped"), pub_val(t, "diameter")) && d > 0.0 { v.push(p / d); keys.push(k.clone()); }
    }
    if let Ok(rd) = std::fs::read_dir(root.join("weapons")) {
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        paths.sort();
        for p in paths {
            let Some(t) = std::fs::read_to_string(&p).ok().and_then(|x| x.parse::<Table>().ok()) else { continue };
            if let (Some(pe), Some(c)) = (pub_val(&t, "penetration_shaped"), pub_val(&t, "caliber")) && c > 0.0 {
                v.push(pe / c);
                keys.push(t.get("key").and_then(Value::as_str).unwrap_or_default().to_string());
            }
        }
    }
    geo_mean(&v).map(|r| (r, keys))
}

/// shaped-charge-calibre-v1.
fn shaped_charge(t: &Table, ratio: &Option<(f64, Vec<String>)>) -> Option<Computed> {
    if t.get("kind").and_then(Value::as_str) != Some("air-to-surface-missile") || !open_field(t, "penetration_shaped") { return None; }
    if num(t, "mass").is_none_or(|m| m > 100.0) { return None; }
    let d = num(t, "diameter")?;
    let (r, keys) = ratio.as_ref()?;
    Some(Computed { text: None, field: "penetration_shaped", value: (d * r * 1000.0).round() / 1000.0, unit: "m", model: MODELS[32].id, inputs: vec!["diameter"],
        note: format!("{} diamètres, moyenne géométrique de {}", format!("{:.2}", r).replace('.', ","), keys.join(", ")) })
}

/// Share of the range taken as the circular error probable of an unguided howitzer (artillery-dispersion-v1).
pub const ARTILLERY_CEP_RATIO: f64 = 0.0064;

/// artillery-dispersion-v1.
fn artillery_dispersion(t: &Table) -> Option<Computed> {
    if t.get("kind").and_then(Value::as_str) != Some("howitzer") || !open_field(t, "cep") { return None; }
    let r = num(t, "range_max")?;
    Some(Computed { text: None, field: "cep", value: (r * ARTILLERY_CEP_RATIO).round(), unit: "m", model: MODELS[31].id, inputs: vec!["range_max"],
        note: "0,64 % de la portée maximale (obus de 155 mm M107 : 95,9 m à 15 km, tir non réglé, NPS 2016)".into() })
}

/// rocket-dispersion-v1: CEP at maximum range of an unguided rocket from its probable deviations.
fn rocket_dispersion(t: &Table) -> Option<Computed> {
    if t.get("kind").and_then(Value::as_str) != Some("artillery-rocket") || !open_field(t, "cep") { return None; }
    let (r, er, ed) = (num(t, "range_max")?, num(t, "deviation_range")?, num(t, "deviation_direction")?);
    let (sr, sd) = (er * r / 0.6745, ed * r / 0.6745);
    Some(Computed { text: None, field: "cep", value: (0.5887 * (sr + sd)).round(), unit: "m", model: MODELS[44].id,
        inputs: vec!["range_max", "deviation_range", "deviation_direction"],
        note: format!("écarts probables {:.0} m en portée et {:.0} m en direction à {:.1} km, écarts types {:.0} m et {:.0} m, ECP = 0,5887 × leur somme",
            er * r, ed * r, r / 1000.0, sr, sd).replace('.', ",") })
}

/// obliquity-v1: penetration at normal incidence of a weapon published at an angle.
fn obliquity(t: &Table) -> Vec<Computed> {
    let (Some(p), Some(a)) = (num(t, "penetration_oblique"), num(t, "penetration_angle")) else { return vec![] };
    if !open_field(t, "penetration_kinetic") || a >= 1.5 { return vec![]; }
    vec![Computed { text: None, field: "penetration_kinetic", value: (p / math::cos(a) * 1e4).round() / 1e4, unit: "m", model: MODELS[25].id,
        inputs: vec!["penetration_oblique", "penetration_angle"], note: format!("{:.0} mm / cos {:.0}°", p * 1e3, a / math::DEG) }]
}

/// aluminium-rha-v1 and threat-rha-v1: armour by face of a ground vehicle from published plates
/// (`steel_<face>`, `aluminium_<face>`) or from the published penetration of the threat the face
/// stops (`threat_<face>`, with `threat_angle_<face>` when given at an angle).
fn ground_armour(t: &Table) -> Vec<Computed> {
    const FACES: [(&str, &str, &str, &str, &str, &str, &str); 4] = [
        ("hull_front", "steel_hull_front", "aluminium_hull_front", "threat_hull_front", "threat_angle_hull_front", "armour_hull_front_ke", "armour_hull_front_ce"),
        ("turret_front", "steel_turret_front", "aluminium_turret_front", "threat_turret_front", "threat_angle_turret_front", "armour_turret_front_ke", "armour_turret_front_ce"),
        ("hull_side", "steel_hull_side", "aluminium_hull_side", "threat_hull_side", "threat_angle_hull_side", "armour_hull_side", ""),
        ("top", "steel_top", "aluminium_top", "threat_top", "threat_angle_top", "armour_top", ""),
    ];
    let mut out = Vec::new();
    for (_, st, al, th, ang, ke, ce) in FACES {
        let (value, model, inputs, note) = if let Some(a) = num(t, al) {
            let s = num(t, st).unwrap_or(0.0);
            (s + 0.344 * a, MODELS[26].id, vec![st, al], format!("{:.0} mm d'acier et {:.0} mm d'aluminium × 0,344", s * 1e3, a * 1e3))
        } else if let Some(sv) = num(t, st) {
            (sv, MODELS[26].id, vec![st], format!("{:.0} mm d'acier", sv * 1e3))
        } else if let Some(p) = num(t, th) {
            let an = num(t, ang).unwrap_or(0.0);
            (p / math::cos(an), MODELS[27].id, if an > 0.0 { vec![th, ang] } else { vec![th] }, format!("pénétration de la menace arrêtée{}", if an > 0.0 { format!(", {:.0} mm à {:.0}°", p * 1e3, an / math::DEG) } else { String::new() }))
        } else { continue };
        let value = (value * 1e4).round() / 1e4;
        for f in [ke, ce] {
            if !f.is_empty() && open_field(t, f) {
                out.push(Computed { text: None, field: f, value, unit: "m", model, inputs: inputs.clone(), note: note.clone() });
            }
        }
    }
    out
}

fn fmt_value(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 { format!("{v:.1}") } else { format!("{v}") }
}

fn block(c: &Computed) -> String {
    let inputs: Vec<String> = c.inputs.iter().map(|i| format!("\"{i}\"")).collect();
    if let Some(t) = &c.text {
        return format!("[{}]\nvalue = \"{t}\"\nclass = \"C\"\nmodel = \"{}\"\ninputs = [{}]\nnote = \"{}\"\n", c.field, c.model, inputs.join(", "), c.note);
    }
    format!("[{}]\nvalue = {}\nunit = \"{}\"\nclass = \"C\"\nmodel = \"{}\"\ninputs = [{}]\nnote = \"{}\"\n",
            c.field, fmt_value(c.value), c.unit, c.model, inputs.join(", "), c.note)
}

/// Rewrite one object file with the freshly computed values (registry 49.1):
/// - a class C table written by a known model whose field is computed again is replaced in place,
///   or kept byte for byte when its field is in `keep` (unchanged result, or frozen file);
/// - a class C table whose field is not computed in this run is kept as written (never deleted);
/// - an unknown (class I) or analogy (class E) table of a computed field is replaced;
/// - any other table of the field (published, class P) is never touched, and the computed value
///   is then dropped;
/// - the new tables are inserted before the first array of tables (or at the end).
#[cfg(test)]
pub fn rewrite(text: &str, computed: &[Computed]) -> String { rewrite_keep(text, computed, &BTreeSet::new()) }

/// Field name of a block opening a plain table (`[field]`), if any.
fn block_field(b: &str) -> Option<&str> {
    let first = b.lines().next()?;
    if first.starts_with("[[") { return None; }
    first.strip_prefix('[')?.strip_suffix(']').map(str::trim)
}

fn block_class(b: &str) -> Option<&str> {
    b.lines().find_map(|l| l.trim().strip_prefix("class = \"").and_then(|c| c.strip_suffix('"')))
}

/// True when a block is a class C table written by a model of `dbs-compute` (not a rule).
fn generated(b: &str) -> bool {
    block_field(b).is_some() && block_class(b) == Some("C")
        && b.lines().any(|l| l.trim().strip_prefix("model = \"").and_then(|m| m.strip_suffix('"')).is_some_and(|m| known(m) && !RULES.contains(&m)))
}

/// [`rewrite`], keeping as written the generated tables of the fields in `keep`.
pub fn rewrite_keep(text: &str, computed: &[Computed], keep: &BTreeSet<&str>) -> String {
    // Split into blocks, each starting at a line that opens a table.
    let mut blocks: Vec<String> = vec![String::new()];
    for line in text.split_inclusive('\n') {
        if line.starts_with('[') { blocks.push(String::new()); }
        blocks.last_mut().unwrap().push_str(line);
    }
    // Fields held by a table that dbs-compute may not replace (published values, rules): their
    // computed value is dropped.
    let locked: BTreeSet<&str> = blocks.iter()
        .filter(|b| !generated(b) && !matches!(block_class(b), Some("I" | "E")))
        .filter_map(|b| block_field(b)).collect();
    let computed: Vec<&Computed> = computed.iter().filter(|c| !locked.contains(c.field)).collect();
    let mut placed: BTreeSet<&str> = BTreeSet::new();
    let mut kept: Vec<String> = Vec::new();
    for b in &blocks {
        let field = block_field(b);
        let c = field.and_then(|f| computed.iter().find(|c| c.field == f));
        if generated(b) {
            match c {
                Some(c) if !keep.contains(c.field) && !placed.contains(c.field) => {
                    let mut nb = block(c);
                    // Keep the blank lines that followed the old table.
                    let trail = b.len() - b.trim_end_matches('\n').len();
                    if trail > 1 { nb.push_str(&"\n".repeat(trail - 1)); }
                    kept.push(nb);
                    placed.insert(c.field);
                }
                Some(c) => { placed.insert(c.field); kept.push(b.clone()); }
                None => kept.push(b.clone()),
            }
        } else if c.is_some() && matches!(block_class(b), Some("I" | "E")) {
            // Replaced by the computed value, inserted below.
        } else {
            kept.push(b.clone());
        }
    }
    let fresh: Vec<&&Computed> = computed.iter().filter(|c| !placed.contains(c.field)).collect();
    let mut out = String::new();
    let mut inserted = fresh.is_empty();
    for b in kept {
        if !inserted && b.starts_with("[[") {
            for c in &fresh { out.push_str(&block(c)); out.push('\n'); }
            inserted = true;
        }
        out.push_str(&b);
    }
    if !inserted {
        if !out.ends_with("\n\n") { out.push('\n'); }
        for (i, c) in fresh.iter().enumerate() {
            if i > 0 { out.push('\n'); }
            out.push_str(&block(c));
        }
    }
    // Tidy blank lines: at most one in a row, one final newline.
    let mut tidy = String::new();
    let mut blank = 0;
    for line in out.lines() {
        if line.trim().is_empty() { blank += 1; if blank > 1 { continue; } } else { blank = 0; }
        tidy.push_str(line);
        tidy.push('\n');
    }
    tidy.trim_end_matches('\n').to_string() + "\n"
}

/// Registry 49.1: settle a computed value against the table already written in the file. When the
/// file holds a class C table of the same field written by a known model, and either the file is
/// frozen (not part of the batch being worked on) or the model gives the same value again, the
/// written table is kept byte for byte: `c` takes its value (so that the chained models use it) and
/// the field goes into `keep`. Returns true when the value was kept.
fn settle(existing: &Table, c: &mut Computed, frozen: bool, keep: &mut BTreeSet<&'static str>) -> bool {
    let Some(q) = existing.get(c.field).and_then(Value::as_table) else { return false };
    if q.get("class").and_then(Value::as_str) != Some("C") { return false; }
    let Some(model) = q.get("model").and_then(Value::as_str) else { return false };
    if !known(model) || RULES.contains(&model) { return false; }
    let same = model == c.model && match (&c.text, q.get("value")) {
        (Some(t), Some(Value::String(s))) => t == s,
        (None, Some(Value::Float(x))) => *x == c.value,
        (None, Some(Value::Integer(i))) => *i as f64 == c.value,
        _ => false,
    };
    if !(frozen || same) { return false; }
    match q.get("value") {
        Some(Value::String(s)) => c.text = Some(s.clone()),
        Some(Value::Float(x)) => c.value = *x,
        Some(Value::Integer(i)) => c.value = *i as f64,
        _ => return false,
    }
    keep.insert(c.field);
    true
}

fn settle_all(existing: &Table, computed: &mut [Computed], frozen: bool) -> BTreeSet<&'static str> {
    let mut keep = BTreeSet::new();
    for c in computed.iter_mut() { settle(existing, c, frozen, &mut keep); }
    keep
}

/// Files of the batch being worked on: the object files changed or added since the last commit of
/// the storm-dbs repository (`git diff HEAD` and untracked files), relative to `root`. `None` when
/// git cannot tell (not a repository): every file is then frozen.
fn batch_files(root: &Path) -> Option<BTreeSet<PathBuf>> {
    let run = |args: &[&str]| -> Option<String> {
        let o = std::process::Command::new("git").arg("-C").arg(root).args(args).output().ok()?;
        o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
    };
    let tracked = run(&["diff", "--name-only", "--relative", "HEAD"])?;
    let untracked = run(&["ls-files", "--others", "--exclude-standard"])?;
    Some(tracked.lines().chain(untracked.lines()).filter(|l| !l.is_empty()).map(|l| root.join(l)).collect())
}

fn read_dir_tables(root: &Path, folder: &str) -> Result<Vec<Table>, String> {
    let Ok(rd) = std::fs::read_dir(root.join(folder)) else { return Ok(Vec::new()) };
    let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
    paths.sort();
    paths.iter().map(|p| std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
        .and_then(|x| x.parse::<Table>().map_err(|e| format!("{}: {e}", p.display())))).collect()
}

/// The other files the cross-object models read. Values computed in the same run are not seen
/// (they come from published inputs only, except radar-range-norm-v1, recomputed here).
fn context(root: &Path) -> Result<Context, String> {
    let mut ctx = Context::default();
    for (folder, ns) in [("platforms/air", "aircraft"), ("platforms/surface", "surface"), ("platforms/subsurface", "subsurface"), ("platforms/ground", "ground"), ("platforms/facility", "facility")] {
        for t in read_dir_tables(root, folder)? {
            let k = format!("dbs:{ns}:{}", t.get("key").and_then(Value::as_str).unwrap_or_default());
            ctx.platforms.insert(k, (folder.to_string(), t));
        }
    }
    for t in read_dir_tables(root, "munitions")? {
        ctx.munitions.push(t.clone());
        if matches!(t.get("kind").and_then(Value::as_str), Some("chaff" | "flare" | "acoustic-decoy")) {
            ctx.decoys.insert(format!("dbs:munition:{}", t.get("key").and_then(Value::as_str).unwrap_or_default()));
        }
    }
    for t in read_dir_tables(root, "engines")? {
        ctx.engines.insert(format!("dbs:engine:{}", t.get("key").and_then(Value::as_str).unwrap_or_default()), t);
    }
    // Sensors with their range against 1 m2 freshly derived from published figures.
    for mut t in read_dir_tables(root, "sensors")? {
        if let Some(c) = radar_range_norm(&t) {
            let mut q = Table::new();
            q.insert("value".into(), Value::Float(c.value));
            q.insert("class".into(), Value::String("C".into()));
            t.insert(c.field.into(), Value::Table(q));
        } else if matches!(t.get("range_1m2").and_then(Value::as_table).and_then(|q| q.get("model")).and_then(Value::as_str), Some(m) if m == MODELS[16].id || m == MODELS[48].id) {
            t.remove("range_1m2");
        }
        ctx.sensors.push(t);
    }
    Ok(ctx)
}

/// Apply every model to the repository. Returns (files changed, values written).
///
/// Registry 49.1: with `all` false, only the files of the batch being worked on (changed or added
/// since the last commit, [`batch_files`]) are recomputed; in the other files the class C values
/// already written are kept as they are (the family averages moved by a newly published value
/// do not rewrite unrelated objects), and only the values still missing are added. With `all`,
/// every value is recomputed. In every case a published table is never touched, a class C table
/// is never deleted, and a value computed again with the same result keeps its file byte for byte.
pub fn apply(root: &Path, all: bool) -> Result<(usize, usize), String> {
    let batch = if all { None } else { Some(batch_files(root).unwrap_or_default()) };
    apply_to(root, batch.as_ref())
}

/// [`apply`] with an explicit set of files to recompute (`None`: all of them).
pub fn apply_to(root: &Path, batch: Option<&BTreeSet<PathBuf>>) -> Result<(usize, usize), String> {
    let frozen = |p: &Path| batch.is_some_and(|b| !b.contains(p));
    let mut changed = 0;
    let mut values = 0;
    let ctx = context(root)?;
    for folder in ["sensors", "engines", "platforms/air", "platforms/surface", "platforms/subsurface", "platforms/ground", "platforms/space"] {
        let dir = root.join(folder);
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        paths.sort();
        for p in paths {
            let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            let t: Table = text.parse().map_err(|e| format!("{}: {e}", p.display()))?;
            // Cross-object values first: the per-object models may use them (a computed height
            // feeds the visual range).
            let fz = frozen(&p);
            let mut cross = cross_object(folder, &t, &ctx);
            let mut keep = settle_all(&t, &mut cross, fz);
            let mut aug = t.clone();
            for c in &cross {
                let mut q = Table::new();
                q.insert("value".into(), Value::Float(c.value));
                q.insert("class".into(), Value::String("C".into()));
                if c.text.is_none() { aug.insert(c.field.into(), Value::Table(q)); }
            }
            let mut computed = compute_object(folder, &aug);
            computed.retain(|c| !cross.iter().any(|x| x.field == c.field));
            keep.extend(settle_all(&t, &mut computed, fz));
            computed.extend(cross);
            values += computed.len();
            let new = rewrite_keep(&text, &computed, &keep);
            if new != text {
                std::fs::write(&p, &new).map_err(|e| format!("{}: {e}", p.display()))?;
                changed += 1;
            }
        }
    }
    // Munitions: two passes, the family ratios first (from the published fills), then the fills.
    let dir = root.join("munitions");
    if let Ok(rd) = std::fs::read_dir(&dir) {
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        paths.sort();
        let mut items = Vec::new();
        for p in &paths {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            let t: Table = text.parse().map_err(|e| format!("{}: {e}", p.display()))?;
            let key = t.get("key").and_then(Value::as_str).unwrap_or_default().to_string();
            items.push((key, t));
        }
        let fr = explosive_fractions(&items);
        let wf = warhead_fractions(&items);
        let sc = shaped_ratio(root, &items);
        let rho = torpedo_density(&items);
        for (p, (_, t)) in paths.iter().zip(&items) {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            // Chain: launch mass (torpedoes), then warhead, then fill, each feeding the next.
            let fz = frozen(p);
            let written = t.clone();
            let mut t = t.clone();
            let mut computed: Vec<Computed> = Vec::new();
            computed.extend(tnt_factor(&t, false));
            computed.extend(shaped_charge(&t, &sc));
            computed.extend(rocket_dispersion(&t));
            computed.extend(seeker_aperture(&t, &ctx));
            computed.extend(asm_min_range(&t, &ctx));
            let mut keep = settle_all(&written, &mut computed, fz);
            for step in [0, 1, 2, 3, 4] {
                // Registry 46.1: a drop tank's fuel from its volume, then its mass empty from its fuel.
                let c = match step { 0 => torpedo_mass(&t, &rho), 1 => warhead_fill(&t, &wf), 2 => explosive_fill(&t, &fr), 3 => drop_tank_fuel(&t), _ => drop_tank_mass(&t) };
                if let Some(mut c) = c {
                    settle(&written, &mut c, fz, &mut keep);
                    let mut q = Table::new();
                    q.insert("value".into(), Value::Float(c.value));
                    q.insert("class".into(), Value::String("C".into()));
                    t.insert(c.field.into(), Value::Table(q));
                    computed.push(c);
                }
            }
            values += computed.len();
            let new = rewrite_keep(&text, &computed, &keep);
            if new != text {
                std::fs::write(p, &new).map_err(|e| format!("{}: {e}", p.display()))?;
                changed += 1;
            }
        }
    }
    // Combat net radios: range from the published power (cnr-range-power-v1).
    let dir = root.join("comms");
    if let Ok(rd) = std::fs::read_dir(&dir) {
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        paths.sort();
        let mut items = Vec::new();
        for p in &paths {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            let t: Table = text.parse().map_err(|e| format!("{}: {e}", p.display()))?;
            let key = t.get("key").and_then(Value::as_str).unwrap_or_default().to_string();
            items.push((key, t));
        }
        let k = cnr_constant(&items);
        for (p, (_, t)) in paths.iter().zip(&items) {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            let mut computed: Vec<Computed> = cnr_range(t, &k).into_iter().collect();
            computed.extend(cnr_average(t, &items, &k));
            let keep = settle_all(t, &mut computed, frozen(p));
            values += computed.len();
            let new = rewrite_keep(&text, &computed, &keep);
            if new != text {
                std::fs::write(p, &new).map_err(|e| format!("{}: {e}", p.display()))?;
                changed += 1;
            }
        }
    }
    // Guns: HE shell fill from the published fills.
    let dir = root.join("weapons");
    if let Ok(rd) = std::fs::read_dir(&dir) {
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        paths.sort();
        let mut items = Vec::new();
        for p in &paths {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            let t: Table = text.parse().map_err(|e| format!("{}: {e}", p.display()))?;
            let key = t.get("key").and_then(Value::as_str).unwrap_or_default().to_string();
            items.push((key, t));
        }
        let k = shell_constant(&items);
        for (p, (_, t)) in paths.iter().zip(&items) {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            let fz = frozen(p);
            let mut computed: Vec<Computed> = shell_fill(t, &k).into_iter().collect();
            let mut keep = settle_all(t, &mut computed, fz);
            let mut t2 = t.clone();
            if let Some(c) = computed.first() {
                let mut q = Table::new();
                q.insert("value".into(), Value::Float(c.value));
                q.insert("class".into(), Value::String("C".into()));
                t2.insert(c.field.into(), Value::Table(q));
            }
            let mut rest: Vec<Computed> = tnt_factor(&t2, true).into_iter().collect();
            rest.extend(mg_average(t, &items));
            rest.extend(small_arms_energy(t));
            rest.extend(obliquity(t));
            rest.extend(artillery_dispersion(t));
            keep.extend(settle_all(t, &mut rest, fz));
            computed.extend(rest);
            values += computed.len();
            let new = rewrite_keep(&text, &computed, &keep);
            if new != text {
                std::fs::write(p, &new).map_err(|e| format!("{}: {e}", p.display()))?;
                changed += 1;
            }
        }
    }
    Ok((changed, values))
}

#[cfg(test)]
mod tests {

    #[test]
    fn aip_reserve_keeps_the_published_endurance_at_the_published_speed() {
        // Registry 27.9: 2.71 MW at 20 kn, 14 days at 5 kn on AIP -> 42.3 kW x 14 days.
        let pv = |f: &str, v: f64| format!("[{f}]\nvalue = {v:?}\nunit = \"x\"\nclass = \"P\"\nsource = \"x\"\n");
        let kt = 1852.0 / 3600.0;
        let base = format!("key = \"g\"\ncategory = \"ssk\"\n{}{}{}{}", pv("speed_max_submerged", 20.0 * kt), pv("aip_speed", 5.0 * kt), pv("aip_endurance", 14.0 * 86400.0),
            "[power]\nvalue = 2710000.0\nunit = \"W\"\nclass = \"C\"\nmodel = \"admiralty-power-v1\"\ninputs = []\n");
        // No AIP type: nothing computed.
        assert!(aip_reserve(&base.parse().unwrap()).is_none());
        let t: Table = format!("{base}[aip_type]\nvalue = \"stirling\"\nclass = \"P\"\nsource = \"x\"\n").parse().unwrap();
        let c = aip_reserve(&t).unwrap();
        let e = 2.71e6 / 64.0 * 14.0 * 86400.0;
        assert!(c.field == "aip_energy" && c.unit == "J" && (c.value / e - 1.0).abs() < 0.005, "{}", c.value);
        assert!(c.note.contains("(42 kW)") && c.note.contains("14,0 jours"), "{}", c.note);
    }
    use super::*;

    const IRBIS: &str = "key = \"irbis-e\"\nname = \"N035 Irbis-E\"\n\n[range_ref_rcs]\nvalue = 3.0\nunit = \"m2\"\nclass = \"P\"\nsource = \"x\"\n\n[range_max]\nvalue = 350000.0\nunit = \"m\"\nclass = \"P\"\nsource = \"x\"\n";

    #[test]
    fn rocket_dispersion_from_probable_deviations() {
        let t: Table = "key = \"r\"\nkind = \"artillery-rocket\"\n[range_max]\nvalue = 20000.0\nclass = \"P\"\n[deviation_range]\nvalue = 0.003\nclass = \"P\"\n[deviation_direction]\nvalue = 0.004\nclass = \"P\"\n".parse().unwrap();
        let c = rocket_dispersion(&t).unwrap();
        // E = 60 m and 80 m, sigma = 89 m and 118.6 m, CEP = 0.5887 * 207.6 = 122 m
        assert_eq!(c.value, 122.0);
        assert_eq!(c.model, "rocket-dispersion-v1");
        let howitzer: Table = "key = \"h\"\nkind = \"howitzer\"\n[range_max]\nvalue = 20000.0\nclass = \"P\"\n[deviation_range]\nvalue = 0.003\nclass = \"P\"\n[deviation_direction]\nvalue = 0.004\nclass = \"P\"\n".parse().unwrap();
        assert!(rocket_dispersion(&howitzer).is_none());
    }

    fn q(f: &str, v: f64) -> String { format!("[{f}]\nvalue = {v:?}\nclass = \"P\"\nsource = \"x\"\n") }

    #[test]
    fn small_drones_take_the_measured_cross_sections() {
        // A 0.28 m FPV quadcopter: 0.18 x 0.28^2 = 0.0141 m2 (rcs-air-size-v1 gave 0.00114 m2).
        let fpv: Table = format!("category = \"fpv-drone\"\n{}", q("length", 0.28)).parse().unwrap();
        let c = compute_object("platforms/air", &fpv);
        let r = c.iter().find(|c| c.field == "rcs_front").unwrap();
        assert_eq!((r.value, r.model), (0.0141, "rcs-small-uav-v1"));
        // A 5 kg flying wing of 1.98 m span: 0.0045 x 1.98^2 = 0.0176 m2.
        let wing: Table = format!("category = \"tactical-drone\"\n{}{}{}", q("length", 1.135), q("span", 1.98), q("mass_max", 5.0)).parse().unwrap();
        let r = compute_object("platforms/air", &wing).into_iter().find(|c| c.field == "rcs_front").unwrap();
        assert_eq!((r.value, r.model), (0.0176, "rcs-small-uav-v1"));
        // A 55 kg tactical drone, a MALE drone and a fighter take rcs-air-shape-v1 (lot M28).
        for t in [format!("category = \"tactical-drone\"\n{}{}{}", q("length", 2.85), q("span", 5.0), q("mass_max", 55.0)),
                  format!("category = \"male-drone\"\n{}{}", q("length", 8.5), q("mass_max", 1100.0)),
                  format!("category = \"fighter\"\n{}", q("length", 15.0))] {
            let t: Table = t.parse().unwrap();
            let r = compute_object("platforms/air", &t).into_iter().find(|c| c.field == "rcs_front").unwrap();
            assert_eq!(r, rcs_air(&t)[0]);
            assert_eq!(r.model, "rcs-air-shape-v1");
        }
    }

    #[test]
    fn an_electric_drone_gets_a_battery_from_its_endurance() {
        let base = format!("{}{}{}", q("mass_max", 5.0), q("speed_max", 33.33), q("endurance", 9000.0));
        // Not declared electric: nothing.
        let t: Table = base.parse().unwrap();
        assert!(air_battery(&t).is_none());
        // Leleka-like: P = 5 x 9.80665 x 15.0 / (10 x 0.595) = 123.6 W, x 9 000 s = 1.11 MJ (309 Wh).
        let t: Table = format!("propulsion = \"electric\"\n{base}").parse().unwrap();
        let c = air_battery(&t).unwrap();
        assert_eq!((c.value, c.unit, c.model), (1_110_000.0, "J", "air-battery-v1"));
        // Traced text form, and a published energy is kept.
        let t: Table = format!("[propulsion]\nvalue = \"electric\"\nclass = \"P\"\nsource = \"x\"\n{base}").parse().unwrap();
        assert!(air_battery(&t).is_some());
        let t: Table = format!("propulsion = \"electric\"\n{base}{}", q("battery_energy", 2.0e6)).parse().unwrap();
        assert!(air_battery(&t).is_none());
        // 22 h at 25 kg would need 38 kg of cells: refused, and reported.
        let t: Table = format!("propulsion = \"electric\"\n{}{}{}", q("mass_max", 25.0), q("speed_max", 23.61), q("endurance", 79200.0)).parse().unwrap();
        assert!(air_battery(&t).is_none());
        assert!(air_battery_refused(&t).is_some_and(|kg| kg > 30.0 && kg < 45.0));
        // A multirotor (point 26.64): equivalent L/D 4, so 2.5 times the energy of a fixed wing:
        // 15 minutes at 5 kg, 123.6 W x 2.5 x 900 s = 278 kJ.
        let fpv = format!("{}{}{}", q("mass_max", 5.0), q("speed_max", 33.33), q("endurance", 900.0));
        let t: Table = format!("category = \"fpv-drone\"\npropulsion = \"electric\"\n{fpv}").parse().unwrap();
        assert_eq!(air_battery(&t).unwrap().value, 278_000.0);
    }

    #[test]
    fn range_norm_follows_radar_equation() {
        let t: Table = IRBIS.parse().unwrap();
        let c = compute_object("sensors", &t);
        assert_eq!(c.len(), 1);
        // 350 km * 3^(-1/4) = 265.9 km
        assert_eq!(c[0].value, 265_900.0);
        assert_eq!(c[0].model, "radar-range-norm-v1");
    }

    #[test]
    fn orbit_period_from_altitudes() {
        // GPS (20 180 km): half a sidereal day, 11 h 58 min (43 082 s).
        let t: Table = "[perigee]\nvalue = 20180000.0\nunit = \"m\"\nclass = \"P\"\n[apogee]\nvalue = 20180000.0\nunit = \"m\"\nclass = \"P\"\n".parse().unwrap();
        let c = orbit_period(&t).unwrap();
        assert!((c.value - 43_082.0).abs() < 30.0, "{}", c.value);
        // A published period is kept.
        let p: Table = "[perigee]\nvalue = 500000.0\nunit = \"m\"\nclass = \"P\"\n[apogee]\nvalue = 500000.0\nunit = \"m\"\nclass = \"P\"\n[period]\nvalue = 5677.0\nunit = \"s\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        assert!(orbit_period(&p).is_none());
    }

    #[test]
    fn cross_object_models() {
        let tb = |x: &str| -> Table { x.parse().unwrap() };
        let mut ctx = Context::default();
        let radar = |k: &str, r: Option<f64>| tb(&format!("key = \"{k}\"\nkind = \"radar-airborne-fire-control\"\n[band]\nvalue = \"X\"\nclass = \"P\"\n{}",
            r.map(|r| format!("[range_1m2]\nvalue = {r:.1}\nclass = \"C\"\n")).unwrap_or_default()));
        ctx.sensors = vec![radar("a", Some(100000.0)), radar("b", Some(400000.0))];
        let c = cross_object("sensors", &tb("key = \"c\"\nkind = \"radar-airborne-fire-control\"\n[range_max]\nclass = \"I\"\n[band]\nclass = \"I\"\n"), &ctx);
        assert!(c.iter().any(|c| c.field == "range_max" && c.value == 200000.0));
        assert!(c.iter().any(|c| c.field == "band" && c.text.as_deref() == Some("X")));
        let veh = |k: &str, crew: &str| tb(&format!("key = \"{k}\"\ncategory = \"ground-radar\"\nchassis = \"GM-569\"\n{crew}"));
        ctx.platforms.insert("dbs:ground:r1".into(), ("platforms/ground".into(), veh("r1", "[crew]\nvalue = 4\nclass = \"P\"\n[speed_max_road]\nvalue = 18.0\nclass = \"P\"\n")));
        let c = cross_object("platforms/ground", &veh("r2", "[crew]\nclass = \"I\"\n"), &ctx);
        assert!(c.iter().any(|c| c.field == "crew" && c.value == 4.0));
        assert!(c.iter().any(|c| c.field == "mass_combat" && c.value == 35500.0));
        assert!(c.iter().any(|c| c.field == "speed_max_road" && c.value == 18.0));
        let tank = |k: &str, side: &str| tb(&format!("key = \"{k}\"\ncategory = \"main-battle-tank\"\n{side}"));
        ctx.platforms.insert("dbs:ground:t1".into(), ("platforms/ground".into(), tank("t1", "[steel_hull_side]\nvalue = 0.08\nclass = \"P\"\n")));
        ctx.platforms.insert("dbs:ground:t2".into(), ("platforms/ground".into(), tank("t2", "[threat_hull_side]\nvalue = 0.02\nclass = \"P\"\n")));
        let c = cross_object("platforms/ground", &tank("t3", ""), &ctx);
        assert!(c.iter().any(|c| c.field == "armour_hull_side" && (c.value - 0.05).abs() < 1e-9));
        assert!(!cross_object("platforms/ground", &tank("t4", "[steel_hull_side]\nvalue = 0.03\nclass = \"P\"\n"), &ctx).iter().any(|c| c.field == "armour_hull_side"));
        let jet = |k: &str, nato: &str, extra: &str| tb(&format!("key = \"{k}\"\ncategory = \"fighter\"\nnato = \"{nato}\"\n{extra}\n[[engine]]\nkey = \"dbs:engine:{k}\"\n"));
        ctx.platforms.insert("dbs:aircraft:old".into(), ("platforms/air".into(), jet("old", "Flanker-H", "[range_internal_altitude]\nvalue = 3000000.0\nclass = \"P\"\n[speed_max_sea_level]\nvalue = 375.0\nclass = \"P\"\n")));
        for (k, sfc) in [("old", 2.0e-5), ("new", 2.5e-5)] { ctx.engines.insert(format!("dbs:engine:{k}"), tb(&format!("[sfc_dry]\nvalue = {sfc:e}\nclass = \"P\"\n"))); }
        let c = cross_object("platforms/air", &jet("new", "Flanker-H", "airframe = \"dbs:aircraft:old\""), &ctx);
        assert!(c.iter().any(|c| c.field == "range_internal_altitude" && c.value == 2400000.0));
        assert!(c.iter().any(|c| c.field == "speed_max_sea_level" && c.value == 375.0));
        let sub = |k: &str, extra: &str| tb(&format!("key = \"{k}\"\ncategory = \"ssk\"\n[displacement_submerged]\nvalue = 1000000.0\nclass = \"P\"\n[speed_max_submerged]\nvalue = 10.0\nclass = \"P\"\n{extra}"));
        ctx.platforms.insert("dbs:subsurface:s1".into(), ("platforms/subsurface".into(), sub("s1", "[power]\nvalue = 2000000.0\nclass = \"P\"\n[range_snorkel]\nvalue = 8000000.0\nclass = \"P\"\n[range_snorkel_speed]\nvalue = 4.0\nclass = \"P\"\n")));
        let c = cross_object("platforms/subsurface", &sub("s2", ""), &ctx);
        assert!(c.iter().any(|c| c.field == "power" && (c.value - 2.0e6).abs() < 1.0));
        assert!(c.iter().any(|c| c.field == "range_snorkel" && (c.value - 8.0e6).abs() < 1.0));
        assert!(c.iter().any(|c| c.field == "range_snorkel_speed" && c.value == 4.0));
    }

    #[test]
    fn uuv_models_replace_the_submarine_ones() {
        let tb = |x: &str| -> Table { x.parse().unwrap() };
        let f = |k: &str, v: f64| format!("[{k}]\nvalue = {v:?}\nclass = \"P\"\n");
        let mut ctx = Context::default();
        // Two manned submarines: a L^2 = 0.5 * 2 * 100^2 = 10 000 and 0.5 * 8 * 50^2 = 10 000 m3.
        ctx.platforms.insert("dbs:subsurface:k".into(), ("platforms/subsurface".into(), tb(&format!("key = \"k\"\ncategory = \"ssk\"\n{}{}{}{}{}",
            f("length", 100.0), f("beam", 2.0), f("displacement_submerged", 1.0e6), f("speed_max_submerged", 10.0), f("power", 2.0e6)))));
        ctx.platforms.insert("dbs:subsurface:m".into(), ("platforms/subsurface".into(), tb(&format!("key = \"m\"\ncategory = \"ssk\"\n{}{}", f("length", 50.0), f("beam", 8.0)))));
        let remus = format!("key = \"remus\"\ncategory = \"unmanned-underwater-vehicle\"\n{}{}{}{}{}{}", f("length", 1.85), f("beam", 0.19),
            f("displacement_submerged", 38.6), f("speed_max_submerged", 2.31), f("range_submerged", 67000.0), f("endurance", 36000.0));
        let u = tb(&remus);
        ctx.platforms.insert("dbs:subsurface:remus".into(), ("platforms/subsurface".into(), u.clone()));
        // Cross-object: no Admiralty power nor snorkel range; the target strength from the two
        // manned boats (geometric mean of a L^2 = 10 000 m3), not from the vehicle itself.
        let c = cross_object("platforms/subsurface", &u, &ctx);
        assert!(!c.iter().any(|c| c.field == "power" || c.field.starts_with("range_snorkel")));
        let ts = c.iter().find(|c| c.field == "target_strength").expect("target strength");
        let want = 25.0 + 10.0 * math::log10(0.5 * 0.19 * 1.85 * 1.85 / 10_000.0);
        assert!((ts.value - want).abs() < 0.051 && ts.model == "uuv-target-strength-v1", "{} {want}", ts.value);
        // Per object: the battery, not the typical-submarine echo.
        let o = compute_object("platforms/subsurface", &u);
        assert!(!o.iter().any(|c| c.model == "sonar-ts-v1"));
        let b = o.iter().find(|c| c.field == "battery_energy").expect("battery");
        assert!(b.value > 3.6e6 && b.value < 4.7e6 && b.unit == "J" && b.model == "uuv-battery-v1", "{}", b.value);
        assert_eq!(b.inputs, vec!["beam", "speed_max_submerged", "range_submerged", "endurance"]);
        // A published energy is kept; nothing published about the store (Seafox): no value.
        let published = tb(&format!("{remus}[battery_energy]\nvalue = 3.6e6\nclass = \"P\"\n"));
        assert!(!compute_object("platforms/subsurface", &published).iter().any(|c| c.field == "battery_energy"));
        let seafox = tb(&format!("key = \"seafox\"\ncategory = \"unmanned-underwater-vehicle\"\n{}{}", f("beam", 0.39), f("speed_max_submerged", 2.57)));
        assert!(!compute_object("platforms/subsurface", &seafox).iter().any(|c| c.field == "battery_energy"));
        // A manned submarine keeps its models.
        let k = tb("key = \"x\"\ncategory = \"ssk\"\n");
        assert!(compute_object("platforms/subsurface", &k).iter().any(|c| c.model == "sonar-ts-v1"));
    }

    #[test]
    fn radar_upgrade_aesa_and_seeker_models() {
        let tb = |x: &str| -> Table { x.parse().unwrap() };
        // radar-gain-v1: 80 km baseline x 1.33.
        let g = radar_gain(&tb("[range_max_baseline]\nvalue = 80000.0\nclass = \"P\"\n[range_gain]\nvalue = 1.33\nclass = \"P\"\n")).unwrap();
        assert_eq!(g.value, 106_400.0);
        // radar-aperture-v1: one reference of 680 modules at 91.2 km against 1 m2.
        let aesa = |key: &str, extra: &str| tb(&format!("key = \"{key}\"\nkind = \"radar-airborne-fire-control\"\n[technology]\nvalue = \"AESA\"\nclass = \"P\"\n{extra}"));
        let mut ctx = Context::default();
        ctx.sensors.push(aesa("ref", "[radiating_elements]\nvalue = 680\nclass = \"P\"\n[range_max]\nvalue = 120000.0\nclass = \"P\"\n[range_ref_rcs]\nvalue = 3.0\nclass = \"P\"\n[range_1m2]\nvalue = 91200.0\nclass = \"C\"\n"));
        let a = radar_aperture(&aesa("new", "[radiating_elements]\nvalue = 1360\nclass = \"P\"\n"), &ctx);
        // Twice the modules: 2^(3/4) = 1.68 times the range.
        assert_eq!(a[0].value, 153_000.0);
        assert!(radar_aperture(&aesa("pub", "[radiating_elements]\nvalue = 1360\nclass = \"P\"\n[range_max]\nvalue = 1.0\nclass = \"P\"\n"), &ctx).is_empty());
        // seeker-aperture-v1: 18 km for 0.2 m, so 0.1778 m gives 16 km.
        let mut ctx = Context::default();
        let msl = |extra: &str| tb(&format!("key = \"m\"\nkind = \"air-to-air-missile\"\n[guidance]\nvalue = \"active radar homing\"\nclass = \"P\"\n{extra}"));
        ctx.munitions.push(msl("[diameter]\nvalue = 0.2\nclass = \"P\"\n[seeker_range]\nvalue = 18000.0\nclass = \"P\"\n"));
        assert_eq!(seeker_aperture(&msl("[diameter]\nvalue = 0.1778\nclass = \"P\"\n"), &ctx).unwrap().value, 16_000.0);
        // A ship-killer is not measured against the air-to-air seekers.
        assert!(seeker_aperture(&tb("kind = \"anti-ship-missile\"\n[guidance]\nvalue = \"active radar homing\"\nclass = \"P\"\n[diameter]\nvalue = 0.3\nclass = \"P\"\n"), &ctx).is_none());
    }

    #[test]
    fn tnt_factors() {
        let tb = |x: &str| -> Table { x.parse().unwrap() };
        assert_eq!(tnt_factor(&tb("kind = \"heavyweight-torpedo\"\n"), false).unwrap().value, 1.30);
        assert_eq!(tnt_factor(&tb("kind = \"anti-ship-missile\"\n"), false).unwrap().value, 1.17);
        assert_eq!(tnt_factor(&tb("kind = \"anti-ship-missile\"\n[explosive_type]\nvalue = \"Octol\"\nclass = \"P\"\n"), false).unwrap().value, 1.54);
        assert_eq!(tnt_factor(&tb("[shell_explosive_mass]\nvalue = 3.0\nclass = \"P\"\n"), true).unwrap().value, 1.33);
        assert!(tnt_factor(&tb("kind = \"gun\"\n"), true).is_none());
        assert_eq!(tnt_factor(&tb("kind = \"contact-charge\"\n"), false).unwrap().value, 1.0);
    }

    #[test]
    fn decoy_loads() {
        let tb = |x: &str| -> Table { x.parse().unwrap() };
        let mut ctx = Context::default();
        ctx.decoys.insert("dbs:munition:mk-182-chaff".into());
        let jet = cross_object("platforms/air", &tb("key = \"j\"\n[crew]\nvalue = 1\nclass = \"P\"\n"), &ctx);
        assert_eq!(jet.iter().filter(|c| c.value == 60.0).count(), 2);
        assert!(cross_object("platforms/air", &tb("key = \"d\"\n[crew]\nvalue = 0\nclass = \"P\"\n"), &ctx).iter().all(|c| c.field != "chaff_load"));
        let small = cross_object("platforms/surface", &tb("key = \"s\"\n[displacement_full]\nvalue = 870000.0\nclass = \"P\"\n"), &ctx);
        assert!(small.iter().any(|c| c.field == "chaff_load" && c.value == 12.0));
        let fitted = cross_object("platforms/surface", &tb("key = \"f\"\n[displacement_full]\nvalue = 5.8e6\nclass = \"P\"\n[[store]]\nkey = \"dbs:munition:mk-182-chaff\"\n"), &ctx);
        assert!(fitted.iter().all(|c| c.field != "chaff_load"));
    }

    #[test]
    fn load_factor_transport_category() {
        let heavy = "category = \"aew\"\n[mass_max]\nvalue = 147400.0\nunit = \"kg\"\nclass = \"P\"\n[load_factor_max]\nclass = \"I\"\n";
        let c = compute_object("platforms/air", &heavy.parse().unwrap());
        assert!(c.iter().any(|c| c.field == "load_factor_max" && c.value == 2.5));
        let light = heavy.replace("147400.0", "4535.9");
        let c = compute_object("platforms/air", &light.parse().unwrap());
        assert!(c.iter().any(|c| c.field == "load_factor_max" && c.value == 3.3));
        let fighter = heavy.replace("aew", "fighter");
        assert!(!compute_object("platforms/air", &fighter.parse().unwrap()).iter().any(|c| c.field == "load_factor_max"));
    }

    #[test]
    fn compute_never_deletes_published_or_unrelated_values() {
        // Registry 49.1. A published table is never replaced, even when a model computes the field.
        let c = |field: &'static str, value: f64, note: &str| Computed { text: None, field, value, unit: "kg", model: "drop-tank-mass-v1", inputs: vec!["fuel_capacity"], note: note.into() };
        let published = "key = \"t\"\n\n[mass]\nvalue = 120.0\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n";
        assert_eq!(rewrite(published, &[c("mass", 125.0, "n")]), published);
        // A class C table its model no longer computes (an input became an estimate) is kept.
        let stale = "key = \"m\"\n\n[seeker_range]\nvalue = 15000.0\nunit = \"m\"\nclass = \"C\"\nmodel = \"seeker-aperture-v1\"\ninputs = [\"diameter\", \"guidance\"]\nnote = \"x\"\n";
        assert_eq!(rewrite(stale, &[]), stale);
        // Same result with a reworded note: byte for byte.
        let tank = "key = \"d\"\nkind = \"drop-tank\"\n\n[fuel_capacity]\nvalue = 1040.0\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n\n\
                    [mass]\nvalue = 124.8\nunit = \"kg\"\nclass = \"C\"\nmodel = \"drop-tank-mass-v1\"\ninputs = [\"fuel_capacity\"]\nnote = \"old wording\"\n";
        let t: Table = tank.parse().unwrap();
        let mut v = vec![c("mass", 124.8, "new wording")];
        let keep = settle_all(&t, &mut v, false);
        assert_eq!(rewrite_keep(tank, &v, &keep), tank);
        // A different result in a file outside the batch: frozen; inside the batch: recomputed in place.
        let mut v = vec![c("mass", 125.0, "new")];
        let keep = settle_all(&t, &mut v, true);
        assert_eq!((rewrite_keep(tank, &v, &keep).as_str(), v[0].value), (tank, 124.8));
        let mut v = vec![c("mass", 125.0, "new")];
        let keep = settle_all(&t, &mut v, false);
        let out = rewrite_keep(tank, &v, &keep);
        assert!(out.contains("value = 125.0") && !out.contains("124.8") && out.find("[fuel_capacity]") < out.find("[mass]"), "{out}");
    }

    #[test]
    fn compute_only_rewrites_the_batch() {
        // Registry 49.1, through the files: two drop tanks whose written masses predate the model's
        // rounding; a run that does not name them leaves them byte for byte, a run on one of them
        // recomputes only that one, and a new tank gets its values.
        let dir = std::env::temp_dir().join(format!("storm-49-1-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("munitions")).unwrap();
        let tank = |k: &str, vol: f64, fuel: f64, mass: f64| format!("key = \"{k}\"\nkind = \"drop-tank\"\n\n[fuel_volume]\nvalue = {vol:?}\nunit = \"m3\"\nclass = \"P\"\nsource = \"x\"\n\n\
            [fuel_capacity]\nvalue = {fuel:?}\nunit = \"kg\"\nclass = \"C\"\nmodel = \"drop-tank-fuel-v1\"\ninputs = [\"fuel_volume\"]\nnote = \"old\"\n\n\
            [mass]\nvalue = {mass:?}\nunit = \"kg\"\nclass = \"C\"\nmodel = \"drop-tank-mass-v1\"\ninputs = [\"fuel_capacity\"]\nnote = \"old\"\n");
        let (a, b) = (tank("a", 1.3, 1040.0, 124.8), tank("b", 1.7, 1360.0, 163.2));
        let (pa, pb) = (dir.join("munitions/a.toml"), dir.join("munitions/b.toml"));
        std::fs::write(&pa, &a).unwrap();
        std::fs::write(&pb, &b).unwrap();
        let none = BTreeSet::new();
        assert_eq!(apply_to(&dir, Some(&none)).unwrap().0, 0);
        assert_eq!((std::fs::read_to_string(&pa).unwrap(), std::fs::read_to_string(&pb).unwrap()), (a.clone(), b.clone()));
        let pc = dir.join("munitions/c.toml");
        std::fs::write(&pc, "key = \"c\"\nkind = \"drop-tank\"\n\n[fuel_volume]\nvalue = 1.0\nunit = \"m3\"\nclass = \"P\"\nsource = \"x\"\n").unwrap();
        let batch: BTreeSet<PathBuf> = [pa.clone(), pc.clone()].into_iter().collect();
        assert_eq!(apply_to(&dir, Some(&batch)).unwrap().0, 2);
        let na = std::fs::read_to_string(&pa).unwrap();
        assert!(na.contains("value = 125.0") && na.contains("value = 1040.0"), "{na}");
        assert_eq!(std::fs::read_to_string(&pb).unwrap(), b);
        let nc = std::fs::read_to_string(&pc).unwrap();
        assert!(nc.contains("[fuel_capacity]\nvalue = 800.0") && nc.contains("[mass]\nvalue = 96.0"), "{nc}");
        // A second run changes nothing.
        assert_eq!(apply_to(&dir, Some(&batch)).unwrap().0, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rewrite_is_idempotent_and_keeps_arrays_last() {
        let with_array = format!("{IRBIS}\n[[store]]\nkey = \"dbs:munition:x\"\nsource = \"x\"\n");
        let t: Table = with_array.parse().unwrap();
        let c = compute_object("sensors", &t);
        let once = rewrite(&with_array, &c);
        let twice = rewrite(&once, &compute_object("sensors", &once.parse().unwrap()));
        assert_eq!(once, twice);
        assert!(once.find("[range_1m2]").unwrap() < once.find("[[store]]").unwrap());
        assert!(once.parse::<Table>().is_ok());
    }

    #[test]
    fn surfaced_submarine_rcs_uses_the_emerged_volume() {
        // Lot V0c (rcs-sub-surfaced-v1): Astute, 7 400 t surfaced, 7 800 t submerged: 0.4 kt emerged,
        // 52 * sqrt(3000) * 0.4^1.5 = 721 m2, x 0.08 (point 26.62) = 57.6 m2 median.
        let t: Table = "key = \"ssn\"\n[displacement_surfaced]\nvalue = 7400000.0\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n\
                        [displacement_submerged]\nvalue = 7800000.0\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        let c = compute_object("platforms/subsurface", &t);
        let v = |f: &str| c.iter().find(|x| x.field == f).map(|x| (x.value, x.model)).unwrap();
        assert_eq!(v("rcs_mean"), (57.6, "rcs-sub-surfaced-v1"));
        assert_eq!(v("rcs_side"), (115.0, "rcs-aspect-v1"));
        // Without the submerged displacement, no cross-section.
        let t: Table = "key = \"s\"\n[displacement_surfaced]\nvalue = 7400000.0\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        assert!(compute_object("platforms/subsurface", &t).iter().all(|x| x.field != "rcs_mean"));
    }

    #[test]
    fn ship_formula_matches_skolnik() {
        // 9 650 t destroyer at 3 GHz: 52 * sqrt(3000) * 9.65^1.5 = 85 400 m2 (about 49 dBsm)
        let t: Table = "key = \"ddg\"\n[displacement_full]\nvalue = 9650000.0\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        let c = compute_object("platforms/surface", &t);
        assert_eq!(c.len(), 6); // median cross-section, four aspects, radiated noise
        assert_eq!(c[0].value, 85_400.0);
        // Lot M28 (rcs-aspect-v1): bow 0.5, beam 2, stern 0.6, from above 1 times the median.
        let v = |f: &str| c.iter().find(|x| x.field == f).map(|x| (x.value, x.model)).unwrap();
        assert_eq!(v("rcs_front"), (42_700.0, "rcs-aspect-v1"));
        assert_eq!(v("rcs_side"), (171_000.0, "rcs-aspect-v1"));
        assert_eq!(v("rcs_rear"), (51_200.0, "rcs-aspect-v1"));
        assert_eq!(v("rcs_top"), (85_400.0, "rcs-aspect-v1"));
        let v: Table = "key = \"visby\"\n[displacement_full]\nvalue = 650000.0\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n\
                        [low_observable]\nvalue = \"naval-stealth\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        let c = compute_object("platforms/surface", &v);
        assert_eq!(c[0].model, "rcs-lo-v1");
        assert_eq!(c[0].value, 14.9); // 1 490 m2 - 20 dB
    }

    #[test]
    fn aircraft_size_and_stealth() {
        let a = |l: f64, lo: &str| -> f64 {
            let mut src = format!("key = \"a\"\n[length]\nvalue = {l:?}\nunit = \"m\"\nclass = \"P\"\nsource = \"x\"\n");
            if !lo.is_empty() { src += &format!("[low_observable]\nvalue = \"{lo}\"\nclass = \"P\"\nsource = \"x\"\n"); }
            compute_object("platforms/air", &src.parse().unwrap())[0].value
        };
        assert_eq!(a(19.4, ""), 6.0);              // table point
        assert!(a(14.8, "") > 2.0 && a(14.8, "") < 2.3);
        assert_eq!(a(4.15, ""), 0.25);             // below the table: square of the length
        let f35 = a(15.7, "generation-5");
        assert!(f35 > 0.0010 && f35 < 0.0018, "{f35}"); // about -29 dBsm
    }

    #[test]
    fn aircraft_shape_and_aspect() {
        // rcs-air-shape-v1 (lot M28, point 1.5): family shape factor and aspect factors.
        let all = |cat: &str, l: f64, lo: &str| -> Vec<(&'static str, f64)> {
            let mut src = format!("key = \"a\"\ncategory = \"{cat}\"\n[length]\nvalue = {l:?}\nunit = \"m\"\nclass = \"P\"\nsource = \"x\"\n");
            if !lo.is_empty() { src += &format!("[low_observable]\nvalue = \"{lo}\"\nclass = \"P\"\nsource = \"x\"\n"); }
            rcs_air(&src.parse().unwrap()).into_iter().map(|c| (c.field, c.value)).collect()
        };
        // A 19.4 m fighter: 6 m2 ahead, x5 beam, x1.5 tail, x6 from above.
        assert_eq!(all("fighter", 19.4, ""), vec![("rcs_front", 6.0), ("rcs_side", 30.0), ("rcs_rear", 9.0), ("rcs_top", 36.0)]);
        // Same length, other shapes: a bomber 1.5 times the table ahead, an attack helicopter half.
        assert_eq!(all("bomber", 19.4, "")[0].1, 9.0);
        assert_eq!(all("attack-helicopter", 19.4, "")[0].1, 3.0);
        assert_eq!(all("transport", 19.4, "")[1].1, 18.0);
        // Generation 5: -33 dB ahead, -25 dB on the beam, -20 dB from the tail.
        let f = all("fighter", 15.7, "generation-5");
        assert!(f[1].1 / f[0].1 > 30.0 && f[1].1 / f[0].1 < 33.0, "{f:?}");
        assert!(f[2].1 / f[0].1 > 29.0 && f[2].1 / f[0].1 < 31.0, "{f:?}");
        // A ground vehicle: its side 1.5 times its front.
        let g: Table = q("length", 9.0).parse().unwrap();
        let c = compute_object("platforms/ground", &g);
        let v = |f: &str| c.iter().find(|x| x.field == f).map(|x| x.value).unwrap();
        assert_eq!((v("rcs_front"), v("rcs_side"), v("rcs_rear"), v("rcs_top")), (400.0, 600.0, 400.0, 600.0));
    }

    #[test]
    fn fuel_and_visual() {
        let src = "key = \"a\"\n[fuel_internal]\nvalue = 3175.0\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n\
                   [range_ferry]\nvalue = 3222480.0\nunit = \"m\"\nclass = \"P\"\nsource = \"x\"\n\
                   [height]\nvalue = 4.8\nunit = \"m\"\nclass = \"P\"\nsource = \"x\"\n";
        let c = compute_object("platforms/air", &src.parse().unwrap());
        let fuel = c.iter().find(|c| c.field == "fuel_per_distance").unwrap();
        assert_eq!(fuel.value, 0.000985);
        let vis = c.iter().find(|c| c.field == "visual_range").unwrap();
        assert_eq!(vis.value, 8_300.0); // 4.8 m / 2 arcmin = 8.25 km
    }

    #[test]
    fn ross_noise_of_a_destroyer() {
        let t: Table = "key = \"x\"\n[displacement_full]\nvalue = 9650000.0\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        let c = noise_ross(&t).unwrap();
        // 94 + 9 log10(9650) = 129.86 dB
        assert_eq!(c.value, 129.9);
    }

    #[test]
    fn explosive_fill_from_family_ratio() {
        let m = |k: &str, kind: &str, w: f64, e: Option<f64>| -> (String, Table) {
            let mut src = format!("key = \"{k}\"\nkind = \"{kind}\"\n[warhead_mass]\nvalue = {w:?}\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n");
            if let Some(e) = e { src += &format!("[explosive_mass]\nvalue = {e:?}\nunit = \"kg\"\nclass = \"P\"\nsource = \"x\"\n"); }
            (k.to_string(), src.parse().unwrap())
        };
        let items = vec![m("a", "anti-ship-missile", 224.0, Some(97.5)), m("b", "anti-ship-missile", 145.0, None),
                         m("c", "heavyweight-torpedo", 300.0, Some(300.0)), m("d", "surface-to-air-missile", 70.0, None)];
        let fr = explosive_fractions(&items);
        let b = explosive_fill(&items[1].1, &fr).unwrap();
        assert_eq!(b.value, 63.1); // 145 * 97.5 / 224
        assert!(explosive_fill(&items[0].1, &fr).is_none()); // published fill kept
        assert!(explosive_fill(&items[3].1, &fr).is_none()); // no anti-air reference
    }

    #[test]
    fn warhead_torpedo_and_shell_models() {
        let tb = |src: &str| -> Table { src.parse().unwrap() };
        let pv = |f: &str, v: f64| format!("[{f}]\nvalue = {v:?}\nunit = \"x\"\nclass = \"P\"\nsource = \"x\"\n");
        let a = ("a".to_string(), tb(&format!("key = \"a\"\nkind = \"air-to-air-missile\"\n{}{}", pv("mass", 160.0), pv("warhead_mass", 20.0))));
        let b = ("b".to_string(), tb(&format!("key = \"b\"\nkind = \"air-to-air-missile\"\n{}[warhead_mass]\nclass = \"I\"\n", pv("mass", 190.0))));
        let w = warhead_fill(&b.1, &warhead_fractions(&[a, b.clone()])).unwrap();
        assert_eq!(w.value, 23.8); // 190 * 20 / 160
        assert!(!rewrite("key = \"b\"\n[warhead_mass]\nclass = \"I\"\n", &[w]).contains("class = \"I\""));
        let t1 = ("t1".to_string(), tb(&format!("key = \"t1\"\nkind = \"heavyweight-torpedo\"\n{}{}{}", pv("mass", 1663.0), pv("diameter", 0.533), pv("length", 5.79))));
        let t2 = tb(&format!("key = \"t2\"\nkind = \"heavyweight-torpedo\"\n{}{}", pv("diameter", 0.533), pv("length", 7.9)));
        let m = torpedo_mass(&t2, &torpedo_density(&[t1])).unwrap();
        assert!((m.value - 2270.0).abs() < 10.0, "{}", m.value);
        let g = ("g".to_string(), tb(&format!("key = \"g\"\n{}{}", pv("caliber", 0.1), pv("shell_explosive_mass", 1.5))));
        let h = tb(&format!("key = \"h\"\n{}", pv("caliber", 0.05)));
        assert_eq!(shell_fill(&h, &shell_constant(&[g])).unwrap().value, 0.187); // 1.5 / 8 = 0.1875, 3 significant digits
    }

    #[test]
    fn no_reference_target_no_value() {
        let t: Table = "key = \"x\"\n[range_max]\nvalue = 1.0\nunit = \"m\"\nclass = \"P\"\nsource = \"x\"\n".parse().unwrap();
        assert!(compute_object("sensors", &t).is_empty());
    }

    #[test]
    fn a_machine_gun_fires_ball_rounds() {
        let tb = |s: &str| -> Table { s.parse().unwrap() };
        let pv = |f: &str, v: f64| format!("[{f}]\nvalue = {v:?}\nunit = \"x\"\nclass = \"P\"\nsource = \"x\"\n");
        let g = ("g".to_string(), tb(&format!("key = \"g\"\n{}{}", pv("caliber", 0.1), pv("shell_explosive_mass", 1.5))));
        let kord = tb(&format!("key = \"k\"\n{}{}{}", pv("caliber", 0.0127), pv("bullet_mass", 0.0483), pv("muzzle_velocity", 860.0)));
        assert!(shell_fill(&kord, &shell_constant(&[g])).is_none(), "no explosive fill under 20 mm");
        let e = small_arms_energy(&kord).unwrap();
        assert_eq!(e.value, 0.00427); // 0.5 x 0.0483 x 860^2 = 17.9 kJ / 4.184 MJ
        let cannon = tb(&format!("key = \"c\"\n{}{}{}", pv("caliber", 0.030), pv("bullet_mass", 0.4), pv("muzzle_velocity", 960.0)));
        assert!(small_arms_energy(&cannon).is_none());
    }
}
