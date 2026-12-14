# Creating a scenario

A STORM scenario is a text file (TOML) that describes the theatre at the moment the simulation begins: the date, the weather, the forces of both sides, what each must achieve and who commands the opposing side. You prepare it in the **scenario editor** (Editors menu), or by hand in a text editor.

**STORM Editor**, installed with STORM (Start menu shortcut « STORM Editor »), builds the same file around the map: forces dragged from the catalogue, missions laid with their shape and handles, routes drawn point by point, events. Its own help opens with F1; volume 4 of the manual, chapter 13, describes it.

## In five minutes

1. **Editors → Scenario editor.** The window opens on a blank scenario. To start from an example: *File* tab → "Start from a scenario…" → a copy of a built-in scenario.
2. **General**: give a name, a short description (it appears on the home screen and in the briefing), the start date and time in UTC, then the weather.
3. **Forces**: in the **catalogue**, choose the side, search for a piece of equipment (for example *F-16*, *Visby*, *Terrible*), click "Place", then click its position on the map. Do the same for the red side.
4. **Command**: put the red side under the orders of the AI (doctrine, profile, level); otherwise it only carries out what the scenario makes it do.
5. **File**: "Check" (does the scenario build? how many units?), "Save", then "Try": a new simulation starts on your scenario, paused, with its briefing.

The saved scenario then appears on the home screen, under *Your scenarios*.

## The editor tabs

### Wizard and templates

**New with the wizard…** (File tab, or "New scenario" from the home screen) creates a scenario in four steps: **theatre** (Baltic, Suwałki, Gulf of Finland, Black Sea, North Sea, North Atlantic, Barents, Eastern Mediterranean: the map moves there, with seasonal weather), date and time; **sides** (player or AI, AI profile and difficulty); **forces** (group templates placed west of the centre for blue, east for red); **objectives and end** (central 30 km area to hold, take, deny…, duration, end when one side's objectives are decided). Everything can then be adjusted in the tabs. The first step also offers to **start from an existing scenario**: a built-in scenario is copied, the original does not change.

### Timeline

The **Timeline** tab shows on a time strip everything that is dated: delayed units and formations, missions, "endure" objectives, weather stages, end of the scenario. **Drag** a marker (5 min steps) to change its time; Ctrl+Z undoes; a click on a name opens the element.

### General

- **Name**, **description**: shown on the home screen, in the briefing and in the exercise banner.
- **Date**, **time (UTC)**: start of the simulated clock. The position of the sun and moon, the night and the sea temperature follow from it.
- **Random seed**: two simulations with the same seed and the same orders run exactly the same way; change it to get other draws.
- **Weather**: wind (direction it comes from, strength in knots), cloud cover in eighths, cloud base, visibility, temperature, precipitation. It acts on the sensors (radar, infrared, sight), on flight and on the sea.
- **End of the scenario** (optional): an end time ("Set an end time" suggests 12 h after the start), and ends on events:
  - **objectives decided**: all the objectives of the chosen side (blue, red, either side, both) are achieved or definitively missed;
  - **score gap**: one side leads by so many points;
  - **losses**: one side has lost a given percentage of its units (of all of them, or of one domain);
  - **no fire**: no shot for so many hours, counted from the first shot.

  The first end reached stops time, shows a banner and opens the debriefing with the verdict (decisive victory, victory, draw). "Continue anyway" lets the simulation run again; the verdict remains the one given at the end. "Hold", "deny" and "protect" are only decided at the end: until then they remain "in progress". Without any end, the simulation stops after the maximum duration set in the Options (96 h by default).

### Forces

**Catalogue**: all the equipment in the database, with its photo, filtered by domain (air, surface, submarines, land, installations) and by country, and searched by name, class, ship name or hull number. A class of ships or submarines unfolds into its named vessels (Le Triomphant, Le Téméraire, Le Vigilant, Le Terrible…). Choose the **side**, click "**Place**", then click on the map: the unit is created at that spot and its card opens. **Place in series** places several units in a row ("Rafale M", "Rafale M 2"…); Escape on the map or "Stop placing" ends it. On the map, **drag** a unit, a formation or a base to move it, and **click** it to open its card; the route to its destination is drawn dotted.

**Order of battle**: units are sorted by side, then by domain (air, surface, subsurface, land, installations), with the number of units and vehicles; each group folds (▾/▸). Tick units, a whole group, or use **Shift + click** (or Ctrl + click) on the map to select several. The selection bar then lets you:

- **Move…**: a click on the map brings the centre of the group there; you can also drag one of the selected units on the map, the others follow (destinations included);
- **Duplicate** (Ctrl+D): copies alongside, with numbered names;
- **Copy** (Ctrl+C) then **Paste** (Ctrl+V and a click on the map), in this scenario or another;
- change at once the **side**, the **delay**, the **rules of engagement** and the **emissions**;
- **Save as template**: the group (a carrier group, a battery…) joins the **group templates**, available in all scenarios; "Place" puts it in the side chosen for the catalogue, with a click on the map. Templates are written to the file `Documents\STORM\modeles-groupes.toml`: copy it to back them up or take them to another computer (Windows or Mac);
- **Delete** (Delete key): the units also disappear from the missions and objectives that named them.

**Undo and redo**: ↶ and ↷ at the top of the editor, or Ctrl+Z and Ctrl+Y, for any change since the scenario was opened. Ctrl+A selects all units, Escape clears the selection.

**Ranges and ruler**: the "Ranges" box of the order of battle draws on the map, around the selected units (or all of them if none is selected), the detection circle (thin line: the sensor with the longest reach, radar, sonar, sight or infrared) and the weapons circle (dashes: the weapon with the longest reach). "Ruler" measures a distance and a bearing on the map.

**Live checks**: the badge at the top of the editor is green (✓), orange (warnings) or red (errors); each tab shows the number of points to look at. A click on the badge opens the list; a click on a point opens the tab and element concerned. The editor flags a missing platform, a unit without a position, an aircraft without a base, a base or route that does not exist, a duplicate name, a mission without units or without an area, an objective without an area… and the engine also checks, half a second after each change, that the scenario builds.

**Test 10 min**: runs separately the first ten minutes of the scenario as it stands (the simulation in progress is not touched), then shows the units in working order and that have set off, the shots, the losses with their minute, the units sent to a destination that have not moved and the aircraft that have crashed; the tracks are shown on the map (greyed cross for a lost unit). It is a single draw, with the scenario's seed.

**Units** (aircraft, helicopters, ships, submarines, single vehicles, sites); the card only shows what applies to the type (altitude and departure base for an aircraft, depth for a submarine, neither speed nor destination for an installation), with the photo of the equipment:

- **Platform**: searched in the equipment database by its name or class. The key (`dbs:surface:visby`) fills itself in.
- **Side**: blue (the player) or red.
- **Number**: 4 identical fighters are then called "Sokol 1" to "Sokol 4".
- **Departure base** (aircraft): the aircraft starts from this air base, defined further down. Otherwise, a **position** taken on the map: an aircraft is then already in flight there.
- **Altitude** (aircraft), **depth** (submarines), **speed** in knots.
- **Destination**: point towards which the unit heads at the start ("On the map").
- **Start after**: delay in minutes before the unit sets off (a second wave, for example).
- **ROE**: free, tight (default), hold. **Emissions**: silent, navigation, radars, active. **Loads**: the number of each compatible weapon (by default, the database allocation); for an aircraft that has them, a **published configuration** sets at once the loads of a configuration taken from a source (for example "Air superiority" for the Gripen E: 7 Meteor and 2 IRIS-T). In the file: `loadout = "air-supremacy"` (the key, or part of the name).

**Land formations**: a company, a battery or a battalion from the database (`dbs:formation:…`, strengths taken from published organisations), with all its vehicles. Search for it by its name or its nation code (*PL*, *RU*…), place its head on the map, give its orientation (its vehicles line up behind), a destination, a speed and a delayed start if needed.

**Air bases**: name, position, elevation of the airfield. Aircraft that start from them name them as their departure base.


### Map

What is drawn on the map in addition to the units; "On the map", then a click (or a line, or a click and drag for the radius):

- **Routes** (patrols and corridors): a line of points, double-click to finish. In the card of any unit (aircraft, ship, submarine, vehicle; Forces tab), "Patrol (loop)" makes it follow the route endlessly, "Route (once)" makes it follow it point after point to the last one, where it stops. An order given to the unit during the simulation (destination, stop, mission) ends the route.
- **Minefields**: side, mine (search in the database), number, centre and radius; the mines are laid before the start, where the depth is suitable.
- **GNSS jamming zones**: centre, radius against the ground, radius against aircraft, optional spoofing (offset in km).
- **Satellite communications jamming zones**: centre and radius.

Jamming only has an effect if space is turned on.

**Polygon areas**: the area of an objective or mission is drawn as a **circle** (click, then drag for the radius) or as a **polygon** (points, double-click to close). The umpire judges the objective on the polygon; a naval patrol goes from one corner to another, at 60 % of the way from the middle; the AI plans with the circle that contains the polygon.

### Objectives

What each side must achieve, judged by the umpire at every moment and counted in the debriefing:

| Type | Achieved when… | To fill in |
|---|---|---|
| hold | no enemy land unit in the area | area |
| take | your land units are in the area and the enemy is no longer there | area |
| deny | no enemy unit of the chosen domains in the area | area, domains |
| destroy | the targeted enemy units in the area are destroyed | area |
| protect | the ticked units are still alive | units |
| endure | the time has elapsed | deadline in minutes |

The **area** is drawn on the map: press at the centre, drag for the radius, release. The **value** weighs in the debriefing score; the **phase** lets you chain objectives (phase 1, then 2…).

### Missions

Standing orders given from the start to named units, as the player does during the simulation with the Missions window: air patrol, sweep, strike (surface or land targets), escort (of another mission), defence suppression, surface or anti-submarine patrol, attack or defence of a land area, delay (with a fallback area), reconnaissance. Draw the area, tick the units of the side; altitude is set for air missions.

**Resupply**: choose the departure base and the arrival base, then the number of munitions of each type to carry per rotation (taken from the stock of the departure base), and tick *Rotations until cancelled* for continuous round trips. Tick one or more transport aircraft (A400M, C-130J, C-130H, C-17A, Il-76MD, Il-76MD-90A): each loads what it can carry (its published payload), flies to the arrival base, delivers its cargo there, then comes back. An aircraft shot down loses its cargo.

The AI creates its own missions if it commands a side: scenario missions are mainly for a scripted red side and for preparing the blue side.

**Delayed mission**: `delay_min = 30` on a mission only gives it to its units after 30 minutes; an aircraft starting from its base waits for it on the ground. In the editor, this delay is set by dragging the mission's marker in the Timeline tab, or in the mission's *Start after (min)* field.

**Links between missions**: under *Links with other missions*, a mission can wait for another mission of the same side (*After mission*, with its condition and a delay), take over its units, be cancelled with it (*Linked cancellation*) or share a time on target with other strikes (*Coordination group*). Details and an example in the chapter "Links between missions" below.

**Strike planning**: under *Planning*, the aircraft per flight, the aircraft ready before launch and the time on target (strikes and defence suppressions, in minutes after the start); at the bottom of the tab, *Coordination groups (chosen time)* gives a common time to the missions that name the group. The checks flag a time on a mission that is neither a strike nor a suppression, a negative value, a threshold greater than the units assigned, a group without a name, duplicated, or named by nobody. Ships and land launchers are ticked among the units of a strike just like aircraft. Details in the chapter "Strike planning" below.

### Command

- **Blue**: the player, or the AI (to watch two AIs face each other).
- **Red**: *scripted* (it follows the destinations, starts and missions of the scenario) or **AI**:
  - *NATO* or *Russia* doctrine;
  - *cautious*, *aggressive*, *methodical* or *opportunist* profile;
  - *recruit*, *veteran* or *expert* level.
- **Order delays** of the scenario: none, simplified (transmission time), realistic (plus the reaction time of the echelon). The player can override them in Options → Realism.

### File

- **File name**: saved in the scenarios folder (shown under the name), `.toml` extension.
- **Check**: builds the scenario with the equipment database and says how many units it contains, or what is wrong (platform not found, missing area…).
- **Save** writes the file even if it does not build yet: the work is not lost.
- **Try**: new simulation on this file (save first).

## Tips

- Start small: a few units on each side, one objective, then build it up, trying it often.
- A red side with neither AI nor orders stays still: give it destinations, missions, or hand it to the AI.
- Aircraft play their part better with a mission (patrol, strike) than with a mere destination.
- Fixed sites (radars, batteries, command posts) are units like any other: search for them by name (*SNAR-10*, *S-400*…).
- To see what the AI is doing during a trial: Ctrl+Shift+A (Ares mode, with its access code), then the AI decisions window; in the debriefing, the *AI intentions* tab shows all its decisions.

## What is set only in the file

A few elements of the format can only be set by hand in the file (they are kept when a scenario is opened and saved again):

- the AI's **initial intelligence** (`[[ai.intel]]`: what it believes it knows about the enemy at the start);
- air defence **batteries** (`[[battery]]`) and **command posts** (`post` in `[[command]]`);
- the replacement of vehicles in a formation (`replace`);
- **planned targets** (`[[planned_target]]`, see below);
- a unit's **weapon employment doctrine** (`[[weapon_doctrine]]` with `unit`, see below; the side's doctrine can also be set during the simulation, Doctrine window);
- weather stages beyond the first, the space weapons rule (`[space] roe`) and geopolitics (`[geopolitics]`).

Routes, weather zones and fronts, minefields, jamming zones, polygon areas and a mission's delay (Timeline tab) are set in the editor.

Comments written by hand in a file (lines beginning with `#`) are not kept when the editor saves it again.

## The file, in more depth

The editor produces a file like this one, which you can also write or adjust by hand:

```toml
[scenario]
name = "Patrol off Gotland"
description = "A Swedish corvette facing two Russian fighters"
start = "2027-06-15T06:00:00Z"
seed = 1

[end]
hours = 6            # or at = "2027-06-15T12:00:00Z"
score_margin = 10    # optional; also objectives, attrition_pct, attrition_domains, quiet_hours

[weather]
wind_from = 270.0
wind_kt = 10.0
cloud_cover = 0.3
visibility_km = 20.0
temperature_c = 15.0

[[base]]
name = "Chkalovsk"
lat = 54.766
lon = 20.397
elevation_m = 40.0

[[unit]]
name = "Visby"
platform = "dbs:surface:visby"
side = "blue"
lat = 55.6
lon = 17.4
speed_kt = 16.0

[[unit]]
name = "Sokol"
platform = "dbs:aircraft:su-35s"
side = "red"
count = 2
base = "Chkalovsk"
alt_m = 8000.0

[[ai]]
side = "red"
doctrine = "russie"
profile = "prudent"
difficulty = "veteran"

[[objective]]
side = "blue"
name = "Survive"
kind = "proteger"
units = ["Visby"]
value = 10.0
```

The built-in scenarios, supplied with STORM ("Start from a scenario…" opens a copy), are commented and show all the possibilities, including those the editor does not set.


## Air bases: shelters, ammunition stocks, command post

Stocks are set in the editor (Forces tab, card of the base); installations and the command post are written in the file.

**Installations of a base.** For a base to be open to attack, installations are placed on it, one by one (`platform = "dbs:facility:…"`) or all together with the generic site `dbs:formation:xx-air-base` (1 runway, 12 shelters, 2 hangars, 2 tanks, 2 depots, 1 CP). An installation serves the aircraft of its side based less than 3 km away:

| Installation | Effect when it is out of action or destroyed |
|---|---|
| Runway | no more take-offs; a returning aircraft diverts to another runway in service, otherwise it waits |
| Tank | no more refuelling |
| Shelter, hangar | each aircraft on the ground occupies a shelter, then a hangar place (4 per hangar); shelter destroyed: aircraft destroyed; out of action: aircraft damaged and grounded until repaired. Surplus aircraft stay on the apron, exposed to nearby explosions |
| Depot | no more rearming as long as no depot is in service; a destroyed depot takes its share of the stock with it |
| Buried CP | can be the command post of the side (see below) |

**Ammunition stock.** An aircraft returning to its base rearms from the base stock, once per turnaround on the ground. Without a stock, it does not rearm.

```toml
[[base]]
name = "Chkalovsk"
lat = 54.766
lon = 20.397
elevation_m = 40.0
stock = [{ weapon = "dbs:munition:kh-31p", count = 24 }, { weapon = "dbs:munition:r-77-1", count = 60 }]
```

**Buried CP, command post of the side.** Designated as the command post, it receives all the means of communication of its side and becomes the root of its network. Out of action or destroyed, it leaves the network until it is repaired.

```toml
[[unit]]
name = "PC Chkalovsk"
platform = "dbs:facility:command-bunker"
side = "red"
lat = 54.770
lon = 20.400

[[command]]
side = "red"
post = "PC Chkalovsk"
```

## Resupply of bases by cargo aircraft

A resupply mission carries munitions from one base to another. **Nothing is created**: the cargo leaves the stock of the departure base and enters that of the arrival base.

```toml
[[unit]]
name = "Atlas 1"
platform = "dbs:aircraft:a400m"
side = "blue"
base = "Arrière"

[[mission]]
side = "blue"
name = "LOG-1"
kind = "ravitaillement"
from = "Arrière"
to = "Avant"
load = [{ weapon = "dbs:munition:gbu-38", count = 60 }, { weapon = "dbs:munition:aim-120c", count = 20 }]
repeat = true
units = ["Atlas 1"]
```

| Rule | Detail |
|---|---|
| Loading | On the ground at the departure base, weapon by weapon in the order of the load, within the limits of the stock and of the aircraft's published payload (launch mass of each munition; 100 kg if it is not published) |
| Flight | Like an aircraft returning to its base: runway closed, diversion, waiting |
| Delivery | On the ground at the arrival base; a base without a stock receives one |
| Rotations | `repeat = true`: the aircraft goes back for the rest until the mission is cancelled |
| Loss | An aircraft shot down loses its cargo (log: "shot down: n munitions lost") |
| AI | Every 10 min, a base of an AI side whose stock of a weapon has fallen below half its initial allocation is resupplied, up to that allocation, by the base that can spare the most (beyond half its own allocation), with a free transport aircraft |

During the simulation, the player creates the same mission in the Missions window (*Resupply*: bases, munitions, rotations; up to 4 weapons per rotation), then assigns transport aircraft to it.

## Planned targets

A fixed installation that a side's intelligence has located before the simulation begins: a command post, a depot, a runway. The side knows it from the start as an identified contact, and all its units can fire on it, even without a link, as if the objective had been given to them at the briefing.

```toml
[[unit]]
name = "PC de la flotte"
platform = "dbs:facility:command-bunker"
side = "red"
lat = 44.616
lon = 33.525

[[planned_target]]
side = "blue"
units = ["PC de la flotte"]
```

| Rule | Detail |
|---|---|
| Units | Named scenario units of the other side (otherwise the file is refused) |
| Contact | Identified from T+0, position to within 50 m; it does not age and only disappears when the installation is destroyed |
| Fire | Every unit of the side knows it, without going through the network; a strike mission on the area fires on it as soon as the weapon is in range (a Storm Shadow leaves just after take-off from Kulbakino) |
| Use | Fixed installations; a unit that moves keeps its starting position in the side's picture |

Complete example: the scenario *Raid on Sevastopol*, where two Su-24M taking off 30 minutes after the start fire their Storm Shadows at the fleet command post.

## Weapon employment doctrine

The number of rounds fired at a target and the firing range are set per target domain, for a side or for a unit:

```toml
[[weapon_doctrine]]
side = "blue"
domain = "surface"     # air, surface, land or subsurface
rounds = 2             # rounds per target, from 1 to 8
range_pct = 70         # firing range, from 30 to 100 % of the weapon's range

[[weapon_doctrine]]
side = "red"
unit = "Soobrazitelny"
domain = "air"
rounds = 3
```

| Rule | Detail |
|---|---|
| Default | 2 rounds against an aircraft at 85 % of the range; a salvo of 4 against a ship, 1 round against a land or subsurface target, at 90 % |
| Priority | The unit's setting takes precedence over the side's; a missing value keeps the default |
| Scope | Automatic fire and attack orders; self-defence against munitions stays at two interceptors |
| Simulation | Doctrine window, "Weapon employment" section (player's side) |

## Links between missions

Three links, optional and combinable, on a mission B of a side:

```toml
[[mission]]
side = "blue"
name = "SEAD-1"
kind = "suppression"
units = ["Viper 1", "Viper 2"]
# … area, altitude

[[mission]]
side = "blue"
name = "STRIKE-2"
kind = "frappe"
units = ["Rafale 1", "Rafale 2"]
after = "SEAD-1"        # waits for mission SEAD-1 of the same side
after_on = "ended"      # done (default), failed or ended; reussie, echouee, terminee accepted
after_delay_min = 10    # then 10 minutes after the trigger
take_units = false      # true: the remaining units of SEAD-1 join STRIKE-2
cancel_with = "SEAD-1"  # cancelled if SEAD-1 fails or is cancelled
coord = "alpha"         # coordination group (a name, specific to the side)
```

| Key | Effect |
|---|---|
| `after` | The mission stays **pending** as long as the named mission has not met the condition; its own units are assigned to it but held back (aircraft on the ground at their base, ships and land units in place) |
| `after_on` | `done`: accomplished; `failed`: failed (all its units lost); `ended`: either. A cancelled mission triggers nothing |
| `after_delay_min` | Delay counted from the trigger; `delay_min` is still counted from the start of the scenario |
| `take_units` | The units the previous mission had at its end, still alive, join this one (with order delays); it may then have no units at the start |
| `cancel_with` | The mission is cancelled when the named mission fails or is cancelled, whether it is pending or under way |
| `coord` | The strike and suppression aircraft of active missions of the same group that leave together receive the same time on target |

`after_on`, `after_delay_min` and `take_units` require `after`. The file is refused if a named mission does not exist, belongs to the other side, or if the sequence or linked cancellation loops back on the mission itself; the editor's *Check* button then shows the error.

During the simulation, the Missions window shows the *Pending* state with what the mission is waiting for, the links ("→ STRIKE-2" for the chained mission, "⇄ alpha" for the group, "✕ if SEAD-1" for the linked cancellation), and lets you change them on a player mission. The log records each trigger ("Mission STRIKE-2 launched (SEAD-1 accomplished)") and each linked cancellation; the automatic stop "mission launched by its sequence" (Time › Automatic stops) stops time at the trigger. On the map, a pending mission is drawn in pale dashes, and a thin dashed line links the area of A to that of B.

The AI respects these links (it does not treat a pending mission as lacking assets) and creates its own: a strike chained after a defence suppression, a coordination group for several strikes on the same sector.

## Strike planning

Three optional settings of a mission, combinable with links:

```toml
[[mission]]
side = "blue"
name = "STRIKE-1"
kind = "frappe"
units = ["Rafale 1", "Rafale 2", "Rafale 3", "Rafale 4", "FREMM Aquitaine"]
flight_size = 2         # flights of 2 aircraft
min_launch = 4          # no departure before 4 aircraft are ready
tot_min = 90            # time on target: 90 min after the start of the scenario
coord = "alpha"

[[coord_group]]         # time on target of a coordination group
side = "blue"
name = "alpha"
tot_min = 95
```

| Key | Effect |
|---|---|
| `flight_size` | Aircraft per flight (0: no flights, each aircraft leaves as soon as it is ready). A flight leaves when all its aircraft are ready; its aircraft wait on the ground |
| `min_launch` | Number of assigned and available aircraft (ready on the ground or in flight) before any departure; below it, all wait on the ground and the log records "waiting for N aircraft". The threshold only counts for the first departure |
| `tot_min` | Chosen time on target (minutes from the start), strikes and suppressions only. Each aircraft takes off at the time computed backwards from its distance (1 min for take-off, then the distance at 90 % of the transit speed) and adjusts its speed every second en route (60 to 100 % of transit) to reach the edge of the area on time. If an aircraft cannot be there even at full speed, the mission leaves as early as possible and is flagged as **late** (log and Missions window) |
| `[[coord_group]]` | `side`, `name`, `tot_min`: time on target common to the missions that name this group in `coord`. It takes precedence over a group mission's own `tot_min`. Without a chosen time, the group keeps the time computed by the aircraft furthest away at departure |

**Ships, submarines and land launchers** (multi-domain strike): a non-air unit fitted with a long-range weapon (50 km or more against the domains of the strike: Tomahawk, Kalibr, Iskander-M, ATACMS, GMLRS…) can be assigned to a strike or suppression mission. It does not move: it fires at the targets in the area (confirmed tracks of the side, same rules of engagement as an ordered shot: nothing with weapons hold, identified or planned targets with weapons tight) at the time that brings its munitions in at the time on target of the mission or of its group. The flight time comes from the munition's model (energy model along the flight profile, ballistic trajectory for indirect fire) and it is recomputed every second if the launcher or the target moves. Without a time on target, it fires as soon as a target is known and in range, unless aircraft of the mission or group have yet to leave: it then waits for the time set by their departure. Munitions and aircraft arrive together to within a few tens of seconds (salvo rate, speed regulation of the aircraft).

During the simulation, the **Missions** window sets these three values on a player mission (the time is chosen in the clock's time zone and shown as a date-time group; shortcuts + 30 min, + 1 h, + 2 h), the time of the coordination group, and lists the launchers with their firing and arrival times; an amber badge flags a delay. The orders go through the order log, without delay (planning at headquarters). The engagement log records the wait for aircraft, the departure of flights, the delay and each launcher shot with its arrival time. The **Mission plan** window (Windows and Command menus) shows it all on a time axis.

The AI applies the flights and threshold of its doctrine (`data/doctrines/*.toml`: `strike_flight_size`, `strike_min_launch`), commits its free long-range launchers to its strikes (`launcher_strikes`), in the same coordination group as the aircraft, and then sets a time on target: the transit of the aircraft furthest away plus a planning margin (`package_tot_margin_min`). Its decision log gives the reason each time.

## Flight plans of air missions

Each air mission (patrol, sweep, strike, suppression, escort, reconnaissance, airborne early warning, tanker) has a flight plan: departure, transit points, initial point, target or racetrack, egress points, return. Each point carries the altitude and speed of the leg that leaves it (the departure carries those of the first leg).

Without anything specified, the engine generates the plan it flies: a strike or suppression goes straight from its base to the centre of the area at transit speed and at the mission altitude (the initial point, 40 km before the edge of the area, is on this path), attacks then returns; a patrol, sweep, airborne early warning or tanker mission joins its racetrack (two points across the area) and flies it at patrol speed; a reconnaissance goes to the centre of its area; an escort follows its lead mission. The AI flies these generated plans.

A scenario can give the points of a mission:

```toml
[[missions]]
side = "bleu"
name = "Frappe Nord"
kind = "frappe"
zone = { lat = 56.0, lon = 18.0, radius_km = 5 }
alt = 7000
units = ["Rafale 1", "Rafale 2"]
waypoints = [
  { lat = 55.5, lon = 19.0, alt_m = 300, speed_kt = 480 },   # low-level transit
  { lat = 55.8, lon = 18.6, kind = "ip" },                   # initial point
  { lat = 56.1, lon = 17.2, kind = "egress" },               # egress before the return
]
```

| Key | Role |
|---|---|
| `lat`, `lon` | Position of the point (degrees) |
| `kind` | `transit` (default), `ip` (initial point), `station` (racetrack point: patrol, sweep, airborne early warning, tanker; the points given replace the generated racetrack), `egress` (egress after the target or station); in French `pi`, `hippodrome`, `degagement` |
| `alt_m`, `speed_kt` | Altitude (m) and speed (knots) of the leg leaving the point; by default the mission altitude and the transit speed (patrol speed on a racetrack point) |

Transit points come before the target or racetrack, egress points after; the departure, the target (centre of the area) and the return are the engine's (each aircraft leaves from where it is and returns to its base). With an edited plan, the aircraft fly the transit points in order (from the first if they are near their base, otherwise from the one giving the shortest path to the target), loop over the racetrack points, pass through the egress points and then return. At return fuel, an aircraft returns directly. With an edited plan, the plan's speeds take precedence over the time-on-target regulation.

During the simulation, the **Missions** window shows the plan of each air mission (table: altitude, speed in knots, power setting — loiter, cruise, full dry power, afterburner — length and duration of each leg); **Edit on the map** lets you drag a point, insert one by clicking on a leg and delete one with a right-click; **Back to the generated plan** cancels the changes. The orders go through the order log, without delay, and the plan is kept in the saved simulation.

## Mines: ship counter, moored mines, sweeping

A minefield laid before the start (`[[minefield]]`) accepts three options:

```toml
[[minefield]]
side = "red"
weapon = "dbs:munition:mdm-1"
lat = 54.9
lon = 19.9
radius_km = 3
count = 30
ship_count = 3          # each mine lets two ships pass and goes off under the third (1 to 10)

[[minefield]]
side = "red"
weapon = "dbs:munition:mdm-1"
lat = 54.8
lon = 19.7
radius_km = 2
count = 20
moored_depth_m = 4      # moored mines: their case is 4 m below the surface (2 to 50 m)
own_risk = true         # mines dangerous to their own side too (off by default)
```

| Rule | Detail |
|---|---|
| Counter | Each ship is only counted once per mine; a sweep pass counts as a ship |
| Own side | By default, the ships and submarines of the laying side never set off its mines (channels assumed known). With `own_risk = true`, they set them off like the enemy's, except in a declared channel (`[[mine_channel]]`, below) |
| Moored mine | It goes off on contact with a hull reaching down to it (draught of a ship, extent of a submerged submarine); it needs at least 5 m of water under its case |
| Hunting | A minehunter sailing at 6 knots or less (3.1 m/s) detects the mines and neutralises them one by one |
| Sweeping | Between 6 and 10 knots, the minehunter streams its sweeps: within 100 m of its track, it cuts moored mines (one chance in two per second) and sets off ground mines in less than 60 m of water (three chances in ten per second), without damage to itself |
| Laying refused | An order to lay mines in an area whose bottom, at the centre, does not suit the mine is refused |
| Values | Sweep width, speeds and chances are STORM assumptions |

**Channels.** A side declares channels through its fields: a polyline and a width.

```toml
[[mine_channel]]
side = "red"
points = [[54.70, 19.10], [54.75, 19.20]]   # at least two [lat, lon] points in degrees
width_m = 600                                # total width, 50 to 5,000 m
known_by = ["blue"]                          # optional: other sides that know the channel
```

| Rule | Detail |
|---|---|
| Laying | No mine of the side is laid in one of its channels (scenario fields and laying orders) |
| Protection | A mine spares a ship or submarine that is in a channel of its laying side, if the unit's side knows that channel (the laying side always knows it); a unit that does not know it remains exposed to the mines at the edges |
| AI | When laying a defensive field, the AI leaves a 600 m channel along the route of its own ships |
| Saving | Channels are not kept in saved simulations |
