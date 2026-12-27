## 3.3 Sonar and underwater acoustics

Underwater, almost everything comes down to sound. STORM computes each sonar detection with the **sonar equation**, with propagation drawn from the real sea of the theatre and month, the ambient noise of the sea state, the self-noise of the platform and the radiated noise of the target. This chapter explains these ingredients and what you can make of them.

### 3.3.1 The sonar equation

Each second in which the sonar sweeps, the engine computes a **signal excess** (in dB):

- **passive sonar**: level radiated by the target − propagation loss − (noise − array gain) − recognition threshold;
- **active sonar**: source level − 2 × propagation loss + target strength − (noise in the receiver band − array gain) − recognition threshold.

The signal excess is converted into a probability of detection by an S-curve that represents the fluctuations of the medium (about 6 dB):

| Signal excess | Probability of detection per sweep |
|---|---|
| −7 dB | ≈ 10 % |
| 0 dB | 50 % |
| +7 dB | ≈ 90 % |
| +15 dB | ≈ 99 % |

A random draw decides the detection. Passive sonar gives only a **bearing**; active sonar gives a **position**. Classification of the contact follows the rule common to all sensors: it is classified after three detections, whatever the sensor (see 5.4.5).

Passive sonar tests several frequency bands and keeps the best one: very low frequencies (200 Hz), low (3 kHz), medium (7.5 kHz), high (20 kHz). Each array type listens only in certain bands (3.3.4).

### 3.3.2 Propagation in the real sea

**The calculation.** Propagation loss is computed by ray tracing on the sound speed profile: a fan of 121 rays from −60° to +60° leaves the source, bends according to Snell's law in each water layer, reflects at the surface (loss increasing with sea state) and on the bottom (silty sand bottom: almost nothing is lost below the critical angle of about 25°, a great deal beyond it). Absorption follows Thorp's formula: negligible at 200 Hz, about 1 dB/km at 10 kHz.

**What this produces.** Without any special rule, the calculation brings out the known phenomena:
- **in isothermal shallow water**, sound propagates between spherical and cylindrical spreading: about 60 dB of loss at 1 km, markedly less than spherical spreading (86 dB) at 20 km;
- **in summer**, warm, fast surface water over a cold layer bends sound downwards: a source below the layer is poorly heard by a receiver near the surface, whereas a receiver at the same depth as the source hears it far away. This is the **shadow zone** of hull sonars;
- **in winter**, water mixed down to the bottom offers no layer: hiding at depth is pointless.

**The data used.**

| Element | Rule |
|---|---|
| Profile | the one at the midpoint of the path between the emitter and the target, assumed valid over the whole path |
| Grid | 0.25° (about 25 km) |
| Season | four seasons each represented by one month: winter (December to February, January profile), spring (March to May, April), summer (June to August, July), autumn (September to November, October) |
| Depths | source and receiver in 10 m steps, brought back above the bottom |
| Sea state | tables for states 0, 3 and 6, interpolated between them |
| Range | tables up to 60 km; beyond that, an additional 20 log of distance |

The tables are precomputed when the scenario loads (loading screen “Ocean and sonar tables”): no propagation is computed during the simulation.

:::attention
Propagation uses the season, not the exact month: a scenario on 28 February uses the January profile, a scenario on 1 March the April one. The choice of submarine depth (3.4), on the other hand, reads the layer for the exact month.
:::

**The layer.** STORM calls layer depth the depth, searched for in the first 400 metres, at which the speed of sound is greatest. There is no layer if this maximum is at the surface (sound speed decreasing from the surface down), shallower than 5 m, or if it touches the bottom (water mixed down to the bottom). Below the layer, sound bends downwards and away from hull sonars placed above.

### 3.3.3 Noise

**Ambient noise.** It adds together:
- wind noise, according to the sea state (Knudsen curves: 44.5 dB at 1 kHz in a calm sea, 64.5 in sea 3, 70 in sea 6, decreasing by 17 dB per decade above 1 kHz, roughly flat below 500 Hz);
- shipping noise below 1 kHz, by basin (Wenz curves): 75 dB at 100 Hz in the Baltic (heavy traffic), 70 dB in the Black Sea, 65 dB in the open sea (STORM assumptions for the last two), decreasing by 20 dB per decade.

The sea state used is that at the midpoint of the path. A rough sea makes all passive sonars deafer, especially at medium and high frequencies.

**Platform self-noise.** It is added to the ambient noise:

| Array | Self-noise (spectrum level) | Effect of speed |
|---|---|---|
| Hull or bow (ship or submarine) | 55 dB at 5 kt | + 20 log(speed/5 kt) above 5 kt |
| Towed array | 45 dB | none |
| Variable-depth array | 48 dB | none |
| Dipping sonar | 40 dB | none |
| Fixed array | 40 dB | none |

:::conseil
**Listening means slowing down.** A frigate patrolling at 10 kt adds 6 dB to its hull self-noise; at 20 kt, 12 dB. An anti-submarine patrol advances at about 10 kt (3.6); for fine listening on the hull sonar, slow down further. The towed array is not penalised by speed in STORM.
:::

### 3.3.4 The arrays

The sonar characteristics that the database does not publish (array gain, recognition thresholds) come from templates by type, drawn from the orders of magnitude in textbooks (estimates). The source level of an active sonar is a database value when published, otherwise 220 dB (middle of the range of medium-frequency hull sonars) for a hull sonar and 217 dB for a dipping sonar (about 18 dB less than a surface ship sonar, according to the US Navy). The maximum range is a ceiling (database value, otherwise 30 km for a hull or dipping array, 60 km for a towed array); below it, physics decides.

| Type | Bands listened to | Active band | Array gain | Passive / active threshold | Array depth |
|---|---|---|---|---|---|
| Hull, bow, submarine | low and medium | medium (7.5 kHz) | 18 dB | 6 / 12 dB | 5 m under a ship; submarine's depth |
| Towed (passive) | very low and low | — | 20 dB | 0 dB | published (at most 120 m), otherwise 60 m |
| Variable depth | low and medium | medium | 18 dB | 3 / 10 dB | published (at most 150 m), otherwise 50 m |
| Dipping (helicopter) | medium and high | medium | 15 dB | 6 / 12 dB | published (at most 150 m), otherwise 50 m |
| Fixed | very low and low | — | 25 dB | 0 dB | 80 m |

Each active hull or dipping sonar in the database comes with its listening mode, which appears as a second sensor “(listening)”. The current database contains neither a variable-depth array nor a fixed array; the engine can simulate them if a scenario introduces them.

The array is always brought back above the bottom: in 40 m of water, a towed array set to 60 m listens at 39.5 m.

:::fiche Passive listening
**Trigger**: permanent for any passive sonar of a ship, a submarine, or a helicopter that is dipping; at the sensor's sweep rate.
**What the unit does**: it computes the signal excess in each band it listens to against enemy ships and submarines within range, and may obtain a bearing. Successive bearings feed the target motion analysis of the tactical plot: the position of a passive contact becomes more precise only if several sensors take bearings on it or if the observer manoeuvres.
**Values**: see the tables in 3.3.3 and 3.3.4; bearing accuracy: database value, bounded between 1° and 5° (2° by default).
**Setting**: none. Passive sensors are never switched off by emission control.
**AI**: identical.
**Log**: no line; the contact appears in the Contacts window, with “bearing {0}° only: position unknown, the observer must manoeuvre” as long as the position is not resolved.
**Limits**: no tonal lines, no spectral analysis allowing the target to be classified; no convergence zones (propagation beyond 60 km approximated).
:::

:::fiche Active transmission
**Trigger**: an active sonar switched on. Active sonars work only at the “all active” emission level.
**What the unit does**: it obtains a position (and not just a bearing) of the ships and submarines whose echo exceeds the noise in the receiver band. Target strength depends on the aspect presented (bow, beam, stern).
**Values**: source level (database value, otherwise 220 dB, 217 dB for a dipping sonar); receiver band of 500 Hz; target strength (database value by aspect).
**Setting**: emission control of the unit, its formation, its mission or the side (“Doctrine and ROE” window, “Emissions” line of the card): “silent”, “navigation”, “radars”, “all active”. By default, ships are on “radars” (active sonar off) and submarines on “silent”.
**AI**: the AI follows the same emission levels.
**Log**: no line.
**Reverberation**: the echo is compared with the noise **and** with the reverberation of the same pulse off the floor (floor shallower than 200 m) or the surface: in shallow water such as the Baltic an active sonar is limited by it at long range, and a stronger pulse gains less there than in deep water.
**Interception**: the pings of an active sonar carry much farther than their echo (one-way loss): any enemy passive sonar in range that listens in the pulse's band (or a nearby band, with a 15 dB loss) takes a bearing on the emitter. Pinging gives you away. The same goes for a helicopter's dipping sonar while it is lowered (low hover) and pinging: the helicopter is then located by the pulse of its transducer, not by its noise.
**Limits**: a ship deprived of power switches off its active sonars; the pings of a dipping sonar are not intercepted.
:::

### 3.3.5 Radiated noise of submarines

The database publishes no radiated noise level for submarines or underwater drones. STORM **estimates** it according to the propulsion plant in service, the speed and, for a nuclear boat, the generation and depth:

- a **machinery floor**, which does not depend on speed;
- a **propeller and flow noise** that grows as the fifth power of speed and equals the floor on battery at 5.9 kt;
- a decrease of 20 dB per frequency decade (Miasnikov model after Urick), the same level on all aspects.

| Plant in service | Floor at 1 kHz | At 200 Hz | Comment |
|---|---|---|---|
| Battery (or air-independent) | 90 dB | 104 dB | quiet conventional submarine of the 1980s |
| Diesels (surface, snorkel) | 110 dB | 124 dB | “acoustically very noisy”: +20 dB, order of magnitude |
| Nuclear reactor, older generation | 109.5 dB | 123.5 dB | entered service before 1980 |
| Nuclear reactor, intermediate generation | 99.5 dB | 113.5 dB | entered service 1980 to 1996 |
| Nuclear reactor, recent generation | 89.5 dB | 103.5 dB | entered service from 1997 |

| Speed | Excess over the floor (battery) |
|---|---|
| 3 kt | + 0.1 dB |
| 5.9 kt | + 3 dB |
| 8 kt | + 7.5 dB |
| 12 kt | + 15 dB |

**Nuclear submarines.** The reactor and its coolant pumps run at all times; the floor depends on the acoustic generation of the class, derived from its year of entry into service (unknown year: intermediate generation). The three levels are 10 dB apart, within the span of Miasnikov's “noisy”, “quiet” and “very quiet” models (1994). Examples: Rubis, Trafalgar, Akula, improved Los Angeles in the intermediate generation; Triomphant, Astute, Suffren, Virginia, Seawolf, Yasen, Borei in the recent generation.

**Cavitation (nuclear submarines).** Above an inception speed, the propeller cavitates and the radiated noise rises by 15 dB on every band, progressively over 1.5 kt. The inception speed grows with depth as the square root of the static pressure: v_c = v_c0 × √(1 + depth / 10.3 m).

| Generation | v_c0 (surface) | At 18 m | At 100 m | At 300 m |
|---|---|---|---|---|
| Older | 4 kt | 6.6 kt | 13.1 kt | 22.0 kt |
| Intermediate | 6 kt | 9.9 kt | 19.6 kt | 32.9 kt |
| Recent | 8 kt | 13.3 kt | 26.2 kt | 43.9 kt |

A nuclear submarine that wants to stay quiet at high speed therefore goes deep: the same speed, inaudible at 300 m, can give it away near the surface. Conventional submarines (battery, air-independent, diesels) have no cavitation term.

**Underwater drones.** An underwater drone (electric motor, small propeller) radiates a noise that depends on its length L and speed v: 85 dB at 1 kHz for a 1 m vehicle at 3 kt (5 dB under the floor of a conventional submarine on battery), + 10 log L (in metres), + 50 log (v / 3 kt), with the same frequency slope. Below 1 kt it keeps the 1 kt level; at rest it is silent. A 1.6 m drone at 3 kt is heard by a towed array only at short range: a one-in-two chance at about 500 to 800 m in an isothermal-water test.

:::conseil
**Orders of magnitude.** A conventional submarine on battery at 4 kt, listened for by a towed array in sea 3 in the Baltic, is heard with a one-in-two chance only at a few hundred metres: shipping and wind mask its noise. The same boat at snorkel depth gains some twenty decibels and becomes audible at several kilometres. A nuclear submarine at low speed lies between the two, the closer to the battery boat the more recent its generation: at 5 kt and 100 m, in an isothermal-water test, a towed array hears it with a one-in-two chance at about 20 km (older generation), 5 km (intermediate) or 1 km (recent). For a submarine, stealth depends first on the plant that is running, then on speed.
:::

Surface ships keep the radiated noise of their database entry (database estimate from a ship noise model): a towed array typically hears a warship at 30–40 km.

### 3.3.6 Airborne sonars

:::fiche Dipping sonar
**Trigger**: a helicopter carrying a dipping sonar receives the order “Dip the sonar here” (right-click on the map, with only the helicopter selected) or an AI dipping station.
**What the unit does**: it flies to the point at full speed; within 300 m, it stops and descends to 30 m. Its sonar (active and listening) works only as long as it is in a low hover: below 150 m height and below 2.5 m/s. It stays on station until the next order.
**Values**:

| Quantity | Value |
|---|---|
| Stopping distance at the point | 300 m (STORM assumption) |
| Dipping height | 30 m (STORM assumption) |
| Operating conditions | height ≤ 150 m, speed < 2.5 m/s (STORM assumptions) |
| Array depth | database value (at most 150 m), otherwise 50 m |

**Setting**: manual order; the card shows “Dipping sonar: lowered” or “raised”. The active part follows emission control (“all active”).
**AI**: the AI has up to two helicopters dip around each anti-submarine patrol (3.6, 3.7).
**Log**: “Helicopter sent to dip its sonar” (notification when the order is given).
**Limits**: no delay for lowering or raising the dome; no specific consumption for hovering beyond the flight model; any other movement order ends the dipping.
:::

**Sonobuoys** are not modelled as sensors (they exist only as a means of communication), nor is **magnetic anomaly detection**. Maritime patrol aircraft therefore detect a dived submarine only through other units.

### 3.3.7 What other sensors see of a submarine

A submarine at more than 2 m depth is an **underwater** object: radars, optics and infrared do not see it, even at periscope or snorkel depth. Only sonars detect it, with one exception: at 20 m or less (masts raised), a submarine **that transmits** (radar, radio) is heard by enemy radar warning receivers.

Conversely, a submarine at 20 m or less uses its radars, its optics and its radar warning receivers (mast raised, 2 m above the water for the horizon). Deeper, it keeps only its sonars: no radar, no radar warning receiver, no radio.

### 3.3.8 Side-scan sonar

Side-scan sonar, carried by unmanned underwater vehicles, searches only for **mines laid on the bottom**; it never detects units. Its operation is described with mine warfare (3.5.6).

### 3.3.9 Limits

- Single profile (midpoint of the path): no front, no change of water mass along the path.
- Silty sand bottom everywhere: no rocky or muddy bottom for propagation.
- Simplified reverberation (one scattering strength for the floor, one for the surface); no interception of the pings of a dipping sonar.
- No classification by sonar alone (no tonal signature).
- No sonobuoys and no magnetic detection.
- The array templates are estimates by type, not the characteristics of each equipment item.
- No flow noise on the towed array and no towing speed limit.
