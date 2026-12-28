<#
.SYNOPSIS
  Rebuilds STORM on Windows in one go: engine, command line, interface, application.

.DESCRIPTION
  Steps, stopping at the first error:
    1. git pull (skipped with -NoPull)
    2. cargo build --release                 (storm.exe, storm-tools.exe)
    3. npm install (when dependencies change), npm run build   (interface)
    4. cargo build --release -p storm-app    (storm-app.exe, with the fresh interface)
       then STORM Editor (lot P18.1): npm run build in app\editor-ui and
       cargo build --release -p storm-editor (storm-editor.exe, beside storm-app.exe)
    5. storm-dbs cloned beside storm (first time) or updated, then storm-tools dbs-images
                                             (photos and credits next to the executables) and
                                             storm-tools dbs-orbits (orbit file of the checks,
                                             target\release\orbits-dev.tle, set as STORM_ORBITS)
    6. storm-tools third-party-notices: THIRD-PARTY-NOTICES.txt, LICENSE.txt and CREDITS.md next to
       the executables (About box; installed by the installer)
    7. prints the version of what was built
  Options:
    -Check    : also runs the reference bench, the demo and the thirteen built-in scenarios (5 min), one with space on,
                and compares their fingerprints with the container's
    -Archive  : copies the four executables (STORM Editor too) to STORM\versions\v<version>\ on pCloud
                (and the installer, when built with -Installer)
    -Installer: also builds the Windows installer (NSIS, per user, lot P13.3) with signed updates:
                Tauri's command line is installed once (cargo install tauri-cli); the update key
                is created once in %USERPROFILE%\.storm\ and never leaves this PC; the address
                where updates will be published is read from %USERPROFILE%\.storm\update-url.txt
                (a placeholder until there is one)
    -NoPull   : builds the local copy as it is

.EXAMPLE
  .\build.cmd
  .\build.cmd -Check
  .\build.cmd -Check -Archive
  .\build.cmd -Check -Installer -Archive
#>
param(
  [switch]$Check,
  [switch]$Archive,
  [switch]$Installer,
  [switch]$NoPull
)

$ErrorActionPreference = 'Stop'
$Root = $PSScriptRoot
# Rebuilt base (lot P10.8); the old format 10 base is no longer read since lot 130.
$Base = Join-Path $Root 'data\base\storm-base-osint.bin'
# Developer's folders (lot D2): the application has no path of this PC in its code. When they exist, they are
# written into the untracked file %USERPROFILE%\.storm\paths.toml (see Set-DevPaths), which the application
# reads after the environment variables and the folders chosen in its options: logs in the project folder
# on pCloud, geographic data in D:\STORM-geo, packs built by storm-geo-pack.ps1 in C:\STORM-build\geo-pack.
$DevProject = 'P:\Mes projets\claude\STORM'
$DevPaths = [ordered]@{ log_dir = "$DevProject\journaux"; geo_dir = 'D:\STORM-geo'; pack_dir = 'C:\STORM-build\geo-pack' }
$Versions = "$DevProject\versions"  # string, not Join-Path: no error when P: is absent
# Expected fingerprints (see the lot fiches); update when a lot changes them on purpose.
# 04/12/2026 (decision of P): the Typhoon flight "Richthofen" of crepuscule-baltique is German (nation = "DE").
# Lot M15 (04/12/2026): perf-propeller-v1 recalibrated on the published ferry range (point 2.18) changes the fuel
# flows of 30 propeller aircraft and every scenario that flies them.
# P17 suite (04/12/2026): drone infrared (ir-propeller-v1) and small-drone cross-sections (rcs-small-uav-v1), FPV links,
# UUV battery data, side-scan survey, vehicle heights in ground sight and contact hand-over change most fingerprints.
# Dashboard in English (03/12/2026): the duplicate Narwhal entry of the Horizon class (3 mounts) removed, 2 mounts
# per the source; fingerprints of groupe-aeronaval and of the demonstration recomputed.
# Lot P16.5 wave 7 (03/12/2026, decisions of P): FA-50PL, Greek F-16 Viper Block 72, Pandur II IFV and Pohjanmaa
# renumber the platform indices again and move the family medians.
# Lot P16.5 wave 6 (03/12/2026): 12 Turkish and Greek complements (M60A3, Cobra II, TRG-300, Hisar-A+, Dogan, Hisar OPV,
# La Combattante III, Zubr, Osprey, Anka, S-70B) renumber the platform indices again and move the family medians.
# Lot P16.5 wave 5 (03/12/2026): 18 Dutch, Belgian, Portuguese and Central European platforms (Holland, Rotterdam,
# Vasco da Gama, Pandur II, Zuzana 2, M-84, Leopard 2A7HU, AH-1Z...) renumber the platform indices again and move the family medians.
# Lot P16.5 wave 4 (03/12/2026): 38 Romanian, Bulgarian, Turkish and Greek platforms (TR-85M1, LAROM, Tetal, Wielingen,
# Barbaros, Gabya, Istif, Altay, Elli, Kimon, Roussen, F-4E...) renumber the platform indices again and move the family medians.
# Lot P16.5 wave 3 (03/12/2026): 29 Polish, Nordic and Baltic platforms (Leopard 2A5, M1A1 FEP, Dana, Rak, Poprad,
# W-3 Sokol, Kaszub, Skjold, Ula, Thetis, Koster...) renumber the platform indices again and move the family medians.
# Lot P16.5 wave 2 (02/12/2026): 17 common NATO aircraft and ships (UH-60M, Mi-17, Mi-24, C-390, P-3C, Type 209,
# Karel Doorman...) renumber the platform indices again and move the family medians.
# Lot P16.5 wave 1 (02/12/2026): 41 common NATO ground platforms (tanks, artillery, air defence, radars) renumber the
# platform indices in every fingerprint, and the family medians move (side armour of armoured vehicles, crew of air
# defence launchers, warhead fraction of missiles).
# Lot P16.4 (02/12/2026): 95 German, Italian and Spanish platforms renumber the platform indices in every fingerprint, and
# the family medians move (M2HB ammunition of the Stryker and Boxer in tempete, Gotland fuel through the Admiralty coefficient).
# 02/12/2026: the Sachsen class (F124) gets its 76 mm gun, two MLG 27 and its MU90 torpedoes, and the F123, F125 and
# K130 their MLG 27: every scenario with a German frigate changes, and the demo.
# 02/12/2026 (audit of guns): internal guns of the Typhoon, Gripen C/E, F-35A, MiG-31BM and Su-24M, Phalanx,
# Goalkeeper, DS30B, Narwhal and KBA on eight ships, Spike-LR on the Puma: crepuscule, groupe-aeronaval,
# test-ia-contre-ia, tempete (with and without space) and the demo change.
# 02/12/2026 (Test 1 Naval): ships hit across their hull (ship-hit-v1), anti-ship minimum range (asm-min-range-v1),
# NSM of the Type 23 and 45: tempete (with and without space) and the demo change.
# Lot P15 (30/11/2026): weather fronts in crepuscule, tempete and espace changed theirs and the space demo's.
# Lot P16.3 (01/12/2026): 16 British platforms and 7 munitions renumber the platform indices and shift the family
# averages of computed warhead and explosive fractions (Hellfire of the MQ-9A in tempete-baltique: 4.27 -> 4.16 kg).
# Lot P16.2 (01/12/2026): 38 French platforms added to the base renumber the platform indices serialised in every
# fingerprint (outputs identical line for line), and the rotorcraft fuel fraction moves the Dauphin's fuel in groupe-aeronaval.
# Lot P16.9 (03/12/2026): 35 Russian platforms renumber the platform indices and shift the family averages of
# computed values (engines, payload, sensors); 57 Russian formations are appended (no effect on the fingerprints).
# Points 7.3 and 3.9 (03/12/2026): strike aircraft share a time on target (ia-kaliningrad, crise, tempete, geo demo)
# and minehunters sweep at 6 to 10 kn (tempete).
# Series 1 (03/12/2026, points 7.14-7.16): the AI flies its strikes in flights with a launch threshold (doctrine:
# ia-kaliningrad, crise, tempete, geo demo), puts its free long-range launchers in its strikes (test-ia-contre-ia:
# Iskander-M alone; tempete: with the aircraft, in one group with a chosen time on target). Bench and scripted
# scenarios unchanged (the planning enters the fingerprint only once used).
# Points 24.28 and 24.31 (04/12/2026): ground vehicles take their published height (silhouette and lines of sight
# between ground units: every scenario with ground units or sites), a contact whose object is destroyed passes to
# another object it covers; frappe-antinavire, frappe-mixte, groupe-aeronaval, raid-baltique and satcom-demo unchanged.
# Bench unchanged (separate world).
# Night of 05/12/2026 (points 7.2, 7.4, 7.8, 26.3, 1.6, 24.36): air tactics of the crews (crank, notch, emcon by
# threat, attack profiles), air logistics (loadout at rearm, continuous patrols, aerial refuelling, AEW and tanker
# missions; AI doctrines turn the relief on), AI reaction delay and coordination by difficulty, AI submarine depth,
# submarine radiated noise (battery, snorkel, nuclear), infrared split (seekers: heat; imagers: + airframe) with
# turboprops and turboshaft helicopters (base recompiled), each AI salvo round checked against the allowed escalation
# level. frappe-antinavire, frappe-mixte, suwalki-bataillon, gnss-, warning- and counterspace-demo unchanged.
# Bench unchanged (separate world).
# Lot M22 (05/12/2026): submarine depth as an engine reflex (crepuscule-baltique, groupe-aeronaval, raid-baltique,
# tempete-baltique, test-ia-contre-ia and the demo change); naval AI missions and minefield channels leave the
# 5-minute fingerprints unchanged. Bench unchanged.
# 05/12/2026: NATO and Russian doctrines turn the relief from the base on (point 26.19): the six AI
# scenarios, SpaceDemo and GeoDemo change. Bench unchanged.
# Lot M23 (05/12/2026, point 7.5 artillery part): the AI's batteries support the units in contact, prepare its
# ground attacks and answer the enemy artillery identified; every fingerprint unchanged (no such fire in the
# 5-minute windows nor in the demonstrations). Bench unchanged.
# Lot M25 (05/12/2026, point 7.9, campaign AI against AI): attack hold, effort dwell, a formation in the zone of
# its attack holds it, detour hysteresis, depth reflex on located contacts with a 5 min hold (save format 45):
# raid-baltique, test-ia-contre-ia, tempete-baltique (with and without space), crise-baltique and GeoDemo change.
# Lot M26 (05/12/2026): the Orlan-10 gets its electro-optical payload (two new sensors renumber the sensor models;
# the red AI flies its drones on reconnaissance) and three radars locate weapons: ia-kaliningrad, test-ia-contre-ia,
# tempete (with and without space), crise-baltique, the geopolitics demo and the demo change. Bench unchanged.
# Lot M26, points 26.29 and 26.30 (05/12/2026): a recon aircraft stays over its zone until its bingo fuel (2 h at
# most) and the Russian attack hold share goes from 0.4 to 0.3: only GeoDemo changes (the 5-minute windows and the
# other demonstrations are unchanged). Bench unchanged.
# Lot M27 (06/12/2026, point 7.6): operational manoeuvre of the AI's ground forces (fix and outflank, reserve held
# and committed, chained phases, withdrawal; the commander's state records its formations): ia-kaliningrad,
# raid-sebastopol and tempete-baltique (with and without space), test-ia-contre-ia, crise-baltique and GeoDemo
# change. Bench and demo unchanged.
# Lot M27, end (06/12/2026): red reinforced in test-ia-contre-ia (22 formations, 227 ground units): test-ia-contre-ia
# changes. Bench and demo unchanged.
# Lot M28 (06/12/2026): radar cross-section by shape and aspect (rcs-air-shape-v1, rcs-aspect-v1: a ship or an
# aircraft is seen bigger by the beam or from above than head-on), base format 25 (dead imported structures removed,
# draught, sensor places and helicopter decks compiled), sensor places of the ships given to the damage model (save
# format 47): every scenario fingerprint, the space checks, intel, the four demonstrations of P11, GeoDemo and the demo
# change (the cleanup alone changes none). Bench unchanged.
# Lot M29 (06/12/2026, scenario format and objectives): blue objectives added to ia-kaliningrad, crise-baltique and
# espace-baltique (point 27.60), so those three scenarios, espace-baltique with space, SpaceDemo and GeoDemo change;
# loader checks, accepted spellings and the hold of "tenir"/"interdire" for phases and ends (save format 48) change
# no other fingerprint. Bench and demo unchanged.
# Lot M30a (06/12/2026): naval, mines, ocean, space, sensors and electronic warfare (registry 27.10-27.22): masts of
# the submarines (radar detectors at 20 m or less), pings heard by passive sonars, reverberation, domain told after
# 3 hits over 20 s, sea-search mode of the airborne Doppler radars, damaged passive sensors, mine bursts and minelaying
# as an act, one replenishment rig per side, the AI's radar, communications and laser rules, lasers fitted switched
# off, satellites neutralised only under the space weapons rule, satcom jammers heard from space: groupe-aeronaval,
# ia-kaliningrad, raid-baltique, raid-sebastopol, reseaux-baltique, test-ia-contre-ia, tempete-baltique,
# crise-baltique, three space checks, SatcomDemo, CounterDemo, SpaceDemo, GeoDemo and the demo (classification
# timing) change. Bench unchanged.
# Lot M30 (06/12/2026, registry 27.10-27.25, m30a + m30b integrated): sub masts and sonar pulses, mines,
# ocean floor, space, sensors (classification after 20 s, Doppler radars see ships), jammers by kind, AI plan and reserve,
# weapons tight for every weapon, bridges, doctrines; test-ia-contre-ia back to its forces before the red reinforcement.
# Lot M31 (07/12/2026, branch m31-ameliorations: neutral side, AI manoeuvre limits, air base fuel, delegation, flight
# plans, escort jamming, artillery setting up, naval logistics, side-scan moored mines; base recompiled with draughts and
# sensor places; save format 51): changed: espace-baltique, raid-sebastopol, test-ia-contre-ia, tempete-baltique, space espace-baltique, space tempete-baltique, space raid-sebastopol, spacedemo, geodemo. Bench unchanged. The demo fingerprint is left as it
# was (2,000-unit demo not run in the container, rule of P of 06/12/2026): to be confirmed by build.cmd -Check.
# Base recompiled with the Puma 6x6 (storm-dbs puma-6x6 fc99928, 07/12/2026): the new platform shifts the base
# indices, so these changed: crepuscule-baltique, espace-baltique, ia-kaliningrad, raid-sebastopol, reseaux-baltique, suwalki-bataillon, test-ia-contre-ia, tempete-baltique, crise-baltique, space crepuscule-baltique, space espace-baltique, space tempete-baltique, space raid-sebastopol, intel, gnss, satcom, counter, spacedemo, geodemo. Bench unchanged; demo left to build.cmd -Check.
# Lot V0b (07/12/2026, branch v0a-behaviour: registry 26.46, 27.2 to 27.5; save format 52): changed:
# crepuscule-baltique, ia-kaliningrad, raid-baltique, raid-sebastopol, reseaux-baltique, test-ia-contre-ia,
# crise-baltique, space crepuscule-baltique, space raid-sebastopol, intel, geodemo. Bench unchanged. The demo
# fingerprint is left as it was (2,000-unit demo not run in the container): to be confirmed by build.cmd -Check.
# Hypotheses H2 naval (09/12/2026, branch h2-naval, points 2c.3, 3.7, 3.8): replenishment speed 16 kn, fuel
# 85 kg/s and stores 8.8 kg/s (NWP 4-01.4); other constants kept with their justification. Bench, the thirteen
# scenarios, the four with space and the geopolitics demo unchanged (no replenishment within their windows).
# Lot H5 (09/12/2026, registry 15.7, 15.10, 24.29, 24.39: racetrack in a polygon, fallback zone as a polygon,
# climatological weather of the editor's assistant, underwater drones launched and recovered by a ship, drift of a
# drone with a flat battery, eye height of the vehicles): every fingerprint unchanged (container).
# Lot H1 (09/12/2026, branch h1-sensors, register points 1.2, 1.3, 3.2): APG-81 published range and
# radar-aperture-v1 recalibrated (storm-dbs 38c184c), NCTR half-angle 60 -> 30 deg (jet engine modulation),
# default ESM sensitivity -60 -> -65 dBm (RWR, NAWCWD handbook), dipping sonar source level 220 -> 217 dB:
# changed: crepuscule-baltique, raid-baltique, test-ia-contre-ia, tempete-baltique, space crepuscule-baltique,
# space tempete-baltique, geodemo. Bench unchanged. The demo fingerprint is left as it was (2,000-unit demo
# not run in the container): to be confirmed by build.cmd -Check.
# Base recompiled from storm-dbs h4-data (09/12/2026, registry 14.9, 3.13, 3.11: Sky Sabre fire group with a separate
# Giraffe AMB radar, Bay class weapons, machine guns of eleven platforms, Leopard 2 shaped-charge armour): changed:
# espace-baltique, test-ia-contre-ia, tempete-baltique, space espace-baltique, space tempete-baltique, spacedemo, counter.
# Bench, intel, gnss, satcom, warning and geodemo unchanged; demo left to build.cmd -Check.
# 10/12/2026 (night integration, branch nuit: n1-defauts, b15-calib, n4-ir, n3-sub-noise, n5-covered,
# n2-ship-calib; save format 55, base format 27, base from storm-dbs nuit): new default engagement
# doctrine, ship damage recalibration and damage-control quality, IR suppressors, submarine noise,
# covered objects. Changed: frappe-antinavire, frappe-mixte, groupe-aeronaval, raid-baltique,
# raid-sebastopol, reseaux-baltique, test-ia-contre-ia, tempete-baltique, space tempete-baltique,
# space raid-sebastopol, intel, spacedemo, geodemo. Bench, gnss, satcom, warning, counter unchanged.
# 13/12/2026 (registry 26.53, 26.28, 26.37): land-only force ratio of the attack, AI speed-ups,
# aircraft at bingo fuel not tasked, close air support, armed fighters not taken for AEW, a lone
# bearing no longer refreshes a located track, red stores and M1A2 reserve in test-ia-contre-ia.
# Changed: crepuscule-baltique, groupe-aeronaval, ia-kaliningrad, test-ia-contre-ia,
# tempete-baltique, crise-baltique, geodemo, demo (continuous = resume = replay, container).
# Bench, intel unchanged; space crepuscule and tempete changed (build.cmd -Check of P).
# 13/12/2026 (registry 26.37): an attack called off is resumed above the hold threshold
# (times 1.1): no fingerprint changes.
# 13/12/2026 (registry 26.28 b): attack helicopters reckoned by their ground kit (reach and rounds):
# changed test-ia-contre-ia, tempete-baltique; bench, demo, geodemo unchanged; space to be read on
# build.cmd -Check.
# 13/12/2026 (registry 14.20 to 14.23, 24.34; base from storm-dbs c-data): ship lists of eight
# classes (status 2026, commissioning years, Orkan class in refit, Jaskolka on trials), MQ-4C empty
# mass published: bench, the 13 scenarios and geo-demo unchanged (container); demo, space and intel
# to be read by build.cmd -Check.
$BenchHash = '212722c3450212c3'
# 07/12/2026 (lot V0a): demo fingerprint confirmed by build.cmd -Check on P's PC (state of M31 with
# the base recompiled from storm-dbs puma-6x6): a88612e858929e9f, continuous = resume = replay.
# Same value after the auto_engage speed-up of the same day (the demo had fallen to 1.7x).
# 08/12/2026 (lot V0b): AIP base, decks and sea state, lost operator links: a88612e858929e9f ->
# 3f94b3e935adf490 (continuous = resume = replay, container).
# 08/12/2026 (lot V0e data): base from storm-dbs 0349121 (surfaced submarine RCS, FPV battery,
# Global Hawk wing): c67d4a3a58cf2d4c -> 6cb9868fba98d714 (continuous = resume = replay, container).
# 09/12/2026 (registry H 3.1 and 3.6): base from storm-dbs h3-tor 8e31de4 (Tor single-shot Pk 0.8) and
# rocket dispersion 24 mrad: bench, the 13 scenarios, the 4 with space, intel, GNSS, satcom, warning,
# counter-space, SpaceDemo and GeoDemo unchanged. Demo not run in the container: to be confirmed by
# build.cmd -Check.
# 10/12/2026 (night integration, branch nuit, save format 55, base format 27): 466df52e7b1978d4 ->
# 7531791c07d76b5b (continuous = resume = replay, container, with orbits-dev.tle).
# 17/12/2026 (lot P20.2, nine infantry sections and five weapons added to the base): 305f4e7f3e538c4d ->
# 86c5dd619e0fbc66, read by build.sh --check on P's Mac (continuous = resume = replay).
# 17/12/2026 (registry 42.3, 19 Russian platforms and 10 munitions): 86c5dd619e0fbc66 -> d704222ab3e00516,
# read by build.sh --check on P's Mac (continuous = resume = replay).
# 18/12/2026 (registry 46.5, air track continuity): d704222ab3e00516 -> 6046b02c8c9eb561 (read on P's Mac and in the
# container; omitted from the 46.5 patch). Registry 46.7 (turn to an ordered point): -> 871c41046e1d6194 (container,
# continuous = resume = replay).
# 19/12/2026 (registry 46.13 escort pace, 46.14 climb at cruise speed): -> 993d0d8b5ed9bbe2 (container,
# continuous = resume = replay).
# Registry 46.6 (19/12/2026): aircraft closer together than the sensors resolve are one contact (raids), ghost contacts merged: the demo, the scenarios with aircraft tracked by radar, intel and geo-demo change (read on P's Mac); bench, frappe-*, crepuscule, espace, raid-sebastopol and the other demos unchanged.
# Registry 46.6 bis (19/12/2026): fast aircraft's contacts, ESM motion analysis outside the gate: the demo, ten scenarios (crepuscule and tempete also with space), intel and geo-demo change (read on P's Mac); bench, espace, frappe-antinavire, raid-sebastopol, suwalki and the other demos unchanged.
# Registry 21/12/2026 (P, TA-02, v0.0.194): air-to-air shots at 45/25 %, 2 km error limit, missiles of a merged contact passed on: the demo changes too (read on P's Mac).
# Registry 21/12/2026 (P, v0.0.195, second reading): a damaged aircraft no longer fires on its own; flat rule extended to the radar-guided missiles of ships and ground units: raid-baltique, raid-sebastopol (with and without space), reseaux-baltique, test-ia-contre-ia, tempete-baltique (with and without space), intel (suwalki) and the demo change (read on P's Mac); bench, geo-demo and the others unchanged.
# Registry 21/12/2026 (P, v0.0.195, third reading): flat-rule missiles locked from the launch on the aircraft the contact names: test-ia-contre-ia, tempete-baltique (with and without space) and the demo change (read on P's Mac); the others unchanged.
# Registry 21/12/2026 (P, v0.0.197): air-to-air error limit 5 km, radar lit to fire kept (hysteresis), AIM-120D in the base: test-ia-contre-ia, tempete-baltique (with and without space), geo-demo and the demo change (read on P's Mac); bench and the others unchanged.
# storm-dbs 21/12/2026 (TA-04): published F-35A loadouts « Frappe en soute » (rearming catalog): crepuscule-baltique, test-ia-contre-ia, tempete-baltique (crepuscule and tempete also with space) change (read on P's Mac); bench, demo and the others unchanged.
# P, 21/12/2026 (TA-04): a strike's 5 min without a shot count from its zone's edge, not from its departure (it went home as it entered its zone after a long transit): ia-kaliningrad, tempete-baltique (with and without space), crise-baltique and geo-demo change (read on P's Mac); bench, intel, the other demos and the demo unchanged.
# storm-dbs 26/12/2026 (missing data, packet 1): size, mass, road speed and RCS of 50 ground vehicles, stores of the Bayraktar TB3 and Aksungur: every scenario with one of these vehicles changes (espace, ia-kaliningrad, raid-sebastopol, suwalki, test-ia, tempete, crise; also with space), intel, space-demo, geo-demo and the demo (read on P's Mac); bench, the 7 other scenarios and the other demos unchanged.
# storm-dbs 26/12/2026 (computed values brought up to date, dbs-compute --all): specific consumption of 10 turbofans, payload bounds, heights and drop tanks of 44 files, 3.7 % at most: the demo changes (read on P's Mac; same program with the former base: 322ce9bb409361b3); bench, scenarios and the other demos unchanged.
# Lot P39 (27/12/2026, v0.0.227): base recompiled for point 44.2 (9M729 range, 9M96E2, Pyotr Velikiy in reserve):
# the demo changes (same value with the code of v0.0.226 and the new base, checked in the container); the rest unchanged.
# storm-dbs 27/12/2026 (GPT "blocages" lots, 34 platforms): platform numbering shifts, the demo changes (read on P's Mac).
# TA-06 (28/12/2026): two emitters heard by one sensor make two contacts, the demo changes (read on P's Mac).
# P45 (28/12/2026): contacts keep their numbers; demo, ten built-in scenarios, two with space, intel, satcom and geo demos change (read on P's Mac).
$DemoHash = '5f1dc026fa391072'
# Built-in scenarios at 5 min of simulated time (storm scenario <base> <file> 5).
# 12/12/2026 (point 25.9, decision of P): an aircraft held on the ground and assigned to a mission
# scrambles within 10 min (SCRAMBLE_S, was 15). Changed: tempete-baltique, crise-baltique, geo-demo
# (container); bench and demo unchanged; space and intel to be read by build.cmd -Check.
# 12/12/2026 (registry 26.5, ship-noise-speed-v1): surface ship noise varies with speed. Changed:
# frappe-antinavire, frappe-mixte, raid-baltique, raid-sebastopol, reseaux-baltique, test-ia-contre-ia,
# tempete-baltique (container). Bench, demo and geo-demo unchanged; space tempete-baltique and
# raid-sebastopol to be read by build.cmd -Check (no orbit file in the container).
# 13/12/2026 (registry 26.71, decision of P): a drone on a reconnaissance stays over the zone until
# its bingo fuel, without the 2-h cap of a manned aircraft. Changed: geo-demo 3deaf97c6e935449 ->
# e46382f17c0bba36 (container). Bench and the 13 scenarios unchanged; GNSS, satcom, warning and
# counter-space demos the same before and after in the container; demo, space and intel to be read
# by build.cmd -Check.
# Registry 42.1 (16/12/2026): Yasen-M and Akula added to the base (platform numbering shifts);
# fingerprints read on P's PC (build.cmd -Check of 16/12/2026): every scenario and demo changes
# except frappe-antinavire, frappe-mixte, raid-baltique and the bench.
# 16/12/2026: groupe-aeronaval read again from the committed scenario file; the previous value had been read
# on P's PC with a local, uncommitted version of the file.
# Lot P20.5 (16/12/2026): the infantry teams of tempete-baltique walk (1.5 m/s) instead of driving at 10 m/s;
# fingerprints of tempete-baltique (with and without space) read on P's PC.
# Lot P20.2 (17/12/2026): nine infantry sections, two machine guns (PKM, Minimi) and three rocket launchers
# (RPG-7, Carl-Gustaf, AT4) added to the base (platform numbering shifts; the 7.62 mm machine-gun template
# and the shaped-charge calibre of five missiles move). Old fingerprints reproduced first in the container, then
# the new ones read there. Unchanged: frappe-antinavire, frappe-mixte, groupe-aeronaval, raid-baltique and
# the bench. The demo fingerprint is left as it was (2,000-unit demo not run in the container): to be read by
# the -Check of P.
# Registry 42.3 and 42.5 (17/12/2026): Zircon at 740 km and Mach 5.5 (no fingerprint changes alone), then
# 19 Russian platforms (Kirov, Borei, Delta IV, MiG-31K, Krasukha-4, Murmansk-BN, Borisoglebsk-2, Iskander-K,
# S-350, S-300V4, S-500) and 10 munitions added (platform numbering shifts): every scenario and demo changes,
# read in the container after reproducing the previous values. Bench unchanged. Demo to be read by the -Check of P.
# Lot P19 (17/12/2026): first tutorial tuto-01-police-du-ciel added, Typhoons on ground alert, Ämari facilities (read in the container); the others unchanged.
# Registry 46.7 (18/12/2026): an aircraft turns to an ordered point with reheat when it must and flies on when the point
# lies inside its turn circle: frappe-mixte, ia-kaliningrad, raid-sebastopol, reseaux-baltique, test-ia-contre-ia,
# crise-baltique, raid-sebastopol with space, intel, space-demo and geo-demo change (container); bench unchanged.
# Registry 46.13 and 46.14 (19/12/2026): an escort keeps pace with its package; an aircraft whose ordered
# speed takes all its thrust climbs at cruise speed: frappe-mixte, ia-kaliningrad, reseaux-baltique,
# test-ia-contre-ia, tempete-baltique (with and without space), crise-baltique, tuto-01, space-demo and
# geo-demo change (container); bench unchanged.
# Registry 46.18 (19/12/2026): tutorial 1 text of the « Contact inconnu » event (Typhoons selected in the order of battle): tuto-01 changes (the messages count); the others unchanged.
# Registry 46.6 (19/12/2026): aircraft closer together than the sensors resolve are one contact (raids), ghost contacts merged: the demo, the scenarios with aircraft tracked by radar, intel and geo-demo change (read on P's Mac); bench, frappe-*, crepuscule, espace, raid-sebastopol and the other demos unchanged.
# Registry 46.6 bis (19/12/2026): fast aircraft's contacts, ESM motion analysis outside the gate: the demo, ten scenarios (crepuscule and tempete also with space), intel and geo-demo change (read on P's Mac); bench, espace, frappe-antinavire, raid-sebastopol, suwalki and the other demos unchanged.
# Lot P27 (23/12/2026): A-10C, TF34-GE-100A, GAU-8/A and the A-10 600-gal tank added to the base (platform numbering shifts): every scenario, space, intel and demo fingerprint changes, read on P's Mac (./build.sh --check); bench unchanged.
# Lots P28-P29 (24/12/2026): fixed guns kept with a loadout, aircraft guns against the ground, laser marking, tank machine guns limited in height: most scenario, space, intel and demo fingerprints change; bench unchanged.
# Registry 50.8 and 50.9 (25/12/2026, v0.0.215): surface-to-air shots checked against the aircraft behind the contact and on the slant distance; no infrared missile against a small munition: raid-baltique and tempete-baltique change (container); bench, geo-demo and the other scenarios unchanged; read on P's Mac (build.sh --check, 25/12/2026): tempete-baltique with space, intel, space-demo and the demo change (continuous = resume = replay).
# TA-09 (25/12/2026, v0.0.216): long-range missiles on inertial or satellite navigation hold no fire-control channel (Kh-101, Geran-2...), a bomber keeps firing 2 min at its strict release line: tempete-baltique changes (container); bench, geo-demo and the other scenarios unchanged; read on P's Mac (build.sh --check, 25/12/2026, v0.0.217 with registry 50.10): tempete-baltique with space and the demo change (continuous = resume = replay); intel and space-demo unchanged.
# P32-P33 (25/12/2026, read on P's Mac): interceptor outcomes, fighter gun against slow air targets, F-16 M61A1 with 500 rounds in the base.
# storm-dbs 26/12/2026 (missing data, packet 1): size, mass, road speed and RCS of 50 ground vehicles, stores of the Bayraktar TB3 and Aksungur: every scenario with one of these vehicles changes (espace, ia-kaliningrad, raid-sebastopol, suwalki, test-ia, tempete, crise; also with space), intel, space-demo, geo-demo and the demo (read on P's Mac); bench, the 7 other scenarios and the other demos unchanged.
# Lot P37b (26/12/2026, GPT): laser capabilities read from the base and hashed into the state fingerprint (support::LaserFlags, only when not empty; behaviour unchanged, checked in the container with and without the AN/ALR-69): every scenario with a laser-guided weapon, a designator or a laser rangefinder changes, with space, intel, GNSS, satcom, counter-space, space-demo, geo-demo and the demo (read on P's Mac); bench, frappe-antinavire, frappe-mixte, groupe-aeronaval, raid-baltique, tuto-ta-01 and warning-demo unchanged.
# 27/12/2026 (published loadouts of 53 aircraft): the scenarios with those aircraft, intel, gnss-demo and geo-demo change
# (read in the container, where the previous base gives every previous value); bench and demo unchanged.
# 27/12/2026 (AIM-9 on the F/A-18C and F-16C, R-27 on the Su-27SM, rockets and gun rounds of the AH-64D): the scenarios with those aircraft, intel, geo-demo and the demo change (read in the container); bench unchanged.
# 27/12/2026 (GPT lots « blocages »: 11 platforms and 6 sensors added to the base, no existing entry changed; platform and sensor numbering shifts):
# every scenario, the space ones, intel, the demos and the demo change (read in the container, where the previous base gives every previous value, the 2,000-unit demo not replayed with it); bench not run (it takes no base).
# 27/12/2026 (blocages, priorities 1 and 2: Tornado IDS and ECR, Tiger UHT, Sea Tiger, Sea Lynx, KZO, CH-53G, LUNA NG, Lada, Oscar II, Grachonok and their sensors added, no existing entry changed; numbering shifts):
# every scenario, the space ones, intel and the demo commands change (read in the container); bench not run; the 2,000-unit demo is to be read by build.sh --check on P's Mac.
# 27/12/2026 (blocages, priority 3: 12 platforms and 11 munitions added, no existing entry changed; numbering shifts): every scenario, the space ones,
# intel and the demo commands change (read in the container); bench not run; the 2,000-unit demo is to be read by build.sh --check on P's Mac.
$ScenarioHashes = [ordered]@{
  'crepuscule-baltique' = 'b0df1a9f5a108a10'; 'espace-baltique' = '8b599207e1947242'; 'frappe-antinavire' = '7414dfa178be1250'; 'frappe-mixte' = '5935fa7848a6fd8f'
  'groupe-aeronaval' = 'd41b760050dae065'; 'ia-kaliningrad' = '1b926fdd6b3bcdf2'; 'raid-baltique' = 'ac2ff2b363a895c8'
  'raid-sebastopol' = '603df50164ca870c'; 'reseaux-baltique' = '7b8e8b3340a69b3a'; 'suwalki-bataillon' = '1b3232e33dbfdfc1'
  'test-ia-contre-ia' = 'e1b4873e8609a9b4'; 'tempete-baltique' = '83bf242cfd42f92b'; 'crise-baltique' = '04fabcccddbfe8e0'
  'tuto-ta-01-police-du-ciel' = 'ce2f2925e41a4ab6'
}
# Same check with space switched on (lot P11.2, STORM_SPACE=1).
$SpaceHashes = [ordered]@{ 'crepuscule-baltique' = '1fb1f000416bffe1'; 'espace-baltique' = '266318143234fa0d'; 'tempete-baltique' = '1aebf5ea642879ff'; 'raid-sebastopol' = '3f256705dfb90cb8' }
# Space intelligence (lot P11.4): a request of each side, 12 h of Suwałki (storm intel).
# Registry 46.6 (19/12/2026): aircraft closer together than the sensors resolve are one contact (raids), ghost contacts merged: the demo, the scenarios with aircraft tracked by radar, intel and geo-demo change (read on P's Mac); bench, frappe-*, crepuscule, espace, raid-sebastopol and the other demos unchanged.
# Registry 46.6 bis (19/12/2026): fast aircraft's contacts, ESM motion analysis outside the gate: the demo, ten scenarios (crepuscule and tempete also with space), intel and geo-demo change (read on P's Mac); bench, espace, frappe-antinavire, raid-sebastopol, suwalki and the other demos unchanged.
# TA-06 (28/12/2026): an aircraft on its way home goes home again after an evasion (read in the container).
$IntelHash = 'a70a70f26aa30fe2'
# GNSS jamming (lot P11.5.j): GBU-31 and GMLRS in and out of the Kaliningrad jamming, 8 seeds (storm gnss-demo).
$GnssHash = '3569c6b3bddcb28a'
# Satellite communications jamming (lot P11.6.i): MQ-9A and three Magura against a Tirada-2 (storm satcom-demo).
$SatcomHash = '3edfdd3a45ea956c'
# Early warning of ballistic launches (lot P11.7): Iskander against a Patriot battery, 4 seeds (storm warning-demo).
$WarningHash = '7410a6cf11aec016'
# Counter-space (lot P11.8): Nudol, Peresvet and Tirada-2S against blue imaging requests, three rules (storm counterspace-demo).
$CounterHash = 'f19b09eba1824409'
# End-of-lot demonstration of P11 (lot P11.10): scenario espace-baltique, space on and off (storm space-demo).
$SpaceDemoHash = '36803595b9671d84'
# End-of-lot demonstration of P12 (lot P12.8): scenario crise-baltique, 8 h, scripted blue against the AI (storm geo-demo).
# 07/12/2026 (lot V0a, merge of v0a-tests and v0a-behaviour): escalation judged on the aimed unit
# (Event::Aimed) together with the aircraft that stay on the ground and the other behaviour fixes.
# Registry 46.5 (18/12/2026): air track continuity of two minutes: test-ia-contre-ia, tuto-01 and geo-demo change.
# Registry 46.1 to 46.3 (18/12/2026): escort speed, bingo by the egress points, drop tanks: geo-demo changes
# (read in the container); the 5 min scenarios, bench and the other demos unchanged; tuto-01 with its tanks.
# Registry 46.6 (19/12/2026): aircraft closer together than the sensors resolve are one contact (raids), ghost contacts merged: the demo, the scenarios with aircraft tracked by radar, intel and geo-demo change (read on P's Mac); bench, frappe-*, crepuscule, espace, raid-sebastopol and the other demos unchanged.
# Registry 46.6 bis (19/12/2026): fast aircraft's contacts, ESM motion analysis outside the gate: the demo, ten scenarios (crepuscule and tempete also with space), intel and geo-demo change (read on P's Mac); bench, espace, frappe-antinavire, raid-sebastopol, suwalki and the other demos unchanged.
# Registry 21/12/2026 (P, TA-02): air-to-air shots at 45/25 % of the reach, none at a contact with more than 2 km of error, missiles of a merged contact passed to the kept one: raid-baltique, tempete-baltique (with and without space), geo-demo and the demo change (read on P's Mac); bench and the others unchanged.
# Registry 21/12/2026 (P, v0.0.195): one air-to-air missile at a time per enemy aircraft for a side, no air-to-ground shot of an aircraft at a contact with more than 1 km of error: tempete-baltique (with and without space), geo-demo and the demo change (read on P's Mac); bench and the others unchanged.
# Registry 21/12/2026 (P, v0.0.196): radars of a silent aircraft lit at 115 % of its air-to-air firing distance, no fire from an aircraft on the ground: tempete-baltique (with and without space) changes (read on P's Mac); bench, demo and the others unchanged.
# TA-06 (28/12/2026): one sensor hearing two emitters in distinct directions makes two contacts, PEGASUS listens: groupe-aeronaval, raid-sebastopol,
# test-ia-contre-ia, tempete-baltique (raid-sebastopol and tempete-baltique also with space) and geo-demo change (read in the container).
$GeoDemoHash = 'fee407fde4ab12c2'

function Step($text) { Write-Host ''; Write-Host "=== $text" -ForegroundColor Cyan }
# Lot D2: adds to %USERPROFILE%\.storm\paths.toml each developer's folder that exists and is not there yet
# (a key already there, possibly edited by hand, is kept). The logs folder counts as existing when its
# parent (the project folder) does, as the application creates it. Never versioned, never shipped.
function Set-RemapFlags {
  # Release builds must not carry the developer's paths (Windows user name, build folder): rustc
  # writes source paths into the executables (panic messages, file!()). They are rewritten as
  # neutral prefixes; the simulation never reads them, so the fingerprints do not change.
  # When several prefixes match, rustc uses the last one: the broadest comes first.
  $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
  $rustupHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $env:USERPROFILE '.rustup' }
  $maps = @(
    "--remap-path-prefix=$($env:USERPROFILE)=/home",
    "--remap-path-prefix=$rustupHome=/rustup",
    "--remap-path-prefix=$cargoHome=/cargo",
    "--remap-path-prefix=$(Split-Path $Root -Parent)=/build",
    "--remap-path-prefix=$Root=/storm"
  )
  # CARGO_ENCODED_RUSTFLAGS (separator 0x1f) keeps paths with spaces whole; flags already set by
  # the user in RUSTFLAGS are kept in front.
  $flags = @()
  if ($env:RUSTFLAGS) { $flags += ($env:RUSTFLAGS -split '\s+' | Where-Object { $_ }) }
  $flags += $maps
  $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
  Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
}

function Set-DevPaths {
  $file = Join-Path $env:USERPROFILE '.storm\paths.toml'
  $text = if (Test-Path $file) { [IO.File]::ReadAllText($file) } else { '' }
  $added = @()
  foreach ($k in $DevPaths.Keys) {
    $dir = $DevPaths[$k]
    $exists = if ($k -eq 'log_dir') { Test-Path (Split-Path $dir -Parent) } else { Test-Path $dir }
    if ($exists -and $text -notmatch "(?m)^\s*$k\s*=") {
      if ($text -and -not $text.EndsWith("`n")) { $text += "`n" }
      $text += "$k = '$dir'`n"
      $added += "$k = $dir"
    }
  }
  if ($added) {
    New-Item -ItemType Directory -Force -Path (Split-Path $file -Parent) | Out-Null
    [IO.File]::WriteAllText($file, $text, (New-Object Text.UTF8Encoding($false)))
    Write-Host "Dossiers du développeur ajoutés à $file :" -ForegroundColor Yellow
    $added | ForEach-Object { Write-Host "  $_" }
  }
}
function Run($exe, [string[]]$arguments) {
  & $exe @arguments
  if ($LASTEXITCODE -ne 0) { throw "Échec : $exe $($arguments -join ' ') (code $LASTEXITCODE)" }
}

$start = Get-Date
Set-Location $Root
# rustc crashed on this PC on the application crate (0xc0000005, 0xc0000409): a larger stack
# for the compiler threads (256 MiB) avoids running out of it on Tauri's generated code.
if (-not $env:RUST_MIN_STACK -or [int64]$env:RUST_MIN_STACK -lt 268435456) { $env:RUST_MIN_STACK = '268435456' }
try {
  # On a tag or a given commit (detached HEAD, e.g. to rebuild an archived version) there is
  # no branch to pull: the local copy is built as it is.
  $branch = (& git symbolic-ref --quiet --short HEAD 2>$null)
  if (-not $NoPull -and -not $branch) {
    Write-Host "`n=== Pas de branche (version $(& git describe --tags --always 2>$null)) : compilation de la copie locale sans git pull" -ForegroundColor Yellow
    $NoPull = $true
  }
  if (-not $NoPull) {
    Step 'Mise à jour du code (git pull)'
    $before = (Get-FileHash $PSCommandPath).Hash
    Run git @('pull', '--ff-only')
    # PowerShell runs the copy of this script it read at the start: if the pull changed it
    # (new expected fingerprints, new steps), the new version is run instead (26/11/2026).
    if ((Get-FileHash $PSCommandPath).Hash -ne $before) {
      Write-Host 'build.ps1 a changé avec la mise à jour : relance avec la nouvelle version' -ForegroundColor Yellow
      $again = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $PSCommandPath, '-NoPull')
      if ($Check) { $again += '-Check' }
      if ($Archive) { $again += '-Archive' }
      if ($Installer) { $again += '-Installer' }
      & powershell @again
      exit $LASTEXITCODE
    }
  }

  Set-DevPaths
  Set-RemapFlags

  Step 'Moteur et ligne de commande (cargo build --release)'
  Run cargo @('build', '--release')

  Step 'Interface (npm)'
  Push-Location (Join-Path $Root 'app\ui')
  try {
    # Install when a dependency listed in package.json is missing from node_modules
    # (a date test is not enough: git pull does not always make the lock file newer).
    $deps = (Get-Content 'package.json' -Raw | ConvertFrom-Json).dependencies.PSObject.Properties.Name
    $missing = @($deps | Where-Object { -not (Test-Path (Join-Path 'node_modules' (Join-Path $_ 'package.json'))) })
    if ($missing.Count -gt 0) {
      Write-Host ('Dépendances manquantes : ' + ($missing -join ', '))
      Run npm.cmd @('install', '--no-audit', '--no-fund')
    }
    Run npm.cmd @('run', 'build')
  } finally { Pop-Location }

  Step 'Application (cargo build --release -p storm-app)'
  # Windows locks a running executable: the build could not replace it.
  if (Get-Process -Name 'storm-app' -ErrorAction SilentlyContinue) {
    throw "L'application STORM est ouverte : ferme-la, puis relance .\build.cmd -NoPull (le reste est déjà compilé)."
  }
  # One more attempt if rustc itself crashes (seen on this PC; the second run usually passes).
  & cargo build --release -p storm-app
  if ($LASTEXITCODE -ne 0) {
    Write-Host 'Nouvel essai de compilation de l''application…' -ForegroundColor Yellow
    Run cargo @('build', '--release', '-p', 'storm-app', '-j', '1')
  }

  # Lot P18.1: STORM Editor, the dedicated scenario builder. Its interface reuses the libraries
  # installed in app\ui (no npm install of its own); the executable goes beside storm-app.exe,
  # which « Play in STORM » starts.
  Step 'STORM Editor (npm run build, cargo build --release -p storm-editor)'
  Push-Location (Join-Path $Root 'app\editor-ui')
  try { Run npm.cmd @('run', 'build') } finally { Pop-Location }
  if (Get-Process -Name 'storm-editor' -ErrorAction SilentlyContinue) {
    throw "STORM Editor est ouvert : ferme-le, puis relance .\build.cmd -NoPull (le reste est déjà compilé)."
  }
  & cargo build --release -p storm-editor
  if ($LASTEXITCODE -ne 0) {
    Write-Host 'Nouvel essai de compilation de STORM Editor…' -ForegroundColor Yellow
    Run cargo @('build', '--release', '-p', 'storm-editor', '-j', '1')
  }

  $bin = Join-Path $Root 'target\release'
  # Platform photos and their credits (unit card, About box): exported from storm-dbs, cloned
  # beside this repository, into an `images` folder next to the executables.
  $dbs = Join-Path (Split-Path $Root -Parent) 'storm-dbs'
  Step 'Photos des plateformes (dépôt storm-dbs, storm-tools dbs-images)'
  if (-not (Test-Path $dbs)) {
    # First build on this PC: the repository is cloned beside storm.
    Push-Location (Split-Path $Root -Parent)
    try { Run git @('clone', 'https://github.com/pamram-git/storm-dbs.git') } finally { Pop-Location }
  } elseif (-not $NoPull -and (Test-Path (Join-Path $dbs '.git'))) {
    Push-Location $dbs
    try { Run git @('pull', '--ff-only') } finally { Pop-Location }
  }
  if (Test-Path (Join-Path $dbs 'images')) {
    $img = Join-Path $bin 'images'
    # Exported again from scratch, so that a photo replaced or removed in storm-dbs does not linger.
    if (Test-Path $img) { Remove-Item $img -Recurse -Force }
    Run (Join-Path $bin 'storm-tools.exe') @('dbs-images', $dbs, $img)
  } else { Write-Host "Pas de dossier images dans $dbs : photos non exportées" -ForegroundColor Yellow }
  # Background music (P, 20/12/2026): shipped beside the executables, never built into them; the
  # player's own file in Documents\STORM\musique comes first.
  Step "Musique d'ambiance (data\musique)"
  $mus = Join-Path $bin 'musique'
  if (Test-Path $mus) { Remove-Item $mus -Recurse -Force }
  New-Item -ItemType Directory -Force -Path $mus | Out-Null
  Copy-Item (Join-Path $Root 'data\musique\*') $mus -Force
  # Alert sounds (lot P21 bis, P 24/12/2026): shipped beside the executables, copied into the
  # player's folder Documents\STORM\sons at the first launch, where the player may replace them.
  Step "Sons d'alerte (data\sons)"
  $snd = Join-Path $bin 'sons'
  if (Test-Path $snd) { Remove-Item $snd -Recurse -Force }
  Copy-Item (Join-Path $Root 'data\sons') $snd -Recurse -Force
  # Air tutorials (P, 28/12/2026): shipped beside the executables, copied by STORM at start-up into
  # the player's folder Documents\STORM\scenarios (a tutorial the player modified is kept).
  Step "Tutoriels (data\tutorials)"
  $tut = Join-Path $bin 'tutorials'
  if (Test-Path $tut) { Remove-Item $tut -Recurse -Force }
  Copy-Item (Join-Path $Root 'data\tutorials') $tut -Recurse -Force
  # Lot diffusion 2: the public orbital elements are no longer in the base nor the executable.
  # The checks fly the satellites on the 2026-11-28 download kept in storm-dbs (orbit file of
  # the developer, read by the loader through STORM_ORBITS), as the fingerprints were taken.
  $orbits = Join-Path $bin 'orbits-dev.tle'
  if (Test-Path (Join-Path $dbs 'orbits\2026-11-28')) {
    Step 'Fichier d''orbites de développement (storm-tools dbs-orbits)'
    Run (Join-Path $bin 'storm-tools.exe') @('dbs-orbits', $dbs, '2026-11-28', $orbits)
  } else { Write-Host "Pas de dossier orbits\2026-11-28 dans $dbs : contrôles espace sans éléments publics" -ForegroundColor Yellow }

  # Lot diffusion 3: licence texts beside the executables (About box) and in the installer: STORM's
  # licence, the credits and the third-party notices regenerated from cargo metadata and node_modules.
  Step 'Licences des composants tiers (storm-tools third-party-notices)'
  Run (Join-Path $bin 'storm-tools.exe') @('third-party-notices', $Root, (Join-Path $bin 'THIRD-PARTY-NOTICES.txt'))
  Copy-Item (Join-Path $Root 'LICENSE') (Join-Path $bin 'LICENSE.txt') -Force
  Copy-Item (Join-Path $Root 'CREDITS.md') (Join-Path $bin 'CREDITS.md') -Force

  $version = (& (Join-Path $bin 'storm.exe') version)
  Step "Version construite : $version"

  # Lot P13.3: Windows installer (NSIS, per user) with signed updates.
  $setup = $null
  if ($Installer) {
    Step 'Installeur Windows (cargo tauri build, NSIS)'
    # Detected by its executable: under Windows PowerShell 5.1 with ErrorActionPreference Stop,
    # redirecting the error output of a missing cargo subcommand would stop the script.
    if (-not (Get-Command 'cargo-tauri' -ErrorAction SilentlyContinue)) {
      Write-Host "Première fois : installation de la ligne de commande Tauri (quelques minutes)" -ForegroundColor Yellow
      Run cargo @('install', 'tauri-cli', '--version', '^2', '--locked')
    }
    # Update key: created once on this PC, never copied elsewhere (the public half goes into the
    # installer build, the private half signs each installer).
    $keyDir = Join-Path $env:USERPROFILE '.storm'
    $key = Join-Path $keyDir 'updater.key'
    # The key has a password kept beside it (updater.pwd): Windows PowerShell cannot set an empty
    # environment variable (it deletes it), so an empty password made the signing step ask for one.
    # A key made earlier without password file is set aside (updater.key.sans-mdp) and replaced.
    $pwdFile = Join-Path $keyDir 'updater.pwd'
    if ((Test-Path $key) -and -not (Test-Path $pwdFile)) {
      Move-Item -Force $key "$key.sans-mdp"
      if (Test-Path "$key.pub") { Move-Item -Force "$key.pub" "$key.pub.sans-mdp" }
      Write-Host "Ancienne clé de mise à jour sans mot de passe mise de côté (updater.key.sans-mdp)." -ForegroundColor Yellow
    }
    if (-not (Test-Path $key)) {
      New-Item -ItemType Directory -Force -Path $keyDir | Out-Null
      $newPwd = [guid]::NewGuid().ToString('N')
      [IO.File]::WriteAllText($pwdFile, $newPwd)
      Run cargo @('tauri', 'signer', 'generate', '--ci', '--password', $newPwd, '--write-keys', $key)
      Write-Host "Clé de mise à jour créée : $key et son mot de passe $pwdFile (à sauvegarder ensemble, ne jamais les partager)" -ForegroundColor Yellow
    }
    $urlFile = Join-Path $keyDir 'update-url.txt'
    $url = if (Test-Path $urlFile) { (Get-Content $urlFile -Raw).Trim() } else { 'https://updates.invalid/storm/latest.json' }
    # -Encoding UTF8: Windows PowerShell 5.1 would read the file as ANSI and garble the dash.
    $installerConf = Get-Content (Join-Path $Root 'app\src-tauri\tauri.installer.json') -Raw -Encoding UTF8 | ConvertFrom-Json
    $installerConf.bundle | Add-Member -NotePropertyName createUpdaterArtifacts -NotePropertyValue $true -Force
    $installerConf | Add-Member -NotePropertyName plugins -NotePropertyValue ([pscustomobject]@{
      updater = [pscustomobject]@{ pubkey = (Get-Content "$key.pub" -Raw).Trim(); endpoints = @($url) } }) -Force
    $conf = Join-Path $Root 'target\tauri.installer.generated.json'
    $installerConf | ConvertTo-Json -Depth 8 | Set-Content -Encoding UTF8 $conf
    $env:TAURI_SIGNING_PRIVATE_KEY = (Get-Content $key -Raw).Trim()
    $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = (Get-Content $pwdFile -Raw).Trim()
    Push-Location (Join-Path $Root 'app\src-tauri')
    try { Run cargo @('tauri', 'build', '--features', 'updater', '--config', $conf) } finally {
      Pop-Location
      Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY -ErrorAction SilentlyContinue
    }
    $setup = Get-ChildItem (Join-Path $Root 'target\release\bundle\nsis') -Filter '*-setup.exe' | Sort-Object LastWriteTime | Select-Object -Last 1
    if ($setup) { Write-Host "  $($setup.FullName)" } else { throw "Installeur introuvable dans target\release\bundle\nsis" }
    if ($url -like '*updates.invalid*') { Write-Host "  Pas encore d'adresse de diffusion des mises à jour ($urlFile) : l'application installée dira « mise à jour impossible »." -ForegroundColor Yellow }
  }

  $ok = $true
  if ($Check) {
    if (Test-Path $orbits) { $env:STORM_ORBITS = $orbits }
    Step 'Banc de référence (storm bench 2000 600)'
    $out = & (Join-Path $bin 'storm.exe') bench 2000 600
    $out | Write-Host
    if (($out -join "`n") -match "hash=$BenchHash") { Write-Host "Banc : empreinte attendue ($BenchHash)" -ForegroundColor Green }
    else { Write-Host "Banc : EMPREINTE DIFFÉRENTE (attendue $BenchHash)" -ForegroundColor Red; $ok = $false }

    Step 'Scénarios intégrés et tutoriel TA-01 (5 min chacun)'
    foreach ($name in $ScenarioHashes.Keys) {
      $file = Join-Path $Root "data\scenarios\$name.toml"
      # The tutorials (TA-01 since 28/12/2026) are shipped files of data\tutorials.
      if (-not (Test-Path $file)) { $file = Join-Path $Root "data\tutorials\$name.toml" }
      $text = (& (Join-Path $bin 'storm.exe') scenario $Base $file 5) -join "`n"
      $want = $ScenarioHashes[$name]
      if ($text -match "fingerprint $want") { Write-Host ("  {0,-22} {1}  ok" -f $name, $want) -ForegroundColor Green }
      else {
        $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
        Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f $name, $got, $want) -ForegroundColor Red; $ok = $false
      }
    }

    Step 'Espace activé (5 min, STORM_SPACE=1)'
    $env:STORM_SPACE = '1'
    try {
      foreach ($name in $SpaceHashes.Keys) {
        $file = Join-Path $Root "data\scenarios\$name.toml"
        $text = (& (Join-Path $bin 'storm.exe') scenario $Base $file 5) -join "`n"
        $want = $SpaceHashes[$name]
        if ($text -match "fingerprint $want") { Write-Host ("  {0,-22} {1}  ok" -f $name, $want) -ForegroundColor Green }
        else {
          $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
          Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f $name, $got, $want) -ForegroundColor Red; $ok = $false
        }
      }
    } finally { Remove-Item Env:STORM_SPACE -ErrorAction SilentlyContinue }

    Step 'Renseignement spatial (storm intel, Suwałki, 12 h)'
    $text = (& (Join-Path $bin 'storm.exe') intel $Base (Join-Path $Root 'data\scenarios\suwalki-bataillon.toml') 12 0) -join "`n"
    if ($text -match "fingerprint $IntelHash") { Write-Host ("  {0,-22} {1}  ok" -f 'suwalki-bataillon', $IntelHash) -ForegroundColor Green }
    else {
      $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
      Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f 'suwalki-bataillon', $got, $IntelHash) -ForegroundColor Red; $ok = $false
    }

    Step 'Brouillage GNSS (storm gnss-demo, 8 tirages)'
    $text = (& (Join-Path $bin 'storm.exe') gnss-demo $Base 8) -join "`n"
    if ($text -match "fingerprint $GnssHash") { Write-Host ("  {0,-22} {1}  ok" -f 'gnss-demo', $GnssHash) -ForegroundColor Green }
    else {
      $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
      Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f 'gnss-demo', $got, $GnssHash) -ForegroundColor Red; $ok = $false
    }

    Step 'Brouillage satellitaire (storm satcom-demo)'
    $text = (& (Join-Path $bin 'storm.exe') satcom-demo $Base) -join "`n"
    if ($text -match "fingerprint $SatcomHash") { Write-Host ("  {0,-22} {1}  ok" -f 'satcom-demo', $SatcomHash) -ForegroundColor Green }
    else {
      $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
      Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f 'satcom-demo', $got, $SatcomHash) -ForegroundColor Red; $ok = $false
    }

    Step 'Alerte avancée (storm warning-demo, 4 tirages)'
    $text = (& (Join-Path $bin 'storm.exe') warning-demo $Base 4) -join "`n"
    if ($text -match "fingerprint $WarningHash") { Write-Host ("  {0,-22} {1}  ok" -f 'warning-demo', $WarningHash) -ForegroundColor Green }
    else {
      $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
      Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f 'warning-demo', $got, $WarningHash) -ForegroundColor Red; $ok = $false
    }

    Step 'Contre-espace (storm counterspace-demo)'
    $text = (& (Join-Path $bin 'storm.exe') counterspace-demo $Base) -join "`n"
    if ($text -match "fingerprint $CounterHash") { Write-Host ("  {0,-22} {1}  ok" -f 'counterspace-demo', $CounterHash) -ForegroundColor Green }
    else {
      $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
      Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f 'counterspace-demo', $got, $CounterHash) -ForegroundColor Red; $ok = $false
    }

    Step 'Démonstration espace (storm space-demo)'
    $text = (& (Join-Path $bin 'storm.exe') space-demo $Base (Join-Path $Root 'data\scenarios\espace-baltique.toml')) -join "`n"
    if ($text -match "fingerprint $SpaceDemoHash") { Write-Host ("  {0,-22} {1}  ok" -f 'space-demo', $SpaceDemoHash) -ForegroundColor Green }
    else {
      $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
      Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f 'space-demo', $got, $SpaceDemoHash) -ForegroundColor Red; $ok = $false
    }

    Step 'Démonstration géopolitique (storm geo-demo)'
    $text = (& (Join-Path $bin 'storm.exe') geo-demo $Base (Join-Path $Root 'data\scenarios\crise-baltique.toml')) -join "`n"
    if ($text -match "fingerprint $GeoDemoHash") { Write-Host ("  {0,-22} {1}  ok" -f 'geo-demo', $GeoDemoHash) -ForegroundColor Green }
    else {
      $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
      Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f 'geo-demo', $got, $GeoDemoHash) -ForegroundColor Red; $ok = $false
    }

    if (Test-Path $Base) {
      Step 'Démonstration (storm demo, 2000 unités : 30 min simulées trois fois, continu, sauvegarde et reprise, rejeu ; progression affichée)'
      & (Join-Path $bin 'storm.exe') demo $Base 2000 30 | Tee-Object -Variable demoOut | Out-Host
      $out = $demoOut
      $text = $out -join "`n"
      if ($text -match "fingerprint $DemoHash" -and $text -match 'identical bit for bit') {
        Write-Host "Démonstration : empreinte attendue ($DemoHash), continu = reprise = replay" -ForegroundColor Green
      } else { Write-Host "Démonstration : EMPREINTE DIFFÉRENTE (attendue $DemoHash)" -ForegroundColor Red; $ok = $false }
    } else { Write-Host "Base introuvable, démonstration sautée : $Base" -ForegroundColor Yellow }
    Remove-Item Env:STORM_ORBITS -ErrorAction SilentlyContinue
  }

  if ($Archive) {
    if (-not $ok) { throw 'Archivage refusé : un contrôle a échoué.' }
    if ($version -match '\+modif') { throw 'Archivage refusé : la copie locale contient des modifications non validées.' }
    if ($version -notmatch 'v(\d+\.\d+\.\d+)') { throw "Version illisible : $version" }
    $number = $Matches[1]
    $dest = Join-Path $Versions "v$number"
    Step "Archivage des exécutables dans $dest"
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    foreach ($exe in 'storm-app.exe', 'storm-editor.exe', 'storm.exe', 'storm-tools.exe') {
      Copy-Item (Join-Path $bin $exe) $dest -Force
      Write-Host "  $exe"
    }
    if (Test-Path (Join-Path $bin 'images')) { Copy-Item (Join-Path $bin 'images') $dest -Recurse -Force; Write-Host '  images\' }
    if (Test-Path (Join-Path $bin 'musique')) { Copy-Item (Join-Path $bin 'musique') $dest -Recurse -Force; Write-Host '  musique\' }
    if (Test-Path (Join-Path $bin 'sons')) { Copy-Item (Join-Path $bin 'sons') $dest -Recurse -Force; Write-Host '  sons\' }
    if (Test-Path (Join-Path $bin 'tutorials')) { Copy-Item (Join-Path $bin 'tutorials') $dest -Recurse -Force; Write-Host '  tutorials\' }
    foreach ($f in 'LICENSE.txt', 'CREDITS.md', 'THIRD-PARTY-NOTICES.txt') {
      if (Test-Path (Join-Path $bin $f)) { Copy-Item (Join-Path $bin $f) $dest -Force; Write-Host "  $f" }
    }
    if ($setup) {
      Copy-Item $setup.FullName $dest -Force; Write-Host "  $($setup.Name)"
      $sig = "$($setup.FullName).sig"
      if (Test-Path $sig) { Copy-Item $sig $dest -Force; Write-Host "  $($setup.Name).sig" }
    }
  }

  $min = [math]::Round(((Get-Date) - $start).TotalMinutes, 1)
  Write-Host ''
  if ($ok) { Write-Host "TERMINÉ en $min min — $version" -ForegroundColor Green }
  else { Write-Host "TERMINÉ en $min min avec des écarts d'empreinte — envoie la sortie à Claude" -ForegroundColor Red; exit 1 }
} catch {
  Write-Host ''
  Write-Host "ARRÊT : $($_.Exception.Message)" -ForegroundColor Red
  exit 1
}
