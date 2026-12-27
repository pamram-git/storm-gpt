# 14. Space

Above the theatre orbit the satellites of both sides: optical and radar observation satellites, electronic intelligence, ocean surveillance, early warning, navigation and communications satellites. STORM calculates their orbits and passes, and lets you make use of them: see where they are, know when an enemy satellite is flying over you, request an image of an area, read what it saw, see where satellite navigation is being jammed.

This chapter shows where to find all this in the interface. It does not describe how orbits, intelligence, early warning, jamming or counter-space work: volume 2 deals with that, in chapter 7 (sections 7.1 to 7.6) and, for satellite navigation, in section 8.3.

| Where to look | What you find there | Section |
|---|---|---|
| Options › Realism › **Space (satellites)** | switching space on | 14.1 |
| Options › **Space** › **Satellite orbits** | downloading the public orbits | 14.1.1 |
| **Space (satellites)** layer | satellites, their ground tracks, the globe map | 14.2 |
| **Jamming (GNSS and satellites)** layer | jamming areas, your side's navigation accuracy | 14.5 |
| **Space (satellites)** window, **Satellites** tab | the list, the pass timeline, counter-space | 14.3, 14.6 |
| **Space (satellites)** window, **Intelligence** tab | imaging requests and products received | 14.4 |
| **Space product** window | the report of an imaging shot and its picture | 14.4 |
| Unit card, **GNSS** and **Satellite link** lines | a unit's navigation and satellite link | 14.5, 14.6 |

## 14.1 Activating space

Space functions are set in **Options › Realism › Space (satellites)**: “yes” by default. Like all realism settings, this one is fixed when a simulation starts and saved with it; changing it during a simulation applies only to the next one (section 17.2). The neighbouring setting, **Delay of space products**, decides whether an intelligence product arrives after a delay that depends on its priority or as soon as the shot is taken.

A scenario can also exclude space, whatever your setting (volume 4, section 11.2). When space is not calculated, the Space window displays “Space is off for this simulation (Options › Realism › Space).”, and the same message is displayed once when you switch on the Space layer.

### 14.1.1 Satellite orbits

The public orbits of the satellites are not supplied with STORM: you download them from CelesTrak, the public catalogue maintained by T. S. Kelso. They make satellite passes match reality on the scenario date.

- **At first start**, if no orbits have been downloaded yet, STORM offers it in the **Satellite orbits** window: **Download** fetches them at once (about 50 KB, a few tens of seconds); **Later** closes the window, which does not show again.
- **Afterwards**, at any time, open **Options › Space**: the **Satellite orbits** line reads “CelesTrak of YYYY-MM-DD” or “STORM reference orbits (no file downloaded)”, and the **Update orbits** button starts a new download. Progress, then the result, show under the button; a system for which no orbit was received is named there and flies its reference orbit.
- **Without downloaded orbits**, STORM works entirely offline: each satellite flies the **reference orbit** of its system (perigee, apogee, inclination and planes given by the database). Its passes have a realistic frequency, but their times are not real.

Downloaded orbits apply to the scenarios you load afterwards. A simulation already running keeps its own, and a save always contains the orbits of its satellites: resuming it needs no download and gives the same passes.

:::attention
CelesTrak asks not to download the same data more than once every two hours. STORM follows this rule: a new download less than two hours after the previous one is refused, with the number of minutes to wait.
:::

For a reminder of the rules in force, open **Help › Space and satellites…**, or the **?** button of the Space window: the built-in help opens at the page devoted to space.

## 14.2 On the map

### 14.2.1 The Space layer and the globe

**View › Space (satellites)** switches on the satellite layer. The map then changes shape: it leaves the limits of the theatre and becomes a **globe**, which you can rotate and zoom out until you see the whole Earth. A simplified outline of the continents completes the base map outside the theatre, and the base map's names (countries, cities) fade so as not to hide the satellites. Switch the layer off, and the map becomes flat again, framed on the theatre.

On the globe, each satellite is a dot in the colour of its side, with its name:

- the dot is **solid** when the satellite is above the theatre, **pale** otherwise;
- its **ground track** is drawn as dashes of the same colour: the last few minutes and the coming revolution;
- the **selected** satellite has a larger dot circled in white and a more prominent track.

You see only the satellites known to your side; in Ares mode (chapter 10), all satellites are displayed. The families shown on the map are those you tick in the Space window (section 14.3): by default, **Intelligence** and **Early warning**. The **On the map only** option in the same window also limits the map to satellites that see or cross the displayed area.

![The globe with the Space layer: a selected radar satellite, the area it sees (grey) and the swath it will cover in the next ten minutes (yellow). Screenshot in English, in Ares mode.](img/space-globe.webp)

### 14.2.2 Selecting a satellite

Clicking a satellite selects it; this click gives no order to your units. Two surfaces then appear around it:

- in light grey, the area it sees at more than 10° above the horizon;
- in yellow, the swath its sensor will cover in the next ten minutes.

The **Unit card** window displays the satellite's card: category and nations, system and number of satellites in the system, position and altitude, orbital period and inclination, perigee and apogee, radius of the area seen, ground resolution and swath for an observation satellite, origin of its orbital elements, then its next passes over the theatre (start time, end time, maximum elevation). A line “public (CelesTrak…): known to both sides” or “not published: reference orbit, unknown to the enemy” tells you whether the opponent knows about this satellite.

Choosing a satellite in the Space window has the same effect; if the Space layer was switched off, it switches on.

### 14.2.3 Intelligence areas

Imaging requests and products received are drawn on the map whether or not the Space layer is switched on:

| Drawing | What it shows |
|---|---|
| dashed circle, sand-coloured, labelled “Request N · satellite time” | a pending request, with the planned satellite and time |
| solid circle, sand-coloured, labelled “Product N (time)” | the scene of a product received in the last twelve hours |
| cyan dot | a detected object |
| amber dot | a classified object |
| red dot | an identified object |
| pale amber circle | the error area of an emitter or ship located by electronic intelligence or ocean surveillance (latest product of each kind) |

The names of classified and identified objects appear when the map is zoomed in far enough. Clicking an object opens the product that saw it (section 14.4.4). The legend (section 5.8) shows these drawings.

## 14.3 The Space window: the Satellites tab

**Windows › Space (satellites)** opens the window. It has two tabs, **Satellites** and **Intelligence**; it reopens the one last viewed.

![The Satellites tab in Ares mode: families, side, “On the map only” option, counter-space, pass timeline and list (screenshot in English: Intelligence, Early warning, Counter-space…).](img/space-sats.webp)

### 14.3.1 The header and filters

The header gives the number of satellites displayed out of the total (“8 shown of 163”), and “Ares mode” when it is active. Below, three settings filter the window:

- the **families**: Intelligence, Early warning, Navigation, Communications, Others. Each button switches on or off; this choice also applies to the map and is kept from one session to the next;
- the **side**: All, blue, red;
- **On the map only**: ticked by default, it keeps only the satellites whose area seen above 10° touches the displayed map, or whose track crosses it.

The **?** button opens the help on space. When an enemy intelligence satellite is passing or about to pass over the theatre, an alert line is displayed under the filters: “N enemy intelligence pass(es) imminent or under way”.

The **Counter-space** section comes next; it is described in section 14.6.3.

### 14.3.2 The pass timeline

The timeline shows, for each displayed satellite, its passes over the theatre with an elevation of at least 10°, from one hour back to twenty-four hours ahead:

- one line per satellite, with its name on the left, in the colour of its side;
- one bar per pass, pale if it has finished;
- a vertical line for the present moment, and the times every three hours at the bottom.

Placing the pointer on a bar gives the satellite, the start and end times and the maximum elevation. Clicking a line selects the satellite and centres the map on it.

### 14.3.3 The list of satellites

The list shows the displayed satellites, sorted by next pass. Its columns:

| Column | Contents |
|---|---|
| Satellite | the name, in the colour of the side; a diamond ◆ indicates a satellite with no public orbital elements, unknown to the enemy |
| System | the system and, below it, the category (optical satellite, radar satellite, electronic intelligence satellite, early-warning satellite…) |
| Side | blue or red |
| Altitude | the current altitude |
| Next pass | “permanently” for a satellite that is always visible, “under way until HH:MM” during a pass, otherwise the time of the next pass and the time remaining |
| Max elev. | the maximum elevation of this pass |

At the bottom, the **Orbital elements of … · notes** link expands the notes on the origin of the orbits. When the scenario was loaded without downloaded orbits, it reads **STORM reference orbits · notes** (section 14.1.1).

:::attention
Times in the Space window, in a satellite's card and in intelligence products are always given in Universal Time (UTC), even if you have chosen local time in the Options.
:::


:::conseil
The **Passes over** menu of the Satellites tab computes the passes over the zone of one of your objectives instead of the theatre's reference point: useful on a large theatre, where a satellite may pass over one sector and not over another. The warning banner, the pass alert in the log, the “Hostile satellite” automatic stop and the sounds then follow that zone. The choice is kept, even after loading a save; a new game starts again from the reference point.
:::

## 14.4 Space intelligence

### 14.4.1 The Intelligence tab

The **Intelligence** tab is used to request imaging and to follow what comes of it. At the top:

- three priority buttons, **Urgent**, **Priority** and **Routine**. Placing the pointer on each gives its delay (“Product N min after the shot”). The chosen priority is kept for the next request;
- the **Mark an area on the map…** button.

If your side has no imaging satellite, these buttons are replaced by “The side has no imaging satellite.”. A help line recalls how to mark an area and the imaging limits.

![The Intelligence tab before any request (screenshot in English: Urgent, Priority, Routine, Mark an area on the map…).](img/space-intel.webp)

### 14.4.2 Marking an area

After **Mark an area on the map…**, the map pointer becomes a cross and the message “Space intelligence: click at the centre of the area and drag for its radius (Esc to cancel)” is displayed. Click at the centre of the area and drag: a label gives the current radius (“Imaging area: radius N km”). A single click requests an area with a radius of 5 km. **Esc** cancels.

When you release the button, the message “Imaging request no. N sent” confirms the request, which appears on the map as a dashed circle (section 14.2.3) and in the list of requests.

### 14.4.3 Following a request

The **Requests** table has four columns: **No.**, **Area** (latitude, longitude and radius), **Priority** and **State**. The state goes through these labels:

| State displayed | Meaning on screen |
|---|---|
| Planned: *satellite* at HH:MM UTC | a satellite has been chosen; “(night, infrared)” is added for a night shot |
| Waiting for a free satellite | no satellite has yet been chosen |
| Shot taken; product no. N expected at HH:MM UTC | the product is being processed |
| Product no. N received: click to open it | the product is available |
| Refused: no satellite sees the area within 24 h | the request will not succeed |
| Dropped: not served within 24 h | the request has expired |
| Cancelled | you have cancelled it |

A second line, “N shot(s) spoilt by clouds”, is added when shots have failed. A pending request has a **Cancel** button. Clicking a request that has been served opens its product.

The **Products received** table gives, for each product, its number, the satellite and the sensor (optical, radar, electronic intelligence, ocean surveillance radar, with “infrared by night” where applicable), the shot time and the reception time, and its content: “N detected, N classified, N identified” for an image, “N emitter(s)” for electronic intelligence, “N ship(s)” for ocean surveillance, or the reason for a failure (“Clouds: nothing seen”, “Dazzled: nothing seen”, “Jammed: nothing received”, “No station: lost”).

Electronic intelligence and ocean surveillance satellites deliver their products at each pass, without a request. The table keeps only the last two of each kind; tick **all electronic intelligence** to see them all.

The engagement log announces the arrival of products and lost shots; its **Space** filter isolates them (chapter 8).

### 14.4.4 The Space product window

Clicking a product, in the tab or on the map, opens the **Space product no. N** window. Its header gives the satellite and its system. Below, a report:

| Line | Contents |
|---|---|
| Sensor | optical, radar, electronic intelligence or ocean surveillance radar, and “infrared by night” where applicable |
| Shot | the shot time (UTC), the reception time and the request number |
| Scene | the centre and the radius covered (and the radius requested), the listening reach, or the swath width for ocean surveillance |
| Resolution | the ground resolution, the satellite's elevation and the cloud cover; for electronic intelligence and ocean surveillance, the location accuracy |
| Result | the count of objects, or a sentence explaining a failure |

The **Centre the map** button frames the map on the scene.

For an optical or radar image, the window then shows a **composed picture**: STORM draws the scene from the map data (land cover, terrain, roads, buildings) and the product's objects, blurred to the resolution of the shot, in grey for a radar, in heat tones for infrared by night. The **Annotations** box shows or hides the object markers. If the theatre's geographic data are missing, the window says so (“Picture unavailable (no map data)”).

Finally, a table lists the objects: **Object** (with “moving” where relevant), **Level** (detected, classified, identified), **Position** and **Error** in metres.

If the shot has been taken but the product not yet received, the window announces it with the expected time, and recalls the **Delay of space products** setting in the Options.

:::conseil
Keep the Space product window open beside the map: it follows the last product chosen, and clicking an object on the map updates it.
:::

### 14.4.5 Enemy passes

Two aids flag enemy satellites:

- the engagement log records each pass of an enemy satellite over the theatre, with its times and maximum elevation;
- the **Enemy satellite** automatic stop stops the clock shortly before a pass (“Enemy satellite … over the theatre in N min”). It is set to “no” by default; activate it in **Time › Automatic stops…** or in the Options (sections 4.2 and 17.4.1).

What an enemy satellite can see of your units, and how to escape it, is covered in volume 2, sections 7.2 and 7.3.

## 14.5 GNSS jamming and spoofing

### 14.5.1 The Jamming layer

**View › Jamming (GNSS and satellites)** switches on the satellite navigation layer. When it is switched on, a message recalls its legend. The layer draws:

| Drawing | What it shows |
|---|---|
| dark disc | the full-effect area of a jammer or jamming area |
| light disc around it | the effect radius on the ground |
| dashed circle | the effect radius in flight, which is larger |
| blue, red, purple | a jammer of your side, a known enemy jammer, an area set by the scenario |
| dashed purple outline | an area where satellite links are jammed |
| orange cells | moderate navigation accuracy for your side |
| red cells | poor accuracy |
| orange ring around a unit | drone or ship of your side without a satellite fix |
| red ring | doubtful position: spoofing has been noticed |
| purple ring | drone whose satellite link is cut |

![The Jamming layer in the “Space over the Baltic” scenario: Kaliningrad background jamming (dark full effect, light ground radius, dashed airborne radius) and an orange ring around a drone deprived of its satellite fix. Screenshot in English, in Ares mode.](img/gnss.webp)

If the scenario has no jamming source, the map legend says so: “GNSS jamming: no jamming source in this scenario.”

### 14.5.2 In the card and in the log

A unit affected by satellite navigation has a **GNSS** line in its card. It displays one of these states: “good”, “moderate (reduced accuracy)”, “lost: inertial navigation”, “doubtful position (spoofing noticed)” or “jammed”. In Ares mode, a unit deceived without knowing it appears as “spoofed (not noticed)”.

The engagement log records the changes:

- “*unit*: no satellite fix, inertial navigation”;
- “*unit*: satellite fix regained”;
- “*unit*: doubtful position (GNSS spoofing noticed), inertial navigation”.

Your side's jammers are switched on and off from the **Jamming** line of their card (sections 6.7 and 13.2). Their effect on weapons, drones and ships is described in volume 2, section 8.3.

## 14.6 Communications, early warning, counter-space

### 14.6.1 Satellite communications

A satellite-controlled drone has a **Satellite link** line in its card: “up”, “cut (out of coverage or jammed)” or “cut, returning”. The log records the cut, the drone's return after two minutes without a link, the restoration, or the abandonment of the mission after a second cut. On the Jamming layer, a purple ring surrounds the cut-off drone. Chapter 13 (section 13.5) shows these links from the networks side.

### 14.6.2 Early warning

When your side's early-warning satellites detect an enemy ballistic missile launch:

- the log announces it: “Early warning: ballistic missile launch (…) detected by satellite; launch point estimated within N km, contact N”;
- a new contact marks the estimated launch point;
- the **Ballistic launch detected** automatic stop stops the clock; the **Go to** button of the stop panel centres the map on the launch point. This stop is set in the **Time › Automatic stops…** menu (section 4.2).

### 14.6.3 Counter-space

The **Counter-space** section of the Satellites tab brings together your side's space weapons:

- **Space weapons:** three buttons, **Forbidden**, **Reversible** and **Everything**, set your side's rule of engagement for these weapons. Placing the pointer on the label recalls what each level covers;
- for each anti-satellite launcher, a line gives its name and number of missiles, a list of enemy satellites (with their altitude) and an **Aim** button. The launcher fires by itself at the next pass of the chosen satellite within range, provided the rule is set to **Everything**;
- each firing order is then displayed with its state: “waiting for the next pass in reach” (with a **Cancel** button), “missile in flight, interception at HH:MM”, “satellite destroyed”, “missed”, “cancelled” or “impossible (launcher lost or satellite already destroyed)”;
- a line “Satellites destroyed: …” summarises the losses.

The log records shots, destructions and failures, as well as satellites dazzled or jammed during their pass. On the intelligence side, a shot lost in this way is displayed as “Dazzled: nothing seen” or “Jammed: nothing received” (section 14.4.3).

The effects of these weapons and the conditions for their use are described in volume 2, section 7.5.
