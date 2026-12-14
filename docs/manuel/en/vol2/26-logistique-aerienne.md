## 2.6 Air logistics

Air logistics covers what the squadrons do on their own for the side's missions: choosing weapons when rearming, holding a patrol permanently by organising the relief, borrowing an aircraft from the base to provide relief, and refuelling in the air. Each behaviour is set for the side and, mission by mission, on top of the side setting.

### 2.6.1 Settings

| Option | Default | Where |
|---|---|---|
| Automatic loadout | on | Doctrine and ROE › Air logistics (side); Missions › Air logistics (mission); scenario `[[air_logistics]] loadout`, mission key `auto_loadout` |
| Continuous patrol | off | the same; scenario `relief`, mission key `continuous` |
| Air-to-air refuelling | on | the same; scenario `aar`, mission key `refuel` |
| Relief from the base | off | the same; scenario `relief_pool`, mission key `relief_pool` |
| Imposed loadout | free (automatic choice) | Missions › Air logistics › “Imposed loadout”; mission key `loadout` |
| Loadout ordered for an aircraft | automatic | aircraft card, “Rearming” line; radial menu “Rearm with…” |

“What the squadrons do on their own for the side's missions; a mission's own setting (Missions window) wins over the side's.” In the Missions window, the continuous patrol and relief from the base are displayed only for station missions (patrol, airborne early warning, tanker).

Air logistics decisions are written in the AI decisions window (Ares mode) and at the debriefing; during the simulation, the unit card displays the state of each aircraft on the “Air logistics” line: “joining tanker {0}”, “refuelling from {0} ({1} kg received)”, “relieved on station by {0}”, “leaving station with no relief”, “relieving {0} on station”, “held on the ground in reserve (continuous patrol)”. For a tanker, the “Fuel available to give” line gives what it can still give.

### 2.6.2 Weapons chosen when rearming

:::fiche Automatic loadout
**Trigger**: an aircraft on the ground at a base (or on a deck) with a stock of weapons, assigned to a mission, whose platform has published loadouts (database value).
**What the unit does**: from the published loadouts of its platform that the stock allows it to make up (counting what it already has on board), it takes the one that best suits the mission, if it is better than what it is carrying. What it is carrying goes back to the stock, the new loadout comes out of it. Changing loadout keeps it on the ground for at least 20 min. Decoys stay as they are.
**Values**: order of preference (STORM assumptions), compared criterion by criterion:

| Mission | 1st criterion | 2nd criterion | 3rd criterion |
|---|---|---|---|
| Patrol, sweep, escort | air-to-air weapons | air-to-air weapons reaching 50 km or more | — |
| Strike | weapons against the targeted domains | air-to-air weapons (self-defence) | — |
| Suppression of air defences | anti-radiation missiles | weapons against surface and ground | air-to-air weapons |

Minimum time on the ground to change loadout: 20 min (included in a 45 min turnaround).
**Setting**: “Automatic loadout”: “When rearming, the aircraft takes from its base's stock the published loadout of its platform that suits the mission (air-to-air for a patrol, against the targeted domains for a strike, anti-radiation for a suppression).”
**AI**: on.
**Log**: “Aircraft {0}: takes the configuration ‘{1}’ for mission {2} (better suited to the mission): {4} suitable rounds instead of {5}.”
**Limits**: with no published loadouts for the platform, or no stock at the base, nothing changes. Reconnaissance, early warning, refuelling and transport missions and naval patrols do not choose weapons.
:::

:::fiche Imposed loadout and nations
**Trigger**: you impose a published loadout on the aircraft of a platform in a mission.
**What the unit does**: each aircraft of this platform takes it when rearming if the stock allows, even if another would suit better. A loadout reserved for other nations (for example a missile that the aircraft's nation does not use, database value) is refused, even when imposed: the aircraft keeps its weapons.
**Values**: not applicable.
**Setting**: Missions window › Air logistics › “Imposed loadout”: “Published loadout imposed on the mission's aircraft; free: the automatic choice applies.” Loadouts of another nation are greyed out there (“other nation”) or marked (“barred to some aircraft”).
**AI**: the AI does not impose loadouts.
**Log**: “Aircraft {0}: takes the configuration ‘{1}’ for mission {2} (imposed for the mission): {4} suitable rounds instead of {5}.”; “Aircraft {0}: the configuration ‘{1}’ imposed for mission {2} is not in the stock of its base; it keeps its weapons.”; “Aircraft {0}: the configuration ‘{1}’ imposed for mission {2} is barred to its nation; it keeps its weapons.”
**Limits**: “No aircraft of the mission has a published loadout.” indicates that there is nothing to choose.
:::

:::fiche Loadout ordered for an aircraft
**Trigger**: you order one of your aircraft the loadout it will take at its rearmings: a published loadout of its type or a loadout template (templates file, read when the scenario starts).
**What the unit does**: on the ground at its base (or on its deck), once per turnaround, it gives what it carries back to the stock and takes the loadout ordered from it, if the stock (with what it has aboard) allows. The order wins over the automatic loadout and over the loadout imposed on the mission; it stands until you go back to “Automatic”. Changing the loadout keeps it on the ground at least 20 min. Decoys stay as they are. Otherwise the order is refused and the aircraft keeps its weapons; it is tried again at the next rearming.
**Values**: refused when the base has no munition stock, when all its depots are out of action, when the loadout is another nation's, or when rounds are missing (each named with the number wanted and what is available). A template heavier than the aircraft's payload, or with a store that does not fit it, is not offered.
**Setting**: aircraft card, “Rearming” line; radial menu “Rearm with…” (this aircraft and those of the same type in the selection).
**AI**: the AI does not order loadouts for an aircraft; it does not use loadout templates.
**Log**: “Aircraft {0}: rearmed with ‘{1}’, as ordered.”; “Aircraft {0}: rearming with ‘{1}’ refused, the stock of its base lacks: {2} …; it keeps its weapons.”; “… its base has no munition stock …”; “… the ammunition depots of its base are out of action …”; “… this configuration is not used by its nation …”. The reason is also shown under the card's “Rearming” line.
**Limits**: with no published loadout and no template for its type, the “Rearming” line does not appear.
:::

### 2.6.3 Continuous patrol

:::fiche Continuous patrol
**Trigger**: combat air patrol, airborne early warning or tanker mission, option on, at least two aircraft (or relief from the base on).
**What the unit does**: the aircraft are divided between the station (half, rounded up) and a reserve held on the ground at the end of its turnaround. For each aircraft on station, the squadron estimates the time remaining before its bingo (at the current fuel flow) and the time the first reserve aircraft would need to reach the edge of the zone (waiting for the end of turnaround, 60 s for take-off, transit at 250 m/s). The reserve takes off in time to arrive 5 min before the relieved aircraft must leave. A station that is short of an aircraft (lost, gone home) immediately receives a reserve aircraft.
**Values**:

| Quantity | Value |
|---|---|
| Aircraft on station | half, rounded up (3 of 5, 2 of 4) |
| Relief margin | 5 min before the bingo of the relieved aircraft (STORM assumption) |
| Bingo taken into account | 1.05 times the bingo |

**Setting**: “Continuous patrol”: “Half the aircraft hold the station, the others wait on the ground and take off in time to relieve each aircraft before its bingo fuel (patrol, early warning, tanker).”
**AI**: on (both doctrines require it): “Side doctrine: air logistics ‘continuous patrols’ switched on.”
**Log**: “Aircraft {0}: held on the ground in reserve of the continuous patrol {1} ({2} on station of {3}).”; “Aircraft {0}: takes off from the reserve, patrol {1} short of aircraft ({2} on station of {3}).”; “Aircraft {0}: takes off to relieve aircraft {1} on patrol {2} (its bingo in {3} min, relief there in {4} min).”; “Aircraft {0}: leaves patrol {1} with no relief available.”
**Limits**: with no reserve available, the aircraft leaves the station anyway at its bingo; the station thins out. The sweep has no relief.
:::

Example: a patrol of four Rafales 350 km from their base. Two hold the racetrack, two wait on the ground. The transit of a reserve aircraft takes 60 s + 350,000 / 250 ≈ 24 min. When an aircraft on station has only 29 min left before its bingo (24 min of transit + 5 min of margin), its relief takes off; it arrives when the first still has 5 min, then the latter goes home, turns around in 45 min and in turn becomes the reserve.

:::fiche Relief from the base
**Trigger**: continuous patrol with no reserve aircraft, option on, an aircraft on station must be relieved.
**What the unit does**: the squadron borrows an aircraft of the same type, with no mission, on the ground at the same base (within 3 km of the base of the relieved aircraft), ready at the end of its turnaround or on alert within 15 min at most: the earliest ready, then the lowest number. The borrowed aircraft joins the mission and takes off in time, like a reserve. The relieved aircraft leaves the mission when it goes home: the mission keeps its size (an exchange, not a reinforcement).
**Values**: alert within 15 min at most.
**Setting**: “Relief from the base”: “A continuous patrol with no reserve aircraft left borrows an aircraft of the same type with no mission at the same base to relieve an aircraft due to leave; the relieved aircraft leaves the mission when it heads home.”
**AI**: on (both doctrines require it): “Side doctrine: air logistics ‘relief by aircraft of the base’ switched on.”
**Log**: “Aircraft {0}: borrowed from its base to relieve aircraft {1} on patrol {2}, no reserve left (its bingo in {3} min, relief there in {4} min).”; “Aircraft {0}: leaves patrol {1} on its way home, aircraft {2} borrowed from the base keeps its place.”
**Limits**: relief from the base takes aircraft you may have intended for something else; it takes only aircraft without a mission.
:::

### 2.6.4 Air-to-air refuelling

:::fiche Departure towards the tanker
**Trigger**: an aircraft of a mission that allows refuelling, whose fuel falls to what it needs to go home (1.05 times the bingo) plus what it needs to join a tanker of its side on station.
**What the unit does**: instead of going home, it joins the nearest tanker on station, at 250 m/s and at the tanker's altitude.
**Values**:

| Condition | Value |
|---|---|
| Tanker searched for up to | 400 km |
| Fuel the tanker must be able to give | at least 1,000 kg |
| Fuel of the aircraft on arriving at the tanker | at least 10 % of its tanks |
| Tanker “on station” | on the racetrack of an active refuelling mission |

**Setting**: “Air-to-air refuelling”: “An aircraft short of fuel joins the nearest tanker on station instead of going home, fills up, then resumes its mission.”
**AI**: on.
**Log**: “Aircraft {0}: goes to refuel from tanker {1} instead of going home (mission {2}, {3} km, fuel {4} kg, bingo {5} kg).”
**Limits**: as long as it is joining the tanker or refuelling, the aircraft does not go home at its bingo; it is the abandonment of the refuelling that sends it back.
:::

:::fiche Rendezvous and contact
**Trigger**: aircraft on its way to its tanker.
**What the unit does**: it flies an interception route towards the point where the tanker will be when it gets there (the tanker flying back and forth on its racetrack), at 250 m/s; within 20 km, it closes at the tanker's speed plus a catch-up speed proportional to the gap (between 30 and 80 m/s). At 3 km, it is **in contact**: fuel flows. It then holds its position on the tanker's flank (left pod for the first receiver, right for the second), flying parallel to it and adjusting its speed to the gap. It keeps its position up to 15 km, but fuel flows only within 3 km. A tanker serves **two receivers at a time**; the others wait near it. With a receiver in contact, the tanker holds its heading instead of turning, up to 40 km beyond its zone.
**Values**:

| Quantity | Value (STORM assumptions) |
|---|---|
| Transfer rate | 1,000 kg/min per receiver (of the order of a drogue; a boom is faster) |
| Simultaneous receivers | 2 |
| Contact distance | 3 km |
| Contact broken | 15 km |
| Final approach | within 20 km, catch-up of 30 to 80 m/s |
| Full tanks reached | 98 % of the tanks |
| Fuel the tanker keeps | 1.25 times its own bingo |

**Setting**: automatic.
**AI**: identical.
**Log**: “Aircraft {0}: refuelled from tanker {1} ({2} kg, now {3} kg), takes its mission up again.”; timeline “{0} ({1}) refuelling since {2}”.
**Limits**: in the interception calculation, each turn of the tanker at the end of its racetrack counts as a navigation half-turn (radius v²/(g·√(n²−1)), load factor 2.5) during which it is taken as staying at the turning point; all receivers are compatible with all tankers.
:::

Example: a Rafale (4,700 kg internal, database value) arrives in contact with 1,500 kg. Filling to 98 % makes 4,606 kg: it receives about 3,100 kg, i.e. a little over 3 min of transfer. A KC-135R carries 90,718 kg (database value); it keeps 1.25 times its bingo and gives the rest, which is enough to fill up about twenty fighters if it is close to its base.

:::fiche Abandoning the refuelling
**Trigger**: the aircraft has left its mission, the tanker is lost or has gone home, the tanker has nothing left to give, or the rendezvous and refuelling last more than 45 min.
**What the unit does**: if it is at bingo, if it has left its mission or if it was refuelling on the way home, it goes home; otherwise it resumes its mission with what it has received.
**Values**: 45 min at most (STORM assumption).
**Setting**: automatic.
**AI**: identical.
**Log**: “Aircraft {0}: refuelling from tanker {1} stopped, {2} ({3} kg received).” with {2} = “it left its mission”, “the tanker is lost or gone home”, “the tanker has no fuel left to give”, “too long to join the tanker”.
**Limits**: none.
:::

:::fiche Refuelling on the way home
**Trigger**: an aircraft going home to its base sees its fuel fall below 95 % of its bingo (it is eating into its reserve), and its mission (or its side, if it has no mission) allows refuelling.
**What the unit does**: it diverts to the nearest tanker of its side on station, if it can reach it with at least 5 % of its tanks and the tanker can give at least 1,000 kg; once full, it resumes its route to its base.
**Values**: threshold 95 % of the bingo; reserve on arrival 5 %; tanker up to 400 km.
**Setting**: “Air-to-air refuelling” option.
**AI**: identical.
**Log**: “Aircraft {0}: short of fuel on its way home, diverts to tanker {1} ({2} km, fuel {3} kg, needs {4} kg).”; “Aircraft {0}: refuelled from tanker {1} ({2} kg, now {3} kg), goes home.”
**Limits**: useful above all after a long evasion or a strong headwind, which have eaten the bingo margin.
:::

:::conseil
Place the racetrack of your tankers on the route of your patrols, out of reach of known defences, and cover it: a tanker shot down leaves its receivers with no way out. The timeline shows the estimated time on station of each tanker and the rendezvous in progress.
:::

:::attention
A continuous patrol of tankers makes sense only with at least two tankers: with only one, there is no reserve, and the tanker leaves the station at its bingo with no relief.
:::
