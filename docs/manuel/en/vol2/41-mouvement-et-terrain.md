## 4.1 Movement and terrain

A STORM land vehicle drives over the real terrain of the theatre: digital elevation, land-cover map (forests, cropland, built-up areas, water…) and road network. Its speed is its **road speed** (database value) multiplied by a factor that depends on what lies ahead of it: the road class if it is following a road, land cover and slope if it is driving cross-country. Tracked and wheeled vehicles do not perform equally everywhere: these are the only two running-gear families distinguished. Infantry on foot has terrain factors of its own (4.7.6).

### 4.1.1 The principle: road speed and mobility factor

:::fiche Reading the terrain ahead of the vehicle
**Trigger**: every second, for any land vehicle that is moving or has received a movement order.
**What the unit does**: it reads the terrain **50 m ahead of it**, in the direction it is following and in the direction towards which it is turning; the more difficult of the two counts. From this it derives a mobility factor (between 0 and 1) and aims for a speed equal to the smallest of three values: the ordered speed, its maximum speed, and its road speed multiplied by the factor. A zero factor (water, slope too steep) stops it at the edge of the obstacle, which it then tries to bypass (4.1.5).
**Values**: reading at 50 m, more than the stopping distance from 60 km/h (about 27 m on a one-second scale); acceleration of at most 1.5 m/s², softened when approaching the target speed; braking at 4 m/s² (STORM assumptions).
**Setting**: automatic.
**AI**: identical.
**Log**: unit card, task “under way · off road” or “on road · {class}”.
**Limits**: the terrain is read at only one point, 50 m ahead: a hedge or a ditch narrower than the cell of the land-cover map (about 30 m) may go unnoticed. Without land data for the theatre, the ground is flat, at sea level, and the road speed applies everywhere.
:::

The factor also governs **consumption**: the engine works as if the vehicle were driving on a road at its speed divided by the factor. A tank advancing at 15 km/h through cropland (factor 0.7) consumes as if it were driving at about 21 km/h on a road. Difficult terrain therefore costs fuel per kilometre, as it costs time.

### 4.1.2 Cross-country: land cover

The land-cover map distinguishes eleven classes. The factor is the share of road speed kept (STORM assumptions):

| Land cover | Tracked | Wheeled | Line-of-sight obstacle |
|---|---|---|---|
| Grassland | 0.80 | 0.60 | — |
| Bare ground | 0.80 | 0.65 | — |
| Cropland | 0.70 | 0.45 | 1 m |
| Shrubland | 0.60 | 0.40 | 2 m |
| Moss and lichen | 0.50 | 0.30 | — |
| Snow and ice | 0.50 | 0.35 | — |
| Built-up area | 0.50 | 0.60 | 10 m |
| Forest | 0.25 | 0.10 | 15 m |
| Wetland | 0.20 | 0.05 | 0.5 m |
| Mangrove | 0.20 | 0.05 | 8 m |
| Water | 0 | 0 | — |

The built-up area is the only one where a wheeled vehicle goes faster than a tracked one: vehicles drive along streets there, more slowly than on a clear road. The “line-of-sight obstacle” column is the height added to the relief for lines of sight between ground units (4.3.1): a wood masks, cropland hardly at all.

Example: a tank with a road speed of 60 km/h drives at 48 km/h on grassland, 42 km/h through cropland, 15 km/h in forest. A truck with the same road speed makes only 6 km/h in forest and 3 km/h in a marsh.

### 4.1.3 Relief: the slope

:::fiche Effect of slope
**Trigger**: cross-country, every second; the slope is measured between the ground under the vehicle and the ground 50 m ahead.
**What the unit does**: uphill, it slows down the more as the slope approaches the limit of its running gear; beyond the limit, it stops at the foot. Downhill, it brakes only beyond half the limit, without falling below 40 % of its speed; beyond the limit, it does not commit itself.
**Values**:

| Quantity | Tracked | Wheeled |
|---|---|---|
| Limiting slope (uphill and downhill) | 60 % | 45 % |
| Uphill factor | 1 − 0.8 × slope / limit (0.2 at the limit) | same |
| Downhill factor | 1 up to half the limit, then decreasing, floor 0.4 | same |

The slope factor is multiplied by the land-cover factor: a tracked vehicle on grassland on a 30 % slope keeps 0.8 × 0.6 = 0.48 of its road speed (STORM assumptions).
**Setting**: automatic.
**AI**: identical.
**Log**: none; the Terrain window (hovering over the map) shows “slope {0} % facing {1}” and “impassable” beyond the limit.
**Limits**: on roads, slope does not count (roads are laid out and engineered). The slope is that of the digital elevation model, without embankments, low walls or steep banks smaller than its cell.
:::

### 4.1.4 Water, fords and bridges

:::fiche Crossing water
**Trigger**: the point read 50 m ahead of the vehicle is water (lake, lagoon, river on the land-cover map).
**What the unit does**: if the water ends within the following 50 m, it is a stream or a ditch: the vehicle fords it, at the speed of a wetland (factor 0.20 tracked, 0.05 wheeled). Wider, the water is impassable: it can be crossed only by a **bridge** of the road network. A vehicle sent into water (lake, sea inlet) is directed to the nearest bank, searched for up to 3 km from the target point.
**Values**: ford at most 50 m wide (STORM assumption).
**Setting**: automatic.
**AI**: identical.
**Log**: none; the Terrain window shows “water (lake, lagoon, river): crossed only by a bridge or a ford under 50 m”.
**Limits**: no amphibious vehicles: a vehicle that swims in reality (BMP, AAV) stops at the edge like the others. No depth or current, no banks: fording is a question of width only.
:::

:::fiche Bridge load limits
**Trigger**: the calculation of a road route (4.1.6) for a vehicle whose combat mass is known.
**What the unit does**: it does not use a bridge whose load limit is less than its mass; the route looks for another one or gives up on the road.
**Values**: the map does not publish bridge loads; they are estimated from the road class (STORM assumptions):

| Road carried by the bridge | Load limit |
|---|---|
| Motorway, expressway, main road, secondary road | any vehicle |
| Local road | 50 t |
| Minor road | 40 t |
| Track | 30 t |

A 46 t tank therefore crosses the bridges of local roads but not those of minor roads or tracks; a 19 t infantry fighting vehicle crosses everywhere.
**Setting**: automatic.
**AI**: identical.
**Log**: none; the Terrain window shows “bridge on {0} at {1} m” and “load limit {0} t” (or “any vehicle”).
**Limits**: a vehicle whose mass the database does not give crosses all bridges. The load limit applies only to the road route: a vehicle sent straight across country will not cross a river in any case.
:::

:::fiche Destroyed bridge
**Trigger**: a bridge of the network is destroyed: a land unit has blown it (order “Blow the bridge” of the map menu, the unit being within 300 m of the bridge), or an event has destroyed it.
**What the unit does**: any vehicle whose route still passes over that bridge immediately recalculates its route from its position; subsequent routes avoid it.
**Values**: not applicable.
**Setting**: automatic.
**AI**: identical; the AI's routing avoids destroyed bridges just as yours does.
**Log**: the Terrain window marks the bridge “destroyed”.
**Limits**: fire does not destroy bridges: neither bombs, nor missiles, nor artillery have any effect on them. The demolition takes 15 min after the order is received (reconnaissance of the bridge, charges placed); it happens only if the unit is then still within 300 m of the bridge, otherwise the order is refused. The AI blows no bridges.
:::

### 4.1.5 Bypassing an obstacle

:::fiche Bypassing
**Trigger**: the direction of the objective is blocked (water, impassable slope) and the objective itself is not in the water.
**What the unit does**: it tries headings offset in 20° steps on either side of the direction of the objective, first on the side towards which it is already turning (to follow the obstacle without changing sides), up to 160° off, and takes the first practicable heading. While following a bank, it tries every second to come back one step towards the objective. A vehicle already stopped against the obstacle repeats the attempt only every 10 s.
**Values**: 20° steps, eight steps on each side (STORM assumptions).
**Setting**: automatic.
**AI**: identical.
**Log**: none.
**Limits**: this is not pathfinding: the vehicle feels its way ahead. At the end of a cove or facing an elongated lake, it may remain stuck; give it an intermediate point, or let it take the road (4.1.6), which bypasses lakes by way of bridges.
:::

### 4.1.6 The road network and the route

The road network of the theatre comprises motorways, expressways, main, secondary and local roads, minor roads and tracks. On a road, neither land cover nor slope counts; only the road class sets the share of road speed kept (STORM assumptions: a military column drives well below civilian limits, minor roads are narrow and winding):

| Road class | Tracked | Wheeled |
|---|---|---|
| Motorway, expressway, main road, secondary road | 1.0 | 1.0 |
| Local road | 0.9 | 0.9 |
| Minor road | 0.8 | 0.8 |
| Track | 0.6 | 0.5 |

:::fiche Choice of route
**Trigger**: a land vehicle receives the order to go to a point, while it is allowed to use roads (default setting).
**What the unit does**: it calculates the fastest route: across country to the nearest road, then along the roads, then across country to the point. It takes this route only if it is **faster** than going straight across country; otherwise it goes straight. It avoids destroyed bridges and those that do not carry its mass. Isolated sections of the network (farm track, car park, fewer than 200 linked junctions) are used only if nothing else is within reach.
**Values**:

| Quantity | Value |
|---|---|
| Maximum distance to reach the road | 3 km |
| Cross-country speed assumed for comparison | 45 % of road speed |

The comparison assumes 45 % of road speed cross-country; once under way, the actual off-road speed is that of the terrain crossed (STORM assumptions).
**Setting**: unit card, “Route” section: “roads” and “across country” buttons; the same choice for a whole formation. A change of choice while under way is taken into account immediately.
**AI**: identical; the AI lets its vehicles use the roads.
**Log**: unit card “on road · {class}” or “under way · off road”.
**Limits**: the route is calculated once, when the order is given (then again if a bridge falls or the choice changes); it takes into account neither the enemy, nor traffic jams, nor other vehicles on the road. No road within 3 km: the vehicle goes straight.
:::

:::conseil
For a discreet approach or through an area that the enemy covers with fire along the axes, switch the formation to “across country”: it will take the straight line, slower but away from the roads the enemy is watching.
:::

### 4.1.7 Turning and stopping

A tracked vehicle pivots on the spot at 30°/s; a wheeled vehicle turns on a 10 m radius and must therefore move in order to turn (STORM assumptions). On reaching its destination, the vehicle slows down at the end of the journey and stops exactly at the point; it does not slow down at the point where the road begins. A vehicle stopped without orders switches off its engine and no longer consumes fuel.

### 4.1.8 Limits

- No amphibious vehicles, no crossing by ferry or assault bridge.
- No collisions or congestion: several vehicles may occupy the same point on a road.
- No effect of weather on mobility (mud, fresh snow, thaw).
- No towing of trailers and no separate towed pieces: a towed artillery piece moves like a vehicle of the database.
- A vehicle's altitude is always that of the ground beneath it; the relief is read only once per second.
