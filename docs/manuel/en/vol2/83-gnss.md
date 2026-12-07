## 8.3 Satellite navigation (GNSS)

Satellite-guided weapons, drones and ships depend on GPS, GLONASS or Galileo. STORM simulates their background quality and their jamming with **deliberately simple simulation rules**: this is not a radio-electrical simulation of the signals, but an approximation that reproduces the observed effects (less precise weapons, drifting drones, spoofed positions).

This whole subchapter assumes the **space domain is enabled** (Options › Realism › “Space (satellites)”, or the editor's General tab). With the space domain disabled, satellite navigation is perfect everywhere and GNSS jammers have no effect.

### 8.3.1 Background quality

Each side uses the navigation constellations the scenario gives it (for example GPS and Galileo for the blue side, GLONASS for the red side in the Baltic scenarios). Their orbits are computed like those of the other satellites.

| Rule | Value |
|---|---|
| Recomputation | every minute of simulated time |
| Grid | 2° cells around the theatre's reference point, over ±8° in latitude and ±12° in longitude; beyond, the edge cell |
| Satellites counted | those of the side more than 10° above the horizon, at the centre of the cell |
| **good** | 6 satellites or more |
| **moderate** | 4 or 5 satellites |
| **poor** | fewer than 4: no satellite fix |

With a full constellation, quality is good almost everywhere and almost all the time. A reduced constellation (for example after anti-satellite fire) brings out coverage gaps that move with the orbits.

### 8.3.2 Jammers and zones

A **GNSS jammer** (database value) has two maximum radii: one against receivers on the ground and at sea, the other, larger, against airborne receivers (an aircraft sees the jammer from further away). Some jammers **spoof**: they shift the position computed by receivers by a published distance.

The scenario can also draw **jamming zones** (centre, ground radius, airborne radius, possible spoofing offset), and enable the **Kaliningrad background jamming**: 150 km on the ground, 400 km airborne, without spoofing (orders of magnitude of the disruptions publicly reported around the enclave).

**Intensity.** The intensity of a source, from 0 to 1, is **full up to one third of its radius**, then decreases linearly to zero at the maximum radius. At a given point, the strongest source counts.

| Distance from the jammer (30 km radius) | Intensity |
|---|---|
| 0 to 10 km | 1 |
| 15 km | 0.75 |
| 20 km | 0.5 |
| 25 km | 0.25 |
| 30 km and beyond | 0 |

**No side.** A GNSS jammer hampers all receivers in its zone, **yours included**, just as real jammers also hamper their own users.

Active sources are surveyed every 10 s.

### 8.3.3 Degradation

For each receiver, STORM computes a **degradation** from 0 to 1:

degradation = max(jamming intensity, quality term) × (1 − 0.25 × resistance)

| Element | Value |
|---|---|
| Quality term | 0 if good, 0.25 if moderate, 1 if poor |
| Jamming resistance of a weapon | 0 to 3 (database value: adaptive antennas, inertial coupling); 0 for drones and ships |
| Airborne receiver | intensity computed with the “airborne” radius |
| Receiver on the ground or at sea | intensity computed with the “ground” radius |

### 8.3.4 Effects

:::fiche Satellite-guided weapon under jamming
**Trigger**: on the arrival of a satellite-guided weapon (bomb, shell, rocket, missile) at a surface or ground target, when the degradation at the point of impact is not zero.
**What the unit does**: the weapon's accuracy slides from its published circular error probable towards that of its inertial unit alone, in proportion to the degradation. The inertial unit gives 30 m of circular error probable per 100 s of flight (never better than the published accuracy). For a missile, the guidance noise is multiplied in the same ratio. **Under spoofing**, a missile also flies towards a false point, shifted by the spoofing offset reduced by a quarter per resistance point, multiplied by a share drawn at random for each munition.
**Values**: 30 m per 100 s of flight (public JDAM data sheet: 5 m with GPS, 30 m in inertial only for less than 100 s); 5 m default accuracy for a satellite-guided weapon that publishes none.
**Setting**: through your choices of targets and weapons; prefer weapons with terminal guidance (laser, imaging) in jammed zones.
**AI**: identical; the AI adds one aircraft to a strike targeting a full jamming zone with satellite-guided weapons (8.3.5).
**Log**: no line of its own; the more scattered impacts can be read in the Engagement log.
**Limits**: no effect on air-to-air weapons; jamming is evaluated at the point of impact only; spoofing affects only missiles.
:::

| Example: bomb with 5 m published accuracy, 60 s of flight | Accuracy at impact |
|---|---|
| No jamming, good quality | 5 m |
| Moderate quality (degradation 0.25) | 8.25 m |
| Half jamming (0.5) | 11.5 m |
| Full jamming (1) | 18 m |
| Full jamming, resistance 2 (0.5) | 11.5 m |

:::fiche Inertial navigation of a drone or ship
**Trigger**: every 10 s, for each drone in flight and each surface ship whose degradation reaches **0.5**.
**What the unit does**: it navigates on inertia: it is displaced by 1 % of the distance covered during the interval, multiplied by the degradation, always in the same direction (drawn once for each unit). It therefore drifts gradually off its route without knowing it. Once back under the satellites, it rejoins its route by itself.
**Values**: threshold 0.5; drift 1 % of the distance covered (STORM assumptions, generic for all drones and ships).
**Setting**: none; avoid known jammed zones (“Jamming (GNSS and satellites)” layer).
**AI**: identical; the AI keeps its drones out of missions targeting an area it knows to be jammed.
**Log**: “{unit}: no satellite fix, inertial navigation”; “{unit}: satellite fix regained”. Unit card, “GNSS” line: “good”, “moderate (reduced accuracy)”, “jammed”, “lost: inertial navigation”.
**Limits**: piloted aircraft, land vehicles and submarines do not drift; the drift does not depend on the quality of the inertial unit; no position update from relief or a landmark.
:::

:::fiche Spoofing of a drone or ship
**Trigger**: every 10 s, for a drone in flight or a surface ship located where a spoofing source reaches an intensity of at least 0.5.
**What the unit does**: as long as its crew (or its operator) has not noticed, it is **dragged** in a direction specific to the source, at 10 % of its speed, up to the spoofing offset. At each check, there is a chance of noticing: 20 % per minute for a drone, **50 % per minute for a ship** (it has a second source of position, its navigation radar). Once the spoofing is noticed, the unit navigates on inertia like a jammed unit.
**Values**: 10 % of the speed; 20 % and 50 % per minute (STORM assumptions).
**Setting**: none.
**AI**: identical.
**Log**: “{unit}: doubtful position (GNSS spoofing noticed), inertial navigation”. Unit card: “jammed” as long as the spoofing is not noticed (“spoofed (not noticed)” only on the card of an enemy unit, in Ares mode), then “doubtful position (spoofing noticed)”.
**Limits**: spoofing does not lead the unit to a point chosen by the opponent, only in a direction; it does not affect piloted aircraft.
:::

:::attention
As long as the spoofing has not been noticed, **your** unit card does not show it: it displays “jammed” (the spoofing source also jams), as the crew would see it. The “spoofed (not noticed)” state appears only on the card of an **enemy** unit in Ares mode (View menu), an umpire's view reserved for checking and debriefing.
:::

**Communications satellites.** Military satellite terminals depend on the coverage of the side's communications satellites, computed on the same grid (8.0.4).

### 8.3.5 The AI and GNSS

:::fiche GNSS jammer (AI)
**Trigger**: each AI commander cycle, for each reachable unit carrying a GNSS jammer.
**What the unit does**: the AI switches it on as long as an enemy contact is known within 1.5 times its “airborne” radius (aircraft, drones, munitions, or forces that could call in guided fire), and switches it off when there is none left. As the jammer also hampers its own side, it leaves it off while its own drones are flying within that radius or its own strikes are operating there, unless the threat is airborne (an air contact within the 1.5-times radius).
**Values**: 1.5 times the airborne radius (STORM assumption).
**Setting**: not applicable.
**AI**: this is an AI behaviour. Reminder: as the jamming button is shared, the AI at the same time switches on the unit's other jammers.
**Log**: AI decisions window: “GNSS jammer switched on: enemy contact within {km} km.”; “GNSS jammer switched off: no enemy contact within {km} km left (it would also hamper our forces).”; “GNSS jammer switched off: our drones or strikes operate within {km} km, with no airborne threat.”
**Limits**: the AI reasons only on the contacts in its picture.
:::

**Mission planning.** The AI knows only the jamming you could know: the scenario's zones, its own jammers switched on and the enemy jammers switched on that it holds as contacts (a jammer radiates and gets located). With this knowledge:

- it **keeps its drones out** of a mission targeting an area where known jamming reaches 0.5 airborne: “Mission {name}: jammed zone, drones kept out.”;
- it **adds one aircraft** to a strike or suppression of defences targeting a full jamming zone, if its aircraft carry satellite-guided weapons: “Mission {name}: full jamming zone, one more aircraft (satellite-guided weapons less precise).”

### 8.3.6 What you see

| Where | What is shown |
|---|---|
| Unit card, “GNSS” line | “good” (only for drones and ships, which navigate by satellite), “moderate (reduced accuracy)”, “jammed” (the unit is in a jamming zone), “lost: inertial navigation” (also when background quality is poor), “doubtful position (spoofing noticed)”; “spoofed (not noticed)” on the card of an enemy unit, in Ares mode |
| “Jamming (GNSS and satellites)” layer (“GNSS” button) | known jamming zones: full effect (dark), ground radius (light), airborne radius (dashed); cells of moderate (orange) and poor (red) quality for your side; violet outline and ring for satellite link jamming |
| Log | losses and recoveries of the satellite fix, spoofing noticed, satellite links cut and restored |

### 8.3.7 Limits

- A simplified approximation, not a simulation of the signals: no jamming-to-signal ratio, no received power, no terrain masking between the jammer and the receiver.
- “Moderate” quality affects only guided weapons; it does not change the position of units.
- Only drones and surface ships drift; piloted aircraft and land vehicles navigate perfectly.
- A single drift direction per unit and a single spoofing direction per source.
- The quality and coverage grids are coarse (2° cells).
