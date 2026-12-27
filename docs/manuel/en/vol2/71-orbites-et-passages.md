## 7.1 Orbits and Passes

Everything a satellite does depends on one question: where is it, and can we see it from here? This subsection explains how STORM places satellites, what it calls a **pass**, and how you track these passes on the map and in the Space window.

### 7.1.1 Orbits

Each satellite flies in one of two kinds of orbits:

- **public orbital elements**: elements published by the public catalog (CelesTrak), which you have downloaded, at the date indicated in the Space window (“Orbital elements of …”); position is calculated using the reference propagation model used for these elements (SGP4);
- **reference orbit**: for military satellites whose elements aren't published, and for every satellite as long as no public orbits have been downloaded, the database provides perigee, apogee, inclination, and number of planes in the system; STORM distributes satellites evenly across these planes. Their position is plausible, not real.

**Where the public elements come from.** STORM does not supply them: you download them from CelesTrak (T. S. Kelso), either when STORM offers it at first start, or later with **Options › Space › Update orbits** (volume 1, section 14.1.1). The download is small (about 50 KB) and cannot be repeated less than two hours after the previous one, at CelesTrak's request. Without downloaded orbits, STORM works offline and every satellite flies on its reference orbit; the Space window then shows “STORM reference orbits” instead of the elements date. Downloaded orbits apply to scenarios loaded afterwards; a save always keeps its satellites' orbits, so a resumed or replayed game sees the same passes whatever orbits were downloaded since.

Satellite position is a pure function of time: nothing is integrated step-by-step, and two simulations launched on the same scenario will show satellites at exactly the same locations.

:::fiche Satellite Orbit
**Trigger**: Automatic, on scenario load.
**What the unit does**: The satellite follows its orbit without ever changing it. If its public elements are older than 30 days before or after the scenario date, STORM makes it fly **without atmospheric drag**: an active satellite maintains its orbit, and a drag term outdated by a month would incorrectly cause it to descend.
**Values**: 30-day threshold beyond which drag is ignored (STORM assumption); WGS-84 terrestrial ellipsoid for altitudes and elevations.
**Adjustment**: Automatic. The scenario author chooses each faction's systems.
**AI**: N/A.
**Log**: None; the Space window displays element dates (or “STORM reference orbits”) and notes on reference orbits.
**Limits**: No maneuvering, no station-keeping. A reference orbit does not replicate the satellite's real orbit: its pass times are fictional, even if their frequency is realistic.
:::

### 7.1.2 Passes Over the Theater

A satellite is **over the theater** when it is more than **10°** above the horizon, as seen from the theater's **reference point**. This point is set by the scenario author; if none is set, it defaults to the center of units at the start of the simulation.

:::fiche Pass Calculation
**Trigger**: At the start of the simulation, then every simulated hour.
**What the unit does**: STORM calculates, for each satellite, the passes for the **next 24 hours**: entry time over 10°, exit time (to 0.05 s precision), and maximum elevation. Every hour, the view is extended to always keep a 24-hour lead. Completed passes older than 48 hours are forgotten. A geostationary satellite that is always visible has a pass “permanently”.
**Values**: Minimum elevation 10°; 24-hour horizon; extension every hour; 48-hour memory (STORM assumptions).
**Adjustment**: Automatic.
**AI**: The AI reads the same passes, limited to what its faction knows (7.0.4).
**Log**: None directly; see pass alert (7.1.5).
**Limits**: A pass is defined only for the reference point. On a very large theater, a satellite might see a unit far from this point without being “over the theater”, and vice versa. Functions targeting a specific point (an image task, listening to a transmitter, early warning, terminal coverage) calculate geometry at the relevant point instead. The **Passes over** menu of the Space window (7.1.4) recomputes the passes over the zone of an objective; your side's alerts then follow that zone (7.1.5). The AI watches, besides the reference point, the zones of its own objectives (7.6.2). Elevation is calculated for an observer at sea level, with no terrain masking.
:::

:::attention
The 10° threshold is used for passes, alerts, and most coverages. It is insufficient for imaging: an optical satellite must climb to 45° above the target area, a radar satellite to 35° (7.2). A satellite can therefore pass over the theater without being able to photograph your objective.
:::

### 7.1.3 On the Map

- **Display › Space (satellites)** turns on the layer. The map switches to a **globe**: zoom out to see the entire Earth and orbits. Country and city names fade to let satellite labels read clearly. With the layer off, the map returns to flat and limited to the theater.
- Each satellite is a dot colored by its faction (gray: no faction). The dot is **solid** when the satellite is over the theater right now.
- **Ground tracks** (dotted lines) show the last 10 minutes and the upcoming revolution.
- **Clicking a satellite** opens its data card in the “Unit Data Card” window, and the map shows in gray the **zone it sees** at more than 10° above the horizon, and in yellow the **band it covers** during the next 10 minutes when its swath is known.

### 7.1.4 Space Window, Satellites Tab

Menu **Windows › Space (satellites)**.

- **Families**: Intelligence (optical, radar, electronic listening, ocean surveillance), Early warning, Navigation, Communications (military and commercial constellations), Others. By default, intelligence and early warning only; this choice also applies to the map.
- **Faction**: All, blue or red.
- **Passes over** (only if your side has objectives with a zone): “the theatre's reference point” by default, or the zone of one of your objectives. The timeline and the list then show the passes above 10° seen from the center of that zone; the warning banner, the pass alert in the log, the automatic stop and the sounds follow that zone too (7.1.5). The choice is kept, even after loading a save; a new game starts again from the reference point.
- **Only on map** (checked by default): Keep only satellites whose >10° viewing zone touches the displayed portion of Earth, or whose track crosses it.
- **Timeline**: One line per satellite, one bar per pass over the theater, spanning one hour back to 24 hours ahead; the white line marks current time. Hover over a bar to see hours.
- **List**: Satellite, system, faction, altitude, next pass, maximum elevation. “Permanently” denotes a geostationary satellite always visible; ◆ marks a satellite without public elements, unknown to the adversary.
- At the top of the window, a banner counts imminent (within 10 min) or ongoing hostile intelligence satellite passes.
- Clicking a line selects the satellite, opens its data card, and centers the map on it.

The **satellite data card** gives its system (number in service, number with public elements, number of planes), its position and altitude, period and inclination, reference perigee and apogee, radius of the zone seen at >10°, ground resolution and swath for an imagery satellite, nature of its orbital elements (public, known to both factions; unpublished, unknown to adversary), followed by its passes over the theater.

### 7.1.5 Pass Alert

:::fiche Hostile Satellite Pass Alert
**Trigger**: A pass over the theater of an **intelligence** (optical, radar, electronic listening, or ocean surveillance) satellite from another faction, known to your faction, begins within 10 minutes. The pass is the one over the reference point or, if you chose a zone in **Passes over** (7.1.4), the one over that zone.
**What the unit does**: Nothing automatically; the log announces it, and if requested, the simulation pauses. A pass beginning less than 10 minutes after the start of the simulation is announced immediately.
**Values**: 10-minute warning (STORM assumption).
**Adjustment**: **Time › Auto-stops › Hostile satellite** pauses the simulation on each alert. Disabled by default: there are dozens of passes per day.
**AI**: The AI hides during the passes over the reference point and over the zones of its objectives, with a shorter warning (7.6.2).
**Log**:
- Engagement Log, Space filter: “Hostile satellite {0} ({1}) over theater of {2} from {3} UTC, max elev. {4}°” — {1} is category (optical satellite, radar satellite, electronic listening satellite, ocean surveillance satellite);
- auto-stop: “Hostile satellite {0} over theater in {1} min”;
- in Ares mode, the log writes “Blue satellite …” or “Red satellite …” instead of “Hostile satellite …”.
**Limits**: No alerts for adversary satellites without public elements. Early warning, navigation, and communications satellites are never announced. With a zone chosen, the passes over the reference point that do not fly over that zone are no longer announced; the log keeps the wording “over theater”.
:::

:::conseil
To move a column undetected, open the Space window timeline filtering only the Intelligence family and the enemy faction: the gaps between bars are your movement windows. Remember radar satellites, which see through night and clouds, and listening satellites, which see nothing but hear your radars.
:::
