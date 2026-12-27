# 6. Selecting and giving orders

Commanding in STORM is done in two stages: you designate one or more of your units, then you tell them what to do. This chapter describes the interface actions used for each. What the units make of these orders (climbing, manoeuvring, detecting, firing) is explained in volume 2; missions are presented in chapter 9.

## 6.1 Selecting

### 6.1.1 With the mouse

| Action | Effect |
|---|---|
| click on one of your units | selects it, alone |
| click on the symbol of a formation | selects the whole formation |
| **Ctrl** + click on a unit | adds it to the selection, or removes it if it is already in it |
| **Ctrl** + click on a formation | adds or removes all its vehicles at once |
| **Shift** + drag | draws a frame: all your units and formations it contains are selected |
| **Esc** | clears the selection |

The frame retains only the units of your side. If it encloses exactly one complete formation, it is the formation that is selected.

A click on an **identified contact** opens its card (chapter 7); a click on a contact is never a move order. The selected unit is circled on the map, and the bar recalls what is selected (chapter 3, section 3.4.1).

:::attention
By default, a simple click on an empty part of the map **does not move** the selection. To send it somewhere, use “Go here” from the radial menu or the **Insert** key (section 6.5). If you click on the map anyway with a unit selected, a message reminds you of these two methods. The **Move on plain click** option in the Options (chapter 17) restores sending by simple click; it is to this setting that the reminder “click on the map to send it there” in the bar corresponds.
:::

### 6.1.2 From the windows

- In the **order of battle** (**F6**), a click on a unit selects it, a double click selects it and centres the map on it; **Shift** + click (**⌘** + click on a Mac) adds it to the selection or removes it; a click on the name of a formation selects the whole formation (chapter 5, section 5.9).
- In the **formation view** (**F7**), a click on a row selects that unit and centres the map on it (section 6.8).
- In the unit card, the **Formation** line bears a **Select** button that selects the unit's formation.

### 6.1.3 With the keyboard

| Key | Effect |
|---|---|
| Home / End | selects your next / previous unit and centres the map on it |
| F | from a selected vehicle, selects its whole formation |
| Ctrl + 1 to 9 (top row) | memorises the current selection as group 1 to 9 |
| 1 to 9 (top row) | recalls that group |
| 1 to 9, twice quickly | recalls the group and centres the map on it |
| Esc | clears the selection |

**Groups.** **Ctrl** and a number from the top row of the keyboard memorise the current selection under that number; a message confirms “Group N: … unit(s)”. The number alone recalls the group, and two presses in quick succession also centre the map on it. **Ctrl** and a number with nothing selected clear the corresponding group. Do not confuse these numbers with those of the **numeric keypad**, which are used for map views (chapter 5, section 5.1.2).

Groups are valid for the current session: they are not recorded with the save.

The selection can therefore be **a unit**, **a formation** or **a group** of several units; the unit card adapts to each case (section 6.2).

## 6.2 The unit card

The unit card opens with **F2** or with **Windows › Unit card**. It shows the current selection and updates itself while the simulation is running. With nothing selected, it displays “Select a unit on the map.”

The card of one of your units reads in three tiers: the **header**, a **status band** always in view, then four **tabs**, **Situation**, **Controls**, **Tactic** and **Platform**. The tab you choose stays open when you move from one unit to another, and the width of the card does not change from one tab to the next. Some lines appear only if they concern the unit (a ship has no altitude, an aircraft has no compartments).

Four keys open the card directly at a particular part and briefly highlight it: **F5** and **F8** the weapons and **F9** the sensors (**Tactic** tab), **F10** the state (**Situation** tab).

Underlined names (type, sensors, weapons, communication means) open the equipment sheet in the database (**Ctrl+I**).

![The card of one of your aircraft (Air 1, on ground alert): the header, the status band (task, altitude, speed, heading, main weapons, fuel gauge with the bingo threshold) and the four tabs, open on Situation](img/card-air-tabs.webp)

### 6.2.1 The header and the status band

**The header** gives a thumbnail of the platform, the name of the unit, its class or type, and its side.

**The status band** sums the unit up at a glance:

| Cell | What it shows |
|---|---|
| Task | what the unit is doing at the moment, followed by the name of its mission |
| Altitude | for an aircraft: altitude, flight level and an arrow if it is climbing or descending |
| Depth | for a submerged submarine |
| State | for the other units: their integrity as a percentage |
| Speed, Heading | current speed and heading |
| Weapons | the two longest-reaching weapons that still have rounds, with their ready rounds; for a land vehicle without missiles, **Main gun**: its gun and its shells |
| Fuel | quantity, maximum and percentage (or the battery of an electric aircraft); for an aircraft, the return threshold (bingo) is marked on the bar |

The fuel bar turns amber below 25 %, red at the return threshold.

### 6.2.2 The Situation tab

- **Unit reasoning**: why the unit is acting as it does, in sentences (chapter 9, section 9.6);
- **Situation**: the position, the formation (with a **Select** button), the network (with a **Radio silence** button), order delays, satellite navigation (GNSS), and depending on the unit the cargo, the units carried, the embarked air base, the dipping sonar, the mines, the air logistics;
- the **State** block: integrity bar, equipment by group and, for a ship, a diagram of the **compartments**. Their meaning is explained in volume 2.

### 6.2.3 The Controls tab

- **Battery**, **AIP**: a submarine's reserves, with how long they last;
- **Return to base**: for an aircraft, automatic return at the fuel threshold (bingo);
- **Rearming**: the configuration the aircraft will take at its rearmings (chapter 11);
- **Fire reserve**: the share of its rounds the unit keeps for your attack orders (below);
- **Conduct**: speed, altitude or depth, heading (section 6.4).

![The Controls tab of a frigate's card: the Fire reserve list, then the conduct](img/card-reserve.webp)

A dot **●** on the tab title warns that an aircraft is nearing its return threshold (fuel below 125 % of bingo).

### 6.2.4 The Tactic tab

- **Attacking**: present only during an attack; it gives the targeted contact and a **Cancel the attack** button (section 6.6);
- **Engagement**: the **Weapons**, each weapon with its ready rounds (and in reserve), the rounds kept by the fire reserve (“2 kept”) and a **Fire** button;
- **Rules**: the unit's rules of engagement, **Free**, **Tight** or **Hold**, with their origin, an **inherit** button when the unit has its own setting, and a choice per contact domain (air, surface, subsurface, land). Setting them is described in chapter 8;
- **Air tactics** for an aircraft, **Submarine depth** for a submarine, **Artillery** for an artillery piece: settings specific to the unit, each on “inherit”, “on” or “off”; their effect is explained in volume 2;
- **Emissions** (section 6.7), then the **Sensors** line (solid square: in service, hollow square: switched off, amber colour: it is emitting), **Reflexes** and **Jamming** (one on/off button per family of jammers when the unit carries several, volume 2, 8.2).

A dot **●** on the tab title warns that the unit reasoning holds an alert (fire withheld by its rules, out of rounds, evasion…).

**The fire reserve.** The **Fire reserve** list, in the **Controls** tab of the card of one of your units, offers **None**, **20 %**, **50 %** and **100 %**. The unit then keeps that share of each of its weapons, computed on what it carries at the moment of the choice and rounded up: with 20 % and eight Hellfire, it keeps two. These rounds are not fired by automatic fire (weapons free, missions); only an attack order of yours can fire them (section 6.6). It is a game rule to keep the means to strike a target you will choose: a battery or an armed drone does not empty its load on the first contacts that come along. To take into account rounds fired or reloaded since, choose the share again; **None** lifts the reserve. The automatic defence against incoming munitions (volume 2, 6.4) ignores it. A scenario can set a reserve from the start (volume 4, 7.8).

### 6.2.5 The Platform tab

![The contents of a ship's Platform tab: “General information” block expanded, photo with its credit, “Sources and justification” block collapsed](img/card-info.webp)

- **Type**: category and nations that use the equipment; **Communications**: its communication means; for a land vehicle, its class, its armour and its protection systems;
- **General information**, a collapsible block: a presentation of the platform in a few paragraphs. It stays open or closed from one unit to the next, as you left it;
- **the photo** of the platform, with its author and its licence; a click enlarges it;
- **Sources and justification**, also a collapsible block, indicates where the platform's values in the database come from; its title gives the number of traced values.

### 6.2.6 The card of a formation or a group

The card of a **formation** (company, battalion) or of a **group** of selected units has the same band and the same tabs, without the Platform tab:

- the band gives the **Strength** (units in service out of the total, and the number of types), the number of units **Moving**, their mean **Speed** and **Heading**;
- **Situation**: the number of **vehicles** in service and moving, and the **composition** by type, with the damaged units;
- **Controls**: the **group conduct** (a speed slider limited to that of the slowest unit, whose name is recalled below, that unit's typical speeds, the heading with buttons from −90° to +90° around the average heading and, if the group includes aircraft or submarines, their altitude or their depth; the **Move off on the heading** and **Stop** buttons), then forming and dissolving groups (section 6.8.3);
- **Tactic**: the common **rules**, the **route** of land units (**roads** or **across country**) and the **Smoke** button.

A lit button indicates the choice shared by all the units; a half-marked button, a choice that only some of them have.

A **contact**'s card has neither controls nor tabs: it is described in chapter 7 (section 7.3).

## 6.3 The context menu and the radial menu

STORM offers two mouse-driven order menus. They offer the same orders, presented differently.

- The **context menu** opens with a **right click** on a contact or on one of your units. A right click on an empty point of the map does not open this menu but the information bubble for the ground or the sea (chapter 5, section 5.1.4).
- The **radial menu** opens by **holding the left button still** for a short moment, on a contact, on one of your units or on any point of the map. A ring fills under the pointer during the wait; if the mouse moves, the menu does not open. The delay is set in the Options (**Radial menu delay**, from 0.3 to 1.5 s, 0.6 s by default).

![A contact's context menu: title “Contact C9”, then Attack (1), Attack with… and Centre](img/ctxmenu.webp)

The radial menu presents the orders in sectors around the pointer; the title or the name of the sector hovered over is displayed in the centre. A sector marked with a small triangle opens a list beside the ring. A greyed-out sector is not available. **Esc** or a click elsewhere closes the menu; with the keyboard, **Enter** chooses the active sector.

![The radial menu on a contact: three sectors, Attack, Attack with… (marked with the triangle) and Centre; the centre displays the sector hovered over](img/radial.webp)

### 6.3.1 On a contact

The title is the number of the contact (“Contact C9”). The entries:

| Entry | Effect |
|---|---|
| Escort (N units) | the aircraft, ships and submarines of the selection escort this contact (section 6.9); greyed out with nothing selected |
| Attack (N) | the selection attacks this contact; N is the number of your units selected; greyed out with nothing selected |
| Attack with… | choice of weapon and salvo (section 6.6); only when a single unit is selected |
| Centre | centres the map on the contact |
| Contact card | opens the contact's card, a short one until it is identified (section 7.3) |
| Posture | your attitude to this contact: **Hostile**, **Neutral**, **Assumed friend**, **Ignore** or **As classified**; it stands in for its classification in the automatic fire of your units (volume 2, 6.1.9) |
| Cyber operation | only when geopolitics is active: list of the possible operations against the unit behind the contact (chapter 15) |

### 6.3.2 On one of your units

The title is the name of the unit. If it is part of the selection, the menu acts on the whole selection and the title adds “Group of N units”; otherwise, it acts only on that unit.

| Entry | Effect |
|---|---|
| Select | selects this unit alone |
| Similar units | selects all your units in service of the same platform |
| Its formation | selects its formation (greyed out if it has none) |
| Conduct | list: speed ¼, ½, ¾ or max; altitudes from 150 to 9,000 m for aircraft; depth surface, periscope, 100 m or 200 m for submarines; route roads or across country for land units |
| Mission | list of your side's active missions to join, and **Leave its mission** |
| New mission | list of the mission types these units can carry out; the choice opens the Missions and objectives window on the creation of that type (section 9.1.2) |
| Stop | stops the units where they are |
| Cancel the attack (N) | cancels the attacks in progress; greyed out if there are none |

When the selection holds aircraft, ships or submarines other than the unit pointed at, the entry **Escort *Name* (N units)** sets them to escort it (section 6.9).

An additional entry, **Replenish N ship(s) alongside**, appears on a ship carrying fuel or munitions: the other surface ships of the selection come alongside it to replenish.

A **Transport** entry appears on a unit that can carry troops or vehicles, when the selection holds units that can board, or when a unit of the selection has units aboard: **Board the selection (N)** and **Disembark (once stopped)** (section 12.8).

For aircraft, the **Return, ground, take-off** entry offers **Return / land on deck**, **Stay on the ground** and **Take off** (section 11.4), and the **Rearm with…** entry chooses the loadout of their next rearmings (section 11.4.4). On a ship carrying underwater drones, the **Underwater drone** entry offers **Launch** (about 15 min, ship at 5 knots at most, sea state 4 at most) and **Recover on board** (about 20 min, the drone joins its ship on the surface).

![The radial menu of an aircraft: the Return, ground, take-off entry opens Return / land on deck, Stay on the ground and Take off](img/radial-air.webp)

### 6.3.3 On a point of the map (radial menu only)

The title gives the coordinates of the point. The entries:

| Entry | Effect |
|---|---|
| Go here (N) | sends the selection to this point (section 6.5); greyed out with nothing selected |
| New mission here | opens the creation of a mission of the type chosen in the list, in the Missions and objectives window, with this point as the centre of the zone; you set the mission there, then draw its radius on the map (chapter 9, section 9.1.2) |
| Water or ground here | opens the information bubble for the point (chapter 5, section 5.1.4) |
| Centre | centres the map on the point |

When a single unit is selected, three entries may be added depending on what it carries: **Loiter over zone** (a loitering munition, with a radius of 1 to 5 km), **Lay mines here** (radius of 0.5 to 2 km) and **Dip the sonar here** (helicopter with dipping sonar). A land unit, on a point within 300 m of an intact bridge, also has **Blow the bridge**: the bridge blows 15 min after the order is received if the unit is then still within 300 m of it. The use of these means is described in volume 2.

When the selection holds carriers with units aboard, **Set down here (N)** is added, and **Drop here (N)** for loaded aircraft (section 12.8.2).

The **Channel: start here** entry sets the start of a channel through your side's minefields. Then open the radial menu at its end point: **Channel: end here** offers a width (**Width 0.5 km**, **1 km** or **2 km**) or **Cancel the channel**. In the channel, your mines spare the units of your side.

## 6.4 Heading, speed and altitude

The **Conduct** part of the card (section 6.2.3) sets a unit's movement:

- **Speed**: a slider from zero to the unit's maximum speed, in knots at sea and in the air, in km/h on land. The chosen value is displayed while you drag the slider; the order is sent when you release it. Under the slider, buttons give the unit's **typical speeds**, taken from its own model: **Loiter**, **Cruise**, **Military** and **Max** for an aircraft; **Economic** and **Max** for a ship; **Silent** and **AIP** for a submarine; **Off road** and **Road** for a vehicle; **Walk** for infantry. The button of the ordered speed is lit; a button's tooltip gives its value. For a group, they are the speeds of the slowest unit.
- **Altitude** (aircraft): a slider up to the aircraft's ceiling, with the altitude and flight level, and preset buttons **150 m**, **1,000 m**, **3,000 m**, **6,000 m**, **9,000 m** and **ceiling** (only those that remain below the ceiling are offered).
- **Depth** (submarines): a slider up to the maximum depth, and buttons **surface**, **periscope**, **50 m**, **100 m**, **200 m** and **max**. When the bottom is too close, a line indicates the depth limited by the bottom.
- **Route** (land units): **roads** or **across country**.
- **Heading** (units that are not land units): the current heading and six buttons that change it by **−90°**, **−30°**, **−10°**, **+10°**, **+30°** or **+90°**.

Next to the ordered value, the card displays the current value as long as the unit has not reached it: an aircraft takes the time it needs to climb, a submarine to dive. The rate at which each platform carries out these orders is described in volume 2. For several units at once: group conduct (6.2.4), **Conduct** menu (6.3.2) or formation view (6.8).

## 6.5 Destinations and waypoints

### 6.5.1 Sending the selection somewhere

Two actions give a destination:

- **Insert** (**Command › Go to**), then a click on the map: the pointer changes and a message invites you to click the destination; **Esc** cancels it;
- **Go here** in the radial menu, opened on the desired point (section 6.3.3).

An aircraft sent this way keeps its ordered speed, or takes its cruise speed if it has none: it does not set off at full power. Each order sets a single destination. A **group** keeps its shape: each unit goes to the target point offset by its position relative to the centre of the group. A land **formation** takes its own route, by road or across country depending on the setting in its card.

To stop: **L** (**Command › Stop (selection)**), the **Stop** entry of a unit's menu, or the **Stop** button of a formation card. **Ctrl+L** stops all your units. **U** removes the selection from its mission.

### 6.5.2 Modifying a flight plan

Routes with several waypoints are those of the **flight plans** of air missions. They are opened from the missions window, with the **Edit on the map** button (chapter 9). During editing, the map displays the points of the plan and a message recalls the actions:

- **dragging** a point moves it;
- **clicking on a leg** inserts a point;
- **right click** on a point deletes it;
- **Esc** ends the editing.

The departure, the objective and the return stay in place; a message explains any refused modification. The flight itself is described in volume 2, chapter 2.

## 6.6 Attacking

Three actions launch an attack, and a fourth cancels it:

| Order | How |
|---|---|
| Attack | **F1** with the pointer on a contact, or **Attack (N)** in the contact's context or radial menu |
| Attack with… | **Shift+F1** with the pointer on a contact, or **Attack with…** in the contact's menu |
| Fire | **Fire** button of a weapon in the unit card |
| Cancel the attack | **E**, the **Cancel the attack** entry of a unit's menu, or the button of the card's **Attacking** block; **Ctrl+E** for all your units |

**Attack with…** opens a list: each of the unit's weapons able to engage this kind of target, with its range, and one line per salvo (1, 2 or 4, within the limit of the ready rounds). A greyed-out weapon indicates why it cannot fire (target too close or out of range); if no weapon is suitable, the list says so. With several units selected, **Shift+F1** offers the weapons of the first one.

The card's **Fire** button opens a small panel “Fire: ” followed by the name of the weapon. It gives the number of ready rounds and the list of contacts, from the nearest to the farthest, with their distance: for each contact within range, three buttons **1**, **2** and **4** choose the salvo; the others are marked “out of range”.

An attack order can fire the rounds the unit keeps in its fire reserve (section 6.2.3): the reserve only holds back its automatic fire.

Weapons states and the engagement log are presented in chapter 8; what becomes of the shots is explained in volume 2, chapter 6.

## 6.7 Emissions

The emission controls are in the unit card:

- The **Emissions** part, at the bottom of the card, has four buttons: **Silent**, **Nav.**, **Radars** and **All active**. The lit button is the state in force. A state requested during a pause is marked as pending, with a note: the order is sent and will be applied when the time resumes. When an instruction comes from the doctrine or the mission, it is recalled next to the title, with its origin.
- The **Network** line bears the **Radio silence** button; once radio silence has been imposed, the same button becomes **Transmit** to lift it.
- The **Jamming** line, for units carrying a jammer, is a button that shows its state and reverses it: “off — switch on” or “on — switch off”.

What each state switches on or off, and what it changes for detection, is explained in volume 2, chapter 5; jamming and networks, in volume 2, chapter 8.

## 6.8 Formations and formation view

### 6.8.1 Formations

The scenario groups land units into **formations** (a company, for example); you can also form your own groups (section 6.8.3). With the map zoomed out, a formation fits into one symbol; with the map zoomed in, you see its vehicles, circled when it is selected. Its common orders are given in its card (section 6.2.4); its behaviour on the ground is described in volume 2, chapter 4.

### 6.8.2 The formation view

The **formation view** (**F7**, or **Windows › Formation view**) presents the current selection as a table, one row per unit. Its title gives the number of units.

![The formation view of three ships: rules and Stop buttons, speed ¼, ½, ¾, max, then one row per unit](img/table.webp)

The columns: **Unit**, **Platform**, **Activity** (with the targeted contact during an attack and the mission), **Speed**, **Altitude**, **Fuel**, **Rounds**, **Damage**, **ROE** and **Emissions**. A click on a column title sorts the table; a click on a row selects the unit and centres the map on it. Values that require your attention (fuel at threshold, rounds exhausted, damage) are highlighted.

Above the table, orders apply to the whole selection:

- **Rules**: **Free**, **Tight**, **Hold**;
- **Stop**;
- **Cancel the attacks (N)**, when some units are attacking;
- **Speed**: **¼**, **½**, **¾** or **max**, each unit taking that fraction of its own maximum speed;
- **Altitude (aircraft)** from 150 to 9,000 m, and **Depth (submarines)** surface, periscope, 100 m or 200 m, when the selection contains them.

:::conseil
Select a force with the frame and keep the formation view open beside the map: you can follow its fuel, its rounds and its damage at a glance.
:::

### 6.8.3 Forming, changing and dissolving a group

During the simulation, you can gather your units into **groups** commanded like a formation. A group takes only living units of your side and of one medium: aircraft, ships (surface or submarine) or land units.

**Forming a group.** Select the units (frame, or Shift + click), the first one selected becoming the **leader**. The card of the selection shows a **Group** section: **Form a group (n)** asks for a name, then creates the group. If the selection mixes media, the section says so and offers nothing.

**Commanding the group.** Once selected (a click on its symbol, or **F** from one of its units), the group takes the orders of a formation: a destination given on the map, **Stop**, the rules, the conduct (speed, heading, altitude, depth). Its card adds:

- for ships, the **Formation on the way**: **Line abreast**, **Line ahead** or **Wedge**; for aircraft, the **Flight formation**: **Line abreast**, **Trail** or **Vic**. At each destination, every unit is given its place in this shape around the point aimed at, 1 km between ships and 500 m between aircraft; the group goes there at the speed of its slowest unit;
- **Mission**: the list of your side's active or waiting missions, where choosing a mission assigns every unit of the group to it, and **Leave the mission**;
- the list of units, the leader marked ★: the **★** button of another unit makes it the leader, the **✕** button takes it out of the group;
- **Dissolve the group**, after confirmation: the units stay where they are, with their orders.

**Adding units.** Select the group and the units to add (Shift + click), then, in the card of the selection, choose the group under **Add to** and click **Add**. A unit belongs to one group only: joining one takes it out of the other. **Take out of their group (n)** takes the selected units out of their group. The last member taken out dissolves the group.

The scenario's formations are changed in the same way. Groups and their settings are recorded with the save.

## 6.9 Escorting

The **Escort** order puts an aircraft, a ship or a submarine on station on a unit of your side or on a contact, and keeps it there: it is the gesture of the interception (seeing an intercepted aircraft out of your airspace) or of shadowing a ship.

- **On a contact**: select your units, then choose **Escort (N units)** in the contact's menu (section 6.3.1).
- **On one of your units**: select the escorts and the unit to escort, then open the menu of the latter and choose **Escort *Name* (N units)** (section 6.3.2).

The message area confirms the order: “2 unit(s) escorting C14”. The land units of the selection are not concerned.

**The station.** An aircraft takes station 1 km from an intercepted aircraft, on its right rear quarter, in sight of its crew (1.5 km from a friendly aircraft), at the same altitude. A ship takes station 3 km astern of its target, a submarine 5 km. The escort matches its target's speed, a little faster while it has to catch up. An aircraft on ground alert takes off at once to join its target.

**The card.** During the escort, the unit's task is “Escorting *Name*”, and under the speed slider of the Controls tab a line recalls: “Escorting *Name*: speed and heading follow it; an order of speed or heading ends the escort.”

**The end of the escort.** It ends when the target is lost (contact dropped by your side, unit destroyed or gone home), when the escort goes home or is destroyed, and as soon as you give it another order: move, speed, heading, attack or mission. If the escorted contact disappears from your picture for a moment and comes back under another number, the escort takes it up again by itself, searching the farther the longer it has lost it.

:::conseil
To see an intercepted aircraft out, first set your fighters' rules of engagement to **Hold**: the escort does not change their rules, and an aircraft with weapons free close to a hostile contact fires as soon as it can.
:::
