# 5. The map

The map occupies the whole screen below the time bar. It shows the theatre, your units, the contacts your side has detected and, on demand, information layers: night, weather, land cover, networks, satellites, missions. This chapter explains how to move around it, how to read what it displays and how to set what it shows. The **View** menu, presented in chapter 3 (section 3.2.3), groups almost all these commands.

What the weather and the relief change for sensors and for the movement of units is not dealt with here. Volume 2 explains it domain by domain (chapters 4 and 5 in particular).

## 5.1 Moving around

### 5.1.1 With the mouse

- **Dragging** on an empty part of the map moves it.
- **The wheel** zooms the map in or out around the pointer.
- **Ctrl + drag** rotates the map and tilts it.

At the top right, three buttons complement the mouse: **+** and **−** for zoom, and a compass. The compass shows where north is when the map has been rotated; clicking it puts north back at the top and the map flat. At the bottom right, a graphic scale gives the distance represented.

Dragging while holding **Shift** does not move the map: it draws a selection rectangle around your units (chapter 6).

### 5.1.2 With the keyboard

| Key | Effect |
|---|---|
| Page Up / Page Down | zoom in / zoom out |
| Home / End | selects your next / previous unit and centres the map on it |
| T | the map follows the selected unit |
| Numeric keypad 1 to 9 | returns to a stored view |
| Ctrl + numeric keypad 1 to 9 | stores the current view under this number |

**Following a unit.** With **T** (or **View › Follow the selected unit**), the map constantly recentres on the selection; if you have selected several units, it follows their average position. A message confirms this in the bar. Following stops if you press **T** again, if you drag the map, or if the followed unit disappears.

**Stored views.** A view memorises the centre of the map, the zoom, the orientation and the tilt. **Ctrl** and a number on the numeric keypad store it; the number alone brings the map back to it in a short movement. The keys work whether Num Lock is on or not, and even when another STORM window has the keyboard. Views are kept from one session to the next. If no view is stored under a number, a message tells you so. **View › Camera flight to a kept view** sets the length of this movement: **Quick (0.6 s)**, the default, or **Cinematic (6 s)**, **(10 s)** or **(15 s)**, a slow, eased flight that is handy for filming. The choice is kept.

:::conseil
From the start of a simulation, store two or three views: the whole theatre, your main area, the enemy area. Moving from one to another becomes instantaneous.
:::

### 5.1.3 Centring the map from a window

Several windows centre the map for you: a double click in the order of battle (section 5.9), a click on a row of the Contacts window (chapter 7) or of the engagement log (chapter 8), the **Go to** button of an automatic stop inset (chapter 4).

### 5.1.4 Querying a point on the map

A **right click on an empty point** of the map opens an information bubble about that point:

- **on land**, the “Terrain” bubble gives the coordinates, the elevation, the height of the trees or roofs if there are any, the nature of the ground and the obstacle it presents to sight, the slope and its direction, and the cross-country speed of tracked and wheeled vehicles, as a percentage of their road speed;
- **at sea**, the “Sound speed” bubble plots the profile of the speed of sound against depth for the month of the simulation, with the surface value, the temperature, the depth of the bottom, the minimum and the thermocline if there is one.

A right click on a unit or a contact, on the other hand, opens the orders menu (chapter 6). What these values change for sonar or for movement on the ground is explained in volume 2.

### 5.1.5 Searching for a place, a unit or coordinates

The **Search** box at the top right of the map (**Ctrl+F**, or **View › Search the map**) finds three kinds of things. A **place** of the installed maps: town, village, region, country, airfield, naval base or harbour, with its OpenStreetMap names (local name, and English or French name when there is one). A **unit** or a **base** of the scenario that you can see, by its name or its pennant number (“F219”). **Coordinates**: “54.04 19.03”, “54.04N 19.03E”, “54°02'N 19°02'E”, “54 02 30 N 019 02 30 E”; S and W give south and west, and so does a minus sign. Capitals and accents do not matter (“gdansk” finds Gdańsk), and a typing error is forgiven from four letters on (“Malbrok” finds Malbork). The list offers up to eight results, those closest to what you typed first, then the scenario's units and bases, then the most populated places; each row gives the kind of result and its country. The **arrows** choose, **Enter** or a click goes there: the map centres on it and a yellow marker with the name marks the spot (a unit found is also selected). **Escape** clears the marker, which also goes at the next search.

Place names come only from the installed map packs (Options › Geographic data), without any connection: the first search after a pack is installed prepares their index (a few seconds to a minute depending on the pack; the box says so), which is then kept in the geographic data folder. Outside the areas covered by a detailed pack, only the places of the overview map of Europe (main towns) are found; with no pack at all, the box searches only units, bases and coordinates.

## 5.2 Map and interface themes

STORM distinguishes two appearance settings:

- **View › Interface theme** sets the colours of the menus, the bars and all the windows: **Graphite night** or **Graphite day**. **Ctrl+↑** and **Ctrl+↓** switch from one theme to the other.
- **View › Map theme** sets the map background: **Standard**, **Modern military**, **Futuristic military**, **Day (light)**, **Graphite night** and **Graphite day**. **Ctrl+→** and **Ctrl+←** cycle through them.

The two settings are independent: you can keep a dark interface over a light map. The map theme changes the colours of the land, the water, the relief and the place names, the colour of the symbols and that of the weather layers. The Graphite themes use more muted colours. All themes except Standard draw a latitude and longitude grid, with its values from a medium zoom onwards: every degree for Modern military and Day (light), every half degree for Futuristic military and the two Graphite themes.

On first installation, the map and the interface are in Graphite night. Your choices are then kept from one session to the next.

## 5.3 Symbols

### 5.3.1 NTDS or APP-6

**View › Symbols** offers two symbologies:

- **NTDS**, plain symbols inherited from naval combat systems: a small sign per unit and, for a moving unit, a **speed leader** pointing in its direction of travel;
- **APP-6**, NATO symbology: a frame whose shape indicates the domain (air, surface, subsurface, land) and the affiliation, and an icon that specifies the category.

The choice is kept from one session to the next.

![NTDS symbols: the player's ships in blue circles, with their speed leaders, and hostile air contacts; at the top, an automatic stop inset](img/combat.webp)

![The same situation in APP-6, names displayed: Visby, Sachsen and Iver Huitfeldt, and the contacts C2 and C5](img/combat-app6.webp)

### 5.3.2 Side colours

Whatever the symbol, its colour gives the affiliation: **friend** for your units, **hostile** for an enemy contact, **unknown** for a contact whose allegiance has not been established. The exact shades follow the map theme; the legend (section 5.8) always shows all three. A selected unit is surrounded by a ring; a land formation that has suffered losses bears a thin ring in the colour of what it has left.

How a contact moves from “detected” to “classified” then “identified”, and what its label, its uncertainty circle or its bearing line show, is described in chapter 7.

### 5.3.3 Names

Unit names appear under their symbol when the map is zoomed in enough; the names of land formations appear earlier. The **\*** key (or **View › Show / hide names**) hides or restores them all: units, formations and contacts.

### 5.3.4 Munitions, damage and wrecks

Munitions in flight are drawn as a small dot followed by a short trail, in the colour of their side. You see your own munitions and those your sensors are tracking. Hovering over a dot displays what you know about the munition. When the shooter is selected or the munition hovered over, a very thin dotted line can link the munition to its shooter; the **Munition–shooter line** option (Options, chapter 17) controls this.

One of your units that has been hit bears a **status bar** under its symbol, green, yellow, orange or red according to what it has left, and small pictograms for the capabilities lost (radar, weapons, mobility, fire, out of action). A destroyed unit leaves a crossed-out **wreck** that fades in two minutes. Under a contact that your shots have struck, a damage assessment is displayed. These marks are described in chapter 8; how damage works is a matter for volume 2.

### 5.3.5 Unit stacks

When several units of the same side overlap on screen (less than about fifteen pixels between their symbols), the map gathers them into a **stack**: a single symbol carries the name of the stack, and a mark gives the number of units.

- In **NTDS**, at most two symbols are drawn staggered behind the first one, and the mark reads “×3”. In **APP-6**, nothing is staggered: a counter disc carries the number.
- The top symbol is a selected unit of the stack if there is one, otherwise the one with the lowest number. When only part of the stack is selected, the mark says so: “2/5”.
- The name of the stack is that of their common mission followed by the common stem of their names (“CAP-2 · Jastrząb”), otherwise that stem alone, otherwise “5 units”.
- The stack's speed vector follows the mean heading of its moving units, at their mean speed; a stack at rest has none.

A click on a stack of your units selects them all; a second click selects only the one on top. **Ctrl** + click adds or removes the whole stack. Zoom in to separate the symbols.

## 5.4 The layers

The **View** menu turns each layer on or off; the box is ticked when the layer is displayed. Each choice is kept from one session to the next.

| Layer | What it shows | Details |
|---|---|---|
| Night and twilight | a shadow over the part of the theatre where it is night, lighter during twilight | displayed by default |
| Weather | precipitation, clouds, wind and fronts | section 5.6; displayed by default |
| Land cover | land cover in colours: forests, crops, built-up areas, water… | no effect if the theatre data do not contain it |
| Communication networks | the links of your side and their quality | chapter 13 |
| Jamming (GNSS and satellites) | the known jamming zones and degraded navigation accuracy | chapter 14 |
| Space (satellites) | the satellites and their ground tracks; the map switches to a globe | chapter 14 |
| Territories | the territories controlled by each country | chapter 15 |
| Missions | the zones of the adversary's missions, in Ares mode; the zones of your own missions are always drawn | chapter 9 |
| Zones of engagement | your side's zones of engagement, dashed, green for Free, amber for Tight, red for Hold, with their name and rule | section 9.4; shown by default |
| Ranges of the selected unit | the range circles of its sensors and weapons | below |

### 5.4.1 The environment line

At the top left of the map, a line constantly summarises the conditions **at the centre of the map**: height of the sun and time of day (day, civil, nautical or astronomical twilight, night), moon (percentage illuminated and height, or “moon set”), wind, visibility, any precipitation and temperature. It updates when you move the map and when the time advances.

### 5.4.2 Range circles

With **Ranges of the selected unit** ticked, selecting a unit draws around it one circle per sensor and per weapon, each with its label. A box at the bottom right of the map summarises the circles displayed. The **Ranges shown** option (Options, chapter 17) chooses the weapons, the sensors, or both.

![The ranges of the selected Sachsen: circles and labels on the map, summary in the box at the bottom right](img/ranges.webp)

These circles are an aid to reading the map. What they represent exactly, and why a weapon may fire less far than its circle, is explained in volume 2, chapter 6.

### 5.4.3 Layers and geographic data

Two elements depend on the geographic data installed for the theatre (chapter 1): **land cover** and **3D relief**. If these data are missing, the corresponding commands have no effect; the **Options › Geographic data…** window allows you to install what is missing (chapter 1).

## 5.5 3D relief and aircraft at altitude

**View › 3D relief** tilts the map and shows the relief in volume, with a vertical exaggeration that makes valleys and ridges legible. **View › Relief exaggeration** chooses it, from **×1** to **×5** (**×2** by default); the choice is kept. Choosing the same command a second time puts the map back flat with north at the top. Once in 3D, **Ctrl + drag** changes the tilt and the orientation, as on the flat map.

**View › Aircraft at altitude (tilted view)** acts only when the map is tilted. Each aircraft (yours, the air groups and the air contacts) is then drawn at its altitude above the ground, linked to the ground by a light line, with its name. The command is ticked by default; it also exists in the Options, under the name **Aircraft altitude stalks**.

:::conseil
The tilted view gives an immediate reading of the vertical layering of a raid or a patrol. To give precise orders, return to the flat map: distances and headings can be read there without distortion.
:::

## 5.6 Weather on the map

STORM's weather varies in space and time: bad-weather zones with gradual edges, showers that evolve, fronts that move. The map shows exactly what the engine computes. The zones and fronts glide continuously across the map, even at high time compression.

The **Weather** layer (section 5.4) controls the whole set. The **View › Weather layers** submenu turns each of its four parts on or off:

| Layer | What it shows |
|---|---|
| Precipitation | rain and snow in the manner of a weather radar, from pale (light) to deep (heavy); rain and snow each have their own gradient |
| Cloud and fog | a veil for cloudy to overcast skies (a slightly cloudy sky is not drawn); mist and fog separately |
| Wind (barbs) | wind barbs: one barb for 10 knots, a half barb for 5, a pennant for 50; a small circle indicates calm |
| Fronts | the front line with its symbols, triangles for a cold front, semicircles for a warm front, both for an occluded or stationary front, facing the side towards which the front is advancing |

Each front bears a label: its name, its type and, if it is moving, its direction and speed (“towards 075° at 20 kt”). A more discreet dashed line shows its forecast position in three hours.

**The weather tooltip.** Leave the pointer still on the map for a short moment, away from any unit: if the point has something notable (a weather zone, precipitation, a sky at least half covered or reduced visibility), a bubble gives the precipitation in mm/h, the visibility, the cloud cover in eighths and the wind.

The colours of the weather layers follow the map theme: vivid on the coloured themes, muted on the Graphite themes.

![“Dusk over the Baltic”: a snowy cold front crosses the western Baltic; the legend at the bottom left, the weather tooltip on the right and the environment line at the top left](img/weather-front.webp)

The scenarios “Storm over the Baltic” and “Dusk over the Baltic” each show a cold front (appendix B). What the weather changes for detection, weapons and flight is described in volume 2.

## 5.7 Ruler, compass and distance

The **R** key (or **View › Ruler, compass and distance**) takes up the ruler; the pointer becomes a cross and a message recalls how to use it.

1. **Click** the starting point. A line follows the pointer, with a dashed circle centred on the last point placed, whose radius is the distance measured.
2. **Click** other points if you want to measure a route in several segments.
3. A **right click** removes the last point placed.
4. **R** or **Esc** puts the ruler away.

Each segment bears its label: the distance and the bearing, followed by the reciprocal bearing (“back”). The total distance of the route is displayed at the pointer. If only one of your units is selected and it is moving, the label adds the time it would take to cover this route at its current speed.

![The ruler between the Iver Huitfeldt and a Su-35S: 52 NM, 97 km, bearing 054° (reciprocal 234°), and the travel time at the unit's speed (at its speed)](img/ruler.webp)

Distances follow the unit of measure chosen in the Options (chapter 17). With mixed units, the ruler displays both nautical miles and kilometres.

### 5.7.1 Line of sight and viewshed

The **V** key (or **View › Line of sight and viewshed**) takes up the line-of-sight tool; the pointer becomes a cross. It answers two questions: “does this point see that one?” and “what can be seen from here?”.

1. **Click** the observer, then the **target**. The line is **green** if the target is seen. If it is not, the line is green up to the first obstacle, marked with a red dot, then **red** and dashed up to the target. A new click starts again with a new observer.
2. A **right click** (or **Shift + click**) draws the **viewshed** around the point clicked, out to 10 km: the visible ground is covered with a transparent green tint, dead ground stays bare.
3. **V** or **Esc** puts the tool away and clears what it drew.

If **only one of your units is selected**, it is the observer: one click gives the target directly, and the viewshed is drawn around it. The eye height depends on the unit: 2.5 m for a vehicle, 15 m for a ship, the flight altitude for an aircraft. With no unit selected, the eye is 2 m above the ground; the target is always taken 2 m above its ground.

A box at the bottom left gives the verdict (“Seen” or “Masked”), the distance, the cause and distance of the obstacle (terrain, or trees and buildings), the eye and target altitudes, and the terrain **profile** between the two: the ground filled, trees and buildings as a thin line, the line of sight in colour. The profile takes the roundness of the Earth into account, which is why a flat sea seems to bulge over a long distance.

The computation follows the same rules as those ground units use to see each other: the terrain, the typical height of what covers the ground (forest, buildings, crops…), the Earth's curvature with standard refraction. A wood can be seen into over about a hundred metres before it masks. The viewshed is a slightly coarser approximation than the point-to-point line of sight: when in doubt, check with a click on the target. The tool changes nothing in the game: it reveals no enemy unit and can be used while paused.

## 5.8 The legend

The legend is displayed by default at the bottom left of the map. It lists only what the map is showing at the present moment, with the colours actually used: it changes when you turn on a layer, move the map or change theme.

It always begins with the three side colours (friend, hostile, unknown), then adds, depending on what is visible:

- the uncertainty zones and passive bearings of contacts;
- mission, holding and orbit zones, refuelling and airborne early warning racetracks, chain links between missions;
- data and voice links;
- GNSS jamming and degraded accuracy zones;
- satellite ground tracks, sensor swaths, imagery requests and imaged scenes;
- controlled territories, military zones of the map, mines, munitions in flight;
- the weather layers present on screen (rain, snow, cloud, mist, wind, each type of front, forecast position).

A click on the **Legend** title collapses or expands it. **View › Legend** hides or restores it. These two choices are kept from one session to the next. When range circles are displayed, the legend refers to their own box, at the bottom right.

## 5.9 The order of battle

The **Order of battle** window (**F6**, or **Windows › Order of battle**) lists the units of your side. Its title recalls the number of units still in service out of the total.

![The Order of battle window: an air branch and a surface branch, with the name and type of each unit](img/oob.webp)

### 5.9.1 The tree

The units are sorted by domain: **air**, **surface**, **subsurface**, **land**, **facility**. Each branch indicates the number of units in service out of the total. Within a branch, the units of the same formation are grouped under the name of the formation; the others appear directly. Each row gives the name of the unit, followed by its type when the name does not already contain it; a lost unit remains in the list with the mention “destroyed”.

A click on a domain branch collapses or expands it; for a formation, it is the small triangle at the start of the row.

### 5.9.2 Searching and filtering

- The **Search a unit or a type** field keeps only the units whose name or type contains the text entered. During a search, all branches are expanded.
- The **living only** box hides lost units.

### 5.9.3 Selecting from the list

As the footer of the window recalls:

- **a click** on a unit selects it, like a click on the map;
- **a double click** selects it and centres the map on it;
- a click on the name of a **formation** selects the whole formation; a double click also centres the map on its units.

The row of the selected unit is highlighted, whether the selection was made in the list or on the map. The **O** key opens both the order of battle and the Contacts window. Selection itself, groups and orders are described in chapter 6.
