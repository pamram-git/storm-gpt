# 11. Bases and logistics

This chapter shows where the interface displays air bases, their facilities, their stocks and their aircraft, and which actions let you act on logistics: sending an aircraft off, watching it return, imposing a loadout on it, resupplying a base by transport aircraft, replenishing a ship at sea. It describes screens. How a base turns its aircraft around, what the loss of a runway or a depot costs, and the mechanics of rearming are explained in volume 2: section 2.2 for bases and flight decks, section 2.6 for air logistics, section 3.6 for naval support, section 4.5 for land logistics.

| You are looking for… | Where to read it |
|---|---|
| a base's facilities and their state | on the map, in the order of battle (**facility** branch) and in their card (11.2) |
| an aircraft on the ground, its delay before departure | unit card, **Task** line and Unit reasoning (11.3) |
| an aircraft's return threshold | unit card, **Return to base** line and fuel gauge (11.3) |
| a base's munition stock | resupply form of the Missions and objectives window (11.5) |
| a transfer of munitions between bases | same form, then Engagement log (11.5) |
| a tanker ship's cargo | the ship's card, **Fuel cargo** line (11.6) |

## 11.1 What STORM calls a base

An **air base** is a named location in the scenario, from which the aircraft attached to it take off and to which they return. It is not a unit: it has no symbol of its own on the map, no card and no dedicated window. You see it through three things:

- its **facilities**, when the scenario has placed some: runways, shelters, hangars, fuel tanks, depots, command post. These, on the other hand, are units, with a symbol, a card and a state;
- the **aircraft** attached to it: their card says whether they have a home base, whether they are on the ground and when they will take off again;
- its **munition stock**, which is displayed in the resupply form of the Missions and objectives window.

An aircraft carrier or a ship with a flight deck plays the same role for its embarked aircraft. How it works is described in volume 2, sections 2.2.5 and 3.6.5.

:::attention
The **Base sheet** window (Windows menu, **Search the database (sheet)** entry, **Ctrl+I**) has nothing to do with air bases: it opens the **equipment database**, that is, the characteristics of aircraft, ships, vehicles, sensors and weapons (section 6.2).
:::

Bases, their stocks and their facilities are defined in the scenario editor: see volume 4, sections 2.5.8, 5.4 and 5.5.


### Fuel stock

A base with a stock also keeps a **fuel stock** (kg), shown on its card (click on the base) with the number of full loads it makes for its aircraft. Aircraft on the ground refuel from it during their turnaround, while a fuel tank of the base is in action; with the stock dry, an aircraft with less than half its tanks stays on the ground. The scenario sets the stock (the base's `fuel_kg` key); otherwise it is ten full loads of the aircraft based there (hypothesis H). A fuel tank destroyed takes its share of the fuel. Fuel travels like a munition in resupply missions (1 kg a unit). A base without a stock refuels freely, as before. A ship's flight deck has its own base card, opened from the ship's card (**Embarked air base** line).

## 11.2 Facilities

### 11.2.1 On the map and in the order of battle

A facility is drawn on the map like any unit, in the colour of its side. With NTDS symbols, it can be recognised by its **grid**: a pattern of lines, without a solid frame. With APP-6 symbols, it takes the standard's facility symbol. The choice between the two symbol sets is described in section 5.3.

In the **order of battle** (**F6**, section 5.9), facilities form the last branch, **facility**, after the air, surface, submarine and land branches. As elsewhere, the branch shows the number of facilities in service out of the total; clicking a line selects the facility, and double-clicking also centres the map on it. The **living only** box hides those that have been destroyed.

A base may have several dozen facilities, grouped within a radius of a few kilometres. To tell them apart, zoom the map in until the names appear (section 5.3), or search for them by name in the order of battle's search field.

### 11.2.2 A facility's card

When selected, a facility opens the same unit card as other units (**F2**, section 6.2): photo and type, position, sensors and weapons if it has any, then the **State** block. This is the block that tells you about the base:

| What the State block shows | Meaning on screen |
|---|---|
| **integrity N %** and colour bar | the share of the facility still in working order; the bar goes from green to yellow, to orange, then to red |
| **out of action, back in N min** | the facility no longer performs its function; the remaining time decreases until it is back in service |
| **out of action** | same state, with no time displayed |
| **destroyed** | the facility is lost |

When a facility goes out of action and then comes back, the **Engagement log** (**F4**, chapter 8) records it in two lines: “*Name* out of action (back in *duration*)”, then “*Name* back in action”. What the loss of a runway, a fuel tank, a shelter, a hangar or a depot changes for the base's aircraft is described in volume 2, sections 2.2.2 to 2.2.4.

For an identified **opposing** facility, the card shows only the damage that your side has observed, under the heading **Damage seen**: no damage seen, hit (effect unknown), damaged or destroyed. The real state appears only in Ares mode (chapter 10).

:::conseil
The **Storm over the Baltic** scenario has several dozen facilities spread over its bases, with stocks and transport aircraft: it is the best place to become familiar with everything in this chapter.
:::

## 11.3 Aircraft at the base

An aircraft on the ground at its base remains a unit of your side, visible in the order of battle and selectable. Its card, the formation view and the To do window tell you where it stands.

### 11.3.1 In the unit card

![The card of a transport aircraft on the ground: the Task line (“on the ground · take-off in 40 min”) gives the delay before departure and the mission; the Unit reasoning (“On the ground, refuelling”) repeats it; the Return to base line shows the bingo threshold](img/tuto-herkules.webp)

The card is laid out as a status band and four tabs (section 6.2): the task and the fuel gauge are in the band, the return to base and rearming under the **Controls** tab, the weapons under **Tactic**. The useful lines for following an aircraft at its base are as follows:

| Card line | What it displays |
|---|---|
| **Task** | “on the ground · take-off in N min” while the aircraft is being turned around; with a mission, its name follows (“· mission *Name* (*type*)”); “returning to base” during the return flight |
| **Return to base** | “automatic at bingo (N kg)”: the aircraft will return on its own at this fuel level; “impossible: no home base” if it has no base to land at |
| **Weapons** | each weapon, with its ready rounds; these are the ones from the most recent rearming |
| **Rearming** | for one of your aircraft whose type has loadouts: the loadout it will take at its rearmings (**Automatic**, or a loadout chosen), its rounds, then what became of the order at the last rearming: taken, or refused with its reason (section 11.4.4) |
| **Air logistics** | the aircraft's state in its mission's logistics, when there is one: “held on the ground in reserve (continuous patrol)”, “relieving *Name* on station”, “relieved on station by *Name*”, “leaving station with no relief”, “joining tanker *Name*”, “refuelling from *Name* (N kg received)”; the line's **Select** button selects the other aircraft named |
| **Fuel** gauge | quantity and percentage, with a mark at the return threshold (bingo) |
| **Fuel available to give** | for an air-to-air refuelling tanker only: what it can still give |

The **Unit reasoning**, at the top of the card's **Situation** tab or in its own window (**Shift+F10**, section 9.6), gives the same information in sentences: “On the ground, refuelling: off again in N min.” during turnaround; “Going home: fuel at the return threshold (bingo).” or “Going home.” during the return.

**Aircraft on ground alert.** A scenario may put aircraft **on alert** at their base: armed and fuelled, they wait for your order. Their task reads “on the ground · on alert, awaiting an order”, and the unit reasoning: “On the ground, on alert: takes off as soon as it is given an order (Go to, take-off, mission).” They leave with no turnaround delay as soon as you give them a move order, an attack, an escort or a mission. In the Missions and objectives window they are listed among the available aircraft as “ready” (section 9.1.4).

### 11.3.2 In the formation view and the To do window

Select all the aircraft of a base (with a selection box, or with **Similar units** in the radial menu, section 6.3) and open the **formation view** (**F7**, section 6.8): the **Activity** column displays “on the ground (refuelling)” for those being turned around, and the **Fuel** and **Rounds** columns let you compare them at a glance.

The **To do** window (**Shift+F8**, section 9.5) flags the aircraft that need your attention: **fuel at threshold**, **out of rounds**, **idle, no order nor mission**.

## 11.4 Taking off, returning, changing loadout

These actions go through ordinary orders, missions and air logistics settings. The radial menu of an aircraft of your side (section 6.3.2) also has a **Return, ground, take-off** entry, which acts on it and on the aircraft of the selection:

| Entry | Effect |
|---|---|
| Return / land on deck | the aircraft returns to its base or lands on its ship, then resumes its mission after its turnaround |
| Stay on the ground | the aircraft leaves its mission and drops its patrol or transit; in the air, it returns to its base and stays there |
| Take off | an aircraft on the ground takes off at the end of its turnaround, if a runway of its base is in action, then circles over its base |

### 11.4.1 Sending an aircraft off

An aircraft without a mission stays on the ground at its base: it no longer takes off by itself at the end of its turnaround. It leaves when it has something to do: a **Go to** order (chapter 6), a mission to which you assign it (chapter 9) or the **Take off** order (above). A Go to given to an aircraft on the ground waits for the end of its turnaround and for a runway in action; a heading order or a stop does not make it take off. The **Task** line of its card's status band shows how many minutes it still needs before it can leave. For a planned strike, each aircraft's departure time appears in the **mission plan** (section 9.2).

### 11.4.2 The return

You can send an aircraft home at any time with **Return / land on deck** (above). Otherwise, return to base is **automatic**: an aircraft returns on its own when its fuel reaches its return threshold, displayed on the **Return to base** line, or when it has no munitions left, if the side's reflexes are active (**Reflexes** line of the card; chapter 17 for the setting). During the return flight, the Task line displays “returning to base”.

An **air-to-air refuelling** mission can divert an aircraft short of fuel to a tanker instead of sending it home; the **Air logistics** line of its card shows this (“joining tanker *Name*”). Creating this mission is described in chapter 9, and how it works in volume 2, section 2.6.4.

### 11.4.3 Imposing a loadout

An aircraft's weapons change at **rearming**, at its base, and within the limits of that base's stock. Two settings decide it:

- **Automatic loadout**, in the Air logistics part of the **Doctrine and ROE** window (section 9.4) for the whole side, or in a mission's details (section 9.1.5) for that mission only: at rearming, the aircraft takes the published loadout best suited to its mission;
- **Imposed loadout**, in a mission's details: one list per aircraft type in the mission, **free (automatic choice)** or one of its published loadouts. Loadouts of another nation are greyed out.

The change appears in the card's **Weapons** list after rearming. If the imposed loadout is not in the base's stock, the aircraft keeps its weapons. These air logistics decisions are recorded in the AI decisions window, in Ares mode (chapter 10), and at the debriefing (chapter 16). How the loadout is chosen is explained in volume 2, section 2.6.2.

### 11.4.4 Rearming an aircraft with the loadout of your choice

You can also choose the weapons of one aircraft, whatever its mission. Two ways:

- in the aircraft's card, the **Rearming** line: a list with **Automatic (for the mission)**, the published loadouts of its type and your **loadout templates** (marked "template"); under the list, the rounds of the loadout chosen;
- in an aircraft's radial menu (hold the left button), **Rearm with…**: the same list, applied to this aircraft and to the aircraft of the same type in the selection.

Loadout templates are those you saved in an editor (STORM Editor or STORM's editor, **Save as template** button): STORM reads them when the scenario starts. A template too heavy for the aircraft, or with a store that does not fit it, is not offered. A loadout or template used by another nation than the aircraft's is greyed out.

The order stands until you go back to **Automatic**, and it wins over the choice made for the mission. An aircraft in the air takes it at the rearming after it lands; an aircraft on the ground takes it within a second. Changing the loadout keeps the aircraft on the ground while it is done.

**If the rearming is refused**, the aircraft keeps its weapons and the reason is shown in three places: under the list of the card's **Rearming** line, in the engagement log and in the AI decisions window. The possible reasons:

| Reason shown | What it means | What to do |
|---|---|---|
| the stock of its base lacks: *N × munition (available)* | the base's stock, with the rounds already aboard, does not hold enough of these rounds; each is named with the number wanted and, in brackets, what is available | choose another loadout, or resupply the base (section 11.5); the order is tried again at the next rearming |
| its base has no munition stock | the aircraft is on the ground where no stock is kept | send it home to a base that has one |
| the ammunition depots of its base are out of action | every depot of the base is destroyed or out of action | wait for their repair, or change base |
| this configuration is not used by its nation | the loadout or template is another nation's | choose one of its nation's |

When the order is taken, the card shows "rearmed with *loadout*, as ordered" and the **Weapons** list shows the new rounds.

## 11.5 Resupply between bases

A **resupply** mission carries munitions from one of your bases to another, by transport aircraft. During the simulation, it is also the only screen that displays a base's **munition stock**.

### 11.5.1 The form

Open the **Missions and objectives** window (**F11**, section 9.1), click **+ Mission** and choose the **resupply** type in the **Land** group. With a selection and the **assign the selection to it** box ticked, the type is offered only if it includes aircraft: select your transport aircraft, or untick the box. The creation panel becomes a form:

| Element | Role |
|---|---|
| **From** | list of the departure base |
| **to** | list of the arrival base; the departure base is not included |
| stock table | one line per weapon in stock at the departure base: name, quantity available, and a box in which to enter the quantity to carry (from 0 up to the stock) |
| **Rotations until cancelled** | checkbox: the aircraft goes back for more after each delivery, until you cancel the mission |
| **assign the selection to it (N)** | box common to all missions: assigns the selected units to the new mission |
| **Create the resupply** | creates the mission; greyed out until a quantity has been entered, or if more than four weapons are requested |

A note recalls the rule: “Up to 4 weapons per rotation; assign transport aircraft to it (A400M, C-130, C-17, Il-76).”

The **From** and **to** lists offer your side's bases, and those that the opponent does not occupy alone. Two messages may replace the form or the table:

- “At least two air bases of your side are needed.”: the scenario provides only one, or none;
- “The base of departure holds no munitions.”: the base chosen in **From** has nothing in stock, or nothing left.

:::conseil
To find out a base's stock without carrying anything, choose **resupply**, set this base in **From** and read the table, then switch to another mission type. Nothing is created until you click **Create the resupply**.
:::

### 11.5.2 After creation

The mission joins the window's list like the others (section 9.1). If you did not tick **assign the selection to it**, then assign its transport aircraft to it, by dragging them onto the mission or with the radial menu (section 6.3). Each transport's card then displays the mission on the **Mission** line, and its **Task** line follows loading, flight and delivery.

The **Engagement log** records each stage of the cargo:

| Log line | When |
|---|---|
| “*Aircraft* loads N rounds at *Base*” | loading on the ground, at the departure base |
| “*Aircraft* delivers N rounds to *Base*” | delivery on the ground, at the arrival base |
| “*Aircraft* shot down: N rounds lost” | the aircraft is lost in flight with its cargo |

With **Rotations until cancelled**, these lines repeat at each round trip. To stop, cancel the mission from its details (section 9.1).

The AI also resupplies its own bases; in Ares mode, its decisions are displayed in the AI decisions window (chapter 10). What an aircraft carries, and what happens when a runway closes en route, is described in volume 2, sections 2.2 and 2.6.

## 11.6 Naval support

A ship carrying fuel for others displays the **Fuel cargo** line in its card, in tonnes. To replenish ships alongside it:

1. select the tanker **and** the surface ships to be replenished;
2. open the radial menu on the tanker (section 6.3);
3. choose **Replenish N ship(s) alongside**, where N is the number of other surface ships selected.

A message confirms the order (“N ship(s) will replenish from *Name*”), and each transfer is recorded in the Engagement log: “*Ship* took N t of fuel from *Tanker*”. The entry is greyed out if no other surface ship is selected; it does not appear on a ship without a fuel cargo. How replenishment at sea proceeds is described in volume 2, section 3.6.1.

## 11.7 Land units

There is no resupply order for land units in the interface: they have what they carry at the start of the scenario (volume 2, section 4.5). Follow their fuel and munitions in their card, in the formation view (**Fuel** and **Rounds** columns) and in the To do window, which flags **fuel at threshold**, **out of rounds** and **immobilised**. The screens specific to land units are described in chapter 12.
