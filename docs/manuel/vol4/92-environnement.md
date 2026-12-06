# 11. Environnement : météo, espace, GNSS, géopolitique et cyber

Ce chapitre décrit les tables qui fixent le cadre de la partie : la météo du théâtre et son évolution, le domaine spatial et ses brouillages, la géopolitique et les équipes cyber. Les événements de la géopolitique ont leur propre chapitre (9).

## 11.1 La météo : `[weather]`

La météo d'un scénario se compose d'une **météo de fond**, valable sur tout le théâtre et pour toute la partie, de **zones** (des polygones qui peuvent dériver et changer avec le temps) et de **fronts** (des lignes qui se déplacent avec leur bande de mauvais temps). En un point, la zone ou le front l'emporte sur la météo de fond, avec un passage progressif sur leur bord.

### 11.1.1 La météo de fond

:::fiche [weather]
**Rôle** : météo de fond du théâtre ; contient aussi les zones et les fronts.
**Clés obligatoires** : aucune.
**Clés facultatives** : `wind_from`, `wind_kt`, `cloud_cover`, `cloud_base_m`, `cloud_top_m`, `precip`, `precip_mm_h`, `visibility_km`, `temperature_c` ; sous-tables `[[weather.zone]]` et `[[weather.front]]`.
**Défauts** : vent nul, ciel clair, nuages entre 3 000 et 3 000 m, aucune précipitation, visibilité 10 km, 15 °C.
**Contrôles** : `precip` connu (`precip "…": none, rain or snow`) ; `cloud_cover` ramené entre 0 et 1.
**Voir aussi** : 2.4.2 et 2.4.3 (onglet Général), volume 2 (5.3.4, visibilité et nuages).
:::

| Clé | Type | Unité | Défaut | Rôle |
|---|---|---|---|---|
| `wind_from` | nombre | degrés | 0 | direction d'où souffle le vent |
| `wind_kt` | nombre | kt | 0 | force du vent au sol |
| `cloud_cover` | nombre | 0 à 1 | 0 | part du ciel couverte (3/8 s'écrit 0,375) |
| `cloud_base_m` | nombre | m | 3 000 | base des nuages |
| `cloud_top_m` | nombre | m | 3 000 | sommet des nuages |
| `precip` | chaîne | — | `none` | précipitations : `none`, `rain`, `snow` |
| `precip_mm_h` | nombre | mm/h | 0 | intensité des précipitations |
| `visibility_km` | nombre | km | 10 | visibilité horizontale |
| `temperature_c` | nombre | °C | 15 | température de l'air |

Ces conditions agissent sur les capteurs optiques et infrarouges, l'atténuation radar par la pluie, l'état de la mer, le vol et l'emploi des aéronefs. Le vent croît avec l'altitude jusqu'à 1 000 m. L'éditeur règle toutes les clés sauf `cloud_top_m`.

```toml
[weather]
wind_from = 230
wind_kt = 12
cloud_cover = 0.5
cloud_base_m = 1500
cloud_top_m = 4000
visibility_km = 20
temperature_c = 9
```

### 11.1.2 Les zones météo : `[[weather.zone]]`

:::fiche [[weather.zone]]
**Rôle** : une zone de temps différent, en polygone, qui peut dériver et évoluer dans le temps.
**Clés obligatoires** : `name`, `polygon`.
**Clés facultatives** : `step` (sans étape, la zone garde les conditions du théâtre), `drift_to` et `drift_kt` (ensemble), `edge_km`, `showers`, `cell_km`.
**Défauts** : immobile ; bord net ; précipitations uniformes ; cellules de 25 km.
**Contrôles** : trois points au moins (`weather zone …: at least 3 points`).
**Voir aussi** : 2.4.3.
:::

| Clé | Type | Unité | Défaut | Rôle |
|---|---|---|---|---|
| `name` | chaîne | — | obligatoire | nom de la zone |
| `polygon` | liste de [lat, lon] | degrés | obligatoire | contour au début de la partie, trois points au moins |
| `drift_to` | nombre | degrés | — | direction vers laquelle la zone se déplace |
| `drift_kt` | nombre | kt | — | vitesse de déplacement |
| `edge_km` | nombre | km | 0 | largeur du bord progressif, sur laquelle la zone s'estompe |
| `showers` | nombre | 0 à 1 | 0 | caractère d'averses : 0 uniforme, 1 très cellulaire (les précipitations varient de 0 au double de l'intensité de la zone) |
| `cell_km` | nombre | km | 25 | taille des cellules d'averses |
| `step` | tableau `[[weather.zone.step]]` | — | obligatoire | conditions de la zone dans le temps (11.1.4) |

La zone ne dérive que si `drift_to` **et** `drift_kt` sont donnés ; l'un sans l'autre est ignoré.

### 11.1.3 Les fronts : `[[weather.front]]`

:::fiche [[weather.front]]
**Rôle** : un front météo, ligne qui se déplace avec sa bande de mauvais temps devant et derrière elle.
**Clés obligatoires** : `name`, `kind`, `line`.
**Clés facultatives** : `step` (sans étape, les conditions du théâtre), `drift_to` et `drift_kt` (ensemble), `behind_km`, `ahead_km`, `edge_km`, `showers`, `cell_km`.
**Défauts** : bandes selon le type ; bord de 40 km ; averses 0,6 ; cellules de 25 km.
**Contrôles** : type connu (`weather front …: kind "…" (cold, warm, occluded or stationary)`), deux points au moins (`weather front …: at least 2 points`).
**Voir aussi** : 2.4.3.
:::

| Clé | Type | Unité | Défaut | Rôle |
|---|---|---|---|---|
| `name` | chaîne | — | obligatoire | nom du front |
| `kind` | chaîne | — | obligatoire | `cold` (froid), `warm` (chaud), `occluded` (occlus), `stationary` (stationnaire) |
| `line` | liste de [lat, lon] | degrés | obligatoire | ligne du front au début, deux points au moins |
| `drift_to`, `drift_kt` | nombres | degrés, kt | — | direction et vitesse de déplacement |
| `behind_km` | nombre | km | selon le type | largeur de la bande derrière la ligne |
| `ahead_km` | nombre | km | selon le type | largeur de la bande devant la ligne |
| `edge_km` | nombre | km | 40 | bord progressif |
| `showers` | nombre | 0 à 1 | 0,6 | caractère d'averses |
| `cell_km` | nombre | km | 25 | taille des cellules |
| `step` | tableau `[[weather.front.step]]` | — | obligatoire | conditions sous le front dans le temps |

| Type | Bande derrière | Bande devant | Temps |
|---|---|---|---|
| `cold` | 150 km | 30 km | pluie surtout derrière la ligne |
| `warm` | 50 km | 250 km | pluie surtout devant la ligne |
| `occluded` | 150 km | 150 km | des deux côtés |
| `stationary` | 100 km | 100 km | des deux côtés |

« Derrière » et « devant » s'entendent par rapport au sens de déplacement du front. Les précipitations sont plus fortes près de la ligne.

### 11.1.4 Les étapes

Les conditions d'une zone ou d'un front s'écrivent en **étapes** datées : chaque `[[weather.zone.step]]` (ou `[[weather.front.step]]`) donne une heure `at_min`, en minutes après le début, et les conditions qui changent à cette heure, avec les mêmes clés que la météo de fond. Une clé absente d'une étape **hérite** de l'étape précédente, et la première étape hérite de la météo de fond. Les étapes sont triées par heure.

| Clé | Type | Unité | Rôle |
|---|---|---|---|
| `at_min` | nombre | min | heure de l'étape, obligatoire |
| `wind_from`, `wind_kt`, `cloud_cover`, `cloud_base_m`, `cloud_top_m`, `precip`, `precip_mm_h`, `visibility_km`, `temperature_c` | comme 11.1.1 | — | conditions qui changent |

Écrivez toujours une première étape à `at_min = 0` : elle fixe les conditions de la zone dès le début. L'éditeur ne règle que cette première étape ; il conserve les suivantes, et leur heure se déplace dans la chronologie.

```toml
# (extrait)
[[weather.front]]
name = "Front de pluie"
kind = "cold"
line = [[53.0, 15.0], [55.0, 15.6], [57.5, 15.9], [60.0, 16.4]]
drift_to = 75
drift_kt = 20
behind_km = 170
ahead_km = 25
edge_km = 40
showers = 0.6

[[weather.front.step]]
at_min = 0
wind_from = 240
wind_kt = 25
cloud_cover = 1.0
cloud_base_m = 500
cloud_top_m = 7000
precip = "rain"
precip_mm_h = 4
visibility_km = 4
temperature_c = 8

[[weather.front.step]]
at_min = 600
wind_kt = 30
visibility_km = 3
```

Ce front froid venu de l'ouest à 20 kt atteint la côte polonaise vers T+5 h ; à T+10 h, le vent forcit et la visibilité baisse encore sous la pluie.

```toml
# (extrait)
[[weather.zone]]
name = "Brouillard du Frisches Haff"
polygon = [[54.30, 19.40], [54.55, 19.85], [54.45, 20.10], [54.25, 19.70]]
edge_km = 10

[[weather.zone.step]]
at_min = 0
cloud_cover = 1.0
cloud_base_m = 100
cloud_top_m = 400
visibility_km = 0.4
wind_kt = 3

[[weather.zone.step]]
at_min = 180
visibility_km = 5
cloud_base_m = 400
```

Un banc de brouillard matinal qui se lève au bout de trois heures.

## 11.2 L'espace : `[space]`

Le domaine spatial (satellites d'imagerie, d'écoute, d'alerte avancée, de communication et de navigation ; brouillage GNSS et satellitaire ; armes antisatellites) est décrit au volume 2, chapitre 7. Il n'agit que si le joueur l'a activé dans ses Options et si le scénario ne le désactive pas. La section `[space]` est facultative : sans elle, l'espace s'applique avec ses réglages par défaut.

:::fiche [space]
**Rôle** : désactive l'espace pour ce scénario, fixe son point de référence, ajoute ou retire des satellites aux camps, règle les brouillages et la règle des armes spatiales.
**Clés obligatoires** : aucune.
**Clés facultatives** : `enabled`, `area`, `gnss_kaliningrad`, `starlink`, `roe` ; sous-tables `[[space.side]]`, `[[space.gnss_zone]]`, `[[space.satcom_zone]]`.
**Défauts** : espace selon les Options ; point de référence au centre des unités ; satellites par nation et par alliance ; ni brouillage de Kaliningrad ni Starlink ; armes spatiales interdites.
**Contrôles** : camps, systèmes de satellites, règles et rayons vérifiés (11.2.5) ; seulement quand l'espace est actif.
**Voir aussi** : 2.4.4, 2.6, volume 2 (7.0 à 7.6, 8.3).
:::

| Clé | Type | Unité | Défaut | Rôle |
|---|---|---|---|---|
| `enabled` | booléen | — | — | `false` : pas d'espace dans ce scénario, quelles que soient les Options ; `true` : selon les Options (et pris en compte par le test de dix minutes) |
| `area` | [lat, lon] | degrés | centre des unités | point de référence pour le calcul des passages |
| `gnss_kaliningrad` | booléen | — | `false` | brouillage GNSS de fond de Kaliningrad |
| `starlink` | booléen | — | `false` | seuls les terminaux Starlink du camp bleu fonctionnent, et ils sont brouillables |
| `roe` | table de camps | — | `interdites` | règle des armes spatiales par camp |
| `side` | tableau `[[space.side]]` | — | — | systèmes de satellites ajoutés ou retirés |
| `gnss_zone` | tableau `[[space.gnss_zone]]` | — | — | zones de brouillage GNSS |
| `satcom_zone` | tableau `[[space.satcom_zone]]` | — | — | zones de brouillage des communications par satellite |

### 11.2.1 Les satellites des camps

Avec l'espace actif, chaque camp reçoit les satellites de ses nations et de son alliance : d'un côté les membres de l'OTAN et l'Union européenne, de l'autre la Russie et la Biélorussie. L'alliance d'un camp se décide d'après les nations de ses unités. Quand les deux camps sont dans des alliances différentes, chaque système va au camp de son alliance ; sinon, au camp dont les unités comptent le plus de ses nations. Les satellites dont les éléments orbitaux sont publics volent sur ces éléments ; les autres sur des orbites de référence, dont la disposition dépend de la graine du scénario.

`[[space.side]]` corrige cette répartition :

| Clé | Type | Rôle |
|---|---|---|
| `side` | chaîne | camp concerné, obligatoire |
| `add` | liste de clés `dbs:satellite:…` | systèmes donnés au camp (retirés à l'autre s'il les avait) |
| `remove` | liste de clés `dbs:satellite:…` | systèmes retirés au camp (ils ne vont à personne) |

```toml
# (extrait)
[[space.side]]
side = "blue"
add = ["dbs:satellite:cso", "dbs:satellite:sar-lupe"]

[[space.side]]
side = "red"
remove = ["dbs:satellite:kondor-fka"]
```

### 11.2.2 Le point de référence

Les passages des satellites au-dessus du théâtre se calculent autour d'un point : par défaut le centre géographique de toutes les unités du scénario ; `area = [lat, lon]` en impose un autre. Un scénario sans unité doit donner `area`.

### 11.2.3 Starlink

Sans l'option, tout terminal Starlink fonctionne, dans les deux camps. Avec `starlink = true`, seuls les terminaux du camp bleu fonctionnent (couverture partout), et ils peuvent être brouillés par les zones de brouillage des communications par satellite et par les brouilleurs adverses (volume 2, 7.4).

### 11.2.4 La règle des armes spatiales

`roe` donne, pour chaque camp, la règle d'emploi des armes contre les satellites :

| Valeur | Permet |
|---|---|
| `interdites` (`forbidden`) | aucune arme spatiale (défaut) |
| `reversibles` (`réversibles`, `reversible`) | éblouissement laser et brouillage, effets réversibles |
| `tout` (`all`) | aussi le tir antisatellite, destructeur |

Les noms des camps s'écrivent ici `blue` et `red` seulement. Un camp IA ne tente le tir antisatellite qu'au niveau expert et avec la règle `tout`, qu'il ne relève jamais de lui-même ; avec la géopolitique active, le tir antisatellite exige en outre le niveau 4 de l'échelle d'escalade (volume 2, 7.5).

```toml
[space]
gnss_kaliningrad = true
roe = { red = "tout" }
```

### 11.2.5 Messages du chargeur

| Message | Cause |
|---|---|
| `space: unknown side "…"` | camp inconnu dans `[[space.side]]` |
| `space: no satellite system "…" in the base` | système inconnu dans `add` ou `remove` |
| `space: no unit and no [space] area` | ni unité ni point de référence |
| `space: roe: side "…" (red or blue)` | camp inconnu dans `roe` (`bleu` et `rouge` sont refusés ici) |
| `space: roe …: "…" (interdites, reversibles or tout)` | règle inconnue |
| `space: gnss zone …: radius_ground_km must be positive` | rayon nul ou négatif |
| `space: satcom zone …: radius_km must be positive` | rayon nul ou négatif |

Ces contrôles n'ont lieu que si l'espace est actif ; la vérification de l'éditeur, qui construit le scénario sans l'espace, ne les fait pas (2.11).

## 11.3 Le brouillage GNSS et satellitaire

### 11.3.1 Les zones de brouillage GNSS : `[[space.gnss_zone]]`

:::fiche [[space.gnss_zone]]
**Rôle** : une zone de brouillage de la navigation par satellite, centrée sur un point.
**Clés obligatoires** : `name`, `center`, `radius_ground_km`.
**Clés facultatives** : `radius_air_km`, `spoof_km`.
**Défauts** : rayon contre les aéronefs égal au rayon au sol ; aucun leurrage.
**Contrôles** : rayon au sol positif.
**Voir aussi** : 2.6, volume 2 (8.3).
:::

| Clé | Type | Unité | Défaut | Rôle |
|---|---|---|---|---|
| `name` | chaîne | — | obligatoire | nom de la zone |
| `center` | [lat, lon] | degrés | obligatoire | centre du brouillage |
| `radius_ground_km` | nombre | km | obligatoire | rayon d'effet contre les récepteurs au sol |
| `radius_air_km` | nombre | km | rayon au sol | rayon d'effet contre les récepteurs en vol |
| `spoof_km` | nombre | km | 0 | leurrage : décalage de position imposé aux récepteurs |

Le brouillage de fond de Kaliningrad (`gnss_kaliningrad = true`) équivaut à une zone centrée sur l'oblast (54,71° N, 20,51° E), de 150 km contre le sol et 400 km contre les aéronefs, sans leurrage. Le brouillage dégrade la navigation des unités et le guidage des armes guidées par satellite (volume 2, 8.3).

```toml
# (extrait)
[[space.gnss_zone]]
name = "Brouilleurs de Sébastopol"
center = [44.60, 33.50]
radius_ground_km = 60
radius_air_km = 150
spoof_km = 2
```

### 11.3.2 Les zones de brouillage des communications par satellite : `[[space.satcom_zone]]`

:::fiche [[space.satcom_zone]]
**Rôle** : une zone de brouillage des terminaux de communication par satellite.
**Clés obligatoires** : `name`, `center`, `radius_km`.
**Clés facultatives** : aucune.
**Défauts** : aucun.
**Contrôles** : rayon positif.
**Voir aussi** : 2.6, volume 2 (7.4).
:::

| Clé | Type | Unité | Rôle |
|---|---|---|---|
| `name` | chaîne | — | nom de la zone |
| `center` | [lat, lon] | degrés | centre |
| `radius_km` | nombre | km | rayon d'effet sur les terminaux |

Les zones de brouillage, GNSS comme satellitaire, ne jouent que si l'espace est actif.

## 11.4 La géopolitique et le cyber : `[geopolitics]`

La géopolitique encadre la guerre : une **échelle d'escalade** à quatre niveaux fixe ce que chaque camp a le droit de faire, une **autorité politique** accorde ou refuse les montées après un délai, trois **jauges** mesurent le soutien du camp, et les actes commis au-delà de ce qui est permis se paient en légitimité. Les **équipes cyber** mènent des opérations contre les moyens adverses. Le volume 2 (9.0 et 9.1) décrit ces règles.

Le module n'agit que si le scénario a une section `[geopolitics]` (sans `enabled = false`) et si le joueur a activé la géopolitique dans ses Options. Sans la section, il n'y a ni niveaux, ni jauges, ni cyber.

:::fiche [geopolitics]
**Rôle** : active la géopolitique pour ce scénario et règle le délai politique, le seuil de légitimité, le cadre des territoires et les équipes cyber ; contient les camps et les événements.
**Clés obligatoires** : aucune ; la section seule active le module.
**Clés facultatives** : `enabled`, `delay_h`, `legitimacy_min`, `area`, `cyber` ; sous-tables `[[geopolitics.side]]` et `[[geopolitics.event]]`.
**Défauts** : délai politique 2 h ; légitimité minimale 40 ; cadre des unités élargi de 8° en latitude et de 15° en longitude ; deux équipes cyber par camp.
**Contrôles** : cadre bien formé, camps, niveaux et pays connus (11.4.4) ; seulement quand la géopolitique est active.
**Voir aussi** : 9 (événements), volume 2 (9.0 et 9.1), volume 3 (8.7).
:::

| Clé | Type | Unité | Défaut | Rôle |
|---|---|---|---|---|
| `enabled` | booléen | — | — | `false` : géopolitique désactivée pour ce scénario malgré la section |
| `delay_h` | nombre | h | 2 | délai de réponse de l'autorité politique à une demande d'escalade |
| `legitimacy_min` | nombre | 0 à 100 | 40 | légitimité en dessous de laquelle une demande est refusée |
| `area` | [ouest, sud, est, nord] | degrés | cadre des unités élargi | cadre auquel sont découpés les territoires |
| `cyber` | table de camps | équipes | 2 par camp | nombre d'équipes cyber de chaque camp ; 0 : aucune |
| `side` | tableau `[[geopolitics.side]]` | — | — | niveaux, territoires et jauges des camps |
| `event` | tableau `[[geopolitics.event]]` | — | — | événements du scénario (chapitre 9) |

```toml
[geopolitics]
delay_h = 1
legitimacy_min = 35
area = [12.0, 52.0, 26.0, 58.0]
cyber = { blue = 2, red = 3 }
```

### 11.4.1 Les territoires

Chaque camp possède un territoire : par défaut, les terres des pays de ses unités qui sont dans son alliance (code `UK` lu comme `GB` ; l'Union européenne ne compte pas comme pays), découpées au cadre `area`. Les terres des autres pays du cadre sont **neutres** : une frappe y est un dépassement à tout niveau. `[[geopolitics.side]]` corrige ces territoires.

### 11.4.2 Les camps : `[[geopolitics.side]]`

| Clé | Type | Unité | Défaut | Rôle |
|---|---|---|---|---|
| `side` | chaîne | — | obligatoire | camp concerné |
| `level` | entier ou chaîne | 1 à 4 | `crise` (1) | niveau d'escalade autorisé au départ (noms au 9.2) |
| `add` | liste de codes ISO | — | — | pays ajoutés au territoire du camp (retirés à l'autre) |
| `remove` | liste de codes ISO | — | — | pays retirés du territoire du camp (ils deviennent neutres) |
| `polygon` | liste de polygones de [lon, lat] | degrés | — | zones ajoutées au territoire (zones occupées, par exemple), trois points au moins chacune |
| `legitimacy` | nombre | 0 à 100 | 60 | légitimité au départ |
| `opinion` | nombre | 0 à 100 | 60 | opinion nationale au départ |
| `cohesion` | nombre | 0 à 100 | 70 | cohésion de l'alliance au départ |

:::attention
La clé `polygon` s'écrit en **[longitude, latitude]**, à l'inverse de toutes les autres positions du fichier, et le cadre `area` en [ouest, sud, est, nord]. Depuis le lot M29, préférez `territory`, en [latitude, longitude] comme le reste du fichier, et `bounds = { south, west, north, east }` ; les clés anciennes gardent leur sens (4.3.6).
:::

```toml
# (extrait)
[[geopolitics.side]]
side = "blue"
level = "crise"
add = ["SE"]
legitimacy = 70

[[geopolitics.side]]
side = "red"
level = 2
opinion = 55
polygon = [[[22.0, 54.2], [23.0, 54.2], [23.0, 54.6], [22.0, 54.6]]]
```

Ici, la Suède compte dès le départ dans le territoire bleu, et le camp rouge, autorisé d'emblée au conflit limité, tient une zone de la trouée de Suwałki.

### 11.4.3 Le cyber

Chaque camp dispose de deux équipes cyber, sauf si `cyber` en donne un autre nombre ; 0 supprime le cyber d'un camp. Les opérations (reconnaissance, perturbation des réseaux, d'un radar, d'une base…) et leur détection sont décrites au volume 2 (9.1). Un camp IA mène des opérations cyber aux niveaux vétéran et expert.

Un camp IA ne dépasse jamais le niveau d'escalade autorisé : le moteur bride ses tirs. Il demande l'escalade selon son profil, le prudent jamais (volume 3, 8.7).

### 11.4.4 Messages du chargeur

| Message | Cause |
|---|---|
| `geopolitics: no unit and no area` | ni unité ni cadre |
| `geopolitics: area […]: [west, south, east, north]` | cadre mal ordonné |
| `geopolitics: side: unknown side "…"` | camp inconnu dans `[[geopolitics.side]]` |
| `geopolitics: …: level … (1 to 4, crise, conflit limité, conflit ouvert, frappes en profondeur)` | niveau inconnu |
| `geopolitics: …: no country "…" (ISO code, e.g. PL)` | pays inconnu dans `add` |
| `geopolitics: …: a polygon needs at least three points` | polygone trop court |
| `geopolitics: cyber: unknown side "…"` | camp inconnu dans `cyber` |

Les codes de `remove` ne sont pas vérifiés : un code mal écrit est sans effet. Comme pour l'espace, ces contrôles n'ont lieu qu'avec la géopolitique active (2.11).
