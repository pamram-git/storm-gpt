## 3.1 Ships: movement, propulsion and sea state

This chapter describes how a surface ship or a submarine accelerates, turns, consumes fuel and slows down in a heavy sea. The rules specific to submarine depth (diving, battery, snorkel, bottom) are in chapter 3.4; they rest on the same model.

### 3.1.1 The propulsion model

Each ship type has one or more **propulsion plants**, each drawing on a reserve:

| Plant | Reserve | Examples |
|---|---|---|
| Diesel, gas turbine, conventional steam | fuel (kg) | frigates, corvettes, tankers; diesels of a conventional submarine |
| Battery-electric propulsion | battery energy | conventional submarine when dived, unmanned underwater vehicle |
| Air-independent propulsion | air-independent reserve | (provided for by the engine, see Limits) |
| Nuclear reactor | unlimited | aircraft carrier Charles de Gaulle, nuclear submarines |

For each plant, a **table** gives, for a few speeds, the rate drawn from the reserve. Between two rows, the rate is interpolated linearly. Below the slowest speed in the table, the rate decreases to 20 % of that first row when stopped: this is the **hotel load** (electricity generation, auxiliaries), which is why a stopped ship still consumes.

**Where the tables come from (database value and estimate).** For a surface ship, the database supplies the installed power, the maximum speed and the published range at its reference speed. STORM derives the power at each speed from the Admiralty law (power proportional to the cube of the speed) and sizes the fuel reserve so that the published range is held exactly at the published speed. The table has four rows: half the reference speed, the reference speed, the mean of the reference speed and the maximum speed, and the maximum speed.

:::conseil
**Order of magnitude of endurance.** Take a frigate for which the database publishes 4,500 nautical miles at 16 kt and a maximum speed of 28 kt.
- At 16 kt: 4,500 nautical miles, by construction.
- At 8 kt (half the reference speed): the rate is eight times lower for a speed two times lower, i.e. about 18,000 nautical miles.
- At 28 kt: the rate is about 5.4 times that at 16 kt, i.e. about 1,470 nautical miles.

A pursuit at full speed therefore costs three times more fuel per nautical mile than an economical transit. Plan your replenishments at sea (3.6) accordingly.
:::

**Choice of plant.** When a vessel has several, the engine takes, in order: the reactor, then fuel, then air-independent propulsion, then the battery — provided that the reserve is not empty and, for a submarine, that the plant works at the current depth (the diesels run only on the surface or at snorkel depth, see 3.4). A surface ship whose reserve is empty no longer has a usable plant: its maximum speed falls to zero and it stops.

:::fiche Consumption and running dry
**Trigger**: automatic, every second of movement.
**What the unit does**: it draws from its reserve the rate in its table at its current speed (hotel load when stopped). Reserve empty: it can no longer move and comes to a halt.
**Values**:

| Quantity | Value | Origin |
|---|---|---|
| Rate at the reference speed | the one that holds the published range | database value |
| Rate at other speeds | cube law of speed, interpolated between 4 points | estimate |
| Rate when stopped | 20 % of the first row | STORM assumption |
| Alert threshold “fuel at threshold” | 20 % of the reserve | STORM assumption |

**Setting**: no setting of its own; you act through the ordered speed (unit card, “Speed” slider, or “Conduct” radial menu: ¼, ½, ¾, max). The “fuel at threshold” automatic stop of time is set in Options (Automatic stops).
**AI**: the AI sends a surface ship below 40 % fuel to replenish at sea (3.6, 3.7).
**Log**: no line in the engagement log. The “To do” window shows “fuel at threshold · {0}”; the automatic stop shows “{0} at fuel threshold”.
**Limits**: no automatic return to port for a ship (unlike aircraft); no replenishment in port. A ship that has run dry stays where it is until a tanker comes to it.
:::

### 3.1.2 Speed and acceleration

A ship does not pass instantly from one speed to another. Its speed follows the order with a first-order lag whose **time constant** grows with its length: 30 s for a 50 m hull, proportional to length, bounded between 30 s and 5 min.

| Hull | Length | Time constant | Time to reach 95 % of the difference |
|---|---|---|---|
| Patrol boat | 30 m | 30 s | ≈ 1 min 30 |
| Frigate | 130 m | 78 s | ≈ 4 min |
| Aircraft carrier | 260 m | 156 s | ≈ 8 min |

The maximum speed available is the smallest of the following values: the maximum speed of the plant in service (at the current depth for a submarine), reduced by the sea state (3.1.4), and the maximum speed that damage leaves to the vessel (3.2).

**Arriving at a point.** When you send a ship to a point (“Go here”), it slows down at the end of the run: its ordered speed is brought down to the remaining distance divided by its time constant (at least 0.5 m/s), so that it stops near the point rather than overshooting it. On arrival, it stops and goes to “waiting”.

### 3.1.3 Turning

A ship turns faster the larger the heading difference (rate proportional to the difference), without ever exceeding the rate allowed by its **minimum turning radius**: 2.5 times its length (tactical diameter of about five lengths), and at least 10 m. The maximum rate is therefore speed ÷ radius: a stopped ship does not turn.

:::conseil
**Example.** A 130 m frigate has a minimum radius of 325 m. At 18 kt (9.3 m/s), it turns at most about 1.6° per second: a reversal of course takes it nearly two minutes. At 6 kt, it needs nearly six. To evade or change course quickly, keep your speed up.
:::

### 3.1.4 Heavy seas

Short hulls lose speed in a heavy sea. A hull of length L loses nothing up to sea state 3 + L/50; beyond that, it loses 15 % of its maximum speed per degree of the Douglas scale, without falling below 30 %.

| Hull | Threshold without loss | Speed kept in sea 5 | in sea 6 | in sea 7 |
|---|---|---|---|---|
| 30 m (patrol boat, fast craft) | 3.6 | 79 % | 64 % | 49 % |
| 60 m (corvette, minehunter) | 4.2 | 88 % | 73 % | 58 % |
| 130 m (frigate) | 5.6 | 100 % | 94 % | 79 % |
| 260 m (aircraft carrier) | 8.2 | 100 % | 100 % | 100 % |

This loss applies to surface ships and to submarines at less than 20 m depth (surface, periscope, snorkel). A deeper submarine is not affected by the swell.

:::fiche Speed loss in heavy seas
**Trigger**: automatic, sea state at the unit's position above the threshold of its hull.
**What the unit does**: its maximum speed is reduced; a higher ordered speed is capped without a message.
**Values**: threshold 3 + length/50; −15 % per degree beyond; floor 30 % (STORM assumptions). Length: database value (50 m if the database does not give it).
**Setting**: automatic. The scenario weather (wind) sets the sea state, with the distance over which the wind raises the sea (fetch) by basin: 250 km in the Baltic, 400 km in the Black Sea, 2,000 km in the open sea (STORM assumptions for the last two).
**AI**: suffered in the same way; the AI does not take the sea into account in its plans.
**Log**: no line.
**Limits**: no effect of the sea on weapon employment, sensor performance (apart from sonar ambient noise) or crew fatigue; no heading imposed by the swell.
:::

### 3.1.5 Movement orders

All ships receive the same orders as other units: “Go here” (right-click on the map or Insert key then click), “Stop”, ordered speed (card or “Conduct” radial menu), heading (−90°, −30°, −10°, +10°, +30°, +90° buttons on the card), patrol or route drawn in the editor, missions (surface patrol, anti-submarine patrol, see 3.6).

:::attention
A movement order (“Go here”, “Stop”, patrol, return) ends whatever the unit was doing as part of naval operations: minelaying in progress, replenishment at sea, dipping sonar station. The automatic evasion of a torpedo (3.1.6) is also a movement order and interrupts these tasks.
:::

### 3.1.6 Torpedo evasion

:::fiche Torpedo evasion
**Trigger**: an enemy torpedo guided onto the unit (surface ship or submarine) is less than 6 km away. Tested once per second.
**What the unit does**: it heads at full speed for a point 10 km away on the side opposite the torpedo. Its acoustic decoys, if it has any, are released automatically and separately. Each torpedo triggers the evasion only once.
**Values**: alert distance 6 km; escape run 10 km (STORM assumptions).
**Setting**: side reflexes. The unit card shows “Reflexes: on (missile and torpedo evasion, home when out of rounds, smoke)” or “off for the side”.
**AI**: same rules for AI units.
**Log**: the release of a decoy appears in the form “{0} releases an acoustic decoy”. The escape itself is not logged.
**Limits**: the alert does not depend on detection of the torpedo by the unit's sensors (the crew is assumed to hear it). The evasion interrupts minelaying, a replenishment or a dipping station. After the escape run, the unit stops; its mission, if it has one, takes it up again.
:::

### 3.1.7 Limits

- No grounding and no collision with the coast or between ships; the draught of a surface ship is used only for triggering mines (3.5).
- The propulsion tables are smoothed (cube law): they reproduce neither the steps of a combined propulsion plant (diesel then turbine) nor the loss of a shaft line.
- Current and wind drift are not modelled.
- Air-independent propulsion exists in the engine, but the current database gives it for no submarine: the air-independent submarines in the database (Gotland, Type 212A, A26, S-80 Plus, Type 214…) are simulated as diesel-electric boats (battery and snorkel).
