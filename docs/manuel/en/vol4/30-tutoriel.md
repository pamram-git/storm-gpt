# 3. Tutorial: a scenario from start to finish

We build “Tutoriel — Golfe de Gdańsk” step by step. Situation: in September 2027, the Polish missile patrol boat ORP Orkan leaves Gdynia and steams up a corridor along the Hel peninsula, covered by two F-16s from Malbork on patrol over the gulf. Facing it, the Russian corvette Soobrazitelny enters the gulf, and two Su-35Ss from Chkalovsk (Kaliningrad) take off half an hour later; a Russian minefield bars the east of the gulf. A C-130H resupplies Malbork with missiles from Powidz.

It uses most of the tools of chapter 2: the assistant, bases and their stocks, a facility template, the catalogue and a named ship, aircraft attached to their base, a group template, a route followed once, a minefield, polygon zones, a combat air patrol and a resupply, the timeline, the checks, the ranges and the ten-minute test. Allow three quarters of an hour. The resulting file is given at the end of the chapter (3.15).

![The goal: the patrol boat and its corridor, the patrol zone, the zone denied to ships, the red corvette and its route, the red minefield and Chkalovsk base](img/ed-map-tuto.webp)

**The equipment.** The patrol boat ORP Orkan (Project 660, RBS 15 Mk3 missiles) plays the role of Polish escort. In the equipment database, the C-130H is attached to nations other than Poland: a platform's nation changes nothing about its side in the scenario.

## 3.1 Preparing the screen

1. Open the editor: Editors › Scenario editor…, or Create a scenario from the home screen.
2. Place the editor window to the right of the main window, or on a second screen, and stretch it vertically: you will be constantly clicking from one to the other.
3. On the map, centre the Gulf of Gdańsk so that you can see Gdynia, the Hel peninsula, Malbork and Kaliningrad together. Zoom in enough to place units precisely; Powidz, further south, will be placed by zooming out for a moment.

## 3.2 The assistant: theatre, sides, duration

1. If the assistant has not opened, File tab, **New with the assistant…**.
2. **Theatre** step: name “Tutoriel — Golfe de Gdańsk”; theatre Baltic; date 14/09/2027; time 06:00; description: “Septembre 2027 : un patrouilleur polonais et deux F-16 de Malbork couvrent le golfe de Gdańsk face à une corvette et deux Su-35S de Kaliningrad ; un C-130H ravitaille Malbork depuis Powidz.” Next.
3. **Sides** step: blue player; red AI, cautious profile, veteran level. Next.
4. **Forces** step: nothing to choose for a first scenario. Next.
5. **Objectives and end** step: untick all the proposed objectives (we will draw our own in 3.10), duration 12 h, untick “End when the objectives of a side are decided”. **Create the scenario**.

The scenario exists: it has a name, a date, seasonal weather, a red side given to the AI (Russian doctrine) and an end twelve hours after the start. The header badge signals that it has neither units nor objectives yet.

## 3.3 General tab: weather, seed, jamming

1. **Weather**: wind from 240° at 12 kt, cloud cover 3/8, visibility 25 km, 14 °C, precipitation none. These values replace the assistant's seasonal weather.
2. **Random seed**: 1.
3. **Kaliningrad background jamming**: “yes (150 km ground, 400 km airborne, no spoofing)”. Leave **Space** on “as in Options”.
4. **End of the scenario**: check the end on 14/09/2027 at 18:00; the duration shown is 12 h. Do not touch it.

## 3.4 The air bases and their stocks

We start with the bases, since the aircraft and the resupply cite them. Forces tab, at the bottom, **Air bases** section.

1. **Add**. Name: “Malbork”. Position: On the map, then a click on Malbork (54.036° N, 19.110° E). Field elevation: 50 m.
2. Malbork's stock: in **Add a munition**, type “AIM-120”, choose the AIM-120C, then set 8. Malbork starts almost dry: the resupply will make sense.
3. **Add**: “Powidz” (52.351° N, 17.839° E, 110 m), AIM-120C stock: 60. This is the transport's rear base.
4. **Add**: “Chkalovsk” (54.769° N, 20.356° E, 40 m), R-77-1 stock: 24. This is the Su-35Ss' Russian base.

## 3.5 The base facilities

A base without facilities works, but cannot be struck. We place the air base template on it: runway, shelters, hangars, tanks, depots and buried command post.

1. **Ground formations** section, **Add**. Name: “Base Malbork”, blue side.
2. In the search field of **Formation of the base**, type “base” and choose the air base template. The key `dbs:formation:xx-air-base` is filled in; the composition is shown (20 facilities).
3. Position: On the map, then a click exactly on the base: the facilities only serve aircraft within 3 km.
4. Repeat for “Base Powidz” (blue) and “Base Chkalovsk” (red).

These 60 facilities will count in the scenario's total number of units.

## 3.6 The Orkan's route

1. **Map** tab, **Routes (patrols and corridors)** section, **Add**.
2. Name: “Couloir de Hel”.
3. Path: On the map, then click four points from south-west to north-east, along the Hel peninsula: off Gdynia (54.55° N, 18.62° E), then 54.63° N 18.86° E, 54.71° N 19.06° E, and finally 54.76° N 19.30° E. Double-click on the last point to finish.

The route heading shows “4 points · 0 units”; it will change to “1 units” when the Orkan follows it.

## 3.7 The ships: catalogue and named ship

### 3.7.1 The Polish patrol boat

1. Forces tab, catalogue: nation PL, domain surface, blue side.
2. **Place** on the line “Orkan (Project 660)”, then a click on the map off Gdynia (54.53° N, 18.58° E).
3. The card opens. **Ship** menu: choose “Orkan · 421 · 1992”; the name becomes “Orkan”.
4. **Route (once)**: “Couloir de Hel”. **Speed**: 14 kt. Leave the default stores.

### 3.7.2 The Russian corvette

1. Catalogue: set back to “All nations”, type “Steregu”, red side.
2. **Place** on the Steregushchiy class (Project 20380), then a click north-west of the Sambia peninsula (54.797° N, 19.467° E).
3. Card: choose “Soobrazitelny” in the Ship menu if it is offered, otherwise type this name in **Name**; **Speed** 14 kt; **Destination**: On the map, a click towards the centre of the gulf (54.65° N, 19.17° E). The route is shown as a red dotted line on the map.

## 3.8 The aircraft: a base, no position

An aircraft placed from the catalogue receives the position of the click: it would then start **airborne** at that spot, even with a home base. For an aircraft to leave from its base, create it without a position, with the **Add** button of the order of battle.

1. In the catalogue, choose the blue side, then click **Add** at the top of the order of battle. A unit “New unit” with no platform appears, its card open.
2. In **Platform**, “search the base…” field, type “F-16” and choose the F-16C Block 52 (key `dbs:aircraft:f-16c-block-52`).
3. **Name**: “Jastrząb”. **Count**: 2 (the aircraft will be called “Jastrząb 1” and “Jastrząb 2”). **Home base**: Malbork. **Altitude**: 6,000 m. The default stores are suitable.
4. **Add** another unit: C-130H (key `dbs:aircraft:c-130h`), name “Herkules”, home base Powidz.
5. Red side, **Add**: Su-35S (key `dbs:aircraft:su-35s`), name “Sokol”, count 2, home base Chkalovsk, **Destination** above the centre of the gulf (54.65° N, 19.30° E), **Starts after**: 30 min.

The Su-35Ss will wait on the ground at Chkalovsk for thirty minutes, then take off towards their destination. They are not in a scenario mission: the red AI remains free to use them for its own missions (volume 3, 8.6.1).

:::conseil
An aircraft that has a position starts airborne, even if it has a base. If you placed it from the catalogue by mistake, clear its position with the cross next to **Position**, in its card: it then waits on the ground, at its base.
:::

### 3.8.1 A group template, for later

In the order of battle, tick “Jastrząb”, then **Save as template…** and name the template “Paire de F-16”. It is now offered in all your scenarios and in the assistant. Empty the selection (`Esc`).

## 3.9 The minefield

1. **Map** tab, **Minefields** section, **Add**.
2. Side: red. Mine: type “MDM” and choose the MDM-1. Number of mines: 20.
3. Zone: On the map, press east of the gulf (54.68° N, 19.78° E) and drag out to a radius of 3 km.

## 3.10 The objectives: protect and deny

1. **Objectives** tab, **Add**. Name “Protéger l'Orkan”, blue side, kind protect, tick Orkan, value 10.
2. **Add**. Name “Interdire le golfe aux navires”, blue side, kind deny, domains: surface only, value 5.
3. Zone: **Polygon**, then click six corners that hug the gulf: 54.45° N 18.95° E; 54.62° N 18.80° E; 54.78° N 19.05° E; 54.75° N 19.55° E; 54.50° N 19.60° E; 54.38° N 19.30° E. `Enter` closes the polygon.

A circle would have spilled over onto the land and the peninsula: the polygon only counts the water of the gulf, and the umpire will judge the objective on this exact polygon.

The red side has no objective. Its AI will therefore create no mission: its units will follow their orders (the corvette's destination, the Su-35Ss' departure) and defend themselves through their reflexes. For an active AI, give it objectives (3.17).

## 3.11 The missions: patrol and resupply

### 3.11.1 The combat air patrol

1. **Missions** tab, **Add**. Name “CAP Golfe”, blue side, kind combat air patrol.
2. Zone: **Polygon**, four corners: 54.50° N 18.85° E; 54.85° N 18.90° E; 54.85° N 19.50° E; 54.50° N 19.45° E; `Enter`.
3. **Altitude** 6,000 m; **Units**: tick Jastrząb 1 and Jastrząb 2.

Leave the Links, Planning and Air logistics headings as they are: the mission starts at the beginning, each aircraft takes off as soon as it is ready, and the air logistics follow the side's.

### 3.11.2 Resupplying Malbork

1. **Add**. Name “LOG Malbork”, kind resupply.
2. **Base of departure**: Powidz. The load offers the munitions of Powidz's stock with their maximum (“aim-120c (≤ 60)”).
3. **Base of arrival**: Malbork. AIM-120C: 24. Tick **Rotations until cancelled**.
4. **Units**: tick Herkules.

## 3.12 Timeline and command

1. **Timeline** tab: the strip shows the Su-35Ss at T+30, the two missions at T+0 and the end at 18:00. To try it, drag the “Sokol” marker to T+45, then `Ctrl+Z` to go back to T+30.
2. **Command** tab: check blue player; red AI, Russia doctrine, cautious profile, veteran level. Leave the order delays on “none” for a first trial, and the sides' air logistics on default.

## 3.13 Check, measure, test

1. The header badge is green (✓); a click says “Nothing to report (67 units).”. If it is orange or red, click each item in the list: the editor opens the element to correct.
2. In the order of battle, tick **Ranges**, then tick the Orkan alone: does its detection circle cover the corvette's route? Does its anti-surface weapon circle reach the centre of the gulf? Untick.
3. **Test 10 min**: the result frame counts 44 blue units and 23 red ones at the start. Check that no unit sent to a destination is reported motionless and that no aircraft has crashed; if losses or shots appear from the first minutes, read their details and the spread from one seed to another. Tick **Tracks on the map**: the Orkan enters its corridor, an F-16 climbs from Malbork towards its patrol, the corvette heads for the centre of the gulf.

The count: for blue, the Orkan, two F-16s, the C-130H and the 40 facilities of Malbork and Powidz (44); for red, the corvette, two Su-35Ss and the 20 facilities of Chkalovsk (23); that is 67 units.

## 3.14 Save and launch

1. **File** tab. File name: “tutoriel-golfe-de-gdansk.toml” (proposed from the scenario name).
2. **Check**: “The scenario builds: 67 units.”
3. **Save**, then **Try it (new simulation)**: the simulation starts paused on the briefing.

The scenario now appears on the home screen, below the built-in scenarios, and among the scenarios the assistant can start from.

## 3.15 The resulting file

Here, apart from the layout, is the saved file. The editor writes decimal numbers with their decimal part (`12.0`), cloud cover as a fraction (3/8 gives `0.375`) and, for each polygon zone, the circle that contains it (`lat`, `lon`, `radius_km`), which it computes itself.

```toml
[scenario]
name = "Tutoriel — Golfe de Gdańsk"
start = "2027-09-14T06:00:00Z"
seed = 1
description = "Septembre 2027 : un patrouilleur polonais et deux F-16 de Malbork couvrent le golfe de Gdańsk face à une corvette et deux Su-35S de Kaliningrad ; un C-130H ravitaille Malbork depuis Powidz."

[weather]
wind_from = 240.0
wind_kt = 12.0
cloud_cover = 0.375
visibility_km = 25.0
temperature_c = 14.0

[[base]]
name = "Malbork"
lat = 54.036
lon = 19.11
elevation_m = 50.0

[[base.stock]]
weapon = "dbs:munition:aim-120c"
count = 8

[[base]]
name = "Powidz"
lat = 52.351
lon = 17.839
elevation_m = 110.0

[[base.stock]]
weapon = "dbs:munition:aim-120c"
count = 60

[[base]]
name = "Chkalovsk"
lat = 54.769
lon = 20.356
elevation_m = 40.0

[[base.stock]]
weapon = "dbs:munition:r-77-1"
count = 24

[[route]]
name = "Couloir de Hel"
points = [[54.55, 18.62], [54.63, 18.86], [54.71, 19.06], [54.76, 19.3]]

[[unit]]
name = "Orkan"
platform = "dbs:surface:orkan"
side = "blue"
count = 1
route = "Couloir de Hel"
speed_kt = 14.0
lat = 54.53
lon = 18.58
delay_min = 0.0

[[unit]]
name = "Soobrazitelny"
platform = "dbs:surface:steregushchiy"
side = "red"
count = 1
speed_kt = 14.0
lat = 54.797
lon = 19.467
goto = [54.65, 19.17]
delay_min = 0.0

[[unit]]
name = "Jastrząb"
platform = "dbs:aircraft:f-16c-block-52"
side = "blue"
count = 2
base = "Malbork"
alt_m = 6000.0
delay_min = 0.0

[[unit]]
name = "Herkules"
platform = "dbs:aircraft:c-130h"
side = "blue"
count = 1
base = "Powidz"
delay_min = 0.0

[[unit]]
name = "Sokol"
platform = "dbs:aircraft:su-35s"
side = "red"
count = 2
base = "Chkalovsk"
goto = [54.65, 19.3]
delay_min = 30.0

[[formation]]
name = "Base Malbork"
formation = "dbs:formation:xx-air-base"
side = "blue"
lat = 54.036
lon = 19.11
heading = 0.0
delay_min = 0.0

[[formation]]
name = "Base Powidz"
formation = "dbs:formation:xx-air-base"
side = "blue"
lat = 52.351
lon = 17.839
heading = 0.0
delay_min = 0.0

[[formation]]
name = "Base Chkalovsk"
formation = "dbs:formation:xx-air-base"
side = "red"
lat = 54.769
lon = 20.356
heading = 0.0
delay_min = 0.0

[[ai]]
side = "red"
doctrine = "russie"
profile = "prudent"
difficulty = "veteran"

[[objective]]
side = "blue"
name = "Protéger l'Orkan"
kind = "proteger"
units = ["Orkan"]
value = 10.0
phase = 1

[[objective]]
side = "blue"
name = "Interdire le golfe aux navires"
kind = "interdire"
domains = ["surface"]
value = 5.0
phase = 1

[objective.zone]
lat = 54.58
lon = 19.2083
radius_km = 29.0
polygon = [[54.45, 18.95], [54.62, 18.8], [54.78, 19.05], [54.75, 19.55], [54.5, 19.6], [54.38, 19.3]]

[[mission]]
side = "blue"
name = "CAP Golfe"
kind = "patrouille-aerienne"
units = ["Jastrząb 1", "Jastrząb 2"]
alt = 6000.0

[mission.zone]
lat = 54.675
lon = 19.175
radius_km = 28.6
polygon = [[54.5, 18.85], [54.85, 18.9], [54.85, 19.5], [54.5, 19.45]]

[[mission]]
side = "blue"
name = "LOG Malbork"
kind = "ravitaillement"
units = ["Herkules"]
from = "Powidz"
to = "Malbork"
repeat = true

[[mission.load]]
weapon = "dbs:munition:aim-120c"
count = 24

[end]
hours = 12.0

[[minefield]]
side = "red"
weapon = "dbs:munition:mdm-1"
lat = 54.68
lon = 19.78
radius_km = 3.0
count = 20

[space]
gnss_kaliningrad = true
```

A few reading notes:

- Values chosen from the editor's lists are written in French in the file: `kind = "proteger"`, `"interdire"`, `"patrouille-aerienne"`, `"ravitaillement"`, `doctrine = "russie"`. Both interface languages read the same file.
- Aircraft attached to a base have no position: `base = "Malbork"` is enough. The Su-35Ss' delay is written `delay_min = 30.0`.
- The names of multiple units are numbered at build time: the mission cites “Jastrząb 1” and “Jastrząb 2”, the unit is called “Jastrząb” with `count = 2`.
- The polygon zone keeps a centre and a radius: this is the circle that contains it, which the AI uses for planning. The `polygon` list is what counts for the umpire.
- The end written by the assistant is a duration (`hours = 12.0`); if you touch it up in the General tab, it becomes an absolute time (`at = "2027-09-14T18:00:00Z"`).

## 3.16 Playing the scenario

Start the clock. In the first hour:

- the two F-16s take off from Malbork and join the polygonal “CAP Golfe” zone, drawn as it is on the map (missions layer);
- the Orkan follows the Hel corridor at 14 kt, point after point, then stops at the last one; its card reports GNSS jamming if space is active: Kaliningrad's background jamming covers the gulf;
- the C-130H loads 24 AIM-120Cs at Powidz, flies to Malbork and delivers them; it refuels then sets off again for a new rotation;
- at 06:30, the Su-35Ss take off from Chkalovsk towards the centre of the gulf.

At 18:00, the simulation stops and the debriefing judges the two objectives: is the Orkan still afloat? Is a red ship inside the gulf polygon? The blue score is the value of the objectives achieved minus that of the objectives missed (chapter 10).

## 3.17 Going further

- **Give red objectives**: “deny” the gulf to blue ships (surface), value 5, and “destroy” in the same polygon: its AI will patrol, perhaps lay mines and strike the Orkan. Put them at the top of its list (volume 3, 8.3.2).
- **Give the AI initial intelligence** in the file: an estimate of the blue surface group off Gdynia, with a 20 km error (8.2).
- Add a 360 min “endure” objective to reward holding until midday; it appears in the timeline.
- Replace the Orkan's “once” route with a **Patrol (loop)**: it will go back and forth in the corridor.
- Switch the combat air patrol to **continuous patrol** (the mission's Air logistics) with four F-16s: two will hold the station while the other two wait on the ground.
- Add a **cold front** that crosses the gulf in the afternoon (General tab) and watch the visibility drop under the rain band.
- Place your “Paire de F-16” template on the blue side over Powidz, or start from this scenario in the assistant to make a variant of it.
- Switch the order delays to “realistic” and the AI profile to “aggressive”.
- Designate in the file a red command post and a blue planned target (chapter 5).
- Change the seed to replay the same scenario with other draws.
