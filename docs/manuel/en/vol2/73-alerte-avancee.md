## 7.3 Early Warning

Early warning satellites watch for the luminous plume of ballistic missiles at launch. In STORM, they provide three services to the faction that owns them: they **warn** the faction of a launch, provide its **missile defense** with a track before its own radars see the missile, and **locate the launch point**, which can be struck immediately.

The early warning satellites in the database are, for example, SBIRS for the blue faction (geostationary orbit) and EKS Kupol for the red faction (Tundra orbits, highly elliptical). STORM retains their real coverage, including potential gaps: over the Baltic Sea, both factions are covered continuously, but a theater further north or south may not be at all times.

### 7.3.1 What Early Warning Sees

Only **ballistic missiles** are detected: weapons classified as such by the database (Iskander, ATACMS…). Rockets, even guided ones, artillery, cruise missiles, and surface-to-air missiles do not trigger early warning.

:::fiche Detection of a Ballistic Launch
**Trigger**: A ballistic missile is fired by any faction while space is active.
**What the unit does**: **30 s** after missile launch, every **other** faction possessing an early warning satellite at more than **10°** above the launch point at that instant is warned. The firing faction is not warned of its own launch. A faction with no early warning satellite in view at that moment receives no warning at all, even if a satellite arrives shortly after.
**Values**: 30 s delay between launch and alert, allowing time to see the plume, confirm the launch, and transmit it (STORM assumption); minimum elevation 10°. Checks every second.
**Adjustment**: **Time › Auto-stops › Ballistic launch detected** pauses the simulation on each alert (enabled by default).
**AI**: A warned AI faction responds with counter-battery fire (7.3.4 & 7.6.7).
**Log**: 
- Engagement Log, Space filter: “Early warning: ballistic missile launch ({0}) detected by satellite; estimated launch point within {1} km, contact {2}” ;
- auto-stop: “Early warning: ballistic missile launch, contact {0}”.
**Limits**: Detection is certain as soon as a satellite is in view: neither clouds, jamming, nor missile size affect it. No detection of tests, space launches, or false alerts.
:::

### 7.3.2 Advance Warning for Missile Defense

:::fiche Early Warning Track
**Trigger**: A faction has just been warned of a ballistic launch (7.3.1).
**What the unit does**: The missile becomes a **visible threat** to the entire warned faction until the end of its flight. Ground and naval units of this faction providing anti-munition defense (Patriot, SAMP/T, S-400...) can therefore engage it **before their own radar sees it**. Against any ballistic missile, defense waits until the target is within less than **40%** of its interceptor's range: a shot taken too far away against a target falling at multiple km/s would miss.
**Values**: 40% of interceptor range (STORM assumption); max two interceptors per munition and per faction, as with all anti-munition defense.
**Adjustment**: Automatic; anti-munition defense applies regardless of your rules of engagement.
**AI**: Identical for AI.
**Log**: Fire and interception entries appear in the Engagement Log like any other anti-missile defense.
**Limits**: The track does not provide the predicted impact point; it only makes the missile visible to the faction. The interceptor must always be able to reach it (range, altitude, sector).
:::

:::conseil
Position your missile defense batteries **close to what they protect** rather than forward: the 40% rule significantly reduces their effective radius against a ballistic missile, and the space warning gives them time to prepare.
:::

### 7.3.3 The Launch Point

:::fiche Launch Point Localization
**Trigger**: A faction has just been warned of a ballistic launch (7.3.1).
**What the unit does**: The launch point is estimated around the launcher's position at firing time, with a random error margin. It becomes a **recognized ground contact**, stationary, in the warned faction's tactical picture. If the launcher already appeared in this picture, its track updates to the new position when it's more precise than the old one, or when the old one is over a minute old.
**Values**: Standard deviation of 1 km on each axis, yielding an error radius of approximately **2 km** (two standard deviations) (STORM assumption).
**Adjustment**: Automatic. The contact can be struck by a standard attack order (counter-battery) with any weapon that reaches it.
**AI**: AI strikes this contact immediately if possible (7.3.4).
**Log**: The contact number appears in the alert line (“contact {2}”).
**Limits**: Position is not updated afterward: a launcher that fires then moves leaves behind an expired contact. The 2 km error is large for a precision weapon against an isolated launcher.
:::

:::attention
Early warning works against you too. If the adversary possesses early warning satellites, each of your ballistic missile launches reveals your launcher within 2 km within 30 seconds. Fire then displace.
:::

### 7.3.4 Counter-Battery Fire

A warned faction can retaliate against the launch point:

- **you**: select a unit capable of striking this contact (artillery, rocket launchers, missiles, aircraft) and give it an attack order targeting the announced contact number;
- **the AI**: within the second following the alert, it designates the nearest ground unit to the launch point that can attack it, is not already engaged, and is reachable by its network (7.6.7).

### 7.3.5 Limitations

:::fiche Early Warning Limitations
**Trigger**: N/A.
**What the unit does**: N/A.
**Values**: N/A.
**Adjustment**: N/A.
**AI**: Same limitations apply.
**Log**: None.
**Limitations**:
- only ballistic missiles are detected;
- no trajectory tracking or impact point prediction;
- an early warning satellite cannot be dazzled, jammed, or deprived of a ground station: these counter-space rules only target imagery and listening satellites (7.5);
- the alert is shared across the entire warned faction, with no transmission delay beyond the initial 30 s.
:::
