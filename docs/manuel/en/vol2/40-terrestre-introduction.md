# Land combat

## 4.0 Overview

This chapter describes what STORM's land units do: how they drive on roads and cross-country, how they cross water and bridges, how a formation moves in column or in line, how a crew sees, chooses its target, fires and takes hits, how artillery fires and what the round does on arrival, what remains of logistics on the ground, what the opposing AI does with its land forces, and how units are carried and infantry walks.

The rules described here apply **in the same way to both sides**. An AI tank drives, sees, fires and burns its fuel according to the same laws as yours; the AI has neither better vision, nor better armour, nor extra ammunition (see 4.6).

### 4.0.1 What is simulated

| Domain | What STORM computes | Sub-chapter |
|---|---|---|
| Movement | Vehicle road speed reduced by the road class, or cross-country by land cover and slope; tracked and wheeled vehicles distinguished; fuel consumption according to engine load | 4.1 |
| Routes | Real road network of the theatre, fastest route, bridges and bridge load limits, fords, bypassing of obstacles | 4.1 |
| Formations | Order given to a whole formation: column on roads or line cross-country, speed of the slowest, order delay according to echelon | 4.2 |
| Land missions | Attack, defence, delay, reconnaissance | 4.2 |
| Direct fire | Physical hit probability (dispersion, ranging, aim correction, stabilisation), silhouette presented, hull-down position, anti-tank guided missiles | 4.3 |
| Protection | Armour by face and by projectile type, obliquity, explosive reactive armour, active protection, smoke, behind-armour effects | 4.3 |
| Indirect fire | Ballistic trajectory, dispersion according to range, fire mission and damage assessment, blast and fragmentation effects on armoured and light vehicles | 4.4 |
| Logistics | Fuel and ammunition carried, reloading of launchers | 4.5 |
| AI | Garrisons, delay, main effort and reserve, force ratio before attacking, artillery support, preparation and counter-battery fire, decision log | 4.6 |
| Transport and infantry | Units carried by a vehicle, an aircraft or a ship: capacity, boarding, disembarking, airdrop, loss of the carrier; infantry walking on foot; set-down by the AI | 4.7 |

### 4.0.2 Quantities and their origin

All physical quantities are computed in International System units (metres, seconds, kilograms); the interface converts them for display according to your options. In this manual, the SI value is given first, with the conversion in brackets where it helps. Armour thicknesses are expressed in **millimetres of rolled homogeneous armour equivalent** (RHA), the unit in which manufacturers and the specialist literature publish protection and penetration figures.

Three origins are distinguished for the values quoted:

- **database value**: a published value specific to an equipment item (road speed, combat mass, armour of a face, penetration of a round, range of a gun, type of rangefinder…);
- **STORM assumption**: a common rule chosen for the simulation, for lack of a published figure (for example, the share of road speed kept in a forest);
- **estimate**: a value computed by a model from published data (for example, the radius within which a 155 mm shell puts a truck out of action, drawn from a blast and fragmentation model).

### 4.0.3 How to read the cards

Each behaviour is described by a standardised card:

:::fiche Example card
**Trigger**: the condition that makes the unit act.
**What the unit does**: the sequence of actions, in order.
**Values**: the thresholds, distances and durations used.
**Setting**: where you enable or set it (window, panel, scenario key) — or “automatic”.
**AI**: whether the AI uses it, and how.
**Log**: the line displayed, as you read it; the items in braces `{…}` are replaced by the current values.
**Limits**: what is not modelled or may fail.
:::

The log lines quoted come from three places:

- the **Engagement log** (direct fire and its result, shell bursts, losses);
- the **AI decisions** window, readable in **Ares mode** (View menu) during the simulation, then in the **debriefing**;
- the **unit card** (current task, route, armour, direct fire) and the **Unit reasoning** window.

### 4.0.4 The time step of land units

Land vehicles are moved **once per simulated second**, like ships. Automatic direct fire is examined at the same rate; projectiles in flight, however, are tracked ten times per second and arrive to the nearest tenth of a second. An attack order is re-examined every five seconds.

### 4.0.5 Orders and delays

Orders to land units pass through your side's command network, with the delays set in **Options › Realism › Order delays** (“none”, “simplified”, “realistic”, or “as in the scenario”). A unit out of reach of its network receives the order only when the link is restored (“{0} order(s) waiting: unit out of reach of its network, sent as soon as the link is back.”).

With **realistic** delays, the time the echelon takes to execute is added to the transmission time:

| Recipient | Execution delay |
|---|---|
| Single vehicle | 1 min |
| Formation of 1 to 5 vehicles (platoon) | 2 min |
| Formation of 6 to 20 vehicles (company) | 5 min |
| Formation of more than 20 vehicles (battalion) | 15 min |

Defining a land mission, on the other hand, is staff work: the mission exists at once, only the assignment of units is subject to the delay.

:::conseil
A battalion takes a quarter of an hour to get moving with realistic delays. Give your formation orders early, and keep vehicle-by-vehicle orders for urgent reactions: a single tank obeys in one minute.
:::

### 4.0.6 What is not simulated

:::fiche General limits of the land domain
**Trigger**: not applicable.
**What the unit does**: not applicable.
**Values**: not applicable.
**Setting**: not applicable.
**AI**: the same limits apply to the AI.
**Log**: none.
**Limits**:
- the unit of simulation is the **vehicle** (or the weapon system); infantry is a **team** or a **section**, never the single soldier. It can be carried and walks on foot (4.7), but has no cover or vulnerability of its own;
- no morale, fatigue, suppression by fire or cohesion of land units: a vehicle that is not hit fights to the end;
- no engineers: no land minefields, obstacles, demolitions, assault-bridge crossings or protective works;
- no weather effect on mobility: rain, fallen snow or thaw do not change cross-country speed (only the “snow and ice” land-cover class counts);
- no resupply of land units and no repair on the ground (4.5);
- no breakdowns or accidental losses.
:::
