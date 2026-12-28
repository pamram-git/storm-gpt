# Annexe A. Référence alphabétique des clés

Cette annexe liste toutes les clés que le chargeur accepte dans un fichier de scénario : 348 lignes, une par clé et par table (les tables qui ont les mêmes clés partagent une ligne), alias compris, réparties en tables et sous-tables. Une clé absente de cette liste est refusée au chargement (4.3.1).

## A.1 Comment lire cette annexe

Les clés sont rangées par ordre alphabétique ; une même clé qui existe dans plusieurs tables (`name`, `side`, `lat`…) a une ligne par table.

- **Table** : la table où la clé s'écrit, entre crochets simples pour une table unique, doubles pour un tableau de tables. Les listes de `{ weapon, count }` (stocks, emports, chargements) figurent comme des tableaux : `[[base.stock]]`, `[[unit.stores]]`, `[[unit.stock]]`, `[[mission.load]]`.
- **Type** : chaîne, entier, nombre (entier ou décimal), booléen, liste, couple [lat, lon], table.
- **Unité** : l'unité dans le fichier, puis, après la flèche, l'unité SI où le chargeur la convertit pour le moteur (° → rad : degrés convertis en radians ; kt → m/s ; km → m ; min → s ; h → s ; % → fraction). Une seule unité signifie qu'elle est déjà celle du moteur (m, °C, mm/h, fraction).
- **Défaut** : la valeur prise quand la clé manque ; « obligatoire » si le chargeur refuse son absence ; « — » si l'absence signifie simplement que le réglage n'est pas fait.
- **§** : la section du volume qui décrit la clé.

## A.2 Les tables

| Table | Forme | § | | Table | Forme | § |
|---|---|---|---|---|---|---|
| `[scenario]` | unique, obligatoire | 4.4 | | `[[mission]]` | tableau | 6.2 |
| `[end]` | unique | 10.4 | | `[mission.zone]`, `[mission.fallback]` | sous-table | 6.2.3 |
| `[weather]` | unique | 11.1.1 | | `[[mission.load]]` | sous-tableau | 6.5 |
| `[[weather.zone]]` | sous-tableau | 11.1.2 | | `[[mission.waypoints]]` | sous-tableau | 6.4 |
| `[[weather.front]]` | sous-tableau | 11.1.3 | | `[[coord_group]]` | tableau | 6.7.2 |
| `[[weather.zone.step]]`, `[[weather.front.step]]` | sous-tableau | 11.1.4 | | `[[planned_target]]` | tableau | 5.9 |
| `[[base]]`, `[[base.stock]]` | tableau | 5.5 | | `[[minefield]]` | tableau | 7.5 |
| `[[route]]` | tableau | 5.6 | | `[[mine_channel]]` | tableau | 7.6 |
| `[[unit]]` | tableau | 5.2 | | `[space]` | unique | 11.2 |
| `[[unit.stores]]`, `[[unit.stock]]` | sous-tableau | 5.2.6, 5.2.7 | | `[[space.side]]` | sous-tableau | 11.2.1 |
| `[[formation]]` | tableau | 5.3 | | `[[space.gnss_zone]]`, `[[space.satcom_zone]]` | sous-tableau | 11.3 |
| `[[battery]]` | tableau | 5.7 | | `[geopolitics]` | unique | 11.4 |
| `[[command]]` | tableau | 5.8 | | `[[geopolitics.side]]` | sous-tableau | 11.4.2 |
| `[[ai]]`, `[[ai.intel]]` | tableau | 8.1, 8.2 | | `[[geopolitics.event]]` | sous-tableau | 9.1 |
| `[[objective]]` | tableau | 10.2 | | `[[weapon_doctrine]]`, `[[air_tactics]]` | tableau | 7.1, 7.2 |
| `[[event]]`, `[[event.condition]]` | tableau | 9.5 | | `[event.trigger]`, `[event.message]`, `[event.roe]` | sous-table | 9.5 |
| `[[roe_zone]]` | tableau | 7.7 | | `[[fire_reserve]]`, `[[ammo_economy]]` | tableau | 7.8, 7.9 |
| `[briefing]`, `[briefing.blue]`, `[briefing.red]` | unique | 4.4.1 | | | | |
| `[objective.zone]` | sous-table | 6.2.3 | | `[[air_logistics]]`, `[[sub_reflex]]` | tableau | 7.3, 7.4 |

## A.3 Les clés de A à Z

### A

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `aar` | `[[air_logistics]]` | booléen | — | `true` | ravitaillement en vol | 7.3 |
| `above` | `[[geopolitics.event]]` | nombre 0–100 | points | — | seuil haut | 9.1 |
| `activate` | `[[event]]` | liste de noms | — | — | action : missions activées | 9.5.2 |
| `add` | `[[geopolitics.side]]` | liste de codes ISO | — | — | pays ajoutés au territoire | 11.4.2 |
| `add` | `[[space.side]]` | liste de clés | `dbs:satellite:` | — | systèmes donnés au camp | 11.2.1 |
| `after` | `[[mission]]` | chaîne | — | — | mission attendue | 6.2 |
| `after_delay_min` | `[[mission]]` | nombre | min → s | 0 | délai après la condition | 6.2 |
| `after_min` | `[event.trigger]`, `[[event.condition]]` | nombre | min → s | — | `time` : minutes après le début | 9.5.1 |
| `after_on` | `[[mission]]` | chaîne | — | `done` | condition : `done`, `failed`, `ended` | 6.2 |
| `ahead_km` | `[[weather.front]]` | nombre | km → m | selon le type | bande devant la ligne | 11.1.3 |
| `airdrop_at` | `[[unit]]` | [lat, lon] | ° → rad | — | aéronef porteur : largage de ses unités au passage du point | 5.2.9 |
| `alert` (alias `alerte`) | `[[unit]]` | booléen | — | `false` | aéronef basé en alerte au sol : décolle dès qu'il reçoit un ordre | 5.2.3 |
| `allowed` | `[[objective]]` | entier ≥ 0 | unités | 0 | « interdire » : tolérance, unités ennemies admises dans la zone | 10.2 |
| `alt` | `[[mission]]` | nombre | m | 6 000 | altitude des missions aériennes (aussi `alt_m`, pas les deux) | 6.2 |
| `alt_m` | `[[mission]]` | nombre | m | 6 000 | altitude des missions aériennes : alias de `alt`, qu'on écrit de préférence `alt` | 6.2 |
| `alt_m` | `[[formation]]` | nombre | m | 6 000 | escadron en vol : altitude | 5.3 |
| `alt_m` | `[[mission.waypoints]]` | nombre | m | altitude de la mission | altitude de la branche | 6.4 |
| `alt_m` | `[[unit]]` | nombre | m | 6 000 | altitude de vol | 5.2 |
| `area` | `[geopolitics]` | [ouest, sud, est, nord] | ° → rad | cadre des unités élargi | cadre des territoires (forme ancienne ; préférer `bounds`) | 11.4 |
| `area` | `[space]` | [lat, lon] | ° → rad | centre des unités | point de référence des passages | 11.2 |
| `at` | `[end]` | chaîne UTC | `AAAA-MM-JJTHH:MM:SSZ` | — | heure de fin | 10.4 |
| `at` | `[event.trigger]`, `[[event.condition]]` | chaîne UTC | `AAAA-MM-JJTHH:MM:SSZ` | — | `time` : heure | 9.5.1 |
| `at_h` | `[[geopolitics.event]]` | nombre | h → s | — | déclencheur : heure | 9.1 |
| `at_min` | `[[weather.front.step]]` | nombre | min → s | obligatoire | heure de l'étape après le début | 11.1.4 |
| `at_min` | `[[weather.zone.step]]` | nombre | min → s | obligatoire | heure de l'étape après le début | 11.1.4 |
| `attrition_domains` | `[end]` | liste | — | toutes les unités | milieux comptés pour les pertes | 10.4 |
| `attrition_pct` | `[end]` | nombre | % → fraction | — | fin sur pertes | 10.4 |
| `auto_loadout` | `[[mission]]` | booléen | — | réglage du camp | configuration automatique | 6.2 |
| `axis` | `[[mission]]` | deux points [lat, lon] | ° → rad | — | soutien électronique : axe de l'hippodrome, à la place de `zone` (10 km au moins) | 6.3.4 |

### B

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `base` | `[[formation]]` | chaîne | — | — | escadron : base où il attend | 5.3 |
| `base` | `[[unit]]` | chaîne | — | — | base de rattachement d'un aéronef | 5.2 |
| `behind_km` | `[[weather.front]]` | nombre | km → m | selon le type | bande derrière la ligne | 11.1.3 |
| `below` | `[[geopolitics.event]]` | nombre 0–100 | points | — | seuil bas | 9.1 |
| `bounds` | `[geopolitics]` | table `{ south, west, north, east }` | ° → rad | cadre des unités élargi | cadre des territoires, côtés nommés (pas avec `area`) | 11.4 |

### C

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `cancel` | `[[event]]` | liste de noms | — | — | action : missions annulées | 9.5.2 |
| `cancel_with` | `[[mission]]` | chaîne | — | — | annulation liée | 6.2 |
| `cell_km` | `[[weather.front]]` | nombre | km → m | 25 | taille des cellules d'averses | 11.1.3 |
| `cell_km` | `[[weather.zone]]` | nombre | km → m | 25 | taille des cellules d'averses | 11.1.2 |
| `center` | `[[space.gnss_zone]]` | [lat, lon] | ° → rad | obligatoire | centre | 11.3.1 |
| `center` | `[[space.satcom_zone]]` | [lat, lon] | ° → rad | obligatoire | centre | 11.3.2 |
| `change` | `[[geopolitics.event]]` | table de jauges | points | — | effet : variation des jauges | 9.1 |
| `channel` | `[[mission]]` | liste de [lat, lon] | ° → rad | — | déminage : ligne médiane du chenal (2 points au moins), à la place de `zone` | 6.6.2 |
| `channel_width_m` | `[[mission]]` | nombre | m | obligatoire avec `channel` | déminage : largeur du chenal (100 à 20 000) | 6.6.2 |
| `cloud_base_m` | `[weather]` | nombre | m | 3 000 | base des nuages | 11.1.1 |
| `cloud_base_m` | `[[weather.front.step]]` | nombre | m | étape précédente | base des nuages | 11.1.4 |
| `cloud_base_m` | `[[weather.zone.step]]` | nombre | m | étape précédente | base des nuages | 11.1.4 |
| `cloud_cover` | `[weather]` | nombre | fraction 0–1 | 0 | part du ciel couverte | 11.1.1 |
| `cloud_cover` | `[[weather.front.step]]` | nombre | fraction 0–1 | étape précédente | part du ciel couverte | 11.1.4 |
| `cloud_cover` | `[[weather.zone.step]]` | nombre | fraction 0–1 | étape précédente | part du ciel couverte | 11.1.4 |
| `cloud_top_m` | `[weather]` | nombre | m | 3 000 | sommet des nuages | 11.1.1 |
| `cloud_top_m` | `[[weather.front.step]]` | nombre | m | étape précédente | sommet des nuages | 11.1.4 |
| `cloud_top_m` | `[[weather.zone.step]]` | nombre | m | étape précédente | sommet des nuages | 11.1.4 |
| `cohesion` | `[[geopolitics.side]]` | nombre 0–100 | points | 70 | cohésion au départ | 11.4.2 |
| `condition` | `[[event]]` | tableau | — | aucune | conditions supplémentaires (`[[event.condition]]`) | 9.5.1 |
| `continuous` | `[[mission]]` | booléen | — | réglage du camp | patrouille continue | 6.2 |
| `coord` | `[[mission]]` | chaîne | — | — | groupe de coordination | 6.2 |
| `count` | `[[ai.intel]]` | entier | — | 1 | unités estimées | 8.2 |
| `count` | `[[base.stock]]` | entier | — | obligatoire | nombre | 5.5 |
| `count` | `[event.trigger]`, `[[event.condition]]` | entier | — | toutes (`units_lost`), 1 (autres) | nombre d'unités perdues ou présentes | 9.5.1 |
| `count` | `[[minefield]]` | entier | — | obligatoire | nombre de mines | 7.5 |
| `count` | `[[mission]]` | entier | — | obligatoire (minage) | minage : nombre de mines (1 à 10 000 ; aussi `mines`) | 6.6.1 |
| `count` | `[[mission.load]]` | entier | — | obligatoire | nombre | 6.5 |
| `count` | `[[unit]]` | entier | — | 1 | nombre d'unités identiques | 5.2 |
| `count` | `[[unit.stock]]` | entier | — | obligatoire | nombre | 5.2.7 |
| `count` | `[[unit.stores]]` | entier | — | obligatoire | nombre | 5.2.6 |
| `cp` | `[[battery]]` | chaîne | — | — | poste de conduite de tir (nom d'unité) | 5.7 |
| `crank` | `[[air_tactics]]` | booléen | — | `true` | tir puis dégagement | 7.2 |
| `cyber` | `[geopolitics]` | table de camps | équipes 0–10 | 2 par camp | équipes cyber | 11.4 |

### D

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `delay_h` | `[geopolitics]` | nombre | h → s | 2 | délai politique | 11.4 |
| `delay_min` | `[[formation]]` | nombre | min → s | 0 | délai avant le départ vers `goto` | 5.3 |
| `delay_min` | `[[mission]]` | nombre | min → s | 0 | délai avant l'affectation des unités | 6.2 |
| `delay_min` | `[[unit]]` | nombre | min → s | 0 | délai avant les ordres de départ | 5.2 |
| `delays` | `[[command]]` | chaîne | — | `none` | délais d'ordres : `none`, `simplified`, `realistic` | 5.8 |
| `depth` | `[[sub_reflex]]` | booléen | — | obligatoire | réflexe d'immersion actif ou non | 7.4 |
| `depth_m` | `[[mission]]` | nombre | m | 2 000 | couverture : profondeur surveillée de part et d'autre de la ligne (0 à 20 000) | 6.2 |
| `depth_m` | `[[unit]]` | nombre | m | 50 | immersion d'un sous-marin | 5.2 |
| `description` | `[scenario]` | chaîne | — | vide | situation affichée à l'accueil et au briefing | 4.4 |
| `destination` | `[[mission]]` | point `{ lat, lon }` | ° → rad | obligatoire (convoi) | convoi : destination | 6.6.3 |
| `difficulty` | `[[ai]]` | chaîne | — | `veteran` | `recrue`, `veteran`, `expert` | 8.1 |
| `disembark_at` | `[[unit]]` | [lat, lon] | ° → rad | — | porteur : dépose de ses unités en ce point de sa route | 5.2.9 |
| `doctrine` | `[[ai]]` | chaîne | — | obligatoire | `otan` ou `russie` | 8.1 |
| `domain` | `[[ai.intel]]` | chaîne | — | obligatoire | `air`, `surface`, `sous-marin`, `terre` | 8.2 |
| `domain` | `[[weapon_doctrine]]` | chaîne | — | obligatoire | `air`, `surface`, `land` (`terre`, `sol`), `subsurface` (`sous-marin`) | 7.1 |
| `domains` | `[event.trigger]`, `[[event.condition]]` | liste | — | tous les milieux | `side_losses`, `zone_entered` : milieux comptés | 9.5.1 |
| `domains` | `[[mission]]` | liste | — | surface et terre | frappe : milieux visés | 6.2 |
| `domains` | `[[objective]]` | liste | — | tous les milieux | « interdire » : milieux | 10.2 |
| `domains` | `[[ai]]` | liste de noms | — | tous | domaines confiés à l'IA : `air`, `mer`, `terre` | 8.1 |
| `drift_kt` | `[[weather.front]]` | nombre | kt → m/s | — | vitesse de déplacement (avec `drift_to`) | 11.1.3 |
| `drift_kt` | `[[weather.zone]]` | nombre | kt → m/s | — | vitesse de déplacement (avec `drift_to`) | 11.1.2 |
| `drift_to` | `[[weather.front]]` | nombre | ° → rad | — | direction de déplacement (avec `drift_kt`) | 11.1.3 |
| `drift_to` | `[[weather.zone]]` | nombre | ° → rad | — | direction de déplacement (avec `drift_kt`) | 11.1.2 |

### E

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `edge_km` | `[[weather.front]]` | nombre | km → m | 40 | bord progressif | 11.1.3 |
| `edge_km` | `[[weather.zone]]` | nombre | km → m | 0 | bord progressif | 11.1.2 |
| `elevation_m` | `[[base]]` | nombre | m | 0 | altitude du terrain | 5.5 |
| `embarked_in` | `[[unit]]` | chaîne | — | — | porteur à bord duquel l'unité commence (nom d'une unité du même camp) | 5.2.9 |
| `emcon` | `[[air_tactics]]` | booléen | — | `true` | silence par menace | 7.2 |
| `emcon` | `[[formation]]` | chaîne | — | — | émissions des véhicules | 5.3 |
| `emcon` | `[[unit]]` | chaîne | — | selon le type | émissions : `silence`, `navigation`, `radars`, `actif` | 5.2 |
| `en` | `[event.message]` | chaîne | — | texte `fr` | message en anglais | 9.5 |
| `en` | `[briefing.blue]`, `[briefing.red]` | chaîne | — | vide | briefing du camp en anglais | 4.4.1 |
| `enabled` | `[geopolitics]` | booléen | — | — | `false` : géopolitique désactivée | 11.4 |
| `enabled` | `[space]` | booléen | — | selon les Options | `false` : pas d'espace | 11.2 |
| `end` | `[[event]]` | chaîne | — | — | action : fin (`blue`, `red`, `draw`) | 9.5.2 |
| `end` | `[[geopolitics.event]]` | chaîne | — | — | effet : fin (`blue`, `red`, `draw`) | 9.1 |
| `end_min` | `[[mission]]` | nombre | min → s | — | soutien électronique : fin de la mission, après le début | 6.3.4 |
| `error_km` | `[[ai.intel]]` | nombre | km → m | 10 | incertitude | 8.2 |
| `escort_jam` (alias `brouillage`) | `[[mission]]` | booléen | — | `false` | escorte : brouillage d'accompagnement de ses avions (volume 2, 2.4.6) | 6.3.2 |
| `escorts` | `[[mission]]` | liste de noms | — | navires armés sans cargaison | convoi : escorteurs, à citer aussi dans `units` | 6.6.3 |
| `event` | `[geopolitics]` | tableau | — | — | événements (9.1) | 11.4 |

### F

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `fallback` | `[[mission]]` | zone | — | — | freinage, couverture : zone de repli | 6.2 |
| `flight_size` | `[[mission]]` | entier 0–255 | avions | 0 | taille des patrouilles | 6.2 |
| `formation` | `[[formation]]` | chaîne | clé `dbs:formation:` | obligatoire | formation de la base | 5.3 |
| `fr` | `[event.message]` | chaîne | — | texte `en` | message en français | 9.5 |
| `fr` | `[briefing.blue]`, `[briefing.red]` | chaîne | — | vide | briefing du camp en français | 4.4.1 |
| `from` | `[[mission]]` | chaîne | — | — | ravitaillement : base de départ | 6.2 |
| `front` | `[weather]` | tableau | — | — | fronts météo (11.1.3) | 11.1.1 |
| `fuel_kg` | `[[mission]]` | nombre | kg | — | ravitaillement : carburant chargé par rotation, pris sur le stock de carburant de la base de départ | 6.5 |
| `fuel_kg` | `[[base]]` | nombre | kg | aucun | stock de carburant de la base ; sans lui, chargements par défaut si la base a un stock de munitions, ravitaillement gratuit sinon | 5.5 |

### G

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `gauge` | `[[geopolitics.event]]` | chaîne | — | — | déclencheur : `legitimite`, `opinion`, `cohesion` | 9.1 |
| `gnss_kaliningrad` | `[space]` | booléen | — | `false` | brouillage de fond de Kaliningrad | 11.2 |
| `gnss_zone` | `[space]` | tableau | — | — | zones de brouillage GNSS | 11.2 |
| `goto` | `[[formation]]` | [lat, lon] | ° → rad | — | destination de la formation | 5.3 |
| `goto` | `[[unit]]` | [lat, lon] | ° → rad | — | destination | 5.2 |

### H

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `heading` | `[[formation]]` | nombre | ° → rad | 0 | direction que regarde la formation | 5.3 |
| `heading` | `[[unit]]` | nombre | ° → rad | destination, sinon nord | orientation au départ | 5.2 |
| `hours` | `[end]` | nombre | h → s | — | durée | 10.4 |

### I

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `intel` | `[[ai]]` | tableau | — | aucun | renseignement initial (8.2) | 8.1 |

### J

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `join` | `[[geopolitics.event]]` | chaîne | code ISO | — | effet : pays rallié | 9.1 |
| `jitter_min` | `[event.trigger]`, `[[event.condition]]` | nombre ≥ 0 | min → s | 0 | `time` : décalage tiré au sort entre −N et +N minutes, selon la graine | 9.5.1 |

### K

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `kind` | `[[mission]]` | chaîne | — | obligatoire | type de mission (6.2.1) | 6.2 |
| `kind` | `[[mission.waypoints]]` | chaîne | — | `transit` | `transit`, `ip`, `station`, `egress` | 6.4 |
| `kind` | `[[objective]]` | chaîne | — | obligatoire | `tenir`, `prendre`, `interdire`, `detruire`, `neutraliser`, `proteger`, `durer` | 10.2 |
| `kind` | `[[weather.front]]` | chaîne | — | obligatoire | `cold`, `warm`, `occluded`, `stationary` | 11.1.3 |
| `known_by` | `[[mine_channel]]` | liste de camps | — | aucun | autres camps qui le connaissent | 7.6 |

### L

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `lat` | `[[ai.intel]]` | nombre | ° → rad | obligatoire | latitude estimée | 8.2 |
| `lat` | `[[base]]` | nombre | ° → rad | obligatoire | latitude | 5.5 |
| `lat` | `[[formation]]` | nombre | ° → rad | obligatoire | latitude de la tête | 5.3 |
| `lat` | `[[minefield]]` | nombre | ° → rad | obligatoire | latitude du centre | 7.5 |
| `lat` | `[mission.fallback]` | nombre | ° → rad | 0 | latitude du centre, zone de repli (seul le centre compte) | 6.6 |
| `lat` | `[[mission.waypoints]]` | nombre | ° → rad | obligatoire | latitude du point | 6.4 |
| `lat` | `[mission.zone]` | nombre | ° → rad | 0 | latitude du centre, zone de la mission | 6.2.3 |
| `lat` | `[objective.zone]` | nombre | ° → rad | 0 | latitude du centre, zone de l'objectif | 6.2.3 |
| `lat` | `[[unit]]` | nombre | ° → rad | — | latitude de départ | 5.2 |
| `lead` | `[[mission]]` | chaîne | — | — | escorte : mission escortée (écrite avant) | 6.2 |
| `legitimacy` | `[[geopolitics.side]]` | nombre 0–100 | points | 60 | légitimité au départ | 11.4.2 |
| `legitimacy_min` | `[geopolitics]` | nombre 0–100 | points | 40 | seuil de légitimité | 11.4 |
| `level` | `[event.roe]` | chaîne | — | obligatoire | `libres`, `restreintes`, `tenues` | 9.5 |
| `level` | `[[geopolitics.side]]` | entier ou chaîne | niveau 1–4 | `crise` | niveau autorisé au départ | 11.4.2 |
| `level_at_least` | `[[geopolitics.event]]` | entier ou chaîne | niveau 1–4 | — | déclencheur : niveau autorisé | 9.1 |
| `line` | `[[mission]]` | deux points [lat, lon] | ° → rad | obligatoire (couverture) | couverture : ligne tenue (0,2 à 100 km) | 6.2 |
| `line` | `[[weather.front]]` | liste de [lat, lon] | ° | obligatoire | ligne du front, 2 points au moins | 11.1.3 |
| `load` | `[[mission]]` | liste de `{ weapon, count }` | — | — | ravitaillement : chargement par rotation | 6.2 |
| `loadout` | `[[air_logistics]]` | booléen | — | `true` | configuration automatique | 7.3 |
| `loadout` | `[[mission]]` | chaîne | — | — | configuration publiée imposée | 6.2 |
| `loadout` | `[[unit]]` | chaîne | — | — | configuration publiée (clé ou partie du nom) | 5.2 |
| `lon` | `[[ai.intel]]` | nombre | ° → rad | obligatoire | longitude estimée | 8.2 |
| `lon` | `[[base]]` | nombre | ° → rad | obligatoire | longitude | 5.5 |
| `lon` | `[[formation]]` | nombre | ° → rad | obligatoire | longitude de la tête | 5.3 |
| `lon` | `[[minefield]]` | nombre | ° → rad | obligatoire | longitude du centre | 7.5 |
| `lon` | `[mission.fallback]` | nombre | ° → rad | 0 | longitude du centre | 6.6 |
| `lon` | `[[mission.waypoints]]` | nombre | ° → rad | obligatoire | longitude du point | 6.4 |
| `lon` | `[mission.zone]` | nombre | ° → rad | 0 | longitude du centre | 6.2.3 |
| `lon` | `[objective.zone]` | nombre | ° → rad | 0 | longitude du centre | 6.2.3 |
| `lon` | `[[unit]]` | nombre | ° → rad | — | longitude de départ | 5.2 |
| `loss_pct` | `[[mission]]` | entier | % | 50 | convoi : seuil de pertes (0 à 100) | 6.6.3 |

### M

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `members` | `[[battery]]` | liste de noms | — | obligatoire | lanceurs et radars | 5.7 |
| `message` | `[[event]]` | table `{ en, fr }` | — | — | action : message au joueur | 9.5.2 |
| `message` | `[[geopolitics.event]]` | chaîne | — | — | effet : message au journal | 9.1 |
| `min_launch` | `[[mission]]` | entier 0–255 | avions | 0 | seuil de départ | 6.2 |
| `munition_transit_min` | `[[mission]]` | nombre 0–600 | min → s | 0 | frappe à distance de sécurité : durée de vol des munitions, retranchée de l'heure sur l'objectif | 6.3.2 |
| `moored_depth_m` | `[[minefield]]` | nombre 2–50 | m | mine de fond | mine à orin : profondeur du coffre | 7.5 |

### N

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `name` | `[[base]]` | chaîne | — | obligatoire | nom de la base | 5.5 |
| `name` | `[[battery]]` | chaîne | — | obligatoire | nom de la batterie | 5.7 |
| `name` | `[[coord_group]]` | chaîne | — | obligatoire | nom du groupe | 6.7.2 |
| `name` | `[[event]]` | chaîne | — | obligatoire | nom, unique dans le fichier | 9.5 |
| `name` | `[[formation]]` | chaîne | — | obligatoire | nom ; véhicules « nom 01 … » | 5.3 |
| `name` | `[[geopolitics.event]]` | chaîne | — | obligatoire | nom | 9.1 |
| `name` | `[[mission]]` | chaîne | — | obligatoire | nom | 6.2 |
| `name` | `[[objective]]` | chaîne | — | obligatoire | nom | 10.2 |
| `name` | `[[roe_zone]]` | chaîne | — | — | nom affiché sur la carte et dans la fenêtre « Doctrine et ROE » | 7.7 |
| `name` | `[[route]]` | chaîne | — | obligatoire | nom de l'itinéraire | 5.6 |
| `name` | `[scenario]` | chaîne | — | obligatoire | nom du scénario | 4.4 |
| `name` | `[[space.gnss_zone]]` | chaîne | — | obligatoire | nom | 11.3.1 |
| `name` | `[[space.satcom_zone]]` | chaîne | — | obligatoire | nom | 11.3.2 |
| `name` | `[[unit]]` | chaîne | — | obligatoire | nom (numéroté si `count` > 1) | 5.2 |
| `name` | `[[weather.front]]` | chaîne | — | obligatoire | nom | 11.1.3 |
| `name` | `[[weather.zone]]` | chaîne | — | obligatoire | nom | 11.1.2 |
| `nation` | `[[formation]]` | chaîne | code ISO | — | nation (choix par nom, véhicules) | 5.3 |
| `nation` | `[[unit]]` | chaîne | code ISO | 5.1 | nation de l'unité | 5.2 |
| `nations` | `[[ai]]` | liste de noms | — | toutes | nations alliées commandées par l'IA, par exemple `GB` | 8.1 |
| `notch` | `[[air_tactics]]` | booléen | — | `true` | mise en faisceau | 7.2 |

### O

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `objective` | `[event.trigger]`, `[[event.condition]]` | chaîne | — | — | `objective` : nom de l'objectif | 9.5.1 |
| `objective` | `[[mission]]` | chaîne | — | — | objectif du camp auquel la mission concourt | 6.7.3 |
| `objectives` | `[end]` | chaîne | — | — | fin sur objectifs tranchés : `blue`, `red`, `any`, `both` | 10.4 |
| `on` | `[[ammo_economy]]` | booléen | — | obligatoire | économie des munitions active ou inactive | 7.9 |
| `on_objective` | `[[mission]]` | chaîne | — | `continue` | `continue` ou `stop` une fois l'objectif tranché | 6.7.3 |
| `on_station` | `[[mission]]` | entier | — | — | avions voulus en station à la fois (mission à station), affiché par STORM ; `en_station` accepté | 6.8 |
| `opinion` | `[[geopolitics.side]]` | nombre 0–100 | points | 60 | opinion au départ | 11.4.2 |
| `outcome` | `[event.trigger]`, `[[event.condition]]` | chaîne | — | `decided` | `objective` : `achieved`, `failed` ou `decided` | 9.5.1 |
| `own_risk` | `[[minefield]]` | booléen | — | `false` | danger pour le propre camp | 7.5 |

### P

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `patrol` | `[[unit]]` | chaîne | — | — | itinéraire parcouru en boucle | 5.2 |
| `pct` | `[[fire_reserve]]` | entier 1–100 | % | obligatoire | part gardée de chaque arme, arrondie au-dessus | 7.8 |
| `phase` | `[[objective]]` | entier ≥ 1 | — | 1 | phase | 10.2 |
| `plan_first` | `[[air_tactics]]` | booléen | — | `false` | règle de jeu « plan de vol d'abord » | 7.2 |
| `platform` | `[[unit]]` | chaîne | clé `dbs:` | obligatoire | plateforme | 5.2 |
| `platforms` | `[[objective]]` | liste de clés ou noms | — | toutes | « détruire », « neutraliser » : plateformes visées | 10.2 |
| `points` | `[[mine_channel]]` | liste de [lat, lon] | ° → rad | obligatoire | axe, 2 points au moins | 7.6 |
| `points` | `[[route]]` | liste de [lat, lon] | ° | obligatoire | points, dans l'ordre | 5.6 |
| `polygon` | `[[geopolitics.side]]` | liste de polygones de [lon, lat] | ° → rad | — | zones ajoutées au territoire (forme ancienne ; préférer `territory`) | 11.4.2 |
| `polygon` | `[mission.fallback]` | liste de [lat, lon] | ° | — | polygone (3 points au moins), remplace le cercle | 6.6 |
| `polygon` | `[mission.zone]` | liste de [lat, lon] | ° | — | polygone (3 points au moins), remplace le cercle | 6.2.3 |
| `polygon` | `[objective.zone]` | liste de [lat, lon] | ° | — | polygone (3 points au moins), remplace le cercle | 6.2.3 |
| `polygon` | `[[weather.zone]]` | liste de [lat, lon] | ° | obligatoire | contour, 3 points au moins | 11.1.2 |
| `post` | `[[command]]` | chaîne | — | — | poste de commandement (nom d'unité) | 5.8 |
| `precip` | `[weather]` | chaîne | — | `none` | précipitations : `none`, `rain`, `snow` | 11.1.1 |
| `precip` | `[[weather.front.step]]` | chaîne | — | étape précédente | précipitations : `none`, `rain`, `snow` | 11.1.4 |
| `precip` | `[[weather.zone.step]]` | chaîne | — | étape précédente | précipitations : `none`, `rain`, `snow` | 11.1.4 |
| `precip_mm_h` | `[weather]` | nombre | mm/h | 0 | intensité des précipitations | 11.1.1 |
| `precip_mm_h` | `[[weather.front.step]]` | nombre | mm/h | étape précédente | intensité des précipitations | 11.1.4 |
| `precip_mm_h` | `[[weather.zone.step]]` | nombre | mm/h | étape précédente | intensité des précipitations | 11.1.4 |
| `profile` | `[[ai]]` | chaîne | — | `prudent` | `prudent`, `agressif`, `methodique`, `opportuniste` | 8.1 |
| `profile` | `[[air_tactics]]` | booléen | — | `true` | profil d'attaque | 7.2 |

### Q

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `quiet_hours` | `[end]` | nombre | h → s | — | fin après tant d'heures sans tir | 10.4 |

### R

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `radar_battery` | `[[air_tactics]]` | booléen | — | `false` | règle de jeu « batteries connues par leur radar » | 7.2 |
| `radius_air_km` | `[[space.gnss_zone]]` | nombre | km → m | rayon au sol | rayon contre les aéronefs | 11.3.1 |
| `radius_ground_km` | `[[space.gnss_zone]]` | nombre | km → m | obligatoire | rayon contre le sol | 11.3.1 |
| `radius_km` | `[[minefield]]` | nombre | km → m | obligatoire | rayon (100 m au moins) | 7.5 |
| `radius_km` | `[mission.fallback]` | nombre | km → m | 0 | rayon du cercle | 6.6 |
| `radius_km` | `[mission.zone]` | nombre > 0 | km → m | obligatoire sans polygone | rayon du cercle | 6.2.3 |
| `radius_km` | `[objective.zone]` | nombre > 0 | km → m | obligatoire sans polygone | rayon du cercle | 6.2.3 |
| `radius_km` | `[[space.satcom_zone]]` | nombre | km → m | obligatoire | rayon | 11.3.2 |
| `range_pct` | `[[weapon_doctrine]]` | entier 30–100 | % → fraction | 85 (air), 90 | distance de tir | 7.1 |
| `ratio` | `[[mission]]` | nombre | — | 3 | couverture : contacts terrestres ennemis par unité qui déclenchent le repli (0,5 à 20) | 6.2 |
| `reflexes` | `[[command]]` | booléen | — | `true` | réflexes tactiques du camp | 5.8 |
| `refuel` | `[[mission]]` | booléen | — | réglage du camp | ravitaillement en vol | 6.2 |
| `reinforce` | `[[event]]` | liste de noms | — | — | action : renforts (lignes d'unités, formations ou unités) | 9.5.2 |
| `reinforce` | `[[geopolitics.event]]` | liste de noms | — | — | effet : renforts | 9.1 |
| `relief` | `[[air_logistics]]` | booléen | — | `false` | patrouille continue | 7.3 |
| `relief_pool` | `[[air_logistics]]` | booléen | — | `false` | relève par la base | 7.3 |
| `relief_pool` | `[[mission]]` | booléen | — | réglage du camp | relève par la base | 6.2 |
| `release_distance_km` | `[[mission]]` | nombre | km → m | obligatoire avec `standoff` | frappe à distance de sécurité : rayon de la ligne de largage | 6.3.2 |
| `release_policy` | `[[mission]]` | chaîne | — | `"strict"` | frappe à distance de sécurité : règle de largage, `strict` seulement | 6.3.2 |
| `remove` | `[[geopolitics.side]]` | liste de codes ISO | — | — | pays retirés du territoire | 11.4.2 |
| `remove` | `[[space.side]]` | liste de clés | `dbs:satellite:` | — | systèmes retirés au camp | 11.2.1 |
| `repeat` | `[[mission]]` | booléen | — | `false` | ravitaillement : rotations jusqu'à annulation | 6.2 |
| `replace` | `[[formation]]` | liste de couples de chaînes | noms de la base | — | véhicules remplacés | 5.3 |
| `roe` | `[[event]]` | table `{ side, level }` | — | — | action : règles d'engagement d'un camp | 9.5.2 |
| `roe` | `[[formation]]` | chaîne | — | — | règles d'engagement des véhicules | 5.3 |
| `roe` | `[[roe_zone]]` | chaîne | — | obligatoire | règle dans la zone : `libres`, `restreintes`, `tenues` | 7.7 |
| `roe` | `[space]` | table de camps | — | `interdites` | armes spatiales : `interdites`, `reversibles`, `tout` | 11.2 |
| `roe` | `[[unit]]` | chaîne | — | celles du camp | règles d'engagement : `libres`, `restreintes`, `tenues` | 5.2 |
| `rounds` | `[[weapon_doctrine]]` | entier 1–8 | munitions | 2, 4, 1, 1 selon le milieu | munitions par cible | 7.1 |
| `route` | `[[mission]]` | liste de [lat, lon] | ° → rad | aucun | convoi : points de l'itinéraire | 6.6.3 |
| `route` | `[[unit]]` | chaîne | — | — | itinéraire suivi une fois | 5.2 |

### S

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `satcom_zone` | `[space]` | tableau | — | — | zones de brouillage satellitaire | 11.2 |
| `score_margin` | `[end]` | nombre | points | — | fin sur écart de score | 10.4 |
| `seed` | `[scenario]` | entier | — | 0 | graine des tirages | 4.4 |
| `set_level` | `[[geopolitics.event]]` | entier ou chaîne | niveau 1–4 | — | effet : niveau imposé | 9.1 |
| `ship` | `[[formation]]` | chaîne | — | — | escadron : porte-avions où il attend | 5.3 |
| `ship` | `[[unit]]` | chaîne | — | — | navire porteur d'un aéronef embarqué | 5.2 |
| `ship_count` | `[[minefield]]` | entier 1–10 | navires | 1 | compteur de navires | 7.5 |
| `showers` | `[[weather.front]]` | nombre | 0–1 | 0,6 | caractère d'averses | 11.1.3 |
| `showers` | `[[weather.zone]]` | nombre | 0–1 | 0 | caractère d'averses | 11.1.2 |
| `side` | `[[ai]]` | chaîne | — | obligatoire | camp confié à l'IA | 8.1 |
| `side` | `[[air_logistics]]` | chaîne | — | obligatoire | camp | 7.3 |
| `side` | `[[air_tactics]]` | chaîne | — | obligatoire | camp | 7.2 |
| `side` | `[[ammo_economy]]` | chaîne | — | obligatoire | camp | 7.9 |
| `side` | `[[command]]` | chaîne | — | obligatoire | camp | 5.8 |
| `side` | `[[coord_group]]` | chaîne | — | obligatoire | camp | 6.7.2 |
| `side` | `[event.roe]` | chaîne | — | obligatoire | camp | 9.5 |
| `side` | `[event.trigger]`, `[[event.condition]]` | chaîne | — | — | camp (`side_losses`, `zone_entered`, `objective`) | 9.5.1 |
| `side` | `[[formation]]` | chaîne | — | obligatoire | `blue` (`bleu`) ou `red` (`rouge`) | 5.3 |
| `side` | `[geopolitics]` | tableau | — | — | camps (11.4.2) | 11.4 |
| `side` | `[[geopolitics.event]]` | chaîne | — | — | camp des conditions et effets | 9.1 |
| `side` | `[[geopolitics.side]]` | chaîne | — | obligatoire | camp | 11.4.2 |
| `side` | `[[mine_channel]]` | chaîne | — | obligatoire | camp dont les champs sont traversés | 7.6 |
| `side` | `[[minefield]]` | chaîne | — | obligatoire | camp poseur | 7.5 |
| `side` | `[[mission]]` | chaîne | — | obligatoire | camp | 6.2 |
| `side` | `[[objective]]` | chaîne | — | obligatoire | camp | 10.2 |
| `side` | `[[planned_target]]` | chaîne | — | obligatoire | camp qui connaît les cibles | 5.9 |
| `side` | `[[roe_zone]]` | chaîne | — | obligatoire | camp qui applique la règle | 7.7 |
| `side` | `[space]` | tableau | — | — | satellites ajoutés ou retirés | 11.2 |
| `side` | `[[space.side]]` | chaîne | — | obligatoire | camp | 11.2.1 |
| `side` | `[[sub_reflex]]` | chaîne | — | obligatoire | camp | 7.4 |
| `side` | `[[unit]]` | chaîne | — | obligatoire | `blue` (`bleu`) ou `red` (`rouge`) | 5.2 |
| `side` | `[[weapon_doctrine]]` | chaîne | — | obligatoire | camp | 7.1 |
| `spacing_m` | `[[mission]]` | nombre | m | 150 | minage : espacement des mines (50 à 2 000) | 6.6.1 |
| `speed_kt` | `[[formation]]` | nombre | kt → m/s | 15 m/s vers `goto` | vitesse | 5.3 |
| `speed_kt` | `[[mission]]` | nombre | kt → m/s | 10 (convoi), vitesse de patrouille (soutien électronique) | convoi : vitesse commune (1 à 40) ; soutien électronique : vitesse sur l'hippodrome | 6.3.4, 6.6.3 |
| `speed_kt` | `[[mission.waypoints]]` | nombre | kt → m/s | 250 m/s, ou patrouille | vitesse de la branche | 6.4 |
| `speed_kt` | `[[unit]]` | nombre | kt → m/s | selon le type | vitesse ordonnée | 5.2 |
| `spoof_km` | `[[space.gnss_zone]]` | nombre | km → m | 0 | décalage de leurrage | 11.3.1 |
| `standoff` | `[[mission]]` | booléen | — | `false` | frappe : tir depuis une ligne de largage, sans entrer dans la zone | 6.3.2 |
| `starlink` | `[space]` | booléen | — | `false` | Starlink bleu seulement | 11.2 |
| `start` | `[[mission]]` | point `{ lat, lon }` | ° → rad | obligatoire (convoi) | convoi : point de rassemblement | 6.6.3 |
| `start` | `[scenario]` | chaîne UTC | `AAAA-MM-JJTHH:MM:SSZ` | obligatoire | début de l'horloge simulée | 4.4 |
| `start_min` | `[[mission]]` | nombre | min → s | — | soutien électronique : mise en marche des brouilleurs, après le début | 6.3.4 |
| `step` | `[[weather.front]]` | tableau | — | aucune étape : conditions du théâtre | étapes datées (11.1.4) | 11.1.3 |
| `step` | `[[weather.zone]]` | tableau | — | aucune étape : conditions du théâtre | étapes datées (11.1.4) | 11.1.2 |
| `stock` | `[[base]]` | liste de `{ weapon, count }` | — | aucun | munitions en stock | 5.5 |
| `stock` | `[[unit]]` | liste de `{ weapon, count }` | — | — | magasin d'un porte-avions | 5.2 |
| `stores` | `[[unit]]` | liste de `{ weapon, count }` | — | dotation de la base | emports choisis | 5.2 |
| `supply` | `[[unit]]` | liste de `{ weapon, count }` | — | aucun | munitions d'un navire ravitailleur, remises en mer aux navires lanceurs des mêmes armes | 5.2 |
| `supported` | `[[mission]]` | chaîne | — | obligatoire (soutien) | soutien : mission soutenue (écrite avant, même camp) | 6.2 |
| `sweep` | `[[mission]]` | booléen | — | `false` | déminage : dragage au lieu de la chasse | 6.6.2 |

### T

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `take_units` | `[[mission]]` | booléen | — | `false` | reprendre les unités de la mission attendue | 6.2 |
| `temperature_c` | `[weather]` | nombre | °C | 15 | température de l'air | 11.1.1 |
| `temperature_c` | `[[weather.front.step]]` | nombre | °C | étape précédente | température de l'air | 11.1.4 |
| `temperature_c` | `[[weather.zone.step]]` | nombre | °C | étape précédente | température de l'air | 11.1.4 |
| `template` | `[scenario]` | booléen | — | `false` | modèle de scénario de l'éditeur (dossier `modeles`) : point de départ, non listé parmi les scénarios à jouer | 4.4 |
| `territory` | `[[geopolitics.side]]` | liste de polygones de [lat, lon] | ° → rad | — | zones ajoutées au territoire (forme préférée de `polygon`) | 11.4.2 |
| `to` | `[[mission]]` | chaîne | — | — | ravitaillement : base d'arrivée | 6.2 |
| `tot_min` | `[[coord_group]]` | nombre | min → s | obligatoire | heure sur l'objectif | 6.7.2 |
| `tot_min` | `[[mission]]` | nombre | min → s | — | heure sur l'objectif (frappe, suppression) | 6.2 |
| `trigger` | `[[event]]` | table | — | obligatoire | déclencheur (`[event.trigger]`) | 9.5.1 |
| `type` | `[event.trigger]`, `[[event.condition]]` | chaîne | — | obligatoire | `time`, `units_lost`, `side_losses`, `zone_entered`, `objective` | 9.5.1 |

### U

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `unit` | `[[air_tactics]]` | chaîne | — | tout le camp | aéronef du camp | 7.2 |
| `unit` | `[[ammo_economy]]` | chaîne | — | tout le camp | unité du camp | 7.9 |
| `unit` | `[[sub_reflex]]` | chaîne | — | tout le camp | sous-marin du camp | 7.4 |
| `unit` | `[[weapon_doctrine]]` | chaîne | — | tout le camp | unité du camp | 7.1 |
| `units` | `[event.trigger]`, `[[event.condition]]` | liste de noms | — | — | `units_lost` : unités, formations ou lignes d'unités | 9.5.1 |
| `units` | `[[fire_reserve]]` | liste de noms | — | obligatoire | unités qui gardent une réserve de feu | 7.8 |
| `units` | `[[mission]]` | liste de noms | — | aucune | unités affectées | 6.2 |
| `units` | `[[objective]]` | liste de noms | — | vide | « protéger » : unités | 10.2 |
| `units` | `[[planned_target]]` | liste de noms | — | obligatoire | unités adverses connues | 5.9 |
| `until_min` | `[[objective]]` | nombre | min → s | — | « durer » : échéance | 10.2 |

### V

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `value` | `[[objective]]` | nombre ≥ 0 | points | 1 | poids dans le score | 10.2 |
| `visibility_km` | `[weather]` | nombre | km → m | 10 | visibilité | 11.1.1 |
| `visibility_km` | `[[weather.front.step]]` | nombre | km → m | étape précédente | visibilité | 11.1.4 |
| `visibility_km` | `[[weather.zone.step]]` | nombre | km → m | étape précédente | visibilité | 11.1.4 |

### W

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `waypoints` | `[[mission]]` | tableau | — | plan généré | points de route (6.4) | 6.2 |
| `weapon` | `[[base.stock]]` | chaîne | clé `dbs:munition:` | obligatoire | arme du stock | 5.5 |
| `weapon` | `[[minefield]]` | chaîne | clé `dbs:munition:` | obligatoire | mine | 7.5 |
| `weapon` | `[[mission.load]]` | chaîne | clé `dbs:munition:` | obligatoire | arme chargée par rotation | 6.5 |
| `weapon` | `[[unit.stock]]` | chaîne | clé `dbs:munition:` | obligatoire | arme du magasin | 5.2.7 |
| `weapon` | `[[unit.stores]]` | chaîne | clé `dbs:munition:` | obligatoire | arme emportée | 5.2.6 |
| `width_m` | `[[mine_channel]]` | nombre 50–5 000 | m | obligatoire | largeur totale | 7.6 |
| `wind_from` | `[weather]` | nombre | ° → rad | 0 | direction d'où souffle le vent | 11.1.1 |
| `wind_from` | `[[weather.front.step]]` | nombre | ° → rad | étape précédente | direction d'où souffle le vent | 11.1.4 |
| `wind_from` | `[[weather.zone.step]]` | nombre | ° → rad | étape précédente | direction d'où souffle le vent | 11.1.4 |
| `wind_kt` | `[weather]` | nombre | kt → m/s | 0 | force du vent au sol | 11.1.1 |
| `wind_kt` | `[[weather.front.step]]` | nombre | kt → m/s | étape précédente | force du vent au sol | 11.1.4 |
| `wind_kt` | `[[weather.zone.step]]` | nombre | kt → m/s | étape précédente | force du vent au sol | 11.1.4 |

### Z

| Clé | Table | Type | Unité (fichier → moteur) | Défaut | Rôle | § |
|---|---|---|---|---|---|---|
| `zone` | `[event.trigger]`, `[[event.condition]]` | zone | — | — | `zone_entered` : cercle ou polygone (6.2.3) | 9.5.1 |
| `zone` | `[[mission]]` | zone | — | selon le type | zone de la mission | 6.2 |
| `zone` | `[[objective]]` | zone | — | — | zone (cercle ou polygone) | 10.2 |
| `zone` | `[[roe_zone]]` | zone | — | obligatoire | cercle ou polygone (6.2.3) | 7.7 |
| `zone` | `[weather]` | tableau | — | — | zones météo (11.1.2) | 11.1.1 |
