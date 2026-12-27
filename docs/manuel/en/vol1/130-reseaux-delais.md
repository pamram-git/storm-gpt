# 13. Networks and order delays

In STORM, your units do not share what they see or the orders you give them by magic: everything goes through their means of communication. A unit linked to its network feeds its detections into your side's tactical picture and receives your orders; an isolated unit keeps what it sees to itself and waits for the link to come back before carrying out what you ask of it.

This chapter shows where the interface gives you this information: the map's **Communication networks** layer, the **Network**, **Order delays**, **Communications** and **Jamming** lines of the unit card, the **Unit reasoning** window, and the realism settings that decide whether all of this comes into play. It does not describe how links work: how a network forms, the range and quality of the means, the calculation of delays and the effects of jamming are explained in volume 2, chapter 8 (8.0 Networks, 8.1 Order delays, 8.2 Electronic warfare). Jamming of satellite navigation is the subject of chapter 14.

| Where to look | What you read there |
|---|---|
| **Communication networks** layer | your side's links, the network root, isolated units, your active jammers |
| Unit card, **Network** line | the unit's state in the network, the quality and delay of its path |
| Unit card, **Order delays** line | the delay level in force in the simulation |
| Unit card, **Communications** line | the unit's means of communication |
| Unit card, **Jamming** line | the state of the unit's jammer and the button to change it |
| **Unit reasoning** window (Shift+F10) | orders waiting to be transmitted |
| Options › **Realism** | the level of calculation for networks and delays |

## 13.1 The Communication networks layer

### 13.1.1 Displaying it

The layer is switched on and off with the **View › Communication networks** menu (a tick indicates that it is visible). Your choice is kept from one session to the next. The drawing is updated about every two seconds, whether time is running or not.

Outside Ares mode, the layer shows only your side's networks. In Ares mode (chapter 10), it also shows the opponent's networks and its active jammers.

![The Communication networks layer: a blue line links an aircraft on patrol to the ship Sachsen; it indicates a data link (tactical picture)](img/nets.webp)

### 13.1.2 Links

Each linked unit is joined by a thin line to the unit through which its path to the network root passes. The network therefore reads like a tree: by following the lines step by step, you can go back from any unit to the root. The lines pass under the unit symbols.

The colour and pattern of the line give the quality of the path:

| Line | Path quality | What this means on screen |
|---|---|---|
| grey, dashed | general position | voice-only link: the legend calls it “Voice-only link” |
| blue, solid | tactical picture | data link |
| green, solid | remote air defence, missile defence or video | higher-quality data link |

Solid lines appear in the legend under the name “Data link”, dashed lines under “Voice-only link”. As with the whole legend, these lines appear only if the layer is switched on and a line of that type is visible on screen (section 5.8). What each quality allows to be shared is explained in volume 2, chapter 8.

### 13.1.3 Circles: root, isolated units, jammers

Three kinds of empty circle are added to the lines:

| Circle | Denotes |
|---|---|
| white circle, thick line, medium size | the network **root**, the unit towards which all paths lead |
| small red circle | an **isolated** unit: it has no path to the root |
| large orange circle | a unit with an active **jammer** |

With the graphite map themes, these colours are softened: light grey for the root, brick for isolated units, ochre for jammers.

:::attention
The map legend describes only the layer's lines. The three circles do not appear in it: remember their meaning from the table above.
:::

### 13.1.4 When nothing is drawn

If the layer is switched on but the map shows no lines, several cases are possible:

- networks are **off** in the options of the current simulation (section 13.4): your side then shares its picture perfectly and there is nothing to draw;
- your side has no means of communication described: the card of its units shows “perfect sharing”;
- all your units are isolated or under radio silence: you then see only red circles.

## 13.2 A unit's state in its card

The unit card (F2, section 6.2) gives a unit's communications in four lines, spread over its tabs: **Network** and **Order delays** under **Situation**, **Communications** under **Platform**, **Jamming** under **Tactic**. They appear only if the unit has means of communication described.

### 13.2.1 The Network line

The **Network** line gives the unit's state, in four possible words:

| Text displayed | Meaning |
|---|---|
| **linked · network root** | the unit is the root of its network |
| **linked · quality · N s · via X** | the unit is linked; the quality of its path (general position, tactical picture, remote air defence, missile defence, video), the delay of this path in seconds, then the name of the next unit on the path to the root |
| **isolated** | no path links the unit to the root |
| **radio silence** | you have imposed radio silence on the unit |
| **perfect sharing** | your side does not use a network: its picture is shared without delay |

For a unit of your side, the line also has a button: **Radio silence** when the unit is transmitting, **Transmit** when it is silent. The action is described in section 6.7; what radio silence changes for detection and picture sharing is explained in volume 2, chapters 5 and 8.

The name that follows “via” tells you which unit your unit is attached to. By comparing it with the map layer, you can spot the units that act as relays for several others: losing them, or sending them too far away, can isolate a whole group.

### 13.2.2 The Order delays line

The **Order delays** line appears only if the simulation applies delays. It then shows the level in force: **simplified** or **realistic**. When delays are set to “none”, the line disappears and your orders are applied as soon as you give them (or as soon as time resumes, if the simulation is paused).

What each level covers, and how an order's delay is calculated, is explained in volume 2, section 8.1.

### 13.2.3 The Communications line

The **Communications** line lists the unit's means of communication: radios, data links, satellite links, buoys. Each means is followed by its role in italics, and by the note “relay” if the unit can retransmit for others.

If you leave the pointer on a means, a tooltip gives its role, its range in kilometres (or “unlimited”), its quality, its delay per relay in seconds, and, where applicable, “jam-resistant” and “relay”. Clicking the name of the means opens its sheet in the database search (Ctrl+I).

Links specific to weapons (guidance of a missile after launch) do not appear in this list.

### 13.2.4 The Jamming line

A unit carrying a communications jammer has a **Jamming** line. For a unit of your side, this line is a button that shows the jammer's state and toggles it when clicked: “off — switch on” or “on — switch off” (section 6.7). A unit carrying several kinds of jammers has a general button (“all off — switch all on” or “on — switch all off”), then one line and one button per kind. For an opposing unit seen in Ares mode, the line shows only “on” or “off”.

A jammer that is switched on makes the large orange circle of the Networks layer appear around the unit. What it disrupts, at what distance and at what cost to your own links is explained in volume 2, section 8.2.

## 13.3 Orders waiting to be transmitted

### 13.3.1 What you see

When order delays are active, an order does not leave instantly: it takes the time of its path to reach the unit, and an isolated unit receives it only when the link comes back. You do not lose the order: it is kept and transmitted as soon as possible.

The interface tells you this in three ways:

- **In the Unit reasoning window** (Shift+F10, section 9.6): at the top of the list, a warning line “N order(s) waiting: unit out of reach of its network, sent as soon as the link is back.” This is the most reliable place to find out whether a unit has received what you asked of it.
- **On the map**: the unit carries on with what it was doing until the order arrives. An isolated unit is surrounded by the small red circle if the Networks layer is switched on.
- **In the card**: the emission buttons (section 6.7) remain marked as pending, underlined, until the unit has taken the requested state. A note “order sent: applied when time resumes if the simulation is paused” is displayed under the emissions line during this time.

:::conseil
Before giving an important order to a distant unit, look at its **Network** line: if it is “isolated” or if the displayed delay is long, the order will leave late. Then open the **Unit reasoning** window to check that it has been received.
:::

### 13.3.2 Radio silence and orders

A unit under radio silence no longer transmits on its links: its **Network** line displays “radio silence”. The **Transmit** button on the same line lifts the silence. What radio silence changes for picture sharing and the reception of orders is explained in volume 2, chapter 8.

## 13.4 Realism settings

Two settings in the Options window, **Realism (next simulation)** section, decide everything above (section 17.2):

| Setting | Choices | Effect on the interface |
|---|---|---|
| **Command networks** | full, simplified, off | off: the Networks layer stays empty, the **Network** line of the cards displays “perfect sharing”, orders have no delay |
| **Order delays** | as in the scenario, none, simplified, realistic | none: the **Order delays** line disappears from the cards and no order waits |

These settings are fixed when the simulation starts and saved with it: changing them during a simulation applies only to the next one. To find out which ones apply to the open simulation, read the line “Running simulation: networks…, delays…, reflexes…” at the bottom of the Realism section of the options; the briefing repeats it under the realism heading.

The **Options › Realism (delays, networks, reflexes)…** menu opens the options window, whose first section is Realism.

:::conseil
If you are new to STORM, set networks to “off” while you become familiar with the interface: your orders will be applied without delay and you will not have to watch the links. Then go back to full networks, which is the default setting.
:::

## 13.5 Drone satellite links

Some drones are controlled through a satellite link. Their card then has a **Satellite link** line, which displays “cut (out of coverage or jammed)” when the link is lost. The engagement log (chapter 8) records the stages:

- “satellite link cut”;
- “satellite link cut for 2 min, returning”;
- “satellite link back”;
- “link back, but cut twice: mission given up, returning”.

These links depend on space functions: chapter 14 shows where to see them on the map (**Jamming (GNSS and satellites)** layer) and volume 2, chapter 7, explains how they work.

## 13.6 Summary

| You want to know… | Look at |
|---|---|
| whether a unit receives your orders | its **Network** line (card), then the **Unit reasoning** window |
| which way a unit's link goes | the name after “via” in the **Network** line, or the lines of the **Communication networks** layer |
| which units are cut off from the rest | the small red circles of the layer |
| whether your jammers are on | the large orange circles of the layer, or the **Jamming** line of the card |
| whether the simulation applies delays | the **Order delays** line of the card, or the “Running simulation” sentence in the options |
