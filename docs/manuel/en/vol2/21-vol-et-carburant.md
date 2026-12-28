## 2.1 Flight and fuel

### 2.1.1 The aircraft flight model

When the scenario is loaded, each aircraft type receives a flight model built from its database values: empty mass, internal fuel, maximum load factor, engine thrust and performance tables. For each altitude band, these tables give four throttle settings: **loiter** (minimum-drag speed), **cruise**, **military power** and, for aircraft that have it, **afterburner** (or emergency power), each with its speed and fuel flow.

From them the engine derives, for each altitude band, a two-term drag law:

- a **friction drag**, which grows with the square of the speed and with air density;
- an **induced drag**, due to lift, which grows with the square of the load factor and the square of the mass, and decreases as speed increases.

The calibration is done so that steady flight reproduces the tables exactly: at cruise speed and in level flight, the aircraft burns exactly the database cruise fuel flow. Any manoeuvre (accelerating, climbing, turning hard) demands additional thrust, which the model pays for in fuel.

:::fiche Available thrust and altitude
**Trigger**: permanent, at each calculation step (ten times per second).
**What the unit does**: the maximum thrust of the engines decreases with air density; the engine recomputes it according to the actual altitude of the aircraft, between the bands of the database.
**Values**: available thrust relative to sea level (standard atmosphere):

| Altitude | Air density | Available thrust |
|---|---|---|
| 0 m | 1.225 kg/m³ | 100 % |
| 3,000 m | 0.909 kg/m³ | 81 % |
| 6,000 m | 0.660 kg/m³ | 65 % |
| 9,000 m | 0.466 kg/m³ | 51 % |
| 11,000 m | 0.364 kg/m³ | 43 % |
| 13,000 m | 0.265 kg/m³ | 34 % |

Without thrust data (turboprops, piston engines), the engine assumes a thrust-to-weight ratio of 0.3 at full load (STORM assumption).
**Setting**: automatic.
**AI**: identical for the AI.
**Log**: none.
**Limits**: for most aircraft, the performance tables are estimates reconstructed from the published thrust and specific fuel consumption.
:::

Example: a Rafale at 9,000 m has only about half the thrust of its M88s at sea level. Its maximum speed there is nevertheless higher, because the air is less dense and brakes less; on the other hand, its ability to sustain a turn and to regain energy is much lower than at low altitude.

:::fiche Ordered speed, throttle and afterburner
**Trigger**: at each change of ordered speed (order, mission, flight plan, evasion).
**What the unit does**: the aircraft accelerates or slows towards the ordered speed, bounded between its minimum speed and its maximum speed at the current altitude. If the speed requested exceeds the maximum speed at military power by more than 1 %, it lights the afterburner. Acceleration is limited to 0.5 g and by excess power.
**Values**:

| Quantity | Value |
|---|---|
| Minimum speed | 60 % of the loiter speed for the altitude |
| Stall speed (lift limit in a turn) | 50 % of the loiter speed |
| Maximum acceleration or deceleration | 0.5 g |
| Afterburner | as soon as the ordered speed exceeds the military-power speed by 1 % |

**Setting**: speed in the unit card (Conduct), speed and throttle of each leg of the flight plan (2.4). A “Stop” order given to an aircraft puts it at its loiter speed: an aircraft does not stand still.
**AI**: identical.
**Log**: none.
**Limits**: the aircraft never goes below its minimum speed: if it no longer has the energy to hold it, it trades altitude for speed.
:::

:::attention
The afterburner is very expensive. With the database tables, its fuel flow is commonly three to four times that of military power. It also multiplies by about 2.85 the distance at which an infrared sensor detects you from behind (see 2.5.7).
:::

:::fiche Climb and descent
**Trigger**: difference between the ordered altitude and the actual altitude.
**What the unit does**: the vertical speed requested is proportional to the difference (5 % of the difference per second), bounded between a descent of 25 % of the speed and a climb of 60 % of the speed. The climb only gets the excess power left once the requested acceleration has been paid for: speed comes first. A descent gives its energy back to speed. When slowing down and climbing are requested at the same time, the energy released by slowing down goes to the climb. An aircraft that must climb more than 300 m while its ordered speed takes 90 % of its thrust or more climbs at its cruise speed, then speeds up once at the wanted altitude.
**Values**: 1,000 m below the ordered altitude, the aircraft requests 50 m/s of climb; at 250 m/s (486 kt), it descends at no more than 62 m/s. At the ceiling, the climb stops.
**Setting**: altitude in the unit card, altitude of the mission, altitude of each leg of the flight plan.
**AI**: identical.
**Log**: none.
**Limits**: without fuel, thrust falls to zero and the aircraft glides, descending by at least 5 % of its speed per second.
:::

:::fiche Ceiling
**Trigger**: ordered altitude above the ceiling of the model.
**What the unit does**: the aircraft climbs to the ceiling and holds there.
**Values**: the ceiling of the model is the highest altitude covered by the performance tables, at least 6,000 m for an aircraft and 3,000 m for a helicopter. It may differ from the published ceiling.
**Setting**: automatic.
**AI**: identical.
**Log**: none.
**Limits**: the thrust, which decreases with altitude, reduces the climb well before the ceiling in any case.
:::

:::fiche Minimum safe height
**Trigger**: aircraft or helicopter in flight over land.
**What the unit does**: it does not go below 150 m above the highest ground read under it, 2 km and 5 km ahead, even if the ordered altitude is lower. It is a floor on the ordered altitude, not a collision: the relief does not bring the aircraft down.
**Values**: 150 m (STORM assumption, about 500 ft, the usual minimum height over open country).
**Setting**: automatic.
**AI**: identical.
**Log**: none.
**Limits**: over water, no floor: a dipping helicopter or a maritime patrol aircraft flies as low as ordered. The low-level flight of the attack profile (2.5.8) keeps its own terrain following, at 100 m.
:::

:::fiche Turn
**Trigger**: difference between the ordered heading and the actual heading.
**What the unit does**: the turn rate requested is proportional to the heading difference; it is limited by three ceilings: the load factor the pilot accepts, the structural load factor of the aircraft (database value) and lift (the load factor cannot exceed the square of the ratio between the speed and the stall speed). In navigation, the turn is also limited to what the thrust in use can sustain, so that the aircraft does not lose its speed: military power, or afterburner when the aircraft flies faster than military power holds, and never less than 1.15 g. An aircraft sent by a “Go to” order towards a point inside its turning circle cannot reach it by turning: it flies straight on until the point is out of the circle, then turns back towards it. Turning increases induced drag, and therefore fuel consumption.
**Values**:

| Situation | Accepted load factor |
|---|---|
| Navigation (routes, patrols, return) | 2.5 g (bank of about 66°), within the limit of what the thrust in use sustains (1.15 g at least) |
| Air tactics (crank, notch) | 4 g |
| Missile evasion | structural load factor of the aircraft (9 g for a Rafale or an F-16, database value) |

Corresponding turn rates at 250 m/s: 5.1°/s at 2.5 g, 8.7°/s at 4 g, 20.1°/s at 9 g. At 150 m/s and 2.5 g: 8.6°/s.
**Setting**: automatic.
**AI**: identical.
**Log**: none.
**Limits**: when evading, the turn is not limited to thrust: the aircraft loses speed like a real fighter in a hard turn. For lack of published data, the structural load factor is 8 for a fighter, 7 for an attack or training aircraft, 3 for a bomber or a helicopter, 2.5 for the others (STORM assumptions).
:::

:::fiche Wind
**Trigger**: permanent.
**What the unit does**: the wind at the aircraft's altitude, taken from the scenario's weather field, is added to its airspeed to give its track and ground speed. To reach a point, the aircraft corrects its heading for the drift due to the crosswind.
**Values**: the drift correction is capped (crosswind at most 90 % of the airspeed).
**Setting**: scenario weather.
**AI**: identical.
**Log**: none.
**Limits**: the return level (bingo) does not read the actual wind; it adds a flat margin of 15 % (see below). A strong headwind on the way back can therefore eat into the reserve.
:::

### 2.1.2 Fuel

The instantaneous fuel flow is interpolated in the database tables according to the thrust actually demanded: in steady flight, it equals the table flow; when accelerating, climbing or turning, it grows with the additional thrust; with the engine at idle in a descent, it falls to 30 % of the loiter flow. The mass decreases as fuel is burnt, which reduces induced drag.

:::fiche Return level (bingo)
**Trigger**: recomputed every second for any aircraft that has a home base.
**What the unit does**: as soon as its fuel covers only the return trip, the aircraft goes home to its base, whatever it is doing: patrol, transit, loitering over a target, player order. An evasion in progress is completed first. An aircraft that is joining a tanker or refuelling does not go home at its bingo: it is air logistics that sends it back if the refuelling fails (2.6).
**Values**: bingo = fuel to cover the great-circle distance to the base at the cruise speed for the current altitude, increased by 15 % (wind, descent, approach), plus a reserve of 10 % of the tanks. An aircraft on a mission is sent back a little earlier, at 1.05 times its bingo. When its mission's flight plan has egress points, the way home is counted through them, and the aircraft flies them to return.
**Setting**: automatic. The unit card displays the threshold: “Return to base: automatic at bingo ({0} kg)”, or “impossible: no home base”. The automatic stop “fuel at threshold” (Time › Automatic stops menu) pauses the simulation: “{0} at fuel threshold”.
**AI**: identical.
**Log**: Unit reasoning window: “Going home: fuel at the return threshold (bingo).”
**Limits**: the calculation is made at the current altitude; an aircraft returning from very low altitude then climbs to its cruise altitude (see below) and burns less than the estimate, which works in its favour.
:::

Worked example (illustrative values): a fighter carrying 4,700 kg of internal fuel is patrolling 400 km from its base. At its altitude, its cruise is 230 m/s for 0.8 kg/s. The trip takes 400,000 / 230 ≈ 1,740 s, i.e. 1,390 kg; with the 15 % margin: 1,600 kg; with the 10 % reserve (470 kg): bingo ≈ 2,070 kg. On a mission, it leaves the station at about 2,170 kg.

:::fiche Return to base
**Trigger**: bingo, “Return to base” order, end of mission, weapons expended, aircraft damaged.
**What the unit does**: it flies towards its base at its cruise speed. A jet aircraft more than 100 km from its base climbs to its cruise altitude, where it burns two to three times less than at sea level. In the last 60 kilometres, it descends gradually towards its base. On arriving within 2 km, it is landed and its turnaround begins (2.2).
**Values**:

| Quantity | Value |
|---|---|
| Return altitude (jet aircraft more than 100 km away) | 80 % of the model ceiling, at most 9,000 m |
| Maximum altitude on approach | base altitude + 300 m + 5 % of the remaining distance (3,300 m at 60 km, 1,300 m at 20 km) |
| Landing distance | 2 km |

**Setting**: “Return to base” order; automatic in the other cases.
**AI**: identical.
**Log**: task displayed “returning to base”; Engagement log “damaged, mission aborted” when the return follows a hit.
**Limits**: no approach pattern or queue on a land runway; several aircraft can land together.
:::

:::fiche Airborne aircraft without orders
**Trigger**: an airborne aircraft no longer has a task (end of transit without a mission, “Stop” order).
**What the unit does**: it circles on the spot at its loiter speed, in a permanent navigation turn (an orbit of a few kilometres), until its bingo. An aircraft sent to a point resumes, after an evasion, its transit towards that point.
**Values**: loiter speed for the altitude.
**Setting**: automatic.
**AI**: the AI sends the aircraft it is not using back to their base.
**Log**: task “waiting”.
**Limits**: none.
:::

:::fiche Range of jet drones and reconnaissance aircraft
**Trigger**: when the equipment database is prepared, for each jet aircraft whose performance tables are reconstructed.
**What the unit does**: the aircraft's fuel flows are corrected by a single factor, so that its range on internal fuel, at its best-range altitude, equals the published range. Without a published range on internal fuel, the aircraft takes the mean factor of its group: combat aircraft on one side, large airframes derived from airliners or business jets on the other (early warning, electronic warfare, transport, tanker, maritime patrol). Jet drones and reconnaissance aircraft derived from airliners or business jets carry no external tanks. Their published ferry range is therefore their range on internal fuel: their fuel flows are corrected on it. They do not enter the group means.
**Values**:

| Aircraft | Published range | Range in STORM |
|---|---|---|
| RQ-4B Global Hawk (drone) | 22,780 km | about 23,500 km |
| MQ-4C Triton (drone) | 13,705 km | about 14,000 km |

A reconnaissance aircraft is grouped with the large airframes if the database gives it no maximum load factor or one of 5 g at most (Gulfstream, RC-135: 2.5 to 3 g); above that (reconnaissance fighters, 7 g or more), it is grouped with the combat aircraft and may carry external tanks.
**Setting**: automatic.
**AI**: identical.
**Log**: none.
**Limits**: the range obtained in flight differs slightly from the published range: wind, climb, turns and the actual flight altitude. For an aircraft without a published range on internal fuel, the group's mean factor cannot give more than its published ferry range.
:::

:::fiche Drop tanks
**Trigger**: an aircraft whose stores include drop tanks (published configurations of the combat aircraft that carry them in service, or stores set by the scenario).
**What the unit does**: it takes off with full tanks: their fuel is added to that of the internal tanks, at the start of the simulation and at each take-off. It burns the drop tanks' fuel first. While some is left, it carries their empty mass and their drag; once empty, they are dropped and the aircraft regains its clean drag. An aircraft evading a missile drops its tanks at once, even full: the fuel they held is lost. Air-to-air refuelling also fills the tanks still carried.
**Values**: fuel and empty mass: database data (a pair of 1,000 l tanks carries about 1,600 kg of fuel); parasite drag: +10 % of the clean aircraft's per tank carried (STORM assumption).
**Setting**: the aircraft's stores (configuration chosen, or the scenario's `stores` key).
**AI**: identical.
**Log**: the fuel gauge of the card counts the drop tanks; they appear in the weapons under the name “drop tank”.
**Limits**: tanks are dropped only once empty or when evading; no drop on order.
:::

:::fiche Ground alert
**Trigger**: aircraft put on alert at its base by the scenario.
**What the unit does**: armed and fuelled, it waits on the ground for an order, with no time limit. As soon as it receives one (go to a point, attack, escort, mission), it takes off with no turnaround delay. Back at its base, it is turned around like any aircraft (2.2).
**Values**: not applicable.
**Setting**: key `alert = true` of a based air unit (volume 4, 5.2.3).
**AI**: identical.
**Log**: task “on the ground · on alert, awaiting an order”; Unit reasoning “On the ground, on alert: takes off as soon as it is given an order (Go to, take-off, mission).”
**Limits**: none.
:::

:::fiche Escort order
**Trigger**: **Escort** order given to an aircraft, a ship or a submarine, on a unit of its side or on a contact (volume 1, 6.9).
**What the unit does**: every second, it heads for its station, aiming at where its target will be a minute later, at the target's speed plus what closes the gap in a minute (within a catch-up margin, without exceeding its maximum speed); an aircraft takes its target's altitude. An aircraft on ground alert takes off to join it. If the escorted contact disappears from the side's picture, the escort heads for its last position, for 3 min at most, and takes up the nearest contact of the same domain that appears there, under another number, within a 30 km radius that widens by 300 m per second lost.
**Values**: an aircraft's station 1 km from an intercepted aircraft, on its right rear quarter (1.5 km from a friendly aircraft); ship 3 km astern of its target, submarine 5 km; catch-up at most +60 m/s for an aircraft, +6 m/s for a ship (STORM assumptions).
**Setting**: menu of a contact or of one of your units, “Escort” entry.
**AI**: the AI does not give this order.
**Log**: task “Escorting {0}”; message area “{0} unit(s) escorting {1}”.
**Limits**: the order ends when the target is lost for good, destroyed or gone home, when the escort goes home or is destroyed, and at any other order (route, speed, heading, attack, mission). The escort does not change the rules of engagement.
:::

### 2.1.3 Helicopters

Rotary-wing aircraft have a simpler model, based on the speeds and fuel flows of the database.

:::fiche Helicopter flight
**Trigger**: permanent.
**What the unit does**: the helicopter accelerates or slows towards the ordered speed and can hold a hover (zero speed). It turns quickly at low speed (rotation on the spot) and at the standard rate above that. Its vertical speed is proportional to the altitude difference. Its fuel flow is interpolated according to speed; in a hover, it burns 110 % of the loiter flow.
**Values**:

| Quantity | Value |
|---|---|
| Maximum acceleration | 2.5 m/s² |
| Turn rate below 30 m/s | 15°/s |
| Turn rate above 30 m/s | 3°/s (standard rate) |
| Maximum vertical speed | 8 m/s |
| Fuel flow in a hover | 110 % of the loiter flow |
| Out of fuel | descent at 10 m/s |

**Setting**: as for an aircraft; “Stop” puts the helicopter in a hover.
**AI**: identical; the AI keeps airborne the dipping-sonar helicopters used around its ships.
**Log**: none.
**Limits**: no autorotation, no ground effect, no hover mass limit according to altitude and temperature. Helicopters do not climb to a cruise altitude to go home.
:::

### 2.1.4 Drones

Drones fly with the same model as the aircraft and helicopters of their category. Three particular features distinguish them.

:::fiche Battery-powered drones
**Trigger**: drone for which the database gives only electric propulsion.
**What the unit does**: its reserve is the energy of its battery and not a mass of fuel; its mass remains its take-off mass throughout the flight. Its return level is computed like a fuel bingo, in energy.
**Values**: reserve of 10 % of the battery, margin of 15 %, as for fuel.
**Setting**: automatic. The automatic stop “battery at threshold” reports: “{0} at battery threshold”.
**AI**: identical.
**Log**: Unit reasoning: “Going home: battery at the return threshold (bingo).”
**Limits**: no effect of cold on the battery, no degradation with age.
:::

:::fiche Operator link
**Trigger**: permanent, for a drone that carries no communication means of its own in the database.
**What the unit does**: the drone is connected to its side by its operator's link. As long as the link holds, it receives orders and passes what it sees to the side's tactical picture. Out of reach, its orders remain waiting and its detections no longer reach the side. A drone steered over a radio, FPV radio or fibre link then follows a lost-link procedure: it holds its position for 5 min (idle orbit, hover or stop), its mission giving it no order; then, still without a link, it returns to its base or its launch point, and waits there. If the link comes back while holding or returning, it takes up its last order again (task, mission, speed). A fibre drone does not go farther from its launch point than the length of its fibre: an order beyond is cut short at the fibre's circle, and it stops before crossing it.
**Values**:

| Link | Range | Conditions |
|---|---|---|
| Operator radio link | 300 km | line of sight to a friendly unit with a network means; can be jammed |
| Control radio of an FPV drone | 10 km | line of sight; can be jammed; weak transmitter (1 W) |
| Optical fibre | length of the spool (10 km for lack of data) | no line of sight needed; can be neither jammed nor intercepted |
| Satellite link (commercial or military) | no distance limit | goes through the control station; the military link requires the coverage of one of the side's communication satellites |

**Attack by an FPV drone**: the Attack order sends the drone to the ground contact. On arrival, a single draw decides: a 30% chance of reaching the target by day, 15% at night. A tank that is reached is destroyed one time in three, a carrier or an infantry fighting vehicle 45 times in 100; otherwise it may be immobilised, or lose its weapon, its optics or a crew member, and hits add up. Expect about ten drones by day for a tank and seven for an infantry fighting vehicle. On other targets, the effect is that of an RPG-7 round. The drone is lost either way. It does not evade during the attack and can be shot down on its way. Link lost or end of the fibre reached: the attack stops. Target gone: the attack stops and the drone remains available. Neither automatic fire nor the AI starts this attack. These values are STORM assumptions.
**Setting**: automatic; enemy jammers and yours act on these links.
**AI**: the AI does not commit a drone whose satellite link is cut, keeps its drones away from a zone where satellite positioning jamming is known, and switches off its own jammers when its drones operate nearby with no air threat.
**Log**: unit card, Network section; Unit reasoning for waiting orders and the lost link; Log: “{0}: operator link lost, holding its position ({1} min before returning)”, “… returning to its base or launch point”, “{0}: operator link back, last order taken up again”, “{0}: at the end of its fibre ({1} km from its launch point), stops”.
**Limits**: underwater drones and decoy drones, which operate on their own, do not follow the lost-link procedure, nor does a drone linked by satellite only. 5 min hold: STORM assumption.
:::

:::fiche Drone on reconnaissance
**Trigger**: drone assigned to a “reconnaissance” mission.
**What the unit does**: it stays over the zone with no time limit, until its return fuel level (bingo), then goes home to its base. A manned aircraft leaves the zone after 2 h at most, sooner if its fuel reaches its return level.
**Values**: a drone is any aircraft to which the equipment database gives no crew. Manned aircraft: 2 h in the zone at most (STORM assumption).
**Setting**: automatic.
**AI**: identical.
**Log**: none of its own; the displayed task changes to “return to base”.
**Limits**: a drone without a home base has no return fuel level: it leaves the zone after 2 h, like a manned aircraft.
:::
