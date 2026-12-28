# 6. Missions in the file

A scenario mission is a standing order given to named units, from the start or after a delay: a combat air patrol over a gulf, a strike on a command post at T+30, an anti-submarine barrier, continuous resupply of a base. It is the main tool for scripting a side without AI, and for reserving part of an AI side's forces for the scenario.

Volume 2 describes what units do in each type of mission (2.3 for air, 2.4 for the flight plan, 3.6 for sea, 4.2 for land). This chapter describes the `[[mission]]` table and its companions: zones, waypoints, links, coordination groups.

## 6.1 Principle

A mission has a **side**, a **name**, a **type**, almost always a **zone**, and **units** of the side. When the scenario is read, the engine creates the mission, then assigns the units to it, immediately or after the `delay_min` delay. An assigned unit follows its mission until the mission ends (accomplished, failed or cancelled); it then becomes free again.

Three rules matter to the designer:

- a unit can only be in **one** mission at a time; naming the same unit in two missions places it in the last one that assigns it;
- the units of a scenario mission of an AI side are **outside the AI's plan** for as long as the mission lasts (volume 3, 8.6);
- a mission with no unit is accepted: it waits for units to be assigned to it during the simulation, or for a chained mission to give it some (`take_units`, 6.7).

## 6.2 The `[[mission]]` table

:::fiche [[mission]]
**Role**: creates a mission for a side and assigns units to it.
**Required keys**: `side`, `name`, `kind`; depending on the type: `zone` (or `axis`), `lead`, `fallback`, `from`, `to`, `load`, `count`, `start`, `destination`, `line`, `supported`.
**Optional keys**: `units`, `alt`, `domains`, `depth_m`, `ratio`, `delay_min`, `after`, `after_on`, `after_delay_min`, `take_units`, `cancel_with`, `coord`, `objective`, `on_objective`, `flight_size`, `min_launch`, `tot_min`, `auto_loadout`, `continuous`, `refuel`, `relief_pool`, `loadout`, `waypoints`, `fuel_kg`, `repeat`, `spacing_m`, `sweep`, `channel`, `channel_width_m`, `route`, `axis`, `speed_kt`, `loss_pct`, `escorts`, `escort_jam`, `start_min`, `end_min`.
**Defaults**: `alt = 6000`; `domains` surface and land for a strike; no delay; links, planning and logistics: those of the side, or none.
**Checks**: known type, zone and type-specific keys present, named units and missions existing and of the same side, positive values (6.9).
**See also**: 2.8 (Missions tab), volume 2 (2.3, 2.4, 2.6, 3.6, 4.2), volume 3 (8.6).
:::

| Key | Type | Unit | Default | Role |
|---|---|---|---|---|
| `side` | string | — | required | side of the mission |
| `name` | string | — | required | name, cited by other missions |
| `kind` | string | — | required | type of mission (6.2.1) |
| `zone` | zone (6.2.3) | — | depending on the type | zone of the mission |
| `units` | list of names | — | none | assigned units |
| `alt` | number | m | 6,000 | altitude of air missions |
| `domains` | list | — | `["surface", "terre"]` | domains targeted by a strike |
| `lead` | string | — | — | escort: escorted mission |
| `fallback` | zone | — | — | delaying action, screen: fallback zone |
| `line` | two points [lat, lon] | ° | — | screen: line held |
| `depth_m` | number | m | 2,000 | screen: depth watched on either side of the line |
| `ratio` | number | — | 3 | screen: enemy contacts per unit that trigger the fall-back |
| `supported` | string | — | — | fire support: mission supported |
| `from`, `to` | strings | — | — | resupply: departure and arrival bases |
| `load` | list of `{ weapon, count }` | — | — | resupply: load per rotation |
| `fuel_kg` | number | kg | — | resupply: fuel loaded per rotation |
| `repeat` | boolean | — | `false` | resupply: rotations until cancelled |
| `delay_min` | number | min | 0 | delay before the units are assigned |
| `after`, `after_on`, `after_delay_min`, `take_units` | 6.7 | — | — | chaining |
| `cancel_with` | string | — | — | linked cancellation |
| `coord` | string | — | — | coordination group |
| `objective`, `on_objective` | 6.7.3 | — | — | objective the mission works towards |
| `flight_size`, `min_launch`, `tot_min` | 6.3.3 | — | — | launch planning |
| `axis`, `speed_kt`, `start_min`, `end_min` | 6.3.4 | — | — | electronic support: axis, speed, jammers on, end |
| `auto_loadout`, `continuous`, `refuel`, `relief_pool`, `loadout` | 6.8 | — | side setting | air logistics of the mission |
| `waypoints` | array of points (6.4) | — | generated plan | flight plan |
| `count`, `spacing_m` | 6.6.1 | —, m | —, 150 | mine laying: number of mines, spacing |
| `sweep`, `channel`, `channel_width_m` | 6.6.2 | —, °, m | `false` | mine clearance: sweeping, channel to search |
| `start`, `destination`, `route`, `speed_kt`, `loss_pct`, `escorts` | 6.6.3 | °, knots, % | —, —, none, 10, 50, none | convoy |

Note that the altitude of a mission is written `alt`, not `alt_m` as for a unit or a waypoint.

### 6.2.1 Mission types

| `kind` (accepted forms) | Mission | Zone | Specific keys |
|---|---|---|---|
| `patrouille-aerienne`, `cap` | combat air patrol | required | `alt` |
| `balayage`, `sweep` | sweep | required | `alt` |
| `frappe`, `strike` | strike | required | `alt`, `domains` |
| `escorte`, `escort` | escort of another mission | none | `lead` (required); `escort_jam` (alias `brouillage`): escort jamming, volume 2, 2.4.6 |
| `suppression`, `sead` | suppression of enemy air defences | required | `alt` |
| `guet-aerien`, `guet-aérien`, `aew` | airborne early warning (racetrack of the early warning aircraft) | required | `alt` |
| `ravitailleur`, `ravitaillement-en-vol`, `tanker`, `aar` | air-to-air refuelling (racetrack of the tanker) | required | `alt` |
| `soutien-electronique`, `soutien-électronique`, `ew-support`, `ews` | electronic support (jamming racetrack) | `zone` or `axis` | `alt`, `axis`, `speed_kt`, `start_min`, `end_min` |
| `reconnaissance`, `recon` | reconnaissance | required | — |
| `patrouille-navale` | surface patrol | required | — |
| `anti-sous-marine`, `asw` | anti-submarine patrol | required | — |
| `attaque`, `attack` | land attack | required | — |
| `defense`, `défense`, `defend` | land defence | required | — |
| `freinage`, `delay` | delaying action | required | `fallback` (required) |
| `couverture`, `screen` | screen on a line | none | `line`, `fallback` (required), `depth_m`, `ratio` |
| `soutien`, `appui`, `support` | fire support of another mission by artillery | none | `supported` (required) |
| `ravitaillement`, `resupply` | resupply of a base by air | none | `from`, `to`, `load`, `repeat` |
| `minage`, `mine-laying` | laying of a minefield | required | `count` (required), `spacing_m` |
| `deminage`, `déminage`, `mine-clearance`, `mcm` | search of a zone or a channel | required, or `channel` | `sweep`, `channel`, `channel_width_m` |
| `convoi`, `convoyage`, `convoy` | convoy from one point to another | none | `start`, `destination` (required), `route`, `speed_kt`, `loss_pct`, `escorts` |

The editor writes the French form; it displays an English form read from a file under its French name, and keeps it as it is as long as the type is not changed.

**Domains of a strike.** `domains` lists the domains of the targets: `air`, `surface`, `sous-marin` (or `subsurface`), `terre` (or `land`). Without the key, a strike targets surface and land. The editor offers the four domains.

**The escort** has no zone: it follows the mission designated by `lead`, which must be written **before** it in the file. Likewise, the mission named by a fire support's `supported` must be written before it.

### 6.2.2 The delay: `delay_min`

`delay_min` delays the **assignment** of the units: the mission exists from the start, but its units only receive it once the delay has elapsed. An aircraft attached to a base waits on the ground until then. The units of an AI side are free during this delay: the AI can use them for its own missions before the scenario's assignment takes them back (volume 3, 8.6.1). To reserve a unit for a future mission, prefer chaining on a mission that is already active (6.7.1).

### 6.2.3 Zones

The zones of missions (`zone`, `fallback`) and of objectives (`zone`) share the same form: a **circle** or a **polygon**.

:::fiche Zone
**Role**: describes the zone of a mission or an objective, or the fallback zone of a delaying action.
**Required keys**: none; give a circle (`lat`, `lon`, `radius_km`) or a polygon (`polygon`).
**Optional keys**: `lat`, `lon`, `radius_km`, `polygon`.
**Defaults**: `lat`, `lon` and `radius_km` are 0.
**Checks**: none on the values; a zone missing where it is required gives `… : zone needed`.
**See also**: 2.7 (drawing in the editor), 10.2.
:::

| Key | Type | Unit | Role |
|---|---|---|---|
| `lat`, `lon` | numbers | degrees | centre of the circle |
| `radius_km` | number | km | radius of the circle |
| `polygon` | list of [lat, lon] | degrees | corners of the polygon, at least three, in order |

A polygon of three or more corners replaces the circle: the engine derives from it the smallest circle that contains it (radius of at least 500 m), which the AI and most missions use for planning, and judges on the exact polygon whatever needs it: objectives, strikes and reconnaissance, naval patrols that go from corner to corner. The editor also writes the centre and radius of a polygon zone; they are for information only.

```toml
# (extract)
zone = { lat = 54.616, lon = 33.525, radius_km = 10 }
```

```toml
# (extract)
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
The loader refuses a zone of zero (or forgotten) radius and a polygon of fewer than three points as well as a point off the globe. Only the fallback of a delaying action may be a plain point.
:::

## 6.3 Air missions

### 6.3.1 Patrols, sweeps, early warning and air-to-air refuelling

A **combat air patrol** holds a racetrack over its zone, at its altitude, until each aircraft reaches its return fuel level; a **sweep** sets its aircraft to weapons free and holds the zone for twenty minutes. **Airborne early warning** and **air-to-air refuelling** place an early warning aircraft or a tanker on a racetrack over the zone. These four missions have a **station**: their waypoints can redraw it (6.4), and the patrol, early warning and air-to-air refuelling missions can be held as a **continuous patrol** (6.8).

```toml
# (extract)
[[mission]]
side = "blue"
name = "CAP couloir"
kind = "patrouille-aerienne"
units = ["Jastrząb 1", "Jastrząb 2", "Jastrząb 3", "Jastrząb 4"]
zone = { lat = 54.15, lon = 22.8, radius_km = 40 }
alt = 8000
```

### 6.3.2 Strikes, suppressions and escorts

A **strike** flies to the centre of its zone and fires at the targets of the targeted domains known to its side's tactical picture; a **suppression of enemy air defences** does the same against radars and surface-to-air defences; an **escort** accompanies the mission designated by `lead`. Planned targets (5.9) are known from the start: a strike can target them from the very first minute.

An escort can also provide **escort jamming** with the key `escort_jam = true` (alias `brouillage`): each aircraft of the escort carrying a radar jammer switches it on as soon as an airborne aircraft of the escorted mission enters an air defence known to the side's tactical picture (range of the identified type, or assumed range, plus 20 km), and switches it off when none is inside any more. For an aircraft without a radar jammer, the key has no effect. A jammer that is on reveals the aircraft to enemy radar warning receivers (volume 2, 2.4.6). The key defaults to `false`; on a mission that is not an escort, it makes the loading fail (6.9).

```toml
# (extract)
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

The strike fires only at the targets that are inside its zone, planned targets first; a suppression aims first at the emitting radars of its zone (volume 2, 2.3.6). So draw the zone around the targets you want, without making it too small for track errors (a 500 m margin is allowed).

**Stand-off release.** A strike can fire from a **release line**, a circle around the centre of its zone, without entering it (volume 2, 2.3.7):

| Key | Type | Default | Role |
|---|---|---|---|
| `standoff` | boolean | `false` | switches the stand-off release on (strike only) |
| `release_distance_km` | number, km | required with `standoff` | radius of the release line around the centre of the zone |
| `munition_transit_min` | number, min | 0 | munition flight time: with a time on target (`tot_min` or coordination group), the aircraft release this long before it |
| `release_policy` | string | `"strict"` | release rule; only `"strict"` exists: one firing window on the line, then the return without crossing it |

The last three keys require `standoff = true`. Choose the distance within the reach of your aircraft's weapons against the zone's targets: the engine does not check it.

```toml
# (extract)
[[mission]]
side = "blue"
name = "Stand-off strike"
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

### 6.3.3 Launch planning

| Key | Type | Default | Role |
|---|---|---|---|
| `flight_size` | integer, 0 to 255 | 0 (no flights) | aircraft take off in flights of this size, when all members are ready |
| `min_launch` | integer, 0 to 255 | 0 (no threshold) | no aircraft takes off before this number is ready |
| `tot_min` | number, min | — | time on target, in minutes after the start (strike and suppression only) |

With `tot_min`, each aircraft takes off at the time calculated backwards from its distance, so as to reach the edge of the zone on time; an aircraft that cannot arrive in time leaves at once and the mission is reported late (volume 2, 2.3.3). The time of a coordination group (6.7.2) takes precedence over that of the mission. `tot_min` on a mission that is neither a strike nor a suppression makes loading fail.

:::attention
The loader does not compare `min_launch` with the number of units of the mission: a threshold greater than the number of assigned aircraft prevents the mission from ever leaving. The editor reports it; the file does not.
:::

### 6.3.4 Electronic support

An **electronic support** places jamming aircraft on a racetrack, across its zone or along an axis, and switches their radar and communications jammers on (volume 2, 2.3.2). It has a **station**: its waypoints can redraw it (6.4), and it can be kept as a **continuous patrol** (6.8).

| Key | Type | Unit | Default | Role |
|---|---|---|---|---|
| `axis` | two points `[lat, lon]` | degrees | — | axis of the racetrack, instead of `zone`; 10 km at least |
| `speed_kt` | number | kt | patrol speed | speed on the racetrack |
| `start_min` | number | min | — | jammers on, in minutes after the start |
| `end_min` | number | min | — | end of the mission, in minutes after the start |

Without `start_min`, the jammers go on when a linked mission is under way: a mission of the same coordination group (`coord`, 6.7) or linked by `cancel_with` either way; with no linked mission, as soon as the aircraft reaches the racetrack. Without `end_min`, the mission ends when all its linked missions are over, or when it is cancelled. These four keys on another mission type make the loading fail.

```toml
# (extract)
[[mission]]
side = "blue"
name = "North axis jamming"
kind = "soutien-electronique"
axis = [[44.90, 33.20], [44.90, 33.90]]
alt = 9000
speed_kt = 300
coord = "North raid"
units = ["Growler 1"]

[[mission]]
side = "blue"
name = "North strike"
kind = "frappe"
zone = { lat = 44.616, lon = 33.525, radius_km = 10 }
coord = "North raid"
units = ["Fencer 1", "Fencer 2"]
```

## 6.4 Waypoints: `[[mission.waypoints]]`

Waypoints redraw the **flight plan** of an air mission. Without them, the engine generates the plan: departure from the base, direct transit, target (centre of the zone) or station, return. With them, you impose a route: bypassing a defence, initial point before the attack, egress over the sea.

:::fiche [[mission.waypoints]]
**Role**: waypoints of the flight plan of an air mission, in flight order.
**Required keys**: `lat`, `lon`.
**Optional keys**: `kind`, `alt_m`, `speed_kt`.
**Defaults**: `kind = "transit"`; altitude of the mission; transit speed (250 m/s, about 486 kt), or patrol speed on a station point.
**Checks**: permitted mission type, known point type, order of the points, coordinates on the globe, positive speed and altitude, thirty points at most (6.9).
**See also**: volume 2 (2.4, flight plan).
:::

| Key | Type | Unit | Values | Role |
|---|---|---|---|---|
| `lat`, `lon` | numbers | degrees | latitude −90 to 90, longitude −180 to 180 | position of the point |
| `kind` | string | — | `transit`; `ip` (`initial`, `pi`, `point-initial`); `station` (`hippodrome`, `racetrack`); `egress` (`sortie`, `degagement`, `dégagement`) | role of the point |
| `alt_m` | number | m | positive or zero | altitude of the leg that starts from this point |
| `speed_kt` | number | kt | positive | speed of the leg that starts from this point |

**Permitted missions.** Combat air patrol, sweep, strike, suppression of enemy air defences, reconnaissance, airborne early warning and air-to-air refuelling. The escort follows its mission and has no plan of its own; base resupply ignores waypoints.

**Order of the points.** The plan is made up as follows:

1. the departure, calculated by the engine;
2. the `transit` and `ip` points, in the written order;
3. the target: the centre of the zone for a strike, a suppression or a reconnaissance; for a mission with a station, the `station` points if there are any (they replace the generated racetrack), otherwise the generated racetrack;
4. the `egress` points, in the written order;
5. the return, calculated by the engine.

A `transit` or `ip` point written after a `station` or `egress` point makes loading fail. `station` points are only permitted for missions with a station (patrol, sweep, early warning, air-to-air refuelling). The complete plan, target included, has at most thirty points.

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

In this example, the Rafales head out to sea to the north, descend to 150 m at the initial point, strike the zone, then egress to the north-east at low altitude before returning.

## 6.5 Base resupply

A **resupply** mission makes transport aircraft fly between two bases of the scenario: they load at the departure base, deliver to the arrival base, and start again if `repeat` is true. What they deliver feeds the stock of the arrival base, where the aircraft attached to it rearm.

| Key | Type | Role |
|---|---|---|
| `from` | string | departure base (name of a `[[base]]`), required |
| `to` | string | arrival base, required and different from the departure base |
| `load` | list of `{ weapon, count }` | load per rotation; at least one weapon with a non-zero count, or `fuel_kg` |
| `fuel_kg` | number (kg) | fuel loaded per rotation, taken from the fuel stock of the departure base (`fuel_kg` of its `[[base]]`) and delivered to that of the arrival base, as the “Fuel (kg)” line of the player's form |
| `repeat` | boolean | `true`: rotations until cancelled; `false` (default): a single rotation |
| `units` | list of names | assigned transport aircraft |

The load is taken from the stock of the departure base: write a stock for that base (5.5). A transport aircraft carries up to its published payload. Resupply has neither zone nor altitude, and ignores waypoints and air logistics settings.

A diverted aircraft (the runways of its destination out of action, volume 2, 2.2.2) waits on the diversion runway, cargo aboard, then leaves for its destination as soon as it is back in action, and its mission goes on; loaded, it does not take off while its destination is closed. An aircraft carrying units with a drop point (`airdrop_at`) first flies over that point (volume 2, 4.7.5).

```toml
# (extract)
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

## 6.6 Naval and land missions

| Type | What the units do | See |
|---|---|---|
| surface patrol | the ships patrol the zone (from one corner to another if it is a polygon); a mine hunter searches it for mines | volume 2, 3.6 and 3.5.6 |
| anti-submarine | anti-submarine warfare ships, submarines and aircraft search the zone | volume 2, 3.6 |
| attack | the land units attack the zone | volume 2, 4.2 |
| defence | the units defend the zone | volume 2, 4.2 |
| delaying action | the units delay the enemy in the zone, then fall back towards the centre of the fallback zone (`fallback`) | volume 2, 4.2 |
| reconnaissance | the units reconnoitre the zone; a reconnaissance aircraft can be given waypoints | volume 2, 2.3 and 4.2 |
| screen | the ground units hold posts along the line, report contacts and fall back to `fallback` when the local balance of forces turns bad | volume 1, 9.1.1 |
| fire support | the artillery fires first for the units of the mission supported, then for the side's other ground units, within the rules of engagement in force | volume 1, 9.1.1 |

The fallback zone of a delaying action is written like a zone, but only its centre counts:

```toml
# (extract)
[[mission]]
side = "red"
name = "Freinage sur la Szeszupa"
kind = "freinage"
zone = { lat = 54.35, lon = 22.70, radius_km = 8 }
fallback = { lat = 54.45, lon = 22.40 }
units = ["Leopard 1", "Leopard 2"]
```

A screen and the fire support of a defence:

```toml
# (extract)
[[mission]]
side = "blue"
name = "Defence of Gołdap"
kind = "defense"
zone = { lat = 54.31, lon = 22.30, radius_km = 3 }
units = ["Leopard 1", "Leopard 2"]

[[mission]]
side = "blue"
name = "North screen"
kind = "couverture"
line = [[54.40, 22.15], [54.40, 22.45]]
fallback = { lat = 54.33, lon = 22.30 }
depth_m = 3000
ratio = 3
units = ["Rosomak 1", "Rosomak 2", "Rosomak 3"]

[[mission]]
side = "blue"
name = "Gołdap support"
kind = "soutien"
supported = "Defence of Gołdap"
units = ["Krab 1", "Krab 2"]
```

The units of a screen must be ground units, those of a fire support must carry field artillery or a rocket launcher (an indirect-fire weapon reaching 100 km at most). A screen has no `zone`; nor has a fire support.

### 6.6.1 Mine laying

The layers of the mission (ships, submarines or aircraft carrying mines) share a field of `count` mines (1 to 10,000) laid in the zone, one every `spacing_m` metres (50 to 2,000; 150 by default). The mission succeeds once the field is laid, and fails when all its layers have finished short of it (mines spent, unsuitable floor, layers lost). See volume 2, 3.5.8.

```toml
# (extract)
[[mission]]
side = "red"
name = "Strait barrier"
kind = "minage"
zone = { lat = 55.10, lon = 18.20, radius_km = 2 }
count = 24
spacing_m = 200
units = ["Layer 1", "Layer 2"]
```

### 6.6.2 Mine clearance

The minehunters of the mission search the zone lane after lane, hunting (by default) or sweeping (`sweep = true`), then neutralise the known mines left in it. Instead of a zone, a **channel** is described by its centre line (`channel`, at least two [lat, lon] points) and its width (`channel_width_m`, 100 to 20,000 m); a zone and a channel exclude each other. The mission succeeds once the zone (or the channel) is searched and no known mine is left in it. See volume 2, 3.5.8.

```toml
# (extract)
[[mission]]
side = "blue"
name = "Approach channel"
kind = "deminage"
channel = [[54.60, 18.70], [54.75, 18.90]]
channel_width_m = 800
units = ["Hunter 1", "Hunter 2"]
```

### 6.6.3 Convoy

The ships of the mission gather at the `start` point, then sail to `destination` through the points of `route` (optional, [lat, lon]) at the common speed `speed_kt` (1 to 40 knots, 10 by default; lower if a ship is slower). The escorts are the units listed in `escorts`, which must also be in `units`; without `escorts`, they are the armed ships carrying no cargo. The mission succeeds once the convoy ships still afloat have arrived, and fails as soon as the share of ships lost exceeds `loss_pct` (0 to 100; 50 by default). See volume 2, 3.6.4.

```toml
# (extract)
[[mission]]
side = "blue"
name = "Gdynia convoy"
kind = "convoi"
start = { lat = 55.40, lon = 16.80 }
destination = { lat = 54.55, lon = 18.60 }
route = [[55.20, 17.60]]
speed_kt = 12
loss_pct = 34
units = ["Freighter 1", "Freighter 2", "Freighter 3", "Frigate 1"]
escorts = ["Frigate 1"]
```

## 6.7 Chaining and coordination

### 6.7.1 The links of a mission

| Key | Type | Default | Role |
|---|---|---|---|
| `after` | string | — | mission of the same side that this one waits for |
| `after_on` | string | `done` | condition: `done` (`reussie`, `réussie`) accomplished; `failed` (`echouee`, `échouée`) failed; `ended` (`terminee`, `terminée`) ended, accomplished or failed |
| `after_delay_min` | number, min | 0 | delay after the condition |
| `take_units` | boolean | `false` | take over the units the other mission had when it ended |
| `cancel_with` | string | — | the mission is cancelled if that one fails or is cancelled |
| `coord` | string | — | coordination group: strikes and suppressions of the same group share a time on target |

**Chaining.** A mission that has `after` stays **waiting** until the designated mission meets the condition, then the delay. Its units are held during the wait: an aircraft on the ground at its base, another unit where it is. With `take_units`, the units of the previous mission that are still alive join it: a chained mission can thus have no units of its own. `after_on`, `after_delay_min` and `take_units` only make sense with `after`; written on their own, they make loading fail.

**Linked cancellation.** A mission that has `cancel_with` is cancelled if the designated mission fails or is cancelled: an escort cancelled with its strike, a strike cancelled with its suppression.

The missions named by `after` and `cancel_with` can be written anywhere in the file, but must be **of the same side**. A chain that loops back to the mission itself (A after B, B after A) is refused.

### 6.7.2 Coordination groups: `[[coord_group]]`

Missions that carry the same `coord` within one side form a **coordination group**: their aircraft that leave together share a time on target. The group exists as soon as a mission names it. The `[[coord_group]]` table sets a chosen time on target for it.

:::fiche [[coord_group]]
**Role**: sets the time on target of a coordination group of a side.
**Required keys**: `side`, `name`, `tot_min`.
**Optional keys**: none.
**Defaults**: none.
**Checks**: known side, non-empty name (`coord_group …: name needed`), positive time (`coord_group …: tot_min must not be negative`).
**See also**: 2.8.4, volume 2 (2.3.3).
:::

| Key | Type | Unit | Role |
|---|---|---|---|
| `side` | string | — | side of the group |
| `name` | string | — | name of the group, as the missions cite it in `coord` |
| `tot_min` | number | min | time on target, in minutes after the start |

The time of the group takes precedence over the missions' own time (`tot_min`). A group that no mission names is accepted by the loader, with no effect; the editor reports it.

Here is a complete raid, as volume 2 recommends: the suppression leaves at the group's time, the strike follows it in the same group, the escort waits for the strike and falls with it.

```toml
# (extract)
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

### 6.7.3 The objective of a mission

| Key | Type | Default | Role |
|---|---|---|---|
| `objective` | string | — | name of an objective (`[[objective]]`, chapter 10) of the same side that the mission works towards |
| `on_objective` | string | `continue` | what the mission does once the objective is decided: `continue` (`continuer`) it goes on; `stop` (`arreter`, `arrêter`) it stops |

An attached mission is listed under its objective in the Missions and objectives window. With `on_objective = "stop"`, it ends as soon as the objective is decided: **done** if it is achieved, **cancelled** if it failed; its aircraft go home, its other units stop, and the log records it. A **hold** or **deny** objective is achieved once it has held for one hour without a break; any objective of a phase already passed counts as achieved; **protect** fails only when a protected unit is lost and is achieved only when its phase is passed. A mission done on its objective fires the chains that wait for it (6.7.1).

The objective is looked up by its name among those of the mission's side; an unknown name, an unknown value of `on_objective`, or `on_objective` without `objective` makes the loading fail.

```toml
[[mission]]
side = "red"
name = "Balayage du couloir"
kind = "balayage"
zone = { lat = 54.2, lon = 22.9, radius_km = 40 }
objective = "Prendre le couloir de Suwałki"
on_objective = "stop"
```

The missions the AI creates during the simulation attach themselves to the objective of their side nearest to their zone (within 30 km of its edge) and go on once the objective is decided.

## 6.8 The air logistics of a mission

Five keys set, for a single mission, the air logistics behaviours that the side sets through `[[air_logistics]]` (7.3). A missing key lets the side's setting apply; a key that is present overrides it, including against the doctrine of an AI side (volume 3, 8.5.6).

| Key | Type | Role |
|---|---|---|
| `auto_loadout` | boolean | on rearming, the aircraft takes the published configuration suited to the mission |
| `continuous` | boolean | continuous patrol: half the aircraft hold the station, the others each relieve one before its return level (combat air patrol, airborne early warning, air-to-air refuelling) |
| `refuel` | boolean | an aircraft short of fuel joins a tanker on station rather than returning |
| `relief_pool` | boolean | a continuous patrol with no spare aircraft draws an aircraft of the same type, with no mission, from the same base |
| `loadout` | string | published configuration imposed on the mission's aircraft, by its key or part of its name |

`loadout` looks for the configuration among those of the platforms of the mission's aircraft, ignoring case; aircraft whose platform does not have it keep their own choice. If no aircraft of the mission has a matching configuration, loading fails. The editor sets these keys in the mission's Air logistics section, except `relief_pool`, which can only be written in the file. `relief` or `continuous_cap` are accepted for `continuous`, `aar` or `air_refuel` for `refuel` (names of the side's line and of the doctrines).

```toml
# (extract)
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

Volume 2 (2.6) describes these behaviours in detail.

**Aircraft wanted on station**: the key `on_station` (integer, `en_station` accepted) says how many aircraft the designer wants on station at a time for a mission with a station (combat air patrol, airborne early warning, air-to-air refuelling). STORM Editor sets it with the − and + buttons of its "On station" section and works out from it the number of aircraft to assign; the built-in editor sets it in the mission's **Aircraft wanted on station** field (2.8); STORM shows it in the Missions window, next to the number the simulation actually keeps on station (half of the aircraft with the continuous patrol, all of them without). It orders nothing: the number of aircraft assigned, with or without continuous patrol, decides.

```toml
# (excerpt)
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

## 6.9 Loader messages

All mission messages begin with `mission` followed by the name of the mission.

| Message | Cause |
|---|---|
| `mission …: unknown side "…"` | unknown side |
| `mission …: unknown kind "…"` | unknown type (see 6.2.1) |
| `mission …: zone needed` | zone missing for a type that requires it |
| `mission …: lead must name an earlier mission` | escort without `lead`, or escorted mission written further down or non-existent |
| `mission …: fallback needed` | delaying action or screen without a fallback zone |
| `mission …: count needed (mines of the field)`, `mission …: count … (1 to 10000)` | mine laying without a number of mines, or a number out of bounds |
| `mission …: spacing_m … (50 to 2000)` | spacing out of bounds |
| `mission …: a zone or a channel, not both`, `mission …: a channel needs at least 2 points [lat, lon]`, `mission …: channel_width_m needed`, `mission …: channel_width_m … (100 to 20000)` | mine clearance channel badly described |
| `mission …: start needed`, `mission …: destination needed` | convoy without a gathering point or a destination |
| `mission …: speed_kt … (1 to 40)`, `mission …: loss_pct … (0 to 100)`, `mission …: route point … outside the globe` | convoy: speed, threshold or itinerary point out of bounds |
| `mission …: escort "…" is not a unit of the mission` | escort missing from `units` |
| `mission …: escort_jam is for escort missions` | `escort_jam` (or `brouillage`) set on a mission that is not an escort |
| `mission …: missing release_distance_km` | `standoff = true` without a release distance |
| `mission …: standoff requires a strike mission` | `standoff` on a mission that is not a strike |
| `mission …: invalid release distance` | release distance zero or negative |
| `mission …: only strict release_policy is supported` | `release_policy` other than `"strict"` |
| `mission …: invalid munition_transit_min` | munition flight time negative or out of bounds |
| `mission …: release settings require standoff = true` | `release_distance_km`, `release_policy` or `munition_transit_min` without `standoff = true` |
| `mission …: keys of another kind of mission (…)` | key of another kind of naval mission |
| `mission …: air keys and waypoints are not for a naval mission` | air logistics or waypoints on a naval mission |
| `mission …: line needs 2 points [lat, lon] (… given)` | screen without a line, or a line without exactly two points |
| `mission …: a screen holds a line …, not a zone` | screen with a `zone` |
| `mission …: screen: line of … km (0.2 to 100 km)` | screen line too short or too long |
| `mission …: depth_m …`, `mission …: ratio …` | depth outside 0 to 20,000 m, ratio outside 0.5 to 20 |
| `mission …: line, depth_m and ratio are for a screen (couverture)` | screen key on another type |
| `mission …: supported needed …`, `mission …: supported must name an earlier mission` | fire support without a mission supported, or a mission written further down or missing |
| `mission …: support: mission … is a support mission itself` | fire support of another fire support |
| `mission …: supported is for a fire support (soutien)` | `supported` on another type |
| `mission …: unit "…" is not a ground unit` | non-ground unit in a screen |
| `mission …: unit "…" carries no field or rocket artillery` | unit without artillery in a fire support |
| `mission …: fallback is for a delaying action (freinage) and a screen (couverture)` | `fallback` on another type |
| `mission …: from needed`, `mission …: to needed` | resupply without a departure or arrival base |
| `mission …: no air base named "…"` | unknown resupply base |
| `mission …: the two bases are the same` | identical (or coinciding) departure and arrival bases |
| `mission …: empty manifest` | empty or zero load |
| `mission …: unknown weapon "…"` | unknown weapon in the load |
| `mission …: no unit named "…"` | named unit does not exist |
| `mission …: no mission named "…"` | `after` or `cancel_with` names a non-existent mission |
| `mission …: mission "…" is of the other side` | linked mission of the other side |
| `mission …: after_on, after_delay_min and take_units need after` | chaining key without `after` |
| `mission …: unknown after_on "…" (done, failed, ended)` | unknown condition |
| `mission …: after_delay_min must not be negative` | negative delay |
| `mission …: … the chain loops back to it`, `… the linked cancellation loops back to it`, `… cannot be linked to itself` | chaining or cancellation loop |
| `mission …: tot_min must not be negative` | negative time on target |
| `mission …: … a time on target needs a strike or SEAD mission` | `tot_min` on another type |
| `mission …: no aircraft of the mission has a published configuration matching "…"` | `loadout` not found |
| `mission …: waypoints are for air missions (not escorts)` | waypoints on a mission that has no modifiable flight plan |
| `mission …: unknown waypoint kind "…" (transit, ip, station, egress)` | unknown point type |
| `mission …: waypoint outside the globe` | latitude or longitude out of bounds |
| `mission …: station points are for patrols, sweeps, early warning and tankers` | `station` point on a mission without a station |
| `mission …: waypoint speed and altitude must be positive` | zero or negative speed, negative altitude |
| `mission …: transit points come before the station and egress points` | order of the points |
| `mission …: at most 30 waypoints` | plan too long |
| `mission …: zone or axis needed`, `… a zone or an axis, not both` | electronic support with neither a zone nor an axis, or with both |
| `mission …: axis takes two [lat, lon] points (… given)`, `… axis point … outside the globe`, `… the axis must be at least 10 km long` | malformed axis |
| `mission …: speed_kt … (more than 0)`, `… start_min … (0 or more)`, `… end_min must come after start_min` | invalid speed or times |
| `mission …: axis, start_min and end_min are for electronic support missions (soutien-electronique)` | electronic support key on another type |
| `mission …: speed_kt is for convoy (convoi) and electronic support missions (soutien-electronique)` | `speed_kt` on a type other than the convoy or the electronic support |

For links and planning, the message comes from the engine; the loader does not add the mission's name when the engine has already written it: `mission Frappe: the chain loops back to it`.
