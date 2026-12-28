# 9. Missions and doctrine

A mission entrusts a task to a group of units: holding a patrol in an area, striking, escorting, defending a sector. Doctrine sets the rules common to your whole side, to a mission or to a formation: when to fire, what to emit, how to employ weapons. This chapter describes the six windows used to set and follow them:

| Window | Opening | What it shows |
|---|---|---|
| Missions and objectives | **F11**; **Ctrl+F11**; **Command › New mission…**; **Windows › Missions** | creation of missions, their list and their settings; the objectives |
| Mission plan | **Windows › Mission plan (timeline)**; **Command › Mission plan…** | missions on a timeline |
| Objectives and phases | **Windows › Objectives and phases**; **Command › Objectives and phases…** | the same window as Missions and objectives |
| Doctrine and ROE | **Ctrl+F9** or **Ctrl+Shift+F9**; **Windows › Doctrine and ROE**; **Command › Side doctrine and ROE…** | rules of engagement, emissions, weapon employment, side settings |
| To do | **Shift+F8**; **Windows › To do** | what requires your attention |
| Unit reasoning | **Shift+F10**; **Windows › Unit reasoning** | why your units act as they do |

The keys are those of the default key set; appendix A also gives those of the “Original STORM” set. The chapter describes the screens and their buttons. What units do once on a mission, and the meaning of each setting, are explained in volume 2: air missions in chapter 2 (section 2.3), naval missions in sections 3.5.8 and 3.6, land missions in section 4.2, rules of engagement and weapon employment in chapter 6. Volume 3 (chapter 6) describes the doctrines of the opposing AI.

## 9.1 The Missions and objectives window

![The Missions and objectives window (Air 5 bis): the objectives by phase on the left, the missions in the centre (jamming escort, suppression of air defences, strikes with their time on target) with the available aircraft below, the detail of the suppression on the right](img/missions-window.webp)

The **Missions and objectives** window gathers everything about your side's missions and objectives. It opens with **F11**, with the **Missions…** button of the briefing, from the menus (table above) or from the map (section 9.1.9). It reads in three columns, from left to right:

- the **Objectives**, sorted by phase (section 9.1.1);
- the **Missions**, sorted by package, and below them the **Available aircraft** (sections 9.1.3 and 9.1.4);
- the **detail** of the chosen mission (sections 9.1.5 to 9.1.8).

**The top bar** carries the title, the date-time group and the current phase (“phase 1”), a **Search…** field that filters missions and objectives by name, four domain buttons, **All**, **Air**, **Sea** and **Land**, that filter the missions by type, and the **+ Mission** button.

**The bottom bar** recalls that “Changes apply as you make them”: the window has no “Apply” button, each setting is sent as soon as you change it (a number, as soon as you stop typing it). When the simulation refuses an order, the reason is shown in its place for a few seconds (for instance “Order refused: an aircraft cannot hold, delay or screen ground (ground mission).”). On the right, the window's shortcuts:

| Key | Effect |
|---|---|
| N | opens the creation of a mission |
| O | opens the creation of an objective |
| Escape | closes the creation in progress, otherwise the window |

These keys act only when the window has the focus and no text field is being typed in.

### 9.1.1 The objectives

![The objectives column (Air 5 bis): kind, value, state, progress in figures and the missions serving each objective; at the bottom, an objective created by the player, with its ⌖, ✎ and × buttons](img/objectives-progress.webp)

The left column, **Objectives**, carries the number of your side's objectives and the **+ Objective** button (section 9.3.2). The objectives are sorted by **phase**, in boxes that a click on their title folds or unfolds; the current phase is marked “current” and open by default.

Each objective takes a few lines:

- a **padlock** before the name of a scenario objective, the **Mine** pill after the name of an objective you created;
- the **⌖** button (**Locate**), which centres the map on its zone, and, for your objectives, the **✎** button (**Edit this objective**, section 9.3.3) and the **✕** button that removes it;
- its type, its value and its state: **pending**, **achieved** or **failed**;
- its **progress in figures**, on a line of its own (table below);
- the **missions that serve it** (section 9.1.8), one button each, followed by ⏹ for those that will stop once the objective is decided; a click opens the mission's detail;
- for a pending objective that no mission serves any longer, the mention **⚠ No mission serves it** and the **Plan mission** button, which opens the creation of a **strike** mission attached to this objective. The mission you then draw on the map is attached to the objective, wherever its zone lies.

A mission “serves” an objective when it is attached to it (section 9.1.8) and is under way or waiting. A **protect** objective is also served when each of the units it protects, still alive, is assigned to a mission under way or waiting, whatever it is: an escorted tanker, a jamming aircraft in a package. It then carries no warning.

**Progress** reads as follows by type:

| Type | Example | What the figures say |
|---|---|---|
| destroy | “2/5 destroyed” | targeted enemy units destroyed, out of those that are or were in the zone |
| neutralise | “3/4 out of action” | targeted enemy units destroyed or out of action |
| protect | “1/1 alive” | protected units still alive |
| hold, deny | “1 enemy in the zone, 2 allowed · held 25/60 min” | enemy units in the zone, number allowed (0 without a tolerance), time held without a break against the hour required |
| take | “2 own unit(s), 0 enemy in the zone” | your ground units and the enemy ground units in the zone |
| endure | “95 min left” | time until the deadline |

A destroy or neutralise objective with no target at all shows “no target in the zone”. These figures are the referee's: they count the real units, even those your side has not detected, like the objective's state itself. The same progress appears on the map, next to the objective's zone (section 9.1.9).

**A click on an objective filters the missions**: the centre column then shows only those that serve it, and its title carries the name of the objective followed by **✕**, which removes the filter. A second click on the objective removes it too.

### 9.1.2 Creating a mission

![The New mission panel: the mission types in three groups, Air, Sea and Land, the altitude and the button that draws the zone](img/mission-types.webp)

The **+ Mission** button (or the **N** key) opens a **New mission** creation panel over the window. Its types are sorted in three groups, **Air**, **Sea** and **Land** (reconnaissance is with air, base resupply with land). The lit button is the type chosen. When units of your side are selected and the **assign the selection to it** box is ticked, only the types these units can carry out are offered; the others are greyed out.

Opened by an objective's **Plan mission** button, the creation panel carries the name of the objective after the sign ◎: the mission created will be attached to it.

| Button | Domain | What creation requires |
|---|---|---|
| combat air patrol | air | altitude, then a zone |
| fighter sweep | air | altitude, then a zone |
| strike | air | altitude, targets, then a zone |
| suppression of air defences | air | altitude, then a zone |
| escort | air | the mission to escort, no zone |
| airborne early warning | air | altitude, then a zone |
| air-to-air refuelling | air | altitude, then a zone |
| electronic support | air | altitude, station (zone or axis), optional speed and times, then a zone or an axis |
| reconnaissance | all | a zone |
| surface patrol | sea | a zone |
| anti-submarine patrol | sea | a zone |
| mine laying | sea | number of mines and spacing, then a zone |
| mine hunting | sea | a zone |
| mine sweeping | sea | a zone |
| convoy | sea | speed and loss threshold, then a gathering point and a destination |
| attack | land | a zone |
| defence | land | a zone |
| delaying action | land | a zone, then a fallback point |
| screen | land | depth and fall-back ratio, then a line and a fallback point |
| fire support | land | the mission supported, no zone |
| resupply | logistics | a departure base, an arrival base and a load |

Depending on the type, rows are added under the buttons:

- **Altitude**, for air types with a zone: five buttons, **150 m**, **1,000 m**, **3,000 m**, **6,000 m** (default choice) and **9,000 m**. Choosing **airborne early warning** or **electronic support** lights 9,000 m by itself; choosing **strike** or **suppression of air defences**, 3,000 m. A **strike** has six buttons, with **300 m** in addition. The altitude lit is the one given to the mission.
- **Targets**, for a strike: two boxes, **surface** and **land**, ticked by default.
- For an **electronic support**: **Station**, two buttons **Zone** (default) and **Axis**; **Speed (kt)**, empty for the patrol speed; **Jammers on in (min)** and **End in (min)**, counted from now and empty by default. Without a start time, the jammers go on when a linked mission is under way, else as soon as the aircraft are on station; without an end, the mission ends with its linked missions or when cancelled (volume 2, 2.3.2).
- For a **mine laying**: **Mines**, from 1 to 500 (20 by default), and **Spacing (m)**, from 50 to 2,000 (150 by default).
- For a **convoy**: **Speed (kt)**, from 1 to 40 (10 by default), and **Loss threshold (%)**, from 0 to 100 (50 by default): the convoy fails once more than this share of its ships is lost.
- For the four naval types of mine laying, mine clearance and convoy, a row recalls what the units assigned do (volume 2, 3.5.8 and 3.6.4).
- **assign the selection to it (n)**: box ticked by default; in brackets, the number of units of your side selected. When ticked, it assigns these units to the mission as soon as it is created.

The action button, at the bottom right, depends on the type; **Cancel** closes the creation panel without creating anything:

- **Draw the zone on the map**, for all types with a zone. The cursor becomes a cross and a message reminds you of the gesture: **press at the centre** of the zone, **drag** to set its radius (displayed while dragging, “Radius 35 km”), **release**. A simple click gives a zone with a 20 km radius. **Escape** abandons the drawing. For a **delaying action**, a second message then asks you to **click the fallback point**. For a **convoy**, the centre of the zone is the gathering point; a second message then asks you to **click the destination**. For an **electronic support** with the **Axis** station, click the points of the axis and end with a double click: the first and last points are the ends of the racetrack. For a **screen**, the gesture draws a line: **press** at one end, **release** at the other (a simple click gives a 10 km line to the east), then **click the fallback point**. Two boxes come before the drawing: **Depth (m)**, 2,000 by default, and **Fall-back ratio**, 3 by default.
- **Create the fire support**, for a fire support. The **Mission supported** row offers your side's active or waiting missions, other fire supports excepted.
- **Create the escort**, for an escort. The **Escorted mission** row offers your side's active air missions, other escorts excepted; if there are none, the button is greyed out and the window says so.
- **Create the resupply**, for a resupply: the window shows a **From … to …** form (two lists of your air bases), the ammunition stock of the departure base with a quantity box per weapon, and the **Rotations until cancelled** box. The button stays greyed out as long as no quantity is entered, or beyond four weapons. At least two air bases of your side are required; chapter 11 describes this form.

The mission created receives a short name made of a code and a number, for example **CAP-1** for a combat air patrol; it takes its place in the list and its detail is shown. While you draw on the map, the window shrinks if it filled the whole screen. An **escort** or a **fire support** joins the package (coordination group, section 9.1.7) of the mission it follows.

The panel also opens from the map. The radial menu, on a point of the map, offers **New mission here** (section 6.3.3), with fourteen types: combat air patrol, fighter sweep, strike, airborne early warning, air-to-air refuelling, electronic support, reconnaissance, surface patrol, anti-submarine patrol, mine laying, mine hunting, mine sweeping, attack and defence. Choosing a type opens this creation panel, on that type, with the point kept as the **centre of the zone**: the header carries its coordinates after the ⌖ sign (“⌖ 54°36′N 018°12′E”) and a **✕** button (**Draw the zone anywhere**) that forgets the point. You set the altitude, the targets or the **assign the selection to it** box as usual, then **Draw the zone on the map**: a dashed 20 km circle appears around the point, and a message recalls the gesture (“… mission centred on the chosen point: press anywhere for the radius, or drag (Escape: give up)”). The radius is the distance between the centre and the place where you press, or release after a drag, 2 km at least. The information bubble of a point of the map and the menu of one of your units also open the creation (section 9.1.9).

![New mission here: the “⌖” header gives the coordinates of the point chosen on the map, the type is already chosen](img/mission-here.webp)

#### Screen and fire support

**Screen.** The ground units of the mission take posts spread at equal intervals along the line (in the order of their numbers), move to them and hold them. They report in the log each land contact your side knows within the depth plus 5 km of the line, once per contact; the mission's row in the list gives the number of contacts reported. When the enemy land contacts within 5 km of its units reach the fall-back ratio times the number of units of the screen (3 to 1 by default), the whole screen falls back to the fallback point, says so in the log and stays there; it does not return to the line by itself. A unit lost frees its post: the posts are shared again among the units left. The mission does not change its units' rules of engagement and lasts until cancelled. On the map, the line is dashed and the fallback point is labelled.

**Fire support.** The artillery units (guns and rocket launchers reaching 100 km at most) assigned to a fire support fire first for the units of the mission supported, then for your side's other ground units. A call for fire is an enemy land contact known to your side, located within 500 m, within 4 km of a friendly ground unit and more than 400 m from any friendly unit. Each call gets the nearest ready unit that reaches it within three quarters of its range, through an ordinary attack order: the fire, its effects and the damage assessment are the engine's. The rules of engagement in force apply (weapons tight: an identified or IFF-hostile contact; weapons hold: no fire), and so does the escalation level allowed when geopolitics are on. Each fire given for the mission supported is written in the log. The log also says, once at each change, that a unit serves a unit other than the mission supported, and, when a unit leaves an attack order you gave it for a call of the mission supported, that your order was replaced. The fire support ends (accomplished) when the mission supported ends, and its units stop. The AI gives no fire order to the units of a fire support.

### 9.1.3 The list of missions

The centre column, **Missions**, carries the number of missions shown. They are sorted as follows:

- one box per **package** (coordination group, section 9.1.7), titled **⇄ Package *name***, with the common time on target (“ToT 1042Z”) and, in amber, the greatest delay of its missions;
- the **No package** box for the other active or waiting missions;
- **Completed · n**, folded by default: a click unfolds it and shows the missions accomplished, failed or cancelled.

Each mission takes one line:

| Element | Contents |
|---|---|
| icon | the family of the mission (strike, reconnaissance, station, mines, sea, land…) |
| name | “CAP-1”, “STRIKE-2”… |
| state | **active**, **waiting**, **done**, **failed** or **cancelled**; in amber when something is wrong |
| units | “4 F-35A” when they are aircraft of one type, otherwise “3 units” |
| times | the start time and, after ◆, the time on target; for a mission that has ended, the time it ended |
| bar | the progress between the start and the time on target |
| buttons | **Locate** centres the map on its zone; **Abort** cancels it, after confirmation |

The tooltip of a line gives the type of the mission, what it waits for if it is waiting (“waiting for CAP-1 to be accomplished, then 10 min”) and its alerts: **late**, **waiting for n aircraft**, “will not leave”, **No unit assigned**. A click on the line opens its detail on the right.

:::attention
A cancelled mission cannot be restored: you have to create a new one. The window asks for confirmation before cancelling.
:::

#### The timeline view

The two buttons **List** and **Timeline**, at the head of the column, change how it is shown; the choice is kept from one game to the next. As a **timeline**, the column widens and shows the missions under way or waiting on a time axis starting at the present moment (vertical line); the scale adapts by itself to the coming times on target (**Auto**) or is set to 2, 4, 8, 12 or 24 h.

- Each **package** has its header line, **⇄ Package *name* · n**, which a click folds or unfolds; its missions are under it. Then come the **Other missions**, and apart the **Standing missions** (air patrols, airborne early warning, tankers, electronic support, reconnaissance, naval patrols, defence, screen).
- Each mission is a **bar** from its departure to its time on target (strike, SEAD) or its planned end; a bar that fades on the right has no known end. **Dashed**: the mission waits for aircraft or a trigger, or its aircraft are still on the ground. A thin line after the diamond shows the return.
- The **◆ diamond** of a strike or SEAD can be **dragged** along the axis, in 5-minute steps, to change its time on target; it is amber when late. The **hollow ◇ diamond** marks the **earliest** time its aircraft can hold (from their position or readiness, take-off and transit included): an earlier time is refused and brought back to it, with a message in the bottom bar.
- The diamond of a **package line** moves the times on target of all its strikes at once, keeping their offsets; if the package has a common time (section 9.1.6), that time changes, and dragging the diamond of one of its missions changes it too.

A click on a line opens the mission's detail on the right; available aircraft are dragged onto the lines of the timeline as onto the list. The mission plan (section 9.2) remains the detailed view, flight by flight, read only.

### 9.1.4 Available aircraft

Under the list, the **Available aircraft** box shows your aircraft without a mission, to **drag onto a mission**:

- the **Selection** row, when units of your side are selected: a **the whole selection (n)** chip and one chip per unit (six at most);
- then one row per base (**No base** for the aircraft that have none), with one chip per type and state: “2 F-35A · ready”; the states are **airborne**, **ready** (on the ground, on alert), **ready in 12 min** (being turned around), **on the ground** and **at base** (before the first moment of the simulation).

**Press** on a chip, **move** the pointer to a mission of the list or to the detail, which lights up, and **release**: the aircraft are assigned to the mission. A press without a move selects these aircraft. When none is free, the box reads “No unassigned aircraft”.

Two other gestures assign units to an existing mission: the **Assign the selection (n)** button of the **Units** section of the detail (section 9.1.5), and, on the map, the **Mission** entry of the menu of one of your units (section 6.3.2) or **Add aircraft** in the zone's menu (section 9.1.9). To take a unit out of its mission: **U** (**Command › Leave its mission**), or **Leave its mission** in a unit's menu.

A unit has only one mission: assigning it to another takes it out of its own. During the drag, the label that follows the pointer names the mission left (“leaves CAP-1”); after the assignment, the bottom bar, the log and the map banner say so (“F-16C 1 removed from CAP-1 (now in CAP-2)”).

An assignment the simulation refuses is explained in the bottom bar: an aircraft cannot be given a land defence, delaying action or screen mission, and only a tanker can fly an air-to-air refuelling mission.

### 9.1.5 The detail of a mission

The right column shows the mission chosen in the list (by default, the first active one).

**The header** gives its name, its state, the objective it serves (◎ *name*, a click filters the list on that objective) and the **Locate** button.

**The timeline.** When the mission has a time on target, a strip places its start, the present moment and that time: “start 0930Z”, “now 0948Z”, “ToT 1015Z”.

**The fixed settings** are recalled with the moment they take effect:

| Setting | Takes effect |
|---|---|
| **Type** (followed by the escorted mission for an escort) | — |
| **Altitude**: a field in metres, from 30 to 20,000 | Immediate (**Enter** key) |
| **Zone** (radius) and the **Redraw on map** button | Immediate |
| **Loadout *type***: one list per aircraft type, **free (automatic choice)** or a published configuration | After landing |

**Changing the zone or the altitude under way.** For a mission under way or waiting, the altitude is typed in its field and sent with the **Enter** key (**Escape** restores the value in force); the message area confirms “…: new altitude sent.”. Aircraft on their way or on station take the new altitude at once. **Redraw on map** has a new zone drawn, with the gesture of creation (press at the centre, drag to the edge, radius from 1 to 500 km; **Escape** cancels); the units already assigned head for it, and a zone drawn as a polygon becomes a circle again. A flight plan you have edited (section 9.1.6) is kept as it is. The zone of an escort, a resupply, a convoy, a screen, a fire support, a mine laying or mine clearing mission and an electronic support along an axis cannot be moved: the row keeps the mention “Set at creation”. An ended mission can no longer be changed.

![The top of a mission's detail: the altitude is typed in its field, the Redraw on map button draws a new zone](img/mission-altitude.webp)

**The state.** A line says whether all is well (“● Plan OK”, or what a waiting mission waits for) or lists what is wrong, after ⚠: lateness, missing aircraft, impossible condition, mission without units. A click unfolds it: time on target in force and where it comes from (chosen or computed by the departures), the mission's links, the progress of a naval mission, the launchers selected, the date-time group of the start.

**The sections**, which fold, come next according to the type: **Planning**, **Air logistics**, **Flight plan** (section 9.1.6), **Links** (9.1.7), **Objective** (9.1.8), then **Units · n**, open by default. The latter carries the **Assign the selection (n)** and **Select its units** buttons, and a table of its units (**Unit**, **Fuel**, **Ammo**, **Task**); a click on a line selects the unit and centres the map on it. A mission that has ended shows only its units.

**The footer** carries **Abort mission** (immediate effect, after confirmation) and, for a strike or a suppression of air defences, **Re-attack**: a new strike on the same zone, with the same radius, with the same outline if the zone was a polygon, at the same altitude, on the same targets (surface, land) and attached to the same objective. The button stays on offer when the mission has ended: it is the quickest way to strike a missed target again.

### 9.1.6 Planning, air logistics and flight plan

For a strike, a suppression of air defences and the other air missions, the detail shows these sections. Their role is explained in volume 2: planning and time on target in section 2.3, stand-off release in section 2.3.7, flight plan in section 2.4, air logistics in section 2.6.

- **Planning**: the **Aircraft per flight** (0 to 48) and **Aircraft ready before launch** (0 to 96) fields for an air mission; for a strike, **Time on target**: a **chosen** box brings up a date and time field and three buttons **+30 min**, **+60 min**, **+120 min**; an **In force** line recalls the time applied. A mission of a coordination group also has a **Time of group** line. The **Remove** button clears these settings. The **Launchers (fire from where they are)** list names the units that will fire from where they are, with their planned shots; a click on a name selects the unit.
- **Stand-off release**, in a strike's planning: a box, **on** or **off**. When on, it brings up **Release distance (km)**, from 1 to 2,000 (by default three times the radius of the zone, 20 km at least), and **Munition flight time (min)**, optional: the aircraft then release this long before the time on target. The aircraft fly to the **release line**, a circle of that radius around the centre of the zone, fire there at the zone's targets and turn home without crossing it; those already inside turn home. The line is drawn on the map (section 9.1.9). Volume 2, section 2.3.7.

![The Planning section of a strike: aircraft per flight, chosen time on target, and the stand-off release switched on with its release distance and munition flight time](img/mission-standoff.webp)

- **Air logistics**: four settings at most, **Automatic loadout**, **Continuous patrol**, **Air-to-air refuelling** and **Relief from the base** (the two in the middle for station missions only), one per line. Each shows its state in force and a list **inherited**, **on**, **off**. The choice of loadout per aircraft type is made in the fixed settings, at the top of the detail (section 9.1.5). When the database has no published configuration for these aircraft, a note says so: they keep the weapons the scenario gives them.
- **Flight plan**: a table of one point per line (**Point**, **Position**, **Alt. (m)**, **Speed (kt)**, **Throttle**, **Leg**), marked **generated** or **edited**, and the planned duration from departure to return. The altitude, speed and throttle fields can be changed in the table. The **Edit on the map** button opens point editing (section 6.5.2); **Finish editing** closes it; **Back to the generated plan** clears your changes. An escort's plan is shown without it being possible to edit it; it carries the **Escort jamming** box: its aircraft carrying a radar jammer switch it on when an aircraft of the escorted package enters a known air defence (volume 2, 2.4.6). A stand-off strike has no editable plan: its aircraft go straight to the release line.

### 9.1.7 Links between missions

The **Links** part, in the detail of any active or waiting mission, links this mission to others:

| Field | Choices |
|---|---|
| After mission | **none**, or a mission of your side: the mission will wait for that one |
| Condition | **accomplished**, **failed** or **ended (accomplished or failed)**; shown when a mission is chosen above |
| Delay after trigger (min) | a number of minutes, in steps of 5 |
| Take over the units of the previous mission | tick box |
| Linked cancellation | **none**, or the mission whose failure or cancellation will cancel this one |
| Coordination group | a free name; the list offers the groups already created |

Each change is sent at once; **Remove links** clears the three links and the group. For a mission already active with units, the first four fields are greyed out and a note points this out: only the linked cancellation and the coordination group can still be changed. A message under the button confirms the sending or explains a refusal.

### 9.1.8 The objective of a mission

The **Objective** section, in the detail of any active or waiting mission, attaches the mission to an objective of your side (section 9.3): choose it in the list, or **none** to take the attachment off. Once an objective is chosen, the **Once decided** row offers two buttons:

- **Continue** (the default): the mission goes on when the objective is decided;
- **Stop**: the mission ends as soon as the objective is decided, **accomplished** if it is achieved, **cancelled** if it failed. Its aircraft return to their base, its other units stop, and the log says so (“Mission … ended: objective … achieved”).

A **hold** or **deny** objective is achieved once it has held for one hour without a break; any objective of a phase already passed counts as achieved; a **protect** objective fails when a protected unit is destroyed and is achieved only when its phase is passed. A mission accomplished on its objective fires the chained missions that wait for it (9.1.7).

In the header of the detail, an attached mission shows the name of its objective after the sign ◎, followed by ⏹ if it is to stop; the objectives column names it under its objective. The missions the opposing AI creates attach themselves to the objective of their side nearest to their zone.

### 9.1.9 Missions on the map

![The zone of mission CAP-1 on the map: a circle in your side's colour, with its name, its type and its number of units](img/mission-map.webp)

The zones of your missions are drawn permanently on the map, in your side's colour, with a label at the centre: name, type, in brackets the number of units, then the radius (“CAP-1 · combat air patrol (2) · 16 km”). A zone without units is paler. A waiting mission is dashed, paler still, with the mention “waiting”. A thin dashed line links a mission's zone to that of each mission chained after it (section 9.1.7). Air-to-air refuelling and airborne early warning racetracks have their own outline, described by the map legend (section 5.8).

**Objective zones.** The zones of your side's objectives are drawn dashed, with a label at the centre: “◎”, the name, the type and the progress (section 9.1.1), for instance “◎ Port of Gdynia · deny · 1 enemy in the zone, 2 allowed · held 12/60 min”.

![The zone of a hold objective on the map: dashed circle and label in the centre, with the progress](img/objective-zone.webp)

**The release line.** A stand-off strike (section 9.1.6) adds a thin dashed circle around the centre of its zone, at the radius of the release distance, with a small label at its northern point: “Release line · STRIKE-1 · 40 km”.

![Stand-off strikes on the map (Air 5): the mission zones around Kaliningrad and the dashed circles of their release lines, 265 km out](img/release-line.webp)

The **Missions** layer of the **View** menu adds, in Ares mode only, the zones of the other side's missions, dashed in its colour (chapter 10).

**A zone's menu.** A **right click** inside the zone of one of your active or waiting missions (or on the line of a screen, the axis of an electronic support, the route of a convoy) opens its menu, titled with the mission's name; when several zones overlap, the smallest one answers:

| Entry | Effect |
|---|---|
| Edit | opens the Missions and objectives window on the mission's detail |
| Add aircraft (n selected) | assigns the selected units to the mission (“Add units” for a mission that is not an air mission); greyed out with nothing selected |
| Re-attack | for a strike or a suppression of air defences: a new strike on the same zone (section 9.1.5) |
| Abort mission | cancels the mission, after confirmation |

![A mission zone's menu opened by a right click: Edit, Add aircraft, Re-attack and Abort mission](img/zone-menu.webp)

**Creating from the map.** Two other gestures open the creation in the window:

- in the menu of one of your units, **New mission** lists the types the selection can carry out; the choice opens the creation on that type (section 6.3.2);
- a right click on an empty point of the map opens its information bubble, which carries two buttons at the top, **New mission here…** and **New objective here…**. The first opens the creation of a mission centred on that point, like the **New mission here** entry of the radial menu (section 9.1.2); the second opens the creation of an objective.

In every case, the zone is then drawn on the map, as from the window.

## 9.2 The mission plan

The **Mission plan** window places the missions on a timeline. It is for consultation only: nothing is changed in it. Its title states what it shows, **your side** or, in Ares mode, **all forces (Ares mode)**, followed by the date-time group.

The toolbar sets the period displayed:

- **Span**: **1 h**, **3 h**, **6 h** (default), **12 h** or **24 h**;
- **◀** and **▶** shift the period by a quarter of its span; **Now** returns to the present time, which the window then follows;
- on the chart, **Ctrl + wheel** changes the span displayed and **Shift + wheel** scrolls through time.

Each mission occupies a row: on the left its name (preceded by a coloured square if it belongs to a coordination group) and its type; on the right, one lane per flight of aircraft (“F1 · 4”), one lane per tanker, a **launchers** lane if units fire from their position. A vertical line marks **Now**. A legend, under the chart, names the signs: **waiting for its trigger**, **waiting on the ground**, **transit**, **time on target**, **return**, **on the racetrack (tanker)**, **refuelling rendezvous**, **launcher fire → arrival**, **chain**, **late**, **conflict**. Late elements are in amber, conflicts in red. A waiting mission shows its estimated departure, paler. Hovering over an element displays a bubble with its times.

Under the legend, two lists: **Conflicts**, the aircraft planned in two missions at once, and **Air-to-air refuelling rendezvous**. Each shows a sentence when it is empty.

## 9.3 Objectives and phases

The **Objectives and phases** entries of the Windows and Command menus open the Missions and objectives window. Its left column, **Objectives**, lists those of your side and lets you add more.

### 9.3.1 Reading the objectives

The objectives are sorted by phase, the current phase open (section 9.1.1). Each gives its **name**, its **type**, its **value** and its state, **pending**, **achieved** or **failed**. The **⌖** button of a zone objective centres the map on that zone. The objectives you created carry the **Mine** pill and a **✕** button that removes them; those of the scenario, marked with a padlock, cannot be removed. Without any objective, the column reads “No objective in this scenario”.

Under an objective, one button per mission that serves it (section 9.1.8), followed by ⏹ for those that will stop once the objective is decided; a click on one of them opens its detail. A pending objective that no mission serves says so and offers the **Plan mission** button.

The current phase is recalled in the window's top bar. The scenario's objectives are also presented in the briefing (chapter 1) and judged in the debriefing (chapter 16). What each type asks for is recalled below; the full judgement is in volume 4, chapter 10.

| Type | Achieved when… | Failed when… |
|---|---|---|
| hold | no enemy ground unit in the zone, for one hour without a break | at the end, if an enemy ground unit is in the zone |
| take | your ground units are in the zone and no enemy ground unit is there | at the end, if it is not achieved |
| deny | at most the allowed number of enemy units of the chosen domains in the zone (none without a tolerance), for one hour without a break | at the end, if it is not achieved |
| destroy | no targeted enemy unit left in the zone | at the end, if it is not achieved |
| neutralise | all the targeted enemy units of the zone are destroyed or out of action; judged at every moment | at the end, if it is not achieved at that moment |
| protect | all the protected units are alive | one of them is **destroyed** |
| endure | the deadline is reached | at the end, if the deadline is not reached |

**Game rule for “protect”.** Only destruction makes the objective fail. A protected unit that is out of action but repairable (a facility out of service, a radar down, an immobilised vehicle) still counts as protected: the objective holds as long as it is not destroyed.

**The tolerance of “deny”.** A deny objective can allow a few enemy units: with a tolerance of 2, it holds as long as there are no more than two enemy units of the chosen domains in the zone. As without a tolerance, this must last one hour without a break; a third unit that enters resets the count. It is the objective to give when a perfect barrier is out of reach: a lone drone or a fast boat that slips into the zone does not lose it all.

### 9.3.2 Creating an objective

![The New objective panel: the seven kinds, the value, the phase and the button that draws the zone](img/objective-new.webp)

The **+ Objective** button (or the **O** key) opens the **New objective** creation panel. It offers seven types: **hold**, **take**, **deny**, **destroy**, **neutralise**, **protect** and **endure**. Two fields go with all of them: **Value** (0 to 1,000, in steps of 10; 100 by default), which weighs in the score, and **Phase** (0 to 9, the current phase by default). A line recalls what the type chosen asks for (“Keep the zone free of enemy ground units” for hold, for instance).

- **hold**, **take**, **deny**, **destroy** and **neutralise** concern a zone: the **Draw the zone on the map** button has the zone drawn as for a mission (press at the centre, drag for the radius); the message area confirms “Objective created”. For **deny**, four boxes choose the domains denied (air, surface, subsurface, land) and the **Tolerance** field, from 0 to 1,000 (0 by default), the number of enemy units allowed in the zone (section 9.3.1). **Neutralise** targets all the enemy units of the zone, whatever their domain: they must be destroyed or out of action (“Put the enemy forces in the zone out of action”).
- **protect** concerns the selected units: the **Protect the selection (n)** button creates one objective per unit; it is greyed out with nothing selected.
- **endure** asks for a **Duration (min)** and is created with **Create the objective**.

The information bubble of a point of the map also offers **New objective here…** (section 9.1.9). **Cancel** or **Escape** closes the creation.

### 9.3.3 Editing an objective

![The ✎ form of an objective created by the player: value, phase, radius and Redraw the zone](img/objective-edit.webp)

The **✎** button (**Edit this objective**) appears only on the objectives you created, those that carry the **Mine** pill; the scenario's objectives, marked with a padlock, cannot be edited. It unfolds a small form under the objective; a second click on ✎ folds it. The objective keeps its type; the form offers what that type allows:

| Field | Types | Effect |
|---|---|---|
| **Value**, **Phase** | all | as at creation (section 9.3.2) |
| **Radius (km)**, from 0.5 to 500, and the **Redraw the zone** button | zone objectives | changes the radius around the same centre, or has a new zone drawn on the map, with the gesture of creation |
| **Tolerance** | deny | number of enemy units allowed in the zone, from 0 to 1,000 |
| **Minutes left** | endure | time to the new deadline, counted from now |
| **Protect the selected unit instead** | protect | box: the objective protects the selected unit of your side (a single one) instead of its own |

**Apply** sends the changes and closes the form, **Cancel** closes it without changing anything; after the zone is redrawn, the message area confirms “Objective edited”. A new radius or a new zone resets the time held of a hold or deny objective: the hour without a break starts again. A change the simulation refuses is explained in the bottom bar.
## 9.4 Doctrine and ROE

The **Doctrine and ROE** window sets the instructions at three levels: the **side**, each **mission** and each **formation**. The fourth level, the unit, is set in its card (Tactic tab, section 6.2.4). Its title indicates how many units have their own setting and, if there are any, how many settings are **pending**: a changed setting reaches the engine when the clock moves on; with the clock stopped, it waits for the restart. Its row stays marked until then, and its tooltip says so.

### 9.4.1 Inheritance

A note at the top of the window states the rule: each unit takes the closest setting, its own first, then that of its formation, of its mission, and lastly of the side. Under each row of rules, a choice per contact domain (air, surface, subsurface, land) overrides the general rule of that level. In the unit card, the origin of the setting in force is written next to the **Rules** title (“own setting”, “mission CAP-1”, “formation …”, “side”); the **inherit** button appears there when the unit has its own setting, and removes it.

The **Apply to every unit concerned (overwrite the unit-by-unit settings)** box, at the top, changes the effect of a click: unticked, units set one by one keep their setting; ticked, the new setting replaces it.

### 9.4.2 The parts of the window

![The Doctrine and ROE window, top: the side, zones of engagement, weapon employment, ammunition economy and air tactics](img/doctrine.webp)

![The rest of the window: air game rules, submarine depth, artillery, air logistics, missions and formations](img/doctrine-2.webp)

Rows that carry their own setting are highlighted.

| Part | What it contains |
|---|---|
| Side | the **All the units of the side** row, with three buttons **Free**, **Tight**, **Hold**; one list per domain (**inherit**, **Free**, **Tight**, **Hold**); an **Emissions** row with four buttons: **Silent**, **Nav.**, **Radars**, **All active** |
| Zones of engagement | a note, three buttons **Free**, **Tight**, **Hold** for the rule of the next zone, then **Draw a circle** (press at the centre and drag to the radius) and **Draw a polygon**; then one row per zone: its name, its shape, its rule (which you can change), **◎** to centre the map and **✕** to remove it. A zone's rule applies to the contacts inside it; it comes before the side's, the formation's and the mission's rules, never before a unit's own setting; where zones overlap, the most restrictive applies. The **View › Zones of engagement** layer shows them on the map (section 5.4) |
| Weapon employment | one row per target domain (air, surface, land, subsurface): **Rounds per target** (“default”, then 1 to 8 rounds) and **Firing distance (share of the reach)** (“default”, then 100 % to 30 %) |
| Ammunition economy | a note, the **side** box, then the **Unit setting** list and, once the unit is chosen, **inherit**, **on** or **off** (section 8.3.1) |
| Air tactics | **Crank**, **Notch**, **Silence under threat**, **Attack profile**: each on **default (on)**, **on** or **off**. The assigned strike mission’s altitude also sets the minimum altitude for bomb release (see volume 2). |
| Submarine depth | **Automatic depth**: **default (on)**, **on** or **off** |
| Artillery | **Shoot and scoot**: **default (off)**, **on** or **off**; on, a battery moves to a new position (0.5 to 2 km) after each fire mission, then sets up again |
| Air logistics | **Automatic loadout**, **Continuous patrol**, **Air-to-air refuelling**, **Relief from the base**: each on its default, **on** or **off** |
| Active missions | one row per mission, with its number of units, four buttons **inherit**, **Free**, **Tight**, **Hold**, the choice per domain and the emissions (with **inherit**) |
| Formations | the same rows, one per formation of your side |

A bubble describes each tactic and each logistics setting on hover. The three weapons states are presented in chapter 8; what they change in firing, as well as weapon employment, in volume 2, chapter 6; air tactics in volume 2, section 2.5; automatic depth in section 3.4; air logistics in section 2.6. The own setting of an aircraft or a submarine, in its card, overrides that of the side; that of a mission, in the Missions and objectives window, overrides the side's air logistics.

### 9.4.3 Air game rules

Two game rules complete the air tactics. They are **off by default** and are set under the air tactics of the Doctrine and ROE window (“Battery known by its radar”, “Flight plan before the release line”: default (off), on, off) and, for an aircraft, in its unit card (inherit, on, off); a scenario can also turn them on (volume 4, section 7.2). The setting is kept in the save.

| Rule | When on, it changes this |
|---|---|
| **Batteries known by their radar** | A surface-to-air battery whose radar or command post your side has identified, but none of its launchers, counts as a known defence for switching the radars off under threat (silence under threat) and for the attack profile (low flight, detour). Without the rule, it counts only for escort jamming. |
| **Flight plan first** | For a stand-off strike (section 9.1.6) with a custom flight plan (waypoints given by the scenario), the plan guides the aircraft up to the release line; once there, the rule of the line applies: release, then return. The departure time follows the duration of the plan. Without the rule, the line comes before the plan: the aircraft fly straight to the line. |

## 9.5 To do

![The To do window: two ships with no order or mission](img/todo.webp)

The **To do** window lists what requires your attention. Its title gives the total number of items, followed by one chip per kind: **damage**, **missions**, **fuel**, **rounds**, **idle**. The list is sorted in this order, then by name, and a coloured square marks each kind: red for damage, blue for missions, amber for fuel and rounds, grey for idle units.

| What appears | Text |
|---|---|
| damaged unit | “damage · n lost”, “immobilised”, “radar out of action” |
| fuel or battery at threshold | “fuel at threshold · n”, “battery at threshold · n” |
| ammunition | “out of rounds” |
| aircraft or ship without a task | “idle, no order nor mission” |
| active mission without units | “mission without means: no unit assigned”, or “… units lost” |
| waiting mission that will not start | “waiting mission that will not start: condition impossible” |

A click on a unit row selects the unit and centres the map on it; a click on a mission row centres the map on its zone. A land vehicle holding its position or an installation is not counted as idle. When all is well, the window shows “Nothing to do”.

## 9.6 Unit reasoning

![The Unit reasoning window: a fighter on station on its patrol, with no contact within reach](img/why.webp)

The **Unit reasoning** window explains, line by line, what each selected unit of your side is doing and why. Its title gives the number of units detailed: twelve at most, the first in the selection, and a note says so beyond that. Without a selection, it asks you to select one or more of your units.

For each unit, its name (a click centres the map on it), then a list of sentences preceded by a small square: grey for information, green when the unit fires or can fire (attack within range, weapons free, last shot), amber for an alert (unit destroyed, orders awaiting a link, evasion of a missile, out of rounds, fire withheld by its rules of engagement). The sentences cover in particular the stage of its mission, the current attack with ranges, the contacts within range against its rules of engagement, the return on fuel and the last shot. A unit with nothing in particular shows “Nothing to report.” The window is updated every second.

The same text appears in the unit card, at the top of the **Situation** tab (section 6.2.2). The behaviours these sentences describe are explained in volume 2.
