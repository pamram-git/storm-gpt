# 7. Les tables de comportement

Plusieurs tables règlent des automatismes **pour un camp entier, ou pour une unité de ce camp**, quel que soit le commandement du camp : emploi des armes, tactiques et logistique aériennes, immersion automatique des sous-marins. Elles s'appliquent dès la première seconde, avant toute décision de l'IA, et équivalent aux réglages que le joueur fait en cours de simulation dans les fenêtres de doctrine. S'y ajoutent les champs de mines posés avant le début et leurs chenaux, qui règlent le comportement des mines, les zones d'engagement, la réserve de feu de certaines unités et l'économie des munitions.

Les réflexes tactiques d'un camp entier (esquive, évitement des torpilles, fumigènes…) se coupent par la clé `reflexes` de `[[command]]` (5.8).

## 7.1 L'emploi des armes : `[[weapon_doctrine]]`

:::fiche [[weapon_doctrine]]
**Rôle** : fixe, pour un camp ou une unité et pour un milieu de cible, le nombre de munitions tirées sur une même cible et la distance de tir en part de la portée de l'arme.
**Clés obligatoires** : `side`, `domain`.
**Clés facultatives** : `unit`, `rounds`, `range_pct`.
**Défauts** : sans réglage, 2 munitions contre un aéronef, 4 contre un navire, 1 contre une cible terrestre ou sous-marine ; tir à 85 % de la portée contre un aéronef, 90 % sinon.
**Contrôles** : camp, milieu et unité connus, unité du camp, bornes des valeurs.
**Voir aussi** : volume 3 (8.5.4).
:::

| Clé | Type | Valeurs | Rôle |
|---|---|---|---|
| `side` | chaîne | camp | camp concerné |
| `unit` | chaîne | nom d'une unité du camp | si présent, le réglage ne vaut que pour cette unité |
| `domain` | chaîne | `air`, `surface`, `land` (`sol`), `subsurface` (`sous-marin`) | milieu de la cible |
| `rounds` | entier | 1 à 8 ; 0 ou absent : hérité | munitions tirées sur une même cible |
| `range_pct` | entier | 30 à 100 ; 0 ou absent : hérité | distance de tir, en pourcentage de la portée de l'arme |

Une ligne vaut pour un milieu de cible ; écrivez une ligne par milieu à régler. Le réglage d'une unité prime sur celui de son camp, qui prime sur le défaut. Une valeur absente (ou nulle) reprend le niveau au-dessus.

:::attention
Le milieu s'écrit ici `land` ou `sol`, et non `terre` comme dans les autres tables : `domain = "terre"` est refusé. Deux lignes pour le même camp (ou la même unité) et le même milieu ne se cumulent pas : la seconde remplace la première, y compris pour la valeur qu'elle n'écrit pas.
:::

```toml
# (extrait)
[[weapon_doctrine]]
side = "red"
domain = "air"
rounds = 1
range_pct = 70

[[weapon_doctrine]]
side = "blue"
unit = "Admiral Essen"
domain = "surface"
rounds = 8
```

Le premier réglage fait tirer au camp rouge un seul missile par aéronef, et plus près (70 % de la portée) : économe et plus précis, mais exposé plus longtemps. Le second fait tirer à une frégate des salves de huit missiles contre les navires.

**Interception des munitions.** Le réglage `rounds` du milieu `air`, quand il est écrit pour le camp ou pour l'unité, fixe aussi le nombre d'intercepteurs que le camp tire au plus sur une même munition en approche (missile de croisière, drone d'attaque) : 1 avec `rounds = 1`, 2 avec toute valeur supérieure. Sans ligne `air`, la limite reste de deux intercepteurs par munition (volume 2, 6.4.3). C'est une règle du jeu : `rounds = 1` ménage les intercepteurs contre des vagues de drones.

| Message | Cause |
|---|---|
| `weapon_doctrine: unknown side "…"` | camp inconnu |
| `weapon_doctrine: unknown domain "…" (air, surface, land, subsurface; terre, sous-marin)` | milieu inconnu |
| `weapon_doctrine: no unit named "…"` | unité inconnue |
| `weapon_doctrine: rounds … (1 to 8)` | plus de 8 munitions |
| `weapon_doctrine: range_pct … (30 to 100)` | distance hors bornes |
| `weapon_doctrine: unit "…" is not of side …` | l'unité n'est pas de ce camp |

## 7.2 Les tactiques aériennes : `[[air_tactics]]`

:::fiche [[air_tactics]]
**Rôle** : active ou coupe, pour un camp ou un aéronef, quatre tactiques des équipages et deux règles de jeu.
**Clés obligatoires** : `side`.
**Clés facultatives** : `unit`, `crank`, `notch`, `emcon`, `profile`, `radar_battery`, `plan_first`.
**Défauts** : les quatre tactiques actives, les deux règles de jeu inactives.
**Contrôles** : camp et unité connus, unité du camp.
**Voir aussi** : volume 1 (9.4.3), volume 2 (2.5), volume 3 (6.6 et 8.5.1).
:::

| Clé | Type | Tactique |
|---|---|---|
| `side` | chaîne | camp concerné |
| `unit` | chaîne | si présent, un aéronef du camp |
| `crank` | booléen | **tir puis dégagement** : après le tir d'un missile à guidage radar qui a encore besoin de lui, le tireur met la cible à 50° de son nez pour se rapprocher moins vite tout en la gardant dans son radar |
| `notch` | booléen | **mise en faisceau** : visé par un missile à guidage radar, l'aéronef met le radar qui le guide par son travers et descend sous lui pour se perdre dans le filtre Doppler |
| `emcon` | booléen | **silence par menace** : un aéronef qui n'a pas besoin de son radar le coupe tant qu'il se sait dans une menace, et le rallume pour tirer |
| `profile` | booléen | **profil d'attaque** : en branche d'attaque, l'avion contourne les défenses connues, vole bas à leur abord et remonte pour larguer ses bombes lisses |
| `radar_battery` | booléen | règle de jeu **batteries connues par leur radar** (défaut `false`) : une batterie sol-air dont le camp a identifié le radar ou le poste de commandement, mais aucun lanceur, compte comme défense connue pour `emcon` et `profile` (coupure des radars, vol bas, contournement) ; sans la règle, elle ne compte que pour le brouillage d'accompagnement |
| `plan_first` | booléen | règle de jeu **plan de vol d'abord** (défaut `false`) : une frappe à distance de sécurité (`standoff`, 6.3.2) dotée de points de route (6.4) suit son plan jusqu'à la ligne de largage, puis la règle de la ligne s'applique (tir, retour) ; l'heure de départ suit la durée du plan ; sans la règle, les avions vont droit à la ligne |

Une clé absente garde le réglage du camp, ou le défaut (actif pour une tactique, inactif pour une règle de jeu) ; le réglage d'un aéronef prime sur celui de son camp. Le scénario l'emporte sur la doctrine d'un camp IA (volume 3, 8.5.6). Les noms des doctrines sont acceptés aussi : `emcon_threat` pour `emcon`, `attack_profile` pour `profile`.

```toml
# (extrait)
[[air_tactics]]
side = "red"
crank = false
notch = false

[[air_tactics]]
side = "red"
unit = "Sokol 1"
notch = true
```

Ici, les pilotes rouges ne font ni « crank » ni « notch », sauf le chef de patrouille « Sokol 1 », qui se met en faisceau.

**Les deux règles de jeu.** `radar_battery` et `plan_first` sont des simplifications de jeu, inactives par défaut : un scénario sans ces clés garde le comportement d'avant. Le joueur peut aussi les régler dans Doctrine et ROE et dans la fiche d'un aéronef (volume 1, 9.4.3). En cours de simulation, le moteur les reçoit par l'ordre journalisé `SetAirTactic`, numéros 4 (`radar_battery`) et 5 (`plan_first`), comme les tactiques 0 à 3 ; le réglage est enregistré dans la sauvegarde.

```toml
# (extrait)
[[air_tactics]]
side = "blue"
radar_battery = true
plan_first = true
```

Ici, les avions bleus évitent aussi les batteries connues par leur seul radar, et leurs frappes à distance de sécurité suivent leurs points de route jusqu'à la ligne de largage.

| Message | Cause |
|---|---|
| `air_tactics: unknown side "…"` | camp inconnu |
| `air_tactics: no unit named "…"` | unité inconnue |
| `air_tactics: unit "…" is not of side …` | l'unité n'est pas de ce camp |
| `air_tactics: two lines for side …` | deux lignes pour le même camp, ou la même unité |

## 7.3 La logistique aérienne : `[[air_logistics]]`

:::fiche [[air_logistics]]
**Rôle** : active ou coupe, pour un camp, quatre comportements de logistique aérienne.
**Clés obligatoires** : `side`.
**Clés facultatives** : `loadout`, `relief`, `aar`, `relief_pool`.
**Défauts** : `loadout` actif, `relief` inactif, `aar` actif, `relief_pool` inactif.
**Contrôles** : camp connu (`air_logistics: unknown side "…"`).
**Voir aussi** : 2.10 (onglet Commandement), 6.8 (réglage par mission), volume 2 (2.6), volume 3 (8.5.2).
:::

| Clé | Type | Défaut | Comportement |
|---|---|---|---|
| `side` | chaîne | — | camp concerné |
| `loadout` | booléen | actif | **configuration automatique** : au réarmement, l'avion prend dans le stock de sa base la configuration publiée qui convient à sa mission |
| `relief` | booléen | inactif | **patrouille continue** : la moitié des avions tient la station, les autres attendent au sol et décollent à temps pour relever chacun avant son niveau de retour (patrouille aérienne, guet aérien, ravitaillement en vol) |
| `aar` | booléen | actif | **ravitaillement en vol** : un avion à court de carburant rejoint le ravitailleur en station le plus proche plutôt que de rentrer |
| `relief_pool` | booléen | inactif | **relève par la base** : une patrouille continue sans avion de réserve prélève un avion du même type, sans mission, sur la même base |

Cette table n'a pas de clé `unit` : le réglage fin se fait mission par mission (6.8), et le réglage d'une mission l'emporte sur celui du camp. Pour un camp IA, ces réglages l'emportent sur la doctrine : l'IA ne les change pas (volume 3, 8.5.6). Les noms des doctrines sont acceptés aussi : `auto_loadout` pour `loadout`, `continuous` ou `continuous_cap` pour `relief`, `refuel` ou `air_refuel` pour `aar`.

L'onglet Commandement de l'éditeur écrit cette table ; une ligne dont tous les réglages sont revenus au défaut est supprimée.

```toml
# (extrait)
[[air_logistics]]
side = "blue"
relief = true
relief_pool = true
```

## 7.4 L'immersion automatique des sous-marins : `[[sub_reflex]]`

:::fiche [[sub_reflex]]
**Rôle** : active ou coupe, pour un camp ou un sous-marin, le réflexe d'immersion automatique.
**Clés obligatoires** : `side`, `depth`.
**Clés facultatives** : `unit`.
**Défauts** : sans ligne, le réflexe est actif pour tous.
**Contrôles** : camp et unité connus, unité du camp.
**Voir aussi** : volume 2 (3.4.5), volume 3 (8.5.3).
:::

| Clé | Type | Rôle |
|---|---|---|
| `side` | chaîne | camp concerné |
| `unit` | chaîne | si présent, un sous-marin du camp |
| `depth` | booléen | `true` : réflexe actif ; `false` : réflexe coupé |

Sans ordre, l'équipage choisit seul l'immersion de son sous-marin, toutes les dix secondes : immersion de lancement, fuite en profondeur devant une menace anti-sous-marine, schnorchel quand la batterie baisse, plongée sous la couche près d'un contact de surface, vacation radio, sinon immersion de patrouille (volume 2, 3.4.5). L'immersion `depth_m` donnée à l'unité n'est que son immersion de départ et de patrouille. Coupez le réflexe pour un sous-marin que le scénario veut maintenir à une immersion donnée, par exemple pour une démonstration.

```toml
# (extrait)
[[sub_reflex]]
side = "blue"
unit = "Suffren"
depth = false
```

| Message | Cause |
|---|---|
| `sub_reflex: unknown side "…"` | camp inconnu |
| `sub_reflex: no unit named "…"` | unité inconnue |
| `sub_reflex: unit "…" is not of side …` | l'unité n'est pas de ce camp |

## 7.5 Les champs de mines : `[[minefield]]`

:::fiche [[minefield]]
**Rôle** : pose un champ de mines avant le début de la simulation.
**Clés obligatoires** : `side`, `weapon`, `lat`, `lon`, `radius_km`, `count`.
**Clés facultatives** : `ship_count`, `moored_depth_m`, `own_risk`.
**Défauts** : mines de fond qui visent le premier navire ; sans danger pour leur propre camp.
**Contrôles** : camp et arme connus, arme qui soit une mine, bornes des options.
**Voir aussi** : 2.6 (onglet Carte), volume 2 (3.5).
:::

| Clé | Type | Unité | Défaut | Rôle |
|---|---|---|---|---|
| `side` | chaîne | — | obligatoire | camp poseur |
| `weapon` | chaîne | — | obligatoire | clé de la mine |
| `lat`, `lon` | nombres | degrés | obligatoires | centre du champ |
| `radius_km` | nombre | km | obligatoire | rayon du champ (100 m au moins) |
| `count` | entier | — | obligatoire | nombre de mines demandé |
| `ship_count` | entier | — | 1 | compteur de navires : la mine laisse passer les premiers et n'explose qu'au n-ième (1 à 10) |
| `moored_depth_m` | nombre | m | — (mine de fond) | mine à orin, coffre à cette profondeur sous la surface (2 à 50 m) |
| `own_risk` | booléen | — | `false` | les mines menacent aussi leur propre camp |

Les mines sont tirées au hasard dans le cercle, là où le fond convient à la mine choisie (le moteur essaie jusqu'à vingt emplacements par mine) ; elles sont **armées dès le départ**. Un cercle qui contient peu d'eau convenable peut donc compter moins de mines que demandé. Une mine à orin se pose dans les eaux de plus de `moored_depth_m` + 5 m. Aucune mine n'est posée dans un chenal du camp poseur (7.6).

Par défaut, les mines d'un camp ne visent jamais ses propres bâtiments : le camp poseur connaît ses champs. Avec `own_risk = true`, elles menacent aussi les navires et sous-marins de leur camp, partout dans le champ sauf dans un chenal de leur camp.

L'éditeur règle tous ces champs, options comprises (onglet Carte, 2.6).

```toml
# (extrait)
[[minefield]]
side = "red"
weapon = "dbs:munition:mdm-1"
lat = 54.72
lon = 19.15
radius_km = 6
count = 24
ship_count = 2
own_risk = true
```

| Message | Cause |
|---|---|
| `minefield … (…): unknown side "…"` | camp inconnu ; chaque message nomme le champ par son rang dans le fichier et son arme : `minefield 2 (dbs:munition:…)` |
| `minefield … (…): unknown weapon "…"` | arme inconnue |
| `minefield … (…): … is not a mine` | l'arme citée n'est pas une mine |
| `minefield … (…): ship_count … (1 to 10)` | compteur hors bornes |
| `minefield … (…): moored_depth_m … (2 to 50)` | profondeur d'orin hors bornes |

## 7.6 Les chenaux : `[[mine_channel]]`

:::fiche [[mine_channel]]
**Rôle** : déclare un chenal à travers les champs de mines d'un camp : une ligne brisée et une largeur.
**Clés obligatoires** : `side`, `points`, `width_m`.
**Clés facultatives** : `known_by`.
**Défauts** : seul le camp poseur connaît le chenal.
**Contrôles** : camps connus, deux points au moins, largeur de 50 à 5 000 m.
**Voir aussi** : volume 2 (3.5.5).
:::

| Clé | Type | Unité | Rôle |
|---|---|---|---|
| `side` | chaîne | — | camp dont les champs sont traversés |
| `points` | liste de [lat, lon] | degrés | axe du chenal, deux points au moins |
| `width_m` | nombre | m | largeur totale, de 50 à 5 000 m |
| `known_by` | liste de camps | — | autres camps qui connaissent le chenal |

Un chenal agit de deux façons : aucune mine du camp n'y est posée (champs du scénario comme mouillages en cours de simulation), et une mine du camp n'explose pas sous une unité qui s'y trouve **si le camp de cette unité connaît le chenal**. Le camp poseur le connaît toujours ; un autre camp seulement s'il figure dans `known_by`. Les chenaux sont lus avant la pose des champs : un champ dont le cercle couvre un chenal laisse le chenal libre. Rien ne signale le chenal sur la carte.

```toml
# (extrait)
[[mine_channel]]
side = "red"
points = [[54.60, 19.60], [54.75, 19.95], [54.90, 20.10]]
width_m = 600
```

| Message | Cause |
|---|---|
| `mine_channel … (…): unknown side "…"` | camp ou camp de `known_by` inconnu |
| `mine_channel … (…): at least two points` | moins de deux points |
| `mine_channel … (…): width … m (50 to 5000)` | largeur hors bornes |

## 7.7 Les zones d'engagement : `[[roe_zone]]`

:::fiche [[roe_zone]]
**Rôle** : associe à une zone une règle d'engagement d'un camp, valable pour les contacts situés dans la zone.
**Clés obligatoires** : `side`, `roe`, `zone`.
**Clés facultatives** : `name`.
**Défauts** : sans ligne, aucune zone : les règles habituelles s'appliquent.
**Contrôles** : camp connu, règle connue, zone valide (cercle de rayon positif ou polygone de trois points au moins, sur le globe).
**Voir aussi** : volume 2 (6.1.8).
:::

| Clé | Type | Valeurs | Rôle |
|---|---|---|---|
| `side` | chaîne | camp | camp dont les unités appliquent la règle |
| `roe` | chaîne | `libres`, `restreintes`, `tenues` (ou `free`, `tight`, `hold`) | règle pour les contacts situés dans la zone |
| `zone` | zone (6.2.3) | cercle `lat`, `lon`, `radius_km`, ou `polygon` de points [lat, lon] | étendue de la zone |
| `name` | chaîne | texte libre | nom affiché sur la carte et dans la fenêtre « Doctrine et ROE » |

La règle d'une zone prime sur celles du camp, des missions et des formations, jamais sur la règle propre d'une unité (`roe` de `[[unit]]` ou de `[[formation]]`). Là où plusieurs zones d'un même camp se chevauchent, la plus restrictive s'applique. Les zones sont numérotées dans l'ordre du fichier ; le joueur peut les modifier ou les supprimer en cours de simulation.

```toml
# (extrait)
[[roe_zone]]
side = "blue"
name = "Gdańsk"
roe = "tenues"
zone = { lat = 54.35, lon = 18.65, radius_km = 25 }

[[roe_zone]]
side = "blue"
roe = "libres"
zone = { polygon = [[55.2, 19.0], [55.2, 20.0], [55.6, 20.0], [55.6, 19.0]] }
```

Le premier réglage interdit au camp bleu tout tir automatique sur les contacts au-dessus de la ville ; le second libère le feu dans un couloir au large, quelle que soit la règle du camp.

| Message | Cause |
|---|---|
| `roe_zone: unknown side "…"` | camp inconnu |
| `roe_zone …: unknown roe "…" (free, tight, hold)` | règle inconnue |
| `roe_zone …: a polygon zone needs at least 3 points [lat, lon] (… given)` | polygone de moins de trois points |
| `roe_zone …: zone radius_km … (more than 0; or a polygon of 3 points or more)` | cercle sans rayon |

## 7.8 La réserve de feu : `[[fire_reserve]]`

:::fiche [[fire_reserve]]
**Rôle** : fait garder à des unités une part de leurs munitions, que leur tir automatique ne dépense pas ; seul un ordre d'attaque peut les tirer.
**Clés obligatoires** : `units`, `pct`.
**Clés facultatives** : aucune.
**Défauts** : sans ligne, aucune réserve.
**Contrôles** : unités connues, part de 1 à 100.
**Voir aussi** : volume 1 (6.2.4, 8.3).
:::

| Clé | Type | Valeurs | Rôle |
|---|---|---|---|
| `units` | liste de chaînes | noms d'unités | unités qui gardent une réserve, de tout camp |
| `pct` | entier | 1 à 100 | part gardée de chaque arme, en pourcentage de ce que l'unité emporte au début, arrondie au-dessus |

**Règle du jeu.** Chaque unité citée garde `pct` % de chacune de ses armes, compté sur son emport au chargement et arrondi au-dessus : avec `pct = 20` et huit Hellfire, elle en garde deux. Son tir automatique (armes libres, missions) s'arrête quand il ne lui reste que ces munitions ; un ordre d'attaque peut les tirer. La défense automatique contre les munitions en approche (volume 2, 6.4) n'en tient pas compte. Le joueur règle aussi la réserve de ses unités en cours de simulation (liste **Réserve de feu** de la fiche d'unité : aucune, 20, 50 ou 100 %) ; la réserve est enregistrée dans la sauvegarde.

```toml
# (extrait)
[[fire_reserve]]
units = ["Éclaireur 1", "Éclaireur 2"]
pct = 20
```

Les deux hélicoptères gardent ainsi un cinquième de leurs missiles pour la cible que le joueur désignera, au lieu de tout tirer sur les premiers blindés rencontrés.

| Message | Cause |
|---|---|
| `fire_reserve: pct … (1 to 100)` | part nulle ou supérieure à 100 |
| `fire_reserve: no unit named "…"` | unité inconnue |

## 7.9 L'économie des munitions : `[[ammo_economy]]`

:::fiche [[ammo_economy]]
**Rôle** : active ou coupe, pour un camp ou une de ses unités, l'économie des munitions : le tir automatique garde ses missiles coûteux pour les menaces proches.
**Clés obligatoires** : `side`, `on`.
**Clés facultatives** : `unit`.
**Défauts** : sans ligne, règle inactive pour tous.
**Contrôles** : camp connu, unité du camp, une seule ligne par camp ou par unité.
**Voir aussi** : volume 1 (8.3.1).
:::

| Clé | Type | Valeurs | Rôle |
|---|---|---|---|
| `side` | chaîne | `blue`, `red` (`bleu`, `rouge`) | camp concerné |
| `unit` | chaîne | nom d'une unité du camp | si présent, le réglage ne vaut que pour cette unité |
| `on` | booléen | `true`, `false` | règle active ou inactive |

**Règle du jeu.** C'est une simplification de jeu, sans prix des matériels. Un **missile coûteux** est un missile guidé de plus de 100 kg au lancement, ou de plus de 20 km de portée aérienne. Une **cible bon marché** est une munition lente sans retour (moins de 100 m/s en vol et au catalogue) ou un aéronef de la catégorie `decoy-drone`. Pour une unité où la règle est active, le choix automatique de l'arme écarte les missiles coûteux face à une cible bon marché, sauf si elle est à moins de 5 km, en distance oblique, du lanceur ou d'une unité vivante du camp couverte par un objectif `proteger` (10.2). Les autres armes restent disponibles. Les ordres où le joueur choisit l'arme ne sont pas concernés.

Le réglage d'une unité prime sur celui de son camp. Les lignes s'appliquent à la première seconde, par l'ordre journalisé `SetAmmoEconomy` ; le joueur règle aussi la règle en cours de simulation (fenêtre **Doctrine et ROE**, partie **Économie des munitions**), et le réglage est enregistré dans la sauvegarde.

```toml
# (extrait)
[[ammo_economy]]
side = "blue"
on = true

[[ammo_economy]]
side = "blue"
unit = "Biała 1"
on = false
```

Tout le camp bleu économise ses missiles coûteux, sauf « Biała 1 », qui tire avec toutes ses armes.

| Message | Cause |
|---|---|
| `ammo_economy: unknown side "…" (blue or red; bleu, rouge)` | camp inconnu |
| `ammo_economy: side "neutral": the neutral side is only for units and formations (blue or red here)` | camp neutre |
| `ammo_economy: no unit "…" of side …` | unité inconnue, ou d'un autre camp |
| `ammo_economy: duplicate scope for side … and unit …` | deux lignes pour le même camp, ou la même unité |
