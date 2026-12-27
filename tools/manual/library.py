#!/usr/bin/env python3
"""STORM technical library: the online help home page that presents the four manual volumes
as a shelf of ring binders, with a search across all volumes, quick access by task, the
revision bulletin and the list of effective chapters.

Usage: python3 tools/manual/library.py --out <dir>
Builds <dir>/storm-manual-vol<n>_<LANG>.html (build.py, LANG = FR, EN) and <dir>/index.html, which links
to the volumes by relative path: keep the files together.
"""
import argparse, datetime, html, json, pathlib, re, unicodedata

import build as vb

EDITION = 7
# Volume code: spine colour (base, light, dark), cover line (fr, en), English title.
SPINES = {
    "vol1": ("#46657d", "#86a6bf", "#22323f", "Interface, ordres, temps, carte, débriefing, options",
             "Interface, orders, time, map, debriefing, options", "Getting Started"),
    "vol2": ("#4d5663", "#8b9097", "#272c33", "Fiches de comportement des unités, capteurs et engagements",
             "Behaviour cards for units, sensors and engagements", "Reference Manual"),
    "vol3": ("#9b4a3c", "#c9705f", "#4f241c", "Commandement de l'IA, profils, doctrines, journal des décisions",
             "AI command, profiles, doctrines, decision log", "The Opposing AI"),
    "vol4": ("#55704a", "#93ae84", "#2b3a25", "Éditeur, fichier TOML, événements, objectifs, recettes",
             "Editor, TOML file, events, objectives, recipes", "Scenario Creation"),
}
# Quick access: (label fr, line fr, label en, line en, volume, chapter number or appendix letter).
TASKS = [
    ("Ma première simulation", "Tutoriel guidé pas à pas", "My first simulation", "Step-by-step guided tutorial", "vol1", "2"),
    ("Donner des ordres", "Sélection, menus, cap, points de route", "Giving orders", "Selection, menus, heading, waypoints", "vol1", "6"),
    ("Raccourcis clavier", "Toutes les touches, par domaine", "Keyboard shortcuts", "Every key, by area", "vol1", "A"),
    ("Comprendre l'IA adverse", "Ce qu'elle sait et comment elle décide", "Understanding the opposing AI", "What it knows and how it decides", "vol3", "1"),
    ("Créer un scénario", "Tutoriel de bout en bout", "Creating a scenario", "End-to-end tutorial", "vol4", "3"),
    ("Référence des clés", "Toutes les clés du fichier, de A à Z", "Key reference", "Every file key, A to Z", "vol4", "A"),
    ("Glossaire", "Termes et sigles", "Glossary", "Terms and abbreviations", "vol1", "C"),
]
# Revision bulletin, newest first: (edition, date fr, date en, [(volume, text fr, text en)]).
REVISIONS = [
    (1, "05 DÉC 2026", "05 DEC 2026", [
        ("vol1", "Édition initiale : 17 chapitres, annexes raccourcis, scénarios intégrés et glossaire.",
         "Initial edition: 17 chapters, appendices on shortcuts, built-in scenarios and glossary."),
        ("vol2", "Édition initiale : fiches de comportement des domaines aérien, naval, terrestre, capteurs, engagements, espace, réseaux, géopolitique.",
         "Initial edition: behaviour cards for air, naval, land, sensors, engagements, space, networks and geopolitics."),
        ("vol3", "Édition initiale : 8 chapitres sur le commandement de l'IA, ses doctrines et son journal.",
         "Initial edition: 8 chapters on AI command, its doctrines and its log."),
        ("vol4", "Édition initiale : 12 chapitres et 3 annexes, référence complète du fichier de scénario.",
         "Initial edition: 12 chapters and 3 appendices, complete scenario file reference."),
    ]),
    (2, "14 DÉC 2026", "14 DEC 2026", [
        ("vol1", "Section 11.4.4 : réarmer un avion avec la configuration de votre choix, et pourquoi un réarmement est refusé.",
         "Section 11.4.4: rearming an aircraft with the loadout of your choice, and why a rearming is refused."),
        ("vol2", "Section 2.6 : fiche « Configuration ordonnée pour un avion ».",
         "Section 2.6: card \"Loadout ordered for an aircraft\"."),
        ("vol4", "Nouveau chapitre 13 : STORM Editor, l'éditeur graphique de scénarios (phases, forces, missions, événements, carte et légende, essai, aide F1) ; briefing par camp en français et en anglais (4.4.1) et avions voulus en station (6.8).",
         "New chapter 13: STORM Editor, the graphical scenario editor (phases, forces, missions, events, map and legend, trial run, F1 help); briefing of each side in French and English (4.4.1) and aircraft wanted on station (6.8)."),
    ]),
    (3, "16 DÉC 2026", "16 DEC 2026", [
        ("vol1", "Section 12.8 : le transport de troupes (embarquer, débarquer, débarquer ici, larguer ici, fiche d'unité) ; menu radial (6.3.2, 6.3.3).",
         "Section 12.8: troop transport (board, disembark, set down here, drop here, unit card); radial menu (6.3.2, 6.3.3)."),
        ("vol2", "Nouvelle section 4.7 : transport d'unités et infanterie à pied (capacités, délais, dépose, largage, pertes avec le porteur, marche).",
         "New section 4.7: transport of units and infantry on foot (capacities, delays, set-down, airdrop, losses with the carrier, walking)."),
        ("vol3", "Sections 5.4.2 et 8.6.4 : l'IA dépose et reprend son infanterie portée.",
         "Sections 5.4.2 and 8.6.4: the AI sets down and takes back its carried infantry."),
        ("vol4", "Clés embarked_in, disembark_at et airdrop_at (5.2.9) ; transport dans STORM Editor (13.4.6).",
         "Keys embarked_in, disembark_at and airdrop_at (5.2.9); transport in STORM Editor (13.4.6)."),
    ]),
    (4, "23 DÉC 2026", "23 DEC 2026", [
        ("vol1", "Chapitre 9 réécrit : la nouvelle fenêtre Missions et objectifs (objectifs par phase, paquets, aéronefs disponibles à glisser, détail de mission, Nouvelle frappe, tir à distance de sécurité, menu d'une zone de mission). Fiche d'unité à bandeau et onglets (6.2), vitesses types (6.4), ordre d'escorte (6.9). Écran d'accueil à onglets et tutoriels avec fiche illustrée (1.5.6, B.3). Raids, position estimée et fiche courte des contacts non identifiés (7.1, 7.3). Piles d'unités (5.3.5), temps écoulé T+ (3.3), alerte au sol (11.3), musique d'ambiance (17.8), glossaire.",
         "Chapter 9 rewritten: the new Missions and objectives window (objectives by phase, packages, available aircraft to drag, mission detail, Re-attack, stand-off release, a mission zone's menu). Unit card with status band and tabs (6.2), typical speeds (6.4), escort order (6.9). Home screen with tabs and tutorials with an illustrated guide (1.5.6, B.3). Raids, estimated position and short card of unidentified contacts (7.1, 7.3). Unit stacks (5.3.5), elapsed time T+ (3.3), ground alert (11.3), background music (17.8), glossary."),
        ("vol2", "Nouveau sous-chapitre 2.8 : le combat air-air (quand un avion tire, règle forfaitaire du missile, tirs air-sol automatiques). Frappes confinées à leur zone, cibles planifiées d'abord, règles des missiles antiradar (2.3.6) ; tir à distance de sécurité (2.3.7) ; réservoirs largables, alerte au sol et ordre d'escorte (2.1.2) ; brouillage d'accompagnement prolongé (2.4.6) ; raids et contacts retrouvés (5.4.4) ; secteur de relèvement (5.2.3) ; brouilleurs dédiés (8.2.1).",
         "New sub-chapter 2.8: air-to-air combat (when an aircraft fires, flat rule of the missile, automatic air-to-ground fire). Strikes confined to their zone, planned targets first, anti-radiation missile rules (2.3.6); stand-off release (2.3.7); drop tanks, ground alert and escort order (2.1.2); extended escort jamming (2.4.6); raids and contacts found again (5.4.4); bearing sector (5.2.3); dedicated jammers (8.2.1)."),
        ("vol3", "Lignes du journal des décisions pour les frappes et suppressions (7.8.16), les brouilleurs radar et de communications et le brouillage d'accompagnement (7.8.9) ; objectif « neutraliser » (8.3).",
         "Decision log lines for strikes and suppressions (7.8.16), radar and communications jammers and escort jamming (7.8.9); “neutralise” objective (8.3)."),
        ("vol4", "Objectif « neutraliser » (10.2.1) ; clés standoff, release_distance_km, munition_transit_min et release_policy (6.3.2) ; clé alert et réservoirs largables (5.2.3, 5.2.6) ; tutoriels tuto-… et fiche illustrée (4.5) ; annexe A à jour.",
         "“Neutralise” objective (10.2.1); keys standoff, release_distance_km, munition_transit_min and release_policy (6.3.2); key alert and drop tanks (5.2.3, 5.2.6); tuto-… tutorials and illustrated guide (4.5); appendix A updated."),
    ]),
    (5, "27 DÉC 2026", "27 DEC 2026", [
        ("vol1", "Objectifs : avancement en chiffres, modification de vos objectifs (9.3.3), « neutraliser » et tolérance d'« interdire » pour le joueur, règle de « protéger » (9.3.1), objectif servi (9.1.1). Nouvelle mission ici centrée sur le point (9.1.2), zone et altitude d'une mission modifiables en cours (9.1.5), Nouvelle frappe sur le même contour. Réserve de feu (6.2.4). Journal : rafales regroupées, munitions ennemies interceptées ou perdues de vue (8.2) ; nouvelle section 8.3, règles de tir à connaître.",
         "Objectives: progress in figures, editing your objectives (9.3.3), “neutralise” and the tolerance of “deny” for the player, rule of “protect” (9.3.1), served objective (9.1.1). New mission here centred on the point (9.1.2), zone and altitude of a mission editable under way (9.1.5), Re-attack on the same outline. Fire reserve (6.2.4). Log: folded bursts, enemy munitions intercepted or lost from sight (8.2); new section 8.3, rules of fire to know."),
        ("vol2", "Nouvelle section 2.8.4 : avions contre drones et missiles de croisière (munitions lentes et basses, missile air-air à 50 %, le canon d'abord). Canon antiaérien terrestre contre les cibles lentes et basses, limite d'intercepteurs réglée par la doctrine (6.4).",
         "New section 2.8.4: aircraft against drones and cruise missiles (slow, low munitions, air-to-air missile at 50 %, gun first). Ground anti-aircraft gun against slow, low targets, interceptor cap set by the doctrine (6.4)."),
        ("vol4", "Clé allowed, tolérance d'« interdire » (10.2.1) et règle de « protéger » ; heure aléatoire jitter_min (9.5.1) ; nouvelle table [[fire_reserve]] (7.8) ; coups par cible aérienne et interception (7.1) ; STORM Editor (13.3) ; annexe A à jour.",
         "Key allowed, tolerance of “deny” (10.2.1) and rule of “protect”; random time jitter_min (9.5.1); new table [[fire_reserve]] (7.8); air rounds per target and interception (7.1); STORM Editor (13.3); appendix A updated."),
    ]),
    (6, "27 DÉC 2026", "27 DEC 2026", [
        ("vol1", "Économie des munitions, réglable dans Doctrine et ROE (8.3.1, 9.4.2) ; missiles infrarouges contre les petites munitions et les drones lents (8.3) ; règles de jeu aériennes « batteries connues par leur radar » et « plan de vol d'abord » (9.4.3) ; nouvelle fenêtre Sons : profils, domaines, niveaux, vos propres fichiers (17.8) ; forces du briefing comptées par nature, installations à part (1.5.4) ; glossaire.",
         "Ammunition economy, set in Doctrine and ROE (8.3.1, 9.4.2); infrared missiles against small munitions and slow drones (8.3); air game rules “batteries known by their radar” and “flight plan first” (9.4.3); new Sounds window: profiles, domains, levels, your own files (17.8); briefing forces counted by nature, facilities apart (1.5.4); glossary."),
        ("vol2", "Revue de fond : économie des munitions et missiles infrarouges contre les petites munitions (6.4.4), avions qui se défendent contre les munitions lentes (6.4.1), coups par cible et distance de tir par défaut (6.1.5, 6.2.3) ; nouvelle section 2.8.5, appui aérien rapproché (désignation laser, rafales, roquettes de nuit, mitrailleuses de chars) ; nouvelle section 2.5.9, règles de jeu aériennes ; réflexes indépendants des tactiques et silence par menace (2.5.1, 2.5.6) ; missiles antiradar à 2,5 rayons létaux (2.3.6), fenêtre de largage (2.3.7) ; avions sans mission au sol et alerte en 10 min (2.2.1), catapultes et tremplin (2.2.5) ; hauteur minimale de sécurité et virages (2.1.1), perte de liaison des drones (2.1.4) ; missions aériennes de l'IA (2.7.2) ; mer et bruit de trafic par bassin (3.1.4, 3.3) ; cible disparue (6.5).",
         "In-depth review: ammunition economy and infrared missiles against small munitions (6.4.4), aircraft defending against slow munitions (6.4.1), default rounds per target and firing distance (6.1.5, 6.2.3); new section 2.8.5, close air support (laser designation, bursts, rockets at night, tank machine guns); new section 2.5.9, air game rules; reflexes independent of the tactics and silence under threat (2.5.1, 2.5.6); anti-radiation missiles within 2.5 lethal radii (2.3.6), release window (2.3.7); aircraft without a mission stay on the ground and scramble in 10 min (2.2.1), catapults and ski-jump (2.2.5); minimum safe height and turns (2.1.1), drone lost link (2.1.4); AI air missions (2.7.2); sea and shipping noise by basin (3.1.4, 3.3); target gone (6.5)."),
        ("vol3", "Appui aérien rapproché de l'IA et reconnaissance des seuls secteurs utiles (5.1, 6.4.1) ; pause opérationnelle raccourcie et renforcée (5.4.1) ; règles de jeu aériennes hors doctrine (6.6, 8.5.1) ; réserve de feu et économie des munitions dans un camp IA (8.5.4) ; tolérance d'« interdire » (8.3.1).",
         "AI close air support and reconnaissance of the useful sectors only (5.1, 6.4.1); shortened and reinforced operational pause (5.4.1); air game rules outside the doctrines (6.6, 8.5.1); fire reserve and ammunition economy in an AI side (8.5.4); tolerance of “deny” (8.3.1)."),
        ("vol4", "Nouvelle table [[ammo_economy]] (7.9) ; clés radar_battery et plan_first de [[air_tactics]] (7.2) ; annexe A à jour.",
         "New table [[ammo_economy]] (7.9); keys radar_battery and plan_first of [[air_tactics]] (7.2); appendix A updated."),
    ]),    (7, "27 DÉC 2026", "27 DEC 2026", [
        ("vol1", "Audit des lots antérieurs : menus complétés (Rejeu, Exagération du relief, Vol vers une vue mémorisée, Zones d'engagement, Rechercher sur la carte, Déléguer à l'IA, Postes de commandement et délais, Émissions du camp : 3.2) ; groupe date-heure « 15·1043Z » (3.3) ; sauvegardes automatiques et de secours, base de matériels d'une sauvegarde (3.7, 17.4.2) ; menu radial : Rentrer, sol, décollage, drone sous-marin, chenal (6.3) ; décoller et rentrer (11.4) ; zones d'engagement, ordres en attente et artillerie dans Doctrine et ROE (9.4) ; délégation à l'IA (10.4) ; lignes de communication par onglet de la fiche (13.2) ; Raid sur Sébastopol (B.2) ; dossiers (1.3.5) ; glossaire.",
         "Audit of earlier lots: menus completed (Replay, Relief exaggeration, Camera flight to a kept view, Zones of engagement, Search the map, Delegate to the AI, Command posts and delays, Side emissions: 3.2); date-time group “15·1043Z” (3.3); automatic and rescue saves, equipment base of a save (3.7, 17.4.2); radial menu: Return, ground, take-off, underwater drone, channel (6.3); taking off and returning (11.4); zones of engagement, pending orders and artillery in Doctrine and ROE (9.4); delegation to the AI (10.4); communication lines by card tab (13.2); Raid on Sevastopol (B.2); folders (1.3.5); glossary."),
    ]),
    (7, "27 DÉC 2026", "27 DEC 2026", [
        ("vol4", "Audit : l'éditeur intégré décrit avec ses formulaires (étapes météo, espace, chenaux, plan de vol, missions navales et terrestres, cibles planifiées, batteries, événements, renseignement de l'IA, tables de comportement, géopolitique) et ses Sections avancées (2.4 à 2.16, 1.3) ; la vérification de l'éditeur lit l'espace et la géopolitique (2.11, 12.1) ; 27 tables et ordre d'écriture (4.2, 4.6) ; messages du chargeur corrigés (5.2.8, 7.1 à 7.6, 8.2, 10.6, 11.2, 12.2.2) ; menus de STORM Editor (13.5.1).",
         "Audit: the built-in editor described with its forms (weather steps, space, channels, flight plan, naval and ground missions, planned targets, batteries, events, AI intelligence, behaviour tables, geopolitics) and its Advanced sections (2.4 to 2.16, 1.3); the editor's check reads space and geopolitics (2.11, 12.1); 27 tables and writing order (4.2, 4.6); loader messages corrected (5.2.8, 7.1 to 7.6, 8.2, 10.6, 11.2, 12.2.2); STORM Editor menus (13.5.1)."),
    ]),
]
MONTHS_UP = ["JAN", "FÉV", "MAR", "AVR", "MAI", "JUIN", "JUIL", "AOÛT", "SEPT", "OCT", "NOV", "DÉC"]
MONTHS_EN = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"]


def text(h):
    return html.unescape(re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", h))).strip()


def fold(s):
    return unicodedata.normalize("NFKD", s).encode("ascii", "ignore").decode().lower()


def scan(page, groups=None):
    """Chapters (h1, or the domain groups of build.py) with their sections (h2), and search
    entries for h2/h3."""
    body = page[page.index("<main"):]
    heads = list(re.finditer(r'<h([123]) id="([^"]+)">(.*?)</h\1>', body, flags=re.S))
    chapters, entries = [], []
    for i, m in enumerate(heads):
        level, hid, title = int(m.group(1)), m.group(2), text(m.group(3))
        end = heads[i + 1].start() if i + 1 < len(heads) else len(body)
        words = len(text(body[m.end():end]).split())
        if groups is not None:
            if level == 1:
                continue
            g = groups.get(title[:1])
            if level == 2 and g and (not chapters or chapters[-1]["t"] != f"{title[:1]}. {g}"):
                chapters.append({"id": hid, "t": f"{title[:1]}. {g}", "w": 0, "s": []})
        if level == 1:
            chapters.append({"id": hid, "t": title, "w": words, "s": []})
        else:
            if chapters:
                chapters[-1]["w"] += words
                if level == 2:
                    chapters[-1]["s"].append({"id": hid, "t": title})
            entries.append({"id": hid, "t": title, "c": chapters[-1]["t"] if chapters else "",
                            "x": text(body[m.end():end])[:700]})
    return chapters, entries


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    out = pathlib.Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    d = datetime.date.today()
    date_txt = f"{d.day} {vb.MONTHS[d.month - 1]} {d.year}"
    stamp = f"{d.day:02d} {MONTHS_UP[d.month - 1]} {d.year}"
    stamp_en = f"{d.day:02d} {MONTHS_EN[d.month - 1]} {d.year}"
    date_en = f"{d.day} {vb.MONTHS_EN[d.month - 1]} {d.year}"
    vols, index = {"fr": [], "en": []}, {"fr": [], "en": []}
    for lang in ("fr", "en"):
        for v in vb.VOLUMES:
            if lang == "en" and not list(vb.source(v, "en").glob("*.md")):
                # No English text yet: the English interface shows the French volume.
                vols["en"].append(dict(vols["fr"][len(vols["en"])], fallback=True))
                index["en"].extend(e for e in index["fr"] if e["v"] == int(v[-1]))
                continue
            f = out / f"storm-manual-{v}_{lang.upper()}.html"
            vb.build(v, f, date_txt if lang == "fr" else date_en, lang)
            groups = (vb.GROUPS if lang == "fr" else vb.GROUPS_EN).get(v)
            chapters, entries = scan(f.read_text(encoding="utf-8"), groups)
            base, light, dark, line, line_en, title_en = SPINES[v]
            words = sum(c["w"] for c in chapters)
            vols[lang].append({"v": v, "n": int(v[-1]), "title": vb.VOLUMES[v][0], "title_en": title_en,
                               "line": line, "line_en": line_en, "file": f.name, "pages": max(1, words // 330),
                               "base": base, "light": light, "dark": dark,
                               "ch": [{"id": c["id"], "t": c["t"], "p": max(1, round(c["w"] / 330)),
                                       "s": c["s"]} for c in chapters]})
            for e in entries:
                index[lang].append({"v": int(v[-1]), "id": e["id"], "t": e["t"], "c": e["c"],
                                    "k": fold(e["t"] + " " + e["c"] + " " + e["x"]), "x": e["x"][:220]})
    data = {"vols": vols, "tasks": TASKS, "rev": REVISIONS, "edition": EDITION, "stamp": stamp, "stamp_en": stamp_en}
    page = TEMPLATE
    rep = {
        "{{data}}": json.dumps(data, ensure_ascii=False).replace("</", "<\\/"),
        "{{index}}": json.dumps(index, ensure_ascii=False).replace("</", "<\\/"),
        "{{edition}}": str(EDITION),
        "{{banner}}": vb.b64(vb.HERE / "assets/banner.webp", "image/webp"),
        "{{logo}}": vb.b64(vb.HERE / "assets/logo-engine.svg", "image/svg+xml"),
        "{{f_reg}}": vb.b64(vb.FONTS / "IBMPlexSansCondensed-Regular.woff2", "font/woff2"),
        "{{f_semi}}": vb.b64(vb.FONTS / "IBMPlexSansCondensed-SemiBold.woff2", "font/woff2"),
        "{{f_disp}}": vb.b64(vb.FONTS / "michroma-400.woff2", "font/woff2"),
    }
    for k, val in rep.items():
        page = page.replace(k, val)
    (out / "index.html").write_text(page, encoding="utf-8")
    print(f"{out / 'index.html'}: {len(page) // 1024} kB, {len(index['fr'])} + {len(index['en'])} search entries")


TEMPLATE = r"""<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>STORM ENGINE — Technical Library</title>
<style>
@font-face{font-family:Plex;src:url({{f_reg}}) format("woff2");font-weight:400}
@font-face{font-family:Plex;src:url({{f_semi}}) format("woff2");font-weight:600}
@font-face{font-family:Michroma;src:url({{f_disp}}) format("woff2")}
:root{--bg:#16181b;--ink:#dfe1e4;--head:#eceef0;--mute:#a6abb1;--line:#363b41;--gold:#c7a458;--accent:#86a6bf;--mark:#b9c0c8;--panel:#1e2125;--paper:#eceae4}
*{box-sizing:border-box}
html{scroll-behavior:smooth}
body{margin:0;background:var(--bg);color:var(--ink);font:400 16px/1.55 Plex,system-ui,sans-serif;min-height:100vh}
a{color:inherit;text-decoration:none}
.wrap{max-width:1280px;margin:0 auto;padding:0 28px}
/* Banner */
.banner{position:relative;z-index:4;height:250px;background:#16181b url({{banner}}) center 40%/cover;border-bottom:1px solid var(--line);overflow:visible}
.banner:after{content:"";position:absolute;inset:0;pointer-events:none;background:linear-gradient(90deg,rgba(22,24,27,.92) 0%,rgba(22,24,27,.55) 55%,rgba(22,24,27,.2) 100%),linear-gradient(0deg,var(--bg) 0%,transparent 45%)}
.banner .wrap{position:relative;z-index:1;height:100%;display:flex;flex-direction:column;justify-content:center}
.banner img{width:330px;filter:drop-shadow(0 4px 14px rgba(0,0,0,.7))}
.banner h1{font:400 30px/1.2 Michroma,sans-serif;letter-spacing:.06em;margin:14px 0 6px;color:var(--gold);text-transform:uppercase}
.banner p{margin:0;color:var(--mute);letter-spacing:.04em}
.row{display:flex;align-items:center;justify-content:space-between;gap:28px;margin-top:18px}
.validity{display:flex;gap:0;flex:none;font:600 12px/1 Plex;letter-spacing:.14em;text-transform:uppercase}
.validity span{border:1px solid #4a5058;padding:7px 12px;background:rgba(22,24,27,.75)}
.validity span+span{border-left:0}
.validity b{color:var(--gold);font-weight:600}
i[data-t],i.stamp{font-style:normal}
.lang{position:absolute;right:28px;top:26px;display:flex;border:1px solid #4a5058;background:rgba(22,24,27,.8)}
.lang button{font:600 12px Plex;letter-spacing:.14em;color:var(--mute);background:none;border:0;padding:8px 14px;cursor:pointer}
.lang button+button{border-left:1px solid #4a5058}
.lang button.on{color:#16181b;background:var(--gold)}
/* Search */
.search{position:relative;flex:0 1 560px;z-index:5}
.search input{width:100%;font:400 15px Plex;color:var(--ink);background:#1e2125;border:1px solid #4a5058;border-radius:0;padding:9px 16px 9px 42px;outline:none;box-shadow:0 8px 22px rgba(0,0,0,.45)}
.search input:focus{border-color:var(--gold)}
.search svg{position:absolute;left:14px;top:50%;margin-top:-9px;opacity:.6}
.search input:not(:placeholder-shown)~kbd{display:none}
.search kbd{position:absolute;right:10px;top:50%;transform:translateY(-50%);font:600 12px Plex;border:1px solid #3a434d;border-radius:3px;padding:3px 7px;color:var(--mute)}
.results{position:absolute;right:0;width:max(100%,680px);top:100%;margin-top:6px;background:#1e2125;border:1px solid #4a5058;border-radius:0;max-height:60vh;overflow:auto;display:none;box-shadow:0 18px 40px rgba(0,0,0,.6)}
.results.on{display:block}
.results a{display:grid;grid-template-columns:62px 1fr;gap:12px;padding:11px 16px;border-bottom:1px solid var(--line)}
.results a:hover,.results a.sel{background:#262a2f}
.results .tag{font:600 11px/1 Plex;letter-spacing:.1em;padding:5px 0;text-align:center;border-radius:2px;color:#fff;height:fit-content;margin-top:2px}
.results .rt{font-weight:600}.results .rc{color:var(--mute);font-size:13px}.results .rx{color:#aab2ba;font-size:13.5px;margin-top:2px}
.results mark{background:none;color:var(--gold)}
.results .none{padding:16px;color:var(--mute)}
/* Shelf scene */
.scene{position:relative;margin:0;padding:40px 0 0;overflow:hidden;border-top:1px solid var(--line);border-bottom:1px solid var(--line);
 background:
  radial-gradient(ellipse 50% 60% at 18% 30%,rgba(134,166,191,.13),transparent 70%),
  radial-gradient(ellipse 40% 50% at 82% 25%,rgba(199,164,88,.10),transparent 70%),
  linear-gradient(rgba(120,160,200,.045) 1px,transparent 1px) 0 0/44px 44px,
  linear-gradient(90deg,rgba(120,160,200,.045) 1px,transparent 1px) 0 0/44px 44px,
  linear-gradient(180deg,#191b1f,#111316)}
.scene h2{font:400 13px Michroma;letter-spacing:.2em;color:var(--mute);text-align:center;margin:0 0 6px;text-transform:uppercase}
.scene .hint{text-align:center;color:#5f6872;font-size:13px;margin-bottom:26px}
.shelf{position:relative;display:flex;justify-content:center;align-items:flex-end;gap:34px;height:520px;perspective:1600px;perspective-origin:50% 20%}
.plank{position:absolute;left:6%;right:6%;bottom:0;height:34px;background:linear-gradient(180deg,#3a4148 0%,#20262c 18%,#151a1f 60%,#0b0e11 100%);border-top:1px solid #59626b;box-shadow:0 30px 60px rgba(0,0,0,.8)}
.plank:before{content:"";position:absolute;left:0;right:0;top:-1px;height:2px;background:linear-gradient(90deg,transparent,rgba(255,255,255,.25),transparent)}
.plank:after{content:"";position:absolute;left:0;right:0;bottom:-40px;height:40px;background:linear-gradient(180deg,rgba(0,0,0,.6),transparent)}
/* Binder: a 3D box (spine facing the viewer, cover on the right, page block on top) */
.binder{--w:150px;--h:450px;--d:190px;position:relative;width:var(--w);height:var(--h);margin-bottom:34px;transform-style:preserve-3d;transform:rotateY(-24deg) rotateX(-11deg);transition:transform .45s cubic-bezier(.2,.8,.2,1);cursor:pointer;outline:none}
.binder:hover,.binder:focus-visible{transform:rotateY(-24deg) rotateX(-11deg) translateZ(70px) translateY(-14px)}
.binder>div{position:absolute;backface-visibility:hidden}
.spine{inset:0;border-radius:7px 7px 5px 5px;overflow:hidden;
 background:
  linear-gradient(90deg,rgba(0,0,0,.55) 0%,rgba(0,0,0,.05) 9%,rgba(255,255,255,.16) 24%,rgba(255,255,255,.04) 42%,rgba(0,0,0,.08) 70%,rgba(0,0,0,.5) 100%),
  var(--grain),
  var(--base);
 box-shadow:inset 0 2px 0 rgba(255,255,255,.18),inset 0 -3px 6px rgba(0,0,0,.5);transform:translateZ(calc(var(--d)/2))}
.cover{top:0;left:calc((var(--w) - var(--d))/2);width:var(--d);height:var(--h);transform:rotateY(90deg) translateZ(calc(var(--w)/2));
 background:linear-gradient(90deg,rgba(0,0,0,.45),rgba(255,255,255,.07) 30%,rgba(0,0,0,.25)),var(--grain),var(--dark);border-radius:0 6px 6px 0}
.cover:after{content:"";position:absolute;right:18px;top:24px;bottom:24px;width:18px;border-left:1px solid rgba(255,255,255,.08)}
.topface{left:0;top:calc((var(--h) - var(--d))/2);width:var(--w);height:var(--d);transform:rotateX(90deg) translateZ(calc(var(--h)/2));
 background:linear-gradient(90deg,var(--dark) 0 9px,transparent 9px calc(100% - 9px),var(--dark) calc(100% - 9px)),
  repeating-linear-gradient(90deg,#e9e3d5 0 2px,#d6cfbf 2px 3px)}
.topface i{position:absolute;top:calc(var(--y));left:calc(100% - 9px);width:9px;height:26px;background:var(--c);box-shadow:inset 0 0 0 1px rgba(0,0,0,.2)}
/* Spine dressing */
.lab{position:absolute;left:16px;right:16px;top:22px;bottom:118px;background:var(--paper-tex),radial-gradient(ellipse 120% 80% at 40% 30%,#e6dcc6,#d3c6aa 75%,#c4b594);border-radius:1px;box-shadow:inset 0 0 0 1px rgba(60,45,20,.28),0 1px 0 rgba(255,255,255,.15),inset 0 0 18px rgba(90,70,30,.35),inset 0 -6px 10px rgba(90,70,30,.18);color:#1a1d21;display:flex;flex-direction:column;align-items:center;padding:12px 8px 10px;overflow:hidden}
.lab .eng{font:400 8.5px/1 Michroma;letter-spacing:.16em;color:#4a4f55}
.lab .band{width:100%;height:5px;background:var(--base);margin:9px 0 10px}
.lab .vn{font:400 10px/1 Michroma;letter-spacing:.18em;color:#555}
.lab .num{font:400 50px/1 Michroma;margin:4px 0 6px;color:var(--dark)}
.lab .ttl{flex:1;writing-mode:vertical-rl;transform:rotate(180deg);font:600 16px/1.15 Plex;letter-spacing:.12em;text-transform:uppercase;text-align:center;color:#1c2024}
.lab .ed{font:600 8.5px/1.4 Plex;letter-spacing:.1em;color:#4a4f55;text-align:center;margin-top:8px;text-transform:uppercase}
.lab .bar{height:15px;width:78%;margin-top:6px;background:repeating-linear-gradient(90deg,#1b1d20 0 1px,transparent 1px 3px,#1b1d20 3px 5px,transparent 5px 6px,#1b1d20 6px 7px,transparent 7px 10px)}
.hole{position:absolute;left:50%;bottom:44px;width:46px;height:46px;margin-left:-23px;border-radius:50%;background:radial-gradient(circle at 50% 40%,#050607 52%,#2a2f35 56%,#9aa3ab 62%,#555c63 68%,#1d2125 74%,transparent 76%)}
.wear{position:absolute;inset:0;background:radial-gradient(ellipse 30% 6% at 50% 0%,rgba(255,255,255,.12),transparent),radial-gradient(ellipse 60% 4% at 40% 100%,rgba(255,255,255,.08),transparent);pointer-events:none}
.shadow{position:absolute;left:-10%;right:-60%;bottom:-38px;height:30px;background:radial-gradient(ellipse at 40% 50%,rgba(0,0,0,.75),transparent 70%);transform:translateZ(0)}
.caption{position:absolute;left:50%;bottom:-100px;transform:translateX(-50%);white-space:nowrap;text-align:center;font-size:12.5px;color:var(--mute);letter-spacing:.04em}
.caption b{display:block;color:var(--ink);font-weight:600;letter-spacing:.08em;text-transform:uppercase;font-size:12px}
.shelfpad{height:120px}
/* Open binder (dialog) */
.veil{position:fixed;inset:0;background:rgba(3,4,6,.82);backdrop-filter:blur(5px);display:none;align-items:center;justify-content:center;z-index:20;padding:24px}
.veil.on{display:flex}
.open{position:relative;display:grid;grid-template-columns:420px 1fr;width:min(1180px,100%);height:min(780px,92vh);filter:drop-shadow(0 30px 60px rgba(0,0,0,.8));animation:pop .35s cubic-bezier(.2,.8,.2,1)}
@keyframes pop{from{transform:scale(.94) translateY(20px);opacity:0}}
.fcover{position:relative;border-radius:8px 0 0 8px;overflow:hidden;background:linear-gradient(105deg,rgba(255,255,255,.12),rgba(255,255,255,0) 35%,rgba(0,0,0,.35)),var(--grain),var(--base);padding:34px 30px;display:flex;flex-direction:column;color:#fff}
.fcover:after{content:"";position:absolute;right:0;top:0;bottom:0;width:22px;background:linear-gradient(90deg,transparent,rgba(0,0,0,.55))}
.fcover .plate{background:var(--paper-tex),radial-gradient(ellipse 120% 90% at 40% 30%,#e6dcc6,#d3c6aa 80%,#c4b594);color:#1b1e22;border-radius:3px;padding:26px 24px;box-shadow:inset 0 0 0 1px rgba(0,0,0,.2),0 6px 16px rgba(0,0,0,.35)}
.fcover .plate .eng{font:400 11px Michroma;letter-spacing:.2em;color:#4a4f55}
.fcover .plate .band{height:6px;background:var(--base);margin:14px 0}
.fcover .plate .vn{font:400 12px Michroma;letter-spacing:.2em;color:#555}
.fcover .plate h3{font:400 25px/1.25 Michroma;margin:8px 0 10px;text-transform:uppercase;color:var(--dark)}
.fcover .plate p{margin:0;font-size:14.5px;color:#3c4248}
.fcover dl{margin:26px 0 0;display:grid;grid-template-columns:auto 1fr;gap:6px 16px;font-size:13px;letter-spacing:.06em;text-transform:uppercase}
.fcover dt{color:rgba(255,255,255,.6)}.fcover dd{margin:0;font-weight:600}
.fcover .go{margin-top:auto;display:inline-flex;align-items:center;justify-content:center;gap:10px;background:#f4efe3;color:#15181b;font:600 14px Plex;letter-spacing:.1em;text-transform:uppercase;padding:14px 18px;border-radius:3px;box-shadow:0 6px 16px rgba(0,0,0,.35)}
.fcover .go:hover{background:#fff}
.rings{position:absolute;left:-14px;top:0;bottom:0;width:28px;display:flex;flex-direction:column;justify-content:space-around;padding:90px 0;z-index:2}
.rings i{display:block;height:46px;border-radius:14px;background:linear-gradient(90deg,#4a5057,#d9dee2 45%,#7b838a 70%,#2b3035);box-shadow:0 2px 4px rgba(0,0,0,.6)}
.pages{position:relative;background:var(--paper);border-radius:0 8px 8px 0;overflow:hidden;display:grid;grid-template-columns:1fr 64px;
 box-shadow:inset 18px 0 30px -18px rgba(0,0,0,.45),3px 3px 0 #ddd5c4,6px 6px 0 #cfc7b5}
.pages .sheet{overflow:auto;padding:30px 36px;color:#1c2024}
.pages .hdr{display:flex;justify-content:space-between;font:600 11px Plex;letter-spacing:.14em;text-transform:uppercase;color:#6b6457;border-bottom:2px solid #1c2024;padding-bottom:8px;margin-bottom:6px}
.pages h4{font:400 15px Michroma;letter-spacing:.08em;margin:14px 0 4px;text-transform:uppercase}
.chap{border-bottom:1px solid #d4ccbb;padding:12px 0}
.chap>a{display:flex;justify-content:space-between;gap:16px;font-weight:600;font-size:16px}
.chap>a:hover{color:var(--base)}
.chap>a span{font-weight:400;color:#7a7365;font-size:13px;white-space:nowrap}
.chap ul{margin:6px 0 0;padding:0;list-style:none;columns:2;column-gap:28px;font-size:13.5px;color:#4a4f55}
.chap li{break-inside:avoid;padding:1px 0}.chap li a:hover{color:var(--base);text-decoration:underline}
.tabs{position:relative;background:linear-gradient(90deg,rgba(0,0,0,.08),transparent 30%)}
.tabs a{position:absolute;right:6px;width:50px;height:var(--th);top:var(--ty);background:linear-gradient(90deg,var(--tc),color-mix(in srgb,var(--tc) 80%,#fff));border-radius:0 6px 6px 0;box-shadow:2px 2px 4px rgba(0,0,0,.25),inset 0 0 0 1px rgba(0,0,0,.15);display:flex;align-items:center;justify-content:center;font:600 12px Plex;color:#fff;writing-mode:vertical-rl;letter-spacing:.06em;transition:right .2s}
.tabs a:hover{right:0}
.close{position:absolute;right:-14px;top:-14px;width:34px;height:34px;border-radius:0;background:#1e2125;border:1px solid #47515b;color:var(--ink);font:400 20px/32px Plex;text-align:center;cursor:pointer;z-index:3}
/* Lower sections */
.grid3{display:grid;grid-template-columns:1.1fr 1fr 1.2fr;gap:26px;margin:56px 0}
.card{position:relative;background:var(--panel);border:1px solid var(--line);border-radius:0;padding:22px 24px}
.card:before,.card:after{content:"";position:absolute;width:12px;height:12px;border-color:var(--mark);border-style:solid}
.card:before{left:-1px;top:-1px;border-width:2px 0 0 2px}.card:after{right:-1px;bottom:-1px;border-width:0 2px 2px 0}
.card h2{font:400 13px Michroma;letter-spacing:.16em;text-transform:uppercase;color:var(--gold);margin:0 0 16px}
.task{display:flex;gap:14px;align-items:center;padding:10px 0;border-bottom:1px solid var(--line)}
.task:last-child{border:0}
.task i{flex:none;width:6px;height:34px;border-radius:2px;background:var(--c)}
.task b{display:block;font-weight:600}.task span{color:var(--mute);font-size:13.5px}
.task:hover b{color:var(--gold)}
.rev .head{display:flex;justify-content:space-between;font:600 12px Plex;letter-spacing:.12em;text-transform:uppercase;border-bottom:1px solid #3a434d;padding-bottom:8px;margin-bottom:8px}
.rev .head b{color:var(--gold)}
.rev p{margin:8px 0;font-size:14px;display:grid;grid-template-columns:52px 1fr;gap:10px}
.rev p.note{display:block;color:var(--mute);font-size:12.5px;font-style:italic;margin-top:14px}
.rev p em{font-style:normal;font:600 11px/1 Plex;letter-spacing:.08em;color:#fff;padding:5px 0;text-align:center;border-radius:2px;height:fit-content}
table.lep{width:100%;border-collapse:collapse;font-size:13.5px}
.lep th{text-align:left;font:600 11px Plex;letter-spacing:.12em;text-transform:uppercase;color:var(--mute);border-bottom:1px solid #3a434d;padding:6px 4px}
.lep td{border-bottom:1px solid var(--line);padding:6px 4px}
.lep td:last-child,.lep th:last-child{text-align:right}
.lep tr.vol td{font-weight:600;color:var(--gold);padding-top:12px}
.scroll{max-height:470px;overflow:auto;padding-right:6px}
footer{border-top:1px solid var(--line);padding:22px 0 40px;color:#5f6872;font-size:12.5px;letter-spacing:.08em;text-transform:uppercase;display:flex;justify-content:space-between}
@media (max-width:1000px){.grid3{grid-template-columns:1fr}.open{grid-template-columns:1fr;height:auto;max-height:92vh;overflow:auto}.fcover{border-radius:8px 8px 0 0}.pages{border-radius:0 0 8px 8px;min-height:60vh}.rings{display:none}.shelf{transform:scale(.62);transform-origin:50% 100%;gap:14px}}
@media (prefers-reduced-motion:reduce){*{transition:none!important;animation:none!important}}
</style></head>
<body>
<svg width="0" height="0" style="position:absolute"><filter id="n"><feTurbulence type="fractalNoise" baseFrequency=".9" numOctaves="2" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 .5  0 0 0 0 .5  0 0 0 0 .5  0 0 0 .09 0"/></filter></svg>
<header class="banner"><div class="wrap">
<img src="{{logo}}" alt="STORM ENGINE">
<h1 data-t="lib"></h1>
<p data-t="tagline"></p>
<div class="row"><div class="validity"><span><i data-t="edition"></i> <b>{{edition}}</b></span><span><i data-t="effective"></i> <b class="stamp"></b></span><span id="totpages"></span></div>
<div class="search">
<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="#dfe1e4" stroke-width="2"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.6-3.6"/></svg>
<input id="q" type="search" autocomplete="off">
<kbd>/</kbd>
<div class="results" id="res" role="listbox"></div>
</div></div>
<div class="lang" role="group" aria-label="Language"><button data-l="en">EN</button><button data-l="fr">FR</button></div>
</div></header>
</div>
<section class="scene">
<h2 data-t="volumes"></h2><div class="hint" data-t="hint"></div>
<div class="shelf" id="shelf"><div class="plank"></div></div>
<div class="shelfpad"></div>
</section>
<div class="wrap">
<div class="grid3">
<div class="card"><h2 data-t="quick"></h2><div id="tasks"></div></div>
<div class="card rev"><h2 data-t="bulletin"></h2><div id="rev"></div></div>
<div class="card"><h2 data-t="lep"></h2><div class="scroll lep"><table class="lep" id="lep"></table></div></div>
</div>
<footer><span>STORM ENGINE · <i data-t="lib"></i></span><span><i data-t="edition"></i> {{edition}} · <i class="stamp"></i></span></footer>
</div>
<div class="veil" id="veil" role="dialog" aria-modal="true"></div>
<script>
const D={{data}}, IX={{index}};
const T={
 en:{lib:'Technical Library',tagline:'User documentation · four volumes · online help',edition:'Edition',effective:'Effective',pages:'pages approx.',
  search:'Search all four volumes: patrol, channel, refuelling, Ares…',volumes:'The volumes',hint:'Hover over a binder to pull it from the shelf, click to open it at its dividers.',
  quick:'Quick access',bulletin:'Revision bulletin',lep:'List of effective chapters',chapter:'Chapter',chapters:'Chapters',none:'No results in the four volumes.',
  open:'Open volume',toc:'Table of contents',close:'Close',volume:'Volume',approx:'approx.',lang:'Volume contents are written in French.'},
 fr:{lib:'Bibliothèque technique',tagline:"Documentation de l'utilisateur · quatre volumes · aide en ligne",edition:'Édition',effective:'En vigueur',pages:'pages env.',
  search:'Rechercher dans les quatre volumes : patrouille, chenal, ravitaillement, Ares…',volumes:'Les volumes',hint:"Survolez un classeur pour le sortir du rayon, cliquez pour l'ouvrir sur ses intercalaires.",
  quick:'Accès rapides',bulletin:'Bulletin de révision',lep:'Liste des chapitres en vigueur',chapter:'Chapitre',chapters:'Chapitres',none:'Aucun résultat dans les quatre volumes.',
  open:'Ouvrir le volume',toc:'Table des matières',close:'Fermer',volume:'Volume',approx:'env.',lang:''}
};
let L='en';try{const s=localStorage.getItem('storm-help-lang');if(s==='fr'||s==='en')L=s}catch(e){}
const t=k=>T[L][k];
const grain="url(\"data:image/svg+xml;utf8,"+encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="160" height="160"><filter id="n"><feTurbulence type="fractalNoise" baseFrequency=".85" numOctaves="3" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 0 0 .07 0"/></filter><rect width="100%" height="100%" filter="url(#n)"/></svg>')+"\")";
document.documentElement.style.setProperty('--grain',grain);
const paper="url(\"data:image/svg+xml;utf8,"+encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="400" height="400"><filter id="f"><feTurbulence type="fractalNoise" baseFrequency=".035 .6" numOctaves="3" seed="7" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 .35  0 0 0 0 .27  0 0 0 0 .14  0 0 0 .22 0"/></filter><filter id="g"><feTurbulence type="fractalNoise" baseFrequency="1.1" numOctaves="2" seed="3" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 .3  0 0 0 0 .22  0 0 0 0 .1  0 0 0 .16 0"/></filter><filter id="s"><feTurbulence type="fractalNoise" baseFrequency=".0125" numOctaves="2" seed="11" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 .45  0 0 0 0 .35  0 0 0 0 .15  0 0 0 .5 -.18"/></filter><rect width="100%" height="100%" filter="url(#s)"/><rect width="100%" height="100%" filter="url(#f)"/><rect width="100%" height="100%" filter="url(#g)"/></svg>')+"\")";
document.documentElement.style.setProperty('--paper-tex',paper);
const esc=s=>s.replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
const V=n=>D.vols[L][n-1];
const chap=(v,p)=>{const re=new RegExp('^((Annexe|Appendix)\\s+)?'+p+'[.\\s]');const c=v.ch.find(c=>re.test(c.t));return c?c.id:''};
const vt=v=>L==='en'?v.title_en:v.title, vl=v=>L==='en'?v.line_en:v.line, st=()=>L==='en'?D.stamp_en:D.stamp;
const href=(v,id)=>v.file+'#'+id;
const vars=v=>`--base:${v.base};--light:${v.light};--dark:${v.dark}`;
const tabColors=['#46657d','#86692a','#55704a','#9b4a3c','#4d5663','#6b8aa3','#a8873f','#76925f','#b25d4c','#6b727b','#3a5466','#8f7a45'];
const shelf=document.getElementById('shelf'),veil=document.getElementById('veil'),q=document.getElementById('q'),res=document.getElementById('res');
function render(){
  document.documentElement.lang=L;document.title='STORM ENGINE — '+t('lib');
  document.querySelectorAll('[data-t]').forEach(e=>e.textContent=t(e.dataset.t));
  document.querySelectorAll('.stamp').forEach(e=>e.textContent=st());
  document.querySelectorAll('.lang button').forEach(b=>b.classList.toggle('on',b.dataset.l===L));
  q.placeholder=t('search');q.setAttribute('aria-label',t('search'));
  document.getElementById('totpages').innerHTML='<b>'+D.vols[L].reduce((a,v)=>a+v.pages,0)+'</b> '+t('pages');
  shelf.querySelectorAll('.binder').forEach(b=>b.remove());
  D.vols[L].forEach(v=>{
    const b=document.createElement('div');b.className='binder';b.tabIndex=0;b.style.cssText=vars(v);
    b.setAttribute('role','button');b.setAttribute('aria-label',`${t('volume')} ${v.n}, ${vt(v)}`);
    const tabs=v.ch.slice(0,12).map((c,i)=>`<i style="--y:${12+i*(160/Math.max(1,Math.min(12,v.ch.length)))}px;--c:${tabColors[i%12]}"></i>`).join('');
    b.innerHTML=`<div class="spine"><div class="lab"><div class="eng">STORM ENGINE</div><div class="band"></div><div class="vn">${t('volume').toUpperCase()}</div><div class="num">${v.n}</div><div class="ttl">${esc(vt(v))}</div><div class="ed">${t('edition')} ${D.edition}<br>${st()}</div><div class="bar"></div></div><div class="hole"></div><div class="wear"></div></div><div class="cover"></div><div class="topface">${tabs}</div><div class="shadow"></div><div class="caption"><b>Vol ${v.n}</b>${v.pages} ${t('pages')}</div>`;
    b.onclick=()=>openVol(v.n);b.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();openVol(v.n)}};
    shelf.appendChild(b);
  });
  document.getElementById('tasks').innerHTML=D.tasks.map(([lf,xf,le,xe,v,p])=>{const o=V(+v.slice(-1));return `<a class="task" href="${href(o,chap(o,p))}" target="_blank" style="--c:${o.base}"><i></i><div><b>${esc(L==='en'?le:lf)}</b><span>Vol ${o.n} · ${esc(L==='en'?xe:xf)}</span></div></a>`}).join('');
  document.getElementById('rev').innerHTML=D.rev.map(([e,df,de,items])=>`<div class="head"><span>${t('edition')} <b>${e}</b></span><span>${L==='en'?de:df}</span></div>`+items.map(([v,tf,te])=>{const o=V(+v.slice(-1));return `<p><em style="background:${o.base}">VOL ${o.n}</em><span>${esc(L==='en'?te:tf)}</span></p>`}).join('')).join('');
  document.getElementById('lep').innerHTML=`<tr><th>${t('chapter')}</th><th>Pages</th></tr>`+D.vols[L].map(v=>`<tr class="vol"><td>Vol ${v.n} · ${esc(vt(v))}</td><td>${v.pages}</td></tr>`+v.ch.map(c=>`<tr><td><a href="${href(v,c.id)}" target="_blank">${esc(c.t)}</a></td><td>${c.p}</td></tr>`).join('')).join('');
  if(q.value.trim())search();
}
function openVol(n){
  const v=V(n);
  const chs=v.ch.map(c=>`<div class="chap" id="o-${c.id}"><a href="${href(v,c.id)}" target="_blank">${esc(c.t)}<span>${c.p} p.</span></a>${c.s.length?'<ul>'+c.s.map(s=>`<li><a href="${href(v,s.id)}" target="_blank">${esc(s.t)}</a></li>`).join('')+'</ul>':''}</div>`).join('');
  const nt=Math.min(v.ch.length,16),th=Math.max(26,Math.min(64,(700-20)/nt-4));
  const tabs=v.ch.slice(0,16).map((c,i)=>{const lab=(c.t.match(/^(Annexe\s+)?([0-9A-Z]+)[.\s]/)||[])[2]||c.t.slice(0,3);return `<a href="#o-${c.id}" data-j="o-${c.id}" style="--ty:${18+i*(th+4)}px;--th:${th}px;--tc:${tabColors[i%12]}" title="${esc(c.t)}">${esc(lab)}</a>`}).join('');
  veil.innerHTML=`<div class="open" style="${vars(v)}"><button class="close" aria-label="${t('close')}">×</button><div class="rings"><i></i><i></i><i></i></div>
  <div class="fcover"><div class="plate"><div class="eng">STORM ENGINE</div><div class="band"></div><div class="vn">${t('volume').toUpperCase()} ${v.n}</div><h3>${esc(vt(v))}</h3><p>${esc(vl(v))}</p></div>
  <dl><dt>${t('edition')}</dt><dd>${D.edition}</dd><dt>${t('effective')}</dt><dd>${st()}</dd><dt>${t('chapters')}</dt><dd>${v.ch.length}</dd><dt>Pages</dt><dd>${v.pages} ${t('approx')}</dd></dl>
  <a class="go" href="${v.file}" target="_blank">${t('open')} ${v.n} →</a></div>
  <div class="pages"><div class="sheet"><div class="hdr"><span>STORM ENGINE · Vol ${v.n}</span><span>${t('toc')} · ${st()}</span></div>${chs}</div><div class="tabs">${tabs}</div></div></div>`;
  veil.classList.add('on');
  veil.querySelector('.close').onclick=closeVol;
  veil.querySelectorAll('.tabs a').forEach(a=>a.onclick=e=>{e.preventDefault();document.getElementById(a.dataset.j).scrollIntoView({behavior:'smooth',block:'start'})});
  veil.querySelector('.go').focus();
}
function closeVol(){veil.classList.remove('on');veil.innerHTML=''}
veil.onclick=e=>{if(e.target===veil)closeVol()};
document.querySelectorAll('.lang button').forEach(b=>b.onclick=()=>{L=b.dataset.l;try{localStorage.setItem('storm-help-lang',L)}catch(e){}closeVol();render()});
const fold=s=>s.normalize('NFKD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
let sel=-1;
function hl(s,terms){let o=esc(s);terms.forEach(w=>{if(w.length<2)return;const re=new RegExp('('+w.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+')','ig');o=o.replace(re,'<mark>$1</mark>')});return o}
function search(){
  const raw=q.value.trim();sel=-1;
  if(raw.length<2){res.classList.remove('on');return}
  const terms=fold(raw).split(/\s+/).filter(Boolean);
  const hits=[];
  for(const e of IX[L]){let s=0,ok=true;const ft=fold(e.t);for(const w of terms){if(!e.k.includes(w)){ok=false;break}s+=ft.includes(w)?10:1;if(ft.startsWith(w))s+=4}if(ok)hits.push([s,e])}
  hits.sort((a,b)=>b[0]-a[0]);
  res.innerHTML=hits.length?hits.slice(0,14).map(([,e])=>{const v=V(e.v);return `<a href="${href(v,e.id)}" target="_blank"><span class="tag" style="background:${v.base}">VOL ${e.v}</span><span><div class="rt">${hl(e.t,raw.split(/\s+/))}</div><div class="rc">${esc(e.c)}</div><div class="rx">${hl(e.x,raw.split(/\s+/))}…</div></span></a>`}).join(''):`<div class="none">${t('none')}</div>`;
  res.classList.add('on');
}
q.addEventListener('input',search);
q.addEventListener('keydown',e=>{const items=[...res.querySelectorAll('a')];if(!items.length)return;
  if(e.key==='ArrowDown'||e.key==='ArrowUp'){e.preventDefault();sel=(sel+(e.key==='ArrowDown'?1:-1)+items.length)%items.length;items.forEach((a,i)=>a.classList.toggle('sel',i===sel));items[sel].scrollIntoView({block:'nearest'})}
  if(e.key==='Enter'&&sel>=0){e.preventDefault();window.open(items[sel].href,'_blank')}});
document.addEventListener('click',e=>{if(!e.target.closest('.search'))res.classList.remove('on')});
document.addEventListener('keydown',e=>{
  if(e.key==='Escape'){if(veil.classList.contains('on'))closeVol();else res.classList.remove('on')}
  if(e.key==='/'&&document.activeElement!==q){e.preventDefault();q.focus()}
});
render();
</script>
</body></html>
"""

if __name__ == "__main__":
    main()
