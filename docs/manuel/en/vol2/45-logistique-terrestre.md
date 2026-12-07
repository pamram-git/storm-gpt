## 4.5 Land logistics

STORM's land logistics come down to what each vehicle carries: its fuel and its ammunition. There is no ground resupply, no repair and no recovery of wrecks. A land unit therefore fights with what it has at the start of the scenario; on long scenarios this is a planning constraint in its own right.

### 4.5.1 Fuel

:::fiche Fuel consumption of a vehicle
**Trigger**: every second, for a vehicle for which the database gives a consumption table, as long as its engine is running.
**What the unit does**: it consumes according to its consumption table (flow as a function of speed), read at the **equivalent road speed**: its speed divided by the terrain mobility factor (4.1.1). When stopped with an order in progress, engine idling, it consumes 20 % of the flow of the first line of its table. When stopped without orders, it switches off its engine and consumes nothing; likewise a vehicle waiting its turn in a column or stopping to fire.
**Values**: consumption table and tank capacity, database values (or estimates); idling at 20 % (STORM assumption).
**Setting**: automatic.
**AI**: identical.
**Log**: none; the remaining fuel appears on the unit card.
**Limits**: with an empty tank, the vehicle stops for good: it keeps its weapons and still fires, but no longer moves. A vehicle without a consumption table in the database does not consume.
:::

Example: a tank driving 10 km at 28 km/h (15 knots) in open ground burns in the order of 15 to 20 kg of diesel depending on its table; the same distance through cropland, where it keeps 70 % of its road speed, costs it more than 20 % extra.

:::conseil
For a long movement, prefer the road: it is faster **and** less costly in fuel than going across country. Keep cross-country movement for the last part of the approach.
:::

### 4.5.2 Ammunition

A combat vehicle carries, for each direct fire weapon, a number of rounds **by type** (APFSDS, HEAT, armour-piercing, high-explosive, missiles); each shot consumes one. An empty weapon no longer fires; when all of them are empty, the Unit reasoning says so (“Out of rounds: cannot fire any more.”).

The other weapons (artillery, surface-to-air missiles, rocket launchers) are mounted on **launchers**: ready rounds, a reserve in the mount and, where applicable, a magazine on board.

:::fiche Reloading a launcher
**Trigger**: a launcher has fewer ready rounds than its capacity, and rounds remain in its reserve or in a magazine of the same weapon on board.
**What the unit does**: it loads a round from the reserve (otherwise from the magazine); it is ready after the reload time.
**Values**: rate of fire and reload time, database values (a rate of 2 s by default when the database gives none).
**Setting**: automatic.
**AI**: identical; the AI only counts as ready a piece that has ready rounds and no salvo in progress.
**Log**: none.
**Limits**: the reserve carried is all the unit has: there is no ammunition resupply vehicle.
:::

### 4.5.3 What does not exist on the ground

:::fiche Ground resupply and maintenance
**Trigger**: not applicable.
**What the unit does**: not applicable.
**Values**: not applicable.
**Setting**: not applicable.
**AI**: the AI is subject to the same limits; it does not resupply its land units.
**Log**: none.
**Limits**:
- no resupply of fuel or ammunition to land units, whether by lorries, depots or air: base stocks and air transport only serve to rearm aircraft;
- no repair: an immobilised vehicle, optics or weapons out of action stay so until the end of the simulation, and repairs by the crew only concern ships;
- no recovery or evacuation of wrecks, no replacement of crews;
- no lines of communication to protect nor consumption by a formation at rest.
:::
