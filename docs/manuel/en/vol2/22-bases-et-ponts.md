## 2.2 Air bases and flight decks

### 2.2.1 The home base

Each aircraft has a **home base**: an air base set by the scenario, or the deck of a ship. That is where it goes home at its bingo, where it refuels and rearms. Everything that serves a base (runways, fuel tanks, shelters, hangars, ammunition depots, stock) is counted within a radius of **3 km** around its reference point.

:::fiche Turnaround
**Trigger**: an aircraft lands at its base.
**What the unit does**: it stays on the ground for the duration of its turnaround (refuelling, rearming, checks), then takes off again with full tanks to resume its patrol, its transit or its mission. An aircraft of a land base with nothing to fly (no mission, no patrol, no transit) stays on the ground.
**Values**:

| Quantity | Value |
|---|---|
| Turnaround time | 45 min (STORM assumption) |
| Take-off | the aircraft appears 300 m above its base, at its loiter speed, tanks full |
| Aircraft on the ground assigned to a mission | ready within 10 min at most (alert) |

**Setting**: automatic. Assigning an aircraft on the ground to a mission shortens its wait to 10 min at most. Orders **Stay on the ground** and **Take off** of an aircraft's radial menu (volume 1, 6.3).
**AI**: identical; the AI holds on the ground for 2 h the aircraft it is not using rather than letting them take off.
**Log**: task “on the ground · take-off in {0} min”; Unit reasoning: “On the ground, refuelling: off again in {0} min.”
**Limits**: the time is the same for all types, from fighter to tanker.
:::

:::attention
An aircraft of a land base with no mission, no patrol and no transit stays on the ground after its turnaround. To make it fly without a mission, give it the **Take off** order: it leaves after its turnaround, if a runway of the base is in action, then circles over its base. A “Go to” order given to an aircraft on the ground becomes its transit, flown after its turnaround. The **Stay on the ground** order takes the aircraft out of its mission, drops its patrol or transit and sends it home if it is flying. Carrier aircraft follow the deck rules (2.2.5).
:::

### 2.2.2 Runways, fuel tanks and diversion

The facilities of a base can be put **out of action** by hits (a share of their damage points lost); they come back into service after a repair time specific to their type, and are destroyed only when all their points are lost.

:::fiche Runways out of action
**Trigger**: all the runways of a base (within 3 km) are out of action or destroyed.
**What the unit does**: no aircraft takes off from this base. An aircraft returning to it diverts to the nearest serviceable runway of its side, which becomes its new base. If there is none, it loiters over its base (within 20 km) until it reopens… or until it runs out of fuel. A transport aircraft of a resupply mission that diverted waits on the ground, cargo aboard, until the runway of its destination is back in action, then flies there and takes up its mission again; loaded at its departure base, it does not take off while its destination is closed (registry 55.6).
**Values**: base radius 3 km; holding zone 20 km.
**Setting**: automatic.
**AI**: identical.
**Log**: Engagement log “{0} out of action (back in {1})”, then “{0} back in action”.
**Limits**: a runway has no length: any aircraft can land on any runway. The diversion does not check that the fuel is sufficient to reach the chosen runway.
:::

:::fiche Fuel tanks out of action
**Trigger**: all the fuel tanks of the base are out of action.
**What the unit does**: the base no longer refuels. An aircraft on the ground takes off from it only if it still has at least half of its tanks; it then leaves with what it has.
**Values**: take-off threshold 50 % of the tanks.
**Setting**: automatic.
**AI**: identical.
**Log**: as for runways.
**Limits**: a base with no fuel tank declared refuels without limit.
:::

### 2.2.3 Shelters, hangars and parking areas

:::fiche Parking on the ground
**Trigger**: every second, for aircraft on the ground.
**What the unit does**: each aircraft takes a hardened shelter at its base, then a hangar place; the others park in the open on the parking area.
**Values**:

| Location | Capacity | Effect of an attack |
|---|---|---|
| Hardened shelter | 1 aircraft | shelter destroyed: aircraft destroyed; shelter out of action: aircraft damaged, held on the ground until the shelter is repaired |
| Hangar | 4 aircraft (STORM assumption) | the same for all the aircraft it houses |
| Parking area | unlimited | exposed to every nearby explosion (blast and fragments against a soft target): destroyed, or damaged and held on the ground for 6 h |

**Setting**: automatic; the scenario places the shelters and hangars.
**AI**: identical.
**Log**: “{0} is destroyed” for an aircraft lost on the ground.
**Limits**: places are allocated in the order of the units; you do not choose who goes into a shelter.
:::

:::conseil
A strike on an enemy base aims first at the runways (they ground all the aircraft and force those in the air to divert), then at the depots (they prevent rearming), then at the shelters. Against a base without shelters, a single cluster or high-blast weapon on the parking area can do a great deal of damage.
:::

### 2.2.4 Ammunition stocks and rearming

:::fiche Rearming on the ground
**Trigger**: an aircraft on the ground, once per turnaround.
**What the unit does**: it takes back from its base's stock what it has fired, launcher by launcher, within the limit of the stock. If the base has ammunition depots, at least one of them must be in service. A destroyed depot takes its share of the stock with it (the stock is shared equally between the depots still standing).
**Values**: one rearming per turnaround.
**Setting**: stock of each base in the scenario (base table, weapon by weapon). The automatic choice of weapons is described in 2.6.1.
**AI**: identical; the AI resupplies its bases by transport aircraft (2.3.10).
**Log**: none for the rearming itself; see 2.6.1 for a change of loadout.
**Limits**: decoys (chaff, infrared flares) are not replenished by this mechanism.
:::

:::attention
A base for which the scenario declares **no stock** does not rearm its aircraft: they leave again with what they have left. Check the stocks in the scenario editor before a long campaign.
:::

### 2.2.5 Aircraft carriers and flight decks

A ship with a flight deck serves as a mobile base: the home base of its aircraft is the position of the ship, at deck height (20 m); an aircraft on the deck moves with it.

:::fiche Catapult launch and take-off from the deck
**Trigger**: a ready aircraft on the deck receives a mission, a patrol or a transit order.
**What the unit does**: aircraft are launched one by one; the others wait their turn on the deck. The interval between two launches is the longer of the ship's published rate and the cycle of its catapults (60 s shared among them); without a catapult (ski-jump or flat deck), one rolling take-off every 60 s at the soonest, and the aircraft leaves with a mass limited to 90 % of its dry mass plus full tanks, the loss taken on the fuel. Helicopters take off from their spots without waiting. An aircraft that has returned from a transit without a mission stays on the deck until you give it an order.
**Values**: launch rate, number of catapults and capacity, database values; catapult cycle 60 s, rolling take-off 60 s, take-off mass without catapult 90 % (STORM assumptions):

| Ship | Catapults | Interval between two launches | Aircraft |
|---|---|---|---|
| Charles de Gaulle | 2 | 30 s | 40 |
| Queen Elizabeth | 0 (ski-jump) | 60 s | 48 |
| Cavour | 0 (ski-jump) | 60 s | 30 |

**Setting**: give an order or a mission to the aircraft on the deck. The scenario places the aircraft on board (embarkation).
**AI**: identical.
**Log**: none; the aircraft appears in the air.
**Limits**: stores carried are not weighed at a take-off without catapult; electric aircraft are not limited.
:::

:::fiche Deck landing
**Trigger**: an aircraft from the deck returns (bingo, end of mission, order).
**What the unit does**: 10 km from the ship, it slows to its loiter speed and circles in the pattern. It is recovered when the deck is clear and it is within 3 km: the one with least fuel first, one landing at a time. Landings take priority over launches, and the two never overlap (on the Charles de Gaulle, the catapults encroach on the angled deck). Helicopters land on their spots.
**Values**:

| Quantity | Value |
|---|---|
| Entry into the pattern | 10 km |
| Recovery distance | 3 km |
| Interval between two landings | 45 s (STORM assumption, US Navy rate) |

**Setting**: automatic.
**AI**: identical.
**Log**: none.
**Limits**: no missed landing (bolter) or arrester wire.
:::

:::fiche Sea state and flight decks
**Trigger**: the sea state at the ship exceeds the limit.
**What the unit does**: no launch and no landing. Returning aircraft circle over the ship until the sea calms down or until they divert.
**Values**: sea state (Douglas scale) computed from the scenario wind:

| Aircraft | Maximum sea state | Corresponding wind (fetch-limited sea) |
|---|---|---|
| Fixed-wing aircraft | 6 | about 24 m/s (47 kt) |
| Helicopters | 5 | about 16 m/s (31 kt) |

**Setting**: scenario weather.
**AI**: identical.
**Log**: none.
**Limits**: wave height is derived from the wind and the fetch of the basin (250 km in the Baltic, 400 km in the Black Sea, 2,000 km in the open sea); the table above is computed for the Baltic, and in the open sea the same sea state is reached with less wind. The ship's roll and pitch are not simulated.
:::

:::fiche Deck out of action
**Trigger**: ship sunk, put out of action, or having lost half of its damage points.
**What the unit does**: nothing takes off. Aircraft in the air join another deck of their side that has room, otherwise divert to the nearest serviceable land runway, otherwise circle over the ship until they run out of fuel. Aircraft on the deck of a ship that sinks are lost with it. An aircraft landed on a land runway now belongs to that base.
**Values**: 50 % of the damage points (STORM assumption).
**Setting**: automatic.
**AI**: identical.
**Log**: “{0} sinks”, then “{0} is destroyed” for the aircraft on board.
**Limits**: none.
:::

:::fiche Ship's magazine
**Trigger**: an aircraft on the deck, at each turnaround.
**What the unit does**: it rearms from the ship's magazine, which moves with it, as on a land base. The automatic choice of loadout (2.6.1) also applies there.
**Values**: stock given to the ship by the scenario.
**Setting**: scenario editor.
**AI**: identical.
**Log**: none.
**Limits**: with no stock declared, no rearming.
:::

:::conseil
Deck landings have priority and block the catapults: if your patrol returns just when you want to launch a strike, the launches wait. With one landing every 45 s, recovering twelve aircraft takes nine minutes; stagger the returns or plan your departures with a time on target (2.3.3).
:::
