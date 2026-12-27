# 5. Camps, unités, formations, bases

Ce chapitre décrit les tables qui placent les forces : unités, formations, bases aériennes et itinéraires, puis celles qui les organisent : batteries de défense aérienne, postes de commandement et cibles planifiées.

## 5.1 Camps et nations

Un scénario oppose deux camps, `blue` et `red` (4.3.3). Le camp d'une unité ne dépend pas de la nation de sa plateforme : un MiG-29 peut être bleu, un C-130H rattaché à la Suède peut servir le camp polonais.

La **nation** d'une unité compte pourtant dans trois cas :

- les **emports et configurations réservés** à certaines nations (un Typhoon britannique emporte des ASRAAM, un allemand non) ;
- les **satellites** dont dispose chaque camp, attribués par nation et par alliance (11.2) ;
- les **territoires** de la géopolitique, formés par défaut des pays des unités de chaque camp (11.4).

Chaque unité reçoit une nation au chargement, parmi celles qui emploient sa plateforme : celle que donne la clé `nation` de l'unité ; à défaut, celle de sa formation si la plateforme y est en service ; à défaut, celle des nations de la plateforme qui pèse le plus dans le camp (chaque unité du camp compte pour les nations de sa plateforme, à parts égales). Une plateforme sans nation n'en donne aucune.

## 5.2 Les unités : `[[unit]]`

:::fiche [[unit]]
**Rôle** : place une unité, ou plusieurs unités identiques, avec ses ordres de départ.
**Clés obligatoires** : `name`, `platform`, `side` ; et une position : `lat` et `lon`, ou `base` (aéronef), ou `ship` (aéronef embarqué).
**Clés facultatives** : `count`, `base`, `ship`, `lat`, `lon`, `alt_m`, `depth_m`, `speed_kt`, `heading`, `goto`, `patrol`, `route`, `delay_min`, `emcon`, `roe`, `loadout`, `stores`, `stock`, `nation`, `embarked_in`, `disembark_at`, `airdrop_at`.
**Défauts** : `count = 1` ; altitude 6 000 m ; immersion 50 m ; vitesse selon le type ; aucun délai ; émissions selon le type ; règles d'engagement du camp (restreintes par défaut) ; dotation de la base de matériels.
**Contrôles** : plateforme, camp, base, navire, itinéraire, nation, armes et emports vérifiés (5.2.8).
**Voir aussi** : 2.5.4 (fiche d'unité de l'éditeur), 6 (missions), volume 2 (comportements).
:::

| Clé | Type | Unité | Défaut | Rôle |
|---|---|---|---|---|
| `name` | chaîne | — | obligatoire | nom de l'unité ; avec `count` > 1, les unités s'appellent « nom 1 », « nom 2 »… |
| `platform` | chaîne | — | obligatoire | clé de la plateforme (ou son nom exact dans la base) |
| `side` | chaîne | — | obligatoire | `blue` ou `red` |
| `count` | entier | — | 1 | nombre d'unités identiques |
| `lat`, `lon` | nombres | degrés | — | position de départ |
| `base` | chaîne | — | — | base aérienne de rattachement (nom d'un `[[base]]`) |
| `ship` | chaîne | — | — | aéronef embarqué : nom d'un navire à pont d'envol écrit plus haut |
| `alt_m` | nombre | m | 6 000 | altitude de vol d'un aéronef |
| `depth_m` | nombre | m | 50 | immersion d'un sous-marin |
| `speed_kt` | nombre | kt | selon le type | vitesse ordonnée |
| `heading` | nombre | degrés | vers la destination, sinon nord | orientation au départ |
| `goto` | [lat, lon] | degrés | — | destination |
| `patrol` | chaîne | — | — | itinéraire parcouru en boucle |
| `route` | chaîne | — | — | itinéraire suivi une fois |
| `delay_min` | nombre | min | 0 | délai avant les ordres de départ |
| `emcon` | chaîne | — | selon le type | émissions au départ |
| `roe` | chaîne | — | celles du camp | règles d'engagement |
| `loadout` | chaîne | — | — | configuration publiée (clé ou partie du nom) |
| `stores` | liste de `{ weapon, count }` | — | dotation de la base | emports choisis |
| `stock` | liste de `{ weapon, count }` | — | — | magasin d'un porte-avions |
| `nation` | chaîne | code ISO à deux lettres | 5.1 | nation de l'unité |
| `embarked_in` | chaîne | — | — | unité terrestre à bord de ce porteur au départ (5.2.9) |
| `disembark_at` | [lat, lon] | degrés | — | porteur : dépose de ses unités en ce point de sa route (5.2.9) |
| `airdrop_at` | [lat, lon] | degrés | — | aéronef porteur : largage de ses unités au passage de ce point (5.2.9) |

### 5.2.1 Position et départ

Le point de départ d'une unité se décide ainsi, dans cet ordre :

1. un aéronef qui a `ship` commence **sur le pont** de ce navire ;
2. une unité qui a `lat` et `lon` commence à cette position (un aéronef **en vol**, à son altitude `alt_m`, même s'il a une base) ;
3. un aéronef qui a seulement `base` part **de sa base** ;
4. sinon, le chargement échoue : `unit …: give lat/lon or a base`.

`base` et `ship` s'excluent (`unit …: give a base or a ship, not both`). Pour un aéronef qui a une position, la base reste sa base de rattachement : il y rentre et y réarme.

Les unités d'un groupe (`count` supérieur à 1) commencent alignées d'ouest en est, à 600 m les unes des autres à partir de la position donnée.

L'**orientation** de départ est celle de `heading`, sinon celle de la destination (`goto`), sinon le nord. Elle compte pour une unité terrestre, qui présente son blindage avant à l'ennemi, et pour un navire qui commence en route.

### 5.2.2 Altitude, immersion, vitesse

| Type d'unité | Altitude ou immersion | Vitesse par défaut |
|---|---|---|
| Aéronef | `alt_m`, 6 000 m par défaut ; tenue aussi en transit | vitesse de croisière de la plateforme à cette altitude |
| Navire de surface | surface | 60 % de sa vitesse maximale |
| Sous-marin | `depth_m`, 50 m par défaut (le signe est ignoré : `80` et `-80` donnent 80 m d'immersion) | 60 % de sa vitesse maximale |
| Véhicule terrestre | sol | sa vitesse sur route |
| Installation fixe | sol | aucune : elle ne bouge pas |

`speed_kt` remplace la vitesse par défaut. Une unité de surface au mouillage s'écrit avec une destination toute proche et une vitesse faible, comme les navires du raid sur Sébastopol (`goto` à 0,01° de la position, `speed_kt = 4`).

### 5.2.3 Les ordres de départ

Trois clés donnent un ordre de mouvement :

| Clé | Ordre | Pour |
|---|---|---|
| `goto = [lat, lon]` | se rendre à ce point | toute unité mobile |
| `patrol = "itinéraire"` | parcourir l'itinéraire en boucle | toute unité mobile ; un aéronef y vole une patrouille aérienne (retour à la base, ravitaillement) |
| `route = "itinéraire"` | suivre l'itinéraire une fois, point après point, et s'arrêter au dernier | toute unité mobile ; un couloir de transit |

`route` ne se combine ni avec `patrol` ni avec `goto` : `unit …: route with patrol or goto`. Évitez aussi de combiner `patrol` et `goto` ; l'éditeur le signale comme une erreur.

**L'alerte au sol : `alert`.** Un aéronef basé (clé `base`) peut commencer **en alerte** : `alert = true` (`alerte` est admis). Armé et plein, il attend au sol un ordre du joueur ou de l'IA (destination, attaque, escorte, mission) et décolle aussitôt, sans délai de remise en œuvre (volume 2, 2.1.2). C'est la posture d'une alerte de police du ciel. La clé exclut `lat`/`lon`, `patrol`, `route` et `goto`.

```toml
# (extrait)
[[unit]]
name = "Rambo"
platform = "dbs:aircraft:eurofighter-typhoon"
side = "blue"
count = 4
base = "Ämari"
alert = true
```

En cours de simulation, tout ordre de route donné à l'unité par le joueur ou par l'IA (destination, arrêt, mission, retour à la base) met fin à l'itinéraire. Une unité placée dans une mission du scénario (chapitre 6) obéit à sa mission.

### 5.2.4 Le délai : `delay_min`

`delay_min` retarde les **ordres de départ** de l'unité (destination, patrouille, itinéraire, altitude) : l'unité est présente dès le début, mais ne se met en route qu'au bout du délai. Un aéronef rattaché à une base qui a un ordre de départ et un délai **attend au sol** jusqu'à l'heure dite, puis décolle ; un aéronef embarqué attend sur le pont. C'est la façon d'écrire une seconde vague ou une alerte au sol.

Une unité sans ordre de départ n'a rien à retarder : son `delay_min` est sans effet (il figure dans la chronologie, mais rien ne se passe à l'heure dite). Pour retenir une unité sans lui donner d'ordre, placez-la dans une mission à départ différé (6.2.2) ou dans un renfort de la géopolitique (9.3).

### 5.2.5 Émissions et règles d'engagement

| Clé | Valeurs admises | Sens |
|---|---|---|
| `emcon` | `silence` (`silent`), `navigation` (`nav`), `radars` (`radar`, `veille`), `actif` (`tout actif`, `active`, `all`) | état des émissions au départ (volume 2, 5.5) ; sans clé, l'état par défaut du type d'unité |
| `roe` | `libres` (`free`, `armes libres`), `restreintes` (`tight`, `armes restreintes`), `tenues` (`hold`, `armes tenues`) | règles d'engagement propres à l'unité, qui priment sur celles du camp (volume 2, chapitre 6) |

Majuscules et minuscules sont indifférentes. Les règles d'engagement d'un camp sont « restreintes » au départ ; un commandant IA passe son camp en armes libres à sa prise de commandement, sauf avec le profil prudent (volume 3, 1.1.4). Une unité qui a sa propre clé `roe` garde ses règles.

```toml
# (extrait)
[[unit]]
name = "Big Fred ouest"
platform = "dbs:ground:snar-10m1"
side = "red"
lat = 54.490
lon = 20.020
emcon = "radars"
```

### 5.2.6 Emports : `stores` et `loadout`

Par défaut, une unité reçoit la **dotation** que la base de matériels donne à sa plateforme, limitée aux emports que sa nation emploie. Deux clés la changent.

**`stores`** donne la liste complète des emports de l'unité, arme par arme : `{ weapon = "clé de la munition", count = nombre }`. La liste **remplace** la dotation : une arme qui n'y figure pas n'est pas emportée, à l'exception des leurres (paillettes, fusées, leurres acoustiques), qui restent si la liste ne les nomme pas. Chaque arme doit figurer parmi les emports compatibles de la plateforme, être employée par la nation de l'unité, tenir dans les lanceurs ou magasins partagés et, pour un aéronef, ne pas dépasser sa charge utile.

```toml
# (extrait)
stores = [{ weapon = "dbs:munition:r-77-1", count = 4 }, { weapon = "dbs:munition:r-73", count = 2 }]
```

**`loadout`** choisit une **configuration publiée** de la plateforme, par sa clé ou par une partie de son nom (sans tenir compte des majuscules) : les nombres d'armes de la configuration remplacent la dotation. Seules les configurations permises à la nation de l'unité sont cherchées. Si aucune ne correspond, le message liste celles qui existent, avec leur clé et leur nom.

Si `stores` et `loadout` sont donnés ensemble, `stores` l'emporte et `loadout` est ignoré.

**Réservoirs largables.** Les réservoirs largables sont des emports comme les autres, rangés dans la base parmi les munitions : `{ weapon = "dbs:munition:fuel-tank-1000l-eurofighter", count = 2 }`, par exemple. Leur carburant s'ajoute à celui de l'avion au début de la simulation et à chaque décollage. Les configurations publiées des avions de combat qui en portent en service les comprennent déjà (volume 2, 2.1.2).

:::conseil
Pour connaître les emports compatibles et les configurations d'une plateforme, ouvrez sa fiche dans l'éditeur (onglet Forces) : la rubrique Emports liste chaque arme compatible avec son nombre par défaut et la capacité des lanceurs partagés, le menu Configuration publiée liste les configurations. Réglez-les dans l'éditeur, puis lisez le fichier enregistré.
:::

### 5.2.7 Porte-avions et aéronefs embarqués

Un navire dont la plateforme a un pont d'envol reçoit ses catapultes et sa capacité. Un aéronef embarqué s'écrit avec `ship = "nom du navire"` : il commence sur le pont, et y attend un ordre. S'il a une patrouille, une destination ou un itinéraire, il est catapulté au début ou au bout de son `delay_min` ; sinon, il attend que le joueur (ou l'IA) lui donne un ordre. Le navire doit être une unité écrite **plus haut** dans le fichier et avoir un pont d'envol ; le nombre d'aéronefs à bord est limité par la capacité publiée.

La clé **`stock`** d'un porte-avions remplit son **magasin** de munitions, où ses aéronefs réarment ; elle demande une unité unique (`count` égal à 1).

```toml
# (extrait)
[[unit]]
name = "Charles de Gaulle"
platform = "dbs:surface:charles-de-gaulle"
side = "blue"
lat = 55.300
lon = 16.400
goto = [55.30, 17.40]
speed_kt = 16
stock = [
  { weapon = "dbs:munition:meteor", count = 24 },
  { weapon = "dbs:munition:mica-em", count = 48 },
]

[[unit]]
name = "Rafale CAP"
platform = "dbs:aircraft:rafale-m"
side = "blue"
count = 4
ship = "Charles de Gaulle"
patrol = "Patrouille du groupe"
alt_m = 9000
```

Ce fragment cite un itinéraire « Patrouille du groupe » qui doit exister dans le fichier (5.6).

D'autres capacités viennent de la plateforme seule, sans clé : un avion de transport emporte jusqu'à sa charge utile publiée (pour les ravitaillements, 6.5), un avion ravitailleur donne du carburant en vol, un navire de soutien transporte du carburant pour les autres navires.

### 5.2.8 Messages du chargeur

| Message | Cause |
|---|---|
| `unit …: no platform "…" in the base` | clé ou nom de plateforme inconnu |
| `unit …: unknown side "…" (blue or red; bleu, rouge)` | camp autre que `blue`, `red`, `neutral` ou leurs formes françaises (4.3.3) |
| `unit …: no base "…"` | `base` ne nomme aucun `[[base]]` |
| `unit …: give a base or a ship, not both` | `base` et `ship` ensemble |
| `unit …: no ship named "…" before it in the file` | navire inconnu ou écrit plus bas |
| `unit …: … has no flight deck` | le navire cité n'a pas de pont d'envol |
| `unit …: only an aircraft or an underwater vehicle can be embarked on a ship` | `ship` sur une unité qui n'est ni un aéronef ni un engin sous-marin |
| `unit …: give lat/lon or a base` | aucune position |
| `unit …: … has no flight model`, `… has no sea model` | plateforme sans modèle de vol ou de navigation dans la base |
| `unit …: unknown emcon "…"`, `unit …: unknown roe "…"` | valeur non admise (5.2.5) |
| `unit …: no route "…"` | itinéraire inconnu |
| `unit …: route with patrol or goto` | ordres incompatibles (5.2.3) |
| `unit …: nation "…" does not use … (…)` | `nation` absente des nations de la plateforme (listées entre parenthèses) |
| `unit …: a stock needs a single unit` | `stock` sur une unité de `count` supérieur à 1 |
| `unit …: unknown weapon "…"` | arme du magasin inconnue |
| `unit …: embarked_in needs a single unit` | `embarked_in` sur une unité de `count` supérieur à 1 |
| `unit …: embarked_in: no unit named "…"` | porteur inconnu |
| `unit …: embarked_in …: its carrier is on another side` | porteur d'un autre camp |
| `unit …: embarked_in …: no room aboard (…)` | plus de place à bord, porteur sans capacité de transport, ou unité qui ne peut pas être portée (elle n'est pas terrestre) |
| `unit …: embarked_in …: cannot be carried by it` | l'unité se porterait elle-même, ou porte déjà son porteur |
| `unit …: disembark_at and airdrop_at need a single unit` | `disembark_at` ou `airdrop_at` sur une unité de `count` supérieur à 1 |
| `unit …: give disembark_at or airdrop_at, not both` | les deux clés sur la même unité |
| `unit …: airdrop_at is for an aircraft (disembark_at for a vehicle or a ship)` | `airdrop_at` sur une unité qui n'est pas un aéronef |
| `unit …: disembark_at is not for a fixed-wing aircraft (airdrop_at)` | `disembark_at` sur un avion à voilure fixe |
| `unit …: alert is for an aircraft at its base, with no position, patrol, route or goto` | `alert` sur une unité qui n'est pas un aéronef basé, ou avec une position ou un ordre de départ |
| `…: store "…" not compatible (compatible: …)` | arme de `stores` hors des emports de la plateforme |
| `…: store "…" not used by …` | arme réservée à d'autres nations |
| `…: n stores in "…", which holds … (…)` | lanceur ou magasin partagé trop rempli |
| `…: stores of … kg, over the payload of … kg` | emports trop lourds pour l'aéronef |
| `…: no published configuration matching "…" (…)` | `loadout` introuvable ; les configurations existantes sont listées |

Les quatre derniers messages commencent par le nom de la plateforme, non par celui de l'unité.

### 5.2.9 Transport de troupes : `embarked_in`, `disembark_at`, `airdrop_at`

Une unité terrestre peut commencer **à bord** d'un porteur : une équipe ou une section d'infanterie dans son véhicule de transport, des véhicules dans un navire amphibie ou un avion de transport, une équipe dans un hélicoptère. Le porteur emporte ses unités là où il va et les dépose sur ordre du joueur, de l'IA (véhicules terrestres seulement) ou du scénario. Les règles (capacités, délais, perte du porteur) sont décrites au volume 2, section 4.7.

| Clé | Sur | Effet |
|---|---|---|
| `embarked_in = "nom"` | l'unité portée | elle commence à bord de l'unité nommée, à sa position |
| `disembark_at = [lat, lon]` | le porteur | il suit ses ordres de départ ; à moins de 300 m du point, il s'arrête, dépose toutes ses unités après son délai (1 min véhicule, 2 min aéronef, 10 min navire), puis reprend sa route |
| `airdrop_at = [lat, lon]` | un aéronef porteur | il largue toutes ses unités quand il passe à moins de 1 km du point, sans délai ; elles se posent sur un cercle de 300 m autour du point |

Conditions de `embarked_in` : l'unité portée est une unité terrestre unique (`count = 1`) ; le porteur est une unité unique du même camp, écrite n'importe où dans le fichier, dont la plateforme publie une capacité de transport ; la place à bord suffit (personnes, masse utile, nombre de véhicules). La position de l'unité portée est sans effet : elle prend celle de son porteur.

`disembark_at` et `airdrop_at` s'écrivent sur le **porteur**, unité unique, l'une ou l'autre. Les deux ordres sont donnés au début de la simulation et attendent que le porteur passe au point : donnez-lui une destination ou un itinéraire qui y mène (`goto`, `route`, `patrol`). `disembark_at` n'est pas admis sur un avion à voilure fixe, ni `airdrop_at` sur une unité qui n'est pas un aéronef : le chargeur refuse le fichier (5.2.8).

```toml
# (extrait)
[[route]]
name = "Axe Nord"
points = [[54.10, 22.90], [54.18, 23.05], [54.25, 23.20]]

[[unit]]
name = "Stryker 1"
platform = "dbs:ground:stryker-m1126"
side = "blue"
lat = 54.10
lon = 22.90
route = "Axe Nord"
disembark_at = [54.18, 23.05]

[[unit]]
name = "Javelin 1"
platform = "dbs:ground:javelin-team"
side = "blue"
lat = 54.10
lon = 22.90
embarked_in = "Stryker 1"

[[unit]]
name = "C-130 largage"
platform = "dbs:aircraft:c-130h"
side = "blue"
lat = 53.80
lon = 22.00
alt_m = 600
goto = [54.30, 23.40]
airdrop_at = [54.25, 23.20]

[[unit]]
name = "Stinger 1"
platform = "dbs:ground:stinger-team"
side = "blue"
lat = 53.80
lon = 22.00
embarked_in = "C-130 largage"
```

« Stryker 1 » suit l'axe, s'arrête au deuxième point, dépose « Javelin 1 » au bout d'une minute, puis repart vers le dernier point. « C-130 largage » largue « Stinger 1 » quand il passe à 1 km du dernier point de l'axe, sur sa route vers sa destination.

:::attention
Un véhicule terrestre d'un camp confié à l'IA dépose aussi ses unités de lui-même, à 1,5 km de sa destination ou à 2 km d'un ennemi, dès qu'il s'arrête (volume 3, 5.4.2). Une clé `disembark_at` sur ce véhicule prend le pas : l'IA ne donne pas d'autre ordre de dépose tant que celui-ci attend.
:::

## 5.3 Les formations : `[[formation]]`

:::fiche [[formation]]
**Rôle** : place d'un coup une formation réelle de la base de matériels (compagnie, batterie, bataillon, escadron, groupe naval, gabarit d'installations), sous-formations comprises.
**Clés obligatoires** : `name`, `formation`, `side`, `lat`, `lon`.
**Clés facultatives** : `nation`, `heading`, `goto`, `speed_kt`, `delay_min`, `roe`, `emcon`, `replace`, `base`, `ship`, `alt_m`.
**Défauts** : `heading = 0` (nord) ; `delay_min = 0` ; vitesse vers la destination 15 m/s (environ 29 kt) ; escadron en vol à 6 000 m.
**Contrôles** : formation connue, composition homogène, clés d'escadron réservées aux escadrons, remplacements connus.
**Voir aussi** : 2.5.7, volume 2 (4.2 formations terrestres), volume 3 (8.2 garnisons).
:::

| Clé | Type | Unité | Défaut | Rôle |
|---|---|---|---|---|
| `name` | chaîne | — | obligatoire | nom de la formation ; ses véhicules s'appellent « nom 01 plateforme », « nom 02 plateforme »… |
| `formation` | chaîne | — | obligatoire | clé de la formation (`dbs:formation:…`) ou son nom exact |
| `nation` | chaîne | code ISO | — | nation, pour choisir parmi des formations de même nom |
| `side` | chaîne | — | obligatoire | `blue` ou `red` |
| `lat`, `lon` | nombres | degrés | obligatoires | position de la tête |
| `heading` | nombre | degrés | 0 | direction que regarde la formation |
| `goto` | [lat, lon] | degrés | — | destination de la formation entière |
| `speed_kt` | nombre | kt | — | vitesse des véhicules |
| `delay_min` | nombre | min | 0 | délai avant le départ vers `goto` |
| `roe` | chaîne | — | — | règles d'engagement de tous les véhicules |
| `emcon` | chaîne | — | — | émissions de tous les véhicules |
| `replace` | liste de couples de chaînes | — | — | véhicules remplacés : `[["nom dans la base", "nom du remplaçant"]]` |
| `base` | chaîne | — | — | escadron : base où il attend au sol |
| `ship` | chaîne | — | — | escadron : porte-avions où il attend sur le pont |
| `alt_m` | nombre | m | 6 000 | escadron sans base ni navire : altitude de vol |

### 5.3.1 Ce que crée une formation

Le chargeur déplie la formation de la base de matériels avec ses sous-formations (jusqu'à six niveaux), dans l'ordre de leurs membres, et crée une unité par véhicule. Les membres que STORM ne simule pas (fantassins, pièces tractées sans modèle) sont laissés de côté. Les véhicules prennent le camp, la nation, les règles d'engagement, les émissions et la vitesse de la formation, et prennent ses ordres ensemble : une destination donnée à la formation (`goto`) part au bout de `delay_min`.

Les véhicules se rangent **derrière la tête**, par rangées de quatre, face à `heading` :

| Formation | Écart latéral | Écart entre rangées |
|---|---|---|
| terrestre | 100 m | 200 m |
| site d'installations fixes | 300 m | 300 m |
| groupe naval | 1 000 m | 2 000 m |
| escadron en vol | 500 m | 1 000 m |

:::attention
Les véhicules d'une formation se citent par leur nom complet, numéroté sur deux chiffres et suivi du nom de leur plateforme dans la base : « Garnison ouest 01 » suivi du nom du véhicule dans la base. Pour les citer dans une mission ou un objectif, ouvrez le scénario dans l'éditeur et lancez Vérifier, ou essayez-le : la carte et l'ordre de bataille de la simulation affichent ces noms. Un objectif « protéger » ou une batterie se prête mieux à des unités écrites une à une.
:::

### 5.3.2 Escadrons et groupes navals

Une formation d'aéronefs (un **escadron**) ne peut contenir que des aéronefs : `formation …: aircraft and other vehicles mixed`. Trois départs sont possibles :

- avec `base` : l'escadron est garé sur cette base et attend au sol son premier ordre ;
- avec `ship` : il est garé sur le pont de ce porte-avions ;
- sans l'une ni l'autre : il commence en vol au-dessus de sa position, à `alt_m` (6 000 m par défaut).

`base`, `ship` et `alt_m` sont réservés aux escadrons (`formation …: base, ship and alt_m are for a squadron`) ; `base` et `ship` s'excluent. Un escadron garé avec une destination décolle à l'heure dite et vole en ligne de front, chaque avion vers son propre point.

Un **groupe naval** (porte-avions et escorte, par exemple `dbs:formation:fr-cdg-carrier-group`) se range en colonnes espacées de 1 000 m et en rangées de 2 000 m.

### 5.3.3 Remplacer des véhicules

`replace` substitue un modèle à un autre dans toute la formation, par leurs **noms** dans la base de matériels : une compagnie de chars d'un modèle reçoit un autre modèle. Chaque couple donne le nom du véhicule de la formation, puis celui du remplaçant :

```toml
# (extrait)
replace = [["Leopard 2A4", "Leopard 2A5"]]
```

Un remplaçant inconnu fait échouer le chargement : `formation …: no vehicle "…" in the base`. Un nom de la formation qui ne correspond à aucun de ses véhicules est sans effet.

### 5.3.4 La nation d'une formation

La nation de la formation passe à ses véhicules quand leur plateforme est en service dans ce pays. Sinon, le véhicule prend la nation la plus représentée dans son camp, et le chargement le signale par un avertissement, sans échouer : « Formation {nom} : le pays {pays} n'emploie pas {plateforme} (pays : {liste}) ; ses exemplaires prennent le pays le plus représenté du camp. » L'éditeur affiche cet avertissement sous Vérifier.

### 5.3.5 Messages du chargeur

| Message | Cause |
|---|---|
| `formation …: no formation "…" in the base` | clé ou nom (et nation) inconnus |
| `formation …: no vehicle of the base in it` | aucun membre simulé dans la formation |
| `formation …: aircraft and other vehicles mixed` | escadron mêlé de véhicules non aériens |
| `formation …: base, ship and alt_m are for a squadron` | clé d'escadron sur une formation terrestre ou navale |
| `formation …: give a base or a ship, not both` | `base` et `ship` ensemble |
| `formation …: no vehicle "…" in the base` | remplaçant inconnu |

Les véhicules d'une formation passent ensuite par les contrôles des unités (5.2.8) : une `base` inconnue, par exemple, donne `unit …: no base "…"` avec le nom du véhicule.

```toml
[[formation]]
name = "Effort est 1"
formation = "dbs:formation:pl-leopard-2pl-company"
side = "blue"
lat = 54.280
lon = 20.700
heading = 0
goto = [54.44, 20.96]
delay_min = 40
roe = "free"
```

## 5.4 Installations et sites

Une plateforme de domaine installation (`dbs:facility:…`) ne bouge pas : pas de vitesse, pas d'ordre de route. Elle se place comme une unité (`lat`, `lon`). Les gabarits d'installations de la base sont des formations : le gabarit de base aérienne (`dbs:formation:xx-air-base`, vingt installations : une piste, douze abris, deux hangars, deux cuves, deux dépôts, un poste de commandement enterré) se pose sur une base pour la rendre vulnérable, et ses installations servent les avions à moins de 3 km. Un poste de commandement enterré (`dbs:facility:command-bunker`) peut servir de poste de commandement d'un camp (5.8).

## 5.5 Les bases aériennes : `[[base]]`

:::fiche [[base]]
**Rôle** : déclare une base aérienne nommée, point de rattachement des aéronefs et, avec son stock, lieu de réarmement et extrémité des ravitaillements.
**Clés obligatoires** : `name`, `lat`, `lon`.
**Clés facultatives** : `elevation_m`, `stock`.
**Défauts** : `elevation_m = 0` ; aucun stock.
**Contrôles** : chaque arme du stock doit exister (`base …: unknown weapon "…"`).
**Voir aussi** : 2.5.8, 5.4, 6.5 (ravitaillement), volume 2 (2.2).
:::

| Clé | Type | Unité | Défaut | Rôle |
|---|---|---|---|---|
| `name` | chaîne | — | obligatoire | nom, cité par les unités (`base`) et les ravitaillements (`from`, `to`) |
| `lat`, `lon` | nombres | degrés | obligatoires | position de la piste |
| `elevation_m` | nombre | m | 0 | altitude du terrain |
| `stock` | liste de `{ weapon, count }` | — | — | munitions en stock |

Les aéronefs rattachés à la base y réarment sur le stock : un missile tiré et remplacé est un missile de moins au stock. Une base sans stock accueille les aéronefs, mais ne les réarme pas. Une même arme citée deux fois s'additionne.

```toml
# (extrait)
[[base]]
name = "Chkalovsk"
lat = 54.766
lon = 20.397
elevation_m = 40
stock = [{ weapon = "dbs:munition:r-77-1", count = 120 }, { weapon = "dbs:munition:r-73", count = 80 }]
```

## 5.6 Les itinéraires : `[[route]]`

:::fiche [[route]]
**Rôle** : déclare une ligne de points nommée, suivie en boucle (`patrol`) ou une fois (`route`) par les unités qui la citent.
**Clés obligatoires** : `name`, `points`.
**Clés facultatives** : aucune.
**Défauts** : aucun.
**Contrôles** : au moins un point (`route …: no point`) ; l'éditeur en exige deux.
**Voir aussi** : 2.6, 5.2.3.
:::

| Clé | Type | Unité | Rôle |
|---|---|---|---|
| `name` | chaîne | — | nom cité par `patrol` ou `route` |
| `points` | liste de [lat, lon] | degrés | points dans l'ordre de parcours |

Un aéronef en patrouille vole une boucle entre les points et garde le comportement des patrouilles aériennes : il rentre à sa base à son niveau de carburant de retour. Un itinéraire de deux points fait un hippodrome.

```toml
# (extrait)
[[route]]
name = "Orbite A-50"
points = [[54.75, 20.40], [54.90, 21.20]]
```

## 5.7 Les batteries de défense aérienne : `[[battery]]`

:::fiche [[battery]]
**Rôle** : relie des lanceurs et leur radar en une batterie de défense aérienne, avec un poste de conduite de tir facultatif.
**Clés obligatoires** : `name`, `members`.
**Clés facultatives** : `cp`.
**Défauts** : aucun poste de conduite.
**Contrôles** : chaque membre et le poste doivent être des unités du scénario (`battery …: no unit named "…"`).
**Voir aussi** : volume 2 (chapitre 6, engagements).
:::

| Clé | Type | Rôle |
|---|---|---|
| `name` | chaîne | nom de la batterie |
| `members` | liste de noms d'unités | lanceurs et radars de la batterie |
| `cp` | nom d'unité | poste de conduite de tir de la batterie |

Les membres se citent par leur nom d'unité, numéroté s'il y a lieu. Les membres d'une batterie combattent ensemble : un lanceur dont le missile a besoin d'un canal de conduite de tir ne tire que par la batterie, dont les canaux sont ceux de ses membres vivants tant que l'un d'eux a un radar de veille aérienne allumé ; les missiles autoguidés (infrarouge, radar actif) tirent librement. Tant que le poste de conduite vit (ou si aucun n'est désigné), le camp répartit les cibles entre ses batteries ; une fois le poste détruit, chaque batterie choisit les siennes, et plusieurs peuvent tirer sur le même aéronef.

```toml
# (extrait)
[[battery]]
name = "Batterie Buk Kaliningrad"
cp = "Kupol 1"
members = ["Buk 1", "Buk 2", "Buk 3", "Buk 4", "Buk 5", "Buk 6"]
```

## 5.8 Le commandement : `[[command]]`

:::fiche [[command]]
**Rôle** : désigne le poste de commandement d'un camp, règle les délais d'ordres du scénario et les réflexes tactiques des unités du camp.
**Clés obligatoires** : `side`.
**Clés facultatives** : `post`, `delays`, `reflexes`.
**Défauts** : aucun poste ; délais `none` ; réflexes actifs.
**Contrôles** : camp connu (`command: unknown side "…"`), poste existant (`command: no unit named "…"`), délais connus (`command: unknown delays "…" (none, simplified, realistic)`).
**Voir aussi** : 2.10, volume 2 (8.0 réseaux et 8.1 délais d'ordres), volume 3 (8.5.5).
:::

| Clé | Type | Valeurs | Rôle |
|---|---|---|---|
| `side` | chaîne | camp | camp concerné |
| `post` | nom d'unité | — | unité qui sert de poste de commandement au camp |
| `delays` | chaîne | `none`, `simplified`, `realistic` | délais d'ordres du **scénario** |
| `reflexes` | booléen | `true`, `false` | réflexes tactiques des unités du camp (esquive, évitement des torpilles, fumigènes, retour faute de munitions air-air, face à la menace) |

**Le poste de commandement.** Les ordres d'un camp partent de son poste et suivent ses réseaux de communication jusqu'aux unités ; une unité hors de portée ne reçoit pas l'ordre (volume 2, 8.0). Un poste de commandement sans moyens de communication propres, comme un poste enterré, reçoit tous les moyens de son camp et les relaie : il tient lieu de quartier général.

**Les délais d'ordres** sont un réglage du scénario entier : `none` (les ordres arrivent aussitôt), `simplified` (temps de transmission jusqu'à l'unité) ou `realistic` (plus le temps d'action de l'échelon). Écrivez-les sur une seule ligne `[[command]]` ; le chargeur refuse qu'une seconde ligne en donne. Le joueur peut les remplacer dans ses Options. L'éditeur écrit ce réglage dans la première ligne `[[command]]`, qu'il crée au camp bleu s'il n'en existe pas.

```toml
# (extrait)
[[command]]
side = "red"
post = "PC Flotte de la Baltique"
delays = "simplified"

[[command]]
side = "blue"
post = "PC Corps multinational Nord-Est"
```

## 5.9 Les cibles planifiées : `[[planned_target]]`

:::fiche [[planned_target]]
**Rôle** : donne à un camp, dès le départ, la connaissance d'installations adverses désignées par leur nom ; elles sont des contacts identifiés de ce camp jusqu'à leur destruction.
**Clés obligatoires** : `side`, `units`.
**Clés facultatives** : aucune.
**Défauts** : aucun.
**Contrôles** : camp connu (`planned_target: unknown side "…"`), unités existantes (`planned_target: no unit named "…"`) et adverses (`planned_target: "…" is of side …`).
**Voir aussi** : volume 3 (8.4.3).
:::

| Clé | Type | Rôle |
|---|---|---|
| `side` | chaîne | camp qui connaît les cibles |
| `units` | liste de noms d'unités | unités adverses connues dès le départ |

Une cible planifiée se frappe dès la première minute, par une mission du scénario ou par l'IA, sans attendre de la détecter. Réservez-la aux installations fixes que le renseignement localiserait avant une opération réelle : postes de commandement, pistes, dépôts, sites de missiles.

```toml
# (extrait)
[[planned_target]]
side = "blue"
units = ["PC de la flotte"]
```
