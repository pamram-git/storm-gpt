# 2. The scenario editor

The scenario editor is a STORM window dedicated to building scenarios. You do not fill in a series of boxes: you take equipment from an illustrated catalogue, place it on the map, organise your forces in a tree, draw routes and zones with the mouse, then check and test the scenario without leaving the window. This chapter describes each tab and each tool. Chapter 3 strings them together on a complete example; chapters 4 onwards describe the file the editor produces.

The screenshots in this chapter show the interface in English, and the labels quoted in the text are those of the English interface.

STORM also comes with **STORM Editor**, a separate application built around the map, which writes the same file; chapter 13 describes it, and 13.12 helps choose between the two.

## 2.1 Opening the editor

Four paths lead to the editor:

| From | Command | The editor opens on… |
|---|---|---|
| Menu bar | Editors › Scenario editor… | the scenario being edited, or a blank scenario |
| Menu bar | Editors › Scenario missions…, Scenario forces…, Scenario objectives…, Scenario weather… | the same scenario, directly on the Missions, Forces, Objectives or General tab |
| Home screen | Create a scenario | the assistant for creating a new scenario (2.3) |
| Home screen, a built-in scenario selected | Edit a copy | a copy of the scenario: the original never changes |
| Home screen, one of your scenarios selected | Edit | your file itself |

![The Editors menu of the menu bar: the scenario editor and its four shortcuts to the Missions, Forces, Objectives and Weather tabs](img/menu-editors.webp)

The editor is a **separate window**. Place it beside the main window, or on a second screen: everything you place is placed on the map of the main window, which constantly draws the contents of the scenario being edited (units and their routes, bases, formations, routes, objective and mission zones, minefields, jamming zones, weather fronts and areas). On this map, a click on a unit, formation or base of the editor opens its card; dragging it moves it.

**One scenario at a time.** As long as the open scenario has unsaved changes, the editor refuses to open another and says so: “Unsaved changes: save or discard them (File tab › New scenario) before opening another scenario.” A dot (•) after the scenario name, in the header, signals these changes.

## 2.2 The header and the eight tabs

![The editor header: scenario name, checks badge, test button, undo and redo; below, the eight tabs](img/ed-header.webp)

The header stays visible whatever the tab:

- the **scenario name**, followed by a dot if there are changes still to save;
- the **checks badge**: ✓ when all is well, “! n” when there are n warnings, “✕ n” when there are n errors (with the number of warnings in small print); a click drops down the list (2.12);
- **Test 10 min**: plays the first ten minutes of the scenario separately and shows the outcome (2.14); the button is greyed out if the engine refuses the scenario;
- **↶** and **↷**: undo and redo (`Ctrl+Z`, `Ctrl+Y`), greyed out when there is nothing to undo or redo (2.15).

Under the header, eight tabs. A tab that contains a point to review carries a badge with their number (orange for warnings, red as soon as there is an error).

| Tab | Contents | Section |
|---|---|---|
| General | name, description, date and time, seed; starting weather, weather fronts and areas; space and jamming; end of the scenario | 2.4 |
| Forces | equipment catalogue, group templates, order of battle and unit cards, formations, air bases and their stocks | 2.5 |
| Map | routes, minefields, channels, GNSS and satellite communications jamming zones | 2.6 |
| Objectives | objectives of each side, circle or polygon zones | 2.7 |
| Missions | missions given by the scenario, links between missions, planning, flight plan, air logistics, coordination groups, planned targets, batteries | 2.8 |
| Timeline | strip of everything that is timed; scenario events | 2.9 |
| Command | who commands each side; AI doctrine, profile, level and intelligence; command post and reflexes; order delays; air logistics of the sides; weapon employment, air tactics, dive reflex; geopolitics | 2.10 |
| File | file name, check, save, try it; new scenario, start from an existing scenario; advanced sections | 2.11 |

At the bottom of the window, a line recalls that “Positions and zones are chosen on the map; saving writes a TOML file in the scenarios folder.”, and the **Help: creating a scenario** button opens the built-in help. This line also shows the editor's messages (units copied, template saved, file saved, error).

## 2.3 The creation assistant

The assistant builds a usable scenario in four steps. It opens with Create a scenario on the home screen, or with **New with the assistant…** in the File tab. The badges at the top (1 Theatre, 2 Sides, 3 Forces, 4 Objectives and end) mark the current step and those already seen; a click on a badge goes back to it. **Back** and **Next** move from one step to another, **Cancel** gives up without changing anything, **Create the scenario** finishes.

**Step 1, Theatre.** Scenario name, theatre, date, time (UTC) and description. The date offered is today's date one year later, the time 06:00. The theatre places the map and gives seasonal weather, to touch up later in the General tab:

| Theatre | Map centre | Weather offered |
|---|---|---|
| Baltic | 55.5° N, 19.5° E | wind from 250° at 12 kt, cloud cover 0.5, visibility 20 km, 12 °C |
| Kaliningrad and the Suwałki gap | 54.2° N, 22.8° E | wind from 270° at 8 kt, 0.4, 25 km, 14 °C |
| Gulf of Finland | 59.8° N, 26.0° E | wind from 230° at 10 kt, 0.6, 18 km, 8 °C |
| Black Sea and Crimea | 44.6° N, 33.5° E | wind from 200° at 10 kt, 0.3, 25 km, 20 °C |
| North Sea | 56.5° N, 3.5° E | wind from 240° at 18 kt, 0.7, 15 km, 10 °C |
| North Atlantic (GIUK gap) | 63.5° N, 14.0° W | wind from 220° at 22 kt, 0.8, 12 km, 6 °C |
| Barents Sea | 70.5° N, 33.0° E | wind from 300° at 15 kt, 0.7, 15 km, −2 °C |
| Eastern Mediterranean | 35.0° N, 27.5° E | wind from 320° at 10 kt, 0.2, 30 km, 24 °C |

Under these fields, the **Or start from an existing scenario** heading lists the built-in scenarios then yours: a click loads the chosen scenario and closes the assistant (a built-in scenario is copied, the original does not change).

**Step 2, Sides.** Who commands each side: player or AI for blue, scripted or AI for red (red to the AI by default), with the AI's profile (cautious by default) and level (veteran by default). The AI takes the NATO doctrine for blue and the Russian one for red; it is changed in the Command tab.

**Step 3, Forces.** The saved group templates (2.5.6), each with two buttons, blue and red: a chosen template is placed 0.9° of longitude west of the theatre centre for blue, east of it for red. As long as you have not saved any template, the step says so: the forces will be placed with the catalogue.

**Step 4, Objectives and end.** Five objectives offered, on a 30 km zone at the centre of the theatre:

| Box | Objective created |
|---|---|
| Blue holds the central zone | blue, “hold”, central zone (ticked by default) |
| Red takes the central zone | red, “take”, central zone (ticked by default) |
| Blue denies the zone's airspace | blue, “deny”, air domain |
| Blue destroys the enemy forces in the zone | blue, “destroy”, all platforms |
| Blue holds out until the end | blue, “endure” until the end of the scenario |

To these are added the scenario's **duration** in hours (12 by default, from 1 to 240) and the **End when the objectives of a side are decided** box (ticked by default; it only has an effect if an objective is ticked).

Create the scenario builds the header (with a randomly drawn seed), the theatre's weather, the AI sides, the forces of the chosen templates, the ticked objectives and the end, then opens the Forces tab and centres the map on the theatre. Everything the assistant has created can then be touched up in the tabs: it gives a coherent skeleton on which you place the equipment.

## 2.4 General tab

![The General tab: scenario identity, starting weather, weather fronts and areas, space and GNSS jamming, end of the scenario](img/ed-general.webp)

### 2.4.1 Identity

- **Name** and **Description**: shown on the home screen, at the briefing and in the exercise banner. Two or three sentences of situation are enough for the description.
- **Date** and **Time (UTC)**: start of the simulated clock. The position of the sun and moon, night, the season and the sea temperature follow from it.
- **Random seed**: two simulations launched with the same seed and the same orders unfold in exactly the same way. Change it to get other draws (detections, hits) without changing anything else. An emptied field goes back to the value 1.
- **Sides' briefings**: four text boxes, **Blue — French**, **Blue — English**, **Red — French**, **Red — English** (keys `fr` and `en` of `[briefing.blue]` and `[briefing.red]`, 4.4.1). STORM shows the player the briefing of their side in the language of the interface, else in the other one, else the description. The text may carry **bold** (`**like this**`). An emptied box takes the key off; two empty boxes take the side's table off.

### 2.4.2 Starting weather

**Wind from (°)**, the direction the wind blows from; **Wind (kt)**; **Cloud cover (/8)**, in eighths of sky covered; **Cloud base (m)**; **Cloud top (m)**; **Visibility (km)**; **Temperature (°C)**; **Precipitation** (none, rain, snow). This is the background weather of the whole theatre; it acts on optical and infrared sensors, radar attenuation, sea state and flight. A field left empty takes the engine's default value (11.1.1). Cloud cover entered in eighths is written in the file as a fraction: 3/8 becomes `cloud_cover = 0.375`.

### 2.4.3 Weather fronts and areas

Two lists, each with its **Add** button, add weather that varies in space and moves:

- **Weather fronts**: a line of points drawn on the map (**Front line**, On the map button). The **Kind of front** (cold, warm, occluded, stationary) gives its usual values; changing the kind resets them. You then touch up the **Band behind (km)** and the **Band ahead (km)** (empty: width according to the kind), **Moving towards (°)** and **Speed (kt)**, the **Soft edge (km)**, the **Showers (0 to 1)**, then the conditions under the front: precipitation and its rate in mm/h, visibility, cloud cover, cloud base and top, wind, temperature.
- **Weather areas**: a polygon drawn on the map (**Outline**). A **Preset** (Showers, Snow, Fog, Overcast) gives its conditions, which are touched up in the same way. **Cell size (km)** shows when the area has showers.

| Front preset | Movement | Edge | Showers | Conditions |
|---|---|---|---|---|
| cold | towards 75° at 20 kt | 40 km | 0.6 | rain 5 mm/h, wind from 250° at 25 kt, overcast, base 500 m, top 7,000 m, visibility 4 km |
| warm | towards 60° at 15 kt | 60 km | 0.2 | rain 2 mm/h, wind from 200° at 18 kt, overcast, base 300 m, top 5,000 m, 5 km |
| occluded | towards 70° at 15 kt | 50 km | 0.4 | rain 3 mm/h, wind from 230° at 22 kt, overcast, base 400 m, top 6,000 m, 4 km |
| stationary | none | 50 km | 0.3 | rain 1.5 mm/h, wind from 220° at 12 kt, 7/8, base 600 m, top 4,500 m, 6 km |

| Area preset | Edge | Showers | Conditions |
|---|---|---|---|
| Showers | 30 km | 0.8 | rain 4 mm/h, 6/8, base 800 m, top 8,000 m, visibility 6 km, wind 18 kt |
| Snow | 40 km | 0.4 | snow 2 mm/h, overcast, base 400 m, top 5,000 m, 2 km, −2 °C |
| Fog | 20 km | 0 | no precipitation, overcast, base 100 m, top 400 m, 0.4 km, wind 3 kt |
| Overcast | 40 km | 0 | no precipitation, overcast, base 600 m, top 3,000 m, 12 km |

While drawing, the banner of the main window guides you: click the points of the front or the corners of the area, double-click or `Enter` to finish, `Backspace` to remove the last point, `Esc` to give up. A front needs at least two points, an area at least three.

**Steps.** The conditions of a front or area make its first step, the one at the start. **Add a step** adds another one, an hour after the last, with the same conditions to touch up; **Start (min after the start)** sets its time, and the cross deletes it. Conditions change gradually from one step to the next; the kind of precipitation changes at the next step; an empty field takes the value of the previous step (11.1.4). The times of the steps also appear in the timeline, where they can be moved with the mouse.

### 2.4.4 Space and GNSS jamming

- **Space**: as in Options (the player's setting applies), on, or off for this scenario. “On” does not force space on a player who has turned it off in their Options; it is also used by the ten-minute test, which only computes space if this field is set to “on”.
- **Kaliningrad background jamming**: no, or yes (150 km against ground receivers, 400 km against aircraft, without spoofing).
- **Starlink**: not modelled (every terminal works), or blue side only (the red side's Starlink terminals do not work; blue's can be jammed).

Jamming only works if space is active. The note under these fields counts the GNSS jamming zones drawn in the Map tab.

Then come the **Reference point of the passes** (**latitude**, **Longitude**), the point for which satellite passes are computed (empty: the centre of the units), then, for each side, the **Space weapons** (default, Forbidden, Reversible, Everything) and the **Satellite systems added** or **removed**, database keys separated by commas; by default, each side has the satellites of its nations and of its alliance (11.2).

### 2.4.5 End of the scenario

Optional. **Set an end time** proposes an end twelve hours after the start, which you then adjust (**End date**, **Time (UTC)**); the **Duration** is shown, and “before the start!” flags an end earlier than the start. **Clear** removes the end time. To this are added ends on events:

| Setting | The simulation stops when… |
|---|---|
| End when the objectives are decided | all the objectives of the chosen side (blue side, red side, either side, both sides) are achieved or missed for good |
| End at a score margin of (points) | one side leads by that many points |
| End when a side has lost (%), Losses counted | a side has lost that percentage of its units (of all of them, or of one domain: air, surface, subsurface, land) |
| End after so many hours without a shot | no shot for that many hours, counted from the first shot |

The first end reached stops the clock and opens the debriefing; “Continue anyway” remains possible. Without any end, the simulation stops after the maximum duration set in Options (96 h by default); the note under the section recalls it. Chapter 10 details these conditions.

An end written in the file as a duration (`hours`) is shown here as a date and time; as soon as it is touched in this tab, it is resaved as an absolute time (`at`). The timeline does the opposite: an end marker moved with the mouse is saved as a duration.

## 2.5 Forces tab

The Forces tab reads from top to bottom: catalogue, group templates, order of battle with the unit cards, formations, air bases.

### 2.5.1 The catalogue

The catalogue presents all the equipment in the STORM database, with its photo:

- **search** (“Name, class, ship or pennant…”): by platform name, class name, ship name or pennant number;
- **nation**: “All nations”, or a nation code followed by the number of platforms of that nation (“PL (29)”);
- **domain**: All, air, surface, subsurface, land, facility (fixed installations and sites);
- **Side**: blue or red, the side of the units you are about to place;
- **Place several**: each click on the map places one more unit.

The list is limited to 200 lines: “List limited to 200: narrow the search.”

![The catalogue: the search “Triomphant” finds the class of ballistic missile nuclear submarines and its four named ships, each with its Place button](img/ed-catalogue-ships.webp)

**Named ships.** When a class of ships or submarines has known vessels, its line carries the mention “▸ n ships”: a click unfolds it, and each ship has its own Place button. The list unfolds by itself when a search finds six ships or fewer. A placed ship receives its name; in its card, the **Ship** menu (2.5.4) lets you choose another of the same class. Type the name of the class, of a ship or a pennant number to see the ships; a search on a ship name alone (“Terrible”) finds it too.

### 2.5.2 Placing a unit

1. Choose the side (blue or red).
2. Click **Place** on the equipment's line. The instruction “Click on the map to place: … (Esc to stop).” appears.
3. Click on the map of the main window: the unit is created there and its card opens in the order of battle.

With **Place several** ticked, each click on the map places one more unit; the names are numbered (“Rafale M”, “Rafale M 2”, “Rafale M 3”…). `Esc` on the map, or the **Stop placing** button, ends placing.

![The catalogue filtered on Poland and the surface domain, while placing the Orkan patrol boat: the instruction recalls what is being placed, Stop placing ends it](img/ed-catalogue-placing.webp)

The editor and the map are two separate windows: equipment cannot be dragged from the catalogue to the map. You click Place, then you click on the map.

### 2.5.3 The order of battle

![The group templates, then the order of battle with two units ticked and the selection bar](img/ed-oob-selection.webp)

Units are arranged by side (blue then red), then by domain (air, surface, subsurface, land, facility, space, and “no platform” for a unit whose platform has not yet been chosen). Each level shows the number of units and vehicles: “3 units · 4 vehicles” means three unit lines, one of which has `count = 2`. Each group folds up (▾ / ▸). Each line shows the unit name, its side, its platform key and, if it counts several, their number (“×2”); a click on the line opens or closes its card, the cross deletes it.

At the top of the order of battle: **Ranges** (range circles, 2.13), **Ruler** (measurement on the map), **Select all** (`Ctrl+A`) and **Add** (an empty unit, of the side chosen in the catalogue, whose platform is chosen in the card).

### 2.5.4 The unit card

![The card of the Orkan patrol boat: chosen ship, photo, route followed once, speed, start, rules of engagement, emissions and stores](img/ed-unit-orkan.webp)

The card only shows what applies to the platform type:

| Field | Meaning | For | File key |
|---|---|---|---|
| Name, Side | unit name (with a count greater than 1: “Sokol 1”, “Sokol 2”…), side | all | `name`, `side` |
| Platform | platform key; the “search the base…” field next to it searches for another one | all | `platform` |
| Ship | named ship of the class, with its pennant number, its year of commissioning and its status (in service, in refit, in reserve, on trials), or “class (no ship name)” | ships and submarines of a class with known vessels | `name` |
| Photo | photo of the platform; a click enlarges it | all | — |
| Count | number of identical units | all | `count` |
| Home base | air base the aircraft belongs to; “none (position)”: the aircraft starts airborne at its position | aircraft | `base` |
| Patrol (loop) | route from the Map tab travelled in a loop | any mobile platform, if a route exists | `patrol` |
| Route (once) | route followed once, point after point; the unit stops at the last one | any mobile platform, if a route exists | `route` |
| Position | On the map, then a click; the coordinates are shown underneath (“not placed” otherwise); the cross clears the position | all | `lat`, `lon` |
| Altitude (m) | flight altitude | aircraft | `alt_m` |
| Depth (m) | starting and patrol depth | submarines | `depth_m` |
| Speed (kt) | ordered speed | mobile platforms | `speed_kt` |
| Destination | point the unit heads for from the start (or after its delay) | mobile platforms | `goto` |
| Starts after (min) | delay before the unit receives its orders | all | `delay_min` |
| ROE | rules of engagement: default, Free, Tight, Hold | all | `roe` |
| Emissions | default, silent, navigation, radars, all active | all | `emcon` |
| Facing (°) | direction the unit faces at the start | ships, submarines, vehicles | `heading` |
| Carrier | surface ship of the side, written before the unit in the file, on board which the aircraft starts | aircraft | `ship` |
| Carrier ship | surface ship of the side, written before the unit, that carries the underwater drone at the start | submarines | `ship` |
| On ground alert | the aircraft waits armed at its base for an order of the player or of the AI and takes off at once; ticking the box removes position, patrol, route and destination | aircraft with a home base | `alert` |
| Aboard | carrier at the start: a single unit of the same side (vehicle, ship, aircraft); “— not embarked —” takes the key off; choosing a carrier puts the unit at its position | single ground unit | `embarked_in` |
| Set down at | point where the carrier halts and sets its units down (On the map; the cross clears it) | carrier with units on board (not a fixed-wing aircraft) | `disembark_at` |
| Drop at | point over which the aircraft drops its units (On the map; the cross clears it) | carrier aircraft | `airdrop_at` |
| Nation | nation of the unit, among those that operate the platform; “— from the side —”: chosen at loading | platforms of several nations | `nation` |
| Published configuration | published loadout configuration of the platform (for example a fighter's air superiority configuration) | platforms that have them | `loadout` |
| Stores | number of each compatible weapon; **Base default** goes back to the default numbers | all | `stores` |
| Loadout template | applies a saved template; **Save as template** saves the current loadout (13.4.5) | aircraft | `stores` |
| Magazine | munitions carried for the aircraft on board: **Add a munition**, then the number | single surface ship | `stock` |

Patrol, route and destination are mutually exclusive: choosing one removes the others.

**Transport.** The **Transport** section appears on a carrier's card as soon as a unit is on board: it recalls the units embarked (“Aboard at the start: …”) and offers **Set down at** and, for an aircraft, **Drop at**. The two are mutually exclusive: placing one removes the other. The carrier must pass through the point: without a destination or a route, the card says so. The loader checks the room on board and the kind of carrier; its refusals show in the live checks (2.12). The rules are in chapter 5 (5.2.9).

**Stores.** By default, a unit receives the load that the equipment database gives its platform. Changing a number writes the unit's complete list of stores in the file; choosing a published configuration sets all the numbers in one go, and then changing a single number leaves the configuration. Stores that share a launcher or a magazine carry the mention “· group ≤ capacity”: the editor does not let the shared capacity be exceeded. Stores and configurations reserved to certain nations follow the unit's **Nation**; as long as the nation is “from the side”, they are all offered, followed in brackets by the nations that use them. Changing the nation restores the default load.

**Routes and orders.** A route, in a loop or followed once, is valid for any mobile platform: aircraft, ship, submarine, vehicle. During the simulation, any movement order given to the unit (destination, stop, mission, return to base) ends it.

### 2.5.5 Multiple selection

Tick units, tick a whole group (all its units), or `Shift`+click on units on the map. Formations and bases also have their box. As soon as an element is selected, the **selection bar** appears:

| Command | Effect |
|---|---|
| Move… | a click on the map brings the centre of the group there, destinations included; you can also drag one of the selected units on the map: the others follow |
| Duplicate (`Ctrl+D`) | copies placed alongside, with numbered names |
| Copy (`Ctrl+C`) | copies the group; `Ctrl+V` then a click on the map pastes it, in this scenario or in another |
| Save as template… | saves the group as a template, under the name given |
| Delete (n) (`Delete`) | deletes the elements; `Ctrl+Z` restores them |
| Side, Starts after (min), ROE, Emissions | change the value for all the selected units; “(different values)” signals different values |
| Deselect (`Esc`) | empties the selection |

Move and Delete apply to the selected units, formations and bases; Duplicate, Copy, Save as template and the common fields only concern units.

:::attention
Deleting a unit removes its name from the missions and objectives that cited it. For a unit with a count greater than 1, missions cite it under its numbered names (“Sokol 1”, “Sokol 2”): these mentions remain, and the checks then report “Mission …: unit “Sokol 1” no longer exists.” Untick them in the mission.
:::

### 2.5.6 Group templates

A template is a group of units reusable in all your scenarios and in the assistant (2.3). The **Group templates** section, above the order of battle, lists them with their number of units: **Place** places the template on the side chosen for the catalogue, with a click on the map; the cross deletes it.

Templates are written in the file `Documents\STORM\modeles-groupes.toml` (the environment variable `STORM_TEMPLATES` points to another file). Copy it to back up your templates or take them to another computer, Windows or Mac. The clipboard (`Ctrl+C`), for its part, stays within the application.

### 2.5.7 Formations

**Ground formations** section, Add button. A formation is a real organisation from the equipment database: company, battery, battalion, squadron, naval group, or facility template (air base, land base). Its vehicles are created in one go, sub-formations included.

- **Formation of the base**: the key (`dbs:formation:…`), with a search field by name or by nation code;
- **Composition**: the list of its members, sub-formations unfolded;
- **Position**: the head of the formation; **Facing (°)**: the direction it faces, its vehicles lining up behind the head;
- **Destination**, **Speed (kt)**, **Starts after (min)**, **ROE**, **Emissions**;
- **Nation**: ISO code of the formation, needed when it is given by its exact name;
- **Vehicles replaced**: **Replace** a vehicle of the formation with another equipment (name or key).

For a **squadron** (formation of aircraft), the card also offers a **Home base** or a **Carrier** (a surface ship of the scenario): the squadron waits there on the ground and takes off on its first order. With neither, it starts airborne above its position, at the **Altitude (m)** given. Chapter 5 describes how vehicles are arranged.

### 2.5.8 Air bases

**Air bases** section, Add button. A base has a **Name**, a **Position** (On the map), a **Field elevation (m)**, a **Fuel stock (kg)** (`fuel_kg`; empty: default loads if the base has a munition stock, free refuelling otherwise, 5.5) and a **Munition stock**: in **Add a munition**, type the weapon's name, choose it (it arrives with 10 rounds), then set the number. Aircraft attached to the base rearm there from this stock; resupply missions carry it from base to base.

A base is only an attachment point: it cannot be struck. For it to be strikable, place the air base template on it (a formation, above): runway, shelters, hangars, tanks, depots and command post become targets, and serve aircraft within 3 km.

## 2.6 Map tab

![The Map tab of Dusk over the Baltic: eight patrol routes, the first one open (name, two-point path, followed by one unit)](img/ed-map-tab.webp)

This tab gathers what is drawn on the map besides the units. Each section has its Add button; you draw with **On the map**, then clicks (or a drag for a radius) on the map.

| Section | Contents | Drawing |
|---|---|---|
| Routes (patrols and corridors) | name, path; the heading shows the number of points and of units that use it | points clicked one by one, double-click to finish |
| Minefields | side, mine (search in the database), number of mines, centre and radius; **Fire at the n-th ship (1 to 10)**, **Moored mines: case depth (2 to 50 m)**, **Dangerous to their own side** | click at the centre, drag for the radius |
| Channels through the mines | side, line, **Width (m, 50 to 5,000)**, **Also known to the other side** | points clicked one by one, double-click to finish |
| GNSS jamming zones | name, centre, radius against the ground, radius against aircraft, spoofing (offset in km) | click at the centre, drag for the radius |
| Satellite communications jamming zones | name, centre, radius | click at the centre, drag for the radius |

Renaming a route updates the units that follow it; deleting it removes it from their cards. The mines of a field are laid before the start, where the depth suits the chosen mine. In a channel, the side's mines spare the units of the sides that know it (7.6). Jamming zones only work if space is active. Objective and mission zones are drawn in their own tabs.

## 2.7 Objectives tab

![A “deny” objective whose zone is a six-point polygon: the radius does not apply, the surface domain is ticked](img/ed-objective-polygon.webp)

Each objective has a **Name**, a **Side**, a **Kind**, a **Value** (1 by default) and a **Phase** (1 by default). Depending on the kind, the following are added:

| Kind | Achieved when… | To fill in |
|---|---|---|
| hold | no enemy land unit in the zone | zone |
| take | land units of the side are in the zone and the enemy has none left there | zone |
| deny | no enemy unit of the ticked domains in the zone, or no more than the number tolerated | zone, Domains, Enemy units tolerated |
| destroy | no enemy unit left in the zone | zone, Platforms targeted |
| neutralise | no enemy unit of the zone is in action: all are destroyed or out of action | zone, Platforms targeted |
| protect | the ticked units are still alive | Units |
| endure | the given time is reached | Until (min) |

**The zone** is drawn in two ways, with the **Circle** and **Polygon** buttons:

- **circle**: press at the centre, drag for the radius, release; the radius can then be corrected by hand in **Radius (km)**;
- **polygon**: click the corners one by one; the banner counts the corners; double-click or `Enter` closes the polygon, `Backspace` removes the last corner, `Esc` gives up. The card shows “polygon of n points”, and the Radius field is greyed out.

![Drawing a polygon on the map: three corners placed, the polygon closes on the pointer, the instruction at the top right](img/ed-draw-polygon.webp)

The umpire judges the objective on the exact polygon. The **value** weighs in the score; the **phase** chains objectives (phase 1, then 2…). A “destroy” or “neutralise” objective targets all the enemy units in the zone; to target only certain platforms, tick them in **Platforms targeted** (`platforms` key of the file, 10.2.1). **Enemy units tolerated** (“deny” only) is the number of enemy units allowed in the zone without the objective being lost (`allowed` key, 0 by default). Chapter 10 details how objectives are judged, the score and the verdict.

## 2.8 Missions tab

A mission is a standing order given from the start, or after a delay, to named units, as the player does during the simulation. Each mission has a **Name**, a **Side**, a **Kind** and **Units** of the side to tick; depending on the kind, a zone (circle or polygon, as for objectives) and specific fields are added.

| Kind | Specific fields |
|---|---|
| combat air patrol, airborne early warning, air-to-air refuelling | zone, Altitude (m), Aircraft wanted on station |
| fighter sweep | zone, Altitude (m) |
| strike | zone, Altitude (m), Domains (air, surface, subsurface, land), Strict release line |
| suppression of air defences | zone, Altitude (m) |
| escort | Escorted mission (no zone) |
| surface patrol, anti-submarine patrol, attack, defence, reconnaissance | zone |
| delaying action | zone, Fallback zone |
| electronic support | zone or Racetrack axis (drawn on the map), Altitude (m), Speed (kt), Jammers on at (min), End at (min) |
| mine laying | zone, Mines, Spacing (m) |
| mine clearance | zone or Channel (drawn on the map) and Channel width (m), Sweeping (instead of hunting) |
| convoy | Gathering point, destination, Itinerary, Speed (kt), Loss threshold (%), Escorts (no zone) |
| screen | Line held (two points), Fallback zone, Depth (m), Fall-back ratio (no zone) |
| fire support | Mission supported (no zone) |
| resupply | Base of departure, Base of arrival, Load per rotation, Rotations until cancelled (no zone) |

All missions also have a **Starts after (min)**: the mission is only given to its units at the end of this delay (an aircraft at its base waits for it on the ground). The delay can also be set by dragging its marker in the timeline.

**Resupply.** The load per rotation is chosen weapon by weapon, within the limit of the stock of the base of departure, shown next to each weapon (“aim-120c (≤ 60)”); a base of departure with no stock says so. Changing the base of departure empties the load.

**Escort.** The **Escort jamming** box makes the escort's aircraft switch their jammers on when the escorted package enters a known air defence (`escort_jam`, 6.3).

**Aircraft wanted on station.** For a combat air patrol, an airborne early warning or an air-to-air refuelling mission, the number of aircraft the designer wants on station at a time, from 1 to 12 (`on_station`, 6.8); empty, the key is taken off. STORM shows it in the Missions window; it orders nothing: the number of aircraft assigned decides.

**Axis of an electronic support.** **Racetrack axis**, then **Draw on the map**: click the points, double-click or Enter to finish; the first and the last point make the axis (`axis`, 6.3.4), shown with its length, which must reach 10 km. The axis replaces the zone: drawing it takes the zone off, drawing a zone takes the axis off; the cross clears it.

**Strict release line.** For a strike, ticking **Strict release line** (`standoff`, 6.3.2) shows **Release distance (km)** (`release_distance_km`, required), **Munition flight (min)** (`munition_transit_min`, 0 to 600, empty: 0) and **Release policy** (`release_policy`, strict only). Unticking the box takes the four keys off; so does changing the mission's kind.

**Flight plan.** For air missions and reconnaissance, **Waypoints**, then **On the map**, draws the points flown in order, each with its kind (transit, initial point, racetrack, egress), its altitude (m) and its speed (kt); the departure, the target (centre of the zone) and the return remain the engine's (6.4). Without points, the engine computes the flight plan.

**Renaming a mission** updates the missions that cite it (escort, chaining, linked cancellation, fire support).

### 2.8.1 Links with other missions

Each mission has a **Links with other missions** heading:

- **After mission**: the mission waits for another mission of its side to meet a **Condition** (accomplished, failed, ended), then a **Delay after trigger (min)**; its units are held on the ground or in place meanwhile. The **Take over the units of the previous mission** box gives it the units that the other mission had at its end;
- **Linked cancellation**: the mission is cancelled if the chosen mission fails or is cancelled;
- **Coordination group**: a free name; the strikes and suppressions of air defences of the same group share a time on target;
- **Objective**: **none**, or an objective of the same side the mission works towards (key `objective`, 6.7.3); once chosen, **Once decided** offers **Continue** or **Stop** (key `on_objective`).

A cited mission that no longer exists on the side appears followed by a question mark. Chapter 6 describes how these links work.

### 2.8.2 Planning

For air missions and reconnaissance, the **Planning** heading offers:

- **Aircraft per flight**: the aircraft leave in flights of this size;
- **Aircraft ready before launch**: no aircraft takes off before this number is ready;
- **Time on target (min after start)**: for a strike or a suppression of air defences only; the aircraft take off at the time computed backwards from their distance.

Zero or an empty field removes the setting.

### 2.8.3 Air logistics of the mission

For air missions and reconnaissance, the **Air logistics** heading sets, for this mission only, three behaviours that the side sets elsewhere (Command tab): **Automatic loadout**, **Continuous patrol** (combat air patrol, airborne early warning and air-to-air refuelling only) and **Air-to-air refuelling**. Each is “inherited” (the side's setting applies), on or off. **Imposed loadout** imposes on the mission's aircraft a published configuration of their platform; “free (automatic choice)” leaves the automatic choice. A configuration reserved to other nations is greyed out if no aircraft of the mission can take it, and flagged if only some of them are concerned. Volume 2 (2.6) describes these behaviours.

### 2.8.4 Coordination groups

Under the list of missions, the **Coordination groups (chosen time)** section sets the time on target of a group: **Side**, **Group** (the name cited by the missions) and **Time on target (min after start)**. This time overrides the missions' own time within the group.

### 2.8.5 Planned targets and batteries

Below the coordination groups, two sections complete the tab:

- **Planned targets**: for a **Side**, the **Targeted units (other side)**, fixed enemy installations located before the start; every unit of the side knows them as identified contacts until they are destroyed (5.9);
- **Air-defence batteries**: **Name**, **Command post** and **Members**, ticked among the side's land units; the launchers fire through their members' fire-control channels as long as an air radar of the battery emits (5.7).

## 2.9 Timeline tab

![The timeline of Dusk over the Baltic: six delayed starts from T+5 to T+30, a formation at T+180, end at 19:00](img/ed-timeline.webp)

The strip shows everything that is timed: units and formations with a delayed start, missions (all of them, even those at the start), “endure” objectives, weather steps (beyond the start time) and the end of the scenario. The top line counts the units present from the start. **Drag a marker** to change its time, in steps of 5 minutes; `Ctrl+Z` undoes; a click on a name opens the element in its tab. The square end marker moves in the same way (not before 5 minutes). Objective phases, which are numbers and not times, do not appear in it.

Below the strip, the **Scenario events** section builds the events of chapter 9 (9.5): **Add** creates an event, with its **Name**, its **Trigger** (time, units lost, side losses, zone entered, objective) and its values; **Add a condition** adds an “And if”, which must hold too. The **Actions (in this order)** are: message in French and in English, missions cancelled, missions activated (held until then), reinforcements (out of the world until then), rules of engagement given to a side, end of the scenario. Trigger zones are drawn like objective zones. The random time of a trigger (`jitter_min`) has no field: it is set in the file or in the Advanced sections (2.11).

## 2.10 Command tab

![The Command tab: blue to the player, red to the AI with the Russian doctrine, the cautious profile and the veteran level](img/ed-command.webp)

For each side:

- **Command**: player (blue) or scripted (red), or AI. A scripted side carries out the destinations, routes, delayed starts and missions of the scenario; without orders, its units stay where they are.
- For an AI side: **Doctrine** (NATO, Russia), **Profile** (cautious, aggressive, methodical, opportunist) and **Level** (recruit, veteran, expert). A side switched to the AI first receives the Russian doctrine for red, NATO for blue, the cautious profile and the veteran level.

The **Orders** section sets the scenario's **Order delays**: none, simplified (transmission time to the unit) or realistic (plus the echelon's action time). The player can override them in their Options. Volume 2 (8.1) describes these delays.

The **Air logistics** section sets, for each side, the automatic loadout, the continuous patrol, air-to-air refuelling and relief from the base. Each field is set to the engine's default (“default (on)” or “default (off)”), on or off. A mission can replace these settings with its own (2.8.3).

Also for each side: **Command post** (a unit of the side, or none; 5.8) and **Tactical reflexes** (what crews do without orders; on by default). For an AI side, **Components the AI commands** (air, sea, land; the components left unticked stay with the player) and **Nations the AI commands** (ISO codes; empty: all), then the **AI initial intelligence**: each estimated enemy group has a position (On the map), a domain, an **Estimated number of units** and an **Uncertainty (km)** (8.2).

Three sections set the behaviour tables, by side or by unit (“(whole side)” or a **Unit**); a “(default)” field keeps the side's value, otherwise the engine's (chapter 7):

- **Weapon employment doctrine**: **Targets** (air, ships, land, submarines), **Rounds per target** (1 to 8), **Firing distance (% of reach)** (30 to 100);
- **Air tactics**: turn after firing (crank), beam (notch), radars off under threat, attack profile;
- **Submarine dive reflex**: yes or no.

The **Geopolitics** section (chapter 11.4) turns geopolitics on for this scenario (when it is on in Options) and sets the political delay, the least legitimacy, the box of the territories, then for each side the starting level, the gauges, the cyber teams, the countries added or removed and the areas drawn on the map; last come the **Geopolitical events** (9.1).

## 2.11 File tab

![The File tab: file name and scenarios folder, Check, Save, Try it; below, the opening commands](img/ed-file.webp)

- **File name**: proposed from the scenario name; the file goes into the scenarios folder shown underneath, with the extension `.toml`. Characters other than letters, digits, hyphen, underscore and full stop are replaced by hyphens.
- **Check** builds the scenario with the equipment database and says how many units it contains (“The scenario builds: 67 units.”) or what is wrong. It also flags aircraft with no home base, which cannot return when short of fuel, and the corrections made at loading (a formation of a nation that does not operate one of its pieces of equipment, for example).
- **Save** writes the file, even if it does not build yet: the work is not lost. The result of the check is shown.
- **Save as scenario template** writes the scenario as a **scenario template** in the `modeles` subfolder of the scenarios folder, under the file name followed by `-modele`, with `template = true` in `[scenario]`. A template is not listed among the scenarios to play: it is a starting point (theatre, weather, sides, forces, objectives) for new scenarios. A scenario file never holds a simulation state (saves do).
- **Try it (new simulation)** launches a new simulation on the saved file, paused, with its briefing. The button is greyed out as long as the scenario has not been saved, there are unsaved changes or the last check failed.

Under the **Open** heading: **New with the assistant…** (2.3), **New (empty)**, and **Start from a scenario…**, which opens the copy of a built-in scenario or one of your files. **New from a template…** opens a copy of one of your scenario templates as a new scenario (the template is left as it is): set the start time, only a suggestion of the template, then save.

:::attention
The editor's check builds the scenario with space and geopolitics, whatever your options: an error in `[space]` (space weapons rule, jamming zone, added satellites) or in `[geopolitics]` shows up at once. One exception: a section switched off by `enabled = false` is not read. The ten-minute test turns on geopolitics, but space only if `[space] enabled = true`.
:::

**Advanced sections (TOML text)**, at the bottom of the tab, sets what the editor does not show as fields, one section at a time, in the file format (chapters 4 to 11): batteries, planned targets, channels, weapon employment, fire reserve, ammunition economy, air tactics, depth reflex, engagement zones, geopolitics, and the whole of space, weather, command, AI sides and events. **Apply** replaces the whole section; an empty text removes it; **Discard changes** goes back to the section's text. A section present in the scenario is marked with a dot (•).

## 2.12 Live checks

![A blank scenario: the “! 2” badge drops down two warnings, and the Forces and Objectives tabs carry a badge](img/ed-checks.webp)

The editor rereads the scenario at every change and reports what is wrong, without blocking anything. A click on an item in the list opens the tab concerned and, where relevant, the element to correct. Errors (✕) prevent the scenario from building or playing as intended; warnings (!) signal a doubt.

| Severity | Message |
|---|---|
| error | “{unit}: no platform.” |
| error | “{unit}: no position (nor base nor ship for an aircraft).” |
| error | “{unit}: base “{base}” does not exist.” |
| warning | “{unit}: aircraft without a base, it cannot land.” |
| error | “{unit}: route “{route}” does not exist.” |
| error | “{unit}: destination, patrol and route exclude each other (only one).” |
| warning | “{unit}: name already taken by another unit.” |
| error | “{formation}: formation not chosen.” |
| warning | “No unit.” |
| warning | “Mission {mission}: no unit.” (except a chained mission that takes over the units of the previous one) |
| error | “Mission {mission}: unit “{unit}” no longer exists.” |
| error | “{mission or objective}: zone not drawn.” |
| error | “Mission {mission}: bases of departure and arrival to choose.” |
| error | “Mission {mission}: escorted mission to choose.” |
| error | “Mission {mission}: mission “{other}” does not exist on its side.” |
| error | “Mission {mission}: the chain or the linked cancellation forms a loop.” |
| error | “Mission {mission}: time on target on a mission that is neither a strike nor a SEAD mission.” |
| error | “Mission {mission}: “{field}” cannot be negative.” |
| warning | “Mission {mission}: launch threshold ({n}) above the number of assigned units ({m}): it will never have enough aircraft.” |
| error | “Coordination group no. {n} has no name.” |
| error | “Group {group}: defined twice for the same side.” |
| error | “Group {group}: negative time on target.” |
| warning | “Group {group}: no mission of its side names it.” |
| warning | “Objective {objective}: no unit to protect.” |
| warning | “No objective: the simulation will have no objective score; the verdict will go by the losses.” |
| error | “Route {route}: at least two points.” |
| error | “Minefield {n}: mine to choose.” |
| error | “Minefield {n}: zone to draw.” |
| error | “Jamming zone {zone}: to draw.” |
| error | “The engine refuses the scenario: {loader message}” |

In addition to these checks, the engine actually builds the scenario half a second after every change; its refusal appears at the top of the list with the loader's message (chapter 12) and disables Test 10 min. When all is well, the list says “Nothing to report (67 units).”

## 2.13 Ranges and ruler

The **Ranges** box of the order of battle draws circles on the map around the selected units (or all of them if none is selected):

- **thin line**: the sensor that locates furthest (radar, sonar, sight, infrared; neither an emissions detector, which only gives a bearing, nor a mine-hunting sonar);
- **dashes**: one circle per target domain (air, surface, land, subsurface), at the range of the weapon that reaches furthest against that domain, labelled at the north by the domains concerned; two domains with the same range share a circle.

These are instrumented ranges, not ranges against a given target: they serve to judge at a glance who covers what. The box is remembered from one session to the next. **Ruler** (or the `R` key on the map) measures a distance and a bearing.

## 2.14 Test 10 minutes

**Test 10 min**, in the header, plays the first ten minutes of the scenario separately **as it is**, even unsaved, without touching the running simulation. It plays it several times, one seed per run: the scenario's seed, then the following ones.

The result frame gives:

- the **number of runs** (1, 3, 5 or 8; 5 by default, remembered) and the **AI plays my side** box, with the doctrine and profile of this AI; **Run again** replays the test with these settings;
- for all runs together: each side's **mean losses ± standard deviation (min–max)**, the **mean shots**, the **losses by seed** (blue/red) and the **units lost**, with the number of runs in which they were lost;
- for the run with the scenario's seed: units in action and at the start, shots, losses with their side and their minute, units sent to a destination that did not move (a destination on land for a ship, for example), aircraft crashed (out of fuel or on the ground), shots refused by the rules of engagement and an end of the scenario reached during the test.

The **Tracks on the map** box draws the tracks of the run with the scenario's seed (a cross marks a lost unit); ✕ closes the frame.

![The test tracks on the map: the patrol boat enters its corridor, a fighter climbs towards its patrol, the red corvette heads for the centre of the gulf](img/ed-trial-map.webp)

Without “AI plays my side”, the player's side receives no orders during the test: only the AI, the orders written in the scenario and the reflexes play. With the box ticked, the blue side is commanded by the AI at the veteran level, with the chosen doctrine and profile, unless the scenario already gives it to the AI.

To keep the computing time reasonable, the number of runs decreases with the size of the scenario (about 2,500 units in total across all runs); the frame says so (“Scenario of {n} units: {k} run(s) instead of {m}”). The test turns on geopolitics, and space only if the scenario has set it to “on” in the General tab.

## 2.15 Undo, redo and shortcuts

The history keeps the last 200 changes since the scenario was opened; it starts again from zero at every opening. A text field counts as a change when you leave it. The editor's shortcuts only apply when its window has the focus, and not while typing in a field.

| Key | Effect in the editor |
|---|---|
| `Ctrl+Z` / `Ctrl+Y` (or `Ctrl+Shift+Z`) | undo / redo |
| `Ctrl+A` | select all units (Forces tab) |
| `Ctrl+C` / `Ctrl+V` | copy the selection / paste (then a click on the map) |
| `Ctrl+D` | duplicate the selection |
| `Delete` | delete the selection |
| `Esc` | empty the selection; on the map, stop placing or drawing |
| `Enter`, double-click on the map | finish a drawing (route, polygon, front, weather area) |
| `Backspace` on the map | remove the last point of a drawing |
| `Shift`+click on the map | add a unit, formation or base to the selection, or remove it |

## 2.16 What is set in the file

The editor keeps everything it does not set itself. The table in paragraph 1.3 lists the settings that have no field; chapters 4 to 11 describe them. A few cases are worth remembering:

- the **fire reserve** (`[[fire_reserve]]`, 7.8), the **ammunition economy** (`[[ammo_economy]]`, 7.9), the air game rules (`radar_battery`, `plan_first`) and the random time of an event (`jitter_min`) have no field: they are set in the Advanced sections (2.11), each in its section (the air rules with the air tactics, the random time with the events);
- **engagement zones** (`[[roe_zone]]`) are set in the Advanced sections;
- switching an AI side back to “player” or “scripted” in the Command tab **deletes** its `[[ai]]` table, initial intelligence included; as long as the scenario stays open, switching it back to the AI restores its settings.
