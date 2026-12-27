## 2.3 Air missions

### 2.3.1 Principle

A mission is a standing order given to a group of aircraft. You **define** it at staff level (without delay), you **assign** units to it (the order goes through the network and its delays), then the engine flies each assigned aircraft, second by second, with the orders you would give it yourself: go to the zone, patrol, switch to weapons free, go home. Firing is left to the rules of engagement and automatic engagement.

**Creation**: **Missions and objectives** window (F11), **+ Mission** button, choice of type and altitude (buttons 150, 1,000, 3,000, 6,000 and 9,000 m, and 300 m for a strike; 6,000 m by default, 3,000 m offered for a strike or a suppression of air defences, 9,000 m for airborne early warning and electronic support), then drawing the zone on the map (“press at the centre, drag for the radius; Escape to give up”). The altitude lit is the one the mission receives. The selection can be assigned to it straight away. An escort is created by choosing the escorted mission (“Create the escort”). The same window shows your missions, their units, their links, their planning, their flight plan and their air logistics (volume 1, chapter 9). The **Mission plan (timeline)** window shows how they unfold over time.

**Refused assignments**: an aircraft cannot be assigned to a land defence, delaying action or screen mission, and only a tanker can be assigned to an air-to-air refuelling mission. The order is refused, and the Missions and objectives window gives the reason.

**States of a mission**: “active”, “waiting” (for its trigger), “done”, “failed”, “cancelled”. A mission fails when it has had units and has none left (all lost or withdrawn). Missions that end by themselves (sweep, strike, suppression, reconnaissance, escort, single transport) end when all their aircraft are on the way home: done as a rule, but a strike or suppression none of whose aircraft fired at its targets has failed; the others (patrol, airborne early warning, tanker) last until they are cancelled; an electronic support ends at its end time or with its linked missions.

**Cancellation**: “Cancel the mission” sends its aircraft back to their base (those that were waiting on the ground stay there). “Leave its mission” does the same for a single aircraft.

**Speeds used by missions** (STORM assumptions, always capped at the maximum speed of the aircraft):

| Phase | Speed |
|---|---|
| Transit to the zone | 250 m/s (486 kt, 900 km/h) |
| Patrol, airborne early warning, refuelling and electronic support racetrack (no speed given) | 220 m/s (428 kt, 792 km/h) |

:::fiche Racetrack of station missions
**Trigger**: patrol, sweep, airborne early warning or tanker arrived in the zone.
**What the unit does**: it flies a racetrack across the zone, between two points placed north-west and south-east of the centre, at 60 % of the radius. A point is reached at 3 km.
**Values**: for a zone of 50 km radius, legs of about 60 km between the two turns.
**Setting**: radius of the zone; the racetrack points can be moved or added in the flight plan (2.4).
**AI**: identical.
**Log**: task “{0} · mission {1} ({2})”; Unit reasoning “Mission {0} ({1}): on the way to the zone.”, “…: on station.”, “…: going home or done.”
**Limits**: the north-west/south-east orientation is fixed as long as the flight plan is not edited.
:::

### 2.3.2 Mission types

:::fiche Combat air patrol (CAP)
**Trigger**: aircraft assigned to a “combat air patrol” mission.
**What the unit does**: it climbs to the mission altitude, transits to the zone at 250 m/s, then flies the racetrack at 220 m/s. It engages according to its rules of engagement (the mission does not change them). At its bingo, it goes home; after its turnaround, it takes off again and resumes the mission by itself. With no air-to-air weapons, it goes home (“Winchester” reflex, 2.5).
**Values**: see 2.3.1.
**Setting**: Missions window; scenario key `kind = "patrouille-aerienne"`. For a permanent presence in the zone, enable the continuous patrol (2.6.3).
**AI**: patrols over its main effort and, in NATO doctrine, over each defended zone threatened from the air (2.7).
**Log**: automatic stop “mission {0} done / failed” when it fails.
**Limits**: without a continuous patrol, each aircraft circles on its own account: the station may empty if all of them reach their bingo together.
:::

:::fiche Fighter sweep
**Trigger**: aircraft assigned to a “fighter sweep” mission.
**What the unit does**: it switches to **weapons free**, reaches the zone and flies the racetrack there for 20 min, then goes home.
**Values**: 20 min in the zone (STORM assumption).
**Setting**: Missions window; key `kind = "balayage"`.
**AI**: the AI does not create sweeps.
**Log**: none of its own.
**Limits**: the mission ends when all its aircraft go home, even if they have met no one.
:::

:::fiche Strike
**Trigger**: aircraft assigned to a “strike” mission, with its targeted domains (surface, ground).
**What the unit does**: it climbs to the mission altitude, switches to weapons free and flies towards the centre of the zone at 250 m/s. Aircraft that leave together arrive together (2.3.3). In the zone, automatic engagement fires at the targets of the targeted domains known to the side's picture, **inside the zone only** (within 500 m for track errors) and starting with the planned targets (2.3.6). It goes home when it has no weapons left for these domains, or when it has fired nothing at its targets for 5 min in the zone; these 5 min run only from its entry into the zone, not during the transit. For lack of a task in the zone, it searches the zone at 70 % of its maximum speed; with no task outside its zone (after a fight on the way), it heads for its centre again. Attack profiles (routing around, low altitude, pop-up) apply from its departure towards the zone (2.5).
**Values**: 5 min without firing in the zone; 500 m margin around the zone; 3,000 m altitude offered (STORM assumptions).
**Setting**: Missions window (type, domains, altitude, stand-off release: 2.3.7); key `kind = "frappe"`, `domains`.
**AI**: strike of four aircraft on its main effort when targets are known there (2.7).
**Log**: Engagement log for shots and their effects; AI decisions window for each aircraft's departure, its return with the reason and the end of the mission (2.7.6).
**Limits**: the strike uses only targets known to the side's picture; without prior reconnaissance, it circles for 5 min in the zone then goes home. It is judged **done** if at least one shot was fired at its targets, **failed** if its aircraft came home without a shot at them or were all lost. An aircraft fires on its own at a ship or a ground target only at a track accurate to within 1 km (2.8).
:::

:::fiche Long-range launchers of a strike
**Trigger**: a ship, a submarine or a land unit with a weapon reaching 50 km or more against the targeted domains is assigned to a strike or a suppression.
**What the unit does**: it does not go to the zone: it fires from its position at the known targets in the zone, at the moment that makes its rounds arrive at the time on target of the mission or of its group (flight time computed by the missile model, recomputed every second). Without a time on target, it fires as soon as a target is known and in range, unless aircraft of the mission or of the group have not yet left: it then waits for the time they set. A submarine goes to its launch depth.
**Values**: minimum range 50 km (STORM assumption: guided artillery rockets and beyond); a mission of launchers alone is done after 5 min with nothing to fire at.
**Setting**: assign the unit to the mission; Missions › Planning window, “Launchers (fire from where they are)” section.
**AI**: integrates its launchers into its strikes (2.7).
**Log**: “Mission {0}: {1} fires {2} round(s) at contact {3}, arriving at {4}”.
**Limits**: same rules of engagement as an ordered shot.
:::

:::fiche Suppression of air defences (SEAD)
**Trigger**: aircraft assigned to a “suppression of air defences” mission.
**What the unit does**: as a strike, against all the known surface and ground targets in the zone. When rearming, the loadout chosen favours anti-radiation missiles (2.6.1), which home on emitting radars. Its aircraft aim first at the emitting radars in the zone, starting with those of the area air defence, and share the targets out: each emitter gets one anti-radiation missile before a second is fired at any of them (2.3.6).
**Values**: as for the strike.
**Setting**: Missions window; key `kind = "suppression"`.
**AI**: in NATO doctrine, before each strike on a zone defended by a known air defence; the strike leaves 5 min after the end of the suppression.
**Log**: as for the strike.
**Limits**: a radar that falls silent no longer draws anti-radiation missiles; no attack decoys. To jam the radars during the suppression, give it an escort with escort jamming (2.4.6).
:::

:::fiche Escort
**Trigger**: aircraft assigned to an “escort” mission for another air mission.
**What the unit does**: it switches to weapons free and follows the first aircraft of the escorted mission still on the mission, 1,000 m above it. Farther than 5 km, it joins it at a fast transit (the escorted aircraft's speed plus 60 m/s, at least the transit speed); closer, it holds the escorted aircraft's speed. If no escorted aircraft is still on the mission, it goes home. The escort ends when the escorted mission is no longer active.
**Values**: +1,000 m; joining beyond 5 km, at +60 m/s, at most 90 % of maximum speed (STORM assumptions).
**Setting**: Missions window › “Escorted mission” › “Create the escort”; key `kind = "escorte"`, `lead`.
**AI**: two fighters for each strike when the opponent has aircraft.
**Log**: none of its own.
**Limits**: the escort follows a single aircraft; its flight plan cannot be edited (“The escort follows its lead mission: its plan is shown, not edited.”).
:::

:::fiche Reconnaissance
**Trigger**: units assigned to a “reconnaissance” mission.
**What the unit does**: an aircraft reaches the zone at 250 m/s and covers it at half its maximum speed. A manned aircraft stays there until its return fuel level (bingo), 2 h at most; a drone stays there until its return fuel level, with no time limit (2.1.4). It then goes home to its base. A ship or a ground unit reaches the zone at 80 % of its maximum speed, covers it for 10 min, then stops. Its sensors feed the side's picture; it keeps its radar on even under threat (2.5.6).
**Values**: manned aircraft, 2 h in the zone at most; drone, until bingo; ship or ground unit, 10 min (STORM assumptions).
**Setting**: Missions window; key `kind = "reconnaissance"`.
**AI**: one reconnaissance aircraft per land sector, renewed continuously.
**Log**: none of its own.
**Limits**: the coverage of the zone is not a methodical search.
:::

:::fiche Airborne early warning (AEW)
**Trigger**: aircraft assigned to an “airborne early warning” mission.
**What the unit does**: it flies the racetrack of the zone at the mission altitude. It is deemed to need its radar: switching off emissions according to the threat never turns it off.
**Values**: 220 m/s on the racetrack.
**Setting**: Missions window (9,000 m offered); key `kind = "guet-aerien"`. Continuous patrol possible (2.6.3).
**AI**: a racetrack 150 km behind its main effort, towards its bases, at 9,000 m.
**Log**: see 2.7.
**Limits**: the mission does not switch the radar on: it follows the aircraft's emission posture. Check that this posture allows the radar. The racetrack is flown at 220 m/s, above the loiter speed of most early warning aircraft: set the station to the “loiter” throttle in the flight plan to extend the time on station.
:::

:::fiche Tanker (AAR)
**Trigger**: tankers assigned to an “air-to-air refuelling” mission.
**What the unit does**: it flies the racetrack of the zone and gives fuel to the aircraft of the missions that ask for it (2.6.3). As long as a receiver is in contact, it holds its heading instead of turning at the end of the racetrack, up to 40 km beyond its zone.
**Values**: see 2.6.3.
**Setting**: Missions window; key `kind = "ravitailleur"`. Only aircraft in the database's “tanker” category give fuel, and only they can be assigned to this mission: the order is refused for another aircraft (“Order refused: this aircraft is not a tanker…”).
**AI**: plans its tankers according to the fuel its missions lack (2.7).
**Log**: timeline “{0}: racetrack of {1} km at {2} m, {3} t of fuel to give”.
**Limits**: all receivers are deemed compatible with all tankers (boom or drogue).
:::

:::fiche Electronic support (stand-off jamming)
**Trigger**: aircraft assigned to an “electronic support” mission.
**What the unit does**: it reaches the mission's racetrack, drawn over a zone (across the zone, like a patrol) or along an axis (from one end to the other), and flies it at the mission altitude and speed. On the racetrack, it switches its radar and communications jammers on: at the set time; without a set time, when a linked mission is under way (a mission of its coordination group, or linked to its cancellation, that has a unit on its way to its objective or on station); with neither a time nor a linked mission, as soon as it arrives. It switches them off when it leaves the racetrack (bingo fuel, return, air-to-air refuelling), when no linked mission is under way any more, and at the end of the mission. At bingo fuel it goes home as in the other air missions; the continuous patrol (2.6.3) provides the relief.
**Values**: patrol speed (220 m/s) unless a speed is given; margin of 5 km beyond the ends of the axis; axis of 10 km at least (STORM assumptions).
**Setting**: Missions window (“Station”: zone or axis; speed; jammers on and end in minutes from now; 9,000 m offered), or radial menu “New mission here” (20 km zone). The coordination group and the linked cancellation are set in the links section of the mission (2.3.3). Key `kind = "soutien-electronique"` (`ew-support` accepted), with `zone` or `axis`, `speed_kt`, `start_min`, `end_min` (volume 4, 6.3.4).
**End**: at the end time, the mission is accomplished: its aircraft switch their jammers off and go home. Without an end time, it ends when all its linked missions are over, otherwise when it is cancelled.
**AI**: does not create this mission. It leaves alone the jammers of the aircraft that have one.
**Log**: “Aircraft {0} (electronic support {1}): … radar and communications jammers on” (on station, set time reached or mission under way), “… jammers off”, “Electronic support {0}: end time reached…” or “… its linked missions are over…”. On the map, the racetrack is drawn as a dotted double line, stronger while jamming.
**Limits**: only the radar and communications jammers are commanded (not GNSS, satellite links nor lasers). An aircraft without a jammer flies the racetrack to no effect. Jamming follows the rules of chapter 8 (8.2, reach and power); it also gives the aircraft away to the enemy's detectors.
:::

:::fiche Transport (resupply of a base)
**Trigger**: transport aircraft assigned to a “resupply” mission between two bases.
**What the unit does**: on the ground at the departure base, it loads the mission's manifest, within the limit of that base's stock and of its published payload (each weapon weighing its launch mass; 100 kg for lack of data). It flies to the arrival base like an aircraft going home, delivers to the stock, comes back, and starts again if the mission is on rotation. If shot down, it loses its cargo.
**Values**: nothing is created: the cargo comes out of the departure stock.
**Setting**: Missions window (departure and arrival bases, weapons, rotations); key `kind = "ravitaillement"`, `from`, `to`, `load`, `repeat`.
**AI**: every 10 min, any base whose stock of a weapon has fallen below half of its initial stock is resupplied by the base that can give the most, with a transport aircraft without a mission; only one transport on its way to a given base at a time.
**Log**: “{0} loads {1} rounds at {2}”, “{0} delivers {1} rounds to {2}”, “{0} shot down: {1} rounds lost”; AI decision “Resupply of {0} from {1}: {2} rounds”.
**Limits**: stopovers are not possible; the transport does not carry fuel.
:::

### 2.3.3 Packages and coordination

A **package** brings together missions that must act together: a suppression, the strike that follows it, its escort, long-range launchers. STORM gives you four tools: the common time on target, coordination groups, links between missions and departure planning.

:::fiche Simultaneous arrival of a strike
**Trigger**: several aircraft of the same strike or suppression begin their transit in the same second.
**What the unit does**: they share a time on target at the edge of the zone: that of the most distant one flying at 250 m/s. The closer ones fly more slowly, down to 60 % of the transit speed, so that their weapons reach the defences at the same time.
**Values**: transit speed between 60 and 100 % of 250 m/s.
**Setting**: automatic; no effect if the mission belongs to a coordination group (it is the group that coordinates) or if its flight plan has been edited (the speeds of the plan are respected).
**AI**: identical.
**Log**: badge “ToT {0}” in the Missions window.
**Limits**: an aircraft that leaves later does not catch up with the others.
:::

:::fiche Chosen time on target
**Trigger**: a time on target is set for a strike, a suppression or a coordination group.
**What the unit does**: each aircraft takes off at a time computed backwards from its distance: 60 s for take-off and climb, then the transit counted at 90 % of the transit speed; en route, it adjusts its speed every second (from 60 to 100 % of the transit speed) to reach the edge of the zone on time. An aircraft that cannot arrive on time even at full speed leaves at once, and the mission is reported late. The group's time takes precedence over a mission's own time.
**Values**:

| Quantity | Value |
|---|---|
| Take-off and climb | 60 s (STORM assumption) |
| Transit for the departure calculation | 90 % of the transit speed |
| Tolerance before reporting lateness | 30 s |

**Setting**: Missions window › Planning › “Time on target” (“chosen”, date and time, shortcuts +30, +60, +120 min); “Time of group {0}”; scenario key `tot_min` (minutes from the start). “Aircraft take off at the time computed backwards from their distance; launchers fire so that their rounds arrive at that time.”
**AI**: sets a time for packages that include launchers: transit of the most distant aircraft, plus a margin of 10 min (NATO) or 15 min (Russia).
**Log**: “Mission {0}: late by {1} on the time on target”; badge “⚠ late {0}”.
**Limits**: a time already past is refused (“The chosen time on target has already passed.”); a time applies only to a strike or a suppression.
:::

:::fiche Coordination group
**Trigger**: active strikes and suppressions of the same group and the same side have aircraft leaving in the same second.
**What the unit does**: they share a time on target, like the aircraft of a single mission; the group's time is kept, and aircraft that leave later aim for it as long as it is ahead of them.
**Values**: 60 to 100 % of the transit speed.
**Setting**: Missions window › Links › “Coordination group” (“the strikes and SEAD of one group share a time on target”); key `coord`.
**AI**: one group per sector, named “ia:<secteur>”, which also includes the escorts.
**Log**: AI decision “Coordination group {0}: {1} (common time on target).”
**Limits**: you must first give the group to a mission before you can set a time for it.
:::

:::fiche Links between missions
**Trigger**: a mission carries a chain link or a linked cancellation.
**What the unit does**:
- **chain link**: the mission stays “waiting” until the designated mission is accomplished, failed or ended (as chosen), then for the requested delay; its aircraft wait on the ground at their base (those already airborne far from their base carry on with what they were doing). Option: take over the surviving units of the previous mission;
- **linked cancellation**: the mission is cancelled if the designated mission fails or is cancelled.
**Values**: delay in minutes.
**Setting**: Missions window › Links (“After mission”, “Condition”, “Delay after trigger (min)”, “Take over the units of the previous mission”, “Linked cancellation”); keys `after`, `after_on`, `after_delay_min`, `take_units`, `cancel_with`. A mission already active with units can no longer wait for another mission. Loops are refused.
**AI**: chains suppression → strike (“Mission {0} chained after suppression {1}: leaves {2} min after its end, cancelled with it.”) and escort → strike (“Escort {0}: waits for {1} to start, cancelled with it.”).
**Log**: “Mission {0} started ({1} {2})”, “Mission {0} started (chain link removed)”, “Mission {0} cancelled ({1} {2})”; automatic stop “mission {0} started”.
**Limits**: a mission whose trigger can no longer fire stays waiting: the window shows it (“will not start: {0} can no longer meet the condition”).
:::

### 2.3.4 Flight size and launch threshold

:::fiche Flights and launch threshold
**Trigger**: a mission is given a flight size or a launch threshold.
**What the unit does**:
- **launch threshold**: no aircraft of the mission takes off as long as the number of aircraft ready has not reached the threshold; the assigned aircraft wait on the ground;
- **flights**: the aircraft are grouped into flights of the requested size; a flight leaves only when all its members are ready.
**Values**: 0 = no flights (each aircraft leaves as soon as it is ready); 0 = no threshold.
**Setting**: Missions window › Planning (“Aircraft per flight”, “Aircraft ready before launch”); keys `flight_size`, `min_launch`.
**AI**: flights of two; departure when two aircraft (NATO) or four (Russia) are ready; at recruit level, no threshold. If losses make the threshold unreachable, the AI lowers it (“Mission {0}: launch threshold lowered to {1} aircraft (losses while waiting).”).
**Log**: “Mission {0}: waiting for {1} aircraft ({2} ready of {3})”, “Mission {0}: launch threshold reached, {1} aircraft leave”, “Mission {0}: flight {1} airborne ({2} aircraft)”; badges “waiting for {0} aircraft” and “flights of {0}”.
**Limits**: the threshold does not lower itself for your missions: keep an eye on the badges.
:::

### 2.3.5 Waiting on the ground and timeline

The **Mission plan (timeline)** window displays, mission by mission and aircraft by aircraft, waiting on the ground, transit, time on target, return, launcher shots (fire → arrival), chain links, delays and **conflicts** (“{0} planned in {1} and {2} ({3} → {4})”). For tankers, it shows the racetrack, the estimated time on station (fuel above bingo burnt at 220 m/s and at the racetrack altitude) and the refuelling rendezvous (“{0} ({1}) joining the tanker since {2}, contact about {3}”).

:::conseil
For a complete raid: create the suppression, the strike (chained “after the suppression, ended, 5 min”), the escort (same chain link, linked cancellation to the strike), put the suppression and the strike in the same coordination group, then set the group's time. Open the timeline: if a “late” bar appears, push the time back or bring the aircraft closer.
:::

### 2.3.6 Strikes and suppressions: targets and anti-radiation missiles

:::fiche Targets of a strike
**Trigger**: aircraft of a strike in its zone, weapons free.
**What the unit does**: it fires on its own only at contacts of the targeted domains that are inside the mission's zone, with a 500 m margin for track errors; a contact outside the zone is not engaged, even within reach. The scenario's **planned targets** (volume 4, 5.9) come before the other contacts. A guided missile fired at a planned target keeps its designation to the end, even once its shooter has turned back.
**Values**: 500 m margin (STORM assumption).
**Setting**: zone and domains of the mission.
**AI**: identical.
**Log**: Engagement log.
**Limits**: a planned target keeps the position surveyed by intelligence: bearings of other emitters nearby neither move it nor rename it (volume 2, 5.4.7).
:::

:::fiche Anti-radiation missiles of a suppression of air defences
**Trigger**: aircraft of a suppression of air defences carrying anti-radiation missiles, in its zone.
**What the unit does**: it aims first at the emitting radars located inside the mission's zone, those of the **area air defence** first (a radar covering the airspace out to 80 km or more), then the others by distance. The aircraft of the mission share the emitters out: each one gets a missile before a second is fired at any of them. The missile may lose the emitter designated to it (if the radar falls silent), but does not switch to another.
**Values**: area air defence: air surveillance radar with a range of at least 80 km (STORM assumption).
**Setting**: zone of the mission; anti-radiation loadout at rearming (2.6.1).
**AI**: identical.
**Log**: Engagement log.
**Limits**: a radar switched off is neither aimed at nor hit.
:::

:::fiche Effect of an anti-radiation missile
**Trigger**: an anti-radiation missile arrives within 2.5 times its lethal radius of a unit with a radar **transmitting**, or whose radar it homed on went silent less than 10 s ago.
**What the unit does**: on land, the unit carrying the radar is **destroyed**. At sea, the ship loses all its radars: its other systems are separate and take only the ordinary damage of the hit.
**Values**: 2.5 lethal radii of the missile model; 10 s memory (game rule, STORM assumption: the fragments of a HARM arriving 19 or 20 m from a radar, beyond its lethal radius of about 12 m, used to leave it intact).
**Setting**: automatic.
**AI**: identical.
**Log**: Engagement log; damage assessment (6.5).
**Limits**: a radar that fell silent more than 10 s before the missile arrived is not hit by this effect; the missile then does only the ordinary damage of its warhead.
:::

### 2.3.7 Stand-off release

A strike can be given a **release line**: its aircraft fire their weapons from a safe distance, without entering the defended zone.

:::fiche Stand-off release
**Trigger**: strike whose **stand-off release** is switched on (Missions and objectives window, Planning section; volume 1, 9.1.6).
**What the unit does**: it climbs to the mission altitude, switches to weapons free and flies towards the centre of the zone. The **release line** is a circle of the chosen distance around that centre. Once on the line, and the release time come, it opens a single firing window, of 2 min at most, while it has rounds left for the targeted domains: automatic engagement fires at the targets of the targeted domains known in the zone (planned targets first, 2.3.6), then the aircraft turns round and goes home, without crossing the line. Outside this window, it does not fire at surface or ground targets, neither on the way in nor on the way back. An aircraft already inside the line goes home without firing.
**Values**: firing window of 2 min (STORM assumption); release distance from 1 to 2,000 km; munition flight time from 0 to 600 min, optional. With a time on target, the release time is the time on target less the munition flight time, and the departures are computed so that the aircraft reach the line at that time.
**Setting**: Missions and objectives window; scenario keys `standoff`, `release_distance_km`, `munition_transit_min` (volume 4, 6.3.2).
**AI**: the AI does not create stand-off strikes.
**Log**: AI decisions window: “Aircraft {0} ({1}) — departing for the release line.”, “— release line reached.”, “— released, returning to base.” or “— returning without release.”; on the map, the “Release line” circle.
**Limits**: the distance is yours: STORM derives it neither from the reach of the weapons nor from the known defences. Choose it within the reach of your weapons against the zone's targets, and beyond that of the defences: an aircraft none of whose weapons reaches a target from the line goes home without firing. By default, its aircraft fly straight towards the centre of the zone, even if the mission has an edited flight plan; with the game rule “Flight plan before the release line” (2.5.9), they fly that plan up to the line. Attack profiles do not apply. Switching the stand-off release off during the mission sends the aircraft waiting on the line on into an ordinary strike in the zone.
:::

Example: a command post is known 40 km behind an S-400 battery. Create a strike on a 5 km zone around it, arm your aircraft with cruise missiles reaching 250 km, switch the stand-off release on with a release distance of 150 km and, if you aim at a precise time, a munition flight time of 12 min. The aircraft leave so as to reach the line 12 min before the time on target, fire, and go home without entering the battery's bubble.

:::conseil
Pair a stand-off strike with an escort with escort jamming (2.4.6): the jamming lasts until the last munition of the package arrives, even after the aircraft have turned round.
:::
