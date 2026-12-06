# Networks, order delays and electronic warfare

## 8.0 Command networks

This chapter describes how information flows within your side: how your units are linked to one another (8.0), how long your orders take to reach them (8.1), how the opponent can jam your radars and links (8.2), and what happens when satellite navigation is jammed or spoofed (8.3).

All of this is **optional**: a scenario whose sides have no means of communication, or a simulation started with “Command networks: off”, shares the tactical picture perfectly and transmits orders without delay. The rules that follow apply as soon as a side has at least one means of communication.

### 8.0.1 Principles

**The side's network.** Every 5 seconds, STORM recomputes for each side the **graph of its links**: two units are linked when they have a means of the same family and the link holds (range, horizon, relief, jamming). The **side's network** is the largest group of units linked to one another. It has a **root**: the side's command post as long as it is alive and transmitting, otherwise the best-equipped member.

**What goes through the network.** Two things:
- your units' **detections**, which reach the side's picture only with the delay of the path to the root (8.0.8);
- your **orders**, when order delays are enabled, with the delay of the path from the root to the unit (8.1).

**The same rule for the AI.** The AI's units are linked by the same laws; its orders travel through its network with the same delays.

### 8.0.2 Means of communication

Each platform carries the means the database assigns to it. The engine sorts them by family; only means of the same family talk to each other.

| Family | Examples | Range | Link mode |
|---|---|---|---|
| Voice radio | VHF and UHF sets of ships, aircraft and vehicles | database value | line of sight (horizon, relief) |
| Ground-wave combat radio | low-VHF sets of land units whose published range exceeds the horizon | database value | range only, without horizon or relief, when both ends have one |
| HF radio | HF sets beyond the horizon | unlimited | through a central node of the side |
| Tactical data link | one family per link type (Link 16 with Link 16, etc.) | database value | line of sight |
| Military satellite terminal | | unlimited | through a central node, under coverage of a satellite of the side (8.0.4) |
| Commercial satellite terminal (Starlink) | | unlimited | through a central node (8.0.4) |
| Drone operator link | drones without means of their own | 300 km | line of sight to any unit of the side equipped with a network means |
| FPV drone control radio | | 10 km | line of sight to the operator; 1 W, unencrypted |
| Drone optical fibre | | length of the fibre (database value, otherwise 10 km) | without line of sight, jamming or interception |
| Drone operator satellite link | satellite-steered drones (Starlink or military satellite) | unlimited | through the side's ground station |

Each means also carries a **quality** and a **latency** (database values):

| Quality | What gets through | Card label |
|---|---|---|
| 1 | a general position (voice report) | “general position” |
| 2 | a tactical picture | “tactical picture” |
| 3 | remote air defence (cooperative fire control) | “remote air defence” |
| 4 | missile defence | “missile defence” |
| 5 | video | “video” |

| Latency | Delay per hop |
|---|---|
| slow | 300 s |
| normal (voice report), or not given | 60 s |
| fast (Link 11-type cycle) | 12 s |
| near-instantaneous (Link 16, cooperative fire control, drone links) | 4 s |
| missile defence | 1 s |

### 8.0.3 The link between two units

:::fiche Line-of-sight link
**Trigger**: at each network recomputation (every 5 s), for each pair of units of a side that have a means of the same family.
**What the unit does**: the link holds if all three conditions are met: distance less than the **shorter** of the two ranges; the two units are within each other's **radio horizon**; between two ground units, **relief** and cover (woods beyond 100 m, buildings) do not cut the line of sight. The link takes the **lowest quality** and the **longest latency** of the two ends; of several common families, the best is kept.
**Values**: horizon 4,120 × (√h₁ + √h₂) m; antenna height: 3 m for a ground unit, the altitude for an aircraft (at least 10 m), 15 m above the water for a ship.
**Setting**: through the placement of your units and relays. An aircraft at altitude (airborne early warning, tanker, drone) links units separated by relief.
**AI**: identical.
**Log**: none; “Communication networks” map layer (“Data link”, “Voice-only link”).
**Limits**: no gradual attenuation with distance (the link holds or does not); relief is tested only between two ground units; no network saturation and no maximum number of participants.
:::

| Configuration | Radio horizon |
|---|---|
| Two vehicles | ≈ 14 km (on flat ground; relief often decides first) |
| Two ships | ≈ 32 km |
| Vehicle and aircraft at 3,000 m | ≈ 233 km |
| Ship and aircraft at 9,000 m | ≈ 407 km |

**Surface-to-air batteries.** The radars, launchers and command post of a given battery are always linked to one another within 40 km (cable or fire-control radio), with the “remote air defence” quality and a delay of 4 s.

**Drone links.** A drone without means of its own talks to its operator, whose ground terminal is deemed to be with friendly forces: it is linked to any unit of its side carrying a network means, in line of sight and within 300 km (“tactical picture” quality, 4 s). The radio of an FPV drone and its optical fibre likewise link it to its operator, never to another drone.

### 8.0.4 Beyond the horizon: HF, satellites and submarines

**HF and satellites.** HF sets and satellite terminals do not link units in pairs: each unit carrying one is linked to a **central node** of its family, without distance limit. The delay of a hop is split on either side of the node. An HF unit at the other end of the theatre is therefore in the network, at the cost of a delay of 60 s per hop for a set with normal latency.

| Means | Condition |
|---|---|
| HF set | always, except under jamming (8.2) |
| Military satellite terminal | space domain enabled: a communications satellite of the side (or of an ally) more than 10° above the horizon, not neutralised by a jammer, and no satellite link jammer nearby (8.2.4). Space domain disabled, or no communications satellite in the scenario: always |
| Starlink terminal | always; with the scenario's Starlink option, only the blue side's terminals work, and they become jammable |
| Drone satellite link | as the corresponding terminal; linked to the side's ground station (the first land unit equipped with a network means) |

Satellite coverage is computed every minute on a grid of 2° cells around the theatre. The unit card shows “Satellite link: up” or “cut (out of coverage or jammed)”.

**Submarines.** A submarine communicates only on the surface or at less than 20 m depth (antenna mast). Deeper, it is out of the network: see 3.4.6 for held orders and the radio schedule.

### 8.0.5 Root, paths and quality

Once the graph is built:

1. the **largest group** of linked units is the side's network (for equal size, the one containing the lowest identifier);
2. its **root** is the side's command post (designated by the scenario) if it is alive and not in radio silence; otherwise the member carrying the means of best quality, then a relay, then the lowest identifier;
3. each member receives the **best quality** of a path to the root (the quality of a path is that of its worst hop), then, at that quality, the **shortest delay** (sum of the hop delays).

**The other groups.** A group of at least two units outside the main network (a company on its voice net, a flight of aircraft on its data link) is not lost: its reports go up through the higher echelons, with an extra hop of **30 s**. A unit on its own, with no link to anyone, is **isolated**.

**A command post without means of its own** (a command bunker, for example) is deemed to carry all the means of its side and relays for all.

**Unit out of service.** An installation put out of action (a command post hit) leaves the network until it is repaired.

The unit card shows the “Network” line:

| Display | Meaning |
|---|---|
| “linked · network root” | the unit is the root |
| “linked · {quality} · {delay} s” and “via {unit}” | quality and delay of the path, and the next unit towards the root |
| “isolated” | outside any network: its detections do not go up, its orders wait |
| “radio silence” | see 8.0.6 |
| “perfect sharing” | networks off, or side without means |

The “Communications” section of the card details the means: range (“unlimited” for HF and satellites), delay (“{n} s per relay”), “jam-resistant”, “relay”.

### 8.0.6 Radio silence

A unit in **radio silence** (“Radio silence” button on the card, “Transmit” to lift it):

- **receives**: it keeps its place in the network, receives orders and can fire at contacts passed to it;
- **does not transmit**: its detections stay in its local memory (30 s) and do not reach the side's picture;
- **does not relay**: units that went through it must find another path, or become isolated;
- **is not heard** by sensors able to intercept communications (5.2.2).

A root in radio silence gives up its place: the command post is the root only if it transmits.

:::conseil
**Whoever relays is exposed.** Any unit that transmits a detection or relays for another is audible for 10 s to enemy intercept. Put in radio silence the units that must stay hidden (ambush, forward reconnaissance) and whose detections can wait, but first check on the “Communication networks” layer that they are not relaying for anyone.
:::

### 8.0.7 Realism settings

The “Command networks” setting (Options › Realism, fixed when the simulation starts and saved with it) has three values:

| Value | Effect |
|---|---|
| **full** (default) | all the rules of this chapter: relief between ground units, interception of communications, recomputation every 5 s |
| **simplified** | range and horizon only (no relief), no interception of communications, recomputation every 30 s; weapon links and cooperative fire control kept |
| **off** | picture perfectly shared within each side, orders without delay, as if no side had any means |

The text in the window sums it up: “Full: relief between ground units, interception of communications. Simplified: range and horizon only, recomputed every 30 s. Off: perfectly shared picture, orders without delay.”

The “Order delays” setting is described in 8.1.

### 8.0.8 Sharing the picture

**Passing a detection up.** A detection made by a network member reaches the side's picture after the **delay of its path** to the root (immediately if it is less than 1 s). Meanwhile, the object may have moved: the measurement error is widened by half the distance it may have covered.

| Domain of the object | Speed used to widen the error |
|---|---|
| Air | 250 m/s |
| Land | 10 m/s |
| Surface and subsurface | 8 m/s |

Example: a fighter seen by a ship linked to the root by a 60 s path arrives in the picture with 7.5 km of additional error. A 4 s data link adds only 500 m.

**Voice report.** A path of “general position” quality transmits only an approximate position: the error of a position is raised to **at least 1 km**, and that of a bearing is doubled.

**Units outside the network.** A unit that is isolated, in radio silence or without any means of communication in a side that has some transmits nothing: its detections serve only itself, for 30 s.

**Firing at a passed contact.** A linked unit fires on its own:
- at what it has seen itself in the last 30 seconds;
- at a contact in the picture if it is linked by a path of at least “tactical picture” quality;
- with a missile requiring a fire-control channel, at a distant contact only through a path of “remote air defence” quality, otherwise at a target held by its own battery.

An attack order carries the contact with it: it overrides these conditions.

**Weapon link.** A missile fitted with a guidance data link is updated in flight only as long as its launcher is alive and keeps it within range and below its horizon; a missile known to have none flies towards the point aimed at launch and searches for its target there.

:::fiche Passing detections up
**Trigger**: each detection by a unit of a linked side.
**What the unit does**: it transmits its detection along its path to the root (and becomes audible for 10 s), unless it is isolated or in radio silence; it keeps it for 30 s in local memory in all cases.
**Values**: path delay; error widening according to the table; 1 km minimum by voice (game values).
**Setting**: “Command networks”; radio silence.
**AI**: identical.
**Log**: none.
**Limits**: you see the side's full picture, including what an isolated unit does not receive; a unit without any means of communication in a linked side receives its orders without delay and passes on its detections without delay, as outside the networks (lot M30a); no link saturation and no message priorities.
:::

### 8.0.9 Jamming and cyber operations

Communications jamming degrades or cuts links (8.2.3). A cyber operation of the “network cut” type prevents one family of means of the targeted side from transmitting for its duration; a “command jamming” operation adds 5 minutes to its orders (8.1).

### 8.0.10 Limits

- No fine ionospheric propagation: HF links the whole theatre unconditionally.
- No saturation or data rate: a network transmits everything, whatever the number of participants.
- No very low frequency transmission to deep submarines, no communication buoy.
- Groups outside the main network are linked by a flat 30 s hop, without any real means.
- The link holds or does not: no gradual degradation with distance, only under jamming.
