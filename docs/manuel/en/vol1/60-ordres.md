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

- In the **order of battle** (**F6**), a click on a unit selects it, a double click selects it and centres the map on it; a click on the name of a formation selects the whole formation (chapter 5, section 5.9).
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

It has no tabs: it is a single column that reads from top to bottom, and some parts of which appear only if they concern the unit (a ship has no altitude line, an aircraft has no compartments). Four keys open the card directly at a particular part: **F5** and **F8** the weapons, **F9** the sensors, **F10** the state; the part concerned is briefly highlighted.

Underlined names (type, sensors, weapons, communication means) open the equipment sheet in the database (**Ctrl+I**).

### 6.2.1 The header and the general information

![The top of a ship's card: header with thumbnail, name and class, “General information” block expanded, photo with its credit, “Sources and justification” block collapsed](img/card-info.webp)

- **The header** gives a thumbnail of the platform, the name of the unit, its class or type, and its side.
- **General information** is a collapsible block: a presentation of the platform in a few paragraphs. It stays open or closed from one unit to the next, as you left it.
- **The photo** of the platform, with its author and its licence.
- **Sources and justification**, also a collapsible block, indicates where the platform's values in the database come from; its title gives the number of traced values.

### 6.2.2 The unit table

Next come the unit's lines. Here are those most often encountered, in their order of appearance:

| Line | What it shows |
|---|---|
| Type | category and nations that use the equipment |
| Task | what the unit is doing at the moment |
| Position | latitude and longitude |
| Altitude | for an aircraft: altitude, flight level and, if it is climbing or descending, its vertical speed |
| Depth | for a submerged submarine |
| Speed, Heading | current speed and heading |
| Sensors | each sensor and its kind; solid square: in service, hollow square: switched off, amber colour: it is emitting |
| Formation | the unit's formation, with a **Select** button |
| Mission | the mission to which it belongs |
| Reflexes | automatic reflexes active or disabled for the side |
| Return to base | for an aircraft: automatic return at the fuel threshold (bingo) |
| Network | its place in the communication network, with a **Radio silence** button |
| Communications | its communication means |
| GNSS | quality of satellite navigation |
| Jamming | for a unit carrying a jammer: an on/off button |
| Weapons | each weapon, with its ready rounds (and in reserve), and a **Fire** button |

Other lines are added depending on the unit (battery, cargo, dipping sonar, mines, order delays…); a land vehicle also shows its class, its armour, its protection systems and its crew.

Below the table, a segmented gauge gives the **fuel** (or the battery) in quantity and as a percentage; for an aircraft, a marker indicates the return threshold. The **State** block follows: integrity bar, equipment by group and, for a ship, a diagram of the **compartments**. Their meaning is explained in volume 2.

### 6.2.3 The card controls

![A ship's card, lower part: fuel, state and compartments, unit reasoning, conduct (speed and heading), rules of engagement by domain, emissions](img/card-ship-2.webp)

The bottom of the card groups the controls. They appear only for a unit of your side that is still in service:

- **Unit reasoning**: why the unit is acting as it does (chapter 9);
- **Attacking**: present only during an attack; it gives the targeted contact and a **Cancel the attack** button (section 6.6);
- **Conduct**: speed, altitude or depth, heading (section 6.4);
- **Rules**: the unit's rules of engagement, **Free**, **Tight** or **Hold**, with their origin, an **inherit** button when the unit has its own setting, and a choice per contact domain (air, surface, subsurface, land). Setting them is described in chapter 8;
- **Air tactics** for an aircraft, **Submarine depth** for a submarine: settings specific to the unit, each on “inherit”, “on” or “off”; their effect is explained in volume 2;
- **Emissions**: section 6.7.

### 6.2.4 An aircraft's card and a formation's card

![An aircraft's card: altitude and flight level, automatic return at the bingo threshold, weapons, fuel gauge with the bingo marker, conduct with altitude slider and preset altitudes](img/card-air-2.webp)

An **aircraft**'s card follows the same layout, with in addition the altitude, the return to base and the bingo marker.

![A land formation's card: rules, Stop and Smoke, route by roads or across country, group conduct (speed held to that of the slowest vehicle, heading, Move off on the heading), vehicles and composition](img/card-formation.webp)

The card of a **formation** (or of a group) is shorter. It gives:

- the common **rules**, with the **Stop** and **Smoke** buttons;
- for land units, the **route**: **roads** or **across country**;
- the **group conduct**: a speed slider limited to that of the slowest unit (its name is recalled below), the heading with buttons from −90° to +90° around the average heading, and, if the group includes aircraft or submarines, their altitude or their depth; the **Move off on the heading** and **Stop** buttons;
- the number of **vehicles** in service and moving, and the **composition** by type, with the damaged units.

A lit button indicates the choice shared by all the units; a half-marked button, a choice that only some of them have.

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
| Attack (N) | the selection attacks this contact; N is the number of your units selected; greyed out with nothing selected |
| Attack with… | choice of weapon and salvo (section 6.6); only when a single unit is selected |
| Centre | centres the map on the contact |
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
| Stop | stops the units where they are |
| Cancel the attack (N) | cancels the attacks in progress; greyed out if there are none |

An additional entry, **Replenish N ship(s) alongside**, appears on a ship carrying fuel: the other surface ships of the selection come alongside it to replenish.

A **Transport** entry appears on a unit that can carry troops or vehicles, when the selection holds units that can board, or when a unit of the selection has units aboard: **Board the selection (N)** and **Disembark (once stopped)** (section 12.8).

### 6.3.3 On a point of the map (radial menu only)

The title gives the coordinates of the point. The entries:

| Entry | Effect |
|---|---|
| Go here (N) | sends the selection to this point (section 6.5); greyed out with nothing selected |
| New mission here | creates a mission centred on this point, of the type chosen in the list, and assigns the selection to it (chapter 9) |
| Water or ground here | opens the information bubble for the point (chapter 5, section 5.1.4) |
| Centre | centres the map on the point |

When a single unit is selected, three entries may be added depending on what it carries: **Loiter over zone** (a loitering munition, with a radius of 1 to 5 km), **Lay mines here** (radius of 0.5 to 2 km) and **Dip the sonar here** (helicopter with dipping sonar). A land unit, on a point within 300 m of an intact bridge, also has **Blow the bridge**: the bridge blows 15 min after the order is received if the unit is then still within 300 m of it. The use of these means is described in volume 2.

When the selection holds carriers with units aboard, **Set down here (N)** is added, and **Drop here (N)** for loaded aircraft (section 12.8.2).

## 6.4 Heading, speed and altitude

The **Conduct** part of the card (section 6.2.3) sets a unit's movement:

- **Speed**: a slider from zero to the unit's maximum speed, in knots at sea and in the air, in km/h on land. The chosen value is displayed while you drag the slider; the order is sent when you release it.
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

Each order sets a single destination. A **group** keeps its shape: each unit goes to the target point offset by its position relative to the centre of the group. A land **formation** takes its own route, by road or across country depending on the setting in its card.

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
