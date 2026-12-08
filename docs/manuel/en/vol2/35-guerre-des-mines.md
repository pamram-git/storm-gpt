## 3.5 Mine warfare

The mine is the weapon of the poor and the patient: it waits, costs nothing to maintain, and closes a passage without any ship being there. STORM models laying, triggering by influence or by contact, the risk to one's own side, channels, mine hunting, minesweeping and side-scan sonar survey.

### 3.5.1 What a mine is in STORM

A mine is an object laid on the bottom (ground mine) or held in mid-water by its mooring cable (moored mine), which belongs to a side. The database supplies for each model (database values):

| Data | Example: MDM-1 (influence ground mine) |
|---|---|
| Charge in TNT equivalent | 1,120 kg |
| Operating depths | 12 to 120 m |
| Laying speed from a surface vessel | up to 15 kt |
| Laying speed from a submarine | up to 8 kt |
| Damage points | those of the weapon |

**What each side knows.** A side always knows its own mines. It knows an enemy mine only once it has been found (minehunter, side-scan sonar); a mine that explodes disappears. The map shows your mines and the known enemy mines (“Mines” legend).

### 3.5.2 Laying mines

:::fiche Minelaying on order
**Trigger**: “Lay mines here” order: select a single unit carrying mines (ship, submarine or aircraft), right-click on the map, then choose the mine and the radius (0.5, 1 or 2 km). The order covers all ready and reserve mines of the launcher.
**What the unit does**: it heads for the zone at full speed, slows down on approach (at 1.2 radii) to the laying speed, then runs through the zone in legs drawn at random within 85 % of the radius. It drops a mine every 150 m, only where the bottom suits the mine. Each mine is **armed 10 minutes** after being laid (the layer has time to move away). The order ends when the requested number has been laid or the stock is exhausted; the unit then goes to “waiting”.
**Values**:

| Quantity | Value |
|---|---|
| Mine spacing | 150 m (STORM assumption) |
| Arming delay | 10 min (STORM assumption) |
| Zone radius accepted | 200 m to 50 km |
| Laying speed | ship: published laying speed of the mine; submarine: its laying speed from a submarine; aircraft: no limit |
| Bottom | within the mine's operating depths (database value) |

**Setting**: map radial menu. The card shows “Mines to lay: {0} mines”; the map draws the zone (“minelaying”). The notification confirms “{0} mines to lay within {1} km”.
**AI**: the AI lays defensive and offensive fields (3.7).
**Log**: “{0} lays a mine” for each mine laid.
**Limits**: the order is refused if the bottom at the centre of the zone does not suit the mine. If the zone contains few places at the right depth, the unit may circle there for a long time without laying. No mine is laid in a channel of its own side (3.5.5). With geopolitics, minelaying counts as an act at the mine's place (level 2 outside the adversary's territory, 3 in its waters), once per layer and per second.
:::

:::conseil
**Example.** A surface minelayer lays 20 MDM-1 within a 2 km radius in 40 m of water. At 15 kt (7.7 m/s), it lays a mine about every 20 seconds when it is over the right depth: the field is laid in some ten minutes of useful running, and the first mine is armed ten minutes after being laid. Stay out of the zone afterwards: your mines do not target you, unless a scenario option says otherwise (3.5.4).
:::

**Scenario fields.** The scenario editor (“Minefields” section) lays fields before the start: side, mine, centre, radius, number. “Mines are laid before the start, where the depth suits the chosen mine.” They are drawn at random within the circle, at suitable depths (the engine tries up to twenty locations per mine: if the circle contains little suitable water, the field may hold fewer mines than requested) and are **armed from the start**.

Three options exist only in the scenario file, `[[minefield]]` table:

| Key | Effect |
|---|---|
| `ship_count` (1 to 10) | ship counter: the mine lets the first ships pass and explodes only on the n-th |
| `moored_depth_m` (2 to 50 m) | moored mines, case at this depth below the surface (the field is then laid in waters deeper than this depth + 5 m) |
| `own_risk = true` | the mines also threaten their own side |

### 3.5.3 Triggering

**Influence ground mine.** It reacts to the signature of the hull passing above it (magnetic field, noise). It explodes under the nearest ship or submarine of another side as soon as the **slant distance** between it and the keel falls below its **actuation radius**. This radius:
- is set so that the mine explodes at a keel shock factor of 0.6 against a 130 m reference hull (frigate) at 10 kt;
- grows with hull length (magnetic moment), proportionally, between 0.1 and 3 times the reference;
- grows with speed (radiated noise), from 0.6 times when stopped to 1.4 times (ceiling reached at about 20 kt);
- is divided by more than three (× 0.3) for a **minehunter** (non-magnetic hull, quiet propulsion): a vessel carrying a mine-hunting sonar.

The keel of a surface ship is at 4.5 % of its length below the surface (5.9 m for a 130 m frigate); that of a submarine at its depth plus 5 % of its length.

**Damage.** It follows the **keel shock factor** (square root of the charge in kg of TNT divided by the distance in metres): nothing below 0.1, the full charge from 1.0, proportional in between. The mine strikes below the waterline, on the beam (3.2.2), and can break the ship's back.

:::conseil
**Example: MDM-1 (1,120 kg) in 30 m of water.**

| Target | Speed | Actuation radius | Result |
|---|---|---|---|
| 130 m frigate | 10 kt | ≈ 56 m | explodes if the frigate passes within about 50 m horizontally; a little more than half the mine's damage |
| 130 m frigate | 5 kt | ≈ 45 m | it must pass within about 37 m |
| 130 m frigate | 20 kt | ≈ 78 m | the frigate triggers the mine at nearly 75 m |
| 58 m minehunter | 4 kt | < 10 m | keel at 2.6 m, mine 27 m lower: it stays silent |

**Slowing down in a suspect zone markedly reduces the risk.** A minehunter can operate above a field of large ground mines, but not above a field in very shallow water.
:::

**Moored mine.** It explodes when a hull that reaches down to its case passes almost vertically above it: the hull of a surface ship extends from the surface to its keel, that of a submarine from its depth minus 10 % of its length to its depth plus 10 %; the case must be within this band (to within 1 m), and the hull within 8 m horizontally (or 6 % of its length for large hulls). Damage follows the shock factor at the horizontal distance.

:::conseil
**Setting the mooring.** A case at 5 m hits almost all ships (a 30 m patrol boat has a keel at 1.35 m: it passes over it). A case at 10 m lets a frigate pass (keel at 5.9 m) but not an aircraft carrier (keel at nearly 12 m), nor a dived submarine at the right depth.
:::

:::fiche Triggering of a mine
**Trigger**: an armed mine and an enemy hull (ship or submarine) in the conditions above, tested every second; the nearest one is targeted.
**What the engine does**: the mine explodes, inflicts its damage according to the shock factor and disappears. With a ship counter, it first lets the first n−1 distinct ships pass (a ship that stays above it is counted only once).
**Values**:

| Quantity | Value |
|---|---|
| Setting shock factor | 0.6 against 130 m at 10 kt |
| Speed factor | 0.6 + 0.4 × (speed / 10 kt), bounded between 0.6 and 1.4 |
| Size factor | length / 130 m, bounded between 0.1 and 3 |
| Minehunter signature | × 0.3 |
| Draught of a ship | 4.5 % of length |
| Damage | none below a shock factor of 0.1, full at 1.0 |
| Moored mine | horizontal range 8 m or 6 % of length |

All these values are STORM assumptions, except the charge and operating depths of the mine (database values).
**Setting**: field options in the scenario (counter, mooring, risk to own side).
**AI**: the AI does not see undiscovered enemy mines: it reacts after the fact by sending a minehunter to the zone (3.7).
**Log**: “A mine explodes under {0} ({1} m)”, {1} being the distance of the explosion. The line appears for your units, and for enemy units that your side was tracking.
**Limits**: no drifting pure contact mines, no influence moored mines, no sterilisation delay or self-destruction; no magnetic signature specific to each class (only length).
:::

### 3.5.4 The risk to one's own side

By default, a side's mines never target its own vessels: the laying side is assumed to know its fields and channels. A scenario field with `own_risk = true` changes this: its mines also threaten the ships and submarines of their own side, everywhere in the field, except in a channel of their side.

:::attention
With `own_risk`, your own minehunter can blow up on your field, and so can your submarine. Declare channels if you have to cross.
:::

### 3.5.5 Channels

A **channel** is a corridor through a side's fields: a polyline and a width. It is declared in the scenario file, `[[mine_channel]]` table: `side`, `points` (at least two [latitude, longitude] points in degrees), `width_m` (50 to 5,000 m), `known_by` (other sides that know it, optional). The AI also opens one in each defensive field it lays (3.7).

:::fiche Channel through a field
**Trigger**: permanent as soon as a channel is declared.
**What the engine does**:
- no mine of the side is laid in its channel (scenario fields and minelaying on order);
- a mine of the side does not explode under a unit that is in the channel **if that unit's side knows the channel**. The laying side always knows it; other sides only if they are in `known_by`.
**Values**: width 50 to 5,000 m; the AI opens 600 m channels (STORM assumption).
**Setting**: scenario file, or during the simulation: right-click on the map, “Channel: start here”, then right-click at the end point, “Channel: end here” and a width (0.5, 1 or 2 km). The channel is declared for your side only, by the headquarters, without delay; “Cancel the channel” drops the start point. The channels your side knows are drawn dashed on the map with their width.
**AI**: opens a channel in its defensive fields, along the route of its own ships.
**Log**: for the AI, “A channel {0} m wide is left through the field of {2}, bearing {1}° (the side's own sea route).”
**Limits**: a side that does not know the channel remains exposed to mines near its edges; a channel declared during the simulation has two points only (declare several in a row for a broken line) and cannot be removed. Mines laid before a channel is declared are not removed.
:::

### 3.5.6 Finding and neutralising: mine hunting

For STORM, a **minehunter** is any vessel carrying a mine-hunting sonar. There is no “hunt” order: the behaviour depends on its speed.

:::fiche Mine hunting and neutralisation
**Trigger**: a minehunter making 6 kt or less (or stopped).
**What the unit does**:
1. **Search**: each mine of another side that it does not yet know, within 500 m, has a 2 % chance per second of being found. A mine found is known to the whole side.
2. **Neutralisation**: it chooses the nearest known mine within 1 km and neutralises it in 15 minutes (remotely operated vehicle and charge). Only one at a time. If it exceeds 6 kt or moves more than 1 km away before the end, the neutralisation is abandoned.
**Values**:

| Quantity | Value |
|---|---|
| Maximum hunting speed | 6 kt |
| Search range | 500 m |
| Chance of finding a mine within range | 2 % per second (about 9 chances in 10 in two minutes) |
| Neutralisation distance | 1 km |
| Time per mine | 15 min |

STORM assumptions.
**Setting**: minehunter speed (card, “Conduct” radial menu); bring it close to the mines and slow down.
**AI**: the AI sends its minehunters to known mines and suspect zones (3.7).
**Log**: “{0} neutralises a mine”.
**Limits**: the search finds ground mines and moored mines alike, armed or not; the nature of the bottom does not affect it. No false alarms. Neutralisation vehicles are not units.
:::

:::fiche Minesweeping
**Trigger**: a surface minehunter making between 6 and 10 kt: it streams its sweeps.
**What the unit does**: in a 100 m band around it, each second:
- it cuts the mooring cables of moored mines (50 % chance per second);
- it detonates, at a distance from itself, influence ground mines laid in 60 m of water or less (30 % chance per second). A mine with a counter counts the sweep as a ship.
The mines concerned do not need to be known; only armed mines of other sides are swept.
**Values**: speed 6 to 10 kt, half-width 100 m, 50 %/s (moored), 30 %/s (influence), depths ≤ 60 m. STORM assumptions.
**Setting**: minehunter speed.
**AI**: the AI hunts ground mines (it brings its minehunters in at 2.5 m/s, below the hunting speed); a known moored mine is swept: the minehunter runs over it at about 8 kt, 1 km beyond it each way, until its cable is cut.
**Log**: “{0} neutralises a mine”.
**Limits**: above 6 kt, the minehunter no longer searches or neutralises; it remains exposed to mines whose influence it triggers itself (its actuation radius grows with speed). No separate acoustic or magnetic sweep, no minesweeper without sonar.
:::

:::conseil
**Hunt or sweep?** In a zone where you know there are ground mines in less than 60 m of water, a pass at 8–10 kt quickly opens a 200 m corridor, but at your own risk. Against moored mines, sweeping is very effective. For mines in deep water, only hunting (6 kt or less) finds and neutralises them, one every quarter of an hour.
:::

### 3.5.7 Side-scan sonar of unmanned vehicles

:::fiche Side-scan sonar survey
**Trigger**: an unmanned vehicle (or any unit) carrying a side-scan sonar, **dived** and moving.
**What the unit does**: the sonar images the bottom on both sides. Each time a mine of another side, still unknown, passes abeam (ahead at the previous second, abeam or astern now), a random draw decides whether it is seen. A mine seen is known to the whole side, like a mine found by a minehunter, which can then neutralise it.
**Values**:

| Quantity | High-frequency sonar | Low-frequency sonar |
|---|---|---|
| Range per side | 50 m | 150 m |
| Horizontal beamwidth | 0.2° | 0.4° |
| Default carriers | vehicles less than 0.5 m in diameter | vehicles of 0.5 m and more |

- **Gap under the vehicle**: nothing is seen at a lateral distance less than the sonar's height above the bottom (height = bottom depth at the mine − vehicle depth).
- **Moored mines**: seen the same way, the height being that of the sonar above the case (case depth − vehicle depth); a case higher than the vehicle is not seen (beams look downwards, estimate).
- **Beyond the range**: nothing.
- **Resolution**: an object must cover at least three resolution cells along the track; the cell grows with distance. A mine is taken to be a 1.5 m object (estimate): the high-frequency sonar resolves it over its whole range, the low-frequency sonar loses it beyond about 70 m slant distance.
- **Swath edge**: over the outer 20 % of the range, the probability falls to half at the edge.
- **Bottom** (STORM assumptions for lack of seabed data): by theatre, under a ground mine — Baltic: mud beyond 50 m of water (deep basins), sand shallower (coastal shelves); Black Sea: mud; elsewhere: sand. Base probability: sand 95 %, mud 80 % (the mine sinks partly into it). A moored mine is seen against the water, as on sand.

STORM assumptions and estimates.
**Setting**: depth and route of the vehicle. There is no “survey” order: draw parallel routes above the zone.
**AI**: the AI does not send side-scan sonar vehicles to clear mines (they do not neutralise): only its minehunters (3.7).
**Log**: “{0} detects a mine with its side-scan sonar”.
**Limits**: the nature of the bottom is a value per theatre (above), not a seabed map: gravel or rocky bottoms (70 % and 45 % in the model) are not represented. A vehicle on the surface surveys nothing. A vehicle does not neutralise the mines it finds.
:::

:::conseil
**Spacing the routes.** A high-frequency vehicle 10 m above the bottom sees usefully from 10 to 50 m on each side. To cover the gap beneath it with the swath of the neighbouring route, space the routes about 40 m apart (range minus height). Higher up, the blind band widens; too high (more than 50 m above the bottom), it sees nothing at all.

For example, in 50 m of water, a vehicle at 40 m depth runs 10 m above the bottom: a mine 25 m from its route is seen with a 95 % chance; at 45 m, about 66 %; at 8 m, not at all.
:::

### 3.5.8 Mine laying and mine clearance missions

Rather than give an order to each vessel, you can entrust the mining or clearance of a zone to a group, as a **mission** (Missions window, the map's radial menu, or the scenario file). The mission stops by itself once its aim is reached: its units stop (an aircraft returns to its base) and the log says so.

:::fiche Mine laying mission
**Trigger**: Missions window, type "mine laying" (number of mines and spacing adjustable), zone drawn on the map; or the radial menu "New mission". Assign the layers to it: ships, submarines or aircraft carrying mines.
**What the units do**: each layer receives a laying order (3.5.2) in the zone for its share of the field: the mines neither laid nor being laid by the others, at most its stock. The mines are dropped at the mission's spacing instead of the 150 m of a single order. A layer that has finished (share laid, stock spent, unsuitable floor) stops; an aircraft returns.
**Values**:

| Quantity | Value |
|---|---|
| Number of mines | 1 to 10,000 (20 by default in the window) |
| Spacing | 50 to 2,000 m (150 m by default) |

**End**: succeeds once the field is laid; fails when every layer has finished short of it, or is lost.
**Log**: "Mission {0}: minefield laid ({1} mines of {2})", or "Mission {0} failed: {1} mines laid of {2} (…)". The Missions window and the map label show the progress ("12/20 mines laid").
**AI**: the AI keeps laying its fields by direct orders (3.7).
**Limits**: the mission does not check beforehand that the floor suits the mine: a layer whose order is refused counts as finished. The side's channels stay free of mines (3.5.5).
:::

:::fiche Mine clearance mission
**Trigger**: Missions window, type "mine hunting" or "mine sweeping", zone drawn on the map; in the scenario file, a zone or a **channel** (line and width). Assign your minehunters to it.
**What the units do**: the zone is cut into **parallel lanes** along its longest dimension (north–south for a circle). Each minehunter takes the next free lane, joins its nearer end, then runs it:
- **hunting**, at 5.4 kt (under the hunting speed of 6 kt): mines are found and neutralised as in 3.5.6; a minehunter neutralising a mine stops for the time of the operation, then takes its lane up again;
- **sweeping**, at about 8 kt, sweeps streamed ("Sweeping" sheet).
Once every lane has been given out, the minehunters go to the known mines left in the zone (to 400 m) until none is left.
**Values**:

| Quantity | Hunting | Sweeping |
|---|---|---|
| Distance between lanes | 800 m | 180 m |
| Speed along the lane | 5.4 kt | about 8 kt |
| End of lane reached at | 300 m | 300 m |

STORM assumptions.
**End**: succeeds once every lane is searched and no known mine is left in the zone (or no minehunter is left to neutralise them); fails if the minehunters are lost before.
**Log**: "Mission {0}: zone searched ({1} lanes of {2}), {3} known mine(s) left in it"; progress "3/7 lanes searched" in the window and on the map.
**AI**: with the doctrine option `naval_missions`, the AI gives the known mines to a mine clearance mission (3.7).
**Limits**: only ships take part in the search (an unmanned vehicle with a side-scan sonar assigned to it does not). Sweeping searches fast but does not neutralise ground mines in more than 60 m of water.
:::

:::conseil
**Hunting or sweeping?** A zone 2 km across is hunted in three lanes, a little under an hour of running plus a quarter of an hour for each mine found; swept in twelve lanes at 8 kt, for a faster result against moored mines. To open a passage, describe a narrow channel rather than a circle.
:::

### 3.5.9 Suspect zones

A ship that strikes a mine reveals that there is a field. The side hit does not know the other mines, but the AI treats the spot as a **suspect zone** for 6 hours and sends a minehunter there, which searches it in six legs on a circle (3.7). You can do the same: send a slowed minehunter to the zone and have it circle at 6 kt or less.

### 3.5.10 Limits

- No drifting mines, rising (propelled) mines or smart mines with target classification.
- No separate neutralisation vehicles (the neutralisation time sums up the operation).
- No false alarms and no mine-like objects on the bottom.
- The nature of the bottom is a value per theatre (Baltic mud or sand by depth, Black Sea mud, sand elsewhere), not a map; bottom depth comes from a 0.25° grid.
- The counter, mooring and own-side risk options cannot be edited in the interface; channels can be declared during the simulation (two points each).
