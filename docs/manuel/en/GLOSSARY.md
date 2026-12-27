# Translation glossary — STORM user manual (French → English)

Rules for every translator of the manual. Consistency across the four volumes matters more than elegance.

## General
- British English spelling (colour, behaviour, defence, manoeuvre, metre), technical-manual register, second person ("you").
- **Interface labels**: always use the exact English label of the application, from `data/i18n/en.toml` (search the French label in `data/i18n/fr.toml`, take the same key in `en.toml`). Put interface labels in **bold** or between « » as the French text does, but use English quotation marks “ ”.
- Keep every Markdown structure identical: headings and their numbers, tables, lists, code blocks, links, image lines, and the blocks `:::fiche Title`, `:::conseil`, `:::attention`, `:::` (the keywords `fiche`, `conseil`, `attention` stay as they are; only the card title after `:::fiche` is translated).
- Code blocks (TOML, keys, file names, `dbs:` keys, messages of the loader in English) are **not** translated, except French comments inside them (`# …`), which are translated.
- Anchors: headings are translated; cross-references written as text (“voir volume 2, § 2.3”) become “see volume 2, § 2.3”. Do not add HTML anchors.
- Units: keep the numbers and units as written (SI, knots, nautical miles, feet where the French text has them). Decimal comma → decimal point; thousands separator space → comma (12 500 → 12,500).
- Times: “Zulu” stays; “h” durations: 3 h → 3 h.
- Names of scenarios: use the English name given in `data/scenarios/*.toml` (`name_en` or the English entry) when one exists.

## Card labels (vol 2, vol 3)
| French | English |
|---|---|
| Déclenchement | Trigger |
| Ce que fait l'unité | What the unit does |
| Ce que fait l'IA | What the AI does |
| Ce que fait le moteur | What the engine does |
| Ce que fait le navire | What the ship does |
| Ce que fait le moteur et l'équipage | What the engine and crew do |
| Réglage | Setting |
| Valeurs | Values |
| Limites | Limits |
| IA | AI |
| Journal | Log |
| Voir aussi | See also |
| Rôle | Role |
| Clés obligatoires | Required keys |
| Clés facultatives | Optional keys |
| Défauts | Defaults |
| Contrôles | Checks |
| Situation / Votre camp / Vos objectifs / Camp bleu / Camp rouge | Situation / Your side / Your objectives / Blue side / Red side |
| Début / Fin prévue / Fonctions / À découvrir / Sa faiblesse | Start / Planned end / Features / To discover / Its weakness |

## Value classes
| French | English |
|---|---|
| hypothèse STORM | STORM assumption |
| estimation | estimate |
| donnée de la base | database value |

## Common terms
| French | English |
|---|---|
| simulation (never “jeu”, “partie”) | simulation |
| camp | side |
| unité, formation, groupe | unit, formation, group |
| fiche d'unité | unit card |
| ordre de bataille | order of battle |
| règles d'engagement (ROE) | rules of engagement (ROE) |
| état d'armes (libre, restreint, tenu) | weapons state (use en.toml labels) |
| patrouille aérienne de combat | combat air patrol (CAP) |
| relève | relief |
| ravitaillement en vol | air-to-air refuelling |
| ravitailleur | tanker |
| plan de vol | flight plan |
| point de route | waypoint |
| contact, classification, identification | contact, classification, identification |
| émissions, contrôle des émissions | emissions, emission control (EMCON) |
| brouillage, leurrage | jamming, spoofing |
| délai d'ordres | order delay |
| guerre électronique | electronic warfare |
| chenal (de mines), champ de mines | (mine) channel, minefield |
| chasse aux mines, dragage | mine hunting, minesweeping |
| immersion | depth / diving (submarine) |
| couche (thermocline) | layer |
| débriefing | debriefing |
| arrêt automatique | automatic stop |
| compression du temps | time compression |
| mode Ares | Ares mode |
| commandant (de l'IA) | (AI) commander |
| carte de situation | situation picture |
| doctrine | doctrine |
| journal des décisions | decision log |
| éditeur de scénario | scenario editor |
| chargeur (du fichier) | loader |
| déclencheur, effet | trigger, effect |
| objectif (tenir, interdire, détruire, protéger) | objective (hold, deny, destroy, protect — use en.toml) |
| Conseil / Attention (blocks) | rendered automatically as Tip / Caution |
| objectif neutraliser | neutralise objective |
| onglets de la fiche : Situation, Commandes, Tactique, Matériel | card tabs: Situation, Controls, Tactic, Platform |
| bandeau d'état (de la fiche) | status band |
| Missions et objectifs (fenêtre), aéronefs disponibles, paquet | Missions and objectives (window), available aircraft, package |
| Nouvelle frappe (bouton) | Re-attack (button) |
| tir à distance de sécurité, ligne de largage, distance de largage, durée de vol des munitions | stand-off release, release line, release distance, munition flight time |
| brouillage d'accompagnement | escort jamming |
| ordre d'escorte, escorter | escort order, escort |
| alerte au sol | ground alert |
| réservoir largable | drop tank |
| raid (contact de plusieurs avions) | raid |
| position estimée (contact sur relèvement) | estimated position |
| pile (d'unités sur la carte) | stack |
| vitesses types (Attente, Croisière, Militaire, Max…) | typical speeds (Loiter, Cruise, Military, Max…) |
| règle forfaitaire (missiles air-air) | flat rule |
| tutoriel, fiche illustrée | tutorial, illustrated guide |
| défense de zone (radar de 80 km et plus) | area air defence |
| réserve de feu (fiche d'unité, `[[fire_reserve]]`) | fire reserve |
| tolérance (objectif interdire, clé `allowed`) | tolerance |
| avancement (d'un objectif, en chiffres) | progress |
| perdu de vue (munition ennemie) | lost from sight |
| Regrouper les répétitions | Fold repeats |
| Redessiner sur la carte (zone de mission) / Redessiner la zone (objectif) | Redraw on map / Redraw the zone |
| heure aléatoire (`jitter_min`) | random time |
| économie des munitions (`[[ammo_economy]]`), missile coûteux, cible bon marché, menace proche | ammunition economy, expensive missile, cheap target, close threat |
| drone leurre (catégorie `decoy-drone`) | decoy drone |
| munition lente sans retour | slow one-way munition |
| aire de jeu (seuil infrarouge) | game area |
| règles de jeu aériennes : batteries connues par leur radar (`radar_battery`), plan de vol d'abord (`plan_first`) | air game rules: batteries known by their radar, flight plan first |
| fenêtre Sons ; profils Sobre, Standard, Complet, Personnalisé ; niveaux Critique, Nécessaire, Souhaité | Sounds window; profiles Sober, Standard, Full, Custom; levels Critical, Necessary, Wished |
| Sons d'origine, Relire les fichiers, Ouvrir le dossier | Original sounds, Read the files again, Open the folder |
| installations (briefing) | facilities |
