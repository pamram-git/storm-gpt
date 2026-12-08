# 2. The situation picture

## 2.1 Principle

The **situation picture** is what the commander believes. It is not a copy of the world: it is built solely from its side's view (chapter 1, 1.3), and it combines three kinds of knowledge:

- what its side sees **now**: its own units and the confirmed contacts of its tactical picture;
- what it **remembers**: the contacts its picture has lost, kept where they were seen, with the distance they may have travelled since;
- what it has been **told**: the scenario's initial intelligence and the products of its satellites.

From these lists, the picture calculates on demand four “layers” used for decisions:

| Layer | Question it answers | Where it is used |
|---|---|---|
| **Threat** | How many known or assumed enemy weapons reach this point, against a given environment? | suppression of defences before a strike, placement of tankers |
| **Forces** | What combat power, friendly and enemy, is in this zone? | choice of main effort, detection of a surprise, decision to attack |
| **Value** | What is each objective of the phase worth? | choice of main effort |
| **Coverage** | Is this point under the side's sensors? | calculated, with no effect on current decisions (2.9) |

The commander rebuilds its picture at each reflection, and so every second. Only the **memory** (memories and intelligence) is kept from one reflection to the next; it is saved with the simulation.

## 2.2 Its side's picture

The commander reads the **confirmed contacts** of its side's tactical picture, the same one your map shows when you play that side (volume 2, 5.4). For each contact, it retains:

- the estimated position and its **error** (radius of uncertainty);
- the **environment**: that of the classification if it is classified, otherwise that reported by the sensors (air, surface, subsurface, land);
- the **type**, only if the contact is **identified**.

A contact whose position is not resolved (a bearing alone, from a passive detector or a sonar) does not enter the picture: without a position, the commander does not know what to do with it.

Its own units are known in full: position, environment, weapons and their range, mission, current task. A unit is said to be **busy** for planning purposes when it is in a mission, on the ground being turned around, or en route to its base.

:::fiche Reaction delay
**Trigger**: a confirmed contact appears in the side's picture after the taking of command.
**What the AI does**: it notes the instant from which the contact will enter its situation: now plus a delay drawn between half and one and a half times the average for its difficulty. Before that instant, the contact is in the side's picture, but the commander takes no account of it: it does not count in the forces and triggers neither strike nor surprise. Contacts present at the taking of command, initial intelligence and satellite products are not subject to this delay.
**Values**:

| Difficulty | Mean delay | Range drawn |
|---|---|---|
| Recruit | 90 s | 45 to 135 s |
| Veteran | 30 s | 15 to 45 s |
| Expert | 5 s | 2.5 to 7.5 s |

(STORM assumptions; the draw is reproducible, specific to each side and each contact.)
**Setting**: AI difficulty in the scenario.
**AI**: this is the AI's behaviour.
**Log**: once per operational cycle, if there are any: “{0} new contact(s) taken into the situation (mean reaction delay {1} s, {2} level).”
**Limits**: the delay is attached to the contact number. An enemy lost by the picture then redetected under a new number is subject to the delay again.
:::

## 2.3 Memories

When the side's picture loses a contact, the commander does not forget it: it keeps its last position, its environment, its type if it was identified, the error it had and the time at which it was last seen. This is a **memory**. It is distinct from the contact in the picture, which for its part drifts and then disappears after 30 min (volume 2, 5.4.6): the commander's memory can last much longer.

:::fiche Memories of lost enemies
**Trigger**: a contact in the picture is no longer in the side's picture.
**What the AI does**: it keeps the enemy at its last known position. Its **uncertainty** grows with time: the error it had, plus the distance the fastest enemy of its environment could have travelled since it was seen. When the contact returns to the picture under the same number, the memory is replaced by the contact. The memory is erased after a delay that depends on the environment.
**Values**:

| Environment | Speed assumed for uncertainty | Erased after |
|---|---|---|
| Air | 250 m/s (900 km/h) | 30 min |
| Surface | 10 m/s (about 19 knots) | 6 h |
| Subsurface | 6 m/s (about 12 knots) | 6 h |
| Land | 8 m/s (about 29 km/h) | 6 h |
| Other | 10 m/s | 6 h |

A recruit, moreover, does not use memories older than **30 min**, whatever the environment; a veteran and an expert use them for as long as they exist. (STORM assumptions.)
**Setting**: difficulty.
**AI**: this is the AI's behaviour.
**Log**: none.
**Limits**: uncertainty grows as a circle, taking no account of roads, terrain or coastlines. The position retained remains the last position seen: the commander does not extend the enemy's track. An enemy lost then redetected under a **new contact number** counts once: the new contact replaces the nearest memory of the same domain (and type, when both are identified) it may have reached since, within 20 km at most.
:::

Example: an enemy ship lost an hour ago, seen at the time with a 2 km error, is now a disc of radius 2 + 36 = 38 km around its last position. An aircraft lost 10 min ago is a disc of 150 km; after 30 min, it is forgotten.

Uncertainty is not used in the same way everywhere:

| Use | How uncertainty counts |
|---|---|
| Threat (2.6) | the range of the enemy's weapons is increased by its uncertainty, capped at 50 km |
| Forces in a zone (2.7) | the enemy counts if it is in the zone enlarged by its uncertainty, capped at 20 km |
| Targets of a strike | only the last position counts: a memory located in a sector's zone is enough to justify a strike |

:::conseil
Breaking contact does not make your forces disappear from the adversary's picture: they remain there, increasingly blurred, for six hours (thirty minutes for your aircraft). A naval group that slips away continues to “threaten” the sector where it was seen, and may draw a strike there that will find nothing. Conversely, a recruit forgets what it has seen within thirty minutes: against it, disappearing is very effective. It keeps the scenario's initial intelligence, however, as the other levels do.
:::

## 2.4 Initial intelligence

The scenario can provide the commander with **estimated enemy groups**: a centre, an environment, a number of units and an uncertainty. This is the adversary's briefing.

:::fiche Initial intelligence
**Trigger**: start of the simulation, if the scenario provides it.
**What the AI does**: each unit of a group becomes an enemy in the picture, placed at the centre of the group, seen at the start of the simulation, with the group's uncertainty, without a type. These enemies are taken into account immediately, without a reaction delay. When the side's picture confirms a contact of the same environment within the group's uncertainty plus 5 km, that contact **replaces** one of the group's estimates (one per contact). Estimates not replaced age like memories.
**Values**: default uncertainty 10 km, one unit per group by default; replacement margin 5 km; erasure after 30 min for an air group, 6 h for the others; a recruit stops using them after 30 min (STORM assumptions).
**Setting**: scenario (intelligence groups of the AI's side: position, environment, number, uncertainty).
**AI**: this is the AI's behaviour.
**Log**: none.
**Limits**: the uncertainty of an intelligence group does not grow with time (there is no last position seen to extrapolate); a false estimate remains believed until it is erased.
:::

Example: a “surface, 2 units, 20 km” group offshore counts for a power of 7 in the forces of the zone (2 × 3.5, see 2.7) and for two ships assumed to carry anti-ship weapons with a 150 km range (2.6). On its own it can make a defensive sector the main effort, or cause an attack to be deferred.

The side's **planned objectives** (fixed installations located before the start, volume 2, 5.4.7) form part of the tactical picture: the AI knows them as identified contacts, exactly as you would know yours.

## 2.5 Space products

When space is active and its side has imaging satellites, the commander:

- **requests** imaging: first of its objectives, at the start of the simulation, then, every minute, of the enemies it has had no news of for nearly six hours (just before its memory erases them), with at most four requests pending at a time (volume 2, 7.6.3);
- **reads** each product delivered to its side: each object seen becomes an enemy in its picture, with the position, the error, the environment and, if identified, the type given by the product. These enemies enter without a reaction delay and are treated as intelligence: a contact in the picture that confirms them replaces them (volume 2, 7.6.4).

Products obey the same constraints as yours: passes, clouds, quotas, delivery delays. A product delivered late describes a situation that is already old; the commander dates it from its **delivery**, so that the uncertainty it attributes to these enemies does not count the time elapsed between imaging and delivery.

The **early warnings** of ballistic missile launches received by its side do not go through the picture: they directly trigger a counter-battery response (chapter 3, 3.4.2).

## 2.6 Threat by domain

:::fiche Threat layer
**Trigger**: when a decision requires it.
**What the AI does**: for a point and a target environment (aircraft, ships, ground, submarines), it counts the enemies, seen or remembered, whose longest weapon against that environment reaches the point, adding their uncertainty to that range (at most 50 km). The range used is that of the **type** if the enemy is identified (the longest weapon carried by a unit of that type, public knowledge of equipment), otherwise a range **assumed** according to its environment.
**Values**: assumed ranges of an unidentified enemy (STORM assumptions):

| Unidentified enemy | against aircraft | against ships | against ground | against submarines |
|---|---|---|---|---|
| Air | 80 km | 50 km | 30 km | — |
| Surface | 40 km | 150 km | — | 10 km |
| Subsurface | — | 40 km | — | 20 km |
| Land | 8 km | — | 3 km | — |

**Setting**: none.
**AI**: this is the AI's behaviour.
**Log**: none of its own; the threat appears in the decisions it triggers (suppression of defences, pulling back a racetrack).
**Limits**: the layer counts weapons, not munitions: an empty launcher weighs as much as a full one. It takes account of neither terrain nor the radar horizon.
:::

Two consequences are worth remembering:

- **Identification changes the threat.** A ship that is only detected is assumed to carry anti-ship missiles with a 150 km range; identified as a patrol boat without missiles, it no longer threatens anything. Conversely, a ship identified as carrying long-range missiles threatens well beyond 150 km.
- **“Air defence” means “a surface-to-air or naval weapon that reaches an aircraft”.** When the doctrine requires defences to be suppressed before a strike, the commander counts the enemies that are not aircraft and whose weapons (identified, or assumed for their domain: 8 km for a land unit, 40 km for a ship) reach an aircraft at 5 km at least and as far as the centre of the sector. The memory of a fighter no longer triggers a suppression.

## 2.7 Estimated forces

:::fiche Forces layer
**Trigger**: when a decision requires it.
**What the AI does**: for a zone, it adds up the **power** of its units located there, and that of the enemies seen or remembered located there, the zone being enlarged, for each enemy, by its uncertainty (at most 20 km).
**Values**: power of a unit, friendly or enemy (STORM assumptions):

| Environment | Power | Bonus |
|---|---|---|
| Air | 1 | — |
| Surface | 3 | +0.5 if it carries an anti-aircraft weapon of more than 20 km |
| Subsurface | 2 | likewise |
| Land | 0.5 | likewise |
| Other | 0.2 | likewise |

For an unidentified enemy, the bonus is read from the assumed range (2.6): an unidentified ship is worth 3.5, an unidentified land unit 0.5.
**Setting**: none.
**AI**: this is the AI's behaviour.
**Log**: estimated forces are quoted in theatre decisions (“estimated forces {2} friendly against {3} enemy”) and in deferred attacks (“estimated force ratio {1} against {2} required”).
**Limits**: power depends neither on the unit's state, nor on its munitions, nor on its precise type within an environment: on land, a tank and a lorry weigh the same; at sea, a corvette and a cruiser likewise. A friendly aircraft on the ground no longer has a combat environment and weighs only 0.2 (“other”).
:::

To score a sector, the commander measures the forces in the objective's zone **enlarged by 20 km**, so as to include whatever threatens it at close range.

## 2.8 The value of objectives

The side's objectives for the **current phase** become **sectors**. Each keeps the value the scenario gives it; its type determines whether it is offensive or defensive, and which environments it concerns:

| Objective | Sector | Environments concerned | Zone |
|---|---|---|---|
| Hold | defensive | land | that of the objective |
| Take | offensive | land | that of the objective |
| Deny | defensive | those of the objective | that of the objective |
| Destroy | offensive | surface at sea, land ashore (both when the side's map does not tell) | that of the objective |
| Protect | defensive | the domains of the protected units | 20 km around the centre of the protected units still alive; the sector disappears with the last one |
| Endure | no sector | — | — |

The environments concerned determine the possible missions: a land sector receives formations and a reconnaissance, a defensive maritime sector naval patrols and a minefield, an offensive surface sector strikes and offensive minelaying (chapter 3).

The **order** of objectives in the scenario matters: a recruit compares only the first two sectors of the phase, a veteran the first four, an expert all of them (chapter 4).

## 2.9 Sensor coverage

The picture also knows which points are under the side's sensors, based on a nominal radius per unit: 150 km around an aircraft in flight (none for an aircraft on the ground), 40 km around a ship, 20 km around a submarine, 5 km around a land unit.

This layer decides the **reconnaissance**: a land sector that is neither the main nor the secondary effort has a reconnaissance aircraft only when it is not covered (a flight under way goes on to its end). The commander does not actively search for a lost enemy, apart from imaging requests to satellites.

## 2.10 How it maintains it

At each reflection, in this order:

| Step | What the commander does |
|---|---|
| 1. Memory update | The confirmed and located contacts of the picture replace their memories; a contact that confirms an intelligence estimate replaces it; memories too old for their environment are erased. |
| 2. Reaction delays | Each new contact receives the instant at which it will enter the situation. |
| 3. Difficulty filter | The following are set aside for this reflection: memories older than the difficulty's memory, contacts whose reaction delay has not elapsed. |
| 4. Building the picture | Friendly units (with power, ranges, occupation), enemies (with actual or assumed range, power), coverage. |
| 5. Decisions | Naval tasks, theatre plan, missions, jammers, artillery, space, geopolitics (chapter 3). |
| 6. Space products | Products delivered since the last reading are added to the memory, for the next reflection. |

Filtered memory is not lost: a memory set aside by difficulty remains in memory, and it is still used, for example, to decide on an imaging request.

:::attention
The situation picture is a belief, not the truth. It may contain enemies that no longer exist (destroyed without the side knowing, long since departed), count some twice, or ignore some that are very close. All the decisions in the following chapters inherit from it: the AI is wrong exactly to the extent that its intelligence is false.
:::
