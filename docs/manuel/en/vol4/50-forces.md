# 5. Sides, units, formations, bases

This chapter describes the tables that place the forces: units, formations, air bases and routes, then those that organise them: air defence batteries, command posts and planned targets.

## 5.1 Sides and nations

A scenario pits two sides against each other, `blue` and `red` (4.3.3). A unit's side does not depend on the nation of its platform: a MiG-29 can be blue, a C-130H attached to Sweden can serve the Polish side.

A unit's **nation** nevertheless matters in three cases:

- **stores and configurations reserved** to certain nations (a British Typhoon carries ASRAAM, a German one does not);
- the **satellites** available to each side, allocated by nation and by alliance (11.2);
- the **territories** of geopolitics, formed by default from the countries of each side's units (11.4).

Each unit receives a nation at loading, among those that operate its platform: the one given by the unit's `nation` key; failing that, that of its formation if the platform is in service there; failing that, the one among the platform's nations that weighs most in the side (each unit of the side counts towards the nations of its platform, in equal shares). A platform with no nation gives none.

## 5.2 Units: `[[unit]]`

:::fiche [[unit]]
**Role**: places a unit, or several identical units, with its starting orders.
**Required keys**: `name`, `platform`, `side`; and a position: `lat` and `lon`, or `base` (aircraft), or `ship` (embarked aircraft).
**Optional keys**: `count`, `base`, `ship`, `lat`, `lon`, `alt_m`, `depth_m`, `speed_kt`, `heading`, `goto`, `patrol`, `route`, `delay_min`, `emcon`, `roe`, `loadout`, `stores`, `stock`, `nation`, `embarked_in`, `disembark_at`, `airdrop_at`.
**Defaults**: `count = 1`; altitude 6,000 m; depth 50 m; speed according to type; no delay; emissions according to type; the side's rules of engagement (tight by default); load from the equipment database.
**Checks**: platform, side, base, ship, route, nation, weapons and stores checked (5.2.8).
**See also**: 2.5.4 (the editor's unit card), 6 (missions), volume 2 (behaviours).
:::

| Key | Type | Unit | Default | Role |
|---|---|---|---|---|
| `name` | string | — | required | unit name; with `count` > 1, the units are called “name 1”, “name 2”… |
| `platform` | string | — | required | platform key (or its exact name in the database) |
| `side` | string | — | required | `blue` or `red` |
| `count` | integer | — | 1 | number of identical units |
| `lat`, `lon` | numbers | degrees | — | starting position |
| `base` | string | — | — | air base the unit belongs to (name of a `[[base]]`) |
| `ship` | string | — | — | embarked aircraft: name of a ship with a flight deck written above |
| `alt_m` | number | m | 6,000 | flight altitude of an aircraft |
| `depth_m` | number | m | 50 | depth of a submarine |
| `speed_kt` | number | kt | according to type | ordered speed |
| `heading` | number | degrees | towards the destination, otherwise north | facing at the start |
| `goto` | [lat, lon] | degrees | — | destination |
| `patrol` | string | — | — | route travelled in a loop |
| `route` | string | — | — | route followed once |
| `delay_min` | number | min | 0 | delay before the starting orders |
| `emcon` | string | — | according to type | emissions at the start |
| `roe` | string | — | the side's | rules of engagement |
| `loadout` | string | — | — | published configuration (key or part of the name) |
| `stores` | list of `{ weapon, count }` | — | database load | chosen stores |
| `stock` | list of `{ weapon, count }` | — | — | aircraft carrier magazine |
| `nation` | string | two-letter ISO code | 5.1 | nation of the unit |
| `embarked_in` | string | — | — | land unit aboard this carrier at the start (5.2.9) |
| `disembark_at` | [lat, lon] | degrees | — | carrier: sets its units down at this point of its route (5.2.9) |
| `airdrop_at` | [lat, lon] | degrees | — | carrying aircraft: drops its units when passing this point (5.2.9) |

### 5.2.1 Position and start

A unit's starting point is decided as follows, in this order:

1. an aircraft that has `ship` starts **on the deck** of that ship;
2. a unit that has `lat` and `lon` starts at that position (an aircraft **airborne**, at its altitude `alt_m`, even if it has a base);
3. an aircraft that has only `base` leaves **from its base**;
4. otherwise, loading fails: `unit …: give lat/lon or a base`.

`base` and `ship` are mutually exclusive (`unit …: give a base or a ship, not both`). For an aircraft that has a position, the base remains its home base: it returns and rearms there.

The units of a group (`count` greater than 1) start lined up from west to east, 600 m apart, starting from the given position.

The starting **facing** is that of `heading`, otherwise that of the destination (`goto`), otherwise north. It matters for a land unit, which presents its front armour to the enemy, and for a ship that starts under way.

### 5.2.2 Altitude, depth, speed

| Unit type | Altitude or depth | Default speed |
|---|---|---|
| Aircraft | `alt_m`, 6,000 m by default; also held in transit | the platform's cruising speed at that altitude |
| Surface ship | surface | 60 % of its maximum speed |
| Submarine | `depth_m`, 50 m by default (the sign is ignored: `80` and `-80` give a depth of 80 m) | 60 % of its maximum speed |
| Land vehicle | ground | its road speed |
| Fixed facility | ground | none: it does not move |

`speed_kt` replaces the default speed. A surface unit at anchor is written with a very close destination and a low speed, like the ships of the Sevastopol raid (`goto` 0.01° from the position, `speed_kt = 4`).

### 5.2.3 Starting orders

Three keys give a movement order:

| Key | Order | For |
|---|---|---|
| `goto = [lat, lon]` | go to this point | any mobile unit |
| `patrol = "route"` | travel the route in a loop | any mobile unit; an aircraft flies a combat air patrol on it (return to base, refuelling) |
| `route = "route"` | follow the route once, point after point, and stop at the last one | any mobile unit; a transit corridor |

`route` combines neither with `patrol` nor with `goto`: `unit …: route with patrol or goto`. Also avoid combining `patrol` and `goto`; the editor flags it as an error.

**Ground alert: `alert`.** A based aircraft (key `base`) can start **on alert**: `alert = true` (`alerte` is accepted). Armed and fuelled, it waits on the ground for an order from the player or the AI (destination, attack, escort, mission) and takes off at once, without turnaround delay (volume 2, 2.1.2). It is the posture of an air policing alert. The key excludes `lat`/`lon`, `patrol`, `route` and `goto`.

```toml
# (extract)
[[unit]]
name = "Rambo"
platform = "dbs:aircraft:eurofighter-typhoon"
side = "blue"
count = 4
base = "Ämari"
alert = true
```

During the simulation, any movement order given to the unit by the player or the AI (destination, stop, mission, return to base) ends the route. A unit placed in a scenario mission (chapter 6) obeys its mission.

### 5.2.4 The delay: `delay_min`

`delay_min` delays the unit's **starting orders** (destination, patrol, route, altitude): the unit is present from the start, but only sets off at the end of the delay. An aircraft attached to a base that has a starting order and a delay **waits on the ground** until the set time, then takes off; an embarked aircraft waits on the deck. This is the way to write a second wave or a ground alert.

A unit with no starting order has nothing to delay: its `delay_min` has no effect (it appears in the timeline, but nothing happens at the set time). To hold a unit back without giving it an order, place it in a mission with a delayed start (6.2.2) or in a geopolitics reinforcement (9.3).

### 5.2.5 Emissions and rules of engagement

| Key | Accepted values | Meaning |
|---|---|---|
| `emcon` | `silence` (`silent`), `navigation` (`nav`), `radars` (`radar`, `veille`), `actif` (`tout actif`, `active`, `all`) | state of emissions at the start (volume 2, 5.5); without the key, the default state of the unit type |
| `roe` | `libres` (`free`, `armes libres`), `restreintes` (`tight`, `armes restreintes`), `tenues` (`hold`, `armes tenues`) | rules of engagement specific to the unit, which override those of the side (volume 2, chapter 6) |

Upper and lower case make no difference. A side's rules of engagement are “tight” at the start; an AI commander switches its side to weapons free when it takes command, except with the cautious profile (volume 3, 1.1.4). A unit that has its own `roe` key keeps its rules.

```toml
# (excerpt)
[[unit]]
name = "Big Fred ouest"
platform = "dbs:ground:snar-10m1"
side = "red"
lat = 54.490
lon = 20.020
emcon = "radars"
```

### 5.2.6 Stores: `stores` and `loadout`

By default, a unit receives the **load** that the equipment database gives its platform, limited to the stores its nation uses. Two keys change it.

**`stores`** gives the unit's complete list of stores, weapon by weapon: `{ weapon = "munition key", count = number }`. The list **replaces** the load: a weapon that does not appear in it is not carried, except for decoys (chaff, flares, acoustic decoys), which remain if the list does not name them. Each weapon must be among the platform's compatible stores, be used by the unit's nation, fit within the shared launchers or magazines and, for an aircraft, not exceed its payload.

```toml
# (excerpt)
stores = [{ weapon = "dbs:munition:r-77-1", count = 4 }, { weapon = "dbs:munition:r-73", count = 2 }]
```

**`loadout`** chooses a **published configuration** of the platform, by its key or by part of its name (ignoring case): the weapon numbers of the configuration replace the load. Only the configurations allowed to the unit's nation are searched. If none matches, the message lists those that exist, with their key and name.

If `stores` and `loadout` are given together, `stores` wins and `loadout` is ignored.

**Drop tanks.** Drop tanks are stores like the others, filed in the database among the munitions: `{ weapon = "dbs:munition:fuel-tank-1000l-eurofighter", count = 2 }`, for example. Their fuel is added to the aircraft's at the start of the simulation and at each take-off. The published configurations of the combat aircraft that carry them in service already include them (volume 2, 2.1.2).

:::conseil
To find out a platform's compatible stores and configurations, open its card in the editor (Forces tab): the Stores heading lists each compatible weapon with its default number and the capacity of shared launchers, the Published configuration menu lists the configurations. Set them in the editor, then read the saved file.
:::

### 5.2.7 Aircraft carriers and embarked aircraft

A ship whose platform has a flight deck receives its catapults and its capacity. An embarked aircraft is written with `ship = "ship name"`: it starts on the deck, and waits there for an order. If it has a patrol, a destination or a route, it is catapulted at the start or at the end of its `delay_min`; otherwise, it waits for the player (or the AI) to give it an order. The ship must be a unit written **above** in the file and have a flight deck; the number of aircraft on board is limited by the published capacity.

The **`stock`** key of an aircraft carrier fills its munitions **magazine**, where its aircraft rearm; it requires a single unit (`count` equal to 1).

```toml
# (excerpt)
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

This fragment cites a route “Patrouille du groupe” that must exist in the file (5.6).

Other capabilities come from the platform alone, without a key: a transport aircraft carries up to its published payload (for resupply, 6.5), a tanker aircraft gives fuel in flight, a support ship carries fuel for other ships.

### 5.2.8 Loader messages

| Message | Cause |
|---|---|
| `unit …: no platform "…" in the base` | unknown platform key or name |
| `unit …: unknown side "…" (blue or red; bleu, rouge)` | side other than `blue`, `red`, `neutral` or their French forms (4.3.3) |
| `unit …: no base "…"` | `base` names no `[[base]]` |
| `unit …: give a base or a ship, not both` | `base` and `ship` together |
| `unit …: no ship named "…" before it in the file` | unknown ship or one written further down |
| `unit …: … has no flight deck` | the ship cited has no flight deck |
| `unit …: only an aircraft or an underwater vehicle can be embarked on a ship` | `ship` on a unit that is neither an aircraft nor an underwater vehicle |
| `unit …: give lat/lon or a base` | no position |
| `unit …: … has no flight model`, `… has no sea model` | platform without a flight or navigation model in the database |
| `unit …: unknown emcon "…"`, `unit …: unknown roe "…"` | value not accepted (5.2.5) |
| `unit …: no route "…"` | unknown route |
| `unit …: route with patrol or goto` | incompatible orders (5.2.3) |
| `unit …: nation "…" does not use … (…)` | `nation` not among the platform's nations (listed in brackets) |
| `unit …: a stock needs a single unit` | `stock` on a unit with a `count` greater than 1 |
| `unit …: unknown weapon "…"` | unknown magazine weapon |
| `unit …: embarked_in needs a single unit` | `embarked_in` on a unit with a `count` greater than 1 |
| `unit …: embarked_in: no unit named "…"` | unknown carrier |
| `unit …: embarked_in …: its carrier is on another side` | carrier of another side |
| `unit …: embarked_in …: no room aboard (…)` | no room left aboard, carrier without a transport capacity, or a unit that cannot be carried (it is not a land unit) |
| `unit …: embarked_in …: cannot be carried by it` | the unit would carry itself, or already carries its carrier |
| `unit …: disembark_at and airdrop_at need a single unit` | `disembark_at` or `airdrop_at` on a unit with a `count` greater than 1 |
| `unit …: give disembark_at or airdrop_at, not both` | both keys on the same unit |
| `unit …: airdrop_at is for an aircraft (disembark_at for a vehicle or a ship)` | `airdrop_at` on a unit that is not an aircraft |
| `unit …: disembark_at is not for a fixed-wing aircraft (airdrop_at)` | `disembark_at` on a fixed-wing aircraft |
| `unit …: alert is for an aircraft at its base, with no position, patrol, route or goto` | `alert` on a unit that is not a based aircraft, or with a position or a departure order |
| `…: store "…" not compatible (compatible: …)` | weapon in `stores` outside the platform's stores |
| `…: store "…" not used by …` | weapon reserved to other nations |
| `…: n stores in "…", which holds … (…)` | shared launcher or magazine overfilled |
| `…: stores of … kg, over the payload of … kg` | stores too heavy for the aircraft |
| `…: no published configuration matching "…" (…)` | `loadout` not found; the existing configurations are listed |

The last four messages start with the platform name, not the unit name.

### 5.2.9 Troop transport: `embarked_in`, `disembark_at`, `airdrop_at`

A land unit can start **aboard** a carrier: an infantry team or section in its personnel carrier, vehicles in an amphibious ship or a transport aircraft, a team in a helicopter. The carrier takes its units wherever it goes and sets them down on the order of the player, of the AI (land vehicles only) or of the scenario. The rules (capacities, delays, loss of the carrier) are described in volume 2, section 4.7.

| Key | On | Effect |
|---|---|---|
| `embarked_in = "name"` | the carried unit | it starts aboard the named unit, at its position |
| `disembark_at = [lat, lon]` | the carrier | it follows its start orders; within 300 m of the point it stops, sets all its units down after its delay (1 min vehicle, 2 min aircraft, 10 min ship), then goes on |
| `airdrop_at = [lat, lon]` | a carrying aircraft | it drops all its units when it passes within 1 km of the point, with no delay; they land on a circle of 300 m around the point |

Conditions for `embarked_in`: the carried unit is a single land unit (`count = 1`); the carrier is a single unit of the same side, written anywhere in the file, whose platform publishes a transport capacity; there is enough room aboard (persons, payload mass, number of vehicles). The carried unit's position has no effect: it takes that of its carrier.

`disembark_at` and `airdrop_at` are written on the **carrier**, a single unit, one or the other. Both orders are given at the start of the simulation and wait for the carrier to pass the point: give it a destination or a route that leads there (`goto`, `route`, `patrol`). `disembark_at` is not accepted on a fixed-wing aircraft, nor `airdrop_at` on a unit that is not an aircraft: the loader refuses the file (5.2.8).

```toml
# (excerpt)
[[route]]
name = "North axis"
points = [[54.10, 22.90], [54.18, 23.05], [54.25, 23.20]]

[[unit]]
name = "Stryker 1"
platform = "dbs:ground:stryker-m1126"
side = "blue"
lat = 54.10
lon = 22.90
route = "North axis"
disembark_at = [54.18, 23.05]

[[unit]]
name = "Javelin 1"
platform = "dbs:ground:javelin-team"
side = "blue"
lat = 54.10
lon = 22.90
embarked_in = "Stryker 1"

[[unit]]
name = "C-130 drop"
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
embarked_in = "C-130 drop"
```

“Stryker 1” follows the axis, stops at the second point, sets “Javelin 1” down after one minute, then goes on to the last point. “C-130 drop” drops “Stinger 1” when it passes within 1 km of the last point of the axis, on its way to its destination.

:::attention
A land vehicle of a side given to the AI also sets its units down by itself, 1.5 km from its destination or 2 km from an enemy, as soon as it stops (volume 3, 5.4.2). A `disembark_at` key on that vehicle takes precedence: the AI gives no other set-down order while it waits.
:::

## 5.3 Formations: `[[formation]]`

:::fiche [[formation]]
**Role**: places in one go a real formation from the equipment database (company, battery, battalion, squadron, naval group, facility template), sub-formations included.
**Required keys**: `name`, `formation`, `side`, `lat`, `lon`.
**Optional keys**: `nation`, `heading`, `goto`, `speed_kt`, `delay_min`, `roe`, `emcon`, `replace`, `base`, `ship`, `alt_m`.
**Defaults**: `heading = 0` (north); `delay_min = 0`; speed towards the destination 15 m/s (about 29 kt); squadron airborne at 6,000 m.
**Checks**: known formation, homogeneous composition, squadron keys reserved to squadrons, known replacements.
**See also**: 2.5.7, volume 2 (4.2 land formations), volume 3 (8.2 garrisons).
:::

| Key | Type | Unit | Default | Role |
|---|---|---|---|---|
| `name` | string | — | required | formation name; its vehicles are called “name 01 platform”, “name 02 platform”… |
| `formation` | string | — | required | formation key (`dbs:formation:…`) or its exact name |
| `nation` | string | ISO code | — | nation, to choose among formations with the same name |
| `side` | string | — | required | `blue` or `red` |
| `lat`, `lon` | numbers | degrees | required | position of the head |
| `heading` | number | degrees | 0 | direction the formation faces |
| `goto` | [lat, lon] | degrees | — | destination of the whole formation |
| `speed_kt` | number | kt | — | speed of the vehicles |
| `delay_min` | number | min | 0 | delay before leaving for `goto` |
| `roe` | string | — | — | rules of engagement of all vehicles |
| `emcon` | string | — | — | emissions of all vehicles |
| `replace` | list of string pairs | — | — | replaced vehicles: `[["name in the database", "name of the replacement"]]` |
| `base` | string | — | — | squadron: base where it waits on the ground |
| `ship` | string | — | — | squadron: aircraft carrier where it waits on the deck |
| `alt_m` | number | m | 6,000 | squadron with neither base nor ship: flight altitude |

### 5.3.1 What a formation creates

The loader unfolds the formation from the equipment database with its sub-formations (up to six levels), in the order of their members, and creates one unit per vehicle. Members that STORM does not simulate (infantry, towed pieces without a model) are left aside. The vehicles take the formation's side, nation, rules of engagement, emissions and speed, and take its orders together: a destination given to the formation (`goto`) starts at the end of `delay_min`.

The vehicles line up **behind the head**, in rows of four, facing `heading`:

| Formation | Lateral spacing | Spacing between rows |
|---|---|---|
| land | 100 m | 200 m |
| site of fixed facilities | 300 m | 300 m |
| naval group | 1,000 m | 2,000 m |
| airborne squadron | 500 m | 1,000 m |

:::attention
The vehicles of a formation are cited by their full name, numbered on two digits and followed by the name of their platform in the database: “Garnison ouest 01” followed by the vehicle's name in the database. To cite them in a mission or an objective, open the scenario in the editor and run Check, or try it: the map and the in-simulation order of battle show these names. A “protect” objective or a battery is better suited to units written one by one.
:::

### 5.3.2 Squadrons and naval groups

A formation of aircraft (a **squadron**) can only contain aircraft: `formation …: aircraft and other vehicles mixed`. Three starts are possible:

- with `base`: the squadron is parked on that base and waits on the ground for its first order;
- with `ship`: it is parked on the deck of that aircraft carrier;
- with neither: it starts airborne above its position, at `alt_m` (6,000 m by default).

`base`, `ship` and `alt_m` are reserved to squadrons (`formation …: base, ship and alt_m are for a squadron`); `base` and `ship` are mutually exclusive. A parked squadron with a destination takes off at the set time and flies in line abreast, each aircraft towards its own point.

A **naval group** (aircraft carrier and escort, for example `dbs:formation:fr-cdg-carrier-group`) lines up in columns 1,000 m apart and rows 2,000 m apart.

### 5.3.3 Replacing vehicles

`replace` substitutes one model for another throughout the formation, by their **names** in the equipment database: a tank company of one model receives another model. Each pair gives the name of the formation's vehicle, then that of the replacement:

```toml
# (excerpt)
replace = [["Leopard 2A4", "Leopard 2A5"]]
```

An unknown replacement makes loading fail: `formation …: no vehicle "…" in the base`. A name in the formation that matches none of its vehicles has no effect.

### 5.3.4 The nation of a formation

The formation's nation passes to its vehicles when their platform is in service in that country. Otherwise, the vehicle takes the most represented nation in its side, and loading flags it with a warning, without failing: “Formation {name}: {nation} does not use {platform} (nations: {list}); its vehicles take the side's most present nation.” The editor shows this warning under Check.

### 5.3.5 Loader messages

| Message | Cause |
|---|---|
| `formation …: no formation "…" in the base` | unknown key or name (and nation) |
| `formation …: no vehicle of the base in it` | no simulated member in the formation |
| `formation …: aircraft and other vehicles mixed` | squadron mixed with non-air vehicles |
| `formation …: base, ship and alt_m are for a squadron` | squadron key on a land or naval formation |
| `formation …: give a base or a ship, not both` | `base` and `ship` together |
| `formation …: no vehicle "…" in the base` | unknown replacement |

The vehicles of a formation then go through the unit checks (5.2.8): an unknown `base`, for example, gives `unit …: no base "…"` with the vehicle's name.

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

## 5.4 Facilities and sites

A platform of the facility domain (`dbs:facility:…`) does not move: no speed, no movement order. It is placed like a unit (`lat`, `lon`). The database's facility templates are formations: the air base template (`dbs:formation:xx-air-base`, twenty facilities: one runway, twelve shelters, two hangars, two tanks, two depots, one buried command post) is placed on a base to make it vulnerable, and its facilities serve aircraft within 3 km. A buried command post (`dbs:facility:command-bunker`) can serve as a side's command post (5.8).

## 5.5 Air bases: `[[base]]`

:::fiche [[base]]
**Role**: declares a named air base, the attachment point of aircraft and, with its stock, a place for rearming and an end point for resupply.
**Required keys**: `name`, `lat`, `lon`.
**Optional keys**: `elevation_m`, `stock`.
**Defaults**: `elevation_m = 0`; no stock.
**Checks**: each weapon in the stock must exist (`base …: unknown weapon "…"`).
**See also**: 2.5.8, 5.4, 6.5 (resupply), volume 2 (2.2).
:::

| Key | Type | Unit | Default | Role |
|---|---|---|---|---|
| `name` | string | — | required | name, cited by units (`base`) and resupply missions (`from`, `to`) |
| `lat`, `lon` | numbers | degrees | required | position of the runway |
| `elevation_m` | number | m | 0 | field elevation |
| `stock` | list of `{ weapon, count }` | — | — | munitions in stock |

Aircraft attached to the base rearm there from the stock: a missile fired and replaced is one missile fewer in the stock. A base without stock receives aircraft, but does not rearm them. The same weapon cited twice is added up.

```toml
# (excerpt)
[[base]]
name = "Chkalovsk"
lat = 54.766
lon = 20.397
elevation_m = 40
stock = [{ weapon = "dbs:munition:r-77-1", count = 120 }, { weapon = "dbs:munition:r-73", count = 80 }]
```

## 5.6 Routes: `[[route]]`

:::fiche [[route]]
**Role**: declares a named line of points, followed in a loop (`patrol`) or once (`route`) by the units that cite it.
**Required keys**: `name`, `points`.
**Optional keys**: none.
**Defaults**: none.
**Checks**: at least one point (`route …: no point`); the editor requires two.
**See also**: 2.6, 5.2.3.
:::

| Key | Type | Unit | Role |
|---|---|---|---|
| `name` | string | — | name cited by `patrol` or `route` |
| `points` | list of [lat, lon] | degrees | points in the order of travel |

An aircraft on patrol flies a loop between the points and keeps the behaviour of combat air patrols: it returns to its base at its bingo fuel level. A two-point route makes a racetrack.

```toml
# (excerpt)
[[route]]
name = "Orbite A-50"
points = [[54.75, 20.40], [54.90, 21.20]]
```

## 5.7 Air defence batteries: `[[battery]]`

:::fiche [[battery]]
**Role**: links launchers and their radar into an air defence battery, with an optional fire control post.
**Required keys**: `name`, `members`.
**Optional keys**: `cp`.
**Defaults**: no fire control post.
**Checks**: each member and the post must be units of the scenario (`battery …: no unit named "…"`).
**See also**: volume 2 (chapter 6, engagements).
:::

| Key | Type | Role |
|---|---|---|
| `name` | string | battery name |
| `members` | list of unit names | launchers and radars of the battery |
| `cp` | unit name | fire control post of the battery |

Members are cited by their unit name, numbered where applicable. The members of a battery fight together: a launcher whose missile needs a fire control channel only fires through the battery, whose channels are those of its living members as long as one of them has an air surveillance radar switched on; self-guided missiles (infrared, active radar) fire freely. As long as the fire control post is alive (or if none is designated), the side shares out the targets among its batteries; once the post is destroyed, each battery chooses its own, and several may fire at the same aircraft.

```toml
# (excerpt)
[[battery]]
name = "Batterie Buk Kaliningrad"
cp = "Kupol 1"
members = ["Buk 1", "Buk 2", "Buk 3", "Buk 4", "Buk 5", "Buk 6"]
```

## 5.8 Command: `[[command]]`

:::fiche [[command]]
**Role**: designates a side's command post, sets the scenario's order delays and the tactical reflexes of the side's units.
**Required keys**: `side`.
**Optional keys**: `post`, `delays`, `reflexes`.
**Defaults**: no post; delays `none`; reflexes on.
**Checks**: known side (`command: unknown side "…"`), existing post (`command: no unit named "…"`), known delays (`command: unknown delays "…" (none, simplified, realistic)`).
**See also**: 2.10, volume 2 (8.0 networks and 8.1 order delays), volume 3 (8.5.5).
:::

| Key | Type | Values | Role |
|---|---|---|---|
| `side` | string | side | side concerned |
| `post` | unit name | — | unit that serves as the side's command post |
| `delays` | string | `none`, `simplified`, `realistic` | order delays of the **scenario** |
| `reflexes` | boolean | `true`, `false` | tactical reflexes of the side's units (evasion, torpedo avoidance, smoke, return when out of air-to-air munitions, facing the threat) |

**The command post.** A side's orders leave from its post and follow its communication networks down to the units; a unit out of range does not receive the order (volume 2, 8.0). A command post without its own means of communication, such as a buried post, receives all the means of its side and relays them: it acts as headquarters.

**Order delays** are a setting for the whole scenario: `none` (orders arrive immediately), `simplified` (transmission time to the unit) or `realistic` (plus the echelon's action time). Write them on a single `[[command]]` line; the loader refuses a second line giving them. The player can override them in their Options. The editor writes this setting in the first `[[command]]` line, which it creates for the blue side if none exists.

```toml
# (excerpt)
[[command]]
side = "red"
post = "PC Flotte de la Baltique"
delays = "simplified"

[[command]]
side = "blue"
post = "PC Corps multinational Nord-Est"
```

## 5.9 Planned targets: `[[planned_target]]`

:::fiche [[planned_target]]
**Role**: gives a side, from the start, knowledge of enemy facilities designated by name; they are identified contacts of that side until they are destroyed.
**Required keys**: `side`, `units`.
**Optional keys**: none.
**Defaults**: none.
**Checks**: known side (`planned_target: unknown side "…"`), existing units (`planned_target: no unit named "…"`) belonging to the opponent (`planned_target: "…" is of side …`).
**See also**: volume 3 (8.4.3).
:::

| Key | Type | Role |
|---|---|---|
| `side` | string | side that knows the targets |
| `units` | list of unit names | enemy units known from the start |

A planned target can be struck from the first minute, by a scenario mission or by the AI, without waiting to detect it. Reserve it for fixed facilities that intelligence would locate before a real operation: command posts, runways, depots, missile sites.

```toml
# (excerpt)
[[planned_target]]
side = "blue"
units = ["PC de la flotte"]
```
