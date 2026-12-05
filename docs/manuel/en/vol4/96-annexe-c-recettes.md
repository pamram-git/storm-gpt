# Appendix C. Recipes

These recipes are short examples, ready to copy into a scenario file and then adapt. The first three are complete scenarios, which load as they are; the others are fragments to insert into an existing scenario, which must contain the units, bases and routes they cite. The coordinates are those of the Baltic theatre; change them for yours.

## C.1 The smallest playable scenario

An air duel: two Polish F-16s against two Russian Su-35Ss, for one hour, over the Gulf of Gdańsk. Each side has a base, a patrol and an objective; red is scripted: it carries out its mission.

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

The two patrols overlap over the gulf: combat is inevitable. The objectives are symmetrical: at the end, whoever alone holds the sky over the zone wins. To give red to the AI, add an `[[ai]]` table; an AI of Russian doctrine does not create a fighter patrol of its own accord for a “deny” objective limited to the air (volume 3, 8.3.1): in that case keep the scenario's mission.

## C.2 A squadron on an aircraft carrier

An aircraft carrier with its magazine, four Rafales on patrol and a Hawkeye on airborne early warning, catapulted at the start; two Rafales on alert on the deck. The ship is written before its aircraft.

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

The “Rafale alerte” have no orders: they wait on the deck for the player to launch them.

## C.3 One company attacking, one company holding

Two land formations facing each other, in two phases for the blue side: take the village, then hold until evening.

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

The red garrison, placed in the zone of its “hold” objective, defends the village (volume 3, 8.2). The blue company moves off after a quarter of an hour.

## C.4 A second wave on the ground

Four Su-34s wait on the ground at their base for 45 minutes, then take off towards their rendezvous point. The aircraft must have a base, a departure order and a delay.

```toml
# (excerpt)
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

For a whole squadron from the equipment database, write a parked formation: `base` and `goto` with `delay_min` (5.3.2).

## C.5 A continuous patrol refuelled in flight

Four F-16s maintain a continuous patrol (two on station, two providing relief) and refuel from a KC-135 flying a racetrack to the rear.

```toml
# (excerpt)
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

“Stratotanker” is a `dbs:aircraft:kc-135r` unit attached to a blue base.

## C.6 A convoy along a corridor

Two ships follow a four-point corridor once, then stop at the last point.

```toml
# (excerpt)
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

With `patrol` instead of `route`, the ships sail back and forth along the corridor.

## C.7 An anti-submarine barrier

A submarine at an imposed depth and a frigate on anti-submarine patrol over the same zone.

```toml
# (excerpt)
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

Without the `[[sub_reflex]]` entry, the crew of the Suffren would choose its depth themselves.

## C.8 A vulnerable base, rearmed by air

A base with a reduced stock, a facilities template that makes it vulnerable, and continuous resupply from a rear base.

```toml
# (excerpt)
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

## C.9 A minefield and its channel

A red defensive minefield off Baltiysk, with a 600 m channel known only to the red side.

```toml
# (excerpt)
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

Add `known_by = ["blue"]` for a channel that the blue side knows about (intelligence), or `own_risk = true` to the minefield for mines that are dangerous to everyone.

## C.10 A surface-to-air defence in a battery

A surveillance radar and two launchers linked in a battery, with a fire control post.

```toml
# (excerpt)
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

## C.11 A chained raid

The strike waits for the suppression of defences to end, then sets out 5 minutes later; the escort is cancelled with it. A variant of the coordinated raid in paragraph 6.7.2, without a fixed time.

```toml
# (excerpt)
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

## C.12 A patrol that redraws its station

A combat air patrol that transits over the sea, then holds a three-point station instead of the generated racetrack.

```toml
# (excerpt)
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

## C.13 Local GNSS jamming

A jamming zone with spoofing around Kaliningrad, stronger than the background jamming. It only takes effect with space active.

```toml
# (excerpt)
[[space.gnss_zone]]
name = "Pole-21 Baltiisk"
center = [54.65, 19.90]
radius_ground_km = 80
radius_air_km = 200
spoof_km = 3
```

## C.14 Both sides to the AI

Two AI commanders, to watch a demonstration or compare two settings. Keep the same seed from one run to the next and change only one setting at a time.

```toml
# (excerpt)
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

## C.15 A crisis that escalates

Two sides in crisis; at 2 h, red is authorised for limited conflict; if blue is authorised for open conflict, Sweden joins its side; if red opinion collapses, the simulation stops with a blue victory.

```toml
# (excerpt)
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

These events only take effect when the player has geopolitics active (chapter 9).

## C.16 A front crossing the theatre

A cold front coming from the west, which strengthens after six hours.

```toml
# (excerpt)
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
