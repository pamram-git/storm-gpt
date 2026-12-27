## 7.2 Imagery and Listening

Space intelligence comes in two forms in STORM:

- **imagery** (optical and radar satellites) only works on **request**: you designate an area, STORM selects the satellite and pass, the view is captured, then the product reaches you after a delay;
- **electronic listening** and **ocean surveillance** work **autonomously** on every pass, without requests.

In both cases, the result is a **product**: a photograph of the situation at a given moment, which ages over time. Its objects do not enter your tactical picture; they remain on the map and in the Space Product window.

### 7.2.1 Requesting an Image Capture

Requests are made in the **Intelligence** tab of the Space window (**Windows › Space (satellites)**).

:::fiche Image Capture Request
**Trigger**: You, from the Intelligence tab.
**What the unit does**: 
1. Choose the **priority**: *Urgent*, *Priority* (default choice), or *Routine*. This sets the product delay and service order among your requests.
2. Click **Designate area on the map…**, then click at the center of the area and drag to set its radius; a single click yields 5 km. Esc cancels.
3. The request is sent immediately: STORM schedules it (7.2.2) and displays the expected satellite and time.
A pending request can be **cancelled** (Cancel button on its line); other faction requests are then rescheduled.
**Values**: 
- radius from 0.5 to 50 km (as the engine), 5 km for a single click; the AI asks for 10 km;
- product delay after capture: 15 min (urgent), 1 h (priority), 4 h (routine) (STORM assumptions);
- first possible capture 2 min after request, time for the task to upload to the satellite;
- request lifespan: 24 h (STORM assumptions).
**Adjustment**: Intelligence tab of the Space window. **Options › Realism › Space product delay**: “per priority” (default) or “none” (product arrives immediately upon capture, regardless of priority; setting applies to next simulation).
**AI**: Makes its own requests, at “Priority” level and 10 km radius (7.6.3).
**Log**: 
- “Image capture request n° {0} sent”;
- “Request refused: faction has no imagery satellite”;
- in the request list: “Scheduled: {0} at {1} UTC”, followed by “(night, infrared)” for a night view; “Waiting for a free satellite”; “Refused: no satellite sees the area within 24 h”; “Abandoned: not serviced within 24 h”; “Cancelled”; “Product n° {0} received: click to open”.
**Limits**: The area is a circle; you cannot request a strip or route. You cannot choose the satellite: STORM takes the first suitable one.
:::

### 7.2.2 Planning and Quotas

:::fiche Scheduling Image Captures
**Trigger**: Whenever a faction request is created or cancelled, and whenever a capture is lost (clouds, laser, jamming).
**What the unit does**: STORM reprocesses **all** faction pending requests, sorts them by priority then age, and assigns to each, in that order, the **first available pass** of a faction imagery satellite that:
- climbs high enough above the area center: **45°** for an optical satellite, **35°** for a radar satellite;
- still has a **free view** on that pass;
- at night, for an optical satellite, possesses an **infrared channel**.
The view is captured at the **zenith** of the pass. An urgent request made after a routine request can therefore steal the last view of a routine pass: the routine request slides to the next pass.
If no faction satellite can see the area before the request expires, it is **refused** immediately. If passes exist but all their views are full, it stays **waiting for a free satellite**, then is abandoned after 24 h.
**Values**: **3 views per pass** for an optical satellite (an agile satellite points at three scenes), **2 views** for a radar satellite; minimum elevations of 45° (optical, i.e., ~40° off-nadir at 500–800 km altitude) and 35° (radar) (STORM assumptions). Night begins when the sun dips below the horizon at the area center.
**Adjustment**: Request priority.
**AI**: AI requests are scheduled using the same rules, with its own satellites.
**Log**: “Image capture request {0} refused: no faction satellite sees the area within 24 h”; “Image capture request {0} abandoned: not serviced within 24 h”.
**Limits**: The quota is counted per satellite revolution; it depends neither on the distance between scenes nor on the satellite slew time. A radar satellite is unaffected by night; an optical satellite without an IR channel only serves during daytime.
:::

:::conseil
With a single optical satellite and many requests, quotas fill quickly. Group your objectives: a single 15 km zone covering three adjacent positions consumes one view, while three 5 km zones consume three. But the scene never exceeds the satellite's half-swath (7.2.3).
:::

### 7.2.3 Image Acquisition

:::fiche Image Capture
**Trigger**: Scheduled time for a request is reached (checked every 10 s).
**What the unit does**: The satellite sights the scene in this order:
1. **Clouds**: If cloud cover at the area center exceeds 50% of the sky, an optical view is spoiled, IR included. The request reschedules to the next pass (7.2.2). Radar is never hindered.
2. **Counter-space**: A hostile dazzler or jammer can spoil the view (7.5). The request reschedules.
3. **Ground stations**: If the faction has zero operational ground stations, the view is captured but lost; the request is closed.
4. Otherwise, the view is captured: the **scene** is the requested circle, reduced if necessary to the satellite's half-swath; the **resolution** is the satellite's day resolution, or its night IR resolution.
**Values**: Cloud threshold: more than 50% (STORM assumption); day/night resolution, swath: database data. For example, per the database, a CSO satellite sees at 0.35 m by day and 2.2 m by night via its IR channel.
**Adjustment**: Automatic.
**AI**: Same rules.
**Log**: 
- “Image capture of {0} done (request {1}): product n° {2} expected at {3} UTC”;
- “Image capture of {0} spoiled by clouds (request {1}): new attempt on next pass”; the request line counts “{0} image(s) spoiled by clouds”;
- “Image capture of {0} lost: no remaining ground station to receive it (request {1})”.
**Limits**: Clouds are read only at the area center and at the instant of capture. No haze, smoke, or solar angle: by day, illumination is always good.
:::

:::attention
An area requested larger than the satellite's half-swath is only viewed at its center. The Space Product window indicates this: “covered radius {0} km (requested {1} km)”.
:::

### 7.2.4 What the Image Shows

The image only shows **enemy factions'** units present in the scene at the capture instant: ground units, surface ships, and **aircraft on the ground**. A flying aircraft or submerged submarine is never shown.

Each object is evaluated based on the number of pixels covering its **critical dimension**: 3.5 m for a vehicle, 10 m for a ship or ground aircraft. The pixel count is that dimension divided by the resolution; a radar image reads **1.5 times coarser** than an optical image.

| Pixels on critical dimension | Level | What is displayed |
|---|---|---|
| less than 1 | unseen | nothing |
| 1 to less than 3 | **detected** | an object (vehicle, ship, ground aircraft) |
| 3 to less than 7 | **recognized** | its class (tank, truck, ship…) |
| 7 and more | **identified** | its exact type |

These thresholds are calibrated to the civil imagery interpretability scale (NIIRS): a vehicle is detected starting at ~3.5 m resolution, a tank distinguished from a truck at ~1.2 m, its type identified at ~0.5 m (STORM assumptions).

| Required resolution | Vehicle (optical) | Vehicle (radar) | Ship, ground aircraft (optical) | Ship, ground aircraft (radar) |
|---|---|---|---|---|
| detect | 3.5 m | 2.3 m | 10 m | 6.7 m |
| recognize | 1.17 m | 0.78 m | 3.3 m | 2.2 m |
| identify | 0.5 m | 0.33 m | 1.43 m | 0.95 m |

:::fiche Image Interpretation
**Trigger**: Successful capture.
**What the unit does**: For each enemy unit in the scene:
1. Calculate level based on pixels (table above);
2. On a **radar** image, a **moving object** (>1 m/s) is only detected, regardless of resolution: its echo is smeared;
3. A vehicle **under trees** escapes the image with an 80% chance in day optical, 50% in night IR and radar;
4. Position is given with an error equal to 5 m plus 20× the resolution (radius at ~2σ).
**Values**: Critical dimensions 3.5 m and 10 m; thresholds 1, 3, and 7 pixels; radar factor 1.5; motion threshold 1 m/s; masking chances 80% and 50%; error of 5 m + 20×resolution, i.e., ~12 m for 0.35 m resolution and 65 m for 3 m (STORM assumptions). Forest cover comes from the terrain occupation dataset loaded with theater data.
**Adjustment**: Automatic.
**AI**: AI reads its products like you (7.6.4).
**Log**: Space Product window summarizes “{0} detected, {1} recognized, {2} identified” and lists each object (level, position, error, “moving”).
**Limits**: No decoys, no camouflage or netting, no distinction between a vehicle and its trailer; a unit is a single object regardless of its real size. Buildings and facilities are not analyzed as such.
:::

### 7.2.5 The Product

The product arrives after its delay (7.2.1), extended by 2 h if part of the faction's ground stations are out of action (7.5) or if a hostile cyber operation targets its space products.

- The log announces it: “Space product n° {0} received ({1}): {2} object(s) detected”.
- On the map, the scene is a **sand-coloured circle** and objects are **dots**: cyan for detected, amber recognized, red identified. Pending requests are dashed sand-coloured circles.
- Clicking an object, or the product line in the Intelligence tab, opens the **Space Product** window: sensor, capture time, scene (covered and requested radius), resolution, satellite elevation, cloud cover, results, object list, and a **composite image** of the scene.

The composite image is generated by STORM from map data, blurred to the capture resolution: gray and grainy for radar, "hot" objects in white for night IR. It follows the current season and snow conditions (plowed fields in autumn, bare in winter, white ground in snowy weather). It is an illustration: only the object list is authoritative.

:::attention
A 4-hour routine product shows where the enemy **was** 4 hours ago. Always check the capture time, not the reception time, and account for the speed of what you are hunting.
:::

### 7.2.6 Electronic Listening

Electronic listening satellites (CERES or Lotos-S1 in the database, for example) require no requests.

:::fiche Satellite Electronic Listening
**Trigger**: The **middle** of every pass over the theater of a listening satellite (or ocean surveillance, 7.2.7) of your faction.
**What the unit does**: At that instant, the satellite listens to all enemy units that see it at more than **5°** above their horizon and that are **transmitting**:
- radars on and radar jammers on;
- radios and tactical data links transmitting, except during radio silence (wired links do not radiate; discreet, low-probability-of-interception radios are heavily attenuated);
- communications jammers, GNSS jammers and satellite link jammers on (for the latter, with no published figure, STORM takes 1 kW radiated in the X band, STORM assumption).
For each unit, STORM computes the link budget of its strongest emitter: power, antenna gain, frequency, distance to satellite. A radar focuses its main beam up to 30° above the horizon: a higher satellite in its sky only hears its **secondary lobes**, 25 dB weaker; a satellite outside the radar's scanned sector loses another 30 dB.
The emitter is heard with a probability that grows from 0 to 1 as the signal crosses from 3 dB below the receiver threshold to 3 dB above. It is then localized within **10 km** at threshold, more finely when the signal is strong, **1 km** at best.
A radar-type emitter is **recognized**: the platform type carrying it is shown (“radar (…)”). A radio is only **detected** (“radio emitter”).
**Values**: Receiver of 20 dBi above 500 MHz, 6 dBi below; sensitivity −100 dBm; minimum elevation 5°; secondary lobes at −25 dB above 30°; −30 dB out-of-sector; localization from 10 km to 1 km, divided by the square root of the signal-to-threshold ratio (estimates: these satellites' receivers are unpublished). Product delivered at "priority" delay (1 h), or immediately with the “none” option.
**Adjustment**: Automatic.
**AI**: AI has its own listening satellites; it stays silent during your known passes (7.6.2).
**Log**: “Electronic listening of {0}: {1} emitter(s) localized”. The Space Product window gives “listen range {0} km” (the ground radius where the satellite is >5°) and “emitter positions accurate to {0} km at best”.
**Limits**: Listening is **instantaneous**, at the pass middle: a radar turned off at that instant evades the satellite, even if turned on just before or after. No traffic analysis or communication content analysis. Counted passes are those over the theater reference point. One product is created per pass, even if empty.
:::

:::conseil
Turning off radars and going radio silent during a known hostile listening pass evades detection. Keep only indispensable air-defense radars on: a powerful radar remains audible via its secondary lobes.
:::

### 7.2.7 Ocean Surveillance

The ocean surveillance satellite (Pion-NKS in the database, for example) listens like an electronic listening satellite and additionally searches for ships on radar.

:::fiche Satellite Ocean Surveillance
**Trigger**: The middle of every pass over the theater of an ocean surveillance satellite of your faction.
**What the unit does**: 
1. Electronic listening, exactly as in 7.2.6, with its own product;
2. Radar search for **surface ships** of other factions located within **250 km** of the satellite ground track during the pass (500 km wide band), day or night and in any weather. Each ship is found with a probability scaling with its average **radar cross-section (RCS)**: zero up to 1 m², 50% at 10 m², certain from 100 m². It is localized within **1 km** and only detected.
**Values**: 500 km band; probabilities per RCS (10 m² if database lacks data); 1 km error (STORM assumptions). Priority delay (1 h).
**Adjustment**: Automatic.
**AI**: Same rules for AI satellites.
**Log**: “Ocean surveillance of {0}: {1} ship(s) radar-detected”; the Space Product window gives “{0} km band along satellite track” and “ships localized to {0} m precision”.
**Limits**: The radar product is only created if at least one ship was found. The ship is never recognized or identified by this radar. Submerged submarines are not seen.
:::

:::conseil
Against ocean surveillance, size matters: a large vessel is almost always detected, a patrol boat often missed. A naval group wanting to remain discreet must also go silent (radars, data links), as the same satellite's listening function would hear it.
:::

### 7.2.8 Limitations

:::fiche Limitations of Imagery and Listening
**Trigger**: N/A.
**What the unit does**: N/A.
**Values**: N/A.
**Adjustment**: N/A.
**AI**: Same limitations apply.
**Journal**: None.
**Limitations**:
- products do not enter the tactical picture: you cannot attach a track to them or follow them;
- no time-series image analysis (change detection between two products);
- no on-demand commercial satellites outside the systems assigned to factions;
- listening only localizes emitting units; it sees nothing from a silent unit;
- no space video or continuous target tracking.
:::
