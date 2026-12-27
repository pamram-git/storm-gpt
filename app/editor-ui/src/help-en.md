# STORM Editor

STORM Editor builds STORM scenarios on a map: you take equipment from an illustrated catalogue, drop it on the map, shape missions, routes and zones with the mouse, and check the scenario as you go. It writes the same scenario file (TOML) as the editor inside STORM, so a scenario made here opens there and the other way round.

The work goes in four steps, shown at the top of the window as the phases of an operation: **01 Frame**, **02 Forces**, **03 Missions**, **04 Events** (the current one amber, the ones gone through olive). You can go back to any phase at any time.

## Quick start

1. **New** (or **Open…** for an existing scenario). In the Frame step, **New scenario with the assistant…** sets up a theatre, the sides, ready-made groups of forces and objectives in four questions.
2. **Frame**: theatre, start date and time, weather, sides (player, AI or scripted), briefing, objectives, end.
3. **Forces**: drag platforms from the catalogue onto the map. Aircraft go to the nearest air base.
4. **Missions**: lay a CAP, a strike or a patrol with the tool buttons, then drop aircraft or ships on its zone. Draw routes for units that must follow a path.
5. **Events**: reinforcements, messages, changes of rules of engagement, end of the scenario, triggered by time, a zone, losses or an objective.
6. **Save** (Ctrl+S), then **▶ Play in STORM**: STORM opens on the scenario's briefing; the editor comes back when STORM closes.

## The window

| Area | What it holds |
|---|---|
| Top bar | file name (« unsaved » when there are changes), the four steps, New, Open…, Save, Save as…, Undo, Redo, the checks pill, the ☀ / ☾ button (light or dark interface and map), Help, Play in STORM |
| Frame bar | theatre, start (UTC), Night, weather summary and Season preset, the sides |
| Left panel | what the step needs: the frame, the catalogue and order of battle, the mission tools, the events |
| Map | the scenario as it stands; search box at the top right (Ctrl+F); Legend button at the bottom right |
| Right panel | what is selected (unit, base, mission, route, event); with nothing selected, the scenario's summary and its checks |
| Timeline | everything that has a time: delayed units, missions, events, the end |

The **checks pill** turns green (« Checks pass »), orange (points to review) or red (errors, or « Engine refuses »). Click it to go to the first point; the list is in the right panel when nothing is selected. The engine checks the scenario a moment after each change.

## Step 1 · Frame

- **Theatre**: centres the map and gives the weather normals of the season (**Season preset**). The theatre is kept in the editor's own file, not in the scenario.
- **Start (UTC)**: date and time. The sun's height at the theatre is shown; with **Night** ticked, the dark part of the map is shaded.
- **Weather**: wind, temperature, visibility, cloud, precipitation. **Fronts**: cold, warm, occluded or stationary, laid on the map and moved by their handles.
- **Sides**: Blue is the player or an AI; Red is scripted or an AI (profile and difficulty). **Geopolitics** adds territories and escalation. Countries are dragged between the Blue, Neutral and Red columns.
- **Description**: the summary shown in STORM's list. **Briefing**: one text per side (*Blue*, *Red*) and per language (*English*, *Français*); STORM shows the player's side's in the language of its interface.
- **Objectives and victory**: Hold, Take, Deny, Destroy, Neutralise, Protect, Endure, for one side, with a value in points and a phase. For Deny, choose the domains and the **Tolerance (enemy units allowed)** (enemy units admitted in the zone, 0 by default). The zones are drawn on the map and moved by their handles.
- **End**: duration, objectives that end the scenario, score margin, random seed.
- **Design notes**: your own notes, kept beside the scenario; STORM does not read them.

## Step 2 · Forces

**Catalogue.** Search by name, class, ship or pennant number; filter by nation (and the shortcuts of the countries already in the scenario) and by domain (air, surface, subsurface, land, facility). **Side** « Auto » gives the side from the country. Two ways to place:

- drag a platform onto the map;
- **Place**, then click the map. With **Place several** ticked, drag a line on the map to lay a row of units.

**Air base** (top of the catalogue): dropped on the map, it takes the name of the nearest town or airfield. Its panel holds the **Elevation**, the **Fuel stock (kg)**, the munition stock (**Add a munition**) and the aircraft based there. Without a munition stock, aircraft rearm freely; without a fuel stock, they refuel freely (or get ten full loads once the base has a munition stock).

**Order of battle.** The units as a tree: sides, air bases with their aircraft, ships with the aircraft they carry. Drag a row onto a side (change of side), an air base (home base), a ship (embark), another unit (order), the map, a mission zone or the timeline.

**Selecting several units.** Ctrl+click (map or tree), Shift+click (range in the tree), Shift+drag on the map (lasso; Ctrl+Shift adds), Ctrl+A (all units). The right panel then sets what they share at once. Dragging one of them moves them all; **Ctrl+drag copies** them.

**A unit's panel.** Photo, name (named ship from the base's list), side, nation, count, home base, altitude or depth, speed, start delay, emissions, rules of engagement, missions. The rings on the map are its sensor ranges (solid) and weapon ranges (dashed).

**Loadout of an aircraft.** In the Loadout frame:

- **Default** is the base's loadout; the other buttons are the published configurations of the aircraft, and your templates (★);
- **Edit the stations**: drag a store onto a station group (or double-click it) to add one, click it in the group to take one off. The mass is compared with the payload. Stores that do not hang on a station group are listed under « Active stores »;
- **Save as template** writes the loadout in `Documents\STORM\gabarits-emports.toml` (Windows) or `Documents/STORM/gabarits-emports.toml` (Mac). The template is offered for every aircraft of the same model, here and in STORM's own editor (list « Loadout template »).

**Troops aboard at the start.** A single ground unit can start aboard a single vehicle, ship or aircraft of its side: drag its row of the order of battle onto the carrier's, or right-click › **Embark in (start)** (**Not embarked** takes it off). Its row shows « ▣ » and the carrier's name. The carrier then gets **Set units down at…** in its right-click menu (**Drop units at…** for an aircraft): a point of its route, or its destination; **Nowhere (by order in play)** leaves the set-down to orders during the game. Room aboard is checked when the scenario loads, not in the editor.

## Step 3 · Missions

**Mission tools.** Choose the side, then **+ CAP**, **+ Strike**, **+ Recon**, **+ Naval patrol**, **+ Tanker track**, **+ AEW** or **+ Resupply**: the mission is laid at the centre of the map with its usual shape (racetrack, box or circle). Its **handles**:

| Handle | Effect |
|---|---|
| centre | moves the mission |
| ends of a racetrack | turn and stretch it |
| corners of an area | reshape it |
| orange handle above an area | turns it |
| edge of a circle | changes its radius |

**Units on a mission.** Drop an aircraft, a ship, a tanker or escorts on the zone (from the list « Units without a mission » or from the map): a menu asks the role (assign, escort, tanker). The mission panel shows **What it takes**: aircraft needed for the number on station (with relief; in red, and flagged by the checks, when the aircraft assigned cannot keep it), fuel per sortie, tankers. It also sets the kind (CAP, Sweep, Strike, SEAD, Recon, AEW, Tanker, Naval patrol, ASW), the altitude, a strike's targets (Ships, Land), the number of aircraft **On station** (− / +, 1 to 12, written to the scenario and shown by STORM in its Missions window) and the **Relief** of a standing mission, **Refuelling from tankers**, the start (**Starts (min)**) and the time on target of a strike or a suppression.

**Resupplying a base.** **+ Resupply** joins a base that has a munition stock to the nearest base with a dashed line. Choose the bases and the load per rotation on the right (taken from the departure base's stock), then drop a transport aircraft (A400M, C-130…) on the line: it loads at the departure and delivers to the other base, in rotations until the end.

**Routes.** **+ Draw route** (or right-click the map › Draw route from here):

- click once per point; **double-click** or **Enter** ends the route; **Backspace** (or a right-click) takes the last point back; **Esc** cancels;
- select a route (click its line) to show its handles: drag a point to move it, drag the small **ring** in the middle of a segment to insert a point, right-click a point to remove it, drag the centre handle to move the whole route;
- drop a unit on the line: it **follows the route once** (and stops at its last point) or **patrols** it in a loop;
- the route's panel gives its length, its points, the units on it and their time along it; right-click the line to rename, reverse, duplicate, centre or delete it.

## Step 4 · Events

**New event, triggered by** Time, Zone entered, Units lost, Side losses or Objective. The builder then sets the conditions (all must hold) and what happens: reinforcements, missions started or cancelled, a message (English and French), a change of rules of engagement, the end of the scenario. Zone triggers are drawn on the map with handles; time events are markers on the timeline.

**Reinforcements**: drop a unit on an event (it comes when the event fires) or on the timeline (it comes at that time).

« Show the TOML of the section » gives the text of the events, for what the builder does not show.

## Set elsewhere

The editor keeps in the file everything it does not show. These settings are made in STORM's own editor (manual, volume 4, chapter 2):

- **On ground alert** (unit card, based aircraft): the aircraft waits armed at its base and takes off on order; placing it on the map or giving it a route, a patrol or a destination in STORM Editor takes it off alert;
- **Strict release line** (strike mission): the aircraft fire from a line around the zone, with **Release distance (km)**, **Munition flight (min)** and **Release policy**;
- **Racetrack axis** of an electronic support mission (two points 10 km apart at least, **Draw on the map**);
- **File** tab › **Advanced sections (TOML text)**: batteries, planned targets, **Fire reserve**, **Ammunition economy**, air tactics, engagement zones, and so on. **Apply** replaces the whole section; an empty text removes it. Typographic quotes (“ ”, « ») typed by the system become straight quotes when you leave the field and before it is applied.

Section 13.12 of the manual (« Which editor? ») and section 2.16 (« What is set in the file ») sum it up.

## Timeline

Drag a marker (5 min steps) to change its time; Ctrl+Z undoes. Drop a platform or a unit on the timeline to make it a reinforcement at that time. A click on a name opens the item.

## Map

- **Right-click** a unit, a formation, an air base, a mission zone, a route or an empty point: the actions that apply there (edit, rename, side, rules of engagement, emissions, loadout, home base, embark, troops aboard and set-down point, missions, routes, delay, copy, duplicate, delete; on the map: add a platform or an air base, new mission, draw route, paste, centre).
- **Search** (Ctrl+F): places of the installed map packs, the scenario's units, formations and bases, coordinates (« 55.2 18.4 », « 55°12'N 18°24'E »).
- **Legend**: what each line, ring and dot means.

## Files

| File | Content |
|---|---|
| `<scenario>.toml` | the scenario, read by STORM |
| `<scenario>.editor.json` | the editor's own data beside it: theatre, step, view, design notes |
| `Documents\STORM\gabarits-emports.toml` (Mac: `Documents/STORM/gabarits-emports.toml`) | loadout templates, shared with STORM |

If the editor stops before you save, it offers to **Restore** the unsaved work at the next start.

## Keys

| Key | Action |
|---|---|
| Ctrl+S | save |
| Ctrl+Z, Ctrl+Y (or Ctrl+Shift+Z) | undo, redo |
| Ctrl+F | search on the map |
| Ctrl+A | select all units (Forces step) |
| Delete | delete the selected units, formation, base or route |
| Esc | stop placing, drop the selection, cancel a route being drawn |
| Enter, Backspace | end a route, take its last point back |
| F1 | this help |
