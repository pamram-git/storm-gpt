# 13. STORM Editor, the dedicated editor

STORM Editor is a separate application, installed with STORM, whose only job is building scenarios. Where the built-in editor (chapter 2) is a STORM window organised in tabs, STORM Editor is organised around the map and follows four steps: the frame, the forces, the missions, the events. Most of the work is done with the mouse: you drag equipment from the catalogue onto the map, lay a mission with its shape, stretch it by its handles, drop aircraft on it, and draw routes point by point.

Both editors write **the same scenario file**: a scenario started in one is finished in the other, and loadout templates are shared. Everything chapters 4 to 12 describe therefore applies to both. STORM Editor also keeps, beside the scenario, a small file of its own (13.10).

![STORM Editor in the Missions step: the four steps and the commands at the top, the step's panel on the left, the map and its legend in the centre, the card of the selected item on the right, the timeline at the bottom](img/xe-window.webp)

## 13.1 Starting STORM Editor

| From | How |
|---|---|
| Windows Start menu | « STORM Editor » shortcut, created by the STORM installer |
| Command line | `storm-editor.exe <scenario>.toml` opens that scenario directly |
| File Explorer | the `storm-editor.exe` program, in STORM's installation folder |
| Mac | the « STORM Editor » application, delivered with STORM on the same disk image: drag both applications into the Applications folder. *Play in STORM* looks for STORM next to STORM Editor, then in the Applications folders |

On start, the editor loads the equipment base (the window says so until it is ready), then opens the given scenario, or a blank one. If it stopped before a save, a banner offers to **Restore** the unsaved work or to **Discard** it.

## 13.2 The window

| Area | Contents |
|---|---|
| Top bar | file name, followed by « unsaved » while there are changes; the four steps; *New*, *Open…*, *Save*, *Save as…*; *Undo* and *Redo*; the checks pill; the ☀ / ☾ button, which turns the interface and the map light or dark (the choice is kept from one session to the next); *Help*; *Play in STORM* |
| Frame bar | theatre, start time (UTC), *Night* box, weather summary and *Season preset* button, the sides |
| Left panel | what the current step needs |
| Map | the scenario as it stands, with the search (13.8) and the legend |
| Right panel | the card of the selected item; with nothing selected, the scenario summary and the list of checks |
| Timeline | everything that has a time (13.7) |

**The steps** are shown as the phases of an operation, numbered 01 to 04 on a strip of bevelled segments, like a cartridge belt: the current phase is amber, the ones already gone through olive green, the ones ahead grey. A click on a phase goes there, in any order.

**The checks pill** carries the built-in editor's live checks (2.12): green when all is well (*Checks pass*), orange when points are left to review, red on an error or when the engine refuses the scenario (*Engine refuses*). The engine builds the scenario a moment after each change. A click on the pill goes to the first point; the full list is in the right panel when nothing is selected, and a click on a point opens the item concerned.

**Undo and redo.** Each gesture (a unit placed, a handle pulled, a field changed) is one step, undone with `Ctrl+Z` and redone with `Ctrl+Y` or `Ctrl+Shift+Z`.

**The legend**, open at first start at the bottom right of the map (*Hide legend* closes it, *Legend* opens it again), explains every line, ring and dot: side colours, dashed mission zones, racetracks, dotted objectives, purple trigger zones, yellow routes, weather fronts, ranges, handles.

## 13.3 Step 1 · Frame

![The Frame step: theatre, start time with the height of the Sun, weather and fronts, sides and countries, briefing, objectives](img/xe-frame.webp)

**The assistant.** *New scenario with the assistant…* opens the creation assistant described in 2.3, the same as in the built-in editor: theatre and date, sides, ready-made groups of forces, objectives and end. Everything can then be touched up in the steps.

**Theatre.** Choosing a theatre centres the map and enables the **season weather**: *Season preset* in the bar, or the *Winter*, *Spring*, *Summer*, *Autumn* buttons of the panel, which take the theatre's normals. The theatre is not written in the scenario: it is kept in the editor's own file.

**Start (UTC).** A date and a time, set by the quarter hour with the slider. The editor shows the phase of the day at the theatre (day, twilights, night) and the height of the Sun; the *Night* box shades the part of the map in darkness, with the three twilights as a gradient.

**Weather.** Wind direction and speed, temperature, visibility, cloud cover in oktas, cloud base, precipitation and its rate. An empty field keeps the default value. **Fronts** (cold, warm, occluded, stationary) are laid at the centre of the map, then moved and reshaped by their handles; chapter 11 describes their effects.

**Sides.** Blue is the player (*Player*) or an AI; Red is scripted (*Scripted*: it only does what the scenario makes it do) or an AI, with its profile and difficulty (chapter 8). The *Geopolitics* box turns on territories and escalation (11.4). **Countries** are split into three columns, *Blue · allied*, *Neutral* and *Red · hostile*: by default a side has the countries of its units; drag a country from one column to another to change its alignment, and *Add a country…* adds one that has no unit yet.

**Description and briefing.** The description sums up the scenario in STORM's list. The briefing gives each side its orders: the *Blue* / *Red* chips choose the side, *English* / *Français* the language, and a tick marks what is already written. STORM shows your side's briefing in the language of its interface, else in the other one (4.4.1).

**Objectives and victory.** The *Hold*, *Take*, *Deny*, *Destroy*, *Neutralise*, *Protect* and *Endure* buttons lay an objective for the chosen side, with a 25 km zone at the centre of the map (none for endure). Its card sets the side, the value in points, the phase, the radius or the deadline, and, for deny, the domains and the *Tolerance (enemy units allowed)* field: the tolerance, number of enemy units accepted in the zone (key `allowed`, 0 by default; 10.2.1). Switching the objective to another kind clears the tolerance. Its zone is moved by the centre handle and resized by the edge handle. Chapter 10 describes each kind.

**End.** Duration in hours, objectives that end the scenario (those of one side, of either, of both), score margin, random seed (4.4).

**Design notes.** Free text for yourself, kept beside the scenario; STORM does not read it.

## 13.4 Step 2 · Forces

The left panel has two tabs: *Catalogue* and *Order of battle*.

### 13.4.1 The catalogue

The catalogue is the built-in editor's (2.5.1): search field (name, class, ship name, pennant number), list of countries, shortcuts to the countries already in the scenario, domain filters (*air*, *surface*, *subsurface*, *land*, *facility*), photo and characteristics of each platform. *Side* gives the side of the units placed: *Auto* works it out from the country.

Two ways to place a unit:

- **drag** the platform onto the map: it lands where it is released;
- **Place**, then a click on the map. With *Place several* ticked, the tool stays armed; a line pulled on the map lays a **row** of evenly spaced units (their number is set in the hint bar above the map). A row of aircraft becomes a single unit line of that many aircraft.

Default values come from the base: side from the country, nearest air base for an aircraft, cruise altitude and speed of the model. A right-click on the map, *Add platform here…*, places the next platform chosen at the point clicked.

**The air base** (*Air base*, at the top of the catalogue) is dragged or placed the same way; it takes the name of the nearest town or airfield, from the installed map packs. Its card sets the name, the elevation, the fuel stock and the munition stock (search a munition, then a count), and lists the aircraft based there. Moving a base moves its aircraft with it.

### 13.4.2 The order of battle

![The order of battle as a tree: sides, air bases and their aircraft, ships and the aircraft they carry](img/xe-oob.webp)

Units as a tree, by side: air bases with their aircraft, ships with the aircraft they carry, then the other units; formations and bases come after. Each row can be **dragged**:

| Onto… | Effect |
|---|---|
| a side's title | the unit changes side |
| an air base | it becomes its home base |
| a ship | the aircraft embarks on it |
| a carrier of its side | the land unit starts aboard it (13.4.6) |
| another unit | the unit moves before it in the file |
| the map | the unit moves there |
| a mission zone | the unit takes a role in the mission (13.5) |
| an event or the timeline | the unit becomes a reinforcement (13.6, 13.7) |

### 13.4.3 Selecting and moving several units

| Gesture | Effect |
|---|---|
| `Ctrl+click` (map or tree) | adds a unit to the selection, or takes it out |
| `Shift+click` (tree) | selects a range of rows |
| `Shift+drag` on the map | lasso: selects the units inside (`Ctrl+Shift` adds to the selection) |
| `Ctrl+A` (Forces step) | selects all units |
| dragging a selected unit | moves the whole selection |
| `Ctrl+drag` | copies the unit, or the selection, where it is released |
| `Delete` | deletes the selection |

When several units are selected, the right panel sets what they share at once (side, rules of engagement, emissions, delay, loadout…): a field whose values differ stays empty and is only written if you fill it in.

### 13.4.4 The unit card

Photo, name (for a ship, the list of named ships of the class), platform key, side, country (*Automatic*: the catalogue's), count, home base (*None (airborne)*: in the air at the start), altitude for an aircraft, depth for a submarine, speed, start delay (*Starts (min)*), emissions, rules of engagement, the unit's missions. On the map, rings show its **ranges**: sensors as solid lines, weapons dashed (2.13).

### 13.4.5 Loadouts and loadout templates

![The Loadout frame of a Rafale Marine, stations open: the aircraft's stores, the current loadout under « Active stores », mass compared with the payload, saving as a template](img/xe-loadout.webp)

An aircraft's card holds the **Loadout** frame:

1. **Default** is the base's default loadout. The next buttons are the aircraft's **published configurations**, when the base knows some, then your **templates**, marked with a star (★). A click applies the loadout.
2. **Edit the stations** opens the aircraft's station groups. **Drag** a store from the list onto a group to add one (or double-click it); a click on a store in a group takes one off. Each group shows its number of stores against its capacity, and the editor refuses to go beyond. Stores that do not hang on any station group are gathered under **Active stores**.
3. The total mass of the loadout is compared with the aircraft's maximum **payload**; « over the payload » flags an excess.
4. **Save as template** saves the loadout as a template, under a name of your choice, in `Documents\STORM\gabarits-emports.toml`. The template is offered at once for every aircraft of the same model, here as in STORM's built-in editor (« Loadout template » list of the unit card).

:::conseil
Prepare the standard loadouts of a fleet once and for all (air superiority, strike, reconnaissance) and save them as templates: they then serve in all your scenarios and in both editors.
:::

### 13.4.6 Troops aboard at the start

A land unit can start aboard a vehicle, a ship or an aircraft of its side (key `embarked_in`, 5.2.9). Two actions:

- **drag** its order-of-battle row onto the carrier's row. An infantry team or section boards a land vehicle, a ship or an aircraft; a vehicle, a ship or an aircraft only. On any other unit, the row only moves before it in the file;
- right click on the unit, *Embark in (start)*, then the carrier in the list of units of its side; *Not embarked* takes it off.

The unit takes the carrier's position, and its order-of-battle row shows “▣” followed by the carrier's name. The menu and drag and drop only require a single unit on both sides; they do not check the room aboard: loading the scenario rejects a carrier that is too full (5.2.8).

A carrier with units aboard gets *Set units down at…* (*Drop units at…* for an aircraft) in its right-click menu: the list offers the points of its route or patrol, or its destination; the chosen point becomes its `disembark_at` (or `airdrop_at`) key. *Nowhere (by order in play)* removes the key: the set-down will then be ordered during play.

## 13.5 Step 3 · Missions

![A CAP laid by the tool, its racetrack and handles; aircraft dropped on the zone offer their roles; on the right, what the mission takes (« What it takes »)](img/xe-missions.webp)

### 13.5.1 Laying a mission

Choose the side (*Blue* or *Red*), then a tool. The mission is laid at the centre of the map with its usual shape and default values:

| Tool | Kind written in the file | Shape | Defaults |
|---|---|---|---|
| *+ CAP* | `patrouille-aerienne` | 60 km racetrack | 9,000 m, 2 aircraft on station, relief |
| *+ Strike* | `frappe` | 40 × 30 km box | 7,000 m, ship and land targets |
| *+ Recon* | `reconnaissance` | 25 km circle | 6,000 m |
| *+ Naval patrol* | `patrouille-navale` | 80 × 60 km box | |
| *+ Tanker track* | `ravitailleur` | 80 km racetrack | 8,000 m, 1 aircraft on station |
| *+ AEW* | `guet-aerien` | 60 km racetrack | 9,000 m, 1 aircraft on station |
| *+ Resupply* | `ravitaillement` | line from base to base | rotations until the end (13.5.5) |

A right-click on the map, *New blue mission here* (or *red*, after the side chosen), also lays a mission of one of these eleven kinds, with a 20 km circle: *Combat air patrol*, *Fighter sweep*, *Strike*, *SEAD*, *Airborne early warning*, *Air refuelling*, *Reconnaissance*, *Sea patrol*, *ASW patrol*, *Ground attack*, *Ground defence*. Chapter 6 describes each kind.

### 13.5.2 Handles

The selected mission shows its handles:

| Handle | Effect |
|---|---|
| centre | moves the whole mission |
| ends of a racetrack | turn and stretch it (10 km at least) |
| corners of a box or area | reshape it |
| orange handle above an area | turns it around its centre |
| edge of a circle | changes its radius |

The two ends of a racetrack are written as two station waypoints of the mission (6.4); the mission's zone is the circle around them.

### 13.5.3 The mission's units

**Drop** a unit on a mission's zone: from the *Units without a mission* list of the left panel, from the order of battle, or by dragging it on the map in the Missions step. A platform dragged from the catalogue onto a zone is placed, then given a role. A menu offers the possible roles:

- **Assign**: the unit joins the mission, if its domain suits the kind of mission;
- **Escort**: for an aircraft, an escort mission of this mission is created (or completed);
- **Tanker**: for a tanker, a refuelling racetrack is created where the AI would put it, and the mission is marked as refuelled.

### 13.5.4 The mission card

Name (renaming follows in escorts, chains and events), side, kind (*CAP*, *Sweep*, *Strike*, *SEAD*, *Recon*, *AEW*, *Tanker*, *Naval patrol*, *ASW*), altitude on a slider, targets of a strike (ships, land), number of aircraft **on station** and **relief** for a standing mission, air refuelling, start (*Starts (min)*), time on target of a strike or a suppression. The mission's window can also be set by dragging its marker on the timeline.

The **What it takes** frame works out, with the engine's and the AI's rules, what the mission needs: aircraft needed to hold the wanted number on station (half of them on station with relief), aircraft assigned and what is missing, fuel of a sortie against the tanks, and, if fuel is short, the number of tankers on station and in all. The frame finally lists the assigned units, the escorts and the nearby refuelling missions (within 400 km).

The number of aircraft on station is written in the scenario (key `on_station`, 6.8); STORM shows it in its Missions window. If the aircraft assigned cannot keep that number on station (half of them with relief, all of them without), the frame says so in red and the checks flag a point to review, with the number of aircraft it takes.

### 13.5.5 Resupplying a base by air

**+ Resupply** (two bases at least) lays a resupply mission (6.5): a dashed line joins the departure base, chosen among those with a munition stock, to the nearest base. Its card sets the bases (*From*, *To*), the start, rotations until the end (else one trip) and the **load per rotation**, chosen from the departure base's stock and limited to it. Drop a transport aircraft (A400M, C-130…) on the dashed line, from the catalogue or the map, or pick it in *Add an aircraft…*: it is based at the departure base, loads there, flies to the other base and unloads into its stock, where the aircraft based there rearm. The checks flag a mission with nothing to carry.

### 13.5.6 Routes

![A selected multi-segment route: its points, the insertion rings in the middle of the segments, and its card with the units that follow it](img/xe-route.webp)

A route (`[[route]]`, 5.6) is a named line of points that units follow once (`route`) or patrol in a loop (`patrol`).

**Drawing.** *+ Draw route* in the missions panel, or right-click the map › *Draw route from here* (the route starts at the point clicked):

| Gesture | Effect |
|---|---|
| click | adds a point |
| double-click or `Enter` | ends the route (two points at least) |
| `Backspace` or right-click | takes the last point back |
| `Esc` | gives the route up |

While drawing, the segment follows the pointer, dashed. The finished route gets a name (« Route 1 », « Route 2 »…) and is selected.

**Editing.** A click on a route's line selects it and shows its handles: a point is **dragged**; the **ring** in the middle of each segment, dragged, inserts a point; a right-click on a point offers to **remove** it (a route keeps two points) or to **start the route at that point**; the centre handle moves the whole route. A right-click on the line offers: rename, reverse direction, duplicate, centre the map, delete.

**Assigning.** A unit dropped on a route's line (from a list, or dragged on the map in the Missions step) offers: **follow it once**, the unit then stops at the last point; **patrol** it in a loop; or only **move** there. A unit has one way of moving at a time: following a route clears its destination (`goto`) or its patrol.

**The route card** gives the name (renaming follows in the units), the number of points, the length in kilometres and nautical miles, the list of points with their coordinates, and the units that follow or patrol the route, each with its **time along it**: at its own speed if it has one, else at the model's top speed. *Add a unit* adds one; *Reverse direction* reverses it; *Remove route* deletes it, and the units that followed it stay where they are.

## 13.6 Step 4 · Events

![The event builder: trigger, conditions and actions; the trigger zone drawn on the map](img/xe-events.webp)

*New event, triggered by* creates an event triggered by time (*Time*), entry into a zone (*Zone entered*), loss of given units (*Units lost*), a side's losses (*Side losses*) or an objective (*Objective*). The **builder** of the selected event sets:

- the trigger and its values, then extra **conditions** (*+ Condition*: all must hold);
- what happens: reinforcements (units held out of the world until the event), missions started (held waiting until then), missions cancelled, a message in English and French, new rules of engagement for a side, end of the scenario.

The zones of triggers and conditions are drawn on the map in purple; the trigger zone of the selected event is moved and resized by its handles. Time events are markers on the timeline.

**Reinforcements.** A unit dropped on an event comes in when it fires; dropped on the timeline, it comes in at the time of the drop point.

The *Show the TOML of the section* box shows the text of the events (chapter 9): you can set there what the builder does not show, then *Apply*. This is the case of the random time of a time trigger (`jitter_min`, 9.5.1).

## 13.7 The timeline

The timeline, at the bottom of the window, shows everything that has a time: delayed units and formations, missions, time events, « endure » objectives, weather steps, end of the scenario. **Drag** a marker to change its time, in 5-minute steps; drop a platform from the catalogue or a unit on the timeline to make it a reinforcement at that time. A click on a name opens the item.

## 13.8 The map

**Right-click.** On a unit, a formation, a base, a mission zone, a route or a route point, or on an empty point, a menu gives the actions possible there:

| On… | Actions |
|---|---|
| a unit | edit, rename, side, rules of engagement, emissions, loadout (aircraft), home base, embark or disembark, embark in a carrier at the start, set down or drop the units aboard (13.4.6), assign to a mission or remove from it, route or patrol, start delay, set on the timeline, copy, duplicate, delete |
| a formation | edit, rename, side, rules of engagement, emissions, start delay, duplicate, centre, delete |
| an air base | edit (name, stocks), rename, aircraft based there, centre, delete |
| a mission zone | edit, rename, kind, side, units assigned, centre, delete |
| a route, a route point | 13.5.6 |
| resupply a base by air | 13.5.5 |
| an empty point | add a platform or an air base here, new mission of the chosen side here, draw route from here, paste the copied unit, centre the map |

Each action is a single undo step.

![The right-click menu of a ship](img/xe-menu.webp)

**Search** (`Ctrl+F`, box at the top right). It finds the places of the installed map packs (towns, villages, airfields, ports), the scenario's units, formations and bases, and coordinates (« 55.2 18.4 », « 55°12'N 18°24'E »). The map centres on it and a yellow marker shows the point. The first search builds the index of places, which can take a few seconds.

## 13.9 Playing the scenario

**Play in STORM** saves the scenario, then starts STORM on it: STORM opens on the briefing, and STORM Editor waits, its button greyed out. When STORM closes, the editor comes back with a message. If the checks find errors, the editor first asks whether to play anyway: the engine may refuse the scenario.

The 10-minute trial (2.14) is done in the built-in editor: open the scenario there.

## 13.10 Files

| File | Contents |
|---|---|
| `<scenario>.toml` | the scenario, read by STORM (chapters 4 to 12) |
| `<scenario>.editor.json` | STORM Editor's own data, beside the scenario: theatre, step and map view, design notes, countries added by hand. STORM does not read it |
| `Documents\STORM\gabarits-emports.toml` | loadout templates, shared with the built-in editor |

*Save as…* saves the scenario and its own file under a new name. To start from a scenario built into STORM without changing it, open it and first save it under another name with *Save as…*. A moment after each change, the unsaved work is kept in a backup copy, offered at the next start if the editor stopped before a save.

## 13.11 Help and keys

The *Help* button (`F1`) opens a summary help of the editor, in English or French, with contents.

| Key | Action |
|---|---|
| `Ctrl+S` | save |
| `Ctrl+Z`; `Ctrl+Y` or `Ctrl+Shift+Z` | undo; redo |
| `Ctrl+F` | search on the map |
| `Ctrl+A` | select all units (Forces step) |
| `Delete` | delete the selected units, formation, base or route |
| `Esc` | stop placing, clear the selection, give up a route being drawn, close the help |
| `Enter`, `Backspace` | end a route, take its last point back |
| `F1` | open or close the help |

On a Mac, `⌘` replaces `Ctrl` (`⌘S`, `⌘Z`, `⌘` + click to add a unit to the selection, `⌘` + drag to copy): the help and the tooltips write it so.

![STORM Editor's help](img/xe-help.webp)

## 13.12 Which editor?

Both editors read and write the same file; you can move from one to the other at any time.

| To… | Choose |
|---|---|
| place forces, missions and routes quickly with the mouse | STORM Editor |
| set what an air mission needs (aircraft on station, fuel, tankers) | STORM Editor |
| test ten minutes without starting a game | built-in editor (2.14) |
| minefields, jamming zones, space, cyber, behaviour tables | built-in editor, or the file (chapters 7 and 11) |
| a setting that no editor shows | the file, in a text editor (chapter 4) |
