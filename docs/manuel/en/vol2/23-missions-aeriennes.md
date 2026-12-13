## 2.3 Air missions

### 2.3.1 Principle

A mission is a standing order given to a group of aircraft. You **define** it at staff level (without delay), you **assign** units to it (the order goes through the network and its delays), then the engine flies each assigned aircraft, second by second, with the orders you would give it yourself: go to the zone, patrol, switch to weapons free, go home. Firing is left to the rules of engagement and automatic engagement.

**Creation**: Command › New mission… menu (or F11), choice of type, of altitude (buttons 150, 1,000, 3,000, 6,000 and 9,000 m; 6,000 m by default, 9,000 m offered for airborne early warning), then drawing the zone on the map (“press at the centre, drag for the radius; Escape to give up”). The selection can be assigned to it straight away. An escort is created by choosing the escorted mission (“Create the escort”). The **Missions** window lists your missions, their units, their links, their planning, their flight plan and their air logistics. The **Mission plan (timeline)** window shows how they unfold over time.

:::attention
For a **strike**, the 6,000 m button offered by default actually creates a strike at **300 m**. If you want a medium-altitude strike, explicitly choose another altitude, or correct the altitude of the legs in the flight plan (2.4).
:::

**States of a mission**: “active”, “waiting” (for its trigger), “done”, “failed”, “cancelled”. A mission fails when it has had units and has none left (all lost or withdrawn). Missions that end by themselves (sweep, strike, suppression, reconnaissance, escort, single transport) are done when all their aircraft are on the way home; the others (patrol, airborne early warning, tanker) last until they are cancelled; an electronic support ends at its end time or with its linked missions.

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
**What the unit does**: it climbs to the mission altitude, switches to weapons free and flies towards the centre of the zone at 250 m/s. Aircraft that leave together arrive together (2.3.6). In the zone, automatic engagement fires at the targets of the targeted domains known to the side's picture. It goes home when it has no weapons left for these domains, or when it has fired nothing for 5 min over the zone. For lack of a task in the zone, it searches the zone at 70 % of its maximum speed. Attack profiles (routing around, low altitude, pop-up) apply from its departure towards the zone (2.5).
**Values**: 5 min without firing in the zone (STORM assumption).
**Setting**: Missions window (type, domains, altitude); key `kind = "frappe"`, `domains`.
**AI**: strike of four aircraft on its main effort when targets are known there (2.7).
**Log**: Engagement log for shots and their effects.
**Limits**: the strike uses only targets known to the side's picture; without prior reconnaissance, it circles for 5 min then goes home. It is judged “done” as soon as all its aircraft go home, whatever the reason: a strike all of whose aircraft turn back at bingo or damaged before the target is therefore also “done”.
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
**What the unit does**: as a strike, against all the known surface and ground targets in the zone. When rearming, the loadout chosen favours anti-radiation missiles (2.6.1), which home on emitting radars.
**Values**: as for the strike.
**Setting**: Missions window; key `kind = "suppression"`.
**AI**: in NATO doctrine, before each strike on a zone defended by a known air defence; the strike leaves 5 min after the end of the suppression.
**Log**: as for the strike.
**Limits**: the mission itself does not give radars priority over other targets; no escort jamming or attack decoys.
:::

:::fiche Escort
**Trigger**: aircraft assigned to an “escort” mission for another air mission.
**What the unit does**: it switches to weapons free and follows the first aircraft of the escorted mission still on the mission, 1,000 m above it, at 90 % of its maximum speed. If no escorted aircraft is still on the mission, it goes home. The escort ends when the escorted mission is no longer active.
**Values**: +1,000 m, 90 % of maximum speed (STORM assumptions).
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
**Setting**: Missions window; key `kind = "ravitailleur"`. Only aircraft in the database's “tanker” category give fuel.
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
