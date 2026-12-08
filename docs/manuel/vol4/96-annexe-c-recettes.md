# Annexe C. Recettes

Ces recettes sont des exemples courts, prêts à copier dans un fichier de scénario puis à adapter. Les trois premières sont des scénarios complets, qui se chargent tels quels ; les autres sont des fragments à insérer dans un scénario existant, qui doit contenir les unités, bases et itinéraires qu'ils citent. Les coordonnées sont celles du théâtre de la Baltique ; changez-les pour le vôtre.

## C.1 Le plus petit scénario complet

Un duel aérien : deux F-16 polonais contre deux Su-35S russes, une heure, au-dessus du golfe de Gdańsk. Chaque camp a une base, une patrouille et un objectif ; le rouge est scripté : il exécute sa mission.

```toml
[scenario]
name = "Duel sur le golfe"
description = "Deux F-16 polonais tiennent le ciel du golfe de Gdańsk face à deux Su-35S de Kaliningrad."
start = "2027-06-15T10:00:00Z"
seed = 1

[end]
hours = 1

[[base]]
name = "Malbork"
lat = 54.036
lon = 19.11
elevation_m = 50

[[base]]
name = "Chkalovsk"
lat = 54.769
lon = 20.356
elevation_m = 40

[[unit]]
name = "Jastrząb"
platform = "dbs:aircraft:f-16c-block-52"
side = "blue"
count = 2
base = "Malbork"
alt_m = 8000

[[unit]]
name = "Sokol"
platform = "dbs:aircraft:su-35s"
side = "red"
count = 2
base = "Chkalovsk"
alt_m = 9000

[[mission]]
side = "blue"
name = "CAP Golfe"
kind = "patrouille-aerienne"
zone = { lat = 54.65, lon = 19.20, radius_km = 30 }
units = ["Jastrząb 1", "Jastrząb 2"]
alt = 8000

[[mission]]
side = "red"
name = "CAP Sambie"
kind = "patrouille-aerienne"
zone = { lat = 54.70, lon = 19.50, radius_km = 30 }
units = ["Sokol 1", "Sokol 2"]
alt = 9000

[[objective]]
side = "blue"
name = "Tenir le ciel du golfe"
kind = "interdire"
zone = { lat = 54.65, lon = 19.20, radius_km = 40 }
domains = ["air"]
value = 5

[[objective]]
side = "red"
name = "Interdire le golfe aux avions bleus"
kind = "interdire"
zone = { lat = 54.65, lon = 19.20, radius_km = 40 }
domains = ["air"]
value = 5
```

Les deux patrouilles se recouvrent au-dessus du golfe : le combat est inévitable. Les objectifs sont symétriques : à la fin, celui qui tient seul le ciel de la zone l'emporte. Pour confier le rouge à l'IA, ajoutez une table `[[ai]]` ; une IA de doctrine russe ne crée pas d'elle-même de patrouille de chasse pour un objectif « interdire » limité à l'air (volume 3, 8.3.1) : gardez alors la mission du scénario.

## C.2 Une escadrille sur un porte-avions

Un porte-avions avec son magasin, quatre Rafale en patrouille et un Hawkeye en guet, catapultés au début ; deux Rafale en alerte sur le pont. Le navire est écrit avant ses aéronefs.

```toml
[scenario]
name = "Groupe aérien embarqué"
start = "2027-06-15T09:00:00Z"
seed = 7

[end]
hours = 4

[[route]]
name = "Patrouille du groupe"
points = [[55.45, 17.2], [55.15, 17.6]]

[[route]]
name = "Guet aérien"
points = [[55.5, 16.9], [55.5, 17.5]]

[[unit]]
name = "Charles de Gaulle"
platform = "dbs:surface:charles-de-gaulle"
side = "blue"
lat = 55.30
lon = 16.40
goto = [55.30, 17.40]
speed_kt = 16
stock = [{ weapon = "dbs:munition:meteor", count = 24 }, { weapon = "dbs:munition:mica-em", count = 48 }]

[[unit]]
name = "Hawkeye"
platform = "dbs:aircraft:e-2c-hawkeye"
side = "blue"
ship = "Charles de Gaulle"
patrol = "Guet aérien"
alt_m = 7500

[[unit]]
name = "Rafale CAP"
platform = "dbs:aircraft:rafale-m"
side = "blue"
count = 4
ship = "Charles de Gaulle"
patrol = "Patrouille du groupe"
alt_m = 9000

[[unit]]
name = "Rafale alerte"
platform = "dbs:aircraft:rafale-m"
side = "blue"
count = 2
ship = "Charles de Gaulle"

[[unit]]
name = "Karakurt"
platform = "dbs:surface:karakurt"
side = "red"
lat = 55.55
lon = 19.10
goto = [55.55, 18.60]
speed_kt = 14

[[objective]]
side = "blue"
name = "Protéger le porte-avions"
kind = "proteger"
units = ["Charles de Gaulle"]
value = 10
```

Les « Rafale alerte » n'ont pas d'ordre : ils attendent sur le pont que le joueur les lance.

## C.3 Une compagnie qui attaque, une compagnie qui tient

Deux formations terrestres face à face, en deux phases pour le camp bleu : prendre le village, puis tenir jusqu'au soir.

```toml
[scenario]
name = "Le village de la trouée"
start = "2027-06-15T05:00:00Z"
seed = 3

[end]
hours = 8

[[formation]]
name = "Compagnie Leopard"
formation = "dbs:formation:pl-leopard-2pl-company"
side = "blue"
lat = 54.10
lon = 22.70
heading = 0
goto = [54.20, 22.80]
delay_min = 15
roe = "libres"

[[formation]]
name = "Garnison"
formation = "dbs:formation:ru-bmp-3-company"
side = "red"
lat = 54.20
lon = 22.80
heading = 180

[[objective]]
side = "blue"
name = "Prendre le village"
kind = "prendre"
zone = { lat = 54.20, lon = 22.80, radius_km = 3 }
value = 10

[[objective]]
side = "blue"
name = "Tenir jusqu'au soir"
kind = "durer"
until_min = 420
value = 5
phase = 2

[[objective]]
side = "red"
name = "Tenir le village"
kind = "tenir"
zone = { lat = 54.20, lon = 22.80, radius_km = 3 }
value = 10

[[ai]]
side = "red"
doctrine = "russie"
profile = "methodique"
```

La garnison rouge, placée dans la zone de son objectif « tenir », défend le village (volume 3, 8.2). La compagnie bleue s'ébranle au bout d'un quart d'heure.

## C.4 Une seconde vague au sol

Quatre Su-34 attendent au sol à leur base pendant 45 minutes, puis décollent vers leur point de rassemblement. L'aéronef doit avoir une base, un ordre de départ et un délai.

```toml
# (extrait)
[[unit]]
name = "Utka"
platform = "dbs:aircraft:su-34"
side = "red"
count = 4
base = "Chkalovsk"
goto = [54.90, 19.80]
alt_m = 6000
delay_min = 45
stores = [{ weapon = "dbs:munition:kh-31a", count = 2 }]
```

Pour un escadron entier de la base de matériels, écrivez une formation garée : `base` et `goto` avec `delay_min` (5.3.2).

## C.5 Une patrouille continue ravitaillée en vol

Quatre F-16 tiennent une patrouille continue (deux en station, deux qui relèvent) et se ravitaillent sur un KC-135 en hippodrome à l'arrière.

```toml
# (extrait)
[[mission]]
side = "blue"
name = "CAP Suwałki"
kind = "patrouille-aerienne"
zone = { lat = 54.15, lon = 22.80, radius_km = 40 }
units = ["Viper 1", "Viper 2", "Viper 3", "Viper 4"]
alt = 8000
continuous = true
refuel = true

[[mission]]
side = "blue"
name = "Ravitailleur nord"
kind = "ravitailleur"
zone = { lat = 53.70, lon = 21.50, radius_km = 20 }
units = ["Stratotanker"]
alt = 8500
```

« Stratotanker » est une unité `dbs:aircraft:kc-135r` rattachée à une base bleue.

## C.6 Un convoi le long d'un couloir

Deux navires suivent une fois un couloir de quatre points, puis s'arrêtent au dernier.

```toml
# (extrait)
[[route]]
name = "Couloir de Hel"
points = [[54.55, 18.62], [54.63, 18.86], [54.71, 19.06], [54.76, 19.3]]

[[unit]]
name = "Orkan"
platform = "dbs:surface:orkan"
side = "blue"
lat = 54.53
lon = 18.58
route = "Couloir de Hel"
speed_kt = 14

[[unit]]
name = "Kormoran"
platform = "dbs:surface:kormoran-ii"
side = "blue"
lat = 54.52
lon = 18.56
route = "Couloir de Hel"
speed_kt = 12
```

Avec `patrol` à la place de `route`, les navires font des allers-retours dans le couloir.

## C.7 Une barrière anti-sous-marine

Un sous-marin à l'immersion imposée et une frégate en patrouille anti-sous-marine sur la même zone.

```toml
# (extrait)
[[unit]]
name = "Suffren"
platform = "dbs:subsurface:suffren"
side = "blue"
lat = 55.60
lon = 18.80
depth_m = 120

[[unit]]
name = "Aquitaine"
platform = "dbs:surface:fremm-aquitaine"
side = "blue"
lat = 55.55
lon = 18.60

[[mission]]
side = "blue"
name = "Barrière ASM"
kind = "anti-sous-marine"
zone = { lat = 55.60, lon = 18.80, radius_km = 40 }
units = ["Suffren", "Aquitaine"]

[[sub_reflex]]
side = "blue"
unit = "Suffren"
depth = false
```

Sans la ligne `[[sub_reflex]]`, l'équipage du Suffren choisirait lui-même son immersion.

## C.8 Une base vulnérable, réarmée par avion

Une base avec un stock réduit, un gabarit d'installations qui la rend vulnérable, et un ravitaillement continu depuis une base arrière.

```toml
# (extrait)
[[base]]
name = "Malbork"
lat = 54.036
lon = 19.11
elevation_m = 50
stock = [{ weapon = "dbs:munition:aim-120c", count = 8 }]

[[base]]
name = "Powidz"
lat = 52.351
lon = 17.839
elevation_m = 110
stock = [{ weapon = "dbs:munition:aim-120c", count = 60 }]

[[formation]]
name = "Base Malbork"
formation = "dbs:formation:xx-air-base"
side = "blue"
lat = 54.036
lon = 19.11

[[unit]]
name = "Herkules"
platform = "dbs:aircraft:c-130h"
side = "blue"
base = "Powidz"

[[mission]]
side = "blue"
name = "LOG Malbork"
kind = "ravitaillement"
from = "Powidz"
to = "Malbork"
load = [{ weapon = "dbs:munition:aim-120c", count = 24 }]
repeat = true
units = ["Herkules"]
```

## C.9 Un champ de mines et son chenal

Un champ défensif rouge devant Baltiisk, avec un chenal de 600 m que le camp rouge connaît seul.

```toml
# (extrait)
[[minefield]]
side = "red"
weapon = "dbs:munition:mdm-1"
lat = 54.68
lon = 19.78
radius_km = 5
count = 30

[[mine_channel]]
side = "red"
points = [[54.64, 19.88], [54.70, 19.70], [54.76, 19.55]]
width_m = 600
```

Ajoutez `known_by = ["blue"]` pour un chenal dont le camp bleu aurait connaissance (renseignement), ou `own_risk = true` au champ pour des mines dangereuses à tous.

## C.10 Une défense sol-air en batterie

Un radar de veille et deux lanceurs reliés en batterie, avec un poste de conduite de tir.

```toml
# (extrait)
[[unit]]
name = "Grave Stone"
platform = "dbs:ground:92n6e"
side = "red"
lat = 54.66
lon = 20.56
emcon = "radars"

[[unit]]
name = "Triumf"
platform = "dbs:ground:s-400-tel"
side = "red"
count = 2
lat = 54.66
lon = 20.57
roe = "libres"

[[battery]]
name = "Batterie S-400"
cp = "Grave Stone"
members = ["Grave Stone", "Triumf 1", "Triumf 2"]
```

## C.11 Un raid enchaîné

La frappe attend la fin de la suppression des défenses, puis part 5 minutes plus tard ; l'escorte tombe avec elle. Variante du raid coordonné du paragraphe 6.7.2, sans heure fixe.

```toml
# (extrait)
[[mission]]
side = "blue"
name = "SEAD Kaliningrad"
kind = "suppression"
zone = { lat = 54.70, lon = 20.80, radius_km = 40 }
units = ["Viper 1", "Viper 2"]
alt = 8000

[[mission]]
side = "blue"
name = "Frappe radar"
kind = "frappe"
domains = ["terre"]
zone = { lat = 54.66, lon = 20.56, radius_km = 10 }
units = ["Lightning 1", "Lightning 2"]
alt = 9000
after = "SEAD Kaliningrad"
after_on = "ended"
after_delay_min = 5
cancel_with = "SEAD Kaliningrad"

[[mission]]
side = "blue"
name = "Escorte radar"
kind = "escorte"
lead = "Frappe radar"
units = ["Lightning 3", "Lightning 4"]
cancel_with = "Frappe radar"
```

## C.12 Une patrouille qui redessine sa station

Une patrouille aérienne qui transite par la mer, puis tient une station en trois points au lieu de l'hippodrome généré.

```toml
# (extrait)
[[mission]]
side = "blue"
name = "CAP littorale"
kind = "patrouille-aerienne"
zone = { lat = 55.00, lon = 19.40, radius_km = 30 }
units = ["Jastrząb 1", "Jastrząb 2"]
alt = 8000

[[mission.waypoints]]
lat = 54.80
lon = 18.70

[[mission.waypoints]]
lat = 55.10
lon = 19.10
kind = "station"

[[mission.waypoints]]
lat = 55.20
lon = 19.60
kind = "station"

[[mission.waypoints]]
lat = 54.95
lon = 19.70
kind = "station"
speed_kt = 420
```

## C.13 Un brouillage GNSS local

Une zone de brouillage avec leurrage autour de Kaliningrad, plus forte que le brouillage de fond. Elle ne joue qu'avec l'espace actif.

```toml
# (extrait)
[[space.gnss_zone]]
name = "Pole-21 Baltiisk"
center = [54.65, 19.90]
radius_ground_km = 80
radius_air_km = 200
spoof_km = 3
```

## C.14 Les deux camps à l'IA

Deux commandants IA, pour regarder une démonstration ou comparer deux réglages. Gardez la même graine d'une simulation à l'autre et changez un seul réglage à la fois.

```toml
# (extrait)
[[ai]]
side = "red"
doctrine = "russie"
profile = "agressif"
difficulty = "veteran"

[[ai]]
side = "blue"
doctrine = "otan"
profile = "prudent"
difficulty = "veteran"
```

## C.15 Une crise qui dégénère

Deux camps en crise ; à 2 h, le rouge est autorisé au conflit limité ; si le bleu est autorisé au conflit ouvert, la Suède rejoint son camp ; si l'opinion rouge s'effondre, la simulation s'arrête sur une victoire bleue.

```toml
# (extrait)
[geopolitics]
delay_h = 1

[[geopolitics.side]]
side = "blue"
level = "crise"

[[geopolitics.side]]
side = "red"
level = "crise"

[[geopolitics.event]]
name = "Feu vert"
at_h = 2
side = "red"
set_level = 2
message = "Le commandement russe autorise des frappes contre les forces engagées hors du territoire russe"

[[geopolitics.event]]
name = "La Suède s'engage"
side = "blue"
level_at_least = 3
join = "SE"
message = "La Suède ouvre son territoire et son espace aérien aux forces de l'OTAN"

[[geopolitics.event]]
name = "Effondrement de l'opinion"
side = "red"
gauge = "opinion"
below = 25
end = "blue"
message = "Sous la pression de l'opinion, Moscou accepte un cessez-le-feu"
```

Ces événements ne jouent qu'avec la géopolitique active chez le joueur (chapitre 9).

## C.16 Un front qui traverse le théâtre

Un front froid venu de l'ouest, qui forcit au bout de six heures.

```toml
# (extrait)
[[weather.front]]
name = "Front froid"
kind = "cold"
line = [[53.5, 16.0], [55.5, 16.5], [57.5, 17.0]]
drift_to = 80
drift_kt = 18

[[weather.front.step]]
at_min = 0
precip = "rain"
precip_mm_h = 4
cloud_cover = 1.0
cloud_base_m = 600
visibility_km = 5
wind_from = 250
wind_kt = 22

[[weather.front.step]]
at_min = 360
precip_mm_h = 7
visibility_km = 3
wind_kt = 30
```
