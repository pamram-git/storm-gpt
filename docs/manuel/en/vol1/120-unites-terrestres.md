# 12. Land units

Land units are commanded with the same actions as ships and aircraft: you select them (chapter 6), give them a destination, set their weapons and follow them in the windows. This chapter brings together what is specific to them on screen: how they are shown on the map, the card of a formation and that of a vehicle, the few orders reserved for the ground and the indicators to watch.

How a formation moves along roads or across the terrain, how a direct-fire engagement is resolved, what artillery does and how the AI manoeuvres its forces on the ground: all this is described in volume 2, chapter 4 (sections 4.1 to 4.6). The transport of units and the walking of infantry are the subject of section 4.7; their orders are presented in section 12.8 below.

## 12.1 On the map

### 12.1.1 A formation or its vehicles

The scenario groups vehicles into **formations**: a platoon, a company, a battalion. The map shows them in two ways depending on the zoom:

- **zoomed-out map**: each formation is shown as a single symbol, placed at the centre of its vehicles in service. Its name appears below, followed by two numbers in brackets: the vehicles in service and the total, for example “2nd company (9/10)”;
- **zoomed-in map**: the formation symbol disappears and each vehicle takes its own place again, with its own symbol and, closer still, its name.

Switching from one to the other is automatic: you simply zoom in or out. Formation names appear earlier than vehicle names (section 5.3.3).

A formation's symbol is always drawn in **APP-6**, with the mark of its echelon, even when the map displays vehicles in NTDS.

A formation that has lost vehicles carries a **thin ring** around its symbol, in the colour of what it has left: yellow, orange, then red as its ranks thin out. An intact formation has none. A selected formation is surrounded by the selection ring; on the zoomed-in map, it is its vehicles that are surrounded.

### 12.1.2 Vehicle symbols

In **APP-6**, each vehicle carries the NATO symbol of its category (section 5.3.1).

In **NTDS**, land units are drawn in a solid frame: a **rectangle** for a friendly unit, a **diamond** for a hostile unit. A black sign inside indicates the category:

| Sign | Category |
|---|---|
| cross (diagonals of the frame) | infantry |
| rounded oval | armour |
| cross and oval | mechanised infantry |
| arc with a dot | anti-aircraft artillery (guns) |
| arc with a missile nose | surface-to-air defence (missiles) |
| dot in the centre | artillery |
| missile nose alone | surface-to-surface missiles |
| arc and broken line | radar |
| letter M | other mobile unit |

A **double frame** denotes the symbol of a constituted unit rather than of a single vehicle. Facilities have a separate design, an unfilled grid (chapter 11). As for the other domains, a **speed leader** extends from the NTDS symbol of a moving vehicle, in its direction of travel.

Damage markings (status bar under the symbol, pictograms, wreck) are the same as for all units: see section 5.3.4.

## 12.2 Selecting

The actions in section 6.1 apply on the ground, with two particular features:

- on the **zoomed-out map**, clicking a formation's symbol selects **the whole formation**; **Ctrl + click** adds it to the current selection, or removes it;
- on the **zoomed-in map**, clicking a vehicle selects only that vehicle. The **F** key, or the **Its formation** entry of the radial menu, then extends the selection to its whole formation.

In the **order of battle** (F6), vehicles are listed in the **land** branch, grouped under the name of their formation; clicking this name selects the entire formation (section 5.9.3).

When a formation is selected, the selection banner displays its name and its number of vehicles (“2nd company · 10 vehicles”). For a formation that is not yours, the banner states “unit outside your command”, and its card offers no orders.

## 12.3 A formation's card

The card of a formation (**F2**) is presented in section 6.2.6. For a land formation, it reads as follows.

**The header** gives the name of the formation and its echelon: **platoon**, **company** or **battalion**.

**The common orders**, for a formation of your side:

- **Rules**: **Free**, **Tight**, **Hold** for all its vehicles (chapter 8);
- **Stop**: all vehicles stop;
- **Smoke**: each vehicle that still has some fires a smoke salvo;
- **Route**: **roads** or **across country**, the choice the formation will use for its next destination.

A lit button indicates a setting common to all vehicles in service; a half-marked button, a setting that only some of them share.

**Group conduct** offers a **speed** slider in km/h, limited to the speed of the slowest vehicle, whose name and speed are shown below (“Speed held to the slowest unit: …”). The **heading** is displayed in the middle of a row of buttons from **−90°** to **+90°**. **Move off on the heading** sends the formation straight ahead, on the displayed heading, for about fifteen kilometres; **Stop** holds it back. The formation then moves as a single block, according to its route setting. Immobilised vehicles are excluded from group conduct.

**The table** gives:

- **Vehicles**: the number in service out of the total, and how many are moving;
- **Composition**: one line per vehicle type, with the number in service out of the total and, if there are any, the number damaged (“2 damaged”). A type whose examples have all been lost is greyed out.

:::conseil
To give an order to a single vehicle of a formation, zoom in until you can see the vehicles and click the one you want: its card replaces that of the formation.
:::

## 12.4 A vehicle's card

A vehicle's card follows the general layout of section 6.2: header with photo, general information, unit table, State block and commands. Here are the lines that concern land vehicles only.

### 12.4.1 Task, speed and conduct

- The **Task** line shows, for a vehicle under way, whether it is driving on a road, with the name or type of the road (“on road · …”), or across the terrain (“under way · off road”).
- The **Speed** line follows the chosen system of units (section 17.5); the slider of the **Conduct** block, however, is always graduated in km/h.
- The **Conduct** block offers this **speed** slider, in steps of 1 km/h up to the vehicle's maximum speed, with the current speed next to it, and the two **route** buttons, **roads** and **across country**. There are no heading buttons for a vehicle: its direction follows the destination you give it.

### 12.4.2 The vehicle's characteristics

Below the common lines, the card details the vehicle:

| Line | What it displays |
|---|---|
| **Class** | **tank**, **tank (carousel loader)**, **fighting or transport vehicle** or **light vehicle** |
| **Armour** | a small table with seven rows, **hull fr.**, **hull side**, **hull rear**, **turr. fr.**, **turr. side**, **turr. rear** and **roof**, and two columns, **sabot** and **HEAT**; values are in mm of steel equivalent |
| **Reactive** | the type of reactive armour (light, heavy or Relikt), the number of bricks remaining and, where applicable, the note “(counted in the armour)” |
| **Active protection** | **hard-kill** or **soft-kill**, and the number of charges remaining |
| **Smoke** | the number of salvoes remaining, and a **Fire** button to fire one |
| **Fire control** | the rangefinder (laser, optical, simple sight or none), stabilisation, the thermal camera if there is one, and a quality score out of 100 |
| **Crew** | the fit crew members out of the full complement, for example “3 / 4” |
| **State** | the number of hits taken and the damage suffered (**immobilised**, **weapons out of action**, **optics out of action**), as soon as there is any |
| **Direct fire** | one line per on-board weapon, lit when it is ready to fire, with its rounds by type (**sabot**, **AP**, **HEAT**, **HE**) or its number of missiles; hovering over the line gives the kind of weapon and its range |

The **Reactive** and **Active protection** lines appear only for a vehicle fitted with them. What these protections and weapons are worth in combat is explained in volume 2, section 4.3.

### 12.4.3 Weapons and firing

Weapons that are not on-board weapons (surface-to-air missiles, artillery pieces, rocket launchers, loitering munitions) are listed in the **Weapons** line, with their ready and reserve rounds. Each usable weapon has a **Fire** button, which opens the list of contacts within range (section 6.6). An **indirect fire** weapon is triggered in the same way, on a contact. A loitering munition also has a **Loiter** button, which asks you to draw the search area on the map (section 6.3.3).

The effect of indirect fire and its delay are described in volume 2, section 4.4.

### 12.4.4 The State block

A vehicle's **State** block begins with the integrity bar, green, yellow, orange or red, and the corresponding percentage. The note **out of action**, with the time until it is back in service if known, is added where applicable. Below, the **Vehicle** group lists:

- **mobility**, **armament** and **optics**, each marked **destroyed** if lost;
- **crew**, with the number of fit members out of the complement;
- the number of **hit(s) taken**.

The **F10** key opens the card directly on this block (section 6.2).

## 12.5 Orders on the ground

Land units receive the orders described in chapter 6:

- **a destination**: **Insert** then a click on the map, or **Go here** in the radial menu (section 6.5.1). A formation works out its own route, by road or across the terrain according to the setting in its card;
- **the route**: the **roads** and **across country** buttons of the card, or the **Route: roads** and **Route: across country** entries of the **Conduct** submenu of the radial menu, for the whole selection;
- **stopping**: **L**, the **Stop** entry in a unit's menu, or the button in the card;
- **smoke**: the **Smoke** button of the formation card, or the **Fire** button of a vehicle's Smoke line;
- **attacking** a contact: **F1**, **Shift+F1** or a weapon's **Fire** button (section 6.6);
- **the rules of engagement**: chapter 8.

A formation can also receive an **attack**, **defence** or **delaying action** mission, created in the Missions window (section 9.1).

The interface offers no posture order or march formation: the arrangement of vehicles and their reactions under fire are a matter for the simulation (volume 2, section 4.2).

## 12.6 Monitoring the state of your forces

Several screens let you monitor a land force without opening each card:

- **on the map**, the ring of a depleted formation (section 12.1.1) and the status bar under a vehicle that has been hit (section 5.3.4);
- **the formation view** (**F7**): select the formation and read the **Fuel**, **Rounds** and **Damage** columns; critical values are highlighted there (section 6.8.2);
- **the To do window** (**F8**), which flags a vehicle that is **immobilised**, at **fuel at threshold** or **out of rounds** (section 9.5);
- **the engagement log** (**F4**), for shots fired and hits taken (chapter 8);
- **the losses summary** (**F12**), for vehicles lost on both sides (section 16.6).

Land units are not resupplied during the simulation: they have what they carry at the start of the scenario (section 11.7).

:::attention
An immobilised vehicle stays where it is, even if its formation moves off: it is no longer counted in group conduct. Spot it in the To do window.
:::

## 12.7 Opposing land forces

Enemy vehicles that your sensors have detected appear as **contacts**, with the symbols and stages described in chapter 7. An **identified** vehicle can be displayed in the unit card: it then gives its type, its class and the published characteristics of its platform, as well as the **Damage seen** block, which reports only what your side has been able to observe of its own fire (section 7.3).

Ares mode, which shows the real situation of all sides, is presented in chapter 10.

## 12.8 Troop transport

A land unit can board another one: an infantry team or section in a personnel carrier, a vehicle in a transport aircraft or an amphibious ship, a team in a helicopter. Three actions are enough: board, move the carrier, set down. The rules (capacities, delays, distances, loss of the carrier) are described in volume 2, section 4.7.

### 12.8.1 Boarding

1. Select the unit or units to board (section 6.1). They must be within **500 m** of the carrier: the order does not bring them to it.
2. Stop the carrier if it is moving: it takes nobody aboard on the move. An aircraft must be on the ground or stopped.
3. Open the **radial menu** on the carrier (left button held still) and choose **Transport › Board the selection (N)**, N being the number of units that can board.

The message “N unit(s) board …” confirms that the order has been sent. Boarding takes 1 min for a vehicle, 2 min for an aircraft and 10 min for a ship; it takes place only if the conditions still hold at the end of that delay (carrier still stopped, unit still within reach, room aboard). The **Transport** entry appears only on a unit that can carry, when the selection holds units that can be carried; only land units can be.

A unit aboard is no longer seen on the map. It no longer obeys orders to move or fire; its settings (rules of engagement, emissions) can still be changed in its card.

### 12.8.2 Setting down

Three ways to set down a carrier's units:

| Order | Where | Effect |
|---|---|---|
| **Disembark (once stopped)** | the carrier's radial menu, **Transport** submenu | the units get off when the carrier stops, after the delay (1 min, 2 min or 10 min depending on the carrier), around it; a ship sets them down on the nearest shore |
| **Set down here (N)** | radial menu on a point of the map | the carrier keeps its route; within 300 m of the point it stops, sets its units down after the delay, then goes on |
| **Drop here (N)** | radial menu on a point of the map | the aircraft drops all its units when it passes within 1 km of the point; they land around the point, with no delay |

N is the number of loaded carriers in the selection: the order applies to each of them. **Set down here** does not apply to a fixed-wing aircraft: for it, use **Drop here**, and give it a route that passes over the point. A new set-down order replaces the previous one.

The units set down are stopped, waiting for orders. If the carrier finds no land nearby, it keeps its units and the Engagement log says so.

### 12.8.3 On the map and in the card

On the map, a carrier with units aboard bears the mark **▣** after its name; the units aboard are not drawn.

The unit card (section 6.2) adds, as the case may be, the following lines:

| Line | What it shows |
|---|---|
| **Aboard** | for a carried unit, the name of its carrier |
| **Capacity** | for a carrier, the room taken against the total room: persons (“6 / 8 pers.”), vehicles (“1 / 2 vehicles”), payload mass in tonnes |
| **Units aboard** | the list of the units carried |
| **Set-down** | the set-down order waiting: “once stopped, after the delay”, “at a point of the route, then on” or “drop when passing the point” |

In the card's top view, an infantry team or section is drawn as persons on foot, losses greyed out.

### 12.8.4 The log

The Engagement log (**F4**) records each movement:

| Line | Event |
|---|---|
| “{unit} boarded {carrier}” | boarding complete |
| “{unit} got off {carrier}” | unit set down |
| “{unit} was dropped by {carrier}” | unit dropped |
| “{carrier} found no ground to set its units down” | no land within reach: the units stay aboard |
| “{unit} was lost with {carrier}” | carrier destroyed: unit lost (always with an aircraft or a ship) |
| “{unit} came out of the wreck of {carrier}” | land vehicle destroyed: the unit survived (one chance in two) and waits on the spot |

### 12.8.5 Infantry on foot

A team or section set down walks: 5.4 km/h on a road or open ground, a little less in forest, built-up areas or uphill (volume 2, section 4.7.6). It is commanded like a vehicle: destination, stop, attack. It has no fuel.

:::conseil
Do not disembark under fire: disembarking takes at least one minute stopped, and infantry on foot is no better hidden than a vehicle. Set it down out of the enemy's sight, then move it forward.
:::
