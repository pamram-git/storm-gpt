## 4.7 Troop transport and infantry on foot

A land unit can be **carried** by another one: an infantry team or section in its personnel carrier, a vehicle in the hold of an aircraft or on the deck of an amphibious ship, a team in a helicopter. The principle is simple and needs no micro-management: units board, the carrier moves, units are set down. The carried unit keeps its identity (damage, ammunition, settings) and reappears on the map when it is set down.

Infantry itself is never simulated soldier by soldier: the unit on the map is the **team** or the **section**. Once on the ground it walks, at a speed and over terrain rules of its own (4.7.6).

### 4.7.1 What a unit can carry

:::fiche Capacity of a carrier and room taken by a unit
**Trigger**: at every boarding order, and when a scenario that places units aboard is loaded.
**What the unit does**: the carrier accepts the unit if it fits beside the units already aboard. Three limits, each checked on its own: the number of **persons**, the **payload mass** and the number of **vehicles**. A team or section counts its persons, at 100 kg each; it needs person places, and payload mass if the carrier has a payload limit. A vehicle counts **one vehicle place** and its combat mass, crew included; it needs a vehicle place if the carrier publishes some, otherwise enough payload mass. Only land units can be carried; any carrier whose database entry publishes a capacity (vehicle, helicopter, aircraft, ship) can carry.
**Values**:

| Quantity | Origin |
|---|---|
| Persons carried, payload mass, number of vehicles of the carrier | database value |
| Strength of a team or section | database value; failing that 4 persons (team) or 8 (section), STORM assumption |
| Mass of one person with kit | 100 kg, STORM assumption |
| Mass of a vehicle | database value (counted as zero if missing) |

**Setting**: automatic; the carrier's unit card shows the room taken against the capacity.
**AI**: identical.
**Log**: none.
**Limits**: an armoured personnel carrier carries persons only: it takes no vehicle. No hold volume, load distribution or centre of gravity. Capacity is checked for direct passengers: a loaded vehicle boarding a ship counts as one vehicle place and its own mass, without its passengers.
:::

### 4.7.2 Boarding

:::fiche Boarding
**Trigger**: the “Board the selection” order (volume 1, 12.8.1), or a unit placed aboard at the start by the scenario.
**What the unit does**: the order is checked at once, then carried out at the end of the carrier's delay, the conditions being checked again. The unit and the carrier must be on the **same side**, at most **500 m** apart, neither already carried, the carrier must be **stopped** (under 0.5 m/s) or **on the ground**, and there must be room aboard. The unit does not move to the carrier by itself: it must already be within reach. When the delay is over, it takes the carrier's position and disappears from the map. A new boarding order for the same unit replaces the previous one.
**Values**: boarding delay of **60 s** for a vehicle, **120 s** for an aircraft, **600 s** for a ship (STORM assumptions); distance 500 m.
**Setting**: the carrier's radial menu, **Transport** submenu; scenario key `embarked_in` for a start aboard (volume 4, 5.2.9).
**AI**: the AI only takes aboard the units that its own vehicles set down (4.7.7).
**Log**: Engagement log, “{0} boarded {1}”.
**Limits**: if a condition no longer holds at the end of the delay (the carrier has moved off, the unit has moved away, the room has been taken), the boarding does not take place, with no other message. No boarding on the move, and no distinction between a hovering helicopter and a landed one: only speed counts.
:::

### 4.7.3 Aboard

:::fiche Carried unit
**Trigger**: the unit is aboard a carrier.
**What the unit does**: it follows its carrier ten times a second (position, altitude, heading) and has no speed of its own. It does not move, burns no fuel, has no active sensors, is neither detected nor targeted, does not fire and receives no direct fire. Orders to move or fire given to it (destination, stop, speed, attack, smoke, demolition…) are refused; settings (rules of engagement, emissions, mission) are still accepted and apply later. A carrier can itself board another: a loaded truck aboard a ship takes its section with it.
**Values**: followed at 10 Hz.
**Setting**: automatic.
**AI**: identical.
**Log**: none; the carried unit's card shows “Aboard {carrier}”.
**Limits**: the carrier becomes neither slower nor more vulnerable because it is loaded.
:::

:::fiche Carrier destroyed
**Trigger**: the carrier is destroyed with units aboard.
**What the unit does**: with an **aircraft** or a **ship**, all units aboard are lost. With a **land vehicle**, each unit aboard survives or not by a draw of its own: it is then placed on the spot, stopped, waiting for orders; otherwise it is lost. A carried unit that carried other units itself takes them with it, whatever its fate.
**Values**: survival probability of **0.5** for each unit aboard a land vehicle; 0 for an aircraft or a ship (STORM assumptions).
**Setting**: automatic.
**AI**: identical.
**Log**: Engagement log, “{0} was lost with {1}” or “{0} came out of the wreck of {1}”.
**Limits**: the draw depends neither on the weapon that destroyed the carrier nor on the kind of hit; a unit that survives takes no extra damage.
:::

### 4.7.4 Disembarking

:::fiche Disembarking
**Trigger**: the “Disembark (once stopped)” order given to the carrier.
**What the unit does**: the order waits on the carrier as long as it drives, flies or sails. As soon as it is stopped or on the ground, the delay runs; if it moves off before the end, the count starts again from zero at the next stop. When the delay is over, all units aboard are set down together around the carrier, on a circle, and wait for orders. The set-down point is the first land point found: the carrier's position if it is not in water, otherwise rings of 16 directions at 50 m, 100 m, 200 m, doubling the distance up to the search limit. A ship thus sets its units down on the nearest shore.
**Values**:

| Quantity | Value |
|---|---|
| Disembarking delay | 60 s (vehicle), 120 s (aircraft), 600 s (ship) |
| Land search, vehicle and aircraft | 200 m (rings at 50, 100 and 200 m) |
| Land search, ship | 3 km (last ring at 1.6 km) |
| Radius of the set-down circle | 30 m |

All these values are STORM assumptions.
**Setting**: the carrier's radial menu, **Transport** submenu. A set-down order given later replaces the previous one.
**AI**: the AI uses it for its land vehicles (4.7.7).
**Log**: Engagement log, “{0} got off {1}” for each unit; “{1} found no ground to set its units down” when no land is within reach: the units then stay aboard and the order is lost.
**Limits**: only the centre of the circle is checked: with several units, one of them may be set down in the water at the edge of a shore. No beach, slope or well deck: a ship sets units down on any coast. Without land data for the theatre, every point is taken as land.
:::

:::fiche Setting down at a point of the route
**Trigger**: the “Set down here” order on a point of the map (volume 1, 12.8.2), or the carrier's `disembark_at` key (volume 4, 5.2.9).
**What the unit does**: the carrier goes on with its orders (destination, route, patrol, mission). When it passes within 300 m of the point, it stops at once, waits for its delay, sets its units down as for a disembarking, then takes up its task again: it sets off for its destination, or resumes its patrol or its route.
**Values**: stop within 300 m of the point; delays, land search and set-down circle as above (STORM assumptions).
**Setting**: radial menu on a point of the map, with loaded carriers in the selection.
**AI**: the AI does not give this order; it is for scenarios.
**Log**: as for disembarking.
**Limits**: refused for a fixed-wing aircraft (use the drop). If another order takes the carrier away during the stop, the set-down is abandoned. A carrier that never passes within 300 m of the point keeps its units. A task other than a move, a route or a patrol is not taken up again after the set-down.
:::

### 4.7.5 Dropping

:::fiche Airdrop
**Trigger**: the “Drop here” order to a loaded aircraft (volume 1, 12.8.2), or the `airdrop_at` key (volume 4, 5.2.9).
**What the unit does**: the aircraft first flies over the point, as the first point of its way (a move, a route, a patrol or the return to base, a resupply mission included), then goes on its way; on the way to a base, only when the point is nearer than the base. When it passes within 1 km of the point, all its units are put on the ground at once, with no delay, spread on a circle around the point, and wait for orders. The centre of the circle is the first land point found around the drop point.
**Values**: pass within 1 km of the point; land search up to 1 km (last ring at 800 m); set-down circle of 300 m (STORM assumptions).
**Setting**: radial menu on a point of the map, with loaded aircraft in the selection.
**AI**: the AI does not drop units; dropping is for scenarios.
**Log**: Engagement log, “{0} was dropped by {1}”; “{1} found no ground to set its units down” with no land within reach (the units stay aboard).
**Limits**: the fall is not modelled: no wind, no drop altitude or speed, no random dispersion, no time to regroup. An aircraft with no way to fly (holding in the air) does not go to the point: give it a move, a route or a mission. A carrier brought in by a scenario event (`reinforce`) comes into play with its passengers aboard.
:::

### 4.7.6 Infantry on foot

An infantry team or section has neither engine nor fuel: it **walks**. Its speed is the walking speed multiplied by a terrain factor of its own, much less sensitive to vegetation and slope than that of vehicles (4.1.2, 4.1.3).

:::fiche Walking
**Trigger**: every second, for a team or section that has received a movement order.
**What the unit does**: it moves at the walking speed multiplied by the factor of the terrain read ahead of it, like a vehicle (4.1.1). On a road the factor is 1, whatever the road class. It uses roads and bridges under the same route rules as vehicles (4.1.6).
**Values**: walking speed **1.5 m/s** (5.4 km/h) on a road and on open ground (STORM assumption). Share kept by land cover (STORM assumptions):

| Land cover | Factor |
|---|---|
| Grassland, bare ground | 1.0 |
| Cropland, built-up area | 0.9 |
| Shrubland, moss and lichen | 0.8 |
| Forest, snow and ice | 0.7 |
| Wetland, mangrove | 0.4 |
| Water | 0 |

Slope (STORM assumptions): uphill, factor 1 − 0.5 × grade, i.e. half speed at 100 %; downhill, 1 − 0.3 × grade, never below 0.7; beyond 100 %, up or down, the slope is impassable. Terrain and slope factors multiply: in forest on a 40 % slope, a section keeps 0.7 × 0.8 = 0.56 of its walking speed, i.e. 3 km/h.
**Setting**: automatic; a destination is given as to a vehicle.
**AI**: identical.
**Log**: none.
**Limits**: walking knows neither fatigue nor load carried. Water stops infantry as it stops a vehicle; a stream less than 50 m wide is forded, at the wetland factor, 0.4 (4.1.4). **No cover specific to infantry**: on foot, a team or section is seen, targeted and hit under the common rules (4.3), with the silhouette of its database entry; forest and built-up areas slow it less but protect it no more than a vehicle.
:::

:::conseil
At 5.4 km/h a section takes over an hour to cover 6 km of mixed terrain. Keep it aboard until the walk left is short, and set it down out of the enemy's sight: on foot, it is no better hidden than a vehicle.
:::

### 4.7.7 What the AI does with its carriers

:::fiche Set-down and re-boarding by the AI
**Trigger**: once a second, for each land vehicle of a side commanded by the AI (within the scope given to it) that has units aboard.
**What the unit does**: **set-down**: when the vehicle's destination is within 1.5 km, or a confirmed contact of its side's picture is within 2 km of it, the AI orders it to disembark; the disembarking takes place as soon as the vehicle is stopped, after its delay (4.7.4). **Re-boarding**: the AI remembers the units so set down; when their vehicle is stopped again, with no confirmed contact within 2 km, each of those units that waits with no order, within 500 m, boards again (4.7.2).
**Values**: 1.5 km from the destination, 2 km from a contact (STORM assumptions); boarding and disembarking delays and distances of 4.7.2 and 4.7.4.
**Setting**: automatic for the AI; the distances are set neither by the doctrine nor per unit.
**AI**: not applicable.
**Log**: Engagement log (boarding and disembarking lines); nothing in the AI decisions window.
**Limits**: land vehicles only: the AI makes no helicopter assault, no airdrop and no amphibious landing, and does not take aboard a unit it did not set down itself; these uses are left to the scenario keys (`embarked_in`, `disembark_at`, `airdrop_at`). The vehicle is not stopped in order to disembark: in contact, the set-down waits for it to stop. A unit set down that has received an order and not finished it is not taken back aboard.
:::

### 4.7.8 Limits

- No amphibious vehicles and no landing craft shuttling between a ship and the beach; no beach recognised from the slope or the nature of the coast.
- No transport missions (shuttles, landing zones): transport is done with the orders and keys described here.
- A helicopter sets its units down as soon as it is stopped, landed or not; no landing zone chosen by vegetation or slope.
- No combat specific to infantry: no cover, no particular vulnerability to fragments in the open, no fighting in built-up areas.
- Passengers reduce neither the carrier's speed nor its endurance.
