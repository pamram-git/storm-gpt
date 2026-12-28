# 6. Les missions dans le fichier

Une mission du scénario est un ordre permanent donné à des unités nommées, dès le départ ou après un délai : une patrouille aérienne au-dessus d'un golfe, une frappe sur un poste de commandement à T+30, une barrière anti-sous-marine, un ravitaillement continu d'une base. C'est l'outil principal pour scripter un camp sans IA, et pour réserver au scénario une partie des forces d'un camp IA.

Le volume 2 décrit ce que font les unités dans chaque type de mission (2.3 pour l'air, 2.4 pour le plan de vol, 3.6 pour la mer, 4.2 pour le sol). Ce chapitre décrit la table `[[mission]]` et ses compagnes : zones, points de route, liens, groupes de coordination.

## 6.1 Principe

Une mission a un **camp**, un **nom**, un **type**, presque toujours une **zone**, et des **unités** du camp. À la lecture du scénario, le moteur crée la mission, puis y affecte les unités, aussitôt ou au bout du délai `delay_min`. Une unité affectée suit sa mission jusqu'à ce que celle-ci s'achève (accomplie, échouée ou annulée) ; elle redevient alors libre.

Trois règles comptent pour le concepteur :

- une unité ne peut être que dans **une** mission à la fois ; citer la même unité dans deux missions la place dans la dernière qui l'affecte ;
- les unités d'une mission du scénario d'un camp IA sont **hors du plan de l'IA** tant que la mission dure (volume 3, 8.6) ;
- une mission sans unité est acceptée : elle attend qu'on lui en affecte en cours de simulation, ou qu'un enchaînement lui en donne (`take_units`, 6.7).

## 6.2 La table `[[mission]]`

:::fiche [[mission]]
**Rôle** : crée une mission d'un camp et y affecte des unités.
**Clés obligatoires** : `side`, `name`, `kind` ; selon le type : `zone` (ou `axis`), `lead`, `fallback`, `from`, `to`, `load`, `count`, `start`, `destination`, `line`, `supported`.
**Clés facultatives** : `units`, `alt`, `domains`, `depth_m`, `ratio`, `delay_min`, `after`, `after_on`, `after_delay_min`, `take_units`, `cancel_with`, `coord`, `objective`, `on_objective`, `flight_size`, `min_launch`, `tot_min`, `auto_loadout`, `continuous`, `refuel`, `relief_pool`, `loadout`, `waypoints`, `fuel_kg`, `repeat`, `spacing_m`, `sweep`, `channel`, `channel_width_m`, `route`, `axis`, `speed_kt`, `loss_pct`, `escorts`, `escort_jam`, `start_min`, `end_min`.
**Défauts** : `alt = 6000` ; `domains` surface et terre pour une frappe ; aucun délai ; liens, planification et logistique : ceux du camp ou aucun.
**Contrôles** : type connu, zone et clés propres au type présentes, unités et missions citées existantes et du même camp, valeurs positives (6.9).
**Voir aussi** : 2.8 (onglet Missions), volume 2 (2.3, 2.4, 2.6, 3.6, 4.2), volume 3 (8.6).
:::

| Clé | Type | Unité | Défaut | Rôle |
|---|---|---|---|---|
| `side` | chaîne | — | obligatoire | camp de la mission |
| `name` | chaîne | — | obligatoire | nom, cité par les autres missions |
| `kind` | chaîne | — | obligatoire | type de mission (6.2.1) |
| `zone` | zone (6.2.3) | — | selon le type | zone de la mission |
| `units` | liste de noms | — | aucune | unités affectées |
| `alt` | nombre | m | 6 000 | altitude des missions aériennes |
| `domains` | liste | — | `["surface", "terre"]` | milieux visés par une frappe |
| `lead` | chaîne | — | — | escorte : mission escortée |
| `fallback` | zone | — | — | freinage, couverture : zone de repli |
| `line` | deux points [lat, lon] | ° | — | couverture : ligne tenue |
| `depth_m` | nombre | m | 2 000 | couverture : profondeur surveillée de part et d'autre de la ligne |
| `ratio` | nombre | — | 3 | couverture : contacts ennemis par unité qui déclenchent le repli |
| `supported` | chaîne | — | — | soutien : mission soutenue |
| `from`, `to` | chaînes | — | — | ravitaillement : bases de départ et d'arrivée |
| `load` | liste de `{ weapon, count }` | — | — | ravitaillement : chargement par rotation |
| `fuel_kg` | nombre | kg | — | ravitaillement : carburant chargé par rotation |
| `repeat` | booléen | — | `false` | ravitaillement : rotations jusqu'à annulation |
| `delay_min` | nombre | min | 0 | délai avant l'affectation des unités |
| `after`, `after_on`, `after_delay_min`, `take_units` | 6.7 | — | — | enchaînement |
| `cancel_with` | chaîne | — | — | annulation liée |
| `coord` | chaîne | — | — | groupe de coordination |
| `objective`, `on_objective` | 6.7.3 | — | — | objectif auquel la mission concourt |
| `flight_size`, `min_launch`, `tot_min` | 6.3.3 | — | — | planification des départs |
| `axis`, `speed_kt`, `start_min`, `end_min` | 6.3.4 | — | — | soutien électronique : axe, vitesse, mise en marche des brouilleurs, fin |
| `auto_loadout`, `continuous`, `refuel`, `relief_pool`, `loadout` | 6.8 | — | réglage du camp | logistique aérienne de la mission |
| `waypoints` | tableau de points (6.4) | — | plan généré | plan de vol |
| `count`, `spacing_m` | 6.6.1 | —, m | —, 150 | minage : nombre de mines, espacement |
| `sweep`, `channel`, `channel_width_m` | 6.6.2 | —, °, m | `false` | déminage : dragage, chenal à fouiller |
| `start`, `destination`, `route`, `speed_kt`, `loss_pct`, `escorts` | 6.6.3 | ° , nœuds, % | —, —, aucun, 10, 50, aucun | convoyage |

Notez que l'altitude d'une mission s'écrit `alt`, et non `alt_m` comme pour une unité ou un point de route.

### 6.2.1 Les types de mission

| `kind` (formes admises) | Mission | Zone | Clés propres |
|---|---|---|---|
| `patrouille-aerienne`, `cap` | patrouille aérienne | obligatoire | `alt` |
| `balayage`, `sweep` | balayage | obligatoire | `alt` |
| `frappe`, `strike` | frappe | obligatoire | `alt`, `domains` |
| `escorte`, `escort` | escorte d'une autre mission | aucune | `lead` (obligatoire) ; `escort_jam` (alias `brouillage`) : brouillage d'accompagnement, volume 2, 2.4.6 |
| `suppression`, `sead` | suppression des défenses | obligatoire | `alt` |
| `guet-aerien`, `guet-aérien`, `aew` | guet aérien (hippodrome de l'avion de guet) | obligatoire | `alt` |
| `ravitailleur`, `ravitaillement-en-vol`, `tanker`, `aar` | ravitaillement en vol (hippodrome du ravitailleur) | obligatoire | `alt` |
| `soutien-electronique`, `soutien-électronique`, `ew-support`, `ews` | soutien électronique (hippodrome de brouillage) | `zone` ou `axis` | `alt`, `axis`, `speed_kt`, `start_min`, `end_min` |
| `reconnaissance`, `recon` | reconnaissance | obligatoire | — |
| `patrouille-navale` | patrouille de surface | obligatoire | — |
| `anti-sous-marine`, `asw` | patrouille anti-sous-marine | obligatoire | — |
| `attaque`, `attack` | attaque terrestre | obligatoire | — |
| `defense`, `défense`, `defend` | défense terrestre | obligatoire | — |
| `freinage`, `delay` | action retardatrice | obligatoire | `fallback` (obligatoire) |
| `couverture`, `screen` | couverture sur une ligne | aucune | `line`, `fallback` (obligatoires), `depth_m`, `ratio` |
| `soutien`, `appui`, `support` | soutien par l'artillerie d'une autre mission | aucune | `supported` (obligatoire) |
| `ravitaillement`, `resupply` | ravitaillement d'une base par avion | aucune | `from`, `to`, `load`, `repeat` |
| `minage`, `mine-laying` | pose d'un champ de mines | obligatoire | `count` (obligatoire), `spacing_m` |
| `deminage`, `déminage`, `mine-clearance`, `mcm` | fouille d'une zone ou d'un chenal | obligatoire, ou `channel` | `sweep`, `channel`, `channel_width_m` |
| `convoi`, `convoyage`, `convoy` | convoi d'un point à un autre | aucune | `start`, `destination` (obligatoires), `route`, `speed_kt`, `loss_pct`, `escorts` |

L'éditeur écrit la forme française ; il affiche une forme anglaise lue dans un fichier sous son nom français, et la garde telle quelle tant qu'on ne change pas le type.

**Milieux d'une frappe.** `domains` liste les milieux des cibles : `air`, `surface`, `sous-marin` (ou `subsurface`), `terre` (ou `land`). Sans la clé, une frappe vise la surface et la terre. L'éditeur propose les quatre milieux.

**L'escorte** n'a pas de zone : elle suit la mission désignée par `lead`, qui doit être écrite **avant** elle dans le fichier. De même, la mission désignée par `supported` d'un soutien doit être écrite avant lui.

### 6.2.2 Le délai : `delay_min`

`delay_min` retarde l'**affectation** des unités : la mission existe dès le début, mais ses unités ne la reçoivent qu'au bout du délai. Un aéronef rattaché à une base attend au sol jusque-là. Les unités d'un camp IA sont libres pendant ce délai : l'IA peut les employer à ses propres missions, avant que l'affectation du scénario les reprenne (volume 3, 8.6.1). Pour réserver une unité à une mission future, préférez un enchaînement sur une mission déjà active (6.7.1).

### 6.2.3 Les zones

Les zones des missions (`zone`, `fallback`) et des objectifs (`zone`) partagent la même forme : un **cercle** ou un **polygone**.

:::fiche Zone
**Rôle** : décrit la zone d'une mission ou d'un objectif, ou la zone de repli d'un freinage.
**Clés obligatoires** : aucune ; donnez un cercle (`lat`, `lon`, `radius_km`) ou un polygone (`polygon`).
**Clés facultatives** : `lat`, `lon`, `radius_km`, `polygon`.
**Défauts** : `lat`, `lon` et `radius_km` valent 0.
**Contrôles** : aucun sur les valeurs ; une zone absente là où elle est obligatoire donne `… : zone needed`.
**Voir aussi** : 2.7 (tracé dans l'éditeur), 10.2.
:::

| Clé | Type | Unité | Rôle |
|---|---|---|---|
| `lat`, `lon` | nombres | degrés | centre du cercle |
| `radius_km` | nombre | km | rayon du cercle |
| `polygon` | liste de [lat, lon] | degrés | coins du polygone, au moins trois, dans l'ordre |

Un polygone de trois coins ou plus remplace le cercle : le moteur en déduit le plus petit cercle qui le contient (au moins 500 m de rayon), dont l'IA et la plupart des missions se servent pour planifier, et juge sur le polygone exact ce qui doit l'être : objectifs, frappes et reconnaissances, patrouilles navales qui vont de coin en coin. L'éditeur écrit aussi le centre et le rayon d'une zone en polygone ; ils sont informatifs.

```toml
# (extrait)
zone = { lat = 54.616, lon = 33.525, radius_km = 10 }
```

```toml
# (extrait)
[[mission]]
side = "blue"
name = "CAP Golfe"
kind = "patrouille-aerienne"
units = ["Jastrząb 1", "Jastrząb 2"]
alt = 6000

[mission.zone]
polygon = [[54.5, 18.85], [54.85, 18.9], [54.85, 19.5], [54.5, 19.45]]
```

:::attention
Le chargeur refuse une zone de rayon nul (ou oublié) et un polygone de moins de trois points ainsi qu'un point hors du globe. Seul le repli (`fallback`) d'un freinage peut être un simple point.
:::

## 6.3 Les missions aériennes

### 6.3.1 Patrouilles, balayages, guet et ravitaillement en vol

Une **patrouille aérienne** tient un hippodrome au-dessus de sa zone, à son altitude, jusqu'au niveau de carburant de retour de chaque avion ; un **balayage** passe ses avions en armes libres et tient la zone vingt minutes. Le **guet aérien** et le **ravitaillement en vol** placent un avion de guet ou un ravitailleur sur un hippodrome au-dessus de la zone. Ces quatre missions ont une **station** : leurs points de route peuvent la redessiner (6.4), et la patrouille, le guet et le ravitaillement en vol peuvent être tenus en **patrouille continue** (6.8).

```toml
# (extrait)
[[mission]]
side = "blue"
name = "CAP couloir"
kind = "patrouille-aerienne"
units = ["Jastrząb 1", "Jastrząb 2", "Jastrząb 3", "Jastrząb 4"]
zone = { lat = 54.15, lon = 22.8, radius_km = 40 }
alt = 8000
```

### 6.3.2 Frappes, suppressions et escortes

Une **frappe** vole vers le centre de sa zone et tire sur les cibles des milieux visés que connaît l'image tactique de son camp ; une **suppression des défenses** fait de même contre les radars et les défenses sol-air ; une **escorte** accompagne la mission désignée par `lead`. Les cibles planifiées (5.9) sont connues dès le départ : une frappe peut les viser dès la première minute.

Une escorte peut aussi faire du **brouillage d'accompagnement** avec la clé `escort_jam = true` (alias `brouillage`) : chaque avion de l'escorte qui porte un brouilleur radar l'allume dès qu'un avion en vol de la mission escortée entre dans une défense aérienne connue de l'image tactique du camp (portée du type identifié, ou portée supposée, plus 20 km), et l'éteint quand aucun n'y est plus. Sans brouilleur radar, la clé est sans effet pour cet avion. Un brouilleur allumé signale l'avion aux détecteurs de radar ennemis (volume 2, 2.4.6). La clé vaut `false` par défaut ; sur une mission qui n'est pas une escorte, elle fait échouer le chargement (6.9).

```toml
# (extrait)
[[mission]]
side = "blue"
name = "Frappe PC"
kind = "frappe"
domains = ["terre"]
zone = { lat = 44.616, lon = 33.525, radius_km = 10 }
units = ["Fencer 1", "Fencer 2"]
alt = 300
delay_min = 30

[[mission]]
side = "blue"
name = "Escorte frappe"
kind = "escorte"
lead = "Frappe PC"
escort_jam = true
units = ["Fulcrum 1", "Fulcrum 2"]
delay_min = 30
```

La frappe ne tire que sur les cibles qui sont dans sa zone, cibles planifiées d'abord ; une suppression vise d'abord les radars en émission de sa zone (volume 2, 2.3.6). Tracez donc la zone autour des cibles voulues, sans la faire trop petite pour l'erreur des pistes (une marge de 500 m est admise).

**Tir à distance de sécurité.** Une frappe peut tirer depuis une **ligne de largage**, un cercle autour du centre de sa zone, sans y entrer (volume 2, 2.3.7) :

| Clé | Type | Défaut | Rôle |
|---|---|---|---|
| `standoff` | booléen | `false` | active le tir à distance de sécurité (frappe seulement) |
| `release_distance_km` | nombre, km | obligatoire avec `standoff` | rayon de la ligne de largage autour du centre de la zone |
| `munition_transit_min` | nombre, min | 0 | durée de vol des munitions : avec une heure sur l'objectif (`tot_min` ou groupe de coordination), les avions larguent cette durée avant elle |
| `release_policy` | chaîne | `"strict"` | règle de largage ; seule `"strict"` existe : une fenêtre de tir sur la ligne, puis le retour sans la franchir |

Les trois dernières clés exigent `standoff = true`. Choisissez la distance en deçà de la portée des armes de vos avions contre les cibles de la zone : le moteur ne la vérifie pas.

```toml
# (extrait)
[[mission]]
side = "blue"
name = "Frappe à distance"
kind = "frappe"
domains = ["terre"]
zone = { lat = 54.70, lon = 20.51, radius_km = 5 }
units = ["Rafale 1", "Rafale 2"]
alt = 9000
tot_min = 60
standoff = true
release_distance_km = 150
munition_transit_min = 12
```

### 6.3.3 Planification des départs

| Clé | Type | Défaut | Rôle |
|---|---|---|---|
| `flight_size` | entier, 0 à 255 | 0 (pas de patrouilles) | les avions partent par patrouilles de cette taille, quand tous les membres sont prêts |
| `min_launch` | entier, 0 à 255 | 0 (pas de seuil) | aucun avion ne décolle avant que ce nombre soit prêt |
| `tot_min` | nombre, min | — | heure sur l'objectif, en minutes après le début (frappe et suppression seulement) |

Avec `tot_min`, chaque avion décolle à l'heure calculée à rebours depuis sa distance, pour atteindre le bord de la zone à l'heure ; un avion qui ne peut pas arriver à temps part aussitôt et la mission est signalée en retard (volume 2, 2.3.3). L'heure d'un groupe de coordination (6.7.2) prime sur celle de la mission. `tot_min` sur une mission qui n'est ni une frappe ni une suppression fait échouer le chargement.

:::attention
Le chargeur ne compare pas `min_launch` au nombre d'unités de la mission : un seuil supérieur au nombre d'avions affectés empêche la mission de jamais partir. L'éditeur le signale ; le fichier, non.
:::

### 6.3.4 Soutien électronique

Un **soutien électronique** place des avions de brouillage sur un hippodrome, à travers sa zone ou le long d'un axe, et met en marche leurs brouilleurs radar et communications (volume 2, 2.3.2). Il a une **station** : ses points de route peuvent la redessiner (6.4), et il peut être tenu en **patrouille continue** (6.8).

| Clé | Type | Unité | Défaut | Rôle |
|---|---|---|---|---|
| `axis` | deux points `[lat, lon]` | degrés | — | axe de l'hippodrome, à la place de `zone` ; 10 km au moins |
| `speed_kt` | nombre | kt | vitesse de patrouille | vitesse sur l'hippodrome |
| `start_min` | nombre | min | — | mise en marche des brouilleurs, en minutes après le début |
| `end_min` | nombre | min | — | fin de la mission, en minutes après le début |

Sans `start_min`, les brouilleurs se mettent en marche quand une mission liée est engagée : une mission du même groupe de coordination (`coord`, 6.7) ou liée par `cancel_with` dans un sens ou dans l'autre ; sans mission liée, dès l'arrivée sur l'hippodrome. Sans `end_min`, la mission s'achève quand toutes ses missions liées sont terminées, ou à son annulation. Ces quatre clés sur un autre type de mission font échouer le chargement.

```toml
# (extrait)
[[mission]]
side = "blue"
name = "Brouillage axe nord"
kind = "soutien-electronique"
axis = [[44.90, 33.20], [44.90, 33.90]]
alt = 9000
speed_kt = 300
coord = "Raid nord"
units = ["Growler 1"]

[[mission]]
side = "blue"
name = "Frappe nord"
kind = "frappe"
zone = { lat = 44.616, lon = 33.525, radius_km = 10 }
coord = "Raid nord"
units = ["Fencer 1", "Fencer 2"]
```

## 6.4 Les points de route : `[[mission.waypoints]]`

Les points de route redessinent le **plan de vol** d'une mission aérienne. Sans eux, le moteur génère le plan : départ de la base, transit direct, objectif (centre de la zone) ou station, retour. Avec eux, vous imposez un cheminement : contournement d'une défense, point initial avant l'attaque, dégagement par la mer.

:::fiche [[mission.waypoints]]
**Rôle** : points de route du plan de vol d'une mission aérienne, dans l'ordre de vol.
**Clés obligatoires** : `lat`, `lon`.
**Clés facultatives** : `kind`, `alt_m`, `speed_kt`.
**Défauts** : `kind = "transit"` ; altitude de la mission ; vitesse de transit (250 m/s, soit environ 486 kt), ou vitesse de patrouille sur un point de station.
**Contrôles** : type de mission permis, type de point connu, ordre des points, coordonnées sur le globe, vitesse et altitude positives, trente points au plus (6.9).
**Voir aussi** : volume 2 (2.4, plan de vol).
:::

| Clé | Type | Unité | Valeurs | Rôle |
|---|---|---|---|---|
| `lat`, `lon` | nombres | degrés | latitude −90 à 90, longitude −180 à 180 | position du point |
| `kind` | chaîne | — | `transit` ; `ip` (`initial`, `pi`, `point-initial`) ; `station` (`hippodrome`, `racetrack`) ; `egress` (`sortie`, `degagement`, `dégagement`) | rôle du point |
| `alt_m` | nombre | m | positif ou nul | altitude de la branche qui part de ce point |
| `speed_kt` | nombre | kt | positif | vitesse de la branche qui part de ce point |

**Missions permises.** Patrouille aérienne, balayage, frappe, suppression des défenses, reconnaissance, guet aérien et ravitaillement en vol. L'escorte suit sa mission et n'a pas de plan propre ; le ravitaillement de base ignore les points de route.

**Ordre des points.** Le plan se compose ainsi :

1. le départ, calculé par le moteur ;
2. les points `transit` et `ip`, dans l'ordre écrit ;
3. l'objectif : le centre de la zone pour une frappe, une suppression ou une reconnaissance ; pour une mission à station, les points `station` s'il y en a (ils remplacent l'hippodrome généré), sinon l'hippodrome généré ;
4. les points `egress`, dans l'ordre écrit ;
5. le retour, calculé par le moteur.

Un point `transit` ou `ip` écrit après un point `station` ou `egress` fait échouer le chargement. Les points `station` ne sont permis que pour les missions à station (patrouille, balayage, guet, ravitaillement en vol). Le plan complet, objectif compris, compte au plus trente points.

```toml
[[mission]]
side = "blue"
name = "Frappe par la mer"
kind = "frappe"
domains = ["terre"]
zone = { lat = 54.72, lon = 20.6, radius_km = 15 }
units = ["Rafale 1", "Rafale 2"]
alt = 9000

[[mission.waypoints]]
lat = 55.40
lon = 19.20

[[mission.waypoints]]
lat = 55.05
lon = 19.95
kind = "ip"
alt_m = 150
speed_kt = 480

[[mission.waypoints]]
lat = 55.30
lon = 20.90
kind = "egress"
alt_m = 150
```

Dans cet exemple, les Rafale gagnent la mer au nord, descendent à 150 m au point initial, frappent la zone, puis dégagent vers le nord-est à basse altitude avant de rentrer.

## 6.5 Le ravitaillement des bases

Une mission de **ravitaillement** fait voler des avions de transport entre deux bases du scénario : ils chargent à la base de départ, livrent à la base d'arrivée, et recommencent si `repeat` est vrai. Ce qu'ils livrent alimente le stock de la base d'arrivée, où réarment les avions qui y sont rattachés.

| Clé | Type | Rôle |
|---|---|---|
| `from` | chaîne | base de départ (nom d'un `[[base]]`), obligatoire |
| `to` | chaîne | base d'arrivée, obligatoire et différente de la base de départ |
| `load` | liste de `{ weapon, count }` | chargement par rotation ; au moins une arme en nombre non nul, ou `fuel_kg` |
| `fuel_kg` | nombre (kg) | carburant chargé par rotation, pris sur le stock de carburant de la base de départ (`fuel_kg` de son `[[base]]`) et versé à celui de la base d'arrivée, comme la ligne « Carburant (kg) » du formulaire du joueur |
| `repeat` | booléen | `true` : rotations jusqu'à annulation ; `false` (défaut) : une seule rotation |
| `units` | liste de noms | avions de transport affectés |

Le chargement se prend dans le stock de la base de départ : écrivez un stock à cette base (5.5). Un avion de transport emporte jusqu'à sa charge utile publiée. Le ravitaillement n'a ni zone ni altitude, et ignore les points de route et les réglages de logistique aérienne.

Un avion dérouté (piste de sa destination hors service, volume 2, 2.2.2) attend sur la piste de déroutement, cargaison à bord, puis repart vers sa destination dès qu'elle est remise en service, et sa mission continue ; chargé, il ne décolle pas tant que sa destination est fermée. Un avion qui porte des unités avec un point de largage (`airdrop_at`) passe d'abord au-dessus de ce point (volume 2, 4.7.5).

```toml
# (extrait)
[[mission]]
side = "blue"
name = "Ravitaillement Malbork"
kind = "ravitaillement"
units = ["Hercules 1", "Hercules 2"]
from = "Łask"
to = "Malbork"
load = [{ weapon = "dbs:munition:aim-120c", count = 40 }, { weapon = "dbs:munition:gbu-38", count = 30 }]
repeat = true
```

## 6.6 Missions navales et terrestres

| Type | Ce que font les unités | Voir |
|---|---|---|
| patrouille de surface | les navires patrouillent la zone (d'un coin à l'autre si elle est en polygone) ; un chasseur de mines y cherche les mines | volume 2, 3.6 et 3.5.6 |
| anti-sous-marine | navires, sous-marins et aéronefs de lutte anti-sous-marine fouillent la zone | volume 2, 3.6 |
| attaque | les unités terrestres attaquent la zone | volume 2, 4.2 |
| défense | les unités défendent la zone | volume 2, 4.2 |
| freinage | les unités retardent l'ennemi dans la zone, puis se replient vers le centre de la zone de repli (`fallback`) | volume 2, 4.2 |
| reconnaissance | les unités reconnaissent la zone ; un aéronef de reconnaissance peut recevoir des points de route | volume 2, 2.3 et 4.2 |
| couverture | les unités terrestres tiennent des postes le long de la ligne, signalent les contacts et se replient vers `fallback` quand le rapport de forces local devient défavorable | volume 1, 9.1.1 |
| soutien | l'artillerie tire d'abord pour les unités de la mission soutenue, puis pour les autres unités terrestres du camp, dans les règles d'engagement en vigueur | volume 1, 9.1.1 |

La zone de repli d'un freinage s'écrit comme une zone, mais seul son centre compte :

```toml
# (extrait)
[[mission]]
side = "red"
name = "Freinage sur la Szeszupa"
kind = "freinage"
zone = { lat = 54.35, lon = 22.70, radius_km = 8 }
fallback = { lat = 54.45, lon = 22.40 }
units = ["Leopard 1", "Leopard 2"]
```

Une couverture et le soutien d'une défense :

```toml
# (extrait)
[[mission]]
side = "blue"
name = "Défense de Gołdap"
kind = "defense"
zone = { lat = 54.31, lon = 22.30, radius_km = 3 }
units = ["Leopard 1", "Leopard 2"]

[[mission]]
side = "blue"
name = "Couverture nord"
kind = "couverture"
line = [[54.40, 22.15], [54.40, 22.45]]
fallback = { lat = 54.33, lon = 22.30 }
depth_m = 3000
ratio = 3
units = ["Rosomak 1", "Rosomak 2", "Rosomak 3"]

[[mission]]
side = "blue"
name = "Soutien Gołdap"
kind = "soutien"
supported = "Défense de Gołdap"
units = ["Krab 1", "Krab 2"]
```

Les unités d'une couverture doivent être terrestres, celles d'un soutien porter une artillerie de campagne ou un lance-roquettes (arme à tir indirect de 100 km de portée au plus). Une couverture n'a pas de `zone` ; un soutien non plus.

### 6.6.1 Minage

Les poseurs de la mission (navires, sous-marins ou aéronefs portant des mines) se partagent un champ de `count` mines (1 à 10 000) posées dans la zone, une tous les `spacing_m` mètres (50 à 2 000 ; 150 par défaut). La mission est réussie quand le champ est posé, échouée quand tous ses poseurs ont fini sans l'atteindre (mines épuisées, fond inadapté, poseurs perdus). Voir volume 2, 3.5.8.

```toml
# (extrait)
[[mission]]
side = "red"
name = "Barrage du détroit"
kind = "minage"
zone = { lat = 55.10, lon = 18.20, radius_km = 2 }
count = 24
spacing_m = 200
units = ["Poseur 1", "Poseur 2"]
```

### 6.6.2 Déminage

Les chasseurs de mines de la mission fouillent la zone bande après bande, en chasse (par défaut) ou en dragage (`sweep = true`), puis neutralisent les mines connues qui y restent. Au lieu d'une zone, un **chenal** se décrit par sa ligne médiane (`channel`, au moins deux points [lat, lon]) et sa largeur (`channel_width_m`, 100 à 20 000 m) ; la zone et le chenal s'excluent. La mission est réussie quand la zone (ou le chenal) est fouillée et qu'aucune mine connue n'y reste. Voir volume 2, 3.5.8.

```toml
# (extrait)
[[mission]]
side = "blue"
name = "Chenal d'accès"
kind = "deminage"
channel = [[54.60, 18.70], [54.75, 18.90]]
channel_width_m = 800
units = ["Chasseur 1", "Chasseur 2"]
```

### 6.6.3 Convoyage

Les navires de la mission se rassemblent au point `start`, puis font route vers `destination` par les points de `route` (facultatifs, [lat, lon]) à la vitesse commune `speed_kt` (1 à 40 nœuds, 10 par défaut ; plus bas si un navire est plus lent). Les escorteurs sont les unités citées dans `escorts`, qui doivent aussi figurer dans `units` ; sans `escorts`, ce sont les navires armés qui ne portent pas de cargaison. La mission est réussie quand les navires du convoi encore à flot sont arrivés, échouée dès que la part des navires perdus dépasse `loss_pct` (0 à 100 ; 50 par défaut). Voir volume 2, 3.6.4.

```toml
# (extrait)
[[mission]]
side = "blue"
name = "Convoi Gdynia"
kind = "convoi"
start = { lat = 55.40, lon = 16.80 }
destination = { lat = 54.55, lon = 18.60 }
route = [[55.20, 17.60]]
speed_kt = 12
loss_pct = 34
units = ["Cargo 1", "Cargo 2", "Cargo 3", "Frégate 1"]
escorts = ["Frégate 1"]
```

## 6.7 Enchaînements et coordination

### 6.7.1 Les liens d'une mission

| Clé | Type | Défaut | Rôle |
|---|---|---|---|
| `after` | chaîne | — | mission du même camp que celle-ci attend |
| `after_on` | chaîne | `done` | condition : `done` (`reussie`, `réussie`) accomplie ; `failed` (`echouee`, `échouée`) échouée ; `ended` (`terminee`, `terminée`) terminée, accomplie ou échouée |
| `after_delay_min` | nombre, min | 0 | délai après la condition |
| `take_units` | booléen | `false` | reprendre les unités que l'autre mission avait à sa fin |
| `cancel_with` | chaîne | — | la mission est annulée si celle-ci échoue ou est annulée |
| `coord` | chaîne | — | groupe de coordination : frappes et suppressions d'un même groupe partagent une heure sur l'objectif |

**L'enchaînement.** Une mission qui a `after` reste **en attente** jusqu'à ce que la mission désignée remplisse la condition, puis le délai. Ses unités sont tenues pendant l'attente : un avion au sol à sa base, une autre unité sur place. Avec `take_units`, les unités encore vivantes de la mission précédente la rejoignent : une mission enchaînée peut ainsi n'avoir aucune unité propre. `after_on`, `after_delay_min` et `take_units` n'ont de sens qu'avec `after` ; écrits seuls, ils font échouer le chargement.

**L'annulation liée.** Une mission qui a `cancel_with` est annulée si la mission désignée échoue ou est annulée : une escorte annulée avec sa frappe, une frappe annulée avec sa suppression.

Les missions citées par `after` et `cancel_with` peuvent être écrites n'importe où dans le fichier, mais doivent être **du même camp**. Une chaîne qui revient sur la mission elle-même (A après B, B après A) est refusée.

### 6.7.2 Les groupes de coordination : `[[coord_group]]`

Les missions qui portent le même `coord` dans un même camp forment un **groupe de coordination** : leurs avions qui partent ensemble partagent une heure sur l'objectif. Le groupe existe dès qu'une mission le nomme. La table `[[coord_group]]` lui fixe une heure sur l'objectif choisie.

:::fiche [[coord_group]]
**Rôle** : fixe l'heure sur l'objectif d'un groupe de coordination d'un camp.
**Clés obligatoires** : `side`, `name`, `tot_min`.
**Clés facultatives** : aucune.
**Défauts** : aucun.
**Contrôles** : camp connu, nom non vide (`coord_group …: name needed`), heure positive (`coord_group …: tot_min must not be negative`).
**Voir aussi** : 2.8.4, volume 2 (2.3.3).
:::

| Clé | Type | Unité | Rôle |
|---|---|---|---|
| `side` | chaîne | — | camp du groupe |
| `name` | chaîne | — | nom du groupe, tel que les missions le citent dans `coord` |
| `tot_min` | nombre | min | heure sur l'objectif, en minutes après le début |

L'heure du groupe prime sur l'heure propre (`tot_min`) de ses missions. Un groupe qu'aucune mission ne nomme est accepté par le chargeur, sans effet ; l'éditeur le signale.

Voici un raid complet, tel que le conseille le volume 2 : la suppression part à l'heure du groupe, la frappe la suit dans le même groupe, l'escorte attend la frappe et tombe avec elle.

```toml
# (extrait)
[[mission]]
side = "blue"
name = "SEAD Kaliningrad"
kind = "suppression"
zone = { lat = 54.7, lon = 20.8, radius_km = 40 }
units = ["Viper 1", "Viper 2", "Viper 3", "Viper 4"]
alt = 8000
coord = "Raid nord"

[[mission]]
side = "blue"
name = "Frappe S-400"
kind = "frappe"
domains = ["terre"]
zone = { lat = 54.72, lon = 20.6, radius_km = 15 }
units = ["Lightning 1", "Lightning 2", "Lightning 3", "Lightning 4"]
alt = 10000
coord = "Raid nord"
cancel_with = "SEAD Kaliningrad"
flight_size = 2
min_launch = 4

[[mission]]
side = "blue"
name = "Escorte du raid"
kind = "escorte"
lead = "Frappe S-400"
units = ["Lightning 5", "Lightning 6"]
cancel_with = "Frappe S-400"

[[coord_group]]
side = "blue"
name = "Raid nord"
tot_min = 75
```

### 6.7.3 L'objectif d'une mission

| Clé | Type | Défaut | Rôle |
|---|---|---|---|
| `objective` | chaîne | — | nom d'un objectif (`[[objective]]`, chapitre 10) du même camp auquel la mission concourt |
| `on_objective` | chaîne | `continue` | ce que fait la mission une fois l'objectif tranché : `continue` (`continuer`) elle se poursuit ; `stop` (`arreter`, `arrêter`) elle s'arrête |

Une mission rattachée figure sous son objectif dans la fenêtre Missions et objectifs. Avec `on_objective = "stop"`, elle se termine dès que l'objectif est tranché : **accomplie** s'il est atteint, **annulée** s'il a échoué ; ses avions rentrent, ses autres unités s'arrêtent, et le journal le note. Un objectif **tenir** ou **interdire** est atteint après avoir tenu une heure sans interruption ; tout objectif d'une phase dépassée compte comme atteint ; **protéger** n'échoue qu'à la perte d'une unité protégée et n'est atteint qu'au passage de sa phase. Une mission accomplie sur son objectif déclenche les enchaînements qui l'attendent (6.7.1).

L'objectif est cherché par son nom parmi ceux du camp de la mission ; un nom inconnu, une valeur inconnue de `on_objective` ou `on_objective` sans `objective` font échouer le chargement.

```toml
[[mission]]
side = "red"
name = "Balayage du couloir"
kind = "balayage"
zone = { lat = 54.2, lon = 22.9, radius_km = 40 }
objective = "Prendre le couloir de Suwałki"
on_objective = "stop"
```

Les missions que l'IA crée en cours de simulation se rattachent d'elles-mêmes à l'objectif de leur camp le plus proche de leur zone (à moins de 30 km de son bord) et se poursuivent une fois l'objectif tranché.

## 6.8 La logistique aérienne d'une mission

Cinq clés règlent, pour une seule mission, les comportements de logistique aérienne que le camp règle par `[[air_logistics]]` (7.3). Une clé absente laisse s'appliquer le réglage du camp ; une clé présente l'emporte sur lui, y compris face à la doctrine d'un camp IA (volume 3, 8.5.6).

| Clé | Type | Rôle |
|---|---|---|
| `auto_loadout` | booléen | au réarmement, l'avion prend la configuration publiée qui convient à la mission |
| `continuous` | booléen | patrouille continue : la moitié des avions tient la station, les autres relèvent chacun avant son niveau de retour (patrouille aérienne, guet aérien, ravitaillement en vol) |
| `refuel` | booléen | un avion à court de carburant rejoint un ravitailleur en station plutôt que de rentrer |
| `relief_pool` | booléen | une patrouille continue sans avion de réserve prélève un avion du même type, sans mission, sur la même base |
| `loadout` | chaîne | configuration publiée imposée aux avions de la mission, par sa clé ou une partie de son nom |

`loadout` cherche la configuration parmi celles des plateformes des avions de la mission, sans tenir compte des majuscules ; les avions dont la plateforme ne l'a pas gardent leur choix. Si aucun avion de la mission n'a de configuration correspondante, le chargement échoue. L'éditeur règle ces clés dans la rubrique Logistique aérienne de la mission, sauf `relief_pool`, qui ne s'écrit que dans le fichier. `relief` ou `continuous_cap` sont acceptés pour `continuous`, `aar` ou `air_refuel` pour `refuel` (noms du camp et des doctrines).

```toml
# (extrait)
[[mission]]
side = "blue"
name = "Guet Baltique"
kind = "guet-aerien"
zone = { lat = 55.0, lon = 18.0, radius_km = 30 }
units = ["Sentry 1", "Sentry 2"]
alt = 9000
continuous = true
relief_pool = false
```

Le volume 2 (2.6) décrit ces comportements en détail.

**Avions voulus en station** : la clé `on_station` (entier, `en_station` accepté) dit combien d'avions le concepteur veut en station à la fois pour une mission à station (patrouille, guet aérien, ravitaillement en vol). STORM Editor la règle avec les boutons − et + de la rubrique « On station » et en déduit le nombre d'avions à affecter ; l'éditeur intégré la règle dans le champ **Avions voulus en station** de la mission (2.8) ; STORM l'affiche dans la fenêtre Missions, à côté du nombre que la simulation tient réellement en station (la moitié des avions avec la patrouille continue, tous sans). Elle n'ordonne rien : c'est le nombre d'avions affectés, avec ou sans patrouille continue, qui décide.

```toml
# (extrait)
[[mission]]
side = "blue"
name = "CAP Gotland"
kind = "patrouille-aerienne"
zone = { lat = 57.3, lon = 18.6, radius_km = 40 }
units = ["Gripen 1", "Gripen 2", "Gripen 3", "Gripen 4"]
alt = 9000
continuous = true
on_station = 2
```

## 6.9 Messages du chargeur

Tous les messages de mission commencent par `mission` suivi du nom de la mission.

| Message | Cause |
|---|---|
| `mission …: unknown side "…"` | camp inconnu |
| `mission …: unknown kind "…"` | type inconnu (voir 6.2.1) |
| `mission …: zone needed` | zone absente pour un type qui l'exige |
| `mission …: lead must name an earlier mission` | escorte sans `lead`, ou mission escortée écrite plus bas ou inexistante |
| `mission …: fallback needed` | freinage ou couverture sans zone de repli |
| `mission …: count needed (mines of the field)`, `mission …: count … (1 to 10000)` | minage sans nombre de mines, ou nombre hors limites |
| `mission …: spacing_m … (50 to 2000)` | espacement hors limites |
| `mission …: a zone or a channel, not both`, `mission …: a channel needs at least 2 points [lat, lon]`, `mission …: channel_width_m needed`, `mission …: channel_width_m … (100 to 20000)` | chenal de déminage mal décrit |
| `mission …: start needed`, `mission …: destination needed` | convoi sans point de rassemblement ou sans destination |
| `mission …: speed_kt … (1 to 40)`, `mission …: loss_pct … (0 to 100)`, `mission …: route point … outside the globe` | convoi : vitesse, seuil ou point d'itinéraire hors limites |
| `mission …: escort "…" is not a unit of the mission` | escorteur absent de `units` |
| `mission …: escort_jam is for escort missions` | clé `escort_jam` (ou `brouillage`) sur une mission qui n'est pas une escorte |
| `mission …: missing release_distance_km` | `standoff = true` sans distance de largage |
| `mission …: standoff requires a strike mission` | `standoff` sur une mission qui n'est pas une frappe |
| `mission …: invalid release distance` | distance de largage nulle ou négative |
| `mission …: only strict release_policy is supported` | `release_policy` autre que `"strict"` |
| `mission …: invalid munition_transit_min` | durée de vol des munitions négative ou démesurée |
| `mission …: release settings require standoff = true` | `release_distance_km`, `release_policy` ou `munition_transit_min` sans `standoff = true` |
| `mission …: keys of another kind of mission (…)` | clé propre à un autre type de mission navale |
| `mission …: air keys and waypoints are not for a naval mission` | logistique aérienne ou points de route sur une mission navale |
| `mission …: line needs 2 points [lat, lon] (… given)` | couverture sans ligne, ou ligne qui n'a pas exactement deux points |
| `mission …: a screen holds a line …, not a zone` | couverture avec une `zone` |
| `mission …: screen: line of … km (0.2 to 100 km)` | ligne de couverture trop courte ou trop longue |
| `mission …: depth_m …`, `mission …: ratio …` | profondeur hors de 0 à 20 000 m, rapport hors de 0,5 à 20 |
| `mission …: line, depth_m and ratio are for a screen (couverture)` | clé de couverture sur un autre type |
| `mission …: supported needed …`, `mission …: supported must name an earlier mission` | soutien sans mission soutenue, ou mission écrite plus bas ou inexistante |
| `mission …: support: mission … is a support mission itself` | soutien d'un autre soutien |
| `mission …: supported is for a fire support (soutien)` | `supported` sur un autre type |
| `mission …: unit "…" is not a ground unit` | unité non terrestre dans une couverture |
| `mission …: unit "…" carries no field or rocket artillery` | unité sans artillerie dans un soutien |
| `mission …: fallback is for a delaying action (freinage) and a screen (couverture)` | `fallback` sur un autre type |
| `mission …: from needed`, `mission …: to needed` | ravitaillement sans base de départ ou d'arrivée |
| `mission …: no air base named "…"` | base de ravitaillement inconnue |
| `mission …: the two bases are the same` | bases de départ et d'arrivée identiques (ou confondues) |
| `mission …: empty manifest` | chargement vide ou nul |
| `mission …: unknown weapon "…"` | arme du chargement inconnue |
| `mission …: no unit named "…"` | unité citée inexistante |
| `mission …: no mission named "…"` | `after` ou `cancel_with` cite une mission inexistante |
| `mission …: mission "…" is of the other side` | mission liée de l'autre camp |
| `mission …: after_on, after_delay_min and take_units need after` | clé d'enchaînement sans `after` |
| `mission …: unknown after_on "…" (done, failed, ended)` | condition inconnue |
| `mission …: after_delay_min must not be negative` | délai négatif |
| `mission …: … the chain loops back to it`, `… the linked cancellation loops back to it`, `… cannot be linked to itself` | boucle d'enchaînement ou d'annulation |
| `mission …: tot_min must not be negative` | heure sur l'objectif négative |
| `mission …: … a time on target needs a strike or SEAD mission` | `tot_min` sur un autre type |
| `mission …: no aircraft of the mission has a published configuration matching "…"` | `loadout` introuvable |
| `mission …: waypoints are for air missions (not escorts)` | points de route sur une mission qui n'a pas de plan de vol modifiable |
| `mission …: unknown waypoint kind "…" (transit, ip, station, egress)` | type de point inconnu |
| `mission …: waypoint outside the globe` | latitude ou longitude hors limites |
| `mission …: station points are for patrols, sweeps, early warning and tankers` | point `station` sur une mission sans station |
| `mission …: waypoint speed and altitude must be positive` | vitesse nulle ou négative, altitude négative |
| `mission …: transit points come before the station and egress points` | ordre des points |
| `mission …: at most 30 waypoints` | plan trop long |
| `mission …: zone or axis needed`, `… a zone or an axis, not both` | soutien électronique sans zone ni axe, ou avec les deux |
| `mission …: axis takes two [lat, lon] points (… given)`, `… axis point … outside the globe`, `… the axis must be at least 10 km long` | axe mal formé |
| `mission …: speed_kt … (more than 0)`, `… start_min … (0 or more)`, `… end_min must come after start_min` | vitesse ou heures invalides |
| `mission …: axis, start_min and end_min are for electronic support missions (soutien-electronique)` | clé de soutien électronique sur un autre type |
| `mission …: speed_kt is for convoy (convoi) and electronic support missions (soutien-electronique)` | `speed_kt` sur un type autre que le convoi ou le soutien électronique |

Pour les liens et la planification, le message vient du moteur ; le chargeur n'y ajoute pas le nom de la mission quand le moteur l'a déjà écrit : `mission Frappe: the chain loops back to it`.
