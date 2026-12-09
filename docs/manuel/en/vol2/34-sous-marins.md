## 3.4 Submarines

A STORM submarine is a ship that chooses its depth. That depth decides everything: the plant that propels it, its noise, what it hears, what hears it, its ability to receive orders. This chapter describes propulsion by depth, the battery and the snorkel, the bottom limit, the **automatic depth** that the crew chooses on its own, communications when dived and unmanned underwater vehicles.

### 3.4.1 Propulsion and depth

| Type | Plants | Where they work |
|---|---|---|
| Diesel-electric | diesels + battery | diesels: from the surface to snorkel depth (10 m in the database); battery: from the surface to operating depth |
| Air-independent | air-independent plant + diesels + battery | provided for by the engine; no submarine in the database uses it (see Limits) |
| Nuclear | reactor | at any depth, without reserve |
| Unmanned underwater vehicle | lithium-ion battery only | from the surface to its operating depth |

The engine takes the first usable plant in the order reactor, fuel, air-independent, battery. A conventional submarine at snorkel depth or on the surface therefore runs on its diesels and **recharges its battery**; as soon as it goes below snorkel depth, it switches to battery.

**Maximum speed by depth.** Each plant has its table of speeds by depth band (database values: maximum dived speed, snorkel speed, surface speed). A conventional submarine at snorkel depth is therefore limited to its snorkel speed for as long as it stays there.

**Operating depth.** This is the deepest depth the engine accepts (database value: operating depth, otherwise maximum depth, otherwise 240 m; at least 50 m).

:::fiche Change of depth
**Trigger**: an ordered depth different from the current depth.
**What the unit does**: it rises or descends towards the ordered depth, faster the larger the difference, within the limit of a rate that depends on its speed (the hydroplanes need way on). It goes beyond neither the surface, nor its operating depth, nor the bottom limit (3.4.4).
**Values**:

| Submarine speed | Maximum rate of depth change |
|---|---|
| stopped or very slow | 0.25 m/s |
| 1 m/s (≈ 2 kt) | 0.5 m/s |
| 2 m/s (≈ 4 kt) and more | 1 m/s |

On approaching the target depth, the rate is 2 % of the difference per second (gentle approach). STORM assumptions.
**Setting**: unit card, “Depth” line: slider in 5 m steps and buttons “surface”, “periscope” (snorkel depth), 50 m, 100 m, 200 m, “max”; “Conduct” radial menu: “Depth surface”, “Depth periscope” (each submarine's snorkel depth), “Depth 100 m”, “Depth 200 m”; formation view: “Depth (submarines)”. On a group card, the order is addressed only to submarines (“Depth given to the group's {0} submarines only.”).
**AI**: the depth of AI submarines is chosen by automatic depth (3.4.5), like yours.
**Log**: no line for a manual order; see 3.4.5 for automatic depth.
**Limits**: no trim, no emergency blow; no crush depth (it is impossible to go below operating depth).
:::

:::conseil
**Example.** A submarine at 4 kt goes from 50 m to 200 m: about 100 s at 1 m/s down to 150 m, then a gentle approach over the last 50 metres, i.e. three to four minutes in all. Stopped, it would need more than ten minutes.
:::

:::attention
The “periscope” button gives everywhere (card, radial menu, formation view) each vessel's snorkel depth (10 m for the submarines in the database), where its diesels run; a submarine without diesels (nuclear, battery only) goes to 18 m.
:::

### 3.4.2 The battery

The battery energy is an **estimate**: STORM computes it so that the submarine holds exactly the published dived range at its published reference speed. Power follows the cube of the speed.

**Peukert effect.** A lead-acid battery delivers less energy when discharged quickly. Above the slowest rate in the table, each joule drawn costs (rate / slowest rate) to the power 0.2 more (Peukert exponent 1.2). A lithium-ion battery is much less penalised (exponent 1.05).

:::conseil
**Example: a Kilo.** With 400 nautical miles at 3 kt published (i.e. about 133 hours), the same submarine at 20–21 kt covers only about 12 to 13 nautical miles, i.e. some forty minutes. A fast dived run empties the battery in less than an hour and forces the boat to come up to recharge, noisily.
:::

**Flat battery.** Without reserve, a dived conventional submarine no longer has a plant: its speed falls to zero. It keeps its depth (neutral trim) and can still rise slowly (0.25 m/s) to snorkel depth, where the diesels take over. An unmanned underwater vehicle, for its part, rises to the surface through its positive buoyancy (3.4.8).

:::fiche Recharging at snorkel depth
**Trigger**: a conventional submarine on the surface or at snorkel depth, diesels running (fuel available).
**What the unit does**: it runs on its diesels, consumes fuel, and its battery recharges at the rate of a full charge in six hours, whatever its speed.
**Values**: full charge in 6 h (STORM assumption); diesel consumption: table calibrated on the published snorkel range (database value or estimate by analogy with comparable submarines).
**Setting**: ordered depth (“periscope” button on the card) or automatic depth.
**AI**: automatic depth triggers snorkelling below 30 % battery (3.4.5).
**Log**: with automatic depth, “Submarine {0}: periscope depth {1} m to snorkel and recharge (battery {2} %).”
**Limits**: snorkelling does not make the submarine visible to radar or to the eye (3.3.7); only its noise (diesels, +20 dB) gives it away. No self-noise from the mast, no sea-state limit for snorkelling.
:::

The unit card shows “Battery {percentage} % · {energy} / {maximum energy}”. The “To do” window and the automatic stop report “battery at threshold” for electric craft.

### 3.4.3 Noise and depth

Radiated noise depends on the plant that is running (3.3.5): on battery, a conventional submarine is very quiet; at snorkel depth, it is twenty decibels noisier; a nuclear boat is between the two, according to its generation (older, intermediate, recent). Depth also acts on the noise of a fast nuclear boat: the deeper it is, the later its propeller cavitates. It acts on what it hears and what hears it through propagation (layer, shadow zones), and on the swell: above 20 m, its speed is limited by heavy seas like that of a ship (3.1.4).

### 3.4.4 The bottom limit

:::fiche Bottom limit
**Trigger**: permanent, for any submarine or unmanned underwater vehicle, when the theatre has ocean data.
**What the unit does**: its ordered depth is capped by the bottom where it is, minus a **clearance**. If the bottom rises beneath it, it rises with it.
**Values**: clearance = 15 % of the vessel's length, between 2 m and 20 m (STORM assumption: about one and a half hull diameters).

| Vessel | Length | Clearance | Maximum depth in 60 m of water |
|---|---|---|---|
| Suffren | ≈ 99 m | ≈ 15 m | ≈ 45 m |
| Kilo | ≈ 73 m | ≈ 11 m | ≈ 49 m |
| 1.85 m vehicle | 1.85 m | 2 m | 58 m |

**Setting**: automatic. When the limit is shallower than operating depth, the unit card shows “limited by the sea floor: {0} (floor {1})”; the “max” button then gives this local limit. A group card shows “limited by the sea floor under {0}: {1} (floor {2})”.
**AI**: automatic depth takes the bottom into account and reports it.
**Log**: with automatic depth, “Submarine {0}: depth limited to {1} m by the sea floor ({2} m).”
**Limits**: without ocean data, no bottom limits submarines. The bottom used is that of the 0.25° grid cell (about 25 km): in very uneven waters, it may differ by several tens of metres from the actual local bottom. No bottoming.
:::

:::conseil
In the Baltic, depths of 40 to 80 m are common: a submarine with a 240 m operating depth is often limited there to a few tens of metres. Look at the “limited by the sea floor” line before counting on depth to hide.
:::

### 3.4.5 Automatic depth

Without an order from you, the **crew** chooses its submarine's depth, on the basis of what it knows itself (its side's tactical plot as it reaches the boat), according to the same rules for you and for the AI. This behaviour is on by default for all sides: without it, a submarine sent deep, with communication networks active, would never hear an order again.

Every 10 seconds, the crew reviews the following reasons **in order** and applies the first one that holds:

| Rank | Reason | Condition | Depth chosen |
|---|---|---|---|
| 1 | **Launch** | active strike mission, long-range missiles or rockets against surface or land targets, munitions remaining | 30 m |
| 2 | **Anti-submarine threat** | a contact on the plot, position resolved, carrying anti-submarine weapons, within their range + 20 km | 80 % of operating depth, and 5 kt outside a mission |
| 3 | **Snorkel** | conventional submarine: battery < 30 % with no surface contact within 60 km, or < 10 % whatever happens; once at snorkel depth, it stays there until 90 % | 15 m, brought back to snorkel depth (10 m in the database) |
| 4 | **Hide** | a surface contact on the plot within 60 km | 30 m below the layer; without ocean data, layer assumed at 50 m (hence 80 m); with data but no layer, half the operating depth |
| 5 | **Radio schedule** | side networks active and radio on board, no 10 min stay above 20 m in the last 2 h | 18 m for 10 min |
| 6 | **Patrol** | otherwise | patrol depth: that of the scenario or of the last order if it is below 20 m, otherwise 50 m |

Any depth is then brought back above 80 % of operating depth and above the bottom limit.

**Range of threats.** For an **identified** contact, the crew knows the actual range of the anti-submarine weapons of its type (the longest). For an unidentified contact: 10 km for a surface ship, 20 km for a submarine; an unidentified aircraft or land unit does not count. Contacts whose position is not resolved (bearing only) count neither as a threat nor as a surface contact.

**Silent running.** Under a threat, outside a mission, a submarine that was going faster than 5 kt is brought down to 5 kt. Its previous speed is restored when the threat disappears, if nobody has changed it in the meantime.

:::fiche Automatic depth of submarines
**Trigger**: every 10 s, for each manned submarine whose automatic depth is active.
**What the unit does**: it receives the depth of the first applicable reason (table above), and possibly the quiet speed.
**Values**:

| Quantity | Value |
|---|---|
| Launch depth | 30 m |
| Margin on anti-submarine range | 20 km |
| Depth under threat | 80 % of operating depth |
| Quiet speed | 5 kt |
| Battery thresholds | 30 % (snorkel), 10 % (forced snorkel), 90 % (end of snorkel) |
| Snorkel depth | 15 m, at most the diesels' depth |
| Distance of a surface contact | 60 km |
| Depth below the layer | 30 m; layer assumed at 50 m without data |
| Radio schedule | 18 m, 10 min every 2 h |
| Default patrol depth | 50 m |

All these values are STORM assumptions.
**Setting**:
- for the side: “Doctrine and ROE” window, “Submarine depth” section, “Automatic depth” line (“default (on)”, “on”, “off”);
- for a submarine: unit card, same section (“inherit”, “on”, “off”); the unit's setting overrides the side's;
- scenario: `[[sub_reflex]]` table with `side` (“blue”/“bleu”, “red”/“rouge”), optional `unit` (name of a unit) and `depth = true` or `false`;
- **any explicit depth order** (slider, buttons, radial menu, formation view, scenario order during the simulation) switches off automatic depth for that submarine, until you set it back to “on” or “inherit”. It then resumes with, as patrol depth, the last depth you ordered (if it is below 20 m). The depth given by the scenario at the start is not an order: it is the starting and patrol depth.
**AI**: AI commanders no longer give depth orders; their submarines follow this same behaviour.
**Log** (AI decisions, tactical level, when the reason changes or the depth moves by more than 10 m):
- “Submarine {0}: depth {1} m to launch its missiles.”
- “Submarine {0}: deep at {1} m and quiet speed, {2} anti-submarine threat(s) known.”
- “Submarine {0}: periscope depth {1} m to snorkel and recharge (battery {2} %).”
- “Submarine {0}: depth {1} m, below the layer (at {2} m), out of the hull sonars.”
- “Submarine {0}: depth {1} m, below the layer assumed at {2} m (no ocean data).”
- “Submarine {0}: depth {1} m to hide from surface ships (no layer used).”
- “Submarine {0}: depth {1} m to copy the broadcast (last window {2} h ago).”
- “Submarine {0}: patrol depth {1} m.”
- “Submarine {0}: depth limited to {1} m by the sea floor ({2} m).”
- “Submarine {0}: depth {1} m ordered, automatic depth off for it until switched back on.”

{0} is the unit (its name in the engagement log, its number elsewhere).
**Limits**: unmanned underwater vehicles are not concerned. The lines of your submarines can be read without Ares mode in the engagement log (filter “automatic”), with the unit's name; the “Unit reasoning” window shows the reason of the present depth; a depth order that switches automatic depth off is announced by a banner, and the submarine's card says how to switch it back (“inherit” or “on”). The engine imposes no depth for firing: launch depth is crew conduct, not a firing condition.
:::

:::conseil
**Example of a day.** A Kilo patrols at 50 m, battery at 28 %, no ship within 60 km: it comes up to snorkel depth (10 m) and recharges. It stays there until 90 %, i.e. nearly four hours (62 % of a six-hour charge). An enemy frigate is detected and located at 45 km: the “hide” rule now takes precedence over a non-forced snorkel; the submarine dives to 30 m below the layer (for example to 55 m if the layer is at 25 m), subject to the bottom. If the frigate is identified and its torpedoes reach 10 km, it becomes a threat from 30 km: the submarine descends to 80 % of its operating depth (or as deep as the bottom allows) and slows to 5 kt. If its battery falls below 10 % while the frigate is still there but more than 30 km away, it comes up to snorkel depth anyway.
:::

:::attention
Ordering a depth for a submarine, even for a moment, permanently removes its automatic depth. If it is deep when you do so, it will hear no more orders until you bring it back above 20 m yourself. After a manual manoeuvre, remember to set the “Automatic depth” line back to “inherit”.
:::

### 3.4.6 Communications when dived

A submarine communicates on its side's networks only on the surface or above 20 m (antenna mast). Deeper:
- it does not receive its side's tactical plot: it knows only what it has detected itself, and its own detections remain local (it remembers them for 30 s);
- the orders you give it are **held** when the “Order delays” setting is active: the “Unit reasoning” window shows “{0} order(s) waiting: unit out of reach of its network, sent as soon as the link is back.” They reach it when it comes up. With “Order delays: none”, orders arrive whatever the depth.

The radio schedule rule of automatic depth (rank 5) ensures that a submarine without a threat comes up to 18 m for at least ten minutes every two hours, which lets the held orders through and refreshes its plot. It applies only if the side is networked and the submarine has a radio.

:::attention
A held order is applied when it arrives. If it is a depth order, it switches off automatic depth at that moment.
:::

**Limits**: no very low frequency transmission to deep submarines, no communication buoy, no towed wire antenna.

### 3.4.7 Submarines as seen by the player

| Where | What is shown |
|---|---|
| Card, top | current “Depth”, speed, heading |
| Card, conduct | ordered “Depth” (slider and buttons), current depth (“now {0}”), bottom limit |
| Card, reserves | fuel (gauge), “Battery” as a percentage and as energy |
| Card, doctrine | “Submarine depth” with the state in force (“on”/“off”) and the unit's choice |
| Card, state | “Compartments” diagram with “submerged · {depth}” |

The air-independent reserve is not shown (no submarine in the database has one).

### 3.4.8 Unmanned underwater vehicles

Unmanned underwater vehicles (REMUS, HUGIN and comparable craft) are uncrewed submarines running on a single lithium-ion battery.

**Their battery (estimate).** The power drawn at speed v is a hotel load (computer, navigation, sensors) plus the propulsion power, proportional to the cube of the speed and to the frontal cross-section of the hull (published diameter), with a streamlined hull drag coefficient measured on the REMUS (0.27) and propeller and motor efficiencies (0.5 and 0.85, estimates). The energy comes from the published endurance at the published speed (or from the range divided by the endurance); if the database also publishes the energy, the hotel load is what propulsion leaves over. Without published energy, the hotel load is taken as equal to the propulsion power at the reference speed. The model recovers the announced energy of the REMUS 100 (about 1.1 kWh computed for 1 kWh published, 67 km in 10 hours).

**Economical speed.** Because the hotel load runs even at low speed, there is a speed that minimises energy per kilometre: below it, the electronics consume for nothing; above it, drag prevails. STORM includes it in the vehicle's table (at least a quarter of its maximum speed, to keep steerage way).

:::fiche Unmanned underwater vehicle with a flat battery
**Trigger**: the battery of an unmanned underwater vehicle reaches zero.
**What the unit does**: it stops and rises to the surface through its positive buoyancy, without way on, then drifts downwind at 2 % of the wind speed (estimate from the US Coast Guard leeway measurements; no current in the ocean data) until it reaches land.
**Values**: rate of ascent 0.14 m/s (estimate: buoyancy of about 1 % of weight against the drag of the hull rising flat). From 50 m, about six minutes.
**Setting**: automatic; watch the “Battery” line on the card.
**AI**: identical.
**Log**: no line.
**Limits**: its carrier ship has to come and fetch it (see below).
:::

**Carrier ship.** A drone put aboard a surface ship (scenario key `ship`, “Carrier ship” in the editor) waits there unseen, its battery recharged; the “Launch” order (radial menu, “Underwater drone”) puts it in the water in 15 minutes, and “Recover on board” brings it back to the surface near the ship, where it is taken aboard in 20 minutes (estimates), ship at 5 knots at most and sea state 4 at most.

Unmanned underwater vehicles are not subject to automatic depth: they stay at the depth you give them, below the bottom limit. They carry a **side-scan sonar** (3.5.6): the one in their database entry, otherwise a default model according to their size (high frequency, 50 m on each side, for craft less than 0.5 m in diameter; lower frequency, 150 m on each side, for larger ones).

### 3.4.9 Limits

- Air-independent propulsion is provided for by the engine but absent from the database: air-independent submarines are diesel-electric boats there, which forces them to snorkel more often than in reality.
- No crush depth, emergency blow, bottoming or silent drift on the layer.
- No transient noise when a weapon is launched or a tube is opened.
- A submarine at periscope depth is not visible to radar or to the eye; if it transmits (radar, radio), radar warning receivers hear it. Deeper than 20 m it loses the use of its radar warning receiver (3.3.7).
- No depth constraint is imposed for firing missiles or torpedoes.
- No very low frequency communications and no buoy.
